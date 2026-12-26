//! For test/scanout-check.py: a window over the whole screen whose picture is in the card's memory
//! (a dumb buffer handed over by linux-dmabuf), drawn again at each frame callback.
//! `scanout-probe CARD FRAMES [window] [maximized] [rgb565]`: `window` is an ordinary window of
//! 400x300 instead, `maximized` a maximized one, `rgb565` pictures of 16 bits. Lines on its input: `menu` and `menu-gone` (a popup of
//! the window), `second` and `second-gone` (an ordinary window of the same app's), `wider` (from
//! now on, pictures whose rows lie farther apart), `plain` and `full` (out of fullscreen and into
//! it, its pictures as they were).

use std::{
    io::BufRead,
    os::fd::{AsFd, BorrowedFd, FromRawFd, OwnedFd},
};

use smithay::reexports::drm::{self, buffer::Buffer as _, control::Device as _};
use wayland_client::{
    Connection, Dispatch, QueueHandle, delegate_noop,
    globals::{GlobalListContents, registry_queue_init},
    protocol::{wl_buffer::WlBuffer, wl_callback::{self, WlCallback}, wl_compositor::WlCompositor, wl_registry::WlRegistry, wl_shm::{self, WlShm}, wl_shm_pool::WlShmPool, wl_surface::WlSurface},
};
use wayland_protocols::{
    wp::linux_dmabuf::zv1::client::{zwp_linux_buffer_params_v1::{self, ZwpLinuxBufferParamsV1}, zwp_linux_dmabuf_v1::ZwpLinuxDmabufV1, zwp_linux_dmabuf_feedback_v1::{self, ZwpLinuxDmabufFeedbackV1}},
    xdg::shell::client::{xdg_popup::XdgPopup, xdg_positioner::XdgPositioner, xdg_surface::{self, XdgSurface}, xdg_toplevel::{self, XdgToplevel}, xdg_wm_base::{self, XdgWmBase}},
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
    /// The popup's or the second window's, waiting for its first configure to be given a picture.
    menu: Option<(WlSurface, WlBuffer)>,
}

/// A popup's picture: 200x120 of one color.
fn menu_buffer(shm: &WlShm, qh: &QueueHandle<State>) -> WlBuffer {
    let bytes = 200 * 120 * 4;
    // SAFETY: a new descriptor of ours, checked before it is owned.
    let fd = unsafe {
        let fd = libc::memfd_create(c"menu".as_ptr(), libc::MFD_CLOEXEC);
        assert!(fd >= 0 && libc::ftruncate(fd, bytes) == 0, "memfd");
        OwnedFd::from_raw_fd(fd)
    };
    let pool = shm.create_pool(fd.as_fd(), bytes as i32, qh, ());
    pool.create_buffer(0, 200, 120, 800, wl_shm::Format::Argb8888, qh, ())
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
    let shell = wm.get_xdg_surface(&surface, &qh, false);
    let toplevel = shell.get_toplevel(&qh, ());
    let is_window = args.iter().any(|a| a == "window");
    if args.iter().any(|a| a == "maximized") {
        toplevel.set_maximized();
    } else if !is_window {
        toplevel.set_fullscreen(None);
    }
    let (format, bpp) = match args.iter().any(|a| a == "rgb565") {
        true => (drm::buffer::DrmFourcc::Rgb565, 16),
        false => (drm::buffer::DrmFourcc::Xrgb8888, 32),
    };
    let shm: WlShm = globals.bind(&qh, 1..=1, ()).expect("wl_shm");
    let (send, orders) = std::sync::mpsc::channel::<String>();
    std::thread::spawn(move || std::io::stdin().lock().lines().map_while(Result::ok).try_for_each(|l| send.send(l)));
    surface.commit();
    let mut state = State::default();
    while !(state.configured && (is_window || state.size.0 > 0)) {
        queue.blocking_dispatch(&mut state).expect("dispatch");
    }
    let (w, h) = if is_window { (400, 300) } else { state.size };
    println!("size {w}x{h}");
    // `extra`: columns of the buffer beyond the picture, so that its rows lie farther apart.
    let make = |shade: u8, extra: i32| {
        let mut db = card.create_dumb_buffer(((w + extra) as u32, h as u32), format, bpp).expect("dumb buffer");
        let pitch = db.pitch();
        card.map_dumb_buffer(&mut db).expect("map").fill(shade);
        let fd = card.buffer_to_prime_fd(db.handle(), drm::CLOEXEC | drm::RDWR).expect("prime fd");
        let file = std::fs::File::from(fd.try_clone().expect("clone"));
        println!("buffer inode {}", std::os::unix::fs::MetadataExt::ino(&file.metadata().expect("stat")));
        let params = dmabuf.create_params(&qh, ());
        params.add(fd.as_fd(), 0, 0, pitch, 0, 0);
        let buffer = params.create_immed(w, h, format as u32, zwp_linux_buffer_params_v1::Flags::empty(), &qh, ());
        conn.flush().expect("flush");
        buffer
    };
    let mut buffers = [make(0x40, 0), make(0x80, 0)];
    let mut menu: Option<(XdgPopup, XdgSurface, WlSurface)> = None;
    let mut second: Option<(XdgToplevel, XdgSurface, WlSurface)> = None;
    for f in 0..frames {
        while let Ok(order) = orders.try_recv() {
            match order.as_str() {
                "wider" => buffers = [make(0x50, 64), make(0x90, 64)],
                "plain" => toplevel.unset_fullscreen(),
                "full" => toplevel.set_fullscreen(None),
                "menu" => {
                    let child = compositor.create_surface(&qh, ());
                    let at: XdgPositioner = wm.create_positioner(&qh, ());
                    at.set_size(200, 120);
                    at.set_anchor_rect(100, 100, 1, 1);
                    let role = wm.get_xdg_surface(&child, &qh, true);
                    let popup = role.get_popup(Some(&shell), &at, &qh, ());
                    child.commit();
                    state.menu = Some((child.clone(), menu_buffer(&shm, &qh)));
                    menu = Some((popup, role, child));
                }
                "second" => {
                    let other = compositor.create_surface(&qh, ());
                    let role = wm.get_xdg_surface(&other, &qh, true);
                    let top = role.get_toplevel(&qh, ());
                    other.commit();
                    state.menu = Some((other.clone(), menu_buffer(&shm, &qh)));
                    second = Some((top, role, other));
                }
                "second-gone" => {
                    if let Some((top, role, other)) = second.take() {
                        top.destroy();
                        role.destroy();
                        other.destroy();
                    }
                }
                "menu-gone" => {
                    if let Some((popup, role, child)) = menu.take() {
                        popup.destroy();
                        role.destroy();
                        child.destroy();
                    }
                }
                other => println!("unknown order {other}"),
            }
        }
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

// The bool: whether it is the popup's or the second window's, given a small picture.
impl Dispatch<XdgSurface, bool> for State {
    fn event(s: &mut Self, surface: &XdgSurface, e: xdg_surface::Event, is_menu: &bool, _: &Connection, _: &QueueHandle<Self>) {
        if let xdg_surface::Event::Configure { serial } = e {
            surface.ack_configure(serial);
            s.configured = true;
            // The popup's first configure: it has its picture now.
            if *is_menu
                && let Some((child, buffer)) = s.menu.take()
            {
                child.attach(Some(&buffer), 0, 0);
                child.commit();
            }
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
delegate_noop!(State: ignore WlShm);
delegate_noop!(State: ignore WlShmPool);
delegate_noop!(State: ignore XdgPositioner);
delegate_noop!(State: ignore XdgPopup);
delegate_noop!(State: ignore WlSurface);
delegate_noop!(State: ignore WlBuffer);
delegate_noop!(State: ignore ZwpLinuxDmabufV1);
delegate_noop!(State: ignore ZwpLinuxBufferParamsV1);
