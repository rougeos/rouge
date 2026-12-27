//! Pictures: an `image` element draws a picture from a file, from bytes or from pixels another
//! process decoded, fitted to its box (`docs/images.md`). The box comes from layout alone, so
//! nothing moves when the picture arrives or fails; until its first picture can be drawn, and when
//! one fails, the element draws what its style draws.
//!
//! Everything here is in our words: where a picture comes from, how it fits, where it sits, the
//! size it is held at. Which library decodes it is the backend's business.

use std::any::Any;
use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock, Weak};

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::protocol::Op;
use crate::record::Record;

/// Where a picture comes from.
#[derive(Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum Source {
    /// A file, by its path.
    Path(String),
    /// Bytes the interface handed over beside its batches ([`put_bytes`]), by their number.
    Bytes(u64),
    /// Pixels decoded elsewhere, handed over beside the batches ([`put_pixels`]), by their number.
    /// Nothing decodes them again.
    Pixels(Named),
}

/// Pixels as an element names them. The element keeps them while it draws them, whoever else lets
/// them go.
#[derive(Clone, Debug)]
pub struct Named {
    pub id: u64,
    /// `None` when they were not held any more when the element was given them.
    pub pixels: Option<Arc<Pixels>>,
}

impl PartialEq for Named {
    fn eq(&self, o: &Named) -> bool {
        self.id == o.id
    }
}

impl Eq for Named {}

impl<'de> Deserialize<'de> for Named {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let id = u64::deserialize(d)?;
        Ok(Named { id, pixels: pixels(id) })
    }
}

/// How a picture fits its box.
#[derive(Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[serde(rename_all = "lowercase")]
pub enum Fit {
    /// Whole, at its own aspect ratio, with spare space on two sides.
    #[default]
    Contain,
    /// Covering the box at its own aspect ratio, the overflow cropped.
    Cover,
    /// Stretched to the box.
    Fill,
    /// At its own size in points (a pixel a point), cropped by the box.
    None,
}

/// Where a picture sits along one axis when it does not fill the box or is cropped.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Place {
    Start,
    #[default]
    Center,
    End,
}

/// Where a picture sits in its box: `center`, `top`, `bottom`, `left`, `right`, `topLeft`,
/// `topRight`, `bottomLeft`, `bottomRight`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Align {
    pub horizontal: Place,
    pub vertical: Place,
}

impl Align {
    pub fn parse(s: &str) -> Option<Align> {
        use Place::*;
        let (horizontal, vertical) = match s {
            "center" => (Center, Center),
            "top" => (Center, Start),
            "bottom" => (Center, End),
            "left" => (Start, Center),
            "right" => (End, Center),
            "topLeft" => (Start, Start),
            "topRight" => (End, Start),
            "bottomLeft" => (Start, End),
            "bottomRight" => (End, End),
            _ => return None,
        };
        Some(Align { horizontal, vertical })
    }

    /// The share of the spare (or cropped) space before the picture, per axis: 0, 0.5 or 1.
    pub fn shares(self) -> [f32; 2] {
        let s = |p: Place| match p {
            Place::Start => 0.0,
            Place::Center => 0.5,
            Place::End => 1.0,
        };
        [s(self.horizontal), s(self.vertical)]
    }
}

impl<'de> Deserialize<'de> for Align {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let s = String::deserialize(d)?;
        Align::parse(&s).ok_or_else(|| serde::de::Error::custom(format!("unknown image align `{s}`")))
    }
}

/// The `image` prop of an `image` element.
#[derive(Deserialize, Clone, Debug, PartialEq)]
pub struct Image {
    pub source: Source,
    #[serde(default)]
    pub fit: Fit,
    #[serde(default)]
    pub align: Align,
}

/// Where a picture stands, as the inspect interface and the element's events say it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum State {
    /// Being read, decoded or put on the GPU; the element draws the picture before it, or its style
    /// alone when there is none.
    Loading,
    /// The next frame draws it: its own size in pixels.
    Shown { width: u32, height: u32 },
    /// It cannot be drawn: what kind of failure, and the text for a log. The element draws its
    /// style alone.
    Failed { kind: FailKind, detail: String },
}

/// Why a picture cannot be drawn, in words an app can branch on (`onError`'s `kind`).
#[derive(Serialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum FailKind {
    /// No file at the path.
    NotFound,
    /// There is something at the path, but it cannot be read (permissions, not a regular file,
    /// a read error).
    Unreadable,
    /// Not a format the framework decodes.
    Unsupported,
    /// A format the framework decodes, but the file or bytes are broken.
    Corrupt,
    /// Larger than the limits (a side over 8192 pixels, or more than 256 MiB; for decoded pixels,
    /// more than [`MAX_PIXELS_BYTES`], or than what is left of [`MAX_ALL_PIXELS_BYTES`]).
    TooLarge,
}

impl FailKind {
    pub fn name(self) -> &'static str {
        match self {
            FailKind::NotFound => "notFound",
            FailKind::Unreadable => "unreadable",
            FailKind::Unsupported => "unsupported",
            FailKind::Corrupt => "corrupt",
            FailKind::TooLarge => "tooLarge",
        }
    }
}

/// What the backend found out about a source that failed to decode, from the source itself and
/// never from the decoder's text: the decoder says only whether a file was missing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Found {
    /// The decoder said the file is missing.
    Missing,
    /// The file could not be opened or read, or is not a regular file.
    Unreadable,
    /// The file is longer than a source may be.
    TooLong,
    /// Its header was read: `format` whether it is a raster format we decode (`None` when no
    /// raster header was recognized at all), `within` whether its dimensions are within the
    /// limits, and `signature` whether its first bytes are those of a format we decode (an SVG
    /// included).
    Header { format: Option<bool>, within: bool, signature: bool },
}

/// The kind of a failure from what was found ([`Found`]).
pub fn fail_kind(found: Found) -> FailKind {
    match found {
        Found::Missing => FailKind::NotFound,
        Found::Unreadable => FailKind::Unreadable,
        Found::TooLong => FailKind::TooLarge,
        // A raster header we recognized: a format we do not decode, too large, or broken after
        // its header.
        Found::Header { format: Some(false), .. } => FailKind::Unsupported,
        Found::Header { format: Some(true), within: false, .. } => FailKind::TooLarge,
        Found::Header { format: Some(true), within: true, .. } => FailKind::Corrupt,
        // No header recognized: broken if it starts as one of ours does, otherwise not ours.
        Found::Header { format: None, signature: true, .. } => FailKind::Corrupt,
        Found::Header { format: None, signature: false, .. } => FailKind::Unsupported,
    }
}

/// Whether `head` (a source's first bytes) starts as a format the framework decodes does: PNG,
/// JPEG, GIF, WebP, BMP, ICO or CUR, or SVG (text that opens with `<svg` or an XML declaration,
/// after a byte-order mark and white space).
pub fn decoded_signature(head: &[u8]) -> bool {
    let raster = head.starts_with(b"\x89PNG\r\n\x1a\n")
        || head.starts_with(&[0xFF, 0xD8, 0xFF])
        || head.starts_with(b"GIF87a")
        || head.starts_with(b"GIF89a")
        || (head.len() >= 12 && &head[..4] == b"RIFF" && &head[8..12] == b"WEBP")
        || head.starts_with(b"BM")
        || head.starts_with(&[0, 0, 1, 0])
        || head.starts_with(&[0, 0, 2, 0]);
    if raster {
        return true;
    }
    let text = head.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(head);
    let start = text.iter().position(|b| !b.is_ascii_whitespace()).unwrap_or(text.len());
    let text = &text[start..];
    text.starts_with(b"<svg") || text.starts_with(b"<?xml") || text.starts_with(b"<!--") || text.starts_with(b"<!DOCTYPE svg")
}

impl State {
    /// The word the inspect interface gives.
    pub fn name(&self) -> &'static str {
        match self {
            State::Loading => "loading",
            State::Shown { .. } => "shown",
            State::Failed { .. } => "failed",
        }
    }
}

/// The size, in device pixels, a picture is decoded at for a box of `drawn` points at `scale`,
/// given the size it is `held` at now. `None`: keep what is held. A new size is asked for when
/// nothing is held, when the box has grown past what is held on either axis, or when it has
/// fallen below half of it on both; the caller waits for the box to be still first
/// ([`RESIZE_SETTLE_MS`]). A fit of [`Fit::None`] is decoded at its own size, never through
/// this.
pub fn target(drawn: [f32; 2], scale: f32, held: Option<[u32; 2]>) -> Option<[u32; 2]> {
    if !(drawn[0] > 0.0 && drawn[1] > 0.0 && scale > 0.0) || !drawn[0].is_finite() || !drawn[1].is_finite() {
        return None;
    }
    let want = [(drawn[0] * scale).ceil().clamp(1.0, 8192.0) as u32, (drawn[1] * scale).ceil().clamp(1.0, 8192.0) as u32];
    match held {
        None => Some(want),
        Some(h) if want[0] > h[0] || want[1] > h[1] => Some(want),
        Some(h) if want[0] * 2 < h[0] && want[1] * 2 < h[1] => Some(want),
        Some(_) => None,
    }
}

/// How long a box must keep one size before a picture is decoded again for it.
pub const RESIZE_SETTLE_MS: u64 = 200;

/// Bytes the interface handed over, by number, until it says they are no longer used.
fn bytes_store() -> &'static Mutex<HashMap<u64, Arc<[u8]>>> {
    static STORE: OnceLock<Mutex<HashMap<u64, Arc<[u8]>>>> = OnceLock::new();
    STORE.get_or_init(Default::default)
}

/// Keeps `data` under `id` for [`Source::Bytes`].
pub fn put_bytes(id: u64, data: Arc<[u8]>) {
    bytes_store().lock().unwrap().insert(id, data);
}

/// Forgets the bytes under `id`; a picture already decoded from them stays.
pub fn drop_bytes(id: u64) {
    bytes_store().lock().unwrap().remove(&id);
}

/// The bytes under `id`, if they are kept.
pub fn bytes(id: u64) -> Option<Arc<[u8]>> {
    bytes_store().lock().unwrap().get(&id).cloned()
}

/// The longest side of a picture handed over as pixels.
pub const MAX_PIXELS_SIDE: u32 = 8192;
/// The most bytes one picture handed over as pixels may have: 128 MiB, 8192 by 4096 pixels.
pub const MAX_PIXELS_BYTES: usize = 128 << 20;
/// The most bytes all the pixels a process holds at once may have: 256 MiB.
pub const MAX_ALL_PIXELS_BYTES: usize = 256 << 20;

/// A picture decoded elsewhere: its size and its pixels, four bytes each (red, green, blue and
/// straight alpha, sRGB), the top row first. The one copy of them in memory: what draws them shares
/// it. They live as long as something holds them: the interface's object, a batch on its way, an
/// element, a template list's record.
pub struct Pixels {
    pub id: u64,
    pub size: [u32; 2],
    pub rgba: Arc<[u8]>,
    /// What the backend made to draw them, kept and dropped with them.
    pub drawn: OnceLock<Box<dyn Any + Send + Sync>>,
}

impl std::fmt::Debug for Pixels {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Pixels({}, {} by {})", self.id, self.size[0], self.size[1])
    }
}

impl PartialEq for Pixels {
    fn eq(&self, o: &Pixels) -> bool {
        self.id == o.id
    }
}

impl Drop for Pixels {
    fn drop(&mut self) {
        let mut store = pixels_store().lock().unwrap();
        store.held.remove(&self.id);
        store.bytes -= self.rgba.len();
    }
}

/// The pixels held now, by number. It holds none itself.
#[derive(Default)]
struct PixelsStore {
    last: u64,
    bytes: usize,
    held: HashMap<u64, Weak<Pixels>>,
}

fn pixels_store() -> &'static Mutex<PixelsStore> {
    static STORE: OnceLock<Mutex<PixelsStore>> = OnceLock::new();
    STORE.get_or_init(Default::default)
}

/// The size of a picture said to be `width` by `height` pixels in `len` bytes, or why it is refused.
/// All three come from another process and are believed only as far as they agree: a side that is
/// no whole number of pixels, or none, and a length that is not the size's are `Corrupt`.
pub fn check_pixels(width: f64, height: f64, len: usize) -> Result<[u32; 2], FailKind> {
    let side = |v: f64| {
        if !v.is_finite() || v < 1.0 || v.fract() != 0.0 {
            Err(FailKind::Corrupt)
        } else if v > f64::from(MAX_PIXELS_SIDE) {
            Err(FailKind::TooLarge)
        } else {
            Ok(v as u32)
        }
    };
    let size = [side(width)?, side(height)?];
    let bytes = (size[0] as usize).checked_mul(size[1] as usize).and_then(|n| n.checked_mul(4)).ok_or(FailKind::TooLarge)?;
    if bytes > MAX_PIXELS_BYTES {
        return Err(FailKind::TooLarge);
    }
    if bytes != len {
        return Err(FailKind::Corrupt);
    }
    Ok(size)
}

/// Copies a picture's pixels, once, for [`Source::Pixels`], under a number never given twice; or
/// says why it is refused ([`check_pixels`], and `TooLarge` past [`MAX_ALL_PIXELS_BYTES`]).
pub fn put_pixels(width: f64, height: f64, rgba: &[u8]) -> Result<Arc<Pixels>, FailKind> {
    let size = check_pixels(width, height, rgba.len())?;
    let id = {
        let mut store = pixels_store().lock().unwrap();
        store.bytes = store.bytes.checked_add(rgba.len()).filter(|b| *b <= MAX_ALL_PIXELS_BYTES).ok_or(FailKind::TooLarge)?;
        store.last += 1;
        store.last
    };
    // Copied outside the lock: the frame being drawn looks pixels up.
    let made = Arc::new(Pixels { id, size, rgba: Arc::from(rgba), drawn: OnceLock::new() });
    pixels_store().lock().unwrap().held.insert(id, Arc::downgrade(&made));
    Ok(made)
}

/// The pixels under `id`, while something holds them.
pub fn pixels(id: u64) -> Option<Arc<Pixels>> {
    pixels_store().lock().unwrap().held.get(&id)?.upgrade()
}

/// How many pictures are held as pixels, and their bytes.
pub fn pixels_held() -> (usize, usize) {
    let store = pixels_store().lock().unwrap();
    (store.held.len(), store.bytes)
}

/// The number of the pixels a field of a template list's record names, `{"pixels": N}`.
pub fn named_by(field: &Value) -> Option<u64> {
    field.as_object().filter(|o| o.len() == 1)?.get("pixels")?.as_u64()
}

/// The pixels that `ops` name, for a batch to hold until its ops are applied: by then the interface
/// may have let them go.
pub fn named_in(ops: &[Op]) -> Vec<Arc<Pixels>> {
    let prop = |props: &Map<String, Value>| props.get("image")?.get("source").and_then(named_by);
    let mut out = vec![];
    for op in ops {
        match op {
            Op::Create { props, .. } | Op::Patch { changes: props, .. } => out.extend(prop(props).and_then(pixels)),
            Op::Records { records, .. } => out.extend(records.iter().flat_map(fields_named).filter_map(pixels)),
            _ => {}
        }
    }
    out
}

/// The numbers of the pixels that a template list's record names in its fields.
pub fn fields_named(record: &Record) -> impl Iterator<Item = u64> + '_ {
    record.values().iter().filter_map(|field| field.number_named("pixels"))
}

/// The size, in points, of a picture of `size` pixels fitted whole in a box: its own shape, as
/// large as the box takes. No side is under a point, so a very long picture is still seen.
pub fn fitted(size: [u32; 2], inside: [f32; 2]) -> [f32; 2] {
    let [w, h] = size.map(|v| v as f32);
    let scale = (inside[0] / w).min(inside[1] / h);
    [(w * scale).max(1.0).min(inside[0]), (h * scale).max(1.0).min(inside[1])]
}

/// What is wrong with an image element that its types could not catch, for the development
/// log: no `image` prop; a box that its style does not give (both sides, or one side and an
/// aspect ratio; a side is also given by insets on its two edges), since the picture's own size
/// never sets it; an empty accessible name.
pub fn warnings(id: crate::NodeId, props: &crate::props::Props) -> Vec<String> {
    let mut out = vec![];
    if props.image.is_none() {
        out.push(format!("image {id}: no `image` prop (its source)"));
    }
    let styles = [props.tw.as_deref(), props.style.as_deref()];
    let has = |f: fn(&crate::style::Style) -> bool| styles.iter().flatten().any(|s| f(s));
    let pinned = |s: &crate::style::Style| s.abs.filter(|a| !a.in_flow);
    let w = has(|s| s.w.is_some()) || styles.iter().flatten().any(|s| pinned(s).is_some_and(|a| a.left.is_some() && a.right.is_some()));
    let h = has(|s| s.h.is_some()) || styles.iter().flatten().any(|s| pinned(s).is_some_and(|a| a.top.is_some() && a.bottom.is_some()));
    let aspect = has(|s| s.aspect.is_some());
    if !(w && h || (w || h) && aspect) {
        out.push(format!(
            "image {id}: no size of its own (give it a width and a height, or one of them and an aspect ratio); \
             the picture's size never sets its box, so it is laid out as an empty view"
        ));
    }
    if props.label.as_deref().is_some_and(|l| l.trim().is_empty()) {
        out.push(format!("image {id}: an empty label (say what the picture shows, or mark it decorative)"));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_prop_reads_with_its_defaults() {
        let i: Image = serde_json::from_str(r#"{"source":{"path":"/a.png"}}"#).unwrap();
        assert_eq!(i, Image { source: Source::Path("/a.png".into()), fit: Fit::Contain, align: Align::default() });
        let i: Image = serde_json::from_str(r#"{"source":{"bytes":7},"fit":"cover","align":"bottomRight"}"#).unwrap();
        assert_eq!(i.source, Source::Bytes(7));
        assert_eq!(i.fit, Fit::Cover);
        assert_eq!(i.align.shares(), [1.0, 1.0]);
        let i: Image = serde_json::from_str(r#"{"source":{"pixels":0}}"#).unwrap();
        assert!(matches!(i.source, Source::Pixels(Named { id: 0, pixels: None })), "a number nothing holds");
        assert!(serde_json::from_str::<Image>(r#"{"source":{"path":"/a"},"align":"middle"}"#).is_err());
        assert!(serde_json::from_str::<Image>(r#"{"source":{"path":"/a"},"fit":"scale-down"}"#).is_err());
    }

    #[test]
    fn every_align_name_reads() {
        for (s, want) in [
            ("center", [0.5, 0.5]),
            ("top", [0.5, 0.0]),
            ("bottom", [0.5, 1.0]),
            ("left", [0.0, 0.5]),
            ("right", [1.0, 0.5]),
            ("topLeft", [0.0, 0.0]),
            ("topRight", [1.0, 0.0]),
            ("bottomLeft", [0.0, 1.0]),
            ("bottomRight", [1.0, 1.0]),
        ] {
            assert_eq!(Align::parse(s).unwrap().shares(), want, "{s}");
        }
    }

    #[test]
    fn a_picture_is_held_at_the_drawn_size() {
        // The wallpaper: a 2560x1440 display at scale 1, whatever the file's size.
        assert_eq!(target([2560.0, 1440.0], 1.0, None), Some([2560, 1440]));
        // An icon of 16 points at scale 2.
        assert_eq!(target([16.0, 16.0], 2.0, None), Some([32, 32]));
        // Fractions round up, so the picture is never drawn enlarged.
        assert_eq!(target([10.5, 10.2], 1.5, None), Some([16, 16]));
        // No box yet: nothing is decoded.
        assert_eq!(target([0.0, 10.0], 1.0, None), None);
        assert_eq!(target([f32::NAN, 10.0], 1.0, None), None);
    }

    #[test]
    fn a_resize_decodes_again_only_past_what_is_held_or_below_half() {
        let held = Some([800, 600]);
        assert_eq!(target([800.0, 600.0], 1.0, held), None);
        assert_eq!(target([600.0, 500.0], 1.0, held), None, "smaller, not by half: kept");
        assert_eq!(target([801.0, 600.0], 1.0, held), Some([801, 600]), "grown on one axis");
        assert_eq!(target([399.0, 299.0], 1.0, held), Some([399, 299]), "below half on both");
        assert_eq!(target([399.0, 600.0], 1.0, held), None, "below half on one axis only");
        assert_eq!(target([400.0, 300.0], 2.0, held), None, "the same pixels at another scale");
    }

    fn props(json: &str) -> crate::props::Props {
        serde_json::from_str(json).unwrap()
    }

    #[test]
    fn an_image_without_a_box_or_with_an_empty_label_is_warned_of() {
        let ok = props(r#"{"image":{"source":{"path":"/a"}},"style":{"w":10,"h":10},"label":"A cat"}"#);
        assert!(warnings(1, &ok).is_empty(), "{:?}", warnings(1, &ok));
        let aspect = props(r#"{"image":{"source":{"path":"/a"}},"style":{"w":10,"aspect":1.5}}"#);
        assert!(warnings(1, &aspect).is_empty());
        let none = props(r#"{"image":{"source":{"path":"/a"}},"style":{"w":10}}"#);
        assert!(warnings(1, &none)[0].contains("no size of its own"));
        // `absolute inset-0`, and one side from its two edges with the other said.
        let inset = props(r#"{"image":{"source":{"path":"/a"}},"tw":{"abs":[0,0,0,0]}}"#);
        assert!(warnings(1, &inset).is_empty(), "{:?}", warnings(1, &inset));
        let across = props(r#"{"image":{"source":{"path":"/a"}},"style":{"abs":[0,0,0,null],"h":10}}"#);
        assert!(warnings(1, &across).is_empty(), "{:?}", warnings(1, &across));
        let corner = props(r#"{"image":{"source":{"path":"/a"}},"style":{"abs":[0,0]}}"#);
        assert!(warnings(1, &corner)[0].contains("no size of its own"));
        let empty = props(r#"{"image":{"source":{"path":"/a"}},"style":{"w":10,"h":10},"label":" "}"#);
        assert!(warnings(1, &empty)[0].contains("empty label"));
        let bare = props(r#"{"style":{"w":10,"h":10}}"#);
        assert!(warnings(1, &bare)[0].contains("no `image` prop"));
    }

    #[test]
    fn bytes_are_kept_until_dropped() {
        put_bytes(991, Arc::from(&b"abc"[..]));
        assert_eq!(bytes(991).as_deref(), Some(&b"abc"[..]));
        drop_bytes(991);
        assert!(bytes(991).is_none());
    }

    #[test]
    fn pixels_are_believed_only_when_their_size_and_length_agree() {
        assert_eq!(check_pixels(3.0, 2.0, 24), Ok([3, 2]));
        assert_eq!(check_pixels(8192.0, 4096.0, 128 << 20), Ok([8192, 4096]), "the largest");
        for (w, h, len, want, why) in [
            (3.0, 2.0, 23, FailKind::Corrupt, "a byte short"),
            (3.0, 2.0, 25, FailKind::Corrupt, "a byte over"),
            (3.0, 2.0, 18, FailKind::Corrupt, "three bytes a pixel"),
            (3.0, 2.0, 0, FailKind::Corrupt, "no bytes"),
            (0.0, 2.0, 0, FailKind::Corrupt, "no width"),
            (3.0, 0.0, 0, FailKind::Corrupt, "no height"),
            (0.0, 0.0, 0, FailKind::Corrupt, "no size"),
            (-3.0, -2.0, 24, FailKind::Corrupt, "negative sides, whose product is right"),
            (1.5, 4.0, 24, FailKind::Corrupt, "part of a pixel"),
            (f64::NAN, 2.0, 24, FailKind::Corrupt, "not a number"),
            (f64::INFINITY, 2.0, 24, FailKind::Corrupt, "endless"),
            (8193.0, 1.0, 8193 * 4, FailKind::TooLarge, "a side over"),
            (1.0, 8193.0, 8193 * 4, FailKind::TooLarge, "the other side over"),
            (4294967296.0, 4294967296.0, 0, FailKind::TooLarge, "a product that wraps to nothing"),
            (1073741824.0, 4.0, 0, FailKind::TooLarge, "a length that wraps in 32 bits"),
            (8192.0, 4097.0, 8192 * 4097 * 4, FailKind::TooLarge, "sides within, bytes over"),
            (8192.0, 8192.0, 4, FailKind::TooLarge, "bytes over by what it says"),
        ] {
            assert_eq!(check_pixels(w, h, len), Err(want), "{why}");
        }
    }

    // One test for all that the process's store does: tests share it, and its total.
    #[test]
    fn pixels_are_held_once_within_the_total_while_something_holds_them() {
        assert_eq!(put_pixels(2.0, 1.0, &[0; 7]).unwrap_err(), FailKind::Corrupt);
        assert_eq!(pixels_held(), (0, 0), "a refused picture leaves nothing");

        let a = put_pixels(2.0, 1.0, &[1, 2, 3, 4, 5, 6, 7, 8]).unwrap();
        assert_eq!((a.size, &a.rgba[..]), ([2, 1], &[1, 2, 3, 4, 5, 6, 7, 8][..]));
        assert!(Arc::ptr_eq(&a, &pixels(a.id).unwrap()), "one copy, shared");
        assert_eq!(pixels_held(), (1, 8));

        // An element, a batch and a record each keep them, whatever the interface lets go.
        let id = a.id;
        let element: Image = serde_json::from_value(serde_json::json!({"source": {"pixels": id}})).unwrap();
        let ops = [
            Op::Create { id: 1, kind: crate::protocol::Kind::Image, props: serde_json::from_value(serde_json::json!({"image": {"source": {"pixels": id}}})).unwrap(), classes: None },
            Op::Records { id: 2, start: 0, delete: 0, drawings: vec![], records: vec![serde_json::json!({"k": 1, "p": {"pixels": id}, "n": {"pixels": "no"}}).into(), serde_json::json!({"k": 2, "p": null}).into()] },
            Op::Text { id: 3, text: "none".into() },
        ];
        let batch = named_in(&ops);
        assert_eq!(batch.iter().map(|p| p.id).collect::<Vec<_>>(), [id, id]);
        drop(a);
        drop(element);
        assert_eq!(pixels_held(), (1, 8), "the batch has them");
        drop(batch);
        assert_eq!(pixels_held(), (0, 0), "nothing has them");
        assert!(pixels(id).is_none());

        // Two of the largest and not a byte more.
        let large = vec![0u8; MAX_PIXELS_BYTES];
        let b = put_pixels(8192.0, 4096.0, &large).unwrap();
        assert!(b.id > id, "a number is never given twice");
        let c = put_pixels(8192.0, 4096.0, &large).unwrap();
        assert_eq!(pixels_held(), (2, MAX_ALL_PIXELS_BYTES));
        assert_eq!(put_pixels(1.0, 1.0, &[0; 4]).unwrap_err(), FailKind::TooLarge, "over the total");
        drop(b);
        assert_eq!(pixels_held(), (1, MAX_PIXELS_BYTES), "a refused one took nothing of the total");
        drop(put_pixels(1.0, 1.0, &[0; 4]).unwrap());
        drop(c);
        assert_eq!(pixels_held(), (0, 0));
    }

    #[test]
    fn a_picture_is_fitted_whole_at_its_own_shape() {
        let inside = [16.0, 16.0];
        assert_eq!(fitted([64, 64], inside), [16.0, 16.0]);
        assert_eq!(fitted([64, 32], inside), [16.0, 8.0], "wide");
        assert_eq!(fitted([32, 64], inside), [8.0, 16.0], "tall");
        assert_eq!(fitted([4, 2], inside), [16.0, 8.0], "small");
        assert_eq!(fitted([8192, 1], inside), [16.0, 1.0], "never thinner than a point");
        assert_eq!(fitted([1, 8192], [16.0, 0.5]), [1.0, 0.5], "nor larger than the box");
    }

    #[test]
    fn a_failure_has_a_kind_from_what_was_found() {
        use super::{FailKind as K, Found::*, fail_kind};
        assert_eq!(fail_kind(Missing), K::NotFound);
        assert_eq!(fail_kind(Unreadable), K::Unreadable);
        assert_eq!(fail_kind(TooLong), K::TooLarge);
        assert_eq!(fail_kind(Header { format: Some(false), within: true, signature: false }), K::Unsupported);
        assert_eq!(fail_kind(Header { format: Some(true), within: false, signature: true }), K::TooLarge);
        assert_eq!(fail_kind(Header { format: Some(true), within: true, signature: true }), K::Corrupt);
        assert_eq!(fail_kind(Header { format: None, within: true, signature: true }), K::Corrupt);
        assert_eq!(fail_kind(Header { format: None, within: true, signature: false }), K::Unsupported);
        assert_eq!(serde_json::to_string(&K::TooLarge).unwrap(), "\"tooLarge\"");
    }

    #[test]
    fn signatures_of_the_formats_we_decode() {
        use super::decoded_signature as sig;
        assert!(sig(b"\x89PNG\r\n\x1a\ngarbage"));
        assert!(sig(&[0xFF, 0xD8, 0xFF, 0xE0]));
        assert!(sig(b"GIF89a.."));
        assert!(sig(b"RIFF\0\0\0\0WEBPVP8 "));
        assert!(sig(b"\xEF\xBB\xBF  \n<svg xmlns=..."));
        assert!(sig(b"<?xml version=\"1.0\"?>"));
        assert!(!sig(&[1, 2, 3, 4]));
        assert!(!sig(b"RIFF\0\0\0\0WAVE"));
        assert!(!sig(b"\0\0\0\x1cftypavif"));
        assert!(!sig(b"hello"));
    }
}
