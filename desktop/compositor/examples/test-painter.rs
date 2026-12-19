//! A painter for the checks (test/headless-check.py; T120 stage 2): one of
//! the shell's processes that speaks rouge_painter_v1 and hands over pieces
//! generated in code, plainly coloured, instead of drawing our look.
//!
//!   test-painter [--set NAME] [--color RRGGBB] [--wait MS] [--slow MS] [--mode MODE]
//!
//! --wait: before its hello. --slow: every answer after the first waits
//! this long. Pieces are plain `--color`, but for two kinds: a shadow is
//! a band all round, opaque, reaching 24 points outside its window when
//! active and 12 when inactive (black, and grey 0x606060), clear inside;
//! a corner mask is a hard-edged quarter disc. Modes, for the refusals: `normal`; `silent` (answers
//! nothing); `hostile` (its first answer is one pixel too wide, its second
//! over its kind's bound, its third for a serial never asked, then normal);
//! `steal` (no hello; answers serials 1 to 40, asked of another painter).

use std::{
    os::fd::{AsFd, FromRawFd, OwnedFd},
    time::{Duration, Instant},
};

use wayland_client::{
    Connection, Dispatch, QueueHandle, delegate_noop,
    globals::{GlobalListContents, registry_queue_init},
    protocol::{wl_buffer::WlBuffer, wl_registry::WlRegistry, wl_shm::{self, WlShm}, wl_shm_pool::WlShmPool},
};

#[allow(non_upper_case_globals, non_camel_case_types, dead_code, clippy::all)]
mod proto {
    use wayland_client;
    use wayland_client::protocol::*;
    pub mod __interfaces {
        use wayland_client::backend as wayland_backend;
        use wayland_client::protocol::__interfaces::*;
        wayland_scanner::generate_interfaces!("protocols/rouge-painter-v1.xml");
    }
    use self::__interfaces::*;
    wayland_scanner::generate_client_code!("protocols/rouge-painter-v1.xml");
}
use proto::rouge_painter_manager_v1::{self as mgr, RougePainterManagerV1};

const SHADOW: u32 = mgr::Kind::Shadow as u32;
const CORNER_MASK: u32 = mgr::Kind::CornerMask as u32;

struct Paint {
    serial: u32,
    scale: u32,
    kind: u32,
    state: u32,
    width: i32,
    height: i32,
}

#[derive(Default)]
struct State {
    asked: Vec<Paint>,
}

impl Dispatch<WlRegistry, GlobalListContents> for State {
    fn event(_: &mut Self, _: &WlRegistry, _: wayland_client::protocol::wl_registry::Event, _: &GlobalListContents, _: &Connection, _: &QueueHandle<Self>) {}
}

impl Dispatch<RougePainterManagerV1, ()> for State {
    fn event(st: &mut Self, _: &RougePainterManagerV1, ev: mgr::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        let mgr::Event::Paint { serial, kind, state, scale, width, height, .. } = ev;
        let kind = match kind {
            wayland_client::WEnum::Value(k) => k as u32,
            wayland_client::WEnum::Unknown(k) => k,
        };
        st.asked.push(Paint { serial, scale, kind, state, width: width as i32, height: height as i32 });
    }
}

delegate_noop!(State: ignore WlShm);
delegate_noop!(State: ignore WlShmPool);
delegate_noop!(State: ignore WlBuffer);

/// A buffer of w by h pixels, every one `px` (B, G, R, A in memory).
fn buffer(shm: &WlShm, qh: &QueueHandle<State>, w: i32, h: i32, px: impl Fn(i32, i32) -> [u8; 4]) -> WlBuffer {
    let len = (w * h * 4) as usize;
    // SAFETY: a new anonymous file, owned below.
    let fd = unsafe { libc::memfd_create(c"test-painter".as_ptr(), libc::MFD_CLOEXEC) };
    assert!(fd >= 0, "memfd");
    // SAFETY: the descriptor we were just given.
    let fd = unsafe { OwnedFd::from_raw_fd(fd) };
    let mut data = vec![0u8; len];
    for y in 0..h {
        for x in 0..w {
            let i = ((y * w + x) * 4) as usize;
            data[i..i + 4].copy_from_slice(&px(x, y));
        }
    }
    let mut file = std::fs::File::from(fd);
    std::io::Write::write_all(&mut file, &data).expect("write");
    let pool = shm.create_pool(file.as_fd(), len as i32, qh, ());
    let b = pool.create_buffer(0, w, h, w * 4, wl_shm::Format::Argb8888, qh, ());
    pool.destroy();
    b
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let opt = |k: &str| args.iter().position(|a| a == k).and_then(|i| args.get(i + 1)).cloned();
    let set = opt("--set").unwrap_or_else(|| "test-a".into());
    let color = u32::from_str_radix(&opt("--color").unwrap_or_else(|| "3366cc".into()), 16).expect("--color RRGGBB");
    let [_, r, g, b] = color.to_be_bytes();
    let mode = opt("--mode").unwrap_or_else(|| "normal".into());
    let wait = Duration::from_millis(opt("--wait").map_or(0, |v| v.parse().unwrap()));
    let slow = Duration::from_millis(opt("--slow").map_or(0, |v| v.parse().unwrap()));

    let conn = Connection::connect_to_env().expect("WAYLAND_SOCKET");
    let (globals, mut queue) = registry_queue_init::<State>(&conn).expect("registry");
    let qh = queue.handle();
    let shm: WlShm = globals.bind(&qh, 1..=1, ()).expect("wl_shm");
    let painter: RougePainterManagerV1 = globals.bind(&qh, 1..=1, ()).expect("rouge_painter_manager_v1");
    let mut st = State::default();
    std::thread::sleep(wait);
    if mode == "steal" {
        // Answers for serials asked of another painter.
        for serial in 1..=40 {
            painter.piece(serial, &buffer(&shm, &qh, 1, 1, |_, _| [0, 0, 0, 255]), 0, 0);
        }
        conn.flush().ok();
        loop {
            queue.blocking_dispatch(&mut st).expect("dispatch");
        }
    }
    painter.hello(set.clone());
    eprintln!("test-painter: set {set}, mode {mode}");
    let mut answered = 0u32;
    loop {
        queue.blocking_dispatch(&mut st).expect("dispatch");
        let asked = std::mem::take(&mut st.asked);
        for p in asked {
            if mode == "silent" {
                continue;
            }
            if answered > 0 && !slow.is_zero() {
                let until = Instant::now() + slow;
                while Instant::now() < until {
                    std::thread::sleep(Duration::from_millis(10));
                }
            }
            answered += 1;
            let (mut w, mut h, mut serial) = (p.width, p.height, p.serial);
            if mode == "hostile" {
                match answered {
                    1 => w += 1,
                    2 => (w, h) = (3000, 3000),
                    3 => serial += 1000,
                    _ => {}
                }
            }
            let px = |pt: u32| ((pt * p.scale) as f64 / 120.0).round() as i32;
            let (buf, a, bb) = match p.kind {
                SHADOW => {
                    let inactive = p.state & 1 == 1;
                    let e = px(if inactive { 12 } else { 24 });
                    let radius = px(p.state >> 1);
                    let c = if inactive { 0x60 } else { 0 };
                    let n = w;
                    let buf = buffer(&shm, &qh, w.max(1), h.max(1), |x, y| {
                        if x < e || y < e || x >= n - e || y >= n - e { [c, c, c, 255] } else { [0, 0, 0, 0] }
                    });
                    (buf, e + radius, e)
                }
                CORNER_MASK => {
                    let n = w as f64;
                    let buf = buffer(&shm, &qh, w.max(1), h.max(1), |x, y| {
                        let d = ((n - x as f64 - 0.5).powi(2) + (n - y as f64 - 0.5).powi(2)).sqrt();
                        if d <= n { [255, 255, 255, 255] } else { [0, 0, 0, 0] }
                    });
                    (buf, 0, 0)
                }
                _ => (buffer(&shm, &qh, w.max(1), h.max(1), |_, _| [b, g, r, 255]), 0, 0),
            };
            painter.piece(serial, &buf, a, bb);
            buf.destroy();
            conn.flush().ok();
        }
    }
}
