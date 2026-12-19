//! Pictures: an `image` element draws a picture from a file or from bytes, fitted to its box
//! (`docs/images.md`). The box comes from layout alone, so nothing moves when the picture
//! arrives or fails; until it is ready, and when it fails, the element draws what its style
//! draws.
//!
//! Everything here is in our words: where a picture comes from, how it fits, where it sits, the
//! size it is held at. Which library decodes it is the backend's business.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};

use serde::Deserialize;

/// Where a picture comes from.
#[derive(Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[serde(rename_all = "camelCase")]
pub enum Source {
    /// A file, by its path.
    Path(String),
    /// Bytes the interface handed over beside its batches ([`put_bytes`]), by their number.
    Bytes(u64),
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
    /// Being read and decoded; the element draws its style alone.
    Loading,
    /// On screen: its own size in pixels.
    Shown { width: u32, height: u32 },
    /// It cannot be drawn, and why; the element draws its style alone.
    Failed(String),
}

impl State {
    /// The word the inspect interface gives.
    pub fn name(&self) -> &'static str {
        match self {
            State::Loading => "loading",
            State::Shown { .. } => "shown",
            State::Failed(_) => "failed",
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

/// What is wrong with an image element that its types could not catch, for the development
/// log: no `image` prop; a box that its style does not give (both sides, or one side and an
/// aspect ratio), since the picture's own size never sets it; an empty accessible name.
pub fn warnings(id: crate::NodeId, props: &crate::props::Props) -> Vec<String> {
    let mut out = vec![];
    if props.image.is_none() {
        out.push(format!("image {id}: no `image` prop (its source)"));
    }
    let styles = [&props.tw, &props.style];
    let has = |f: fn(&crate::style::Style) -> bool| styles.iter().any(|s| s.as_ref().is_some_and(f));
    let (w, h, aspect) = (has(|s| s.w.is_some()), has(|s| s.h.is_some()), has(|s| s.aspect.is_some()));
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
}
