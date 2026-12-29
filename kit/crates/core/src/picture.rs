//! Off-screen pictures: a tree rendered at a size, a scale and an appearance into pixels, with
//! no window (`docs/pictures.md`). The interface builds the tree as it builds a window's, and
//! hands its operations over in one batch with a [`Spec`]; the backend answers with a
//! [`Picture`] or a [`Failure`].
//!
//! Pictures are rendered one at a time, in the order they are asked for; at most [`QUEUE`] wait.
//! The last [`KEPT`] are recorded here for the inspect interface (`pictures`), whichever backend
//! rendered them.

use std::collections::VecDeque;
use std::sync::Mutex;

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::style::Color;

/// The largest picture, in pixels on either side.
pub const MAX_SIDE: u32 = 8192;
/// How many pictures may wait while one renders; one more is refused as [`FailKind::Busy`].
pub const QUEUE: usize = 64;
/// How many recent pictures the inspect interface reports.
pub const KEPT: usize = 16;

/// What to render: a size in points, the pixels per point, the appearance, and the accent when it
/// is not to be the person's.
#[derive(Deserialize, Serialize, Clone, Copy, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Spec {
    pub width: f32,
    pub height: f32,
    pub scale: f32,
    #[serde(default)]
    pub appearance: Appearance,
    #[serde(default, skip_serializing)]
    pub accent: Option<Color>,
}

#[derive(Deserialize, Serialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Appearance {
    #[default]
    Light,
    Dark,
}

impl Spec {
    /// From the interface's JSON (`{"width", "height", "scale", "appearance", "accent"}`).
    pub fn decode(json: &str) -> Result<Spec, Failure> {
        serde_json::from_str(json).map_err(|e| Failure::new(FailKind::Failed, format!("picture spec: {e}")))
    }

    /// The picture's size in pixels: each side rounded up, so the content is never cut.
    pub fn pixels(&self) -> Result<(u32, u32), Failure> {
        let ok = |v: f32| v.is_finite() && v > 0.0;
        if !ok(self.width) || !ok(self.height) || !ok(self.scale) {
            return Err(Failure::new(FailKind::Failed, format!("a picture needs a width, a height and a scale above zero, not {self:?}")));
        }
        let w = (self.width * self.scale).ceil();
        let h = (self.height * self.scale).ceil();
        if w > MAX_SIDE as f32 || h > MAX_SIDE as f32 {
            return Err(Failure::new(FailKind::TooLarge, format!("{w} x {h} pixels, over {MAX_SIDE} on a side")));
        }
        Ok((w as u32, h as u32))
    }

    pub fn is_dark(&self) -> bool {
        self.appearance == Appearance::Dark
    }
}

/// Where a backend hands a picture's result, on its own thread.
pub type Done = Box<dyn FnOnce(Result<Picture, Failure>) + Send>;

/// A rendered picture: `width * height` pixels, four bytes each in memory order B, G, R, A,
/// premultiplied, row 0 at the top (the byte order of a little-endian ARGB8888 buffer).
pub struct Picture {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
}

/// Why a picture was not rendered.
#[derive(Serialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum FailKind {
    /// Over [`MAX_SIDE`] pixels on a side.
    TooLarge,
    /// The tree uses something only a GPU draws; the detail names it.
    NeedsGpu,
    /// [`QUEUE`] pictures were already waiting.
    Busy,
    /// Anything else: a bad spec or batch, or a backend without pictures.
    Failed,
    /// A painter's piece (`crate::painter`) larger than its kind may be.
    OverBound,
    /// A painter's numbers out of range for its piece (`crate::painter::Answer`).
    BadNumbers,
}

impl FailKind {
    pub fn name(self) -> &'static str {
        match self {
            Self::TooLarge => "tooLarge",
            Self::NeedsGpu => "needsGpu",
            Self::Busy => "busy",
            Self::Failed => "failed",
            Self::OverBound => "overBound",
            Self::BadNumbers => "badNumbers",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Failure {
    pub kind: FailKind,
    pub detail: String,
}

impl Failure {
    pub fn new(kind: FailKind, detail: impl Into<String>) -> Self {
        Self { kind, detail: detail.into() }
    }

    /// As the interface receives it: `"KIND: DETAIL"`.
    pub fn message(&self) -> String {
        format!("{}: {}", self.kind.name(), self.detail)
    }
}

// ---------------------------------------------------------------------------------------------
// The record for the inspect interface

struct Record {
    spec: Spec,
    ms: f64,
    bytes: usize,
    failure: Option<Failure>,
}

struct Book {
    rendering: Option<Spec>,
    waiting: usize,
    recent: VecDeque<Record>,
    /// The last picture rendered, for `pictures` with a `path`.
    last: Option<Picture>,
}

static BOOK: Mutex<Book> = Mutex::new(Book { rendering: None, waiting: 0, recent: VecDeque::new(), last: None });

/// A picture is asked for: `false` when [`QUEUE`] are already waiting.
pub fn enqueue() -> bool {
    let mut b = BOOK.lock().unwrap();
    if b.waiting >= QUEUE {
        return false;
    }
    b.waiting += 1;
    true
}

/// The picture asked for first starts rendering.
pub fn started(spec: Spec) {
    let mut b = BOOK.lock().unwrap();
    b.waiting = b.waiting.saturating_sub(1);
    b.rendering = Some(spec);
}

/// The picture rendering is done, in `ms` milliseconds from its start.
pub fn finished(spec: Spec, ms: f64, result: &Result<Picture, Failure>) {
    let mut b = BOOK.lock().unwrap();
    b.rendering = None;
    let (bytes, failure) = match result {
        Ok(p) => (p.pixels.len(), None),
        Err(f) => (0, Some(f.clone())),
    };
    if let Ok(p) = result {
        b.last = Some(Picture { width: p.width, height: p.height, pixels: p.pixels.clone() });
    }
    if b.recent.len() == KEPT {
        b.recent.pop_front();
    }
    b.recent.push_back(Record { spec, ms, bytes, failure });
}

/// The inspect interface's `pictures`: the one rendering (as an element of kind `picture`), how
/// many wait, and the last [`KEPT`], oldest first. With `path`, the last picture rendered is
/// also written there as a PNG (straight alpha, as PNG has it).
pub fn report(path: Option<&str>) -> Result<Value, String> {
    let b = BOOK.lock().unwrap();
    if let Some(path) = path {
        let p = b.last.as_ref().ok_or("no picture has been rendered")?;
        std::fs::write(path, png(p)).map_err(|e| format!("{path}: {e}"))?;
    }
    let recent: Vec<Value> = b
        .recent
        .iter()
        .map(|r| json!({"spec": r.spec, "ms": r.ms, "bytes": r.bytes, "failure": r.failure.as_ref().map(|f| json!({"kind": f.kind, "detail": f.detail}))}))
        .collect();
    Ok(json!({
        "rendering": b.rendering.map(|s| json!({"kind": "picture", "spec": s})),
        "waiting": b.waiting,
        "recent": recent,
    }))
}

/// The picture as a PNG: eight-bit RGBA, straight alpha, stored without compression (these are
/// files for tests and review, read once).
pub fn png(p: &Picture) -> Vec<u8> {
    let mut raw = Vec::with_capacity((p.width as usize * 4 + 1) * p.height as usize);
    for row in p.pixels.chunks_exact(p.width as usize * 4) {
        raw.push(0);
        for px in row.as_chunks::<4>().0 {
            let a = px[3];
            let un = |c: u8| if a == 0 { 0 } else { ((c as u32 * 255 + a as u32 / 2) / a as u32).min(255) as u8 };
            raw.extend_from_slice(&[un(px[2]), un(px[1]), un(px[0]), a]);
        }
    }
    let mut z = vec![0x78, 0x01];
    let mut chunks = raw.chunks(65535).peekable();
    if chunks.peek().is_none() {
        z.extend_from_slice(&[1, 0, 0, 0xff, 0xff]);
    }
    while let Some(c) = chunks.next() {
        z.push(if chunks.peek().is_none() { 1 } else { 0 });
        let n = c.len() as u16;
        z.extend_from_slice(&n.to_le_bytes());
        z.extend_from_slice(&(!n).to_le_bytes());
        z.extend_from_slice(c);
    }
    let (mut s1, mut s2) = (1u32, 0u32);
    for &x in &raw {
        s1 = (s1 + x as u32) % 65521;
        s2 = (s2 + s1) % 65521;
    }
    z.extend_from_slice(&((s2 << 16) | s1).to_be_bytes());
    let mut out = b"\x89PNG\r\n\x1a\n".to_vec();
    let mut ihdr = Vec::new();
    ihdr.extend_from_slice(&p.width.to_be_bytes());
    ihdr.extend_from_slice(&p.height.to_be_bytes());
    ihdr.extend_from_slice(&[8, 6, 0, 0, 0]);
    chunk(&mut out, b"IHDR", &ihdr);
    chunk(&mut out, b"IDAT", &z);
    chunk(&mut out, b"IEND", &[]);
    out
}

fn chunk(out: &mut Vec<u8>, kind: &[u8; 4], data: &[u8]) {
    out.extend_from_slice(&(data.len() as u32).to_be_bytes());
    let start = out.len();
    out.extend_from_slice(kind);
    out.extend_from_slice(data);
    let mut crc = !0u32;
    for &x in &out[start..] {
        crc ^= x as u32;
        for _ in 0..8 {
            crc = if crc & 1 != 0 { (crc >> 1) ^ 0xedb8_8320 } else { crc >> 1 };
        }
    }
    out.extend_from_slice(&(!crc).to_be_bytes());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_spec_gives_its_pixels_rounded_up_and_refuses_what_is_too_large() {
        let s = |w, h, scale| Spec { width: w, height: h, scale, appearance: Appearance::Light, accent: None };
        assert_eq!(s(1024.0, 64.0, 2.0).pixels(), Ok((2048, 128)));
        assert_eq!(s(10.5, 3.2, 1.0).pixels(), Ok((11, 4)));
        assert_eq!(s(4097.0, 10.0, 2.0).pixels().unwrap_err().kind, FailKind::TooLarge);
        assert_eq!(s(0.0, 10.0, 2.0).pixels().unwrap_err().kind, FailKind::Failed);
        assert_eq!(s(10.0, 10.0, f32::NAN).pixels().unwrap_err().kind, FailKind::Failed);
    }

    #[test]
    fn a_png_of_a_picture_has_its_size_and_straight_colours() {
        // One opaque blue pixel, one half-transparent red one (premultiplied: 128 of red).
        let p = Picture { width: 2, height: 1, pixels: vec![255, 0, 0, 255, 0, 0, 128, 128] };
        let f = png(&p);
        assert_eq!(&f[..8], b"\x89PNG\r\n\x1a\n");
        assert_eq!(&f[16..24], &[0, 0, 0, 2, 0, 0, 0, 1]);
        // The stored block holds the filter byte and the straight pixels.
        let at = f.windows(4).position(|w| w == b"IDAT").unwrap() + 4 + 2 + 5;
        assert_eq!(&f[at..at + 9], &[0, 0, 0, 255, 255, 255, 0, 0, 128]);
    }
}
