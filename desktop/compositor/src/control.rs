//! The control socket, for agents and checks: a Unix socket in
//! `XDG_RUNTIME_DIR` (`$WAYLAND_DISPLAY.control`, mode 0600) speaking JSON
//! lines, one request and one answer a line. It reads only: nothing here
//! injects input or changes the desktop.
//!
//!   {"cmd":"info"}                     the backend, renderer, output, pid
//!   {"cmd":"windows"}                  title, app id, geometry, focus of each window
//!   {"cmd":"picture","path":"/x.png"}  the output as PNG, written to path (by
//!                                      the compositor, as the user) or, without
//!                                      a path, returned as base64
//!   {"cmd":"frames"}                   the frame log: frames drawn since start,
//!                                      first-frame times, the last frames

use std::{
    cell::RefCell,
    io::{Read, Write},
    os::unix::{fs::PermissionsExt, net::UnixListener},
    path::Path,
};

use serde::Deserialize;
use serde_json::{Value, json};
use smithay::{
    reexports::calloop::{Interest, LoopHandle, Mode, PostAction, generic::Generic},
    wayland::{compositor::with_states, shell::xdg::XdgToplevelSurfaceData},
};

use crate::state::{Comp, WinData, win_id};

#[derive(Deserialize)]
#[serde(tag = "cmd", rename_all = "snake_case")]
enum Request {
    Info,
    Windows,
    Picture { path: Option<String> },
    Frames,
}

pub fn listen(path: &Path, handle: &LoopHandle<'static, Comp>) -> std::io::Result<()> {
    let _ = std::fs::remove_file(path);
    let listener = UnixListener::bind(path)?;
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600))?;
    listener.set_nonblocking(true)?;
    handle
        .insert_source(Generic::new(listener, Interest::READ, Mode::Level), |_, listener, state| {
            while let Ok((stream, _)) = listener.accept() {
                let _ = stream.set_nonblocking(true);
                let mut buf: Vec<u8> = Vec::new();
                let _ = state.handle.insert_source(Generic::new(stream, Interest::READ, Mode::Level), move |_, s, state| {
                    // SAFETY: the stream is neither dropped nor replaced.
                    let s = unsafe { s.get_mut() };
                    let mut chunk = [0u8; 4096];
                    loop {
                        match s.read(&mut chunk) {
                            Ok(0) => return Ok(PostAction::Remove),
                            Ok(n) => buf.extend_from_slice(&chunk[..n]),
                            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => break,
                            Err(_) => return Ok(PostAction::Remove),
                        }
                        if buf.len() > 64 * 1024 {
                            return Ok(PostAction::Remove);
                        }
                    }
                    while let Some(pos) = buf.iter().position(|b| *b == b'\n') {
                        let line: Vec<u8> = buf.drain(..=pos).collect();
                        let line = String::from_utf8_lossy(&line);
                        if line.trim().is_empty() {
                            continue;
                        }
                        let answer = match serde_json::from_str::<Request>(line.trim()) {
                            Ok(req) => handle_request(state, req),
                            Err(e) => json!({"ok": false, "error": format!("bad request: {e}")}),
                        };
                        let _ = s.set_nonblocking(false);
                        let ok = writeln!(s, "{answer}").is_ok();
                        let _ = s.set_nonblocking(true);
                        if !ok {
                            return Ok(PostAction::Remove);
                        }
                    }
                    Ok(PostAction::Continue)
                });
            }
            Ok(PostAction::Continue)
        })
        .map_err(|e| std::io::Error::other(e.to_string()))?;
    Ok(())
}

fn handle_request(state: &mut Comp, req: Request) -> Value {
    match req {
        Request::Info => {
            let mode = state.output.current_mode();
            json!({
                "ok": true,
                "pid": std::process::id(),
                "wayland_display": state.socket_name,
                "backend": state.backend.describe(),
                "output": {
                    "name": state.output.name(),
                    "size": mode.map(|m| [m.size.w, m.size.h]),
                    "refresh_mhz": mode.map(|m| m.refresh),
                    "scale": state.output.current_scale().fractional_scale(),
                },
                "dmabuf": state.dmabuf_global.is_some(),
                "uptime_ms": state.ms_since_start(),
            })
        }
        Request::Windows => json!({"ok": true, "windows": windows(state)}),
        Request::Frames => json!({"ok": true, "frames": state.frames, "uptime_ms": state.ms_since_start()}),
        Request::Picture { path } => {
            let picture = state.picture().and_then(|(w, h, data)| Ok((w, h, crate::render::encode_png(w, h, &data)?)));
            match (picture, path) {
                (Err(e), _) => json!({"ok": false, "error": e}),
                (Ok((w, h, png)), Some(path)) => match std::fs::write(&path, &png) {
                    Ok(()) => json!({"ok": true, "path": path, "width": w, "height": h}),
                    Err(e) => json!({"ok": false, "error": format!("{path}: {e}")}),
                },
                (Ok((w, h, png)), None) => {
                    json!({"ok": true, "width": w, "height": h, "png_base64": base64(&png)})
                }
            }
        }
    }
}

fn windows(state: &Comp) -> Vec<Value> {
    let focus = state.seat.get_keyboard().and_then(|k| k.current_focus());
    state
        .space
        .elements()
        .chain(state.unmapped.iter())
        .map(|w| {
            let tl = w.toplevel().unwrap();
            let (app_id, title) = with_states(tl.wl_surface(), |s| {
                let d = s.data_map.get::<XdgToplevelSurfaceData>().unwrap().lock().unwrap();
                (d.app_id.clone().unwrap_or_default(), d.title.clone().unwrap_or_default())
            });
            let loc = state.space.element_location(w);
            let size = w.geometry().size;
            let mapped = w.user_data().get::<RefCell<WinData>>().is_some_and(|d| d.borrow().mapped);
            json!({
                "id": win_id(w),
                "app_id": app_id,
                "title": title,
                "mapped": mapped,
                "x": loc.map(|l| l.x), "y": loc.map(|l| l.y),
                "width": size.w, "height": size.h,
                "focused": focus.as_ref() == Some(tl.wl_surface()),
            })
        })
        .collect()
}

/// Standard base64, padded.
fn base64(data: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(data.len().div_ceil(3) * 4);
    for c in data.chunks(3) {
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        for i in 0..4 {
            if i <= c.len() {
                out.push(T[(n >> (18 - 6 * i) & 63) as usize] as char);
            } else {
                out.push('=');
            }
        }
    }
    out
}
