//! A trial of T1567, not for landing: a window over the whole screen whose picture is in the
//! card's memory (a dumb buffer handed over by linux-dmabuf), drawn again at each frame callback.
//! `scanout-probe CARD FRAMES`.

use std::os::fd::{AsFd, BorrowedFd};

use smithay::reexports::drm::{self, buffer::Buffer as _, control::Device as _};
use wayland_client::{
    Connection, Dispatch, QueueHandle, delegate_noop,
    globals::{GlobalListContents, registry_queue_init},
    protocol::{wl_buffer::WlBuffer, wl_callback::{self, WlCallback}, wl_compositor::WlCompositor, wl_registry::WlRegistry, wl_surface::WlSurface},
};
use wayland_protocols::{
    wp::linux_dmabuf::zv1::client::{zwp_linux_buffer_params_v1::{self, ZwpLinuxBufferParamsV1}, zwp_linux_dmabuf_v1::ZwpLinuxDmabufV1, zwp_linux_dmabuf_feedback_v1::{self, ZwpLinuxDmabufFeedbackV1}},
    xdg::shell::client::{xdg_surface::{self, XdgSurface}, xdg_toplevel::{self, XdgToplevel}, xdg_wm_base::{self, XdgWmBase}},
};

struct Card(std::fs::File);
impl AsFd for Card {
    fn as_fd(&self) -> BorrowedFd<'_> {
        self.0.as_fd()
    }
}
impl drm::Device for Card {}
impl drm::control::Device for Card {}

#[derive(Default)]
struct State {
    size: (i32, i32),
    configured: bool,
    frames: u32,
    scanout: bool,
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let card = Card(std::fs::OpenOptions::new().read(true).write(true).open(&args[1]).expect("the card"));
    let frames: u32 = args[2].parse().unwrap();
    let conn = Connection::connect_to_env().expect("connect");
    let (globals, mut queue) = registry_queue_init::<State>(&conn).expect("registry");
    let qh = queue.handle();
    let compositor: WlCompositor = globals.bind(&qh, 4..=6, ()).expect("wl_compositor");
    let wm: XdgWmBase = globals.bind(&qh, 1..=6, ()).expect("xdg_wm_base");
    let dmabuf: ZwpLinuxDmabufV1 = globals.bind(&qh, 3..=3, ()).expect("zwp_linux_dmabuf_v1 (not offered)");
    let surface = compositor.create_surface(&qh, ());
    let own: ZwpLinuxDmabufV1 = globals.bind(&qh, 4..=4, ()).expect("zwp_linux_dmabuf_v1 version 4");
    let _advice = own.get_surface_feedback(&surface, &qh, ());
    let toplevel = wm.get_xdg_surface(&surface, &qh, ()).get_toplevel(&qh, ());
    toplevel.set_fullscreen(None);
    surface.commit();
    let mut state = State::default();
    while !state.configured {
        queue.blocking_dispatch(&mut state).expect("dispatch");
    }
    let (w, h) = state.size;
    println!("size {w}x{h}");
    let buffers: Vec<WlBuffer> = [0x40u8, 0x80]
        .iter()
        .map(|shade| {
            let mut db = card.create_dumb_buffer((w as u32, h as u32), drm::buffer::DrmFourcc::Xrgb8888, 32).expect("dumb buffer");
            let pitch = db.pitch();
            card.map_dumb_buffer(&mut db).expect("map").fill(*shade);
            let fd = card.buffer_to_prime_fd(db.handle(), drm::CLOEXEC | drm::RDWR).expect("prime fd");
            let file = std::fs::File::from(fd.try_clone().expect("clone"));
            println!("buffer inode {}", std::os::unix::fs::MetadataExt::ino(&file.metadata().expect("stat")));
            let params = dmabuf.create_params(&qh, ());
            params.add(fd.as_fd(), 0, 0, pitch, 0, 0);
            let buffer = params.create_immed(w, h, drm::buffer::DrmFourcc::Xrgb8888 as u32, zwp_linux_buffer_params_v1::Flags::empty(), &qh, ());
            conn.flush().expect("flush");
            buffer
        })
        .collect();
    for f in 0..frames {
        let before = state.frames;
        surface.attach(Some(&buffers[f as usize % 2]), 0, 0);
        surface.damage_buffer(0, 0, w, h);
        surface.frame(&qh, ());
        surface.commit();
        while state.frames == before {
            queue.blocking_dispatch(&mut state).expect("dispatch");
        }
    }
    println!("ok {frames}");
}

impl Dispatch<XdgSurface, ()> for State {
    fn event(s: &mut Self, surface: &XdgSurface, e: xdg_surface::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        if let xdg_surface::Event::Configure { serial } = e {
            surface.ack_configure(serial);
            s.configured = s.size.0 > 0;
        }
    }
}
impl Dispatch<XdgToplevel, ()> for State {
    fn event(s: &mut Self, _: &XdgToplevel, e: xdg_toplevel::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        if let xdg_toplevel::Event::Configure { width, height, .. } = e {
            s.size = (width, height);
        }
    }
}
impl Dispatch<XdgWmBase, ()> for State {
    fn event(_: &mut Self, wm: &XdgWmBase, e: xdg_wm_base::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        if let xdg_wm_base::Event::Ping { serial } = e {
            wm.pong(serial);
        }
    }
}
impl Dispatch<WlCallback, ()> for State {
    fn event(s: &mut Self, _: &WlCallback, e: wl_callback::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        if let wl_callback::Event::Done { .. } = e {
            s.frames += 1;
        }
    }
}
impl Dispatch<WlRegistry, GlobalListContents> for State {
    fn event(_: &mut Self, _: &WlRegistry, _: <WlRegistry as wayland_client::Proxy>::Event, _: &GlobalListContents, _: &Connection, _: &QueueHandle<Self>) {}
}
impl Dispatch<ZwpLinuxDmabufFeedbackV1, ()> for State {
    fn event(s: &mut Self, _: &ZwpLinuxDmabufFeedbackV1, e: zwp_linux_dmabuf_feedback_v1::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        match e {
            zwp_linux_dmabuf_feedback_v1::Event::TrancheFlags { flags } => s.scanout |= format!("{flags:?}").contains("Scanout"),
            zwp_linux_dmabuf_feedback_v1::Event::Done => {
                println!("advice: scanout tranche {}", s.scanout);
                s.scanout = false;
            }
            _ => {}
        }
    }
}
delegate_noop!(State: ignore WlCompositor);
delegate_noop!(State: ignore WlSurface);
delegate_noop!(State: ignore WlBuffer);
delegate_noop!(State: ignore ZwpLinuxDmabufV1);
delegate_noop!(State: ignore ZwpLinuxBufferParamsV1);
