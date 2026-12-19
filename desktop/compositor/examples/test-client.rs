//! A small Wayland client for the compositor's check: one xdg-shell window
//! of a given size, filled with one colour from shared memory, drawn once.
//! It then only answers the compositor (pings, configures) until it is
//! killed or closed, so an idle desktop with it open must draw nothing.
//! With `animate`, it commits again at every frame callback and prints
//! `frame N` for each, so a check can see that frames keep coming.
//!
//!   test-client WIDTH HEIGHT RRGGBB [TITLE] [animate]

use std::os::fd::{AsFd, FromRawFd, OwnedFd};

use wayland_client::{
    Connection, Dispatch, QueueHandle, delegate_noop,
    globals::{GlobalListContents, registry_queue_init},
    protocol::{
        wl_buffer::WlBuffer, wl_callback::{self, WlCallback}, wl_compositor::WlCompositor, wl_registry::WlRegistry, wl_shm, wl_shm::WlShm,
        wl_shm_pool::WlShmPool, wl_surface::WlSurface,
    },
};
use wayland_protocols::xdg::shell::client::{
    xdg_surface::{self, XdgSurface},
    xdg_toplevel::{self, XdgToplevel},
    xdg_wm_base::{self, XdgWmBase},
};

#[derive(Default)]
struct State {
    configured: bool,
    closed: bool,
    frames: u64,
    redraw: Option<(WlSurface, WlBuffer, i32, i32)>,
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 4 {
        eprintln!("usage: test-client WIDTH HEIGHT RRGGBB [TITLE]");
        std::process::exit(2);
    }
    let (w, h): (i32, i32) = (args[1].parse().unwrap(), args[2].parse().unwrap());
    let rgb = u32::from_str_radix(&args[3], 16).expect("colour as RRGGBB");
    let title = args.get(4).cloned().unwrap_or_else(|| "rouge test client".into());
    let animate = args.get(5).is_some_and(|a| a == "animate");

    let conn = Connection::connect_to_env().expect("connect to the compositor");
    let (globals, mut queue) = registry_queue_init::<State>(&conn).expect("registry");
    let qh = queue.handle();
    let compositor: WlCompositor = globals.bind(&qh, 4..=6, ()).expect("wl_compositor");
    let wm: XdgWmBase = globals.bind(&qh, 1..=6, ()).expect("xdg_wm_base");
    let shm: WlShm = globals.bind(&qh, 1..=1, ()).expect("wl_shm");

    let surface = compositor.create_surface(&qh, ());
    let xdg = wm.get_xdg_surface(&surface, &qh, ());
    let toplevel = xdg.get_toplevel(&qh, ());
    toplevel.set_title(title);
    toplevel.set_app_id("org.rouge.CompositorTest".into());
    surface.commit();
    let mut state = State::default();
    while !state.configured {
        queue.blocking_dispatch(&mut state).expect("dispatch");
    }

    // One XRGB8888 buffer in a memfd.
    let stride = w * 4;
    let len = (stride * h) as usize;
    let fd = unsafe { libc::memfd_create(c"rouge-test-client".as_ptr(), libc::MFD_CLOEXEC) };
    assert!(fd >= 0, "memfd_create");
    let fd = unsafe { OwnedFd::from_raw_fd(fd) };
    let mut data = Vec::with_capacity(len);
    for _ in 0..(w * h) {
        data.extend_from_slice(&(rgb | 0xff00_0000).to_le_bytes());
    }
    let file = std::fs::File::from(fd);
    std::io::Write::write_all(&mut &file, &data).expect("fill");
    let pool = shm.create_pool(file.as_fd(), len as i32, &qh, ());
    let buffer = pool.create_buffer(0, w, h, stride, wl_shm::Format::Xrgb8888, &qh, ());
    surface.attach(Some(&buffer), 0, 0);
    surface.damage_buffer(0, 0, w, h);
    if animate {
        surface.frame(&qh, ());
        state.redraw = Some((surface.clone(), buffer.clone(), w, h));
    }
    surface.commit();
    conn.flush().ok();
    println!("test-client: drew {w}x{h} #{:06x}", rgb);

    while !state.closed {
        if queue.blocking_dispatch(&mut state).is_err() {
            break;
        }
    }
}

impl Dispatch<WlRegistry, GlobalListContents> for State {
    fn event(_: &mut Self, _: &WlRegistry, _: wayland_client::protocol::wl_registry::Event, _: &GlobalListContents, _: &Connection, _: &QueueHandle<Self>) {}
}

delegate_noop!(State: WlCompositor);

impl Dispatch<WlCallback, ()> for State {
    fn event(st: &mut Self, _: &WlCallback, ev: wl_callback::Event, _: &(), _: &Connection, qh: &QueueHandle<Self>) {
        if let wl_callback::Event::Done { .. } = ev {
            st.frames += 1;
            println!("frame {}", st.frames);
            if let Some((surface, buffer, w, h)) = &st.redraw {
                surface.attach(Some(buffer), 0, 0);
                surface.damage_buffer(0, 0, *w, *h);
                surface.frame(qh, ());
                surface.commit();
            }
        }
    }
}
delegate_noop!(State: ignore WlSurface);
delegate_noop!(State: ignore WlShm);
delegate_noop!(State: WlShmPool);
delegate_noop!(State: ignore WlBuffer);

impl Dispatch<XdgWmBase, ()> for State {
    fn event(_: &mut Self, wm: &XdgWmBase, ev: xdg_wm_base::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        if let xdg_wm_base::Event::Ping { serial } = ev {
            wm.pong(serial);
        }
    }
}

impl Dispatch<XdgSurface, ()> for State {
    fn event(st: &mut Self, s: &XdgSurface, ev: xdg_surface::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        if let xdg_surface::Event::Configure { serial } = ev {
            s.ack_configure(serial);
            st.configured = true;
        }
    }
}

impl Dispatch<XdgToplevel, ()> for State {
    fn event(st: &mut Self, _: &XdgToplevel, ev: xdg_toplevel::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        if let xdg_toplevel::Event::Close = ev {
            st.closed = true;
        }
    }
}
