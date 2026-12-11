//! Test helper: a persistent virtual pointer (wlr-virtual-pointer-v1) driven through a FIFO,
//! so the seat keeps its pointer capability between commands.
//!
//!   kit-vptr /path/to/fifo &          then write lines to the fifo:
//!   move X Y      absolute position in output pixels (output assumed 1920x1080 unless
//!                 KIT_VPTR_EXTENT=WxH)
//!   click         left click        rclick   right click
//!   down / up     left button press / release
//!   scroll DY     vertical scroll in pixels (positive = down)

use std::io::BufRead;
use wayland_client::protocol::{wl_pointer, wl_registry, wl_seat};
use wayland_client::{Connection, Dispatch, QueueHandle, globals::{GlobalListContents, registry_queue_init}};
use wayland_protocols_wlr::virtual_pointer::v1::client::{
    zwlr_virtual_pointer_manager_v1::ZwlrVirtualPointerManagerV1,
    zwlr_virtual_pointer_v1::ZwlrVirtualPointerV1,
};

struct S;
impl Dispatch<wl_registry::WlRegistry, GlobalListContents> for S {
    fn event(_: &mut S, _: &wl_registry::WlRegistry, _: wl_registry::Event, _: &GlobalListContents, _: &Connection, _: &QueueHandle<S>) {}
}
impl Dispatch<wl_seat::WlSeat, ()> for S {
    fn event(_: &mut S, _: &wl_seat::WlSeat, _: wl_seat::Event, _: &(), _: &Connection, _: &QueueHandle<S>) {}
}
impl Dispatch<ZwlrVirtualPointerManagerV1, ()> for S {
    fn event(_: &mut S, _: &ZwlrVirtualPointerManagerV1, _: <ZwlrVirtualPointerManagerV1 as wayland_client::Proxy>::Event, _: &(), _: &Connection, _: &QueueHandle<S>) {}
}
impl Dispatch<ZwlrVirtualPointerV1, ()> for S {
    fn event(_: &mut S, _: &ZwlrVirtualPointerV1, _: <ZwlrVirtualPointerV1 as wayland_client::Proxy>::Event, _: &(), _: &Connection, _: &QueueHandle<S>) {}
}

fn main() {
    let fifo = std::env::args().nth(1).expect("usage: kit-vptr FIFO");
    let (w, h) = std::env::var("KIT_VPTR_EXTENT")
        .ok()
        .and_then(|s| s.split_once('x').map(|(a, b)| (a.parse().unwrap(), b.parse().unwrap())))
        .unwrap_or((1920u32, 1080u32));
    let conn = Connection::connect_to_env().expect("wayland");
    let (globals, mut queue) = registry_queue_init::<S>(&conn).unwrap();
    let qh = queue.handle();
    let seat: wl_seat::WlSeat = globals.bind(&qh, 1..=7, ()).unwrap();
    let mgr: ZwlrVirtualPointerManagerV1 = globals.bind(&qh, 1..=2, ()).expect("no virtual pointer manager");
    let ptr = mgr.create_virtual_pointer(Some(&seat), &qh, ());
    let t0 = std::time::Instant::now();
    let now = || t0.elapsed().as_millis() as u32;
    queue.roundtrip(&mut S).unwrap();
    loop {
        let f = std::fs::File::open(&fifo).expect("open fifo");
        for line in std::io::BufReader::new(f).lines().map_while(Result::ok) {
            let p: Vec<&str> = line.split_whitespace().collect();
            match p.as_slice() {
                ["move", x, y] => ptr.motion_absolute(now(), x.parse().unwrap(), y.parse().unwrap(), w, h),
                ["down"] => ptr.button(now(), 0x110, wl_pointer::ButtonState::Pressed),
                ["up"] => ptr.button(now(), 0x110, wl_pointer::ButtonState::Released),
                ["click"] | ["rclick"] => {
                    let b = if p[0] == "click" { 0x110 } else { 0x111 };
                    ptr.button(now(), b, wl_pointer::ButtonState::Pressed);
                    ptr.frame();
                    ptr.button(now(), b, wl_pointer::ButtonState::Released);
                }
                ["scroll", dy] => ptr.axis(now(), wl_pointer::Axis::VerticalScroll, dy.parse().unwrap()),
                _ => eprintln!("kit-vptr: unknown command {line:?}"),
            }
            ptr.frame();
            conn.flush().unwrap();
        }
    }
}
