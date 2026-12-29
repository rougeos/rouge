//! One xdg-shell toplevel of a fixed logical size, with the fractional
//! scale and viewporter protocols when the compositor has them.

use std::os::fd::AsRawFd;

use wayland_client::{
    Connection, Dispatch, EventQueue, Proxy, QueueHandle, delegate_noop,
    globals::{GlobalListContents, registry_queue_init},
    protocol::{
        wl_buffer::{self, WlBuffer},
        wl_callback::{self, WlCallback},
        wl_compositor::WlCompositor,
        wl_registry::WlRegistry,
        wl_shm::WlShm,
        wl_shm_pool::WlShmPool,
        wl_surface::WlSurface,
    },
};
use wayland_protocols::{
    xdg::activation::v1::client::xdg_activation_v1::XdgActivationV1,
    wp::{
        fractional_scale::v1::client::{
            wp_fractional_scale_manager_v1::WpFractionalScaleManagerV1,
            wp_fractional_scale_v1::{self, WpFractionalScaleV1},
        },
        viewporter::client::{wp_viewport::WpViewport, wp_viewporter::WpViewporter},
    },
    xdg::shell::client::{
        xdg_surface::{self, XdgSurface},
        xdg_toplevel::{self, XdgToplevel},
        xdg_wm_base::{self, XdgWmBase},
    },
};

use crate::{Args, Result};

#[derive(Default)]
pub struct State {
    pub configured: bool,
    pub closed: bool,
    /// The preferred scale, in 120ths (120 = 1.0).
    pub scale120: u32,
    pub frame_done: bool,
    /// The size the compositor asked of the toplevel, 0 where it asked none.
    pub asked: (u32, u32),
    /// Buffers the compositor has released, by index (shm mode).
    pub released: Vec<bool>,
}

pub struct Window {
    pub conn: Connection,
    pub queue: EventQueue<State>,
    pub qh: QueueHandle<State>,
    pub state: State,
    pub surface: WlSurface,
    pub shm: Option<WlShm>,
    pub logical: (u32, u32),
    viewport: Option<WpViewport>,
    _frac: Option<WpFractionalScaleV1>,
    _xdg: XdgSurface,
    _toplevel: XdgToplevel,
}

impl Window {
    pub fn new(args: &Args) -> Result<Window> {
        let conn = Connection::connect_to_env().map_err(|e| format!("cannot connect to the compositor: {e}"))?;
        let (globals, queue) = registry_queue_init::<State>(&conn).map_err(|e| format!("registry: {e}"))?;
        let qh = queue.handle();
        let compositor: WlCompositor = globals.bind(&qh, 4..=6, ()).map_err(|e| format!("wl_compositor: {e}"))?;
        let wm: XdgWmBase = globals.bind(&qh, 1..=6, ()).map_err(|e| format!("xdg_wm_base: {e}"))?;
        let shm: Option<WlShm> = globals.bind(&qh, 1..=1, ()).ok();
        let frac_mgr: Option<WpFractionalScaleManagerV1> = globals.bind(&qh, 1..=1, ()).ok();
        let viewporter: Option<WpViewporter> = globals.bind(&qh, 1..=1, ()).ok();

        let surface = compositor.create_surface(&qh, ());
        // Scale only through both protocols: the buffer at the output's
        // scale, shown at the window's logical size.
        let (frac, viewport) = match (&frac_mgr, &viewporter) {
            (Some(f), Some(v)) => {
                let vp = v.get_viewport(&surface, &qh, ());
                vp.set_destination(args.width as i32, args.height as i32);
                (Some(f.get_fractional_scale(&surface, &qh, ())), Some(vp))
            }
            _ => (None, None),
        };
        println!(
            "{}: fractional scale protocol {}, viewporter {}",
            args.mode,
            if frac_mgr.is_some() { "yes" } else { "no" },
            if viewporter.is_some() { "yes" } else { "no" }
        );
        let xdg = wm.get_xdg_surface(&surface, &qh, ());
        let toplevel = xdg.get_toplevel(&qh, ());
        toplevel.set_title(format!("rouge-gfx-client {}", args.mode));
        toplevel.set_app_id(format!("rouge-gfx-{}", args.mode));
        // `still` fills the screen: its size is the compositor's to say.
        if args.mode == "still" {
            toplevel.set_fullscreen(None);
        } else {
            toplevel.set_min_size(args.width as i32, args.height as i32);
            toplevel.set_max_size(args.width as i32, args.height as i32);
        }
        // The token a launcher starts an app with, presented with the first
        // window before it has a picture, as a toolkit does (T1397).
        if args.activates {
            if let Ok(token) = std::env::var("XDG_ACTIVATION_TOKEN") {
                let activation: XdgActivationV1 = globals.bind(&qh, 1..=1, ()).map_err(|e| format!("xdg_activation_v1: {e}"))?;
                activation.activate(token, &surface);
                println!("{}: activation token presented", args.mode);
            }
        }
        surface.commit();
        let mut win = Window {
            conn,
            queue,
            qh,
            state: State { scale120: 120, ..Default::default() },
            surface,
            shm,
            logical: (args.width, args.height),
            viewport,
            _frac: frac,
            _xdg: xdg,
            _toplevel: toplevel,
        };
        while !win.state.configured {
            win.queue.blocking_dispatch(&mut win.state).map_err(|e| format!("dispatch: {e}"))?;
        }
        let (w, h) = win.state.asked;
        if args.mode == "still" && w > 0 && h > 0 {
            win.logical = (w, h);
            if let Some(vp) = &win.viewport {
                vp.set_destination(w as i32, h as i32);
            }
        }
        Ok(win)
    }

    /// The scale the buffer is drawn at.
    pub fn scale(&self) -> f64 {
        if self.viewport.is_some() { self.state.scale120 as f64 / 120.0 } else { 1.0 }
    }

    /// The buffer's size in pixels.
    pub fn buffer_size(&self) -> (u32, u32) {
        let s = self.scale();
        (((self.logical.0 as f64) * s).round() as u32, ((self.logical.1 as f64) * s).round() as u32)
    }

    pub fn display_ptr(&self) -> *mut std::ffi::c_void {
        self.conn.backend().display_ptr() as *mut _
    }

    pub fn surface_ptr(&self) -> *mut std::ffi::c_void {
        self.surface.id().as_ptr() as *mut _
    }

    /// Reads and handles whatever events have arrived, waiting at most
    /// `timeout_ms` for the first (0: do not wait).
    pub fn dispatch_timeout(&mut self, timeout_ms: i32) -> Result<()> {
        self.conn.flush().ok();
        if let Some(guard) = self.queue.prepare_read() {
            let mut pfd = libc::pollfd { fd: guard.connection_fd().as_raw_fd(), events: libc::POLLIN, revents: 0 };
            let r = unsafe { libc::poll(&mut pfd, 1, timeout_ms) };
            if r > 0 {
                if let Err(e) = guard.read() {
                    if !matches!(e, wayland_client::backend::WaylandError::Io(ref io) if io.kind() == std::io::ErrorKind::WouldBlock) {
                        return Err(format!("reading events: {e}"));
                    }
                }
            }
        }
        self.queue.dispatch_pending(&mut self.state).map_err(|e| format!("dispatch: {e}"))?;
        Ok(())
    }

    /// Asks for a frame callback for the next commit.
    pub fn request_frame(&mut self) {
        self.state.frame_done = false;
        self.surface.frame(&self.qh, ());
    }
}

impl Dispatch<WlRegistry, GlobalListContents> for State {
    fn event(_: &mut Self, _: &WlRegistry, _: <WlRegistry as Proxy>::Event, _: &GlobalListContents, _: &Connection, _: &QueueHandle<Self>) {}
}

delegate_noop!(State: WlCompositor);
delegate_noop!(State: ignore WlSurface);
delegate_noop!(State: ignore WlShm);
delegate_noop!(State: WlShmPool);
delegate_noop!(State: WpViewporter);
delegate_noop!(State: WpViewport);
delegate_noop!(State: WpFractionalScaleManagerV1);
delegate_noop!(State: XdgActivationV1);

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
        match ev {
            xdg_toplevel::Event::Close => st.closed = true,
            xdg_toplevel::Event::Configure { width, height, .. } => st.asked = (width.max(0) as u32, height.max(0) as u32),
            _ => {}
        }
    }
}

impl Dispatch<WlCallback, ()> for State {
    fn event(st: &mut Self, _: &WlCallback, ev: wl_callback::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        if let wl_callback::Event::Done { .. } = ev {
            st.frame_done = true;
        }
    }
}

impl Dispatch<WlBuffer, usize> for State {
    fn event(st: &mut Self, _: &WlBuffer, ev: wl_buffer::Event, idx: &usize, _: &Connection, _: &QueueHandle<Self>) {
        if let wl_buffer::Event::Release = ev {
            if let Some(r) = st.released.get_mut(*idx) {
                *r = true;
            }
        }
    }
}

impl Dispatch<WpFractionalScaleV1, ()> for State {
    fn event(st: &mut Self, _: &WpFractionalScaleV1, ev: wp_fractional_scale_v1::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        if let wp_fractional_scale_v1::Event::PreferredScale { scale } = ev {
            st.scale120 = scale;
        }
    }
}
