//! A small client that holds the pointer, for the check's step `pointer_hold` (T1672): one
//! window, `zwp_pointer_constraints_v1` and `zwp_relative_pointer_v1`.
//!
//! It takes one command a line on its stdin, and prints every event it is sent as a line of its
//! own as it comes, `! NAME ARGS`; a command is answered `= WORD`. `sync` answers after two round
//! trips, so that whatever the compositor's loop did after the last request is in by then.
//!
//!   window W H [unasked]        map a window; unasked: without the token of PROBE_CONTROL
//!   full W H                      its window over the whole screen, drawn at W by H
//!   dialog W H                  a modal dialog of the window's
//!   popup                       a menu with a grab, by the last press
//!   sub X Y W H                 a surface of the window's own on it
//!   lock keep|once [X Y W H]    lock_pointer on the window (`lock-sub`: on the sub's surface),
//!   confine keep|once [X Y W H]   persistent or oneshot, with a region
//!   free                        destroy the constraint
//!   region X Y W H [X Y W H ..] | region none
//!   size W H                    the window's picture at another size
//!   submove X Y                 the sub's surface elsewhere on the window
//!   shape                       the default cursor, by wp_cursor_shape_v1
//!   second W H                  another window of the client's
//!   unpop | sub-unmap           the menu gone; the sub's surface off the screen
//!   drag                        a drag of the app's own, by the last press
//!   framed                      the next window asks for the compositor's frame
//! `HOLD_MAPS`: a file it maps before it connects, as a program has its toolkit's library.
//!   hint X Y                    the lock's cursor position hint, committed
//!   nocursor                    set_cursor with no surface
//!   minimize | unmap | nap MS | sync | quit

use std::io::Write;
use std::os::fd::{AsFd, AsRawFd, FromRawFd, OwnedFd};

use wayland_client::{
    Connection, Dispatch, EventQueue, QueueHandle, delegate_noop,
    globals::{GlobalList, GlobalListContents, registry_queue_init},
    protocol::{
        wl_buffer::WlBuffer, wl_compositor::WlCompositor, wl_data_device::WlDataDevice, wl_data_device_manager::WlDataDeviceManager, wl_keyboard, wl_pointer, wl_region::WlRegion, wl_registry::WlRegistry, wl_seat::WlSeat,
        wl_shm, wl_shm::WlShm, wl_shm_pool::WlShmPool, wl_subcompositor::WlSubcompositor, wl_subsurface::WlSubsurface, wl_surface::WlSurface,
    },
};
use wayland_protocols::{
    wp::{
        cursor_shape::v1::client::{
            wp_cursor_shape_device_v1::{Shape, WpCursorShapeDeviceV1},
            wp_cursor_shape_manager_v1::WpCursorShapeManagerV1,
        },
        pointer_constraints::zv1::client::{
            zwp_confined_pointer_v1::{self, ZwpConfinedPointerV1},
            zwp_locked_pointer_v1::{self, ZwpLockedPointerV1},
            zwp_pointer_constraints_v1::{Lifetime, ZwpPointerConstraintsV1},
        },
        relative_pointer::zv1::client::{
            zwp_relative_pointer_manager_v1::ZwpRelativePointerManagerV1,
            zwp_relative_pointer_v1::{self, ZwpRelativePointerV1},
        },
    },
    xdg::{
        activation::v1::client::xdg_activation_v1::XdgActivationV1,
        dialog::v1::client::{xdg_dialog_v1::XdgDialogV1, xdg_wm_dialog_v1::XdgWmDialogV1},
        decoration::zv1::client::{
            zxdg_decoration_manager_v1::ZxdgDecorationManagerV1,
            zxdg_toplevel_decoration_v1::{Mode, ZxdgToplevelDecorationV1},
        },
        shell::client::{
            xdg_popup::{self, XdgPopup},
            xdg_positioner::XdgPositioner,
            xdg_surface::{self, XdgSurface},
            xdg_toplevel::XdgToplevel,
            xdg_wm_base::{self, XdgWmBase},
        },
    },
};

fn say(line: std::fmt::Arguments) {
    let mut out = std::io::stdout().lock();
    let _ = writeln!(out, "{line}");
    let _ = out.flush();
}

#[derive(Default)]
struct State {
    configured: bool,
    entered: u32,
    pressed: u32,
    is_framed: bool,
}

struct Window {
    surface: WlSurface,
    xdg: XdgSurface,
    toplevel: Option<XdgToplevel>,
}

enum Constraint {
    Locked(ZwpLockedPointerV1),
    Confined(ZwpConfinedPointerV1),
}

struct Client {
    state: State,
    queue: EventQueue<State>,
    qh: QueueHandle<State>,
    globals: GlobalList,
    compositor: WlCompositor,
    wm: XdgWmBase,
    shm: WlShm,
    seat: WlSeat,
    pointer: wl_pointer::WlPointer,
    window: Option<Window>,
    sub: Option<(WlSurface, WlSubsurface)>,
    constraint: Option<(Constraint, WlSurface)>,
    /// What stays alive for as long as the client does.
    kept: Vec<Window>,
    popup: Option<XdgPopup>,
    dialog: Option<XdgDialogV1>,
}

impl Client {
    fn buffer(&self, w: i32, h: i32, rgb: u32) -> WlBuffer {
        let stride = w * 4;
        let len = (stride * h) as usize;
        let fd = unsafe { libc::memfd_create(c"rouge-hold-client".as_ptr(), libc::MFD_CLOEXEC) };
        assert!(fd >= 0, "memfd_create");
        let file = std::fs::File::from(unsafe { OwnedFd::from_raw_fd(fd) });
        let data: Vec<u8> = (0..w * h).flat_map(|_| (rgb | 0xff00_0000).to_le_bytes()).collect();
        (&file).write_all(&data).expect("fill");
        let pool = self.shm.create_pool(file.as_fd(), len as i32, &self.qh, ());
        let buffer = pool.create_buffer(0, w, h, stride, wl_shm::Format::Xrgb8888, &self.qh, ());
        pool.destroy();
        buffer
    }

    fn draw(&self, surface: &WlSurface, w: i32, h: i32, rgb: u32) {
        surface.attach(Some(&self.buffer(w, h, rgb)), 0, 0);
        surface.damage_buffer(0, 0, w, h);
        surface.commit();
    }

    fn roundtrip(&mut self) {
        self.queue.roundtrip(&mut self.state).expect("roundtrip");
    }

    fn configured(&mut self, surface: &WlSurface) {
        self.state.configured = false;
        surface.commit();
        while !self.state.configured {
            self.queue.blocking_dispatch(&mut self.state).expect("dispatch");
        }
    }

    /// The token of a press, as the check's probe takes it: the window opens as one asked for.
    fn asked_for(&self, surface: &WlSurface) {
        let Some(path) = std::env::var_os("PROBE_CONTROL") else { return };
        let token = || {
            let mut s = std::os::unix::net::UnixStream::connect(path).ok()?;
            s.write_all(b"{\"cmd\":\"test_token\"}\n").ok()?;
            let mut line = String::new();
            std::io::BufRead::read_line(&mut std::io::BufReader::new(s), &mut line).ok()?;
            let answer: serde_json::Value = serde_json::from_str(&line).ok()?;
            Some(answer["token"].as_str()?.to_string())
        };
        let Some(token) = token() else { return };
        let act: XdgActivationV1 = self.globals.bind(&self.qh, 1..=1, ()).expect("xdg_activation_v1");
        act.activate(token, surface);
        act.destroy();
    }

    fn toplevel(&mut self, w: i32, h: i32, parent: Option<&XdgToplevel>, is_asked: bool) -> Window {
        let surface = self.compositor.create_surface(&self.qh, ());
        let xdg = self.wm.get_xdg_surface(&surface, &self.qh, ());
        let toplevel = xdg.get_toplevel(&self.qh, ());
        toplevel.set_app_id("org.rouge.Hold".into());
        toplevel.set_title("hold".into());
        if let Some(parent) = parent {
            toplevel.set_parent(Some(parent));
            let m: XdgWmDialogV1 = self.globals.bind(&self.qh, 1..=1, ()).expect("xdg_wm_dialog_v1");
            let dialog = m.get_xdg_dialog(&toplevel, &self.qh, ());
            dialog.set_modal();
            self.dialog = Some(dialog);
        }
        if self.state.is_framed {
            let m: ZxdgDecorationManagerV1 = self.globals.bind(&self.qh, 1..=1, ()).expect("zxdg_decoration_manager_v1");
            m.get_toplevel_decoration(&toplevel, &self.qh, ()).set_mode(Mode::ServerSide);
        }
        self.configured(&surface);
        self.draw(&surface, w, h, 0x3344aa);
        if is_asked {
            self.asked_for(&surface);
        }
        Window { surface, xdg, toplevel: Some(toplevel) }
    }

    fn command(&mut self, line: &str) -> String {
        let words: Vec<&str> = line.split_whitespace().collect();
        let n = |i: usize| -> i32 { words[i].parse().expect("a number") };
        match words.as_slice() {
            ["window", rest @ ..] => {
                let window = self.toplevel(n(1), n(2), None, !rest.contains(&"unasked"));
                self.window = Some(window);
            }
            // Its window over the whole screen, drawn at W by H.
            ["full", ..] => {
                let window = self.window.as_ref().expect("a window");
                let (toplevel, surface) = (window.toplevel.clone().expect("a toplevel"), window.surface.clone());
                toplevel.set_fullscreen(None);
                self.roundtrip();
                self.draw(&surface, n(1), n(2), 0x3344aa);
            }
            ["dialog", ..] => {
                let parent = self.window.as_ref().and_then(|w| w.toplevel.clone()).expect("a window");
                let window = self.toplevel(n(1), n(2), Some(&parent), true);
                self.kept.push(window);
            }
            ["second", ..] => {
                let window = self.toplevel(n(1), n(2), None, true);
                self.kept.push(window);
            }
            ["framed"] => self.state.is_framed = true,
            ["drag"] => {
                let manager: WlDataDeviceManager = self.globals.bind(&self.qh, 1..=3, ()).expect("wl_data_device_manager");
                let device = manager.get_data_device(&self.seat, &self.qh, ());
                device.start_drag(None, &self.window.as_ref().expect("a window").surface, None, self.state.pressed);
            }
            ["unpop"] => {
                if let Some(popup) = self.popup.take() {
                    popup.destroy();
                    if let Some(w) = self.kept.pop() {
                        w.xdg.destroy();
                        w.surface.destroy();
                    }
                }
            }
            ["sub-unmap"] => {
                if let Some((surface, _)) = &self.sub {
                    surface.attach(None, 0, 0);
                    surface.commit();
                }
            }
            ["popup"] => {
                let parent = self.window.as_ref().expect("a window").xdg.clone();
                let pos: XdgPositioner = self.wm.create_positioner(&self.qh, ());
                pos.set_size(60, 40);
                pos.set_anchor_rect(10, 10, 1, 1);
                let surface = self.compositor.create_surface(&self.qh, ());
                let xdg = self.wm.get_xdg_surface(&surface, &self.qh, ());
                let popup = xdg.get_popup(Some(&parent), &pos, &self.qh, ());
                popup.grab(&self.seat, self.state.pressed);
                self.configured(&surface);
                self.draw(&surface, 60, 40, 0xaaaa33);
                self.popup = Some(popup);
                self.kept.push(Window { surface, xdg, toplevel: None });
            }
            ["sub", ..] => {
                let parent = self.window.as_ref().expect("a window").surface.clone();
                let subs: WlSubcompositor = self.globals.bind(&self.qh, 1..=1, ()).expect("wl_subcompositor");
                let surface = self.compositor.create_surface(&self.qh, ());
                let sub = subs.get_subsurface(&surface, &parent, &self.qh, ());
                sub.set_position(n(1), n(2));
                sub.set_desync();
                self.draw(&surface, n(3), n(4), 0x33aaaa);
                parent.commit();
                self.sub = Some((surface, sub));
            }
            [kind @ ("lock" | "lock-sub" | "confine"), lifetime, rest @ ..] => {
                let manager: ZwpPointerConstraintsV1 = self.globals.bind(&self.qh, 1..=1, ()).expect("zwp_pointer_constraints_v1");
                let surface = match *kind {
                    "lock-sub" => self.sub.as_ref().expect("a sub").0.clone(),
                    _ => self.window.as_ref().expect("a window").surface.clone(),
                };
                let region = (!rest.is_empty()).then(|| {
                    let region = self.compositor.create_region(&self.qh, ());
                    region.add(n(2), n(3), n(4), n(5));
                    region
                });
                let lifetime = if *lifetime == "once" { Lifetime::Oneshot } else { Lifetime::Persistent };
                let constraint = if *kind == "confine" {
                    Constraint::Confined(manager.confine_pointer(&surface, &self.pointer, region.as_ref(), lifetime, &self.qh, ()))
                } else {
                    Constraint::Locked(manager.lock_pointer(&surface, &self.pointer, region.as_ref(), lifetime, &self.qh, ()))
                };
                manager.destroy();
                self.constraint = Some((constraint, surface));
            }
            ["free"] => match self.constraint.take() {
                Some((Constraint::Locked(l), _)) => l.destroy(),
                Some((Constraint::Confined(c), _)) => c.destroy(),
                None => {}
            },
            ["region", rest @ ..] => {
                let region = (rest != ["none"]).then(|| {
                    let region = self.compositor.create_region(&self.qh, ());
                    for i in (1..words.len()).step_by(4) {
                        region.add(n(i), n(i + 1), n(i + 2), n(i + 3));
                    }
                    region
                });
                match &self.constraint {
                    Some((Constraint::Locked(l), surface)) => {
                        l.set_region(region.as_ref());
                        surface.commit();
                    }
                    Some((Constraint::Confined(c), surface)) => {
                        c.set_region(region.as_ref());
                        surface.commit();
                    }
                    None => {}
                }
            }
            ["hint", x, y] => {
                if let Some((Constraint::Locked(l), surface)) = &self.constraint {
                    l.set_cursor_position_hint(x.parse().expect("x"), y.parse().expect("y"));
                    surface.commit();
                }
            }
            ["nocursor"] => self.pointer.set_cursor(self.state.entered, None, 0, 0),
            ["size", ..] => {
                let surface = self.window.as_ref().expect("a window").surface.clone();
                self.draw(&surface, n(1), n(2), 0x3344aa);
            }
            ["submove", ..] => {
                if let Some((surface, sub)) = &self.sub {
                    sub.set_position(n(1), n(2));
                    surface.commit();
                }
                self.window.as_ref().expect("a window").surface.commit();
            }
            ["shape"] => {
                let manager: WpCursorShapeManagerV1 = self.globals.bind(&self.qh, 1..=1, ()).expect("wp_cursor_shape_manager_v1");
                let device = manager.get_pointer(&self.pointer, &self.qh, ());
                device.set_shape(self.state.entered, Shape::Default);
                device.destroy();
                manager.destroy();
            }
            ["minimize"] => {
                if let Some(t) = self.window.as_ref().and_then(|w| w.toplevel.as_ref()) {
                    t.set_minimized();
                }
            }
            ["unmap"] => {
                if let Some(w) = &self.window {
                    w.surface.attach(None, 0, 0);
                    w.surface.commit();
                }
            }
            ["nap", ms] => std::thread::sleep(std::time::Duration::from_millis(ms.parse().expect("ms"))),
            ["sync"] => {
                self.roundtrip();
            }
            ["quit"] => std::process::exit(0),
            _ => return format!("unknown {line}"),
        }
        self.roundtrip();
        "ok".into()
    }
}

fn main() {
    if let Some(name) = std::env::var_os("HOLD_MAPS") {
        let f = std::fs::File::open(name).expect("HOLD_MAPS");
        // SAFETY: a new private mapping of a file, never read or unmapped.
        let at = unsafe { libc::mmap(std::ptr::null_mut(), 4096, libc::PROT_READ, libc::MAP_PRIVATE, f.as_raw_fd(), 0) };
        assert!(at != libc::MAP_FAILED, "mmap");
    }
    let conn = Connection::connect_to_env().expect("connect to the compositor");
    let (globals, queue) = registry_queue_init::<State>(&conn).expect("registry");
    let qh = queue.handle();
    let compositor: WlCompositor = globals.bind(&qh, 4..=6, ()).expect("wl_compositor");
    let wm: XdgWmBase = globals.bind(&qh, 1..=6, ()).expect("xdg_wm_base");
    let shm: WlShm = globals.bind(&qh, 1..=1, ()).expect("wl_shm");
    let seat: WlSeat = globals.bind(&qh, 5..=8, ()).expect("wl_seat");
    let pointer = seat.get_pointer(&qh, ());
    seat.get_keyboard(&qh, ());
    let relative: ZwpRelativePointerManagerV1 = globals.bind(&qh, 1..=1, ()).expect("zwp_relative_pointer_manager_v1");
    relative.get_relative_pointer(&pointer, &qh, ());
    let mut client = Client {
        state: State::default(),
        queue,
        qh,
        globals,
        compositor,
        wm,
        shm,
        seat,
        pointer,
        window: None,
        sub: None,
        constraint: None,
        kept: Vec::new(),
        popup: None,
        dialog: None,
    };
    client.roundtrip();

    // Its lines and the compositor's events, on one thread, so that they keep their order. (The
    // lines are read from the descriptor itself: a buffered reader would hide some from `poll`.)
    let mut pending = Vec::new();
    loop {
        while let Some(end) = pending.iter().position(|b| *b == b'\n') {
            let line: Vec<u8> = pending.drain(..=end).collect();
            let answer = client.command(String::from_utf8_lossy(&line).trim());
            say(format_args!("= {answer}"));
        }
        client.queue.dispatch_pending(&mut client.state).expect("dispatch");
        client.queue.flush().expect("flush");
        let Some(guard) = client.queue.prepare_read() else { continue };
        let wayland = guard.connection_fd().as_raw_fd();
        let mut fds = [libc::pollfd { fd: 0, events: libc::POLLIN, revents: 0 }, libc::pollfd { fd: wayland, events: libc::POLLIN, revents: 0 }];
        if unsafe { libc::poll(fds.as_mut_ptr(), 2, -1) } < 0 {
            continue;
        }
        if fds[1].revents != 0 {
            if guard.read().is_err() {
                return;
            }
        } else {
            drop(guard);
        }
        if fds[0].revents != 0 {
            let mut bytes = [0u8; 512];
            let n = unsafe { libc::read(0, bytes.as_mut_ptr().cast(), bytes.len()) };
            if n <= 0 {
                return;
            }
            pending.extend_from_slice(&bytes[..n as usize]);
        }
    }
}

impl Dispatch<wl_pointer::WlPointer, ()> for State {
    fn event(st: &mut Self, _: &wl_pointer::WlPointer, ev: wl_pointer::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        use wl_pointer::Event;
        match ev {
            Event::Enter { serial, surface_x, surface_y, .. } => {
                st.entered = serial;
                say(format_args!("! enter {surface_x} {surface_y}"));
            }
            Event::Leave { .. } => say(format_args!("! leave")),
            Event::Motion { surface_x, surface_y, .. } => say(format_args!("! motion {surface_x} {surface_y}")),
            Event::Button { serial, state, .. } => {
                let is_down = matches!(state, wayland_client::WEnum::Value(wl_pointer::ButtonState::Pressed));
                if is_down {
                    st.pressed = serial;
                }
                say(format_args!("! button {}", u8::from(is_down)));
            }
            Event::Axis { value, .. } => say(format_args!("! axis {value}")),
            _ => {}
        }
    }
}

impl Dispatch<wl_keyboard::WlKeyboard, ()> for State {
    fn event(_: &mut Self, _: &wl_keyboard::WlKeyboard, ev: wl_keyboard::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        match ev {
            wl_keyboard::Event::Enter { .. } => say(format_args!("! kbenter")),
            wl_keyboard::Event::Leave { .. } => say(format_args!("! kbleave")),
            wl_keyboard::Event::Key { key, .. } => say(format_args!("! key {key}")),
            _ => {}
        }
    }
}

impl Dispatch<ZwpRelativePointerV1, ()> for State {
    fn event(_: &mut Self, _: &ZwpRelativePointerV1, ev: zwp_relative_pointer_v1::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        if let zwp_relative_pointer_v1::Event::RelativeMotion { dx, dy, dx_unaccel, dy_unaccel, .. } = ev {
            say(format_args!("! relative {dx} {dy} {dx_unaccel} {dy_unaccel}"));
        }
    }
}

impl Dispatch<ZwpLockedPointerV1, ()> for State {
    fn event(_: &mut Self, _: &ZwpLockedPointerV1, ev: zwp_locked_pointer_v1::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        match ev {
            zwp_locked_pointer_v1::Event::Locked => say(format_args!("! locked")),
            zwp_locked_pointer_v1::Event::Unlocked => say(format_args!("! unlocked")),
            _ => {}
        }
    }
}

impl Dispatch<ZwpConfinedPointerV1, ()> for State {
    fn event(_: &mut Self, _: &ZwpConfinedPointerV1, ev: zwp_confined_pointer_v1::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        match ev {
            zwp_confined_pointer_v1::Event::Confined => say(format_args!("! confined")),
            zwp_confined_pointer_v1::Event::Unconfined => say(format_args!("! unconfined")),
            _ => {}
        }
    }
}

impl Dispatch<XdgPopup, ()> for State {
    fn event(_: &mut Self, _: &XdgPopup, ev: xdg_popup::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        if matches!(ev, xdg_popup::Event::PopupDone) {
            say(format_args!("! dismissed"));
        }
    }
}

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

impl Dispatch<WlRegistry, GlobalListContents> for State {
    fn event(_: &mut Self, _: &WlRegistry, _: wayland_client::protocol::wl_registry::Event, _: &GlobalListContents, _: &Connection, _: &QueueHandle<Self>) {}
}

delegate_noop!(State: ignore WlSurface);
delegate_noop!(State: ignore WlShm);
delegate_noop!(State: ignore WlBuffer);
delegate_noop!(State: ignore WlSeat);
delegate_noop!(State: ignore WlDataDevice);
delegate_noop!(State: WlDataDeviceManager);
delegate_noop!(State: ignore XdgToplevel);
delegate_noop!(State: WlCompositor);
delegate_noop!(State: WlShmPool);
delegate_noop!(State: WlRegion);
delegate_noop!(State: WlSubcompositor);
delegate_noop!(State: WlSubsurface);
delegate_noop!(State: XdgPositioner);
delegate_noop!(State: ZxdgDecorationManagerV1);
delegate_noop!(State: ignore ZxdgToplevelDecorationV1);
delegate_noop!(State: XdgWmDialogV1);
delegate_noop!(State: XdgDialogV1);
delegate_noop!(State: XdgActivationV1);
delegate_noop!(State: ZwpPointerConstraintsV1);
delegate_noop!(State: WpCursorShapeManagerV1);
delegate_noop!(State: WpCursorShapeDeviceV1);
delegate_noop!(State: ZwpRelativePointerManagerV1);
