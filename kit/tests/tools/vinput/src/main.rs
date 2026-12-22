// From the Dioxus proof (branch spike/kit-dioxus), by way of the Rune proof; unchanged.
//! A persistent virtual pointer for testing under a headless wlroots compositor.
//!
//! The headless backend has no input devices. One-shot tools such as `wlrctl`
//! create a virtual pointer per command and destroy it straight after, so the
//! seat's pointer capability flickers and the client under test binds its
//! `wl_pointer` after the events were already sent. This helper keeps one
//! virtual pointer alive and reads commands, one per line, from a FIFO:
//!
//!   move X Y      absolute position in output-logical pixels
//!   down | up     left button
//!   click         down + up
//!   scroll DY     vertical wheel (positive = down), in pixels
//!   swipe DY N MS two-finger touchpad swipe: N moves of DY points, MS apart, then lift
//!                 (a finger's axis value is in surface points: our apps move by exactly that, T369)
//!   swipe2 DX DY N MS  the same, each move DX points right and DY down at once
//!   key CODE down|up   a key of a virtual keyboard (its evdev code), with the US layout's
//!                 keymap: its keys repeat while held, as a desktop keyboard's do (wtype's own
//!                 keymap has keys that never repeat). Made at the first key.
//!
//! Usage: vinput FIFO WIDTH HEIGHT

use std::io::BufRead;
use std::time::Instant;

use std::io::Write;
use std::os::fd::AsFd;

use wayland_client::protocol::{wl_pointer, wl_registry, wl_seat};
use wayland_client::{Connection, Dispatch, QueueHandle, delegate_noop, globals::GlobalListContents};
use wayland_protocols_misc::zwp_virtual_keyboard_v1::client::{
    zwp_virtual_keyboard_manager_v1::ZwpVirtualKeyboardManagerV1, zwp_virtual_keyboard_v1::ZwpVirtualKeyboardV1,
};
use wayland_protocols_wlr::virtual_pointer::v1::client::{
    zwlr_virtual_pointer_manager_v1::ZwlrVirtualPointerManagerV1, zwlr_virtual_pointer_v1::ZwlrVirtualPointerV1,
};

struct State;

impl Dispatch<wl_registry::WlRegistry, GlobalListContents> for State {
    fn event(_: &mut Self, _: &wl_registry::WlRegistry, _: wl_registry::Event, _: &GlobalListContents, _: &Connection, _: &QueueHandle<Self>) {}
}
delegate_noop!(State: ignore wl_seat::WlSeat);
delegate_noop!(State: ZwlrVirtualPointerManagerV1);
delegate_noop!(State: ZwlrVirtualPointerV1);
delegate_noop!(State: ZwpVirtualKeyboardManagerV1);
delegate_noop!(State: ZwpVirtualKeyboardV1);

/// The US layout, compiled by the client from its own keyboard data.
const KEYMAP: &str = "xkb_keymap {
  xkb_keycodes { include \"evdev+aliases(qwerty)\" };
  xkb_types { include \"complete\" };
  xkb_compat { include \"complete\" };
  xkb_symbols { include \"pc+us+inet(evdev)\" };
};
";

/// A virtual keyboard with `KEYMAP` (the keymap's file is removed once sent).
fn keyboard(mgr: &ZwpVirtualKeyboardManagerV1, seat: &wl_seat::WlSeat, qh: &QueueHandle<State>) -> ZwpVirtualKeyboardV1 {
    let kb = mgr.create_virtual_keyboard(seat, qh, ());
    // Format 1: xkb_v1 (wl_keyboard.keymap_format).
    let path = std::env::temp_dir().join(format!("vinput-keymap-{}", std::process::id()));
    let mut f = std::fs::OpenOptions::new().read(true).write(true).create(true).truncate(true).open(&path).expect("keymap file");
    f.write_all(KEYMAP.as_bytes()).and_then(|_| f.write_all(&[0])).expect("keymap");
    kb.keymap(1, f.as_fd(), KEYMAP.len() as u32 + 1);
    let _ = std::fs::remove_file(&path);
    kb
}

const BTN_LEFT: u32 = 0x110;
const BTN_RIGHT: u32 = 0x111;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let fifo = args.get(1).expect("usage: vinput FIFO WIDTH HEIGHT").clone();
    let w: u32 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(1920);
    let h: u32 = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(1080);

    let conn = Connection::connect_to_env().expect("wayland connection");
    let (globals, mut queue) = wayland_client::globals::registry_queue_init::<State>(&conn).expect("registry");
    let qh = queue.handle();
    let seat: wl_seat::WlSeat = globals.bind(&qh, 1..=7, ()).expect("wl_seat");
    let mgr: ZwlrVirtualPointerManagerV1 = globals.bind(&qh, 1..=2, ()).expect("virtual pointer manager");
    let ptr = mgr.create_virtual_pointer(Some(&seat), &qh, ());
    let kb_mgr: Option<ZwpVirtualKeyboardManagerV1> = globals.bind(&qh, 1..=1, ()).ok();
    let mut kb: Option<ZwpVirtualKeyboardV1> = None;
    queue.roundtrip(&mut State).unwrap();
    let start = Instant::now();
    let t = || start.elapsed().as_millis() as u32;
    eprintln!("vinput: ready ({w}x{h}), reading {fifo}");

    loop {
        // Reopen after each writer closes the FIFO.
        let f = std::fs::File::open(&fifo).expect("open fifo");
        for line in std::io::BufReader::new(f).lines() {
            let Ok(line) = line else { break };
            let parts: Vec<&str> = line.split_whitespace().collect();
            match parts.as_slice() {
                ["move", x, y] => {
                    let (x, y): (u32, u32) = (x.parse().unwrap_or(0), y.parse().unwrap_or(0));
                    ptr.motion_absolute(t(), x.min(w - 1), y.min(h - 1), w, h);
                }
                ["down"] => ptr.button(t(), BTN_LEFT, wl_pointer::ButtonState::Pressed),
                ["up"] => ptr.button(t(), BTN_LEFT, wl_pointer::ButtonState::Released),
                ["click"] => {
                    ptr.button(t(), BTN_LEFT, wl_pointer::ButtonState::Pressed);
                    ptr.frame();
                    ptr.button(t(), BTN_LEFT, wl_pointer::ButtonState::Released);
                }
                ["rclick"] => {
                    ptr.button(t(), BTN_RIGHT, wl_pointer::ButtonState::Pressed);
                    ptr.frame();
                    ptr.button(t(), BTN_RIGHT, wl_pointer::ButtonState::Released);
                }
                ["scroll", dy] => {
                    let dy: f64 = dy.parse().unwrap_or(0.0);
                    ptr.axis_source(wl_pointer::AxisSource::Wheel);
                    ptr.axis(t(), wl_pointer::Axis::VerticalScroll, dy);
                }
                ["hscroll", dx] => {
                    let dx: f64 = dx.parse().unwrap_or(0.0);
                    ptr.axis_source(wl_pointer::AxisSource::Wheel);
                    ptr.axis(t(), wl_pointer::Axis::HorizontalScroll, dx);
                }
                ["swipe", dy, n, ms, rest @ ..] => {
                    // A two-finger touchpad swipe: `n` moves of `dy` points, `ms` apart, then the
                    // fingers lift (the client's momentum takes over from the last speed). With a
                    // fifth word, the fingers rest that many ms, sending nothing, before lifting.
                    let dy: f64 = dy.parse().unwrap_or(0.0);
                    let n: u32 = n.parse().unwrap_or(1);
                    let ms: u64 = ms.parse().unwrap_or(16);
                    let rest: u64 = rest.first().and_then(|r| r.parse().ok()).unwrap_or(0);
                    for _ in 0..n {
                        ptr.axis_source(wl_pointer::AxisSource::Finger);
                        ptr.axis(t(), wl_pointer::Axis::VerticalScroll, dy);
                        ptr.frame();
                        conn.flush().unwrap();
                        std::thread::sleep(std::time::Duration::from_millis(ms));
                    }
                    std::thread::sleep(std::time::Duration::from_millis(rest));
                    ptr.axis_source(wl_pointer::AxisSource::Finger);
                    ptr.axis_stop(t(), wl_pointer::Axis::VerticalScroll);
                }
                ["swipe2", dx, dy, n, ms, rest @ ..] => {
                    // `swipe` on both axes: each move carries DX and DY in one frame.
                    let dx: f64 = dx.parse().unwrap_or(0.0);
                    let dy: f64 = dy.parse().unwrap_or(0.0);
                    let n: u32 = n.parse().unwrap_or(1);
                    let ms: u64 = ms.parse().unwrap_or(16);
                    let rest: u64 = rest.first().and_then(|r| r.parse().ok()).unwrap_or(0);
                    for _ in 0..n {
                        ptr.axis_source(wl_pointer::AxisSource::Finger);
                        ptr.axis(t(), wl_pointer::Axis::HorizontalScroll, dx);
                        ptr.axis(t(), wl_pointer::Axis::VerticalScroll, dy);
                        ptr.frame();
                        conn.flush().unwrap();
                        std::thread::sleep(std::time::Duration::from_millis(ms));
                    }
                    std::thread::sleep(std::time::Duration::from_millis(rest));
                    ptr.axis_source(wl_pointer::AxisSource::Finger);
                    ptr.axis_stop(t(), wl_pointer::Axis::HorizontalScroll);
                    ptr.axis_stop(t(), wl_pointer::Axis::VerticalScroll);
                }
                ["key", code, state] if kb_mgr.is_some() => {
                    let code: u32 = code.parse().unwrap_or(0);
                    let k = kb.get_or_insert_with(|| {
                        let k = keyboard(kb_mgr.as_ref().unwrap(), &seat, &qh);
                        conn.flush().unwrap();
                        k
                    });
                    k.key(t(), code, if *state == "down" { 1 } else { 0 });
                }
                _ => {
                    eprintln!("vinput: unknown command {line:?}");
                    continue;
                }
            }
            ptr.frame();
            conn.flush().unwrap();
            queue.dispatch_pending(&mut State).unwrap();
        }
    }
}
