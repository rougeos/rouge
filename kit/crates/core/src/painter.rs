//! The desktop's painter (`docs/painter.md`): a process of the shell that draws the pieces of the
//! desktop's look that the compositor puts together for every window (a title bar's parts, its
//! buttons and title, the shadow, the corner's mask, the cursor, the spinner over a window whose
//! app is not answering), each as an off-screen picture
//! (`crate::picture`). The compositor asks for a piece by its kind, state, size, scale and
//! appearance; the interface answers with a tree, and the backend renders it at exactly the size
//! asked and hands it over.
//!
//! What a piece is and how it is asked for are here, in the interface's words; how the backend
//! reaches the compositor, and the link's own rules, are the backend's.

use serde::Serialize;

use crate::picture::{Appearance, Failure};
use crate::protocol::Batch;

/// What a piece is.
#[derive(Serialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum Piece {
    /// The title bar's start (the leading corner), its middle (stretched across) and its end.
    BarStart,
    BarMiddle,
    BarEnd,
    /// One of the window's three buttons, in one of its looks.
    Button,
    /// The window's shadow as a nine-slice picture, clear where the window is.
    Shadow,
    /// The window's top-left corner as a mask, in its alpha.
    CornerMask,
    /// A window's title.
    Title,
    /// One frame of a cursor.
    Cursor,
    /// The spinner over a window whose app is not answering, as one sheet of its phases: square
    /// cells, `columns` a row, left to right then top to bottom, the first `phases` of them one
    /// clockwise turn (the rest are not read).
    Spinner,
}

/// The spinner's phases in its sheet (one turn), and its cells a row (the protocol's).
pub const SPINNER_PHASES: u32 = 116;
pub const SPINNER_COLUMNS: u32 = 11;

#[derive(Serialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum Button {
    Close,
    Minimize,
    Zoom,
}

#[derive(Serialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum Look {
    Normal,
    Hover,
    Pressed,
    Inactive,
}

/// A piece asked for. Sizes are in points (`pixel_width` by `pixel_height` pixels at `scale`);
/// the fields after `appearance` are given only for the pieces they describe.
#[derive(Serialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Request {
    /// The backend's number for the question, handed back with the answer.
    pub serial: u32,
    pub piece: Piece,
    pub width: f32,
    pub height: f32,
    pub pixel_width: u32,
    pub pixel_height: u32,
    pub scale: f32,
    pub appearance: Appearance,
    /// Bars, titles and shadows: whether the window is the active one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_active: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub button: Option<Button>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub look: Option<Look>,
    /// Shadows and corner masks: the window's corner radius in points.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub radius: Option<u32>,
    /// Titles: the window's title.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Cursors: its name and the frame of its animation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub frame: Option<u32>,
    /// The spinner: whether it is the one over a window, not the pointer's.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_over_window: Option<bool>,
    /// The spinner: its phases in the sheet, and its cells a row.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phases: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub columns: Option<u32>,
}

/// The interface's answer to a [`Request`]: the tree, and two numbers in points that only some
/// pieces have (zero otherwise). A shadow: `a` is the nine-slice corner (at most half the
/// smaller side), `b` how far the shadow reaches outside the window (at most `a`). A cursor:
/// `a` and `b` are its hotspot.
pub struct Answer {
    pub batch: Batch,
    pub a: f32,
    pub b: f32,
}

/// What the backend tells the interface.
#[derive(Debug)]
pub enum Event {
    /// A piece is asked for.
    Request(Request),
    /// A piece was not handed over: why, as a picture's failure is told (`kind: detail`). The
    /// compositor was told too, and draws its own in its place.
    Failed { serial: u32, failure: Failure },
    /// The link to the compositor has ended; nothing more will be asked. The shell starts the
    /// painter again.
    Ended(String),
}

impl Event {
    /// JSON for the interface: `{"kind":"request",...request}`, `{"kind":"failed","serial",
    /// "error"}` or `{"kind":"ended","reason"}`.
    pub fn encode(&self) -> String {
        let v = match self {
            Event::Request(r) => {
                let mut v = serde_json::to_value(r).unwrap_or_default();
                v["kind"] = "request".into();
                v
            }
            Event::Failed { serial, failure } => serde_json::json!({ "kind": "failed", "serial": serial, "error": failure.message() }),
            Event::Ended(reason) => serde_json::json!({ "kind": "ended", "reason": reason }),
        };
        v.to_string()
    }
}

/// Where the backend hands its events, on a thread of its own.
pub type Sink = std::sync::Arc<dyn Fn(Event) + Send + Sync>;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::picture::FailKind;

    #[test]
    fn a_request_names_only_what_its_piece_has() {
        let r = Request {
            serial: 7,
            piece: Piece::Button,
            width: 14.0,
            height: 14.0,
            pixel_width: 28,
            pixel_height: 28,
            scale: 2.0,
            appearance: Appearance::Dark,
            is_active: None,
            button: Some(Button::Close),
            look: Some(Look::Hover),
            radius: None,
            title: None,
            cursor: None,
            frame: None,
            is_over_window: None,
            phases: None,
            columns: None,
        };
        let v: serde_json::Value = serde_json::from_str(&Event::Request(r).encode()).unwrap();
        assert_eq!(v["kind"], "request");
        assert_eq!(v["piece"], "button");
        assert_eq!(v["button"], "close");
        assert_eq!(v["look"], "hover");
        assert_eq!(v["appearance"], "dark");
        assert_eq!(v["pixelWidth"], 28);
        assert!(v.get("title").is_none() && v.get("isActive").is_none());
        let f = Event::Failed { serial: 3, failure: Failure::new(FailKind::NeedsGpu, "a blur") }.encode();
        assert!(f.contains("\"error\":\"needsGpu: a blur\""), "{f}");
    }
}
