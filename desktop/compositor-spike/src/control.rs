//! Control channel: a Unix socket speaking newline-delimited JSON.
//!
//! One request per line, one JSON response per line. `subscribe` turns the
//! connection into a stream of frame events. See README for the protocol.

use std::{
    io::{Read, Write},
    os::unix::net::{UnixListener, UnixStream},
    path::{Path, PathBuf},
};

use base64::Engine;
use serde::Deserialize;
use serde_json::{Value, json};
use smithay::{
    backend::input::{Axis, AxisSource, ButtonState, InputTime, KeyState},
    input::{
        keyboard::{FilterResult, Keycode},
        pointer::{AxisFrame, ButtonEvent, MotionEvent},
    },
    reexports::{
        calloop::{Interest, Mode, PostAction, generic::Generic},
        wayland_server::Resource,
    },
    utils::{Physical, Point, Rectangle, SERIAL_COUNTER},
    wayland::{compositor::with_states, shell::xdg::XdgToplevelSurfaceData},
};

use crate::state::{Comp, win_id};

pub struct Subscriber {
    stream: UnixStream,
    png: bool,
}

#[derive(Default)]
pub struct ControlState {
    pub path: PathBuf,
    /// A human has taken over: injected input from agents is refused.
    pub human_lock: bool,
    pub subscribers: Vec<Subscriber>,
    pub recording: Option<Recording>,
    pub frame_seq: u64,
    pub input_events: u64,
    pub refused_input: u64,
}

pub struct Recording {
    dir: PathBuf,
    remaining: u32,
    index: u32,
}

#[derive(Deserialize)]
#[serde(tag = "cmd", rename_all = "snake_case")]
enum Request {
    Info,
    List,
    Stats,
    Screenshot { path: Option<String>, window: Option<u64> },
    DebugTint { on: bool },
    PointerMove { x: f64, y: f64, #[serde(default)] source: Source },
    Button { button: Option<String>, state: Option<String>, #[serde(default)] source: Source },
    Click { x: f64, y: f64, button: Option<String>, #[serde(default)] source: Source },
    Scroll { x: Option<f64>, y: Option<f64>, #[serde(default)] dx: f64, #[serde(default)] dy: f64, #[serde(default)] source: Source },
    Key { keys: String, #[serde(default)] source: Source },
    Type { text: String, #[serde(default)] source: Source },
    Focus { id: u64 },
    Close { id: u64 },
    Spawn { command: String },
    Record { dir: String, frames: u32 },
    Subscribe { #[serde(default)] png: bool },
    Lock,
    Unlock,
    Quit,
}

#[derive(Deserialize, Default, PartialEq, Clone, Copy)]
#[serde(rename_all = "snake_case")]
enum Source {
    #[default]
    Agent,
    Human,
}

pub fn listen(path: &Path, handle: &smithay::reexports::calloop::LoopHandle<'static, Comp>) -> std::io::Result<()> {
    let _ = std::fs::remove_file(path);
    let listener = UnixListener::bind(path)?;
    listener.set_nonblocking(true)?;
    handle
        .insert_source(Generic::new(listener, Interest::READ, Mode::Level), |_, listener, state| {
            while let Ok((stream, _)) = listener.accept() {
                let _ = stream.set_nonblocking(true);
                add_connection(state, stream);
            }
            Ok(PostAction::Continue)
        })
        .map_err(|e| std::io::Error::other(e.to_string()))?;
    Ok(())
}

fn add_connection(state: &mut Comp, stream: UnixStream) {
    let mut buf: Vec<u8> = Vec::new();
    let _ = state.handle.insert_source(Generic::new(stream, Interest::READ, Mode::Level), move |_, stream, state| {
        let mut chunk = [0u8; 8192];
        // SAFETY: we do not drop or replace the stream.
        let s = unsafe { stream.get_mut() };
        loop {
            match s.read(&mut chunk) {
                Ok(0) => return Ok(PostAction::Remove),
                Ok(n) => buf.extend_from_slice(&chunk[..n]),
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => break,
                Err(_) => return Ok(PostAction::Remove),
            }
        }
        while let Some(pos) = buf.iter().position(|b| *b == b'\n') {
            let line: Vec<u8> = buf.drain(..=pos).collect();
            let line = String::from_utf8_lossy(&line).trim().to_string();
            if line.is_empty() {
                continue;
            }
            let (resp, subscribe) = match serde_json::from_str::<Request>(&line) {
                Ok(Request::Subscribe { png }) => (json!({"ok": true, "subscribed": true}), Some(png)),
                Ok(req) => (handle_request(state, req), None),
                Err(e) => (json!({"ok": false, "error": format!("bad request: {e}")}), None),
            };
            let _ = s.set_nonblocking(false);
            let _ = writeln!(s, "{resp}");
            let _ = s.set_nonblocking(true);
            if let Some(png) = subscribe {
                if let Ok(clone) = s.try_clone() {
                    let _ = clone.set_nonblocking(false);
                    state.control.subscribers.push(Subscriber { stream: clone, png });
                }
            }
        }
        Ok(PostAction::Continue)
    });
}

fn err(msg: impl std::fmt::Display) -> Value {
    json!({"ok": false, "error": msg.to_string()})
}

fn input_allowed(state: &mut Comp, source: Source) -> Result<(), Value> {
    if state.control.human_lock && source != Source::Human {
        state.control.refused_input += 1;
        return Err(err("input refused: a human has taken over this desktop"));
    }
    state.control.input_events += 1;
    Ok(())
}

fn handle_request(state: &mut Comp, req: Request) -> Value {
    let r = match req {
        Request::Info => json!({
            "ok": true,
            "wayland_display": state.socket_name.to_string_lossy(),
            "renderer": state.gfx.describe(),
            "renderer_kind": state.gfx.name(),
            "size": [state.cfg.size.w, state.cfg.size.h],
            "scale": state.cfg.scale,
            "pid": std::process::id(),
            "single_app": state.cfg.single_app,
            "human_lock": state.control.human_lock,
            "dmabuf": state.dmabuf_global.is_some(),
            "kms": state.kms.as_ref().map(|k| json!({"connector": k.connector_name, "frames_flipped": k.frames_flipped, "active": k.active})),
            "dmabuf_feedback_render_node": state.gfx.render_node().map(|d| format!("{}:{}", libc::major(d), libc::minor(d))),
        }),
        Request::List => json!({"ok": true, "windows": list_windows(state)}),
        Request::Stats => {
            json!({"ok": true, "stats": state.stats, "input_events": state.control.input_events,
                   "refused_input": state.control.refused_input, "uptime_s": state.start_time.elapsed().as_secs_f64()})
        }
        Request::Screenshot { path, window } => {
            let res = match window {
                None => state.read_output(),
                Some(id) => match state.window_by_id(id) {
                    Some(w) => state.read_window(&w),
                    None => Err(format!("no window {id}")),
                },
            };
            match (res, path) {
                (Err(e), _) => err(e),
                (Ok((w, h, data)), Some(path)) => match write_png(Path::new(&path), w, h, &data) {
                    Ok(()) => json!({"ok": true, "path": path, "width": w, "height": h}),
                    Err(e) => err(e),
                },
                (Ok((w, h, data)), None) => {
                    let mut v = Vec::new();
                    match encode_png(&mut v, w, h, &data) {
                        Ok(()) => json!({"ok": true, "width": w, "height": h,
                                         "png_base64": base64::engine::general_purpose::STANDARD.encode(v)}),
                        Err(e) => err(e),
                    }
                }
            }
        }
        Request::DebugTint { on } => {
            state.gfx.set_debug_tint(on);
            json!({"ok": true, "debug_tint": on})
        }
        Request::PointerMove { x, y, source } => match input_allowed(state, source) {
            Err(e) => e,
            Ok(()) => {
                pointer_move(state, x, y);
                json!({"ok": true})
            }
        },
        Request::Button { button, state: st, source } => match input_allowed(state, source) {
            Err(e) => e,
            Ok(()) => {
                let b = button_code(button.as_deref());
                match st.as_deref().unwrap_or("click") {
                    "press" => pointer_button(state, b, ButtonState::Pressed),
                    "release" => pointer_button(state, b, ButtonState::Released),
                    _ => {
                        pointer_button(state, b, ButtonState::Pressed);
                        pointer_button(state, b, ButtonState::Released);
                    }
                }
                json!({"ok": true})
            }
        },
        Request::Click { x, y, button, source } => match input_allowed(state, source) {
            Err(e) => e,
            Ok(()) => {
                let b = button_code(button.as_deref());
                pointer_move(state, x, y);
                pointer_button(state, b, ButtonState::Pressed);
                pointer_button(state, b, ButtonState::Released);
                json!({"ok": true})
            }
        },
        Request::Scroll { x, y, dx, dy, source } => match input_allowed(state, source) {
            Err(e) => e,
            Ok(()) => {
                if let (Some(x), Some(y)) = (x, y) {
                    pointer_move(state, x, y);
                }
                scroll(state, dx, dy);
                json!({"ok": true})
            }
        },
        Request::Key { keys, source } => match input_allowed(state, source) {
            Err(e) => e,
            Ok(()) => match key_combo(state, &keys) {
                Ok(()) => json!({"ok": true}),
                Err(e) => err(e),
            },
        },
        Request::Type { text, source } => match input_allowed(state, source) {
            Err(e) => e,
            Ok(()) => match type_text(state, &text) {
                Ok(()) => json!({"ok": true}),
                Err(e) => err(e),
            },
        },
        Request::Focus { id } => match state.window_by_id(id) {
            Some(w) => {
                state.focus_window(&w);
                json!({"ok": true})
            }
            None => err(format!("no window {id}")),
        },
        Request::Close { id } => match state.window_by_id(id) {
            Some(w) => {
                w.toplevel().unwrap().send_close();
                json!({"ok": true})
            }
            None => err(format!("no window {id}")),
        },
        Request::Spawn { command } => match crate::spawn_shell(&state.socket_name, &command) {
            Ok(pid) => json!({"ok": true, "pid": pid}),
            Err(e) => err(e),
        },
        Request::Record { dir, frames } => {
            let _ = std::fs::create_dir_all(&dir);
            state.control.recording = Some(Recording { dir: PathBuf::from(dir), remaining: frames, index: 0 });
            json!({"ok": true})
        }
        Request::Subscribe { .. } => unreachable!(),
        Request::Lock => {
            state.control.human_lock = true;
            json!({"ok": true, "human_lock": true})
        }
        Request::Unlock => {
            state.control.human_lock = false;
            json!({"ok": true, "human_lock": false})
        }
        Request::Quit => {
            state.loop_signal.stop();
            json!({"ok": true})
        }
    };
    let _ = state.dh.flush_clients();
    r
}

fn list_windows(state: &Comp) -> Vec<Value> {
    let focus = state.seat.get_keyboard().and_then(|k| k.current_focus());
    state
        .space
        .elements()
        .map(|w| {
            let tl = w.toplevel().unwrap();
            let (app_id, title) = with_states(tl.wl_surface(), |s| {
                let d = s.data_map.get::<XdgToplevelSurfaceData>().unwrap().lock().unwrap();
                (d.app_id.clone().unwrap_or_default(), d.title.clone().unwrap_or_default())
            });
            let loc = state.space.element_location(w).unwrap_or_default();
            let size = w.geometry().size;
            let pid = tl
                .wl_surface()
                .client()
                .and_then(|c| c.get_credentials(&state.dh).ok())
                .map(|c| c.pid);
            json!({
                "id": win_id(w),
                "app_id": app_id,
                "title": title,
                "x": loc.x, "y": loc.y, "width": size.w, "height": size.h,
                "focused": focus.as_ref() == Some(tl.wl_surface()),
                "pid": pid,
            })
        })
        .collect()
}

fn write_png(path: &Path, w: u32, h: u32, data: &[u8]) -> Result<(), String> {
    let file = std::fs::File::create(path).map_err(|e| format!("{}: {e}", path.display()))?;
    encode_png(std::io::BufWriter::new(file), w, h, data)
}

fn encode_png<W: Write>(out: W, w: u32, h: u32, data: &[u8]) -> Result<(), String> {
    let mut enc = png::Encoder::new(out, w, h);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    enc.set_compression(png::Compression::Fast);
    let mut wr = enc.write_header().map_err(|e| e.to_string())?;
    wr.write_image_data(data).map_err(|e| e.to_string())
}

/// Called after every frame that drew something.
pub fn on_frame_drawn(state: &mut Comp, damage: &[Rectangle<i32, Physical>]) {
    state.control.frame_seq += 1;
    let want_rec = state.control.recording.is_some();
    let want_png = state.control.subscribers.iter().any(|s| s.png);
    if !want_rec && state.control.subscribers.is_empty() {
        return;
    }
    let pixels = if want_rec || want_png { state.read_output().ok() } else { None };
    if let (Some(rec), Some((w, h, data))) = (state.control.recording.as_mut(), pixels.as_ref()) {
        let p = rec.dir.join(format!("frame-{:04}.png", rec.index));
        let _ = write_png(&p, *w, *h, data);
        rec.index += 1;
        rec.remaining = rec.remaining.saturating_sub(1);
        if rec.remaining == 0 {
            state.control.recording = None;
        }
    }
    if state.control.subscribers.is_empty() {
        return;
    }
    let dmg: Vec<[i32; 4]> = damage.iter().map(|r| [r.loc.x, r.loc.y, r.size.w, r.size.h]).collect();
    let png_b64 = if want_png {
        pixels.as_ref().and_then(|(w, h, data)| {
            let mut v = Vec::new();
            encode_png(&mut v, *w, *h, data).ok()?;
            Some(base64::engine::general_purpose::STANDARD.encode(v))
        })
    } else {
        None
    };
    let seq = state.control.frame_seq;
    state.control.subscribers.retain_mut(|s| {
        let mut ev = json!({"event": "frame", "seq": seq, "damage": dmg});
        if s.png
            && let Some(b) = &png_b64
        {
            ev["png_base64"] = json!(b);
        }
        writeln!(s.stream, "{ev}").is_ok()
    });
}

// ---------------------------------------------------------------------------
// Input injection

fn now() -> InputTime {
    InputTime::now()
}

pub fn pointer_move(state: &mut Comp, x: f64, y: f64) {
    let pos: Point<f64, smithay::utils::Logical> = (x, y).into();
    let under = state.surface_under(pos);
    let pointer = state.seat.get_pointer().unwrap();
    pointer.motion(state, under, &MotionEvent { location: pos, serial: SERIAL_COUNTER.next_serial(), time: now() });
    pointer.frame(state);
    if state.kms.is_some() {
        // The on-screen cursor moved.
        state.schedule_redraw();
    }
}

fn button_code(name: Option<&str>) -> u32 {
    match name.unwrap_or("left") {
        "right" => 0x111,
        "middle" => 0x112,
        _ => 0x110,
    }
}

pub fn pointer_button(state: &mut Comp, button: u32, bstate: ButtonState) {
    let pointer = state.seat.get_pointer().unwrap();
    let serial = SERIAL_COUNTER.next_serial();
    if bstate == ButtonState::Pressed && !pointer.is_grabbed() {
        let pos = pointer.current_location();
        if let Some((w, _)) = state.space.element_under(pos).map(|(w, l)| (w.clone(), l)) {
            state.focus_window(&w);
        }
    }
    pointer.button(state, &ButtonEvent { button, state: bstate, serial, time: now() });
    pointer.frame(state);
}

pub fn scroll(state: &mut Comp, dx: f64, dy: f64) {
    let mut frame = AxisFrame::new(now()).source(AxisSource::Wheel);
    if dy != 0.0 {
        frame = frame.value(Axis::Vertical, dy).v120(Axis::Vertical, (dy / 15.0 * 120.0) as i32);
    }
    if dx != 0.0 {
        frame = frame.value(Axis::Horizontal, dx).v120(Axis::Horizontal, (dx / 15.0 * 120.0) as i32);
    }
    let pointer = state.seat.get_pointer().unwrap();
    pointer.axis(state, frame);
    pointer.frame(state);
}

pub fn send_key(state: &mut Comp, evdev: u32, pressed: bool) {
    let kb = state.seat.get_keyboard().unwrap();
    let st = if pressed { KeyState::Pressed } else { KeyState::Released };
    kb.input::<(), _>(state, Keycode::new(evdev + 8), st, SERIAL_COUNTER.next_serial(), now(), |_, _, _| {
        FilterResult::Forward
    });
}

/// US layout: character -> (evdev code, needs shift).
fn char_key(c: char) -> Option<(u32, bool)> {
    const LETTERS: [u32; 26] = [
        30, 48, 46, 32, 18, 33, 34, 35, 23, 36, 37, 38, 50, 49, 24, 25, 16, 19, 31, 20, 22, 47, 17, 45, 21, 44,
    ];
    if c.is_ascii_lowercase() {
        return Some((LETTERS[(c as u8 - b'a') as usize], false));
    }
    if c.is_ascii_uppercase() {
        return Some((LETTERS[(c as u8 - b'A') as usize], true));
    }
    if let Some(d) = c.to_digit(10) {
        return Some((if d == 0 { 11 } else { d + 1 }, false));
    }
    Some(match c {
        ' ' => (57, false),
        '\n' => (28, false),
        '\t' => (15, false),
        '-' => (12, false),
        '=' => (13, false),
        '[' => (26, false),
        ']' => (27, false),
        '\\' => (43, false),
        ';' => (39, false),
        '\'' => (40, false),
        '`' => (41, false),
        ',' => (51, false),
        '.' => (52, false),
        '/' => (53, false),
        '!' => (2, true),
        '@' => (3, true),
        '#' => (4, true),
        '$' => (5, true),
        '%' => (6, true),
        '^' => (7, true),
        '&' => (8, true),
        '*' => (9, true),
        '(' => (10, true),
        ')' => (11, true),
        '_' => (12, true),
        '+' => (13, true),
        '{' => (26, true),
        '}' => (27, true),
        '|' => (43, true),
        ':' => (39, true),
        '"' => (40, true),
        '~' => (41, true),
        '<' => (51, true),
        '>' => (52, true),
        '?' => (53, true),
        _ => return None,
    })
}

fn named_key(name: &str) -> Option<u32> {
    let n = name.to_ascii_lowercase();
    Some(match n.as_str() {
        "ctrl" | "control" => 29,
        "shift" => 42,
        "alt" => 56,
        "super" | "meta" | "logo" => 125,
        "enter" | "return" => 28,
        "esc" | "escape" => 1,
        "tab" => 15,
        "backspace" => 14,
        "space" => 57,
        "delete" => 111,
        "left" => 105,
        "right" => 106,
        "up" => 103,
        "down" => 108,
        "home" => 102,
        "end" => 107,
        "pageup" => 104,
        "pagedown" => 109,
        f if f.starts_with('f') && f.len() > 1 => {
            let k: u32 = f[1..].parse().ok()?;
            match k {
                1..=10 => 58 + k,
                11 => 87,
                12 => 88,
                _ => return None,
            }
        }
        _ => {
            let mut chars = n.chars();
            let c = chars.next()?;
            if chars.next().is_some() {
                return None;
            }
            char_key(c)?.0
        }
    })
}

fn key_combo(state: &mut Comp, keys: &str) -> Result<(), String> {
    let codes: Vec<u32> = keys
        .split('+')
        .map(|k| named_key(k.trim()).ok_or_else(|| format!("unknown key '{k}'")))
        .collect::<Result<_, _>>()?;
    for c in &codes {
        send_key(state, *c, true);
    }
    for c in codes.iter().rev() {
        send_key(state, *c, false);
    }
    Ok(())
}

fn type_text(state: &mut Comp, text: &str) -> Result<(), String> {
    for c in text.chars() {
        let (code, shift) = char_key(c).ok_or_else(|| format!("cannot type '{c}' (US layout, ASCII only)"))?;
        if shift {
            send_key(state, 42, true);
        }
        send_key(state, code, true);
        send_key(state, code, false);
        if shift {
            send_key(state, 42, false);
        }
    }
    Ok(())
}
