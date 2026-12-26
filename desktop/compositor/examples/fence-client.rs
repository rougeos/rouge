//! A trial of T1573, not for landing: a window whose pictures are in vgem's memory and are
//! finished some time after they are handed over. `fence-client CARD MILLIS`: at each frame
//! callback a picture is filled red, given a write fence, and committed; MILLIS later it is filled
//! green and the fence signaled. So red on the screen is a picture taken unfinished.

use std::os::fd::{AsFd, AsRawFd, BorrowedFd};

use smithay::reexports::drm::{self, buffer::Buffer as _, control::Device as _};
use wayland_client::{
    Connection, Dispatch, QueueHandle, delegate_noop,
    globals::{GlobalListContents, registry_queue_init},
    protocol::{wl_buffer::WlBuffer, wl_callback::{self, WlCallback}, wl_compositor::WlCompositor, wl_registry::WlRegistry, wl_surface::WlSurface},
};
use wayland_protocols::{
    wp::linux_dmabuf::zv1::client::{zwp_linux_buffer_params_v1::{self, ZwpLinuxBufferParamsV1}, zwp_linux_dmabuf_v1::ZwpLinuxDmabufV1},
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
    configured: bool,
    frames: u64,
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let card = Card(std::fs::OpenOptions::new().read(true).write(true).open(&args[1]).expect("the card"));
    // Less than 0: no fence, a picture finished at its commit.
    let late: i64 = args[2].parse().unwrap();
    let (w, h) = (400u32, 300u32);
    let conn = Connection::connect_to_env().expect("connect");
    let (globals, mut queue) = registry_queue_init::<State>(&conn).expect("registry");
    let qh = queue.handle();
    let compositor: WlCompositor = globals.bind(&qh, 4..=6, ()).expect("wl_compositor");
    let wm: XdgWmBase = globals.bind(&qh, 1..=6, ()).expect("xdg_wm_base");
    let dmabuf: ZwpLinuxDmabufV1 = globals.bind(&qh, 3..=4, ()).expect("zwp_linux_dmabuf_v1 (not offered)");
    let surface = compositor.create_surface(&qh, ());
    let shell = wm.get_xdg_surface(&surface, &qh, ());
    let top = shell.get_toplevel(&qh, ());
    top.set_app_id("org.rouge.FenceTrial".into());
    surface.commit();
    let mut state = State::default();
    while !state.configured {
        queue.blocking_dispatch(&mut state).expect("dispatch");
    }
    let mut buffers: Vec<_> = (0..3)
        .map(|_| {
            let db = card.create_dumb_buffer((w, h), drm::buffer::DrmFourcc::Xrgb8888, 32).expect("dumb buffer");
            let fd = card.buffer_to_prime_fd(db.handle(), drm::CLOEXEC | drm::RDWR).expect("prime fd");
            let params = dmabuf.create_params(&qh, ());
            params.add(fd.as_fd(), 0, 0, db.pitch(), 0, 0);
            let buffer = params.create_immed(w as i32, h as i32, drm::buffer::DrmFourcc::Xrgb8888 as u32, zwp_linux_buffer_params_v1::Flags::empty(), &qh, ());
            (db, buffer)
        })
        .collect();
    #[allow(clippy::chunks_exact_to_as_chunks)]
    let fill = |db: &mut drm::control::dumbbuffer::DumbBuffer, color: u32| {
        let mut map = card.map_dumb_buffer(db).expect("map");
        for p in map.chunks_exact_mut(4) {
            p.copy_from_slice(&color.to_le_bytes());
        }
    };
    for f in 0.. {
        let (db, buffer) = &mut buffers[f % 3];
        fill(db, 0xffff0000);
        if late < 0 {
            let before = state.frames;
            surface.attach(Some(buffer), 0, 0);
            surface.damage_buffer(0, 0, w as i32, h as i32);
            surface.frame(&qh, ());
            surface.commit();
            while state.frames == before {
                queue.blocking_dispatch(&mut state).expect("dispatch");
            }
            continue;
        }
        // DRM_IOCTL_VGEM_FENCE_ATTACH: handle, VGEM_FENCE_WRITE, the fence, padding.
        let mut attach = [u32::from(db.handle()), 1, 0, 0];
        // SAFETY: the ioctl reads and writes the 16 bytes of the array.
        let r = unsafe { libc::ioctl(card.0.as_raw_fd(), 0xC010_6441u64 as _, attach.as_mut_ptr()) };
        assert_eq!(r, 0, "attach: {}", std::io::Error::last_os_error());
        let before = state.frames;
        surface.attach(Some(buffer), 0, 0);
        surface.damage_buffer(0, 0, w as i32, h as i32);
        surface.frame(&qh, ());
        surface.commit();
        conn.flush().expect("flush");
        std::thread::sleep(std::time::Duration::from_millis(late as u64));
        fill(db, 0xff00ff00);
        // DRM_IOCTL_VGEM_FENCE_SIGNAL: the fence, no flags.
        let signal = [attach[2], 0];
        // SAFETY: the ioctl reads the 8 bytes of the array.
        let r = unsafe { libc::ioctl(card.0.as_raw_fd(), 0x4008_6442u64 as _, signal.as_ptr()) };
        assert_eq!(r, 0, "signal: {}", std::io::Error::last_os_error());
        while state.frames == before {
            queue.blocking_dispatch(&mut state).expect("dispatch");
        }
    }
}

impl Dispatch<XdgSurface, ()> for State {
    fn event(s: &mut Self, surface: &XdgSurface, e: xdg_surface::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        if let xdg_surface::Event::Configure { serial } = e {
            surface.ack_configure(serial);
            s.configured = true;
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
delegate_noop!(State: ignore WlCompositor);
delegate_noop!(State: ignore XdgToplevel);
delegate_noop!(State: ignore WlSurface);
delegate_noop!(State: ignore WlBuffer);
delegate_noop!(State: ignore ZwpLinuxDmabufV1);
delegate_noop!(State: ignore ZwpLinuxBufferParamsV1);
