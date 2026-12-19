//! The control socket, a development and test tool: a Unix socket in
//! `XDG_RUNTIME_DIR` (`$WAYLAND_DISPLAY.control`, mode 0600), off unless
//! `--control` is given. It speaks JSON lines, one request and one answer a
//! line. It reads only: nothing here injects input or changes the desktop.
//! It is not the product's way to read the screen (README, "Security notes").
//!
//!   {"cmd":"info"}      the backend, renderer, output, pid
//!   {"cmd":"windows"}   title, app id, geometry, focus of each window
//!   {"cmd":"picture"}   the output as PNG: a header line
//!                       {"ok":true,"width":W,"height":H,"bytes":N}, then N bytes
//!   {"cmd":"frames"}    the frame log: frames drawn since start, first-frame
//!                       times, the last frames
//!
//! Nothing is written with the stream blocking: an answer is queued and sent
//! as the client reads it, and the client's next request waits until it has
//! been sent. A client that reads nothing for `STALL` while an answer waits
//! is dropped, so a reader that does not read cannot stop the desktop.

use std::{
    cell::RefCell,
    io::{Read, Write},
    os::unix::{
        fs::PermissionsExt,
        net::{UnixListener, UnixStream},
    },
    path::Path,
    rc::Rc,
    time::{Duration, Instant},
};

use serde::Deserialize;
use serde_json::{Value, json};
use smithay::{
    reexports::calloop::{
        Interest, LoopHandle, Mode, PostAction, RegistrationToken,
        generic::Generic,
        timer::{TimeoutAction, Timer},
    },
    wayland::{compositor::with_states, shell::xdg::XdgToplevelSurfaceData},
};

use crate::state::{Comp, WinData, win_id};

const MAX_REQUEST: usize = 64 * 1024;
/// The largest answer: a picture of an 8K output, uncompressed, fits.
const MAX_QUEUED: usize = 160 * 1024 * 1024;
const STALL: Duration = Duration::from_secs(2);

#[derive(Deserialize)]
#[serde(tag = "cmd", rename_all = "snake_case", deny_unknown_fields)]
enum Request {
    Info,
    Windows,
    Picture,
    Frames,
}

struct Conn {
    stream: UnixStream,
    inbuf: Vec<u8>,
    out: Vec<u8>,
    sent: usize,
    last_progress: Instant,
    writer: Option<RegistrationToken>,
    dead: bool,
}

type Shared = Rc<RefCell<Conn>>;

pub fn listen(path: &Path, handle: &LoopHandle<'static, Comp>) -> std::io::Result<()> {
    let _ = std::fs::remove_file(path);
    let listener = UnixListener::bind(path)?;
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600))?;
    listener.set_nonblocking(true)?;
    handle
        .insert_source(Generic::new(listener, Interest::READ, Mode::Level), |_, listener, state| {
            while let Ok((stream, _)) = listener.accept() {
                if let Err(e) = accept(stream, &state.handle) {
                    tracing::warn!("control client: {e}");
                }
            }
            Ok(PostAction::Continue)
        })
        .map_err(|e| std::io::Error::other(e.to_string()))?;
    Ok(())
}

fn accept(stream: UnixStream, handle: &LoopHandle<'static, Comp>) -> std::io::Result<()> {
    stream.set_nonblocking(true)?;
    let reader = stream.try_clone()?;
    let conn: Shared = Rc::new(RefCell::new(Conn {
        stream,
        inbuf: Vec::new(),
        out: Vec::new(),
        sent: 0,
        last_progress: Instant::now(),
        writer: None,
        dead: false,
    }));
    handle
        .insert_source(Generic::new(reader, Interest::READ, Mode::Level), move |_, _, state| {
            Ok(on_readable(&conn, state))
        })
        .map_err(|e| std::io::Error::other(e.to_string()))?;
    Ok(())
}

fn on_readable(conn: &Shared, state: &mut Comp) -> PostAction {
    {
        let mut c = conn.borrow_mut();
        if c.dead {
            return PostAction::Remove;
        }
        let mut chunk = [0u8; 4096];
        loop {
            match c.stream.read(&mut chunk) {
                Ok(0) => return close(&mut c, &state.handle),
                Ok(n) => c.inbuf.extend_from_slice(&chunk[..n]),
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => break,
                Err(_) => return close(&mut c, &state.handle),
            }
            if c.inbuf.len() > MAX_REQUEST {
                return close(&mut c, &state.handle);
            }
        }
    }
    pump(conn, state);
    if conn.borrow().dead { PostAction::Remove } else { PostAction::Continue }
}

/// Answer the next request, if the previous answer has been sent: one
/// request a turn of the loop, so that a client asking for many pictures
/// delays nobody by more than one, and one that does not read its answers
/// gets no more work done for it.
fn pump(conn: &Shared, state: &mut Comp) {
    if !flush(conn) {
        close(&mut conn.borrow_mut(), &state.handle);
        return;
    }
    let line = {
        let mut c = conn.borrow_mut();
        if c.dead {
            return;
        }
        if !c.out.is_empty() {
            drop(c);
            watch_writes(conn, &state.handle);
            return;
        }
        let Some(pos) = c.inbuf.iter().position(|b| *b == b'\n') else { return };
        let line: Vec<u8> = c.inbuf.drain(..=pos).collect();
        line
    };
    let line = String::from_utf8_lossy(&line);
    if !line.trim().is_empty() {
        let (answer, payload) = match serde_json::from_str::<Request>(line.trim()) {
            Ok(req) => handle_request(state, req),
            Err(e) => (json!({"ok": false, "error": format!("bad request: {e}")}), None),
        };
        let mut c = conn.borrow_mut();
        let size = answer.to_string().len() + 1 + payload.as_ref().map_or(0, Vec::len);
        if size > MAX_QUEUED {
            tracing::warn!("control client dropped: an answer of {size} bytes");
            close(&mut c, &state.handle);
            return;
        }
        c.last_progress = Instant::now();
        c.out.extend_from_slice(answer.to_string().as_bytes());
        c.out.push(b'\n');
        if let Some(p) = payload {
            c.out.extend_from_slice(&p);
        }
    }
    // The rest on a later turn of the loop.
    let c2 = conn.clone();
    state.handle.insert_idle(move |state| pump(&c2, state));
}

/// Write what the socket takes now. False when the client is gone.
fn flush(conn: &Shared) -> bool {
    let mut c = conn.borrow_mut();
    if c.dead {
        return true;
    }
    while c.sent < c.out.len() {
        let Conn { stream, out, sent, .. } = &mut *c;
        match stream.write(&out[*sent..]) {
            Ok(0) => return false,
            Ok(n) => {
                c.sent += n;
                c.last_progress = Instant::now();
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => break,
            Err(_) => return false,
        }
    }
    if c.sent == c.out.len() {
        c.out.clear();
        c.sent = 0;
    }
    true
}

/// Until the queue is empty: send on writability, and drop the client if it
/// reads nothing for `STALL`.
fn watch_writes(conn: &Shared, handle: &LoopHandle<'static, Comp>) {
    if conn.borrow().writer.is_some() {
        return;
    }
    let Ok(w) = conn.borrow().stream.try_clone() else { return };
    let c2 = conn.clone();
    let token = handle.insert_source(Generic::new(w, Interest::WRITE, Mode::Level), move |_, _, state| {
        if c2.borrow().dead {
            return Ok(PostAction::Remove);
        }
        if !flush(&c2) {
            let mut c = c2.borrow_mut();
            c.writer = None;
            close(&mut c, &state.handle);
            return Ok(PostAction::Remove);
        }
        if c2.borrow().out.is_empty() {
            c2.borrow_mut().writer = None;
            // Sent: the next request, if there is one.
            pump(&c2, state);
            return Ok(PostAction::Remove);
        }
        Ok(PostAction::Continue)
    });
    let Ok(token) = token else { return };
    conn.borrow_mut().writer = Some(token);
    let c3 = conn.clone();
    let _ = handle.insert_source(Timer::from_duration(STALL / 4), move |_, _, state| {
        let mut c = c3.borrow_mut();
        if c.dead || c.writer.is_none() {
            return TimeoutAction::Drop;
        }
        if c.last_progress.elapsed() >= STALL {
            tracing::warn!("control client dropped: it read nothing for {STALL:?}");
            close(&mut c, &state.handle);
            return TimeoutAction::Drop;
        }
        TimeoutAction::ToDuration(STALL / 4)
    });
}

/// Forget the client: its queue is freed, its sources go.
fn close(c: &mut Conn, handle: &LoopHandle<'static, Comp>) -> PostAction {
    c.dead = true;
    c.out = Vec::new();
    c.sent = 0;
    let _ = c.stream.shutdown(std::net::Shutdown::Both);
    if let Some(t) = c.writer.take() {
        handle.remove(t);
    }
    PostAction::Remove
}

fn handle_request(state: &mut Comp, req: Request) -> (Value, Option<Vec<u8>>) {
    let answer = match req {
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
        Request::Picture => {
            match state.picture().and_then(|(w, h, data)| Ok((w, h, crate::render::encode_png(w, h, &data)?))) {
                Err(e) => json!({"ok": false, "error": e}),
                Ok((w, h, png)) => {
                    return (json!({"ok": true, "width": w, "height": h, "bytes": png.len()}), Some(png));
                }
            }
        }
    };
    (answer, None)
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
