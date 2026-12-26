//! A painter for the checks (test/headless-check.py; T120 stage 2): one of
//! the shell's processes that speaks rouge_painter_v1 and hands over pieces
//! generated in code, plainly colored, instead of drawing our look.
//!
//!   test-painter [--set NAME] [--color RRGGBB] [--wait MS] [--slow MS]
//!                [--mode MODE] [--back NAME] [--count N] [--rebind MS]
//!                [--exit-on-error CODE] [--first-delay MS] [--shadow-reach PT]
//!                [--no-shadow] [--design-shadow] [--shadow-under]
//!                [--rim RRGGBB]
//!
//! --styled: each kind and state its own color (a bar's `--color` when
//! active, a0a8b0 inactive; a button cc8800, 664400 pressed, 999999
//! inactive; a title 222222, 555555 inactive), for the frames' checks. Asked
//! in dark, each with its red and blue exchanged, and a shadow 000080.
//! --line: a bar's last rows are a 1 pt line, 00ff40: the nearest whole
//! number of device pixels at the scale asked, at least one (D205), so a
//! check can count them.
//! --wait: before it binds the global. --slow: each answer waits this long;
//! --first-delay: the first answer only.
//! Pieces are plain `--color`, but for some kinds: a shadow is a band all
//! round, opaque, reaching 24 points outside its window when active (or
//! `--shadow-reach`) and 12 when inactive (black, and gray 0x606060), clear
//! inside (a reach the picture cannot hold is answered as failed, with the
//! reason kit's painter gives, `badNumbers`); a corner mask is the
//! design's continuous corner, anti-aliased (`sd_continuous`); a spinner's
//! sheet, each of its 116 cells a dark disc with a white arc a third of a
//! turn long, turned by its phase; a rim is clear.
//!
//! --rim: a rim is a line of this color, 1 point wide, just inside the edge
//! of the window's continuous corners, so that a check can follow it.
//!
//! --design-shadow: a shadow as the design states it for a window (light;
//! T155): black, 0 18 41 at 42% active, 0 7 17 at 24% inactive (offset
//! down, CSS blur), around the continuous corner, the window's edge
//! `SHADOW_REACH_MAX` (59 points) in from the picture's, and clear inside
//! that edge. For pictures that should read as the product's without kit's
//! painter.
//!
//! --shadow-under: the band's shadow is painted under its window too, as
//! kit's painter does (a box with no fill casts it): the compositor clears it
//! there (frames.rs, `clear_under`).
//!
//! A cursor is its box in a color of its name's own (FNV-1a of the name,
//! each channel 64 to 191), its hot spot a quarter of the way in on each
//! side, marked by one white pixel, and clear above and left of the hot
//! spot (as an arrow is: nothing up and left of its tip).
//!
//! Modes: `normal`; `silent` (answers nothing); `fail` (answers `failed`);
//! `back` (names its set, then within 300 ms the set `--back`, then answers
//! the first set's questions); `fail-first` (its first `--count` answers
//! are `failed`); `late` (its first question is answered `--first-delay` ms
//! after it came, those after it at once); `no-titles` (answers no title);
//! `twice` (answers each question twice); `rebind` (binds the global again
//! `--rebind` ms after its hello); and, each a protocol
//! error: `bind-twice`, `destroy-rebind`, `wrong-size`, `over-bound`,
//! `unasked`, `low-serial` (a piece for serial 1 right after its hello),
//! `bad-numbers`, `bad-name`, `hello-flood`, `truncate` (its pool's file
//! made empty before the piece is sent). When disconnected it exits with
//! `--exit-on-error` (1 by default; 69 leaves it stopped).

use std::{
    os::fd::{AsFd, AsRawFd, FromRawFd, OwnedFd},
    time::{Duration, Instant},
};

use wayland_client::{
    Connection, Dispatch, EventQueue, QueueHandle, delegate_noop,
    backend::WaylandError,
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

/// The XML as an input of this file (see src/painter.rs).
const _PROTOCOL: &[u8] = include_bytes!("../protocols/rouge-painter-v1.xml");

const SHADOW: u32 = mgr::Kind::Shadow as u32;
const CORNER_MASK: u32 = mgr::Kind::CornerMask as u32;
const SPINNER: u32 = mgr::Kind::Spinner as u32;
const CURSOR: u32 = mgr::Kind::Cursor as u32;
const TITLE: u32 = mgr::Kind::Title as u32;
const RIM: u32 = mgr::Kind::Rim as u32;

struct Paint {
    serial: u32,
    scale: u32,
    kind: u32,
    state: u32,
    width: i32,
    height: i32,
    text: String,
    dark: bool,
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
        let mgr::Event::Paint { serial, kind, state, scale, width, height, text, appearance, .. } = ev;
        let kind = match kind {
            wayland_client::WEnum::Value(k) => k as u32,
            wayland_client::WEnum::Unknown(k) => k,
        };
        let dark = appearance == wayland_client::WEnum::Value(mgr::Appearance::Dark);
        st.asked.push(Paint { serial, scale, kind, state, width: width as i32, height: height as i32, text, dark });
    }
}

delegate_noop!(State: ignore WlShm);
delegate_noop!(State: ignore WlShmPool);
delegate_noop!(State: ignore WlBuffer);

/// A buffer of w by h pixels, every one `px` (B, G, R, A in memory); with
/// its pool's file.
fn buffer(shm: &WlShm, qh: &QueueHandle<State>, w: i32, h: i32, px: impl Fn(i32, i32) -> [u8; 4]) -> (WlBuffer, std::fs::File) {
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
    (b, file)
}

/// The design's continuous corner (kit/design/tokens.md, "Continuous
/// corners"; the renderer's `sd_continuous`, and the compositor's shader,
/// frames.rs): the signed distance, in pixels, from `p` (from the box's
/// center) to a box of half-size `half` whose corners have the nominal
/// radius `r`: a quarter of |x|^n + |y|^n = 1, n = 2^1.5, spanning 1.25 r
/// of each edge (a pill: its half, n = 2^1.1). Negative inside.
fn sd_continuous(p: (f64, f64), half: (f64, f64), r: f64) -> f64 {
    let m = half.0.min(half.1);
    let r = r.min(m);
    let pill = r >= m;
    let e = if pill { m } else { (1.25 * r).min(m) };
    let n = if pill { 2f64.powf(1.1) } else { 2f64.powf(1.5) };
    let q = (half.0 - p.0.abs(), half.1 - p.1.abs());
    let v = (e - q.0, e - q.1);
    if v.0 <= 0.0 || v.1 <= 0.0 || e <= 0.0 {
        return (-q.0).max(-q.1);
    }
    let a = (v.0 / e, v.1 / e);
    let f = (a.0.powf(n) + a.1.powf(n)).powf(1.0 / n);
    let g = ((a.0 / f).powf(n - 1.0), (a.1 / f).powf(n - 1.0));
    e * (f - 1.0) / g.0.hypot(g.1).max(1e-6)
}

/// --design-shadow: the alpha of a window's shadow piece, `n` pixels a side,
/// the window's edge `b` in from the picture's, corners of radius `r`: its
/// coverage moved down `off` and blurred by a Gaussian of deviation `sigma`
/// (CSS: half the blur length), times `alpha`. Separable, in f32.
fn design_shadow(n: i32, b: i32, r: f64, off: f64, sigma: f64, alpha: f64) -> Vec<u8> {
    let (nu, c) = (n as usize, n as f64 / 2.0);
    let half = (c - b as f64, c - b as f64);
    let mut cov = vec![0f32; nu * nu];
    for y in 0..nu {
        for x in 0..nu {
            let d = sd_continuous((x as f64 + 0.5 - c, y as f64 + 0.5 - c - off), half, r);
            cov[y * nu + x] = (0.5 - d).clamp(0.0, 1.0) as f32;
        }
    }
    let k = (3.0 * sigma).ceil().max(1.0) as i32;
    let mut w: Vec<f32> = (-k..=k).map(|i| (-(i * i) as f64 / (2.0 * sigma * sigma)).exp() as f32).collect();
    let sum: f32 = w.iter().sum();
    w.iter_mut().for_each(|v| *v /= sum);
    let pass = |src: &[f32], horizontal: bool| -> Vec<f32> {
        let mut out = vec![0f32; nu * nu];
        for y in 0..n {
            for x in 0..n {
                let mut acc = 0f32;
                for (j, wv) in w.iter().enumerate() {
                    let t = j as i32 - k;
                    let (sx, sy) = if horizontal { (x + t, y) } else { (x, y + t) };
                    if (0..n).contains(&sx) && (0..n).contains(&sy) {
                        acc += wv * src[(sy * n + sx) as usize];
                    }
                }
                out[(y * n + x) as usize] = acc;
            }
        }
        out
    };
    let blurred = pass(&pass(&cov, true), false);
    let outside = |i: usize| {
        let (x, y) = ((i % nu) as f64 + 0.5 - c, (i / nu) as f64 + 0.5 - c);
        (0.5 + sd_continuous((x, y), half, r)).clamp(0.0, 1.0)
    };
    blurred.iter().enumerate().map(|(i, v)| (*v as f64 * outside(i) * alpha * 255.0).round().clamp(0.0, 255.0) as u8).collect()
}

/// --styled: a color for each kind and state (RGB).
/// A cursor's stand-in color, from its name (FNV-1a), each channel from 64
/// to 191: the check computes the same.
fn cursor_color(name: &str) -> [u8; 3] {
    let mut h: u32 = 0x811c_9dc5;
    for b in name.bytes() {
        h = (h ^ b as u32).wrapping_mul(0x0100_0193);
    }
    [64 + (h & 0x7f) as u8, 64 + ((h >> 8) & 0x7f) as u8, 64 + ((h >> 16) & 0x7f) as u8]
}

fn styled_color(kind: u32, state: u32, bar: [u8; 3]) -> [u8; 3] {
    const BUTTON: u32 = mgr::Kind::Button as u32;
    match (kind, state) {
        (BUTTON, s) => match s % 4 {
            2 => [0x66, 0x44, 0x00],
            3 => [0x99, 0x99, 0x99],
            _ => [0xcc, 0x88, 0x00],
        },
        (TITLE, 0) => [0x22, 0x22, 0x22],
        (TITLE, _) => [0x55, 0x55, 0x55],
        (_, 0) => bar,
        _ => [0xa0, 0xa8, 0xb0],
    }
}

fn disconnected(e: impl std::fmt::Display) -> ! {
    eprintln!("test-painter: disconnected: {e}");
    let code = std::env::args().skip_while(|a| a != "--exit-on-error").nth(1).and_then(|v| v.parse().ok()).unwrap_or(1);
    std::process::exit(code);
}

fn dispatch(queue: &mut EventQueue<State>, st: &mut State) {
    if let Err(e) = queue.blocking_dispatch(st) {
        disconnected(e);
    }
}

/// As `dispatch`, but it returns at `until` if nothing comes.
fn dispatch_until(queue: &mut EventQueue<State>, st: &mut State, until: Instant) {
    // None: events were read already, and are dispatched without waiting.
    let Some(guard) = queue.prepare_read() else { return dispatch(queue, st) };
    let left = until.saturating_duration_since(Instant::now()).as_millis() as i32 + 1;
    let mut fd = libc::pollfd { fd: guard.connection_fd().as_raw_fd(), events: libc::POLLIN, revents: 0 };
    // SAFETY: one pollfd, for the socket that `guard` borrows.
    if unsafe { libc::poll(&mut fd, 1, left) } <= 0 {
        return;
    }
    match guard.read() {
        Ok(_) => {}
        // Nothing for us in what came: the library keeps a buffer's deletion
        // notice to itself and says this (its own blocking read passes over
        // it too).
        Err(WaylandError::Io(e)) if e.kind() == std::io::ErrorKind::WouldBlock => {}
        Err(e) => disconnected(e),
    }
    if let Err(e) = queue.dispatch_pending(st) {
        disconnected(e);
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let opt = |k: &str| args.iter().position(|a| a == k).and_then(|i| args.get(i + 1)).cloned();
    let set = opt("--set").unwrap_or_else(|| "test-a".into());
    let color = u32::from_str_radix(&opt("--color").unwrap_or_else(|| "3366cc".into()), 16).expect("--color RRGGBB");
    let [_, r, g, b] = color.to_be_bytes();
    let mode = opt("--mode").unwrap_or_else(|| "normal".into());
    let no_shadow = args.iter().any(|a| a == "--no-shadow");
    let design = args.iter().any(|a| a == "--design-shadow");
    let under = args.iter().any(|a| a == "--shadow-under");
    let shadow_reach: u32 = opt("--shadow-reach").map_or(24, |v| v.parse().expect("--shadow-reach PT"));
    let styled = args.iter().any(|a| a == "--styled");
    let line = args.iter().any(|a| a == "--line");
    let rim = opt("--rim").map(|v| u32::from_str_radix(&v, 16).expect("--rim RRGGBB").to_be_bytes()).map(|[_, r, g, b]| [r, g, b]);
    let wait = Duration::from_millis(opt("--wait").map_or(0, |v| v.parse().unwrap()));
    let slow = Duration::from_millis(opt("--slow").map_or(0, |v| v.parse().unwrap()));

    std::thread::sleep(wait);
    let conn = Connection::connect_to_env().expect("WAYLAND_SOCKET");
    let (globals, mut queue) = registry_queue_init::<State>(&conn).expect("registry");
    let qh = queue.handle();
    let shm: WlShm = globals.bind(&qh, 1..=1, ()).expect("wl_shm");
    let painter: RougePainterManagerV1 = globals.bind(&qh, 1..=1, ()).expect("rouge_painter_manager_v1");
    let mut st = State::default();
    if mode == "bind-twice" {
        let _again: RougePainterManagerV1 = globals.bind(&qh, 1..=1, ()).expect("rouge_painter_manager_v1");
    }
    let painter = if mode == "destroy-rebind" {
        painter.destroy();
        globals.bind(&qh, 1..=1, ()).expect("rouge_painter_manager_v1")
    } else {
        painter
    };
    let count: u32 = opt("--count").map_or(0, |v| v.parse().unwrap());
    let rebind_at = opt("--rebind").map(|v| Instant::now() + Duration::from_millis(v.parse().unwrap()));
    match mode.as_str() {
        "bad-name" => painter.hello("a set!".into()),
        "hello-flood" => (0..6).for_each(|i| painter.hello(format!("{set}-{i}"))),
        _ => painter.hello(set.clone()),
    }
    if mode == "low-serial" {
        let (buf, _file) = buffer(&shm, &qh, 1, 1, |_, _| [0, 0, 0, 255]);
        painter.piece(1, &buf, 0, 0);
    }
    conn.flush().ok();
    eprintln!("test-painter: set {set}, mode {mode}");
    if let Some(at) = rebind_at {
        std::thread::sleep(at.saturating_duration_since(Instant::now()));
        let _again: RougePainterManagerV1 = globals.bind(&qh, 1..=1, ()).expect("rouge_painter_manager_v1");
        conn.flush().ok();
    }
    let mut answered = 0u32;
    let first_delay = Duration::from_millis(opt("--first-delay").map_or(0, |v| v.parse().unwrap()));
    if mode == "back" {
        let until = Instant::now() + Duration::from_millis(300);
        while Instant::now() < until && st.asked.is_empty() {
            conn.flush().ok();
            dispatch(&mut queue, &mut st);
        }
        painter.hello(opt("--back").expect("--back NAME"));
        conn.flush().ok();
    }
    // `late`: the first question, and when it is answered.
    let mut late: Option<(Instant, Paint)> = None;
    let mut holds_first = mode == "late";
    loop {
        if st.asked.is_empty() {
            match &late {
                Some((due, _)) => dispatch_until(&mut queue, &mut st, *due),
                None => dispatch(&mut queue, &mut st),
            }
        }
        let mut asked = std::mem::take(&mut st.asked);
        if let Some((_, p)) = late.take_if(|(due, _)| Instant::now() >= *due) {
            asked.push(p);
        }
        for p in asked {
            if mode == "silent" || (mode == "no-titles" && p.kind == TITLE) {
                continue;
            }
            if std::mem::take(&mut holds_first) {
                late = Some((Instant::now() + first_delay, p));
                continue;
            }
            if !slow.is_zero() {
                std::thread::sleep(slow);
            }
            if answered == 0 && mode != "late" {
                std::thread::sleep(first_delay);
                // What came in meanwhile is answered in the same pass.
                while queue.dispatch_pending(&mut st).unwrap_or(0) > 0 {}
            }
            answered += 1;
            // A shadow whose reach the picture cannot hold: refused on the
            // painter's side, as kit's painter refuses it.
            // --no-shadow: every shadow refused, so the compositor draws its
            // own (frames.rs, made in code) and the corners still come from here.
            let too_far = p.kind == SHADOW && (no_shadow || p.state & 1 == 0 && {
                let px = |pt: u32| ((pt * p.scale) as f64 / 120.0).round() as i32;
                px(shadow_reach) + px(p.state >> 1) > (p.width - 1) / 2
            });
            if too_far {
                let why = if no_shadow { "test-painter: no shadows (--no-shadow)" } else { "badNumbers: the shadow reaches further than the picture's corner" };
                painter.failed(p.serial, why.into());
                conn.flush().ok();
                continue;
            }
            if mode == "fail" || (mode == "fail-first" && answered <= count) {
                painter.failed(p.serial, "test-painter: fails on purpose\nwith a second line".into());
                conn.flush().ok();
                continue;
            }
            let (mut w, mut h, mut serial) = (p.width, p.height, p.serial);
            match mode.as_str() {
                "wrong-size" => w += 1,
                "over-bound" => (w, h) = (3000, 3000),
                "unasked" => serial += 1000,
                _ => {}
            }
            let px = |pt: u32| ((pt * p.scale) as f64 / 120.0).round() as i32;
            let (buf, file, a, bb) = match p.kind {
                SHADOW if design => {
                    let inactive = p.state & 1 == 1;
                    let radius = px(p.state >> 1);
                    let b = px(59);
                    let f = |pt: f64| pt * p.scale as f64 / 120.0;
                    let (off, blur, alpha) = if inactive { (7.0, 17.0, 0.24) } else { (18.0, 41.0, 0.42) };
                    let a = design_shadow(w, b, radius as f64, f(off), f(blur) / 2.0, alpha);
                    let (buf, file) = buffer(&shm, &qh, w.max(1), h.max(1), |x, y| [0, 0, 0, a[(y * w + x) as usize]]);
                    // One pixel is stretched along the window, as the shell's painter has it.
                    (buf, file, (w - 1) / 2, b)
                }
                SHADOW => {
                    let inactive = p.state & 1 == 1;
                    let e = px(if inactive { 12 } else { shadow_reach });
                    let radius = px(p.state >> 1);
                    let c = if inactive { 0x60 } else { 0 };
                    let blue = if styled && p.dark { 0x80 } else { c };
                    let n = w;
                    let (buf, file) = buffer(&shm, &qh, w.max(1), h.max(1), |x, y| {
                        if under || x < e || y < e || x >= n - e || y >= n - e { [blue, c, c, 255] } else { [0, 0, 0, 0] }
                    });
                    (buf, file, e + radius, e)
                }
                SPINNER => {
                    let n = (w / 11).max(1);
                    let (buf, file) = buffer(&shm, &qh, w.max(1), h.max(1), |x, y| {
                        let (cell, cx, cy) = ((y / n) * 11 + x / n, (x % n) as f64 + 0.5 - n as f64 / 2.0, (y % n) as f64 + 0.5 - n as f64 / 2.0);
                        let d = (cx * cx + cy * cy).sqrt();
                        if d > n as f64 / 2.0 {
                            return [0, 0, 0, 0];
                        }
                        // Clockwise from twelve o'clock, in turns.
                        let at = (cx.atan2(-cy) / std::f64::consts::TAU).rem_euclid(1.0);
                        let from = cell as f64 / 116.0;
                        let on = (at - from).rem_euclid(1.0) < 1.0 / 3.0 && d > n as f64 * 0.2;
                        if on { [255, 255, 255, 255] } else { [0x20, 0x20, 0x20, 255] }
                    });
                    (buf, file, 0, 0)
                }
                RIM => {
                    let half = w as f64 / 2.0;
                    let r = p.state as f64 * p.scale as f64 / 120.0;
                    let (buf, file) = buffer(&shm, &qh, w.max(1), h.max(1), |x, y| {
                        let d = sd_continuous((x as f64 + 0.5 - half, y as f64 + 0.5 - half), (half, half), r);
                        let a = (0.5 - d).clamp(0.0, 1.0) * (d + px(1) as f64 + 0.5).clamp(0.0, 1.0);
                        let [cr, cg, cb] = rim.unwrap_or_default();
                        if rim.is_some() { [cb, cg, cr, 255].map(|c| (c as f64 * a).round() as u8) } else { [0; 4] }
                    });
                    (buf, file, 0, 0)
                }
                // A cursor's stand-in: its box in the name's own color
                // (`cursor_color`), its hot spot a quarter of the way in on
                // each side and marked by one white pixel, clear above and
                // left of it.
                CURSOR => {
                    let [cr, cg, cb] = cursor_color(&p.text);
                    let (hx, hy) = (w / 4, h / 4);
                    let (buf, file) = buffer(&shm, &qh, w.max(1), h.max(1), |x, y| {
                        if (x, y) == (hx, hy) {
                            [255, 255, 255, 255]
                        } else if x < hx || y < hy {
                            [0, 0, 0, 0]
                        } else {
                            [cb, cg, cr, 255]
                        }
                    });
                    (buf, file, hx, hy)
                }
                // The top-left corner of a box four times the piece, its
                // radius the state at the piece's scale: the design's
                // continuous corner, anti-aliased, as kit's painter draws
                // it (`corner-continuous`; T377).
                CORNER_MASK => {
                    let n = w as f64;
                    let r = p.state as f64 * p.scale as f64 / 120.0;
                    let (buf, file) = buffer(&shm, &qh, w.max(1), h.max(1), |x, y| {
                        let d = sd_continuous((x as f64 + 0.5 - 2.0 * n, y as f64 + 0.5 - 2.0 * n), (2.0 * n, 2.0 * n), r);
                        let a = ((0.5 - d).clamp(0.0, 1.0) * 255.0).round() as u8;
                        [a, a, a, a]
                    });
                    (buf, file, 0, 0)
                }
                _ => {
                    let [cr, cg, cb] = if styled { styled_color(p.kind, p.state, [r, g, b]) } else { [r, g, b] };
                    let (cr, cb) = if styled && p.dark { (cb, cr) } else { (cr, cb) };
                    let is_bar = p.kind <= mgr::Kind::BarEnd as u32;
                    let thick = ((p.scale as f64 / 120.0).round() as i32).max(1);
                    let (buf, file) = buffer(&shm, &qh, w.max(1), h.max(1), |_, y| {
                        if line && is_bar && y >= h - thick { [0x40, 0xff, 0x00, 255] } else { [cb, cg, cr, 255] }
                    });
                    (buf, file, 0, 0)
                }
            };
            let (a, bb) = if mode == "bad-numbers" { (5, 5) } else { (a, bb) };
            if mode == "truncate" {
                // SAFETY: our own file, made empty.
                unsafe { libc::ftruncate(file.as_raw_fd(), 0) };
            }
            painter.piece(serial, &buf, a, bb);
            if mode == "twice" {
                painter.piece(serial, &buf, a, bb);
            }
            buf.destroy();
            conn.flush().ok();
        }
    }
}
