//! Test helper: a persistent virtual pointer for wlroots compositors. Copied from the
//! React-on-Blitz proof (branch spike/react, native/vpointer), with the output size changed.
//! Reads commands on stdin: `move X Y` (absolute output pixels), `click`, `scroll DY`.
//! Kept alive for the whole test so clients see a stable pointer capability (one-shot tools
//! such as wlrctl create and destroy the device before a client can bind it).

use std::io::BufRead;
use wayland_client::globals::{GlobalListContents, registry_queue_init};
use wayland_client::protocol::{wl_pointer, wl_registry, wl_seat};
use wayland_client::{Connection, Dispatch, QueueHandle};
use wayland_protocols_wlr::virtual_pointer::v1::client::{
    zwlr_virtual_pointer_manager_v1::ZwlrVirtualPointerManagerV1, zwlr_virtual_pointer_v1::ZwlrVirtualPointerV1,
};

struct State;
impl Dispatch<wl_registry::WlRegistry, GlobalListContents> for State {
    fn event(_: &mut Self, _: &wl_registry::WlRegistry, _: wl_registry::Event, _: &GlobalListContents, _: &Connection, _: &QueueHandle<Self>) {}
}
impl Dispatch<wl_seat::WlSeat, ()> for State {
    fn event(_: &mut Self, _: &wl_seat::WlSeat, _: wl_seat::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {}
}
impl Dispatch<ZwlrVirtualPointerManagerV1, ()> for State {
    fn event(_: &mut Self, _: &ZwlrVirtualPointerManagerV1, _: <ZwlrVirtualPointerManagerV1 as wayland_client::Proxy>::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {}
}
impl Dispatch<ZwlrVirtualPointerV1, ()> for State {
    fn event(_: &mut Self, _: &ZwlrVirtualPointerV1, _: <ZwlrVirtualPointerV1 as wayland_client::Proxy>::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {}
}

fn main() {
    // Output size of the session (desktop/bench/session.sh): 1920x1080.
    let (w, h): (u32, u32) = (1920, 1080);
    let conn = Connection::connect_to_env().expect("wayland");
    let (globals, mut queue) = registry_queue_init::<State>(&conn).expect("registry");
    let qh = queue.handle();
    let seat: wl_seat::WlSeat = globals.bind(&qh, 1..=7, ()).expect("seat");
    let mgr: ZwlrVirtualPointerManagerV1 = globals.bind(&qh, 1..=2, ()).expect("virtual pointer manager");
    let ptr = mgr.create_virtual_pointer(Some(&seat), &qh, ());
    queue.roundtrip(&mut State).unwrap();
    println!("ready");
    let mut t = 0u32;
    for line in std::io::stdin().lock().lines() {
        let line = line.unwrap();
        let p: Vec<&str> = line.split_whitespace().collect();
        t += 10;
        // Never panic on bad input: a dead helper leaves writers blocked on the fifo.
        let num = |s: &str| s.parse::<f64>().ok();
        match p.as_slice() {
            ["move", x, y] => {
                let (Some(x), Some(y)) = (num(x), num(y)) else {
                    println!("error: bad move {line}");
                    continue;
                };
                let cx = x.round().clamp(0.0, (w - 1) as f64) as u32;
                let cy = y.round().clamp(0.0, (h - 1) as f64) as u32;
                ptr.motion_absolute(t, cx, cy, w, h);
                ptr.frame();
            }
            ["click"] => {
                ptr.button(t, 0x110, wl_pointer::ButtonState::Pressed);
                ptr.frame();
                ptr.button(t + 5, 0x110, wl_pointer::ButtonState::Released);
                ptr.frame();
            }
            ["scroll", dy] => {
                let Some(dy) = num(dy) else {
                    println!("error: bad scroll {line}");
                    continue;
                };
                ptr.axis(t, wl_pointer::Axis::VerticalScroll, dy);
                ptr.frame();
            }
            _ => eprintln!("unknown: {line}"),
        }
        if let Err(e) = queue.roundtrip(&mut State) {
            eprintln!("wayland error: {e}");
            std::process::exit(1);
        }
        println!("ok");
    }
}
