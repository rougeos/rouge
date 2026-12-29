//! For the headless check's step `held_pictures` (src/ready.rs, T1573): a client whose pictures
//! are in vgem's memory and are finished when the check says so. A held picture is red, with a
//! write fence on it, until `finish` fills it with its color and signals: red on the screen is a
//! picture taken unfinished.
//!
//! `fence-probe NODE`, one command a line, one answer a line, `ok size=WxH frames=N` (the last
//! size a toplevel was told, and the frame callbacks answered) or `error WHY`:
//!   open W H RRGGBB [framed]        the window, with a finished picture; `framed`: with our
//!                                   frame around it, whose edges resize it
//!   commit W H RRGGBB [held]        its next picture
//!   child W H RRGGBB [held]         a synchronized subsurface at (10, 10), committed
//!   popup RRGGBB                    a popup of 200x120 at (20, 20) whose first picture is held
//!   again N                         the last held picture attached and committed N times more
//!   loose W H RRGGBB                a held picture on a surface with no role
//!   pointer W H RRGGBB DX DY [held] the pointer's surface and its next picture, moved by (DX, DY)
//!                                   (wl_surface.offset); the first one sets it, with its hot spot
//!                                   at (4, 4). The pointer must be on our window.
//!   drag W H RRGGBB DX DY [held]    a drag from the window with a new picture as its icon, on the
//!                                   last press heard
//!   icon W H RRGGBB DX DY [held]    that picture's next one
//!   finish [N]                      the first N held pictures, or all, are filled and their fences
//!                                   signaled
//!   keep                            a process of 5 seconds is left holding the node, so that the
//!                                   fences stay unsignaled when this client is killed
//!   acks off|on, ack                whether a configure is acknowledged as it comes; the last one
//!   maximize, unmaximize, fullscreen, unfullscreen, destroy-child, sync

use std::{
    io::BufRead,
    os::fd::{AsFd, AsRawFd, BorrowedFd},
    process::Stdio,
};

use smithay::reexports::drm::{self, buffer::Buffer as _, control::Device as _};
use wayland_client::{
    Connection, Dispatch, EventQueue, QueueHandle, delegate_noop,
    globals::{GlobalListContents, registry_queue_init},
    protocol::{
        wl_buffer::WlBuffer, wl_callback::{self, WlCallback}, wl_compositor::WlCompositor,
        wl_data_device::WlDataDevice, wl_data_device_manager::WlDataDeviceManager, wl_pointer::{self, WlPointer},
        wl_registry::WlRegistry, wl_seat::WlSeat,
        wl_subcompositor::WlSubcompositor, wl_subsurface::WlSubsurface, wl_surface::WlSurface,
    },
};
use wayland_protocols::{
    wp::linux_dmabuf::zv1::client::{zwp_linux_buffer_params_v1::{self, ZwpLinuxBufferParamsV1}, zwp_linux_dmabuf_v1::ZwpLinuxDmabufV1},
    xdg::decoration::zv1::client::{zxdg_decoration_manager_v1::ZxdgDecorationManagerV1, zxdg_toplevel_decoration_v1::{self, ZxdgToplevelDecorationV1}},
    xdg::shell::client::{
        xdg_popup::XdgPopup, xdg_positioner::XdgPositioner, xdg_surface::{self, XdgSurface}, xdg_toplevel::{self, XdgToplevel},
        xdg_wm_base::{self, XdgWmBase},
    },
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
    configures: u32,
    frames: u32,
    /// The serials of the last time the pointer came over us, and of the last press.
    entered: u32,
    pressed: u32,
    acks_off: bool,
    unacked: Option<(XdgSurface, u32)>,
}

type Picture = (drm::control::dumbbuffer::DumbBuffer, WlBuffer);

struct Client {
    conn: Connection,
    card: Card,
    dmabuf: ZwpLinuxDmabufV1,
    qh: QueueHandle<State>,
    /// Held pictures: with the fence's number and the color they are to have.
    held: Vec<(drm::control::dumbbuffer::DumbBuffer, u32, u32)>,
    last_held: Option<(WlSurface, WlBuffer)>,
}

impl Client {
    fn fill(&self, db: &mut drm::control::dumbbuffer::DumbBuffer, color: u32) {
        let mut map = self.card.map_dumb_buffer(db).expect("map");
        for p in map.as_chunks_mut::<4>().0 {
            *p = (color | 0xff00_0000).to_le_bytes();
        }
    }

    /// A picture attached to `surface` and committed, with a frame callback.
    fn commit(&mut self, surface: &WlSurface, w: i32, h: i32, color: u32, held: bool) {
        let (mut db, buffer): Picture = {
            let db = self.card.create_dumb_buffer((w as u32, h as u32), drm::buffer::DrmFourcc::Xrgb8888, 32).expect("dumb buffer");
            let fd = self.card.buffer_to_prime_fd(db.handle(), drm::CLOEXEC | drm::RDWR).expect("prime fd");
            let params = self.dmabuf.create_params(&self.qh, ());
            params.add(fd.as_fd(), 0, 0, db.pitch(), 0, 0);
            let format = drm::buffer::DrmFourcc::Xrgb8888 as u32;
            (db, params.create_immed(w, h, format, zwp_linux_buffer_params_v1::Flags::empty(), &self.qh, ()))
        };
        // Taken in by the compositor before there is a fence on it: with pixman the import
        // itself reads the memory, and would wait for one.
        self.conn.roundtrip().expect("the buffer is taken in");
        self.fill(&mut db, if held { 0xff0000 } else { color });
        surface.attach(Some(&buffer), 0, 0);
        if held {
            // DRM_IOCTL_VGEM_FENCE_ATTACH: handle, VGEM_FENCE_WRITE, the fence, padding.
            let mut attach = [u32::from(db.handle()), 1, 0, 0];
            // SAFETY: the ioctl reads and writes the 16 bytes of the array.
            let r = unsafe { libc::ioctl(self.card.0.as_raw_fd(), 0xC010_6441u64 as _, attach.as_mut_ptr()) };
            assert_eq!(r, 0, "attach: {}", std::io::Error::last_os_error());
            self.held.push((db, attach[2], color));
            self.last_held = Some((surface.clone(), buffer));
        }
        surface.damage_buffer(0, 0, w, h);
        surface.frame(&self.qh, ());
        surface.commit();
    }

    /// The first `count` of the held pictures.
    fn finish(&mut self, count: usize) {
        for (mut db, fence, color) in self.held.drain(..count.min(self.held.len())).collect::<Vec<_>>() {
            self.fill(&mut db, color);
            // DRM_IOCTL_VGEM_FENCE_SIGNAL: the fence, no flags.
            let signal = [fence, 0];
            // SAFETY: the ioctl reads the 8 bytes of the array.
            let r = unsafe { libc::ioctl(self.card.0.as_raw_fd(), 0x4008_6442u64 as _, signal.as_ptr()) };
            // A fence that has ended by itself (vgem's, after 10 seconds) can no longer be
            // signaled: said, and this client goes on, so that the check counts what it sees.
            if r != 0 {
                eprintln!("signal: {}", std::io::Error::last_os_error());
            }
        }
    }
}

fn roundtrip(queue: &mut EventQueue<State>, state: &mut State) -> Result<(), String> {
    queue.roundtrip(state).map(|_| ()).map_err(|e| e.to_string())
}

fn main() {
    let node = std::env::args().nth(1).expect("fence-probe NODE");
    let card = Card(std::fs::OpenOptions::new().read(true).write(true).open(node).expect("the node"));
    let conn = Connection::connect_to_env().expect("connect");
    let (globals, mut queue) = registry_queue_init::<State>(&conn).expect("registry");
    let qh = queue.handle();
    let compositor: WlCompositor = globals.bind(&qh, 4..=6, ()).expect("wl_compositor");
    let sub: WlSubcompositor = globals.bind(&qh, 1..=1, ()).expect("wl_subcompositor");
    let wm: XdgWmBase = globals.bind(&qh, 1..=6, ()).expect("xdg_wm_base");
    let dmabuf: ZwpLinuxDmabufV1 = globals.bind(&qh, 3..=4, ()).expect("zwp_linux_dmabuf_v1 (not offered)");
    let seat: WlSeat = globals.bind(&qh, 5..=7, ()).expect("wl_seat");
    let devices: WlDataDeviceManager = globals.bind(&qh, 3..=3, ()).expect("wl_data_device_manager");
    let device = devices.get_data_device(&seat, &qh, ());
    let hand = seat.get_pointer(&qh, ());
    let mut c = Client { conn: conn.clone(), card, dmabuf, qh: qh.clone(), held: Vec::new(), last_held: None };
    let mut state = State::default();
    let surface = compositor.create_surface(&qh, ());
    let shell = wm.get_xdg_surface(&surface, &qh, ());
    let mut top: Option<XdgToplevel> = None;
    let mut child: Option<(WlSurface, WlSubsurface)> = None;
    let mut popup: Option<(WlSurface, XdgSurface, XdgPopup)> = None;
    let mut pointer: Option<WlSurface> = None;
    let mut icon: Option<WlSurface> = None;
    for line in std::io::stdin().lock().lines() {
        let line = line.expect("stdin");
        let words: Vec<&str> = line.split_whitespace().collect();
        let number = |i: usize| words[i].parse::<i32>().expect("a number");
        let color = |i: usize| u32::from_str_radix(words[i], 16).expect("a color");
        match words.first().copied().unwrap_or("") {
            "open" => {
                let t = shell.get_toplevel(&qh, ());
                t.set_app_id("org.rouge.Held".into());
                if words.get(4) == Some(&"framed") {
                    let manager: ZxdgDecorationManagerV1 = globals.bind(&qh, 1..=1, ()).expect("zxdg_decoration_manager_v1");
                    manager.get_toplevel_decoration(&t, &qh, ()).set_mode(zxdg_toplevel_decoration_v1::Mode::ServerSide);
                }
                top = Some(t);
                surface.commit();
                while state.configures == 0 {
                    queue.blocking_dispatch(&mut state).expect("dispatch");
                }
                c.commit(&surface, number(1), number(2), color(3), false);
            }
            "commit" => c.commit(&surface, number(1), number(2), color(3), words.get(4) == Some(&"held")),
            // A surface with no role, so that its going changes nothing on the screen.
            "loose" => c.commit(&compositor.create_surface(&qh, ()), number(1), number(2), color(3), true),
            "child" => {
                let (s, _) = child.get_or_insert_with(|| {
                    let s = compositor.create_surface(&qh, ());
                    let role = sub.get_subsurface(&s, &surface, &qh, ());
                    role.set_position(10, 10);
                    (s, role)
                });
                c.commit(s, number(1), number(2), color(3), words.get(4) == Some(&"held"));
            }
            "destroy-child" => {
                if let Some((s, role)) = child.take() {
                    role.destroy();
                    s.destroy();
                }
            }
            "popup" => {
                let s = compositor.create_surface(&qh, ());
                let at: XdgPositioner = wm.create_positioner(&qh, ());
                at.set_size(200, 120);
                at.set_anchor_rect(20, 20, 1, 1);
                at.set_anchor(wayland_protocols::xdg::shell::client::xdg_positioner::Anchor::TopLeft);
                at.set_gravity(wayland_protocols::xdg::shell::client::xdg_positioner::Gravity::BottomRight);
                let role = wm.get_xdg_surface(&s, &qh, ());
                let p = role.get_popup(Some(&shell), &at, &qh, ());
                s.commit();
                roundtrip(&mut queue, &mut state).expect("the popup's configure");
                c.commit(&s, 200, 120, color(1), true);
                popup = Some((s, role, p));
            }
            "pointer" | "drag" | "icon" => {
                let target = match words[0] {
                    "pointer" => pointer.get_or_insert_with(|| {
                        let s = compositor.create_surface(&qh, ());
                        hand.set_cursor(state.entered, Some(&s), 4, 4);
                        s
                    }),
                    "drag" => {
                        let s = compositor.create_surface(&qh, ());
                        device.start_drag(None, &surface, Some(&s), state.pressed);
                        icon.insert(s)
                    }
                    _ => icon.as_mut().expect("a drag"),
                };
                target.offset(number(4), number(5));
                c.commit(target, number(1), number(2), color(3), words.get(6) == Some(&"held"));
            }
            "again" => {
                let (s, buffer) = c.last_held.clone().expect("a held picture");
                for i in 0..number(1) {
                    s.attach(Some(&buffer), 0, 0);
                    s.commit();
                    // Read as they are written: the socket holds few.
                    if i % 100 == 99 && roundtrip(&mut queue, &mut state).is_err() {
                        break;
                    }
                }
            }
            // T1729: two pictures of its own in turn, one at each frame callback, for SECONDS.
            "spin" => {
                let (w, h) = (number(1), number(2));
                let pictures: Vec<Picture> = (0..2)
                    .map(|_| {
                        let mut db = c.card.create_dumb_buffer((w as u32, h as u32), drm::buffer::DrmFourcc::Xrgb8888, 32).expect("dumb buffer");
                        let fd = c.card.buffer_to_prime_fd(db.handle(), drm::CLOEXEC | drm::RDWR).expect("prime fd");
                        let params = c.dmabuf.create_params(&c.qh, ());
                        params.add(fd.as_fd(), 0, 0, db.pitch(), 0, 0);
                        let format = drm::buffer::DrmFourcc::Xrgb8888 as u32;
                        let buffer = params.create_immed(w, h, format, zwp_linux_buffer_params_v1::Flags::empty(), &c.qh, ());
                        c.fill(&mut db, color(3));
                        (db, buffer)
                    })
                    .collect();
                let end = std::time::Instant::now() + std::time::Duration::from_secs(number(4) as u64);
                for k in 0.. {
                    if std::time::Instant::now() >= end {
                        break;
                    }
                    let before = state.frames;
                    surface.attach(Some(&pictures[k % 2].1), 0, 0);
                    surface.damage_buffer(0, 0, w, h);
                    surface.frame(&qh, ());
                    surface.commit();
                    let late = std::time::Instant::now() + std::time::Duration::from_secs(5);
                    while state.frames == before && std::time::Instant::now() < late {
                        roundtrip(&mut queue, &mut state).expect("frame");
                        std::thread::sleep(std::time::Duration::from_millis(2));
                    }
                }
            }
            "finish" => c.finish(words.get(1).map_or(usize::MAX, |n| n.parse().expect("a number"))),
            "keep" => {
                // SAFETY: the flag of a descriptor that is ours and open.
                unsafe { libc::fcntl(c.card.0.as_raw_fd(), libc::F_SETFD, 0) };
                let mut keeper = std::process::Command::new("sleep");
                keeper.arg("5").stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
                let mut keeper = keeper.spawn().expect("sleep");
                std::thread::spawn(move || keeper.wait());
            }
            "acks" => state.acks_off = words[1] == "off",
            "ack" => {
                if let Some((s, serial)) = state.unacked.take() {
                    s.ack_configure(serial);
                }
            }
            "maximize" => top.as_ref().expect("a window").set_maximized(),
            "unmaximize" => top.as_ref().expect("a window").unset_maximized(),
            "fullscreen" => top.as_ref().expect("a window").set_fullscreen(None),
            "unfullscreen" => top.as_ref().expect("a window").unset_fullscreen(),
            "sync" => {}
            "quit" => break,
            other => {
                println!("error unknown {other}");
                continue;
            }
        }
        match roundtrip(&mut queue, &mut state) {
            Ok(()) => println!("ok size={}x{} frames={}", state.size.0, state.size.1, state.frames),
            Err(e) => println!("error {e}"),
        }
    }
    drop(popup);
}

impl Dispatch<XdgSurface, ()> for State {
    fn event(s: &mut Self, surface: &XdgSurface, e: xdg_surface::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        if let xdg_surface::Event::Configure { serial } = e {
            s.configures += 1;
            if s.acks_off {
                s.unacked = Some((surface.clone(), serial));
            } else {
                surface.ack_configure(serial);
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
impl Dispatch<WlPointer, ()> for State {
    fn event(s: &mut Self, _: &WlPointer, e: wl_pointer::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        match e {
            wl_pointer::Event::Enter { serial, .. } => s.entered = serial,
            wl_pointer::Event::Button { serial, state: wayland_client::WEnum::Value(wl_pointer::ButtonState::Pressed), .. } => s.pressed = serial,
            _ => {}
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
delegate_noop!(State: ignore WlSeat);
delegate_noop!(State: ignore WlDataDeviceManager);
delegate_noop!(State: ignore WlDataDevice);
delegate_noop!(State: ignore ZxdgDecorationManagerV1);
delegate_noop!(State: ignore ZxdgToplevelDecorationV1);
delegate_noop!(State: ignore WlSubcompositor);
delegate_noop!(State: ignore WlSubsurface);
delegate_noop!(State: ignore XdgPositioner);
delegate_noop!(State: ignore XdgPopup);
delegate_noop!(State: ignore WlSurface);
delegate_noop!(State: ignore WlBuffer);
delegate_noop!(State: ignore ZwpLinuxDmabufV1);
delegate_noop!(State: ignore ZwpLinuxBufferParamsV1);
