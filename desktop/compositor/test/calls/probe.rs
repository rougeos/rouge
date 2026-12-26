//! T1582, a measuring build only: every call to the graphics library timed. Put into a copy of
//! the Smithay sources by patch.py; nothing of it is in a build of ours.
//!
//! Off unless `ROUGE_PROBE_OUT` names a file. The other variables each change one thing:
//! `ROUGE_PROBE_DOUBLE` (names, `*` at the end for a prefix: each such call is made twice),
//! `ROUGE_PROBE_HALVE` (`uniforms`: one whose value is set already is not set again; `fbo`: a
//! framebuffer let go of is kept and handed out again; `invalidate`: not called; `clear`: a
//! full clear in its place; `waits`: glWaitSync not called), `ROUGE_PROBE_LEVELS` (the blur
//! halves that many times more, or fewer: two steps each), `ROUGE_PROBE_CHURN` (`fbo:2,tex:1,...`:
//! that many more made and let go of a pass), `ROUGE_PROBE_FINISH` (glFinish after each pass),
//! `ROUGE_PROBE_PLANT` (`name:n`: 2 ms in one such call of every nth pass, to see it named).

use std::{
    cell::RefCell,
    collections::{BTreeMap, HashMap},
    fmt::Write as _,
    io::Write as _,
    sync::{
        OnceLock,
        atomic::{AtomicU64, Ordering::Relaxed},
    },
    time::Instant,
};

use crate::backend::{
    egl::{EGLDisplay, fence::EGLFence},
    renderer::gles::ffi,
};

struct Config {
    out: Option<std::fs::File>,
    double: Vec<String>,
    halve: Vec<String>,
    keep_uniforms: bool,
    keep_fbos: bool,
    levels: i32,
    churn: Vec<(String, u32)>,
    finish: bool,
    plant: Option<(String, u64)>,
    limit_ns: u64,
}

fn config() -> &'static Config {
    static CONFIG: OnceLock<Config> = OnceLock::new();
    CONFIG.get_or_init(|| {
        let var = |n: &str| std::env::var(n).unwrap_or_default();
        let list = |n: &str| var(n).split(',').filter(|s| !s.is_empty()).map(str::to_owned).collect::<Vec<_>>();
        let pair = |s: &str| s.split_once(':').and_then(|(k, v)| Some((k.to_owned(), v.parse::<u64>().ok()?)));
        let halve = list("ROUGE_PROBE_HALVE");
        Config {
            out: std::env::var_os("ROUGE_PROBE_OUT").and_then(|p| std::fs::File::create(p).ok()),
            double: list("ROUGE_PROBE_DOUBLE"),
            keep_uniforms: halve.iter().any(|h| h == "uniforms"),
            keep_fbos: halve.iter().any(|h| h == "fbo"),
            halve,
            levels: var("ROUGE_PROBE_LEVELS").parse().unwrap_or(0),
            churn: list("ROUGE_PROBE_CHURN").iter().filter_map(|s| pair(s)).map(|(k, v)| (k, v as u32)).collect(),
            finish: !var("ROUGE_PROBE_FINISH").is_empty(),
            plant: pair(&var("ROUGE_PROBE_PLANT")),
            limit_ns: var("ROUGE_PROBE_US").parse::<u64>().unwrap_or(1000) * 1000,
        }
    })
}

#[derive(Clone, Copy)]
struct Rec {
    name: &'static str,
    ns: u64,
    bytes: u64,
    objects: u32,
}

#[derive(Clone, Copy, Default)]
struct Sum {
    calls: u64,
    objects: u64,
    bytes: u64,
}

#[derive(Clone, Copy, Default)]
struct Attrib {
    vertex_bytes: u64,
    is_client: bool,
    divisor: u32,
}

#[derive(Default)]
struct State {
    now: Vec<Rec>,
    before: Vec<Rec>,
    pass: u64,
    last_slow: u64,
    since: BTreeMap<&'static str, Sum>,
    total: BTreeMap<&'static str, Sum>,
    boundary_ns: u64,
    planted: u64,
    array_buffer: u32,
    attribs: [Attrib; 16],
    program: u32,
    uniforms: HashMap<(u32, i32), Vec<u8>>,
    fbos: Vec<u32>,
    skipped: u64,
}

thread_local! {
    static STATE: RefCell<State> = RefCell::new(State { now: Vec::with_capacity(8192), before: Vec::with_capacity(8192), ..State::default() });
}

/// Calls recorded on any thread, to see that none is made off the one that draws.
static ALL: AtomicU64 = AtomicU64::new(0);

/// One call as it runs.
pub struct Call(Option<(Instant, &'static str, u64, u32)>);

pub fn call(name: &'static str, bytes: u64, objects: u32) -> Call {
    let c = config();
    if c.out.is_none() {
        return Call(None);
    }
    let from = Instant::now();
    if let Some((planted, every)) = &c.plant
        && planted == name
    {
        STATE.with_borrow_mut(|s| {
            if s.pass % every == 0 && s.planted != s.pass {
                s.planted = s.pass;
                while from.elapsed().as_micros() < 2000 {}
            }
        });
    }
    Call(Some((from, name, bytes, objects)))
}

impl Drop for Call {
    fn drop(&mut self) {
        let Some((from, name, bytes, objects)) = self.0.take() else { return };
        let ns = from.elapsed().as_nanos() as u64;
        ALL.fetch_add(1, Relaxed);
        STATE.with_borrow_mut(|s| s.now.push(Rec { name, ns, bytes, objects }));
    }
}

pub fn halved(what: &str) -> bool {
    config().halve.iter().any(|h| h == what)
}

pub fn levels(n: u32) -> u32 {
    n.saturating_add_signed(config().levels).max(3)
}

pub fn doubled(name: &str) -> bool {
    config().double.iter().any(|d| match d.strip_suffix('*') {
        Some(prefix) => name.starts_with(prefix),
        None => d == name,
    })
}

pub fn use_program(program: u32) {
    STATE.with_borrow_mut(|s| s.program = program);
}

/// A program is linked or deleted: what its uniforms held is not known.
pub fn forget_uniforms() {
    STATE.with_borrow_mut(|s| s.uniforms.clear());
}

/// True when the uniform holds `value` already and is not to be set.
pub fn same_uniform(location: i32, value: &[u8]) -> bool {
    if !config().keep_uniforms {
        return false;
    }
    STATE.with_borrow_mut(|s| {
        let key = (s.program, location);
        if s.uniforms.get(&key).is_some_and(|v| v == value) {
            s.skipped += 1;
            return true;
        }
        s.uniforms.insert(key, value.to_vec());
        false
    })
}

/// # Safety
/// `ids` points at `n` names, as for glDeleteFramebuffers.
pub unsafe fn keep_fbos(n: i32, ids: *const u32) -> bool {
    if !config().keep_fbos {
        return false;
    }
    let ids = unsafe { std::slice::from_raw_parts(ids, n.max(0) as usize) };
    STATE.with_borrow_mut(|s| {
        s.fbos.extend(ids.iter().copied().filter(|&i| i != 0));
        s.skipped += 1;
    });
    true
}

/// # Safety
/// `ids` has room for `n` names, as for glGenFramebuffers.
pub unsafe fn take_fbos(n: i32, ids: *mut u32) -> bool {
    if !config().keep_fbos {
        return false;
    }
    let n = n.max(0) as usize;
    STATE.with_borrow_mut(|s| {
        if s.fbos.len() < n {
            return false;
        }
        for (k, id) in s.fbos.drain(s.fbos.len() - n..).enumerate() {
            unsafe { ids.add(k).write(id) };
        }
        s.skipped += 1;
        true
    })
}

fn element_bytes(kind: u32) -> u64 {
    match kind {
        0x1400 | 0x1401 => 1,               // byte
        0x1402 | 0x1403 | 0x140B => 2,      // short, half float
        _ => 4,                             // int, float, fixed
    }
}

/// What a picture handed over holds, about: none when the pointer is null.
pub fn picture_bytes(w: i32, h: i32, format: u32, kind: u32, pixels: *const std::ffi::c_void) -> u64 {
    if pixels.is_null() {
        return 0;
    }
    let channels = match format {
        0x1908 | 0x80E1 => 4, // RGBA, BGRA
        0x1907 => 3,
        0x8227 | 0x190A => 2,
        _ => 1,
    };
    w.max(0) as u64 * h.max(0) as u64 * channels * element_bytes(kind)
}

pub fn bind_buffer(target: u32, buffer: u32) {
    if target == 0x8892 {
        STATE.with_borrow_mut(|s| s.array_buffer = buffer);
    }
}

pub fn attrib_pointer(index: u32, size: i32, kind: u32, stride: i32) {
    STATE.with_borrow_mut(|s| {
        let is_client = s.array_buffer == 0;
        if let Some(a) = s.attribs.get_mut(index as usize) {
            a.is_client = is_client;
            a.vertex_bytes = if stride > 0 { stride as u64 } else { size.max(0) as u64 * element_bytes(kind) };
        }
    });
}

pub fn attrib_divisor(index: u32, divisor: u32) {
    STATE.with_borrow_mut(|s| {
        if let Some(a) = s.attribs.get_mut(index as usize) {
            a.divisor = divisor;
        }
    });
}

/// What a draw reads from arrays of ours, about: every array last pointed at client memory
/// (also one that is switched off now).
pub fn draw_bytes(count: i32, instances: i32) -> u64 {
    STATE.with_borrow(|s| {
        s.attribs
            .iter()
            .filter(|a| a.is_client)
            .map(|a| {
                let n = if a.divisor == 0 { count.max(0) as u64 } else { (instances.max(0) as u64).div_ceil(a.divisor as u64) };
                n * a.vertex_bytes
            })
            .sum()
    })
}

/// The switches that add to a pass, before its end. The context is current.
pub fn extra(gl: &ffi::Gles2, display: &EGLDisplay) {
    let c = config();
    for (kind, n) in &c.churn {
        for _ in 0..*n {
            // SAFETY: the context is current; what is made here is let go of here.
            unsafe {
                let mut id = 0;
                match kind.as_str() {
                    "fbo" => {
                        let mut tex = 0;
                        gl.GenTextures(1, &mut tex);
                        gl.BindTexture(ffi::TEXTURE_2D, tex);
                        gl.TexImage2D(ffi::TEXTURE_2D, 0, ffi::RGBA as i32, 16, 16, 0, ffi::RGBA, ffi::UNSIGNED_BYTE, std::ptr::null());
                        gl.GenFramebuffers(1, &mut id);
                        gl.BindFramebuffer(ffi::FRAMEBUFFER, id);
                        gl.FramebufferTexture2D(ffi::FRAMEBUFFER, ffi::COLOR_ATTACHMENT0, ffi::TEXTURE_2D, tex, 0);
                        gl.CheckFramebufferStatus(ffi::FRAMEBUFFER);
                        gl.BindFramebuffer(ffi::FRAMEBUFFER, 0);
                        gl.DeleteFramebuffers(1, &id);
                        gl.BindTexture(ffi::TEXTURE_2D, 0);
                        gl.DeleteTextures(1, &tex);
                    }
                    "tex" => {
                        gl.GenTextures(1, &mut id);
                        gl.BindTexture(ffi::TEXTURE_2D, id);
                        gl.TexImage2D(ffi::TEXTURE_2D, 0, ffi::RGBA as i32, 16, 16, 0, ffi::RGBA, ffi::UNSIGNED_BYTE, std::ptr::null());
                        gl.BindTexture(ffi::TEXTURE_2D, 0);
                        gl.DeleteTextures(1, &id);
                    }
                    "buf" => {
                        gl.GenBuffers(1, &mut id);
                        gl.BindBuffer(ffi::ARRAY_BUFFER, id);
                        gl.BufferData(ffi::ARRAY_BUFFER, 64, std::ptr::null(), ffi::STREAM_DRAW);
                        gl.BindBuffer(ffi::ARRAY_BUFFER, 0);
                        gl.DeleteBuffers(1, &id);
                    }
                    "glsync" => {
                        let sync = gl.FenceSync(ffi::SYNC_GPU_COMMANDS_COMPLETE, 0);
                        gl.DeleteSync(sync);
                    }
                    "eglsync" => drop(EGLFence::create(display)),
                    _ => {}
                }
            }
        }
    }
    if c.finish {
        // SAFETY: the context is current; no argument.
        unsafe { gl.Finish() };
    }
}

fn list(out: &mut String, recs: &[Rec]) {
    for r in recs {
        let _ = write!(out, " {}:{:.1}", r.name, r.ns as f64 / 1e3);
    }
}

fn sums(out: &mut String, by: &BTreeMap<&'static str, Sum>) {
    for (name, s) in by {
        let _ = write!(out, " {name}:{}:{}:{}", s.calls, s.objects, s.bytes);
    }
}

/// The calls recorded in this pass so far.
pub fn count() -> usize {
    STATE.with_borrow(|s| s.now.len())
}

/// The calls since `from` (`count`) were one blur's: written now and then.
pub fn blur(from: usize) {
    let Some(out) = &config().out else { return };
    STATE.with_borrow(|s| {
        if s.pass % 50 == 0 {
            let _ = (&*out).write_all(format!("BLUR calls={}\n", s.now.len() - from).as_bytes());
        }
    });
}

/// A pass ends here: what was called since the last end is this pass's.
pub fn boundary() {
    let c = config();
    let Some(out) = &c.out else { return };
    let from = Instant::now();
    STATE.with_borrow_mut(|s| {
        s.pass += 1;
        for r in &s.now {
            for by in [&mut s.since, &mut s.total] {
                let sum = by.entry(r.name).or_default();
                sum.calls += 1;
                sum.objects += r.objects as u64;
                sum.bytes += r.bytes;
            }
        }
        let mut text = String::new();
        let slowest = s.now.iter().enumerate().max_by_key(|(_, r)| r.ns).filter(|(_, r)| r.ns > c.limit_ns);
        if let Some((place, r)) = slowest {
            let gap = if s.last_slow == 0 { 0 } else { s.pass - s.last_slow };
            let lib: u64 = s.now.iter().map(|r| r.ns).sum();
            let _ = writeln!(text, "SLOW pass={} gap={gap} call={} ms={:.3} place={place}/{} libms={:.3}", s.pass, r.name, r.ns as f64 / 1e6, s.now.len(), lib as f64 / 1e6);
            text.push_str("SINCE");
            sums(&mut text, &s.since);
            text.push_str("\nPREV us");
            list(&mut text, &s.before);
            text.push_str("\nTHIS us");
            list(&mut text, &s.now);
            text.push('\n');
            s.since.clear();
            s.last_slow = s.pass;
        }
        std::mem::swap(&mut s.now, &mut s.before);
        s.now.clear();
        s.boundary_ns += from.elapsed().as_nanos() as u64;
        if s.pass % 100 == 0 {
            // What one timed call costs, measured here: the same two readings of the clock and a push.
            let mut scratch: Vec<Rec> = Vec::with_capacity(10000);
            let from = Instant::now();
            for _ in 0..10000 {
                let t = Instant::now();
                ALL.fetch_add(0, Relaxed);
                scratch.push(Rec { name: "", ns: t.elapsed().as_nanos() as u64, bytes: 0, objects: 0 });
            }
            let each = from.elapsed().as_nanos() as f64 / 10000.0;
            std::hint::black_box(&scratch);
            let recorded: u64 = s.total.values().map(|s| s.calls).sum();
            let _ = write!(text, "TOTAL passes={} calls={recorded} elsewhere={} skipped={} call_ns={each:.0} boundary_us={:.2} |",
                s.pass, ALL.load(Relaxed).saturating_sub(recorded + s.now.len() as u64), s.skipped, s.boundary_ns as f64 / 1e3 / s.pass as f64);
            sums(&mut text, &s.total);
            text.push('\n');
        }
        if !text.is_empty() {
            let _ = (&*out).write_all(text.as_bytes());
        }
    });
}
