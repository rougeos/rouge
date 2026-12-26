//! The painter (T120 stage 2; docs/window-frames.md, "Stage 2 in detail"):
//! `rouge_painter_v1` (protocols/rouge-painter-v1.xml), offered to the
//! shell's processes only, the store of the pieces it hands over, keyed by
//! set, and the fallback made in code.
//!
//! All of the protocol's handling is in this file. The painter is one of
//! our own processes, but it hands over buffers and strings, so the model is
//! kept small and strict:
//! - **One painter.** A client binds the global once (a second bind is a
//!   protocol error); a bind by another client replaces the painter, whose
//!   open questions are dropped and whose requests are ignored from then on.
//! - **A violation is a protocol error** (the codes in the XML): one log
//!   line and the client is gone. The shell's restart rule (a longer wait
//!   each time, up to 30 s) bounds a painter that keeps doing it. Not
//!   violations: `failed`, and an answer to a question already closed
//!   (dropped).
//! - **A set comes in at once**, when every piece shown is answered for it:
//!   as a picture, or refused (a `failed`, a question past `ASK_TIMEOUT`,
//!   or no room in the store). A refused piece is drawn by the fallback and
//!   not asked of that painter again for that set, so that one piece never
//!   takes the others away (T867). A set of which nothing could be painted
//!   does not replace a shown one. While a set is coming nothing is asked
//!   for the shown one. Each hello closes every open question.
//! - **A late picture is used** when it comes: its question is over for the
//!   set and for the bounds, not for the painter.
//! - **Wanted means on screen**: rebuilt at each frame from what it draws.
//! - Bounds: `OUTSTANDING_MAX` open questions, one timer for them, at most
//!   `TITLES_MAX` of them titles (the only pieces an app can change without
//!   end); one that nobody wants any more counts until it is answered or its
//!   time is over, since the painter still paints it; what has waited
//!   longest is asked first. A piece's size checked against its kind's
//!   bound, the size asked, its format, stride and offset against the pool,
//!   before a byte is read; the copy made with raw copies into memory
//!   allocated before the pool is touched;
//!   the store capped (`STORE_MAX`, its worst case below), pieces not shown
//!   dropped first; strings from the client escaped then cut when logged.
//!
//! Not handled: big-endian machines; a serial that wraps around 2^32.

use std::{
    collections::{BTreeMap, HashMap, VecDeque},
    time::{Duration, Instant},
};

use smithay::{
    backend::{allocator::Fourcc, renderer::element::memory::MemoryRenderBuffer},
    reexports::{
        calloop::{
            RegistrationToken,
            timer::{TimeoutAction, Timer},
        },
        wayland_server::{
            Client, DataInit, DisplayHandle, New, Resource,
            backend::{ClientId, GlobalId},
            protocol::{wl_buffer::WlBuffer, wl_shm},
        },
    },
    utils::{Logical, Rectangle, Transform},
    wayland::{
        Dispatch2, GlobalDispatch2,
        shm::{BufferAccessError, with_buffer_contents},
    },
};

use crate::screens::ScreenId;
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
use proto::rouge_painter_manager_v1::{Error, Kind, Request, RougePainterManagerV1};

/// The XML as an input of this file, so that a change to it alone rebuilds
/// the code generated from it (the scanner's macro does not tell the
/// compiler, nor the compile cache, that it reads the file).
const _PROTOCOL: &[u8] = include_bytes!("../protocols/rouge-painter-v1.xml");

/// A set's name, in bytes (letters, digits, '.', '_', '-').
const SET_NAME_MAX: usize = 64;
/// A title's text or a cursor's name, in bytes (cut at a character).
pub const TEXT_MAX: usize = 512;
/// What is logged of a string from the client, escaped, in bytes.
const LOGGED_MAX: usize = 256;
/// Questions open at once.
const OUTSTANDING_MAX: usize = 32;
/// Titles among them: an app that changes its title at every frame leaves
/// the rest to everything else.
const TITLES_MAX: usize = OUTSTANDING_MAX / 2;
/// Late questions whose answer is still used, the newest.
const LATE_MAX: usize = OUTSTANDING_MAX;
/// How long a question stays open (the check shortens it).
pub const ASK_TIMEOUT: Duration = Duration::from_secs(5);
/// Hellos allowed in `HELLO_WINDOW`.
const HELLOS_MAX: usize = 4;
const HELLO_WINDOW: Duration = Duration::from_secs(10);
/// Pieces shown at once. More are drawn by the fallback: the windows
/// furthest behind first (frames.rs, `frames_prepare`).
pub const WANTED_MAX: usize = 48;
/// The largest shadow piece, in pixels a side (the protocol's bound). At
/// scale 2 the active window's takes 509, with enough of the window in it
/// for the design's strength and room for its blur to end, and the others'
/// 329 at radius 18, a kit app's. At scale 3 the design's reach fits one up
/// to 20 points; a larger radius there, or a larger scale, has the shadow
/// made in code (frames.rs, `shadow_key`).
pub const SHADOW_SIDE_MAX: u32 = 512;
/// The largest rim piece, in pixels a side (the protocol's bound): the
/// largest radius's corners up to scale 3 (frames.rs, `rim_key`).
const RIM_SIDE_MAX: u32 = 256;
/// The largest piece but the spinner's sheet, in bytes: a shadow of 512x512
/// or a title of 2048x128.
const PIECE_MAX: usize = 1024 * 1024;
/// The spinner's sheet at its bound (1012x1012, under 4 MiB): one is shown
/// at a time, at most two sizes kept while the scale changes.
const SPINNER_MAX: usize = 1012 * 1012 * 4;
/// The store, both sets together. Its worst case: a shown set and a coming
/// one, each of `WANTED_MAX` pieces of `PIECE_MAX` bytes and a spinner's
/// sheet (about 104 MiB); what a desktop uses is a few MiB (a shadow and a
/// mask a radius, a title a window, a sheet while a window is stuck).
const STORE_MAX: usize = 2 * (WANTED_MAX * PIECE_MAX + SPINNER_MAX);
/// Pieces stored, both sets together.
const STORED_MAX: usize = 4 * WANTED_MAX;
/// Refusals remembered, a set.
const REFUSED_MAX: usize = 4 * WANTED_MAX;
/// The fallback pictures kept, in bytes.
const FALLBACK_MAX: usize = 4 * 1024 * 1024;
/// The largest corner radius, in points.
pub const RADIUS_MAX: u32 = 32;

/// The kinds, as on the wire.
pub const BAR_START: u32 = Kind::BarStart as u32;
pub const BAR_MIDDLE: u32 = Kind::BarMiddle as u32;
pub const BAR_END: u32 = Kind::BarEnd as u32;
pub const BUTTON: u32 = Kind::Button as u32;
pub const SHADOW: u32 = Kind::Shadow as u32;
pub const CORNER_MASK: u32 = Kind::CornerMask as u32;
pub const TITLE: u32 = Kind::Title as u32;
pub const CURSOR: u32 = Kind::Cursor as u32;
pub const SPINNER: u32 = Kind::Spinner as u32;
pub const RIM: u32 = Kind::Rim as u32;

/// The spinner's phases in a sheet (one turn), and its cells a row.
pub const SPINNER_PHASES: u32 = 116;
pub const SPINNER_COLUMNS: u32 = 11;
/// The largest cell asked, in pixels (32 points up to about 2.9 pixels a
/// point; beyond, drawn scaled), so that a sheet stays under 4 MiB.
pub const SPINNER_CELL_MAX: u32 = 92;

/// The largest piece of a kind, in pixels; None: no such kind.
fn bound(kind: u32) -> Option<(u32, u32)> {
    Some(match kind {
        BAR_START | BAR_END => (256, 128),
        BAR_MIDDLE => (1024, 128),
        BUTTON | CORNER_MASK => (128, 128),
        CURSOR => (256, 256),
        SHADOW => (SHADOW_SIDE_MAX, SHADOW_SIDE_MAX),
        TITLE => (2048, 128),
        SPINNER => (SPINNER_COLUMNS * SPINNER_CELL_MAX, SPINNER_COLUMNS * SPINNER_CELL_MAX),
        RIM => (RIM_SIDE_MAX, RIM_SIDE_MAX),
        _ => return None,
    })
}

/// Whether a state is one of its kind's.
fn state_ok(kind: u32, state: u32) -> bool {
    match kind {
        BAR_START | BAR_MIDDLE | BAR_END | TITLE => state <= 1,
        BUTTON => state < 12,
        SHADOW => (1..=RADIUS_MAX).contains(&(state >> 1)),
        CORNER_MASK | RIM => (1..=RADIUS_MAX).contains(&state),
        CURSOR => state < 256,
        SPINNER => state == 0,
        _ => false,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Appearance {
    Light,
    Dark,
}

/// What a piece is asked as: everything that changes its pixels. Made only
/// by `Key::new`, which holds it to its kind's rules.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Key {
    kind: u32,
    state: u32,
    /// In pixels.
    width: u32,
    height: u32,
    /// The output's scale in 120ths.
    scale: u32,
    appearance: Appearance,
    /// A title's text or a cursor's name, at most `TEXT_MAX` bytes; empty
    /// for every other kind.
    text: String,
}

impl Key {
    /// Its width, in pixels.
    pub fn width(&self) -> u32 {
        self.width
    }

    /// A key within its kind's bound and states, with a positive scale, its
    /// text cut to `TEXT_MAX` (and empty but for a title or a cursor); None
    /// if it cannot be asked.
    pub fn new(kind: u32, state: u32, width: u32, height: u32, scale: u32, appearance: Appearance, text: &str) -> Option<Key> {
        let (bw, bh) = bound(kind)?;
        if width == 0 || height == 0 || width > bw || height > bh || scale == 0 || !state_ok(kind, state) {
            return None;
        }
        if !text.is_empty() && kind != TITLE && kind != CURSOR {
            return None;
        }
        if kind == SPINNER && (width != height || !width.is_multiple_of(SPINNER_COLUMNS)) {
            return None;
        }
        Some(Key { kind, state, width, height, scale, appearance, text: cut(text, TEXT_MAX).to_string() })
    }

    fn bytes(&self) -> usize {
        self.width as usize * self.height as usize * 4
    }

    /// Whether a piece's two numbers suit its kind.
    fn numbers_ok(&self, a: i32, b: i32) -> bool {
        match self.kind {
            SHADOW => (0..=(self.width.min(self.height) / 2) as i32).contains(&a) && (0..=a).contains(&b),
            CURSOR => (0..self.width as i32).contains(&a) && (0..self.height as i32).contains(&b),
            _ => a == 0 && b == 0,
        }
    }

    /// Whether this kind is kept as bytes (frames.rs and decorations.rs
    /// cut, multiply or copy them for each window) rather than as a
    /// renderer's buffer: all but the cursor.
    fn kept_as_pixels(&self) -> bool {
        self.kind != CURSOR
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

/// A string from the client as logged: escaped, and cut at `LOGGED_MAX`
/// bytes as it is escaped (never more is read than is kept).
fn logged(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        let e: String = c.escape_debug().collect();
        if out.len() + e.len() > LOGGED_MAX {
            break;
        }
        out.push_str(&e);
    }
    out
}

fn name_ok(s: &str) -> bool {
    !s.is_empty() && s.len() <= SET_NAME_MAX && s.bytes().all(|c| c.is_ascii_alphanumeric() || matches!(c, b'.' | b'_' | b'-'))
}

/// A piece the compositor holds: its own copy, once.
pub struct Piece {
    /// For the kinds drawn as they are.
    buf: Option<MemoryRenderBuffer>,
    /// For the kinds frames.rs cuts or multiplies (shadow, rim, corner mask):
    /// premultiplied ARGB, as in memory.
    px: Option<Vec<u8>>,
    /// The kind's two numbers (a shadow's corner and reach, a cursor's hotspot).
    pub a: i32,
    pub b: i32,
    /// Which answer it was: a new piece has a new number.
    pub number: u64,
    bytes: usize,
    used: u64,
}

impl Piece {
    pub fn px(&self) -> Option<&[u8]> {
        self.px.as_deref()
    }
}

struct Set {
    name: String,
    pieces: HashMap<Key, Piece>,
    /// The bytes its pieces hold, kept as they come and go.
    bytes: usize,
    /// The pieces its painter did not paint, or not in time, oldest first:
    /// not asked of it again. At most `REFUSED_MAX`.
    refused: Vec<Key>,
}

impl Set {
    fn new(name: String) -> Set {
        Set { name, pieces: HashMap::new(), bytes: 0, refused: Vec::new() }
    }

    /// Whether nothing is to be asked for a piece: it is here, or refused.
    fn is_answered(&self, key: &Key) -> bool {
        self.pieces.contains_key(key) || self.refused.contains(key)
    }

    /// Remember that a piece is not painted. Past the bound the oldest that
    /// is not shown is forgotten (`wanted` is under the bound).
    fn refuse(&mut self, key: Key, wanted: &[Key]) {
        if self.refused.contains(&key) {
            return;
        }
        if self.refused.len() >= REFUSED_MAX {
            let oldest = self.refused.iter().position(|k| !wanted.contains(k)).unwrap_or(0);
            self.refused.remove(oldest);
        }
        self.refused.push(key);
    }

    /// Whether the set may take the place of `shown`: every piece wanted is
    /// answered, and at least one of them is a picture unless there is
    /// nothing to lose.
    fn is_ready(&self, wanted: &[Key], shown: Option<&Set>) -> bool {
        wanted.iter().all(|k| self.is_answered(k)) && (shown.is_none() || wanted.is_empty() || wanted.iter().any(|k| self.pieces.contains_key(k)))
    }

    fn insert(&mut self, key: Key, piece: Piece) {
        self.refused.retain(|k| *k != key);
        self.bytes += piece.bytes;
        if let Some(old) = self.pieces.insert(key, piece) {
            self.bytes -= old.bytes;
        }
    }

    fn remove(&mut self, key: &Key) {
        if let Some(old) = self.pieces.remove(key) {
            self.bytes -= old.bytes;
        }
    }
}

/// Copy the spinner sheet's cell for `phase` into `dst` (one cell,
/// `side` pixels a side, rows packed): the sheet is `SPINNER_COLUMNS` cells
/// a side, its rows packed, as `copy` keeps every piece (its stride and
/// offset are ours, not the painter's). False, and nothing copied, if
/// either length is not what `side` makes, `side` is 0 or over
/// `SPINNER_CELL_MAX`, or the phase is not one of the 116.
pub fn spinner_cell(sheet: &[u8], side: u32, phase: u32, dst: &mut [u8]) -> bool {
    if side == 0 || side > SPINNER_CELL_MAX || phase >= SPINNER_PHASES {
        return false;
    }
    let n = side as usize;
    let cols = SPINNER_COLUMNS as usize;
    let row = n * 4;
    let sheet_row = row * cols;
    if sheet.len() != sheet_row * n * cols || dst.len() != row * n {
        return false;
    }
    let (cx, cy) = ((phase % SPINNER_COLUMNS) as usize, (phase / SPINNER_COLUMNS) as usize);
    for y in 0..n {
        let from = (cy * n + y) * sheet_row + cx * row;
        dst[y * row..(y + 1) * row].copy_from_slice(&sheet[from..from + row]);
    }
    true
}

/// The one painter.
struct Link {
    res: RougePainterManagerV1,
    client: ClientId,
    /// The shell process's index, for the log.
    proc_: Option<usize>,
    /// The set of its last hello: what it is asked for.
    set: Option<String>,
    hellos: VecDeque<Instant>,
    /// The first serial this link may be asked (serials before it were
    /// another link's).
    first: u32,
}

struct Ask {
    key: Key,
    at: Instant,
}

/// An error's name, as in the XML.
fn code_name(e: Error) -> &'static str {
    match e {
        Error::AlreadyBound => "already_bound",
        Error::Unasked => "unasked",
        Error::BadSize => "bad_size",
        Error::OverBound => "over_bound",
        Error::BadFormat => "bad_format",
        Error::NotShm => "not_shm",
        Error::BadNumbers => "bad_numbers",
        Error::BadSetName => "bad_set_name",
        Error::TooManyHellos => "too_many_hellos",
        Error::BadPool => "bad_pool",
    }
}

/// A protocol error: its code and what the log says.
#[derive(Clone, Copy, Debug)]
struct Violation(Error, &'static str);

/// The painter's global, the painter, and the store.
pub struct Painter {
    _global: GlobalId,
    link: Option<Link>,
    current: Option<Set>,
    /// A new set, switched to when every piece shown has come.
    coming: Option<Set>,
    /// The open questions, by serial; all for the set the link paints.
    asks: HashMap<u32, Ask>,
    /// The questions past their time, by serial: refused for the set, but a
    /// picture that still comes is used.
    late: BTreeMap<u32, Key>,
    /// The last serial given (a serial above it was never asked).
    issued: u32,
    timer: Option<RegistrationToken>,
    pub ask_timeout: Duration,
    /// The store's bound in bytes (`STORE_MAX`; the check lowers it).
    pub store_max: usize,
    /// The pieces shown at the last frame of any screen, and the ones being gathered for
    /// the next of one.
    wanted: Vec<Key>,
    seen: Vec<Key>,
    /// The pieces wanted, the one that has been for longest first: the
    /// order they are asked in.
    queue: Vec<Key>,
    tick: u64,
    fallback: HashMap<Key, MemoryRenderBuffer>,
    fallback_bytes: usize,
    /// The check's pieces as buffers (their key and number), kept while
    /// shown.
    test_bufs: Vec<(Key, u64, MemoryRenderBuffer)>,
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
            link: None,
            current: None,
            coming: None,
            asks: HashMap::new(),
            late: BTreeMap::new(),
            issued: 0,
            timer: None,
            ask_timeout: ASK_TIMEOUT,
            store_max: STORE_MAX,
            wanted: Vec::new(),
            seen: Vec::new(),
            queue: Vec::new(),
            tick: 0,
            fallback: HashMap::new(),
            fallback_bytes: 0,
            test_bufs: Vec::new(),
            test_shown: Vec::new(),
            ready: Vec::new(),
        }
    }

    /// A piece is shown in the frame being built.
    pub fn want(&mut self, key: &Key) {
        if self.seen.len() < WANTED_MAX && !self.seen.contains(key) {
            self.seen.push(key.clone());
        }
    }

    /// The shown set's piece for a key, if it has one (no fallback).
    pub fn current(&mut self, key: &Key) -> Option<&Piece> {
        self.tick += 1;
        let p = self.current.as_mut()?.pieces.get_mut(key)?;
        p.used = self.tick;
        Some(p)
    }

    /// A cursor's picture and its hot spot (pixels), from the shown set;
    /// None while it is asked or without a painter (the built-in arrow).
    pub fn cursor(&mut self, key: &Key) -> Option<(MemoryRenderBuffer, i32, i32)> {
        let p = self.current(key)?;
        Some((p.buf.clone()?, p.a, p.b))
    }

    /// The buffer to draw for a key: the shown set's, else the fallback
    /// made in code (None: nothing is drawn).
    fn drawn(&mut self, key: &Key) -> Option<MemoryRenderBuffer> {
        if let Some(p) = self.current(key) {
            if let Some(b) = &p.buf {
                return Some(b.clone());
            }
            let number = p.number;
            if let Some((_, _, b)) = self.test_bufs.iter().find(|(k, n, _)| k == key && *n == number) {
                return Some(b.clone());
            }
            let p = self.current(key)?;
            let b = MemoryRenderBuffer::from_slice(p.px()?, Fourcc::Argb8888, (key.width as i32, key.height as i32), 1, Transform::Normal, None);
            self.test_bufs.retain(|(k, _, _)| k != key);
            self.test_bufs.push((key.clone(), number, b.clone()));
            return Some(b);
        }
        if let Some(b) = self.fallback.get(key) {
            return Some(b.clone());
        }
        // Only pictures are kept: a kind with none costs nothing here.
        let b = fallback(key)?;
        if self.fallback_bytes + key.bytes() > FALLBACK_MAX {
            self.fallback.clear();
            self.fallback_bytes = 0;
        }
        self.fallback_bytes += key.bytes();
        self.fallback.insert(key.clone(), b.clone());
        Some(b)
    }

    fn painting(&mut self) -> Option<&mut Set> {
        let name = self.link.as_ref()?.set.clone()?;
        if self.coming.is_some() {
            return self.coming.as_mut().filter(|c| c.name == name);
        }
        self.current.as_mut().filter(|c| c.name == name)
    }

    /// Make room for one piece of `bytes` (`make_room`).
    fn make_room(&mut self, bytes: usize) -> bool {
        make_room(&mut self.current, &mut self.coming, &self.wanted, bytes, self.store_max)
    }

    /// A piece the painter does not paint: the fallback is drawn, and it is
    /// not asked again for the set being painted.
    fn refuse(&mut self, key: Key) {
        let wanted = std::mem::take(&mut self.wanted);
        if let Some(s) = self.painting() {
            s.refuse(key, &wanted);
        }
        self.wanted = wanted;
    }

    /// Close every question. Those that were late are asked again: their
    /// answers are dropped from now on.
    fn close_asks(&mut self) {
        self.asks.clear();
        for key in std::mem::take(&mut self.late).into_values() {
            for s in [&mut self.current, &mut self.coming].into_iter().flatten() {
                s.refused.retain(|k| *k != key);
            }
        }
    }
}

/// `queue` for what is wanted now: what it already held keeps its order,
/// and what is new comes after it, in the order of `wanted`.
fn requeue(queue: &mut Vec<Key>, wanted: &[Key]) {
    queue.retain(|k| wanted.contains(k));
    for k in wanted {
        if !queue.contains(k) {
            queue.push(k.clone());
        }
    }
}

/// What to ask next of the pieces `missing`, in their order: none that is
/// open already, and within the bounds on the open questions (`open`: their
/// keys).
fn to_ask(missing: Vec<Key>, open: &[&Key]) -> Vec<Key> {
    let mut titles = open.iter().filter(|k| k.kind == TITLE).count();
    let mut room = OUTSTANDING_MAX.saturating_sub(open.len());
    let mut ask = Vec::new();
    for k in missing {
        if room == 0 {
            break;
        }
        if open.contains(&&k) || (k.kind == TITLE && titles >= TITLES_MAX) {
            continue;
        }
        titles += usize::from(k.kind == TITLE);
        room -= 1;
        ask.push(k);
    }
    ask
}

/// Make room in the two sets for one piece of `bytes`: pieces not shown
/// (not in `wanted`) go first, oldest first, from both sets, until the
/// store's bytes and count are within `store_max` and `STORED_MAX`. False
/// if there is no room even so (what is shown is never evicted).
fn make_room(current: &mut Option<Set>, coming: &mut Option<Set>, wanted: &[Key], bytes: usize, store_max: usize) -> bool {
    loop {
        let sets = || current.iter().chain(coming.iter());
        let total: usize = sets().map(|s| s.bytes).sum();
        let count: usize = sets().map(|s| s.pieces.len()).sum();
        if total + bytes <= store_max && count < STORED_MAX {
            return true;
        }
        let victim = [&*current, &*coming]
            .iter()
            .enumerate()
            .filter_map(|(i, s)| s.as_ref().map(|s| (i, s)))
            .flat_map(|(i, s)| s.pieces.iter().map(move |(k, p)| (i, k, p.used)))
            .filter(|(_, k, _)| !wanted.contains(k))
            .min_by_key(|(_, _, used)| *used)
            .map(|(i, k, _)| (i, k.clone()));
        let Some((i, k)) = victim else { return false };
        let set = if i == 0 { current.as_mut() } else { coming.as_mut() };
        if let Some(s) = set {
            s.remove(&k);
        }
    }
}

fn fallback(key: &Key) -> Option<MemoryRenderBuffer> {
    let px = fallback_px(key)?;
    Some(MemoryRenderBuffer::from_slice(&px, Fourcc::Argb8888, (key.width as i32, key.height as i32), 1, Transform::Normal, None))
}

/// Fallback pictures, made in code (premultiplied ARGB, as in memory): a
/// plain light bar (paler when inactive), a gray disc for a button
/// (lighter when inactive, darker when pressed); nothing for a title or a
/// corner (square), for a shadow or a rim (frames.rs makes its own), and
/// nothing for a cursor (the built-in arrow is drawn instead).
pub fn fallback_px(key: &Key) -> Option<Vec<u8>> {
    if !matches!(key.kind, BAR_START | BAR_MIDDLE | BAR_END | BUTTON) {
        return None;
    }
    let (w, h) = (key.width as usize, key.height as usize);
    // Inactive is closer to the ground (paler in light, darker in dark), so
    // that with no painter a person can still tell which window has the
    // keyboard; a pressed button is darker. In the window's own appearance:
    // a dark window never has a white bar or button (T812).
    let (light, dark): (u8, u8) = match (key.kind, key.state) {
        (BUTTON, s) if s % 4 == 2 => (0x50, 0x60),
        (BUTTON, s) if s % 4 == 3 => (0xc0, 0x48),
        (BUTTON, _) => (0x80, 0x90),
        (_, 0) => (0xd8, 0x38),
        _ => (0xf0, 0x26),
    };
    let v = if key.appearance == Appearance::Dark { dark } else { light };
    let grey = [v, v, v, 0xff];
    let mut px = vec![0u8; w * h * 4];
    if key.kind == BUTTON {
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
    } else {
        for c in px.as_chunks_mut::<4>().0 {
            c.copy_from_slice(&grey);
        }
    }
    Some(px)
}

impl Comp {
    fn painter_who(&self) -> String {
        match self.painter.link.as_ref().and_then(|l| l.proc_) {
            Some(i) => format!("shell process {i}"),
            None => "the painter".into(),
        }
    }

    fn is_link(&self, res: &RougePainterManagerV1) -> bool {
        self.painter.link.as_ref().is_some_and(|l| l.res == *res)
    }

    /// A protocol error: one line naming the client that made it (not
    /// always the live painter), and the client is gone.
    fn painter_violation(&mut self, res: &RougePainterManagerV1, v: Violation) {
        let who = match res.client().and_then(|c| c.get_data::<ClientState>().and_then(|d| d.shell)) {
            Some(i) => format!("shell process {i}"),
            None => "a client".into(),
        };
        tracing::warn!("painter: {who}: protocol error {}: {}", code_name(v.0), v.1);
        res.post_error(v.0, v.1);
        if self.is_link(res) {
            self.painter_link_gone();
        }
    }

    /// Before each frame: gather what is shown (the check's pieces, the
    /// frames), then ask for what is missing.
    pub fn painter_frame(&mut self, screen: ScreenId) {
        // The screen this pass draws, and its scale: read here for all that is prepared for it.
        let scale = self.draw_scale(screen);
        self.painter.seen.clear();
        let shown = std::mem::take(&mut self.painter.test_shown);
        self.painter.ready.clear();
        for (k, r) in &shown {
            self.painter.want(k);
            if let Some(b) = self.painter.drawn(k) {
                self.painter.ready.push((b, (k.width as i32, k.height as i32), *r));
            }
        }
        let painter = &mut self.painter;
        painter.test_bufs.retain(|(k, _, _)| shown.iter().any(|(s, _)| s == k));
        painter.test_shown = shown;
        self.frames_prepare(screen, scale);
        self.grips_show_prepare(screen, scale);
        // What every screen's last frame wanted is wanted still: a pass prepares one screen's.
        let p = &mut self.painter;
        if p.seen != self.screens[screen].wanted {
            std::mem::swap(&mut self.screens[screen].wanted, &mut p.seen);
            p.wanted.clear();
            for s in self.screens.ids() {
                for k in &self.screens[s].wanted {
                    if !p.wanted.contains(k) {
                        p.wanted.push(k.clone());
                    }
                }
            }
            requeue(&mut p.queue, &p.wanted);
            self.painter_maybe_switch();
            self.painter_pump();
        }
    }

    /// Ask the painter for what is shown and missing from the set it paints.
    fn painter_pump(&mut self) {
        let p = &mut self.painter;
        let Some(res) = p.link.as_ref().map(|l| l.res.clone()) else { return };
        let queue = p.queue.clone();
        let Some(set) = p.painting() else { return };
        let missing: Vec<Key> = queue.into_iter().filter(|k| !set.is_answered(k)).collect();
        let open: Vec<&Key> = p.asks.values().map(|a| &a.key).collect();
        let next = to_ask(missing, &open);
        let mut sent = false;
        for k in next {
            let Ok(kind) = Kind::try_from(k.kind) else { continue };
            // Serials wrap after 2^32 questions: not handled.
            p.issued = p.issued.wrapping_add(1);
            let serial = p.issued;
            let appearance = match k.appearance {
                Appearance::Light => proto::rouge_painter_manager_v1::Appearance::Light,
                Appearance::Dark => proto::rouge_painter_manager_v1::Appearance::Dark,
            };
            res.paint(serial, kind, k.state, k.scale, appearance, k.width, k.height, k.text.clone());
            p.asks.insert(serial, Ask { key: k, at: Instant::now() });
            sent = true;
        }
        if sent && p.timer.is_none() {
            let delay = p.ask_timeout;
            match self.handle.insert_source(Timer::from_duration(delay), |_, _, state| state.painter_expire()) {
                Ok(t) => self.painter.timer = Some(t),
                Err(e) => tracing::warn!("painter: the questions' timer could not be registered: {e}"),
            }
        }
    }

    /// The one timer: close the questions past their end, then wait for
    /// the oldest still open, or stop.
    fn painter_expire(&mut self) -> TimeoutAction {
        let now = Instant::now();
        let limit = self.painter.ask_timeout;
        let late: Vec<u32> = self.painter.asks.iter().filter(|(_, a)| now.duration_since(a.at) >= limit).map(|(s, _)| *s).collect();
        if !late.is_empty() {
            let mut told = 0;
            for s in late {
                let p = &mut self.painter;
                // One that nobody wants any more is only closed.
                let Some(a) = p.asks.remove(&s).filter(|a| p.wanted.contains(&a.key)) else { continue };
                p.refuse(a.key.clone());
                p.late.insert(s, a.key);
                if p.late.len() > LATE_MAX {
                    p.late.pop_first();
                }
                told += 1;
            }
            if told > 0 {
                tracing::warn!("painter: {told} questions were not answered in time; their fallback is drawn until they are");
            }
            self.painter_maybe_switch();
            self.painter_pump();
        }
        match self.painter.asks.values().map(|a| a.at).min() {
            Some(oldest) => TimeoutAction::ToDuration((oldest + limit).saturating_duration_since(now) + Duration::from_millis(1)),
            None => {
                self.painter.timer = None;
                TimeoutAction::Drop
            }
        }
    }

    /// Switch to the coming set if every piece shown is answered for it
    /// (`Set::is_ready`).
    fn painter_maybe_switch(&mut self) {
        let p = &mut self.painter;
        let Some(c) = p.coming.take_if(|c| c.is_ready(&p.wanted, p.current.as_ref())) else { return };
        let (name, n) = (c.name.clone(), c.pieces.len());
        let refused = p.wanted.iter().filter(|k| !c.pieces.contains_key(*k)).count();
        let old = p.current.replace(c);
        tracing::info!(
            "painter: switched to set `{name}` ({n} pieces{}){}",
            if refused > 0 { format!(", {refused} drawn by the fallback") } else { String::new() },
            old.map_or(String::new(), |o| format!("; set `{}` dropped", o.name))
        );
        self.schedule_redraw();
        self.painter_pump();
    }

    fn painter_link_gone(&mut self) {
        let who = self.painter_who();
        self.painter.link = None;
        self.painter.close_asks();
        if let Some(c) = self.painter.coming.take() {
            let keep = self.painter.current.as_ref().map_or("the fallback".to_string(), |c| format!("set `{}`", c.name));
            tracing::warn!("painter: set `{}` abandoned (its painter is gone); keeping {keep}", c.name);
        }
        // The next painter may paint what this one could not.
        if let Some(c) = &mut self.painter.current {
            c.refused.clear();
            tracing::info!("painter: {who} is gone; set `{}` stays shown", c.name);
        }
    }

    fn painter_bind(&mut self, client: &Client, res: RougePainterManagerV1) {
        let data = client.get_data::<ClientState>();
        let proc_ = data.and_then(|d| d.shell);
        // Once in the client's life: live, replaced or after a destroy.
        if data.is_none_or(|d| d.painter_bound.swap(true, std::sync::atomic::Ordering::Relaxed)) {
            if self.painter.link.as_ref().is_some_and(|l| l.client == client.id()) {
                self.painter_link_gone();
            }
            self.painter_violation(&res, Violation(Error::AlreadyBound, "the global is bound once in a client's life"));
            return;
        }
        if self.painter.link.is_some() {
            let old = self.painter_who();
            self.painter_link_gone();
            let new = proc_.map_or("another client".to_string(), |i| format!("shell process {i}"));
            tracing::info!("painter: {new} replaces {old}");
        }
        let first = self.painter.issued.wrapping_add(1);
        self.painter.link = Some(Link { res, client: client.id(), proc_, set: None, hellos: VecDeque::new(), first });
        // The painter has no surface of its own: binding is how it is in
        // (one declared to reserve space is in by its zone only).
        if let Some(i) = proc_
            && !self.shell[i].reserves
        {
            crate::shell::ready_in(self, i, "it bound the painter's global");
        }
    }

    fn painter_hello(&mut self, res: &RougePainterManagerV1, set: String) {
        if !name_ok(&set) {
            return self.painter_violation(res, Violation(Error::BadSetName, "a set's name is 1 to 64 letters, digits, '.', '_' or '-'"));
        }
        let now = Instant::now();
        let Some(link) = self.painter.link.as_mut() else { return };
        link.hellos.retain(|t| now.duration_since(*t) < HELLO_WINDOW);
        link.hellos.push_back(now);
        if link.hellos.len() > HELLOS_MAX {
            return self.painter_violation(res, Violation(Error::TooManyHellos, "more than 4 hellos in 10 seconds"));
        }
        link.set = Some(set.clone());
        let who = self.painter_who();
        let p = &mut self.painter;
        p.close_asks();
        if p.current.as_ref().is_some_and(|c| c.name == set) {
            if let Some(c) = p.coming.take() {
                tracing::info!("painter: set `{}` cancelled: {who} named the set shown, `{set}`", c.name);
            } else {
                tracing::info!("painter: {who} paints set `{set}`, the one shown");
            }
        } else {
            if let Some(c) = p.coming.replace(Set::new(set.clone())) {
                tracing::info!("painter: set `{}` replaced by set `{set}`", c.name);
            }
            tracing::info!("painter: {who} names set `{set}`: switching to it when its pieces have come");
        }
        self.painter_maybe_switch();
        self.painter_pump();
    }

    /// The piece a reply answers, if its question is open or only late. A
    /// serial never asked of this link is a violation (Err); one asked of it
    /// and already closed (by a hello or an answer, or late when nobody
    /// wanted it) is dropped (None).
    fn painter_ask(&mut self, serial: u32) -> Result<Option<Key>, Violation> {
        let first = self.painter.link.as_ref().map_or(u32::MAX, |l| l.first);
        if serial == 0 || serial < first || serial > self.painter.issued {
            return Err(Violation(Error::Unasked, "a serial never asked of this painter"));
        }
        let p = &mut self.painter;
        Ok(p.asks.remove(&serial).map(|a| a.key).or_else(|| p.late.remove(&serial)))
    }

    fn painter_failed(&mut self, res: &RougePainterManagerV1, serial: u32, reason: &str) {
        let key = match self.painter_ask(serial) {
            Err(v) => return self.painter_violation(res, v),
            Ok(None) => return,
            Ok(Some(k)) => k,
        };
        let who = self.painter_who();
        tracing::warn!("painter: {who} could not paint serial {serial}: {}", logged(reason));
        self.painter.refuse(key);
        self.painter_maybe_switch();
        self.painter_pump();
    }

    fn painter_piece(&mut self, res: &RougePainterManagerV1, serial: u32, buffer: WlBuffer, a: i32, b: i32) {
        let r = self.painter_take_piece(serial, &buffer, a, b);
        // Released at once, whatever became of it.
        buffer.release();
        if let Err(v) = r {
            self.painter_violation(res, v);
        }
    }

    fn painter_take_piece(&mut self, serial: u32, buffer: &WlBuffer, a: i32, b: i32) -> Result<(), Violation> {
        let Some(key) = self.painter_ask(serial)? else { return Ok(()) };
        if !key.numbers_ok(a, b) {
            return Err(Violation(Error::BadNumbers, "a or b out of range for the piece's kind"));
        }
        // The copy and its checks first (into memory of the size asked, at
        // most PIECE_MAX, or SPINNER_MAX for the spinner's sheet), so that
        // a bad buffer evicts nothing; then room. A piece is stored only
        // whole, after its copy: nothing is ever half read.
        let bytes = key.bytes();
        let mut px = vec![0u8; bytes];
        copy(buffer, &key, &mut px)?;
        if !self.painter.make_room(bytes) {
            tracing::warn!("painter: no room for a piece of {bytes} bytes; its fallback is drawn");
            self.painter.refuse(key);
            self.painter_maybe_switch();
            self.painter_pump();
            return Ok(());
        }
        let tick = self.painter.tick;
        let is_current = self.painter.coming.is_none();
        let piece = if key.kept_as_pixels() {
            Piece { buf: None, px: Some(px), a, b, number: u64::from(serial), bytes, used: tick }
        } else {
            let buf = MemoryRenderBuffer::from_slice(&px, Fourcc::Argb8888, (key.width as i32, key.height as i32), 1, Transform::Normal, None);
            Piece { buf: Some(buf), px: None, a, b, number: u64::from(serial), bytes, used: tick }
        };
        if let Some(s) = self.painter.painting() {
            s.insert(key, piece);
        }
        if is_current {
            self.schedule_redraw();
        }
        self.painter_maybe_switch();
        self.painter_pump();
        Ok(())
    }

    /// The check's `test_piece`: show a piece at a place (logical points).
    pub fn painter_test_show(&mut self, key: Key, at: Rectangle<i32, Logical>) {
        self.painter.test_shown.push((key, at));
        self.schedule_redraw();
    }
}

/// Copy a piece's pixels into `dst` (allocated by the caller, of the size
/// asked), after every check.
///
/// The painter may still write to the pool while it is read: that is how
/// every compositor reads `wl_shm`. The bytes copied are only ever shown
/// (or cut and multiplied to be shown); nothing is decided from them, so a
/// torn picture is the worst a racing painter gets. Inside the pool's access nothing is allocated
/// and nothing with a destructor is made: only integer checks and raw
/// copies, never a slice over memory the other process can write.
/// The copy out of a client's shared memory, inside the closure given to
/// Smithay's `with_buffer_contents`; nothing else in that closure reads the
/// pool.
///
/// A pool the client made smaller under us faults (SIGBUS) on this thread.
/// At our Smithay pin (ffdc374943c7) `with_buffer_contents`
/// (src/wayland/shm/mod.rs) calls `Pool::with_data`
/// (src/wayland/shm/pool.rs, lines 103 to 134): it sets the thread-local
/// `SIGBUS_GUARD` (line 42, a plain `Cell<(*const MemMap, bool)>`) to the
/// pool, calls the closure, then reads the guard's mark and returns
/// `BadMap` if it is set. Its handler, on a fault inside the guarded pool,
/// maps anonymous zero pages over the whole pool (`nullify`, MAP_FIXED) and
/// sets the mark; on a fault anywhere else it hands the signal on, and the
/// process dies.
///
/// The compiler knows nothing of the handler, and the guard is a plain
/// cell: with the closure inlined, it may move the guard's setting after
/// the copy (a fault would then kill the compositor), move its reading
/// before the copy, or reuse the `false` it stored instead of reading the
/// cell again (a fault then goes unseen: seen once, a build where the check
/// B6 read "not marked" and took a cut pool's zeroes as a piece). So: a
/// fence before the copy and one after, each with an opaque barrier on the
/// copy's side (`black_box` on the destination: an assembly block the
/// compiler must assume reads and writes any memory, the cell included):
/// the one before keeps the guard's setting ahead of the copy (a fence
/// alone does not, the cell being plain memory the copy does not touch;
/// the outside reading of T106), the one after makes the cell be read
/// again. Only the library can make this
/// airtight (a volatile or atomic mark); until then, if a detection were
/// still missed, what the copy read is the handler's zero pages, never
/// other memory: the copy is never wider than the mapping (checked before
/// it), and the zero pages replace the mapping in place.
///
/// When the pin moves, read `Pool::with_data` again: if the guard is read
/// some other way, this reasoning must be redone (README, security notes).
pub(crate) fn pool_read<D: ?Sized>(dst: &mut D, copy: impl FnOnce(&mut D)) {
    use std::sync::atomic::{Ordering, compiler_fence};
    compiler_fence(Ordering::SeqCst);
    std::hint::black_box(&mut *dst);
    copy(dst);
    // On the destination, as said above. (The earlier form passed `()`;
    // read in the IR of a small sample on the build machine's rustc 1.100,
    // that too gave the assembly barrier with its memory clobber, and the
    // guard was read after it; passing the destination makes this not
    // depend on how a value with no size is lowered.)
    std::hint::black_box(&mut *dst);
    compiler_fence(Ordering::SeqCst);
}

fn copy(buffer: &WlBuffer, key: &Key, dst: &mut [u8]) -> Result<(), Violation> {
    let (bw, bh) = bound(key.kind).ok_or(Violation(Error::OverBound, "an unknown kind"))?;
    let (kw, kh) = (key.width as usize, key.height as usize);
    // It guards the raw writes below.
    if kw == 0 || kh == 0 || dst.len() != kw * kh * 4 {
        return Err(Violation(Error::BadSize, "the piece's memory is not of the size asked"));
    }
    let r = with_buffer_contents(buffer, |ptr, len, d| -> Result<bool, Violation> {
        if d.width <= 0 || d.height <= 0 {
            return Err(Violation(Error::BadSize, "a piece with no pixels"));
        }
        if d.width as u32 > bw || d.height as u32 > bh {
            return Err(Violation(Error::OverBound, "a piece over its kind's bound"));
        }
        if (d.width as usize, d.height as usize) != (kw, kh) {
            return Err(Violation(Error::BadSize, "a piece not of the size asked"));
        }
        let opaque = match d.format {
            wl_shm::Format::Argb8888 => false,
            wl_shm::Format::Xrgb8888 => true,
            _ => return Err(Violation(Error::BadFormat, "argb8888 or xrgb8888 only")),
        };
        let row = kw * 4;
        let (Ok(stride), Ok(offset)) = (usize::try_from(d.stride), usize::try_from(d.offset)) else {
            return Err(Violation(Error::BadFormat, "a negative stride or offset"));
        };
        if stride < row {
            return Err(Violation(Error::BadFormat, "a stride shorter than a row"));
        }
        let end = stride.checked_mul(kh - 1).and_then(|v| v.checked_add(row)).and_then(|v| v.checked_add(offset));
        if end.is_none_or(|e| e > len) {
            return Err(Violation(Error::BadPool, "the buffer runs past its pool"));
        }
        pool_read(&mut *dst, |dst| {
            let out = dst.as_mut_ptr();
            for y in 0..kh {
                // SAFETY: offset + stride * y + row <= len (checked above),
                // the pool maps len bytes (Smithay maps zeroes over a part
                // the client cut away), and dst holds kh rows of `row` bytes.
                unsafe { std::ptr::copy_nonoverlapping(ptr.add(offset + stride * y), out.add(y * row), row) };
            }
        });
        // (Whether it is opaque is the buffer's format, which Smithay keeps
        // apart from the pool: nothing is read from the client's memory but
        // the copy, and everything else is computed from our copy after
        // Smithay's check.)
        Ok(opaque)
    });
    let opaque = match r {
        Ok(r) => r?,
        Err(BufferAccessError::BadMap) => return Err(Violation(Error::BadPool, "its pool could not be read (made smaller)")),
        Err(_) => return Err(Violation(Error::NotShm, "not a wl_shm buffer")),
    };
    if opaque {
        for c in dst.as_chunks_mut::<4>().0 {
            c[3] = 0xff;
        }
    }
    Ok(())
}

impl GlobalDispatch2<RougePainterManagerV1, Comp> for PainterGlobal {
    fn bind(&self, state: &mut Comp, _: &DisplayHandle, client: &Client, res: New<RougePainterManagerV1>, init: &mut DataInit<'_, Comp>) {
        let res = init.init(res, PainterData);
        state.painter_bind(client, res);
    }
}

impl Dispatch2<RougePainterManagerV1, Comp> for PainterData {
    fn request(&self, state: &mut Comp, _: &Client, res: &RougePainterManagerV1, req: Request, _: &DisplayHandle, _: &mut DataInit<'_, Comp>) {
        // A painter replaced by another is ignored (its buffers released).
        if !state.is_link(res) {
            if let Request::Piece { buffer, .. } = req {
                buffer.release();
            }
            return;
        }
        match req {
            Request::Destroy => {}
            Request::Hello { set } => state.painter_hello(res, set),
            Request::Piece { serial, buffer, a, b } => state.painter_piece(res, serial, buffer, a, b),
            Request::Failed { serial, reason } => state.painter_failed(res, serial, &reason),
        }
    }

    fn destroyed(&self, state: &mut Comp, _: ClientId, res: &RougePainterManagerV1) {
        if state.is_link(res) {
            state.painter_link_gone();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_are_bounded() {
        let l = Appearance::Light;
        assert!(Key::new(TITLE, 0, 2048, 128, 120, l, "t").is_some());
        assert!(Key::new(TITLE, 0, 2049, 128, 120, l, "t").is_none());
        assert!(Key::new(TITLE, 2, 10, 10, 120, l, "t").is_none());
        assert!(Key::new(SHADOW, 3, SHADOW_SIDE_MAX, SHADOW_SIDE_MAX + 1, 120, l, "").is_none());
        assert!(Key::new(SHADOW, 1, 100, 100, 120, l, "").is_none(), "radius 0");
        assert!(Key::new(SHADOW, 3, 100, 100, 120, l, "x").is_none(), "text on a shadow");
        assert!(Key::new(99, 0, 1, 1, 120, l, "").is_none());
        assert!(Key::new(BUTTON, 0, 0, 1, 120, l, "").is_none());
        assert!(Key::new(BUTTON, 0, 1, 1, 0, l, "").is_none(), "scale 0");
        let long = "é".repeat(400);
        let k = Key::new(TITLE, 0, 10, 10, 120, l, &long).unwrap();
        assert!(k.text.len() <= TEXT_MAX && long.starts_with(&k.text));
    }

    #[test]
    fn numbers_by_kind() {
        let l = Appearance::Light;
        let s = Key::new(SHADOW, 3, 100, 100, 120, l, "").unwrap();
        assert!(s.numbers_ok(50, 50) && s.numbers_ok(0, 0) && !s.numbers_ok(51, 0) && !s.numbers_ok(10, 11) && !s.numbers_ok(-1, 0));
        let c = Key::new(CURSOR, 0, 32, 32, 120, l, "default").unwrap();
        assert!(c.numbers_ok(31, 0) && !c.numbers_ok(32, 0));
        let b = Key::new(BAR_MIDDLE, 0, 10, 10, 120, l, "").unwrap();
        assert!(b.numbers_ok(0, 0) && !b.numbers_ok(1, 0));
    }

    #[test]
    fn set_keeps_its_total() {
        let k = |w| Key::new(BAR_MIDDLE, 0, w, 1, 120, Appearance::Light, "").unwrap();
        let piece = |bytes| Piece { buf: None, px: None, a: 0, b: 0, number: 0, bytes, used: 0 };
        let mut s = Set::new("a".into());
        s.insert(k(1), piece(4));
        s.insert(k(2), piece(8));
        s.insert(k(1), piece(16));
        assert_eq!(s.bytes, 24);
        s.remove(&k(2));
        s.remove(&k(3));
        assert_eq!(s.bytes, 16);
    }

    fn title(text: &str) -> Key {
        Key::new(TITLE, 0, 40, 10, 120, Appearance::Light, text).unwrap()
    }

    fn button(state: u32) -> Key {
        Key::new(BUTTON, state, 20, 20, 120, Appearance::Light, "").unwrap()
    }

    /// T867: a refused piece is an answer; a set comes in with every piece
    /// answered, and over a shown one only with something painted.
    #[test]
    fn set_is_ready_with_refusals() {
        let piece = || Piece { buf: None, px: None, a: 0, b: 0, number: 0, bytes: 4, used: 0 };
        let (one, two) = (button(0), button(4));
        let wanted = vec![one.clone(), two.clone()];
        let shown = Set::new("a".into());
        let mut s = Set::new("b".into());
        assert!(s.is_ready(&[], Some(&shown)), "nothing is wanted");
        assert!(!s.is_ready(&wanted, None));
        s.refuse(one.clone(), &wanted);
        assert!(!s.is_ready(&wanted, None), "one is still open");
        s.refuse(two.clone(), &wanted);
        assert!(s.is_ready(&wanted, None) && !s.is_ready(&wanted, Some(&shown)), "nothing is painted");
        // The second comes late.
        s.insert(two.clone(), piece());
        assert!(s.is_ready(&wanted, Some(&shown)) && s.refused == [one]);
    }

    #[test]
    fn refusals_are_bounded() {
        let wanted = vec![title("shown")];
        let mut s = Set::new("a".into());
        s.refuse(wanted[0].clone(), &wanted);
        for i in 0..3 * REFUSED_MAX {
            s.refuse(title(&i.to_string()), &wanted);
            s.refuse(title(&i.to_string()), &wanted);
        }
        assert_eq!(s.refused.len(), REFUSED_MAX);
        assert!(s.is_answered(&wanted[0]), "what is shown is remembered");
        assert!(!s.is_answered(&title("0")) && s.is_answered(&title(&(3 * REFUSED_MAX - 1).to_string())), "the oldest goes first");
    }

    #[test]
    fn titles_leave_room_and_the_longest_wait_is_first() {
        let titles: Vec<Key> = (0..40).map(|i| title(&i.to_string())).collect();
        let mut wanted = titles.clone();
        wanted.push(button(0));
        let ask = to_ask(wanted.clone(), &[]);
        assert_eq!(ask.len(), TITLES_MAX + 1);
        assert_eq!(ask.last(), Some(&button(0)));
        // They stay open while others are wanted: no more titles, the rest goes on.
        let open: Vec<&Key> = ask.iter().collect();
        assert_eq!(to_ask(vec![title("new"), button(0), button(4)], &open), [button(4)]);
        let full: Vec<Key> = (0..OUTSTANDING_MAX as u32).map(|w| Key::new(BAR_MIDDLE, 0, w + 1, 1, 120, Appearance::Light, "").unwrap()).collect();
        assert!(to_ask(vec![button(4)], &full.iter().collect::<Vec<_>>()).is_empty());

        // A title that changes goes behind one that was there already.
        let mut queue = Vec::new();
        requeue(&mut queue, &[title("a 1"), title("b")]);
        requeue(&mut queue, &[title("a 2"), title("b"), button(0)]);
        assert_eq!(queue, [title("b"), title("a 2"), button(0)]);
    }

    #[test]
    fn spinner_keys() {
        let l = Appearance::Light;
        // Zero is a multiple of 11: refused before that rule is read.
        assert!(Key::new(SPINNER, 0, 0, 0, 120, l, "").is_none(), "zero");
        assert!(Key::new(SPINNER, 0, 11, 11, 120, l, "").is_some());
        assert!(Key::new(SPINNER, 0, 1012, 1012, 120, l, "").is_some());
        assert!(Key::new(SPINNER, 0, 1023, 1023, 120, l, "").is_none(), "over the bound");
        assert!(Key::new(SPINNER, 0, 1001, 1012, 120, l, "").is_none(), "not square");
        assert!(Key::new(SPINNER, 0, 100, 100, 120, l, "").is_none(), "not a multiple of 11");
        assert!(Key::new(SPINNER, 1, 11, 11, 120, l, "").is_none(), "state 1");
        assert!(Key::new(SPINNER, 0, 11, 11, 120, l, "x").is_none(), "text");
        assert_eq!(Key::new(SPINNER, 0, 1012, 1012, 120, l, "").unwrap().bytes(), SPINNER_MAX);
    }

    #[test]
    fn spinner_cells() {
        for side in [1u32, 7, 32, SPINNER_CELL_MAX] {
            let n = side as usize;
            let w = n * SPINNER_COLUMNS as usize;
            // Each pixel holds its own x and y.
            let mut sheet = vec![0u8; w * w * 4];
            for y in 0..w {
                for x in 0..w {
                    let i = (y * w + x) * 4;
                    sheet[i..i + 4].copy_from_slice(&[(x % 256) as u8, (x / 256) as u8, (y % 256) as u8, (y / 256) as u8]);
                }
            }
            let mut dst = vec![0u8; n * n * 4];
            for phase in 0..SPINNER_PHASES {
                assert!(spinner_cell(&sheet, side, phase, &mut dst));
                let (cx, cy) = ((phase % SPINNER_COLUMNS) as usize * n, (phase / SPINNER_COLUMNS) as usize * n);
                for (y, x) in [(0, 0), (n - 1, n - 1), (0, n - 1)] {
                    let i = (y * n + x) * 4;
                    let (sx, sy) = (cx + x, cy + y);
                    assert_eq!(&dst[i..i + 4], &[(sx % 256) as u8, (sx / 256) as u8, (sy % 256) as u8, (sy / 256) as u8], "side {side} phase {phase}");
                }
            }
            // Lengths not of the side, and phases past the 116th: nothing.
            assert!(!spinner_cell(&sheet[4..], side, 0, &mut dst));
            assert!(!spinner_cell(&sheet, side, 0, &mut dst[4..]));
            assert!(!spinner_cell(&sheet, side, SPINNER_PHASES, &mut dst));
        }
        assert!(!spinner_cell(&[], 0, 0, &mut []));
        let big = (SPINNER_CELL_MAX + 1) as usize;
        assert!(!spinner_cell(&vec![0; big * big * 121 * 4], SPINNER_CELL_MAX + 1, 0, &mut vec![0; big * big * 4]));
    }

    #[test]
    fn store_holds_sheets_at_many_scales() {
        // A painter answering the sheet at every scale, again and again:
        // the store stays within its cap, and the sheet shown stays.
        let key = |scale| Key::new(SPINNER, 0, 1012, 1012, scale, Appearance::Light, "").unwrap();
        let shown = key(240);
        let wanted = vec![shown.clone()];
        let mut current = Some(Set::new("a".into()));
        let mut coming = None;
        let piece = |used| Piece { buf: None, px: None, a: 0, b: 0, number: used, bytes: SPINNER_MAX, used };
        current.as_mut().unwrap().insert(shown.clone(), piece(0));
        for round in 0..3u64 {
            for scale in 120..=720u32 {
                assert!(make_room(&mut current, &mut coming, &wanted, SPINNER_MAX, STORE_MAX));
                current.as_mut().unwrap().insert(key(scale), piece(round * 1000 + scale as u64));
                let s = current.as_ref().unwrap();
                assert!(s.bytes <= STORE_MAX && s.pieces.len() <= STORED_MAX);
                assert!(s.pieces.contains_key(&shown), "the sheet shown is kept");
            }
        }
    }

    #[test]
    fn names_and_logs() {
        assert!(name_ok("rouge-1.2_a") && !name_ok("") && !name_ok("a b") && !name_ok("a\n") && !name_ok(&"a".repeat(65)));
        assert_eq!(logged("a\nb"), "a\\nb");
        assert!(logged(&"\n".repeat(400)).len() <= LOGGED_MAX);
    }
}
