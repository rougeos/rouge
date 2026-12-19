//! The painter (T120 stage 2; docs/window-frames.md, "Stage 2 in detail"):
//! `rouge_painter_v1` (protocols/rouge-painter-v1.xml), offered to the
//! shell's processes only, the store of the pieces a painter hands over,
//! keyed by set, and the fallback made in code.
//!
//! All of the protocol's handling is in this file. The painter is one of
//! our own processes, but it takes buffers and strings from another
//! process, so it is treated as hostile:
//! - a piece is looked up by its serial first: a serial never asked, or
//!   asked of another painter, is refused and changes nothing;
//! - its buffer's size is checked against its kind's bound, then against
//!   the size asked, then its format, stride and offset against the pool's
//!   real length, all before a byte is read; it is copied at once and the
//!   buffer released;
//! - each painter has at most `OUTSTANDING_MAX` questions open, each with
//!   an end (`ASK_TIMEOUT`); the pieces kept are capped (`STORE_MAX` bytes,
//!   `WANTED_MAX` pieces in use), pieces not in use dropped first;
//! - a set's name, a failure's reason and a title are bounded, and are
//!   only ever logged, compared, or handed back as text to draw;
//! - refusals are logged, `REFUSALS_LOGGED` lines a painter at most;
//! - nothing waits for a painter: until a piece comes, the fallback is drawn.

use std::{
    collections::{HashMap, HashSet},
    time::{Duration, Instant},
};

use smithay::{
    backend::{allocator::Fourcc, renderer::element::memory::MemoryRenderBuffer},
    reexports::{
        calloop::timer::{TimeoutAction, Timer},
        wayland_server::{
            Client, DataInit, DisplayHandle, New, Resource,
            backend::{ClientId, GlobalId, ObjectId},
            protocol::{wl_buffer::WlBuffer, wl_shm},
        },
    },
    utils::{Logical, Rectangle, Transform},
    wayland::{Dispatch2, GlobalDispatch2, shm::with_buffer_contents},
};

use crate::state::{ClientState, Comp};

#[allow(non_upper_case_globals, non_camel_case_types, dead_code, unused_imports, clippy::all)]
mod proto {
    use smithay::reexports::wayland_server;
    use smithay::reexports::wayland_server::protocol::*;
    pub mod __interfaces {
        use smithay::reexports::wayland_server::backend as wayland_backend;
        use smithay::reexports::wayland_server::protocol::__interfaces::*;
        wayland_scanner::generate_interfaces!("protocols/rouge-painter-v1.xml");
    }
    use self::__interfaces::*;
    wayland_scanner::generate_server_code!("protocols/rouge-painter-v1.xml");
}
use proto::rouge_painter_manager_v1::{Kind, Request, RougePainterManagerV1};

/// A set's name, in bytes.
const SET_NAME_MAX: usize = 128;
/// A title's text, in bytes (cut at a character).
pub const TEXT_MAX: usize = 512;
/// A failure's reason, as logged.
const REASON_MAX: usize = 256;
/// Questions open at once, a painter.
const OUTSTANDING_MAX: usize = 32;
/// How long a question stays open.
const ASK_TIMEOUT: Duration = Duration::from_secs(5);
/// The pieces kept, in bytes, the sets together (the current one and the
/// one coming).
const STORE_MAX: usize = 64 * 1024 * 1024;
/// Pieces in use at once.
const WANTED_MAX: usize = 256;
/// Refusals logged, a painter (one more line says the rest are not).
const REFUSALS_LOGGED: u32 = 8;

/// The kinds, as on the wire.
pub const BAR_START: u32 = Kind::BarStart as u32;
pub const BAR_MIDDLE: u32 = Kind::BarMiddle as u32;
pub const BAR_END: u32 = Kind::BarEnd as u32;
pub const BUTTON: u32 = Kind::Button as u32;
pub const SHADOW: u32 = Kind::Shadow as u32;
pub const CORNER_MASK: u32 = Kind::CornerMask as u32;
pub const TITLE: u32 = Kind::Title as u32;
pub const CURSOR: u32 = Kind::Cursor as u32;

/// The largest piece of a kind, in pixels (at any scale); None: no such kind.
pub fn bound(kind: u32) -> Option<(u32, u32)> {
    Some(match kind {
        BAR_START | BAR_END => (256, 256),
        BAR_MIDDLE => (1024, 256),
        BUTTON | CORNER_MASK | CURSOR => (256, 256),
        SHADOW => (512, 512),
        TITLE => (2048, 256),
        _ => return None,
    })
}

/// What a piece is asked as: everything that changes its pixels.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Key {
    pub kind: u32,
    pub state: u32,
    /// In pixels.
    pub width: u32,
    pub height: u32,
    /// The output's scale in 120ths.
    pub scale: u32,
    pub appearance: u32,
    /// A title's text or a cursor's name, at most `TEXT_MAX` bytes.
    pub text: String,
}

impl Key {
    /// A key within its kind's bound, its text cut to `TEXT_MAX`; None if
    /// it cannot be asked.
    pub fn new(kind: u32, state: u32, width: u32, height: u32, scale: u32, text: &str) -> Option<Key> {
        let (bw, bh) = bound(kind)?;
        if width == 0 || height == 0 || width > bw || height > bh {
            return None;
        }
        Some(Key { kind, state, width, height, scale, appearance: 0, text: cut(text, TEXT_MAX).to_string() })
    }
}

/// A string cut to at most `max` bytes, at a character.
fn cut(s: &str, max: usize) -> &str {
    if s.len() <= max {
        return s;
    }
    let mut end = max;
    while !s.is_char_boundary(end) {
        end -= 1;
    }
    &s[..end]
}

/// A piece the compositor holds: its own copy.
pub struct Piece {
    pub buf: MemoryRenderBuffer,
    /// Its pixels (premultiplied ARGB, as in memory), for what is cut or
    /// multiplied from it (frames.rs).
    pub px: Vec<u8>,
    /// Which answer it was (the serial): a new piece has a new number.
    pub number: u64,
    /// The kind's two numbers (a shadow's inset, a cursor's hotspot).
    pub a: i32,
    pub b: i32,
    bytes: usize,
    used: u64,
}

struct Set {
    name: String,
    /// The painter it comes from, while connected.
    link: Option<ObjectId>,
    pieces: HashMap<Key, Piece>,
    failed: HashSet<Key>,
}

impl Set {
    fn new(name: String, link: ObjectId) -> Set {
        Set { name, link: Some(link), pieces: HashMap::new(), failed: HashSet::new() }
    }
    fn bytes(&self) -> usize {
        self.pieces.values().map(|p| p.bytes).sum()
    }
    fn has(&self, k: &Key) -> bool {
        self.pieces.contains_key(k) || self.failed.contains(k)
    }
}

struct Link {
    res: RougePainterManagerV1,
    /// The shell process's index, for the log.
    proc_: Option<usize>,
    outstanding: usize,
    refusals: u32,
    hellos: u32,
}

struct Ask {
    link: ObjectId,
    key: Key,
    set: String,
    at: Instant,
}

/// The painter's global, its painters and the store.
pub struct Painter {
    _global: GlobalId,
    links: HashMap<ObjectId, Link>,
    current: Option<Set>,
    /// A new set, switched to when every piece in use has come.
    coming: Option<Set>,
    asks: HashMap<u32, Ask>,
    serial: u32,
    /// The pieces in use, oldest first.
    wanted: Vec<Key>,
    tick: u64,
    fallback: HashMap<Key, Option<MemoryRenderBuffer>>,
    /// Pieces shown by the check (`test_piece`), with where.
    pub test_shown: Vec<(Key, Rectangle<i32, Logical>)>,
    /// What the next frame draws: a buffer, its size in pixels, and its
    /// rectangle.
    pub ready: Vec<Ready>,
}

pub type Ready = (MemoryRenderBuffer, (i32, i32), Rectangle<i32, Logical>);

pub struct PainterGlobal;
pub struct PainterData;

impl Painter {
    pub fn new(dh: &DisplayHandle) -> Painter {
        let global = dh.create_global::<Comp, RougePainterManagerV1, _>(1, PainterGlobal);
        Painter {
            _global: global,
            links: HashMap::new(),
            current: None,
            coming: None,
            asks: HashMap::new(),
            serial: 0,
            wanted: Vec::new(),
            tick: 0,
            fallback: HashMap::new(),
            test_shown: Vec::new(),
            ready: Vec::new(),
        }
    }

    /// The piece for a key: the current set's, else the fallback made in
    /// code (None: nothing is drawn).
    pub fn piece(&mut self, key: &Key) -> Option<MemoryRenderBuffer> {
        self.tick += 1;
        if let Some(p) = self.current.as_mut().and_then(|s| s.pieces.get_mut(key)) {
            p.used = self.tick;
            return Some(p.buf.clone());
        }
        if self.fallback.len() > WANTED_MAX {
            self.fallback.clear();
        }
        self.fallback.entry(key.clone()).or_insert_with(|| fallback(key)).clone()
    }

    /// The current set's piece for a key, if it has one (no fallback).
    pub fn current(&mut self, key: &Key) -> Option<&Piece> {
        self.tick += 1;
        let p = self.current.as_mut()?.pieces.get_mut(key)?;
        p.used = self.tick;
        Some(p)
    }

    /// What the next frame draws (called before each frame).
    pub fn prepare(&mut self) {
        let shown = std::mem::take(&mut self.test_shown);
        self.ready.clear();
        for (k, r) in &shown {
            if let Some(b) = self.piece(k) {
                self.ready.push((b, (k.width as i32, k.height as i32), *r));
            }
        }
        self.test_shown = shown;
    }

    /// Close the open questions that `gone` says are no longer wanted
    /// (their painter's count goes down with them).
    fn drop_asks(&mut self, gone: impl Fn(&Ask) -> bool) {
        let links = &mut self.links;
        self.asks.retain(|_, a| {
            if !gone(a) {
                return true;
            }
            if let Some(l) = links.get_mut(&a.link) {
                l.outstanding = l.outstanding.saturating_sub(1);
            }
            false
        });
    }

    /// A piece is in use: ask for it if it is missing.
    pub fn want(&mut self, key: Key) {
        if let Some(i) = self.wanted.iter().position(|k| *k == key) {
            let k = self.wanted.remove(i);
            self.wanted.push(k);
            return;
        }
        if self.wanted.len() >= WANTED_MAX {
            self.wanted.remove(0);
        }
        self.wanted.push(key);
    }
}

/// Fallback pictures, made in code: a plain bar, a disc for a button,
/// nothing for a title, a shadow or a corner (square), and nothing for a
/// cursor (the built-in arrow is drawn instead).
fn fallback(key: &Key) -> Option<MemoryRenderBuffer> {
    let (w, h) = (key.width as usize, key.height as usize);
    let grey = [0x80u8, 0x80, 0x80, 0xff];
    let mut px = vec![0u8; w * h * 4];
    match key.kind {
        BAR_START | BAR_MIDDLE | BAR_END => {
            for c in px.as_chunks_mut::<4>().0 {
                c.copy_from_slice(&grey);
            }
        }
        BUTTON => {
            let (cx, cy, r) = (w as f32 / 2.0, h as f32 / 2.0, w.min(h) as f32 / 2.0);
            for y in 0..h {
                for x in 0..w {
                    let d = ((x as f32 + 0.5 - cx).powi(2) + (y as f32 + 0.5 - cy).powi(2)).sqrt();
                    let a = (r - d + 0.5).clamp(0.0, 1.0);
                    let i = (y * w + x) * 4;
                    for (j, g) in grey.iter().enumerate() {
                        px[i + j] = (*g as f32 * a).round() as u8;
                    }
                }
            }
        }
        _ => return None,
    }
    Some(MemoryRenderBuffer::from_slice(&px, Fourcc::Argb8888, (w as i32, h as i32), 1, Transform::Normal, None))
}

impl Comp {
    fn painter_name(&self, link: &ObjectId) -> String {
        match self.painter.links.get(link).and_then(|l| l.proc_) {
            Some(i) => format!("shell process {i}"),
            None => "a painter".into(),
        }
    }

    /// Log a refusal, within the painter's cap.
    fn painter_refuse(&mut self, link: &ObjectId, serial: u32, why: &str) {
        let who = self.painter_name(link);
        let Some(l) = self.painter.links.get_mut(link) else { return };
        l.refusals = l.refusals.saturating_add(1);
        if l.refusals <= REFUSALS_LOGGED {
            tracing::warn!("painter: piece refused from {who}, serial {serial}: {why}");
        } else if l.refusals == REFUSALS_LOGGED + 1 {
            tracing::warn!("painter: {who}: further refusals are not logged");
        }
    }

    /// Ask the painters for what is in use and missing, within each one's cap.
    pub fn painter_pump(&mut self) {
        let p = &mut self.painter;
        let mut sent = false;
        for which in [false, true] {
            let Some(set) = (if which { p.coming.as_ref() } else { p.current.as_ref() }) else { continue };
            let Some(link_id) = set.link.clone() else { continue };
            let Some(link) = p.links.get_mut(&link_id) else { continue };
            for k in &p.wanted {
                if link.outstanding >= OUTSTANDING_MAX {
                    break;
                }
                if set.has(k) || p.asks.values().any(|a| a.set == set.name && a.key == *k) {
                    continue;
                }
                p.serial = p.serial.wrapping_add(1);
                let serial = p.serial;
                link.res.paint(
                    serial,
                    match Kind::try_from(k.kind) {
                        Ok(kind) => kind,
                        Err(_) => continue,
                    },
                    k.state,
                    k.scale,
                    if k.appearance == 1 {
                        proto::rouge_painter_manager_v1::Appearance::Dark
                    } else {
                        proto::rouge_painter_manager_v1::Appearance::Light
                    },
                    k.width,
                    k.height,
                    k.text.clone(),
                );
                link.outstanding += 1;
                p.asks.insert(serial, Ask { link: link_id.clone(), key: k.clone(), set: set.name.clone(), at: Instant::now() });
                sent = true;
            }
        }
        if sent {
            let r = self.handle.insert_source(Timer::from_duration(ASK_TIMEOUT), |_, _, state| {
                state.painter_expire();
                TimeoutAction::Drop
            });
            if let Err(e) = r {
                tracing::warn!("painter: the questions' timer could not be registered: {e}");
            }
        }
    }

    /// Close the questions past their end. One left unanswered for a coming
    /// set abandons it (the current set stays); for the current set, its
    /// piece is drawn by the fallback.
    fn painter_expire(&mut self) {
        let now = Instant::now();
        let late: Vec<u32> =
            self.painter.asks.iter().filter(|(_, a)| now.duration_since(a.at) >= ASK_TIMEOUT).map(|(s, _)| *s).collect();
        if late.is_empty() {
            return;
        }
        let mut abandon = false;
        for s in &late {
            let Some(a) = self.painter.asks.remove(s) else { continue };
            if let Some(l) = self.painter.links.get_mut(&a.link) {
                l.outstanding = l.outstanding.saturating_sub(1);
            }
            if self.painter.coming.as_ref().is_some_and(|c| c.name == a.set) {
                abandon = true;
            } else if let Some(c) = self.painter.current.as_mut().filter(|c| c.name == a.set) {
                c.failed.insert(a.key);
            }
        }
        tracing::warn!("painter: {} questions were not answered within {} s", late.len(), ASK_TIMEOUT.as_secs());
        if abandon && let Some(c) = self.painter.coming.take() {
            self.painter_abandon(c, "it did not answer in time");
        }
        self.painter_pump();
    }

    fn painter_abandon(&mut self, set: Set, why: &str) {
        self.painter.drop_asks(|a| a.set == set.name);
        let keep = self.painter.current.as_ref().map_or("the fallback".to_string(), |c| format!("set `{}`", c.name));
        tracing::warn!("painter: set `{}` abandoned ({why}); keeping {keep}", set.name);
    }

    /// Switch to the coming set if every piece in use has come.
    fn painter_maybe_switch(&mut self) {
        let p = &mut self.painter;
        let Some(c) = p.coming.as_ref() else { return };
        if !p.wanted.iter().all(|k| c.has(k)) {
            return;
        }
        let c = p.coming.take().unwrap();
        let old = p.current.replace(c);
        let new = p.current.as_ref().unwrap();
        tracing::info!(
            "painter: switched to set `{}` ({} pieces, {} failed){}",
            new.name,
            new.pieces.len(),
            new.failed.len(),
            old.map_or(String::new(), |o| format!("; set `{}` dropped", o.name))
        );
        let name = new.name.clone();
        p.drop_asks(|a| a.set != name);
        self.schedule_redraw();
    }

    fn painter_hello(&mut self, link: ObjectId, set: String) {
        let who = self.painter_name(&link);
        if set.is_empty() || set.len() > SET_NAME_MAX || set.chars().any(char::is_control) {
            self.painter_refuse(&link, 0, "a set's name is 1 to 128 bytes, with no control characters");
            return;
        }
        // A painter that names set after set costs a line each, to the cap.
        let quiet = self.painter.links.get_mut(&link).is_some_and(|l| {
            l.hellos = l.hellos.saturating_add(1);
            l.hellos > REFUSALS_LOGGED
        });
        let p = &mut self.painter;
        if p.current.as_ref().is_some_and(|c| c.name == set) {
            p.current.as_mut().unwrap().link = Some(link);
            if !quiet {
                tracing::info!("painter: {who} paints set `{}`, the one shown", set.escape_debug());
            }
            if p.coming.as_ref().is_some_and(|c| c.link.is_none()) {
                p.coming = None;
            }
        } else if p.coming.as_ref().is_some_and(|c| c.name == set) {
            p.coming.as_mut().unwrap().link = Some(link);
        } else {
            if let Some(old) = p.coming.replace(Set::new(set.clone(), link)) {
                if quiet {
                    self.painter.drop_asks(|a| a.set == old.name);
                } else {
                    self.painter_abandon(old, "a newer set was named");
                }
            }
            if !quiet {
                tracing::info!("painter: {who} names set `{}`: switching to it when its pieces have come", set.escape_debug());
            }
        }
        self.painter_pump();
        self.painter_maybe_switch();
    }

    fn painter_failed(&mut self, link: ObjectId, serial: u32, reason: &str) {
        let Some(a) = self.painter_take(&link, serial) else { return };
        let who = self.painter_name(&link);
        tracing::warn!("painter: {who} could not paint serial {serial}: {}", cut(reason, REASON_MAX).escape_debug());
        if let Some(s) = self.painter_set(&a.set) {
            s.failed.insert(a.key);
        }
        self.painter_maybe_switch();
        self.painter_pump();
    }

    fn painter_set(&mut self, name: &str) -> Option<&mut Set> {
        let p = &mut self.painter;
        if p.coming.as_ref().is_some_and(|c| c.name == name) {
            return p.coming.as_mut();
        }
        p.current.as_mut().filter(|c| c.name == name)
    }

    /// The open question a reply answers, taken; None (refused and logged)
    /// if it was not asked of this painter.
    fn painter_take(&mut self, link: &ObjectId, serial: u32) -> Option<Ask> {
        match self.painter.asks.get(&serial) {
            None => {
                self.painter_refuse(link, serial, "not asked");
                None
            }
            Some(a) if a.link != *link => {
                self.painter_refuse(link, serial, "asked of another painter");
                None
            }
            Some(_) => {
                let a = self.painter.asks.remove(&serial)?;
                if let Some(l) = self.painter.links.get_mut(link) {
                    l.outstanding = l.outstanding.saturating_sub(1);
                }
                Some(a)
            }
        }
    }

    fn painter_piece(&mut self, link: ObjectId, serial: u32, buffer: WlBuffer, a: i32, b: i32) {
        let got = self.painter_take(&link, serial).map(|ask| {
            let copied = copy(&buffer, &ask.key);
            (ask, copied)
        });
        // Released at once, whatever became of it.
        buffer.release();
        let Some((ask, copied)) = got else { return };
        let px = match copied {
            Ok(px) => px,
            Err(why) => {
                self.painter_refuse(&link, serial, &why);
                if let Some(s) = self.painter_set(&ask.set) {
                    s.failed.insert(ask.key);
                }
                self.painter_maybe_switch();
                self.painter_pump();
                return;
            }
        };
        // Room for it: pieces not in use go first, oldest first, from the
        // set it is for; past that it is refused.
        // Its pixels are kept twice: as they came, and in the renderer's buffer.
        let bytes = px.len() * 2;
        let wanted: HashSet<Key> = self.painter.wanted.iter().cloned().collect();
        let total = |p: &Painter| p.current.as_ref().map_or(0, Set::bytes) + p.coming.as_ref().map_or(0, Set::bytes);
        while total(&self.painter) + bytes > STORE_MAX {
            let Some(s) = self.painter_set(&ask.set) else { break };
            let victim = s.pieces.iter().filter(|(k, _)| !wanted.contains(k)).min_by_key(|(_, p)| p.used).map(|(k, _)| k.clone());
            match victim {
                Some(k) => {
                    s.pieces.remove(&k);
                }
                None => break,
            }
        }
        if total(&self.painter) + bytes > STORE_MAX {
            self.painter_refuse(&link, serial, "the store is full");
            return;
        }
        let tick = self.painter.tick;
        let key = ask.key.clone();
        let buf = MemoryRenderBuffer::from_slice(&px, Fourcc::Argb8888, (key.width as i32, key.height as i32), 1, Transform::Normal, None);
        let is_current = self.painter.current.as_ref().is_some_and(|c| c.name == ask.set);
        if let Some(s) = self.painter_set(&ask.set) {
            s.failed.remove(&key);
            s.pieces.insert(key, Piece { buf, px, number: u64::from(serial), a, b, bytes, used: tick });
        }
        if is_current {
            self.schedule_redraw();
        }
        self.painter_maybe_switch();
        self.painter_pump();
    }

    fn painter_gone(&mut self, link: &ObjectId) {
        let who = self.painter_name(link);
        self.painter.links.remove(link);
        self.painter.asks.retain(|_, a| a.link != *link);
        if let Some(c) = self.painter.current.as_mut().filter(|c| c.link.as_ref() == Some(link)) {
            c.link = None;
            tracing::info!("painter: {who} is gone; set `{}` stays shown", c.name);
        }
        if self.painter.coming.as_ref().is_some_and(|c| c.link.as_ref() == Some(link))
            && let Some(c) = self.painter.coming.take()
        {
            self.painter_abandon(c, "its painter is gone");
        }
    }

    /// The check's `test_piece`: show a piece at a place (logical points).
    pub fn painter_test_show(&mut self, key: Key, at: Rectangle<i32, Logical>) {
        self.painter.want(key.clone());
        self.painter.test_shown.push((key, at));
        self.painter_pump();
        self.schedule_redraw();
    }
}

/// The piece's pixels, copied (premultiplied ARGB, little-endian as in
/// memory), after every check; or why it is refused.
fn copy(buffer: &WlBuffer, key: &Key) -> Result<Vec<u8>, String> {
    let r = with_buffer_contents(buffer, |ptr, len, d| {
        let (bw, bh) = bound(key.kind).ok_or("an unknown kind")?;
        if d.width <= 0 || d.height <= 0 || d.width as u32 > bw || d.height as u32 > bh {
            return Err(format!("{}x{} is over the bound of its kind ({bw}x{bh})", d.width, d.height));
        }
        if (d.width as u32, d.height as u32) != (key.width, key.height) {
            return Err(format!("wrong size: {}x{}, asked {}x{}", d.width, d.height, key.width, key.height));
        }
        let opaque = match d.format {
            wl_shm::Format::Argb8888 => false,
            wl_shm::Format::Xrgb8888 => true,
            f => return Err(format!("format {f:?}: argb8888 or xrgb8888 only")),
        };
        let (w, h) = (d.width as usize, d.height as usize);
        let row = w * 4;
        let stride = usize::try_from(d.stride).map_err(|_| "a negative stride")?;
        let offset = usize::try_from(d.offset).map_err(|_| "a negative offset")?;
        if stride < row {
            return Err("a stride shorter than a row".into());
        }
        let end = stride.checked_mul(h - 1).and_then(|v| v.checked_add(row)).and_then(|v| v.checked_add(offset));
        if end.is_none_or(|e| e > len) {
            return Err("the buffer runs past its pool".into());
        }
        let mut px = vec![0u8; row * h];
        for y in 0..h {
            // SAFETY: offset + stride * y + row <= len, checked above, and
            // the pool maps len bytes (Smithay catches a pool shrunk under us).
            let src = unsafe { std::slice::from_raw_parts(ptr.add(offset + stride * y), row) };
            px[y * row..(y + 1) * row].copy_from_slice(src);
        }
        if opaque {
            for c in px.as_chunks_mut::<4>().0 {
                c[3] = 0xff;
            }
        }
        Ok(px)
    });
    match r {
        Ok(r) => r.map_err(|e: String| e),
        Err(e) => Err(format!("not a shared-memory buffer ({e:?})")),
    }
}

impl GlobalDispatch2<RougePainterManagerV1, Comp> for PainterGlobal {
    fn bind(&self, state: &mut Comp, _: &DisplayHandle, client: &Client, res: New<RougePainterManagerV1>, init: &mut DataInit<'_, Comp>) {
        let res = init.init(res, PainterData);
        let proc_ = client.get_data::<ClientState>().and_then(|d| d.shell);
        state.painter.links.insert(res.id(), Link { res, proc_, outstanding: 0, refusals: 0, hellos: 0 });
    }

    /// The shell's processes only.
    fn can_view(&self, client: &Client) -> bool {
        crate::shell::is_shell(client)
    }
}

impl Dispatch2<RougePainterManagerV1, Comp> for PainterData {
    fn request(&self, state: &mut Comp, _: &Client, res: &RougePainterManagerV1, req: Request, _: &DisplayHandle, _: &mut DataInit<'_, Comp>) {
        let link = res.id();
        if !state.painter.links.contains_key(&link) {
            return;
        }
        match req {
            Request::Destroy => {}
            Request::Hello { set } => state.painter_hello(link, set),
            Request::Piece { serial, buffer, a, b } => state.painter_piece(link, serial, buffer, a, b),
            Request::Failed { serial, reason } => state.painter_failed(link, serial, &reason),
        }
    }

    fn destroyed(&self, state: &mut Comp, _: ClientId, res: &RougePainterManagerV1) {
        state.painter_gone(&res.id());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_are_bounded() {
        assert!(Key::new(TITLE, 0, 2048, 256, 120, "t").is_some());
        assert!(Key::new(TITLE, 0, 2049, 256, 120, "t").is_none());
        assert!(Key::new(SHADOW, 0, 512, 513, 120, "").is_none());
        assert!(Key::new(99, 0, 1, 1, 120, "").is_none());
        assert!(Key::new(BUTTON, 0, 0, 1, 120, "").is_none());
        let long = "é".repeat(400);
        let k = Key::new(TITLE, 0, 10, 10, 120, &long).unwrap();
        assert!(k.text.len() <= TEXT_MAX && long.starts_with(&k.text));
    }
}
