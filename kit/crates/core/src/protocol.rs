//! The protocol between an interface (the React renderer now, the Rust interface later) and the
//! core: operations in batches, events back, and synchronous requests. These are the Rust types;
//! their encoding is JSON, as documented in `docs/protocol.md`.
//!
//! Decoding runs on the caller's thread (for React, the JavaScript thread), so the thread that
//! draws never parses anything.

use std::collections::{BTreeMap, HashMap};
use std::fmt;
use std::sync::Arc;

use serde::de::{DeserializeSeed, Deserializer, IgnoredAny, MapAccess, SeqAccess, Visitor};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::{NodeId, ROOT};
use crate::record::{ReadRecords, Reader, Record};
use crate::styles::{ClassList, Drawing, StyleTable};
use crate::system_menu::SystemMenu;

/// The kinds of node. A `Raw` node is a bare run of text inside a `Text` (what React calls a
/// text instance).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    View,
    Text,
    Input,
    Scroll,
    VList,
    /// A list whose rows the core builds from a template and records (`docs/lists.md`).
    TList,
    Raw,
    /// Pictures from outside the tree (`source` names them): [`crate::surface`].
    Surface,
    /// A terminal's screen (`source` names it): [`crate::terminal`].
    Terminal,
    /// A moving picture drawn on the GPU by one of the framework's built-in scenes, chosen by
    /// name (`scene`) with numeric `params`: a lock screen's or a wallpaper's background. It
    /// takes no input and is not in the accessibility tree unless given a role.
    Scene,
    /// A glyph drawn from path data ([`crate::props::Glyph`]), sized and coloured by its style.
    Icon,
    /// A surface of an app with no window, attached to the display rather than placed by the
    /// user (the desktop's background, a bar, a dock): its `shell` prop
    /// ([`crate::shell::ShellSurface`]) says where. Only at the top of the tree; laid out as a
    /// view inside it (`docs/shell-surfaces.md`).
    ShellSurface,
    /// A window of the app, with what it shows inside: only at the top of the tree. An app that
    /// sends none has one window all the same, which draws what is at the top.
    Window,
    /// A picture from a file or from bytes, fitted to its box: its `image` prop
    /// ([`crate::image::Image`]). Laid out as a view; its children are drawn over the picture
    /// (`docs/images.md`).
    Image,
}

impl Kind {
    pub fn parse(s: &str) -> Option<Kind> {
        Some(match s {
            "view" => Kind::View,
            "text" => Kind::Text,
            "input" => Kind::Input,
            "scroll" => Kind::Scroll,
            "vlist" => Kind::VList,
            "tlist" => Kind::TList,
            "raw" => Kind::Raw,
            "surface" => Kind::Surface,
            "terminal" => Kind::Terminal,
            "scene" => Kind::Scene,
            "icon" => Kind::Icon,
            "shell_surface" => Kind::ShellSurface,
            "window" => Kind::Window,
            "image" => Kind::Image,
            _ => return None,
        })
    }

    pub fn name(self) -> &'static str {
        match self {
            Kind::View => "view",
            Kind::Text => "text",
            Kind::Input => "input",
            Kind::Scroll => "scroll",
            Kind::VList => "vlist",
            Kind::TList => "tlist",
            Kind::Raw => "raw",
            Kind::Surface => "surface",
            Kind::Terminal => "terminal",
            Kind::Scene => "scene",
            Kind::Icon => "icon",
            Kind::ShellSurface => "shell_surface",
            Kind::Window => "window",
            Kind::Image => "image",
        }
    }

    /// Whether a node of this kind is a root: at the top of the tree only, and drawn on its own,
    /// in a surface or a window ([`crate::tree::Tree::roots`]).
    pub fn is_root(self) -> bool {
        matches!(self, Kind::ShellSurface | Kind::Window)
    }
}

/// One operation. Props travel as a JSON object and are decoded into [`crate::props::Props`] by
/// the tree, so a patch can name only the props that changed.
#[derive(Clone, Debug, PartialEq)]
pub enum Op {
    /// Create a detached node.
    Create { id: NodeId, kind: Kind, props: Map<String, Value>, classes: Option<Arc<ClassList>> },
    /// Change props; a `null` value removes the prop. `classes` is there when they change: the new
    /// ones, or none.
    Patch { id: NodeId, changes: Map<String, Value>, classes: Option<Option<Arc<ClassList>>> },
    /// The ops after it in this batch are of a change that moves, or of one that lands at once, whatever
    /// [`Batch::animate`] says: both kinds can be in one batch, and so in one frame.
    Animate { on: bool },
    /// Set a raw text node's text.
    Text { id: NodeId, text: String },
    /// Set a text input's value, unless the user has edited it since the edit numbered `ack`.
    Value { id: NodeId, value: String, ack: u64 },
    /// Insert or move `child` into `parent` before `before` (`0` appends). Parent `0` is the root.
    Insert { parent: NodeId, child: NodeId, before: NodeId },
    /// Remove `child` from `parent` and delete its subtree.
    Remove { parent: NodeId, child: NodeId },
    /// Move keyboard focus to a node.
    Focus { id: NodeId },
    /// Clear keyboard focus.
    Blur,
    /// Scroll a scroll area to an offset in points.
    ScrollTo { id: NodeId, x: f32, y: f32 },
    /// Show a place in a list or scroll area (its start, its end, a template list's row). At
    /// once, in the frame that draws this batch, or by moving there: `animated`, and without it a
    /// row moves and a place does not (kit/docs/scrolling.md, "Bringing into view").
    Show { id: NodeId, place: crate::props::ScrollPlace, animated: Option<bool> },
    /// Insert text at a text input's caret, over its selection if it has one, as a paste does: one
    /// undo step, and an [`Event::Input`] to the interface.
    InsertText { id: NodeId, text: String },
    /// Zoom a zoomable scroll area about a place of it, or about its middle.
    ZoomTo { id: NodeId, zoom: crate::zoom_view::Zoom, about: Option<[f32; 2]> },
    /// Bring a point of a zoomable scroll area's content to the top of the view, at its scale.
    ZoomMove { id: NodeId, x: Option<f32>, y: f32, animated: bool },
    /// Do an edit in a text input, as the edit's key does there ([`Event::Edits`]).
    Edit { id: NodeId, edit: FieldEdit },
    /// Empty a password field ([`crate::props::Password`]).
    ClearPassword { id: NodeId },
    /// Bring a node into view by the smallest move, in the nearest scroll areas around it (one
    /// up and down, one sideways), by moving there where the area was there before
    /// (kit/docs/scrolling.md, "Bringing into view").
    Reveal { id: NodeId },
    /// Say these words to assistive technology, in the window that draws the node, also where nothing
    /// there has the keyboard or a modal menu is open over it.
    Say { id: NodeId, words: String },
    /// Scroll a scroll area on by itself at this speed, in points a second (positive: further from
    /// its start), until it reaches that end or something else moves it; 0 stops it where it is.
    Fling { id: NodeId, speed: f32 },
    /// Give the keyboard's focus to a node, or to the first thing inside it that can take it, and
    /// bring the node into view (as [`Op::Reveal`]). Judged on the tree as the whole batch leaves
    /// it, and answered by [`Event::FocusedFirst`] with the same `ask`. When nothing can take the
    /// focus, neither the focus nor any scroll moves.
    FocusFirst { id: NodeId, ask: u64 },
    /// Ask where what has the keyboard's focus inside a node is, in the frame now on screen,
    /// answered by [`Event::FocusPlace`] with the same `ask`.
    FocusPlace { id: NodeId, ask: u64 },
    /// Ask to be told once the window of this node shows a frame that holds this batch, by
    /// [`Event::PresentedIn`] with the same `ask`. No other window's frame answers it.
    PresentedIn { id: NodeId, ask: u64 },
    /// Ask to be told once every shell surface that is shown has given the display server its picture
    /// with this batch, by [`Event::Handed`] with the same `ask`. The display server may show it later,
    /// or not at all.
    Handed { ask: u64 },
    /// The picture is to stand as this batch leaves it, whatever [`Batch::animate`] says: its changes land
    /// at once, and what an earlier batch set moving is at its end too, what was leaving gone. In
    /// everything the program draws, also where the batch changes nothing.
    Rest,
    /// Replace `delete` records of a template list from `start` with `records` (a splice), which
    /// name their icons among `drawings` ([`StyleTable::expand_records`]).
    Records { id: NodeId, start: usize, delete: usize, records: Vec<Record>, drawings: Vec<Arc<Drawing>> },
    /// Set a named shared value (the source of `bind`s) from the interface: what is bound to it
    /// follows in the frame that draws this batch, with no element rebuilt (a table's column
    /// widths, bound by every row).
    SetValue { name: String, value: f32 },
    /// Publish the app's commands as the window whose node is `root` ([`ROOT`]: the app's one) has them now: their state, their shortcuts and
    /// its menus (`docs/commands.md`, "What the core holds"). The core keeps the last one whole,
    /// for the inspect interface (`commands`) and for the desktop's menu bar. `Null`: it has none any more.
    Commands { root: NodeId, doc: Value },
}

/// One commit: the operations an interface sends together, applied before the next frame.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Batch {
    pub seq: u64,
    /// Ask for a [`Event::Presented`] once the frame containing this batch is on screen.
    pub notify: bool,
    /// The changes in this batch move as each element's motion asks ([`crate::motion`]):
    /// transitions, springs, enters and exits play. Without it the batch lands at once, as an
    /// app's first render or a hot reload should. An [`Op::Animate`] says otherwise of what follows it.
    pub animate: bool,
    pub ops: Vec<Op>,
    /// This batch answers the [`Event::Rows`] request with this number (and every earlier one):
    /// the rows it asked for are in this batch or in an earlier one. Sent even when the batch has
    /// no ops, so a frame waiting for rows learns that nothing more is coming.
    pub answers: Option<u64>,
    /// Diagnostics: timings the interface measured for this commit (`docs/lists.md`). Not part
    /// of what is drawn; a backend may record it or ignore it.
    pub trace: Option<Value>,
    /// The latest pointer input the app handled before this commit, so the backend can measure
    /// the delay from that input to the frame that shows it (the `drags` request). Not part of
    /// what is drawn; a backend may record it or ignore it.
    pub input: Option<InputAnswer>,
    /// Whether the app's window shows its loading state, sent when it changes. This and the five
    /// below are what an interface sends that was built before a window's element said them
    /// ([`crate::props::WindowProps`]): they are of the app's own window, and go over what the node
    /// in it says.
    pub loading: Option<bool>,
    /// What the person may do with that window, sent when it changes; both, until then.
    pub controls: Option<WindowControls>,
    /// The size of its content, for its first size, sent when it changes; `Some(None)`: it gives
    /// none. The last one before the window is shown counts.
    pub content_size: Option<Option<crate::backend::ContentSize>>,
    /// The smallest it may be made, in points, sent when it changes; `Some(None)`: the app gives
    /// none, and the one it declares counts ([`crate::backend::window_min_size`]).
    pub min_size: Option<Option<(f32, f32)>>,
    /// The size it is first shown at, in points, sent when it changes; `Some(None)`: the app gives
    /// none. It goes over `content_size`, and the last one before the window is shown counts.
    pub first_size: Option<Option<(f32, f32)>>,
    /// The interface runs in development: what `content_size` came to is said in the app's log.
    pub tells_late_size: bool,
    /// The decoded pixels its ops name, held until they are applied ([`crate::image::named_in`]).
    pub pixels: Vec<Arc<crate::image::Pixels>>,
}

impl Batch {
    /// Whether any change in it moves.
    pub fn is_moving(&self) -> bool {
        self.animate || self.ops.iter().any(|op| matches!(op, Op::Animate { on: true }))
    }
}

/// What the person may do with a window: close it, minimize it. The app says so for a window that
/// has to stay (docs/app-structure.md, "A window that stays").
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WindowControls {
    pub closable: bool,
    pub minimizable: bool,
}

/// `{"width": W, "height": H}`, both finite and above zero.
fn size(v: &Value) -> Option<(f32, f32)> {
    let side = |k: &str| v.get(k).and_then(Value::as_f64).map(|s| s as f32).filter(|s| s.is_finite() && *s > 0.0);
    Some((side("width")?, side("height")?))
}

/// `{"width": W, "height": H, "is_proportional": bool}`, the last left out when false; anything
/// that is not a size counts as none (the interface has said so already).
fn content_size(v: &Value) -> Option<crate::backend::ContentSize> {
    let (width, height) = size(v)?;
    Some(crate::backend::ContentSize {
        width,
        height,
        is_proportional: v.get("is_proportional").and_then(Value::as_bool).unwrap_or(false),
    })
}

/// The app's side of one pointer input's trip (a `track` event's `input` number), in wall-clock
/// milliseconds, read from the native module's clock (`now`) so that they compare with the
/// backend's: when the app's thread received it, when its handler returned, when the commit it
/// led to started (React's render done; 0 when no commit followed), and when that commit was
/// sent.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct InputAnswer {
    pub n: u64,
    pub received: f64,
    pub handled: f64,
    pub committing: f64,
    pub sent: f64,
}

/// Which events a node's client listens for (the `ev` prop), as bits.
pub mod listen {
    pub const PRESS: u32 = 1;
    pub const INPUT: u32 = 2;
    pub const SUBMIT: u32 = 4;
    pub const FOCUS: u32 = 8;
    pub const HOVER: u32 = 16;
    pub const SCROLL: u32 = 32;
    pub const DOUBLE_PRESS: u32 = 64;
    /// Publish the drawn rectangle (same as the `measure` prop).
    pub const MEASURE: u32 = 128;
    /// Zoom gestures over the node ([`super::Event::Zoom`]).
    pub const ZOOM: u32 = 256;
    /// The keys named in the `keys` prop, while the element or a descendant has focus.
    pub const KEY: u32 = 512;
    /// An overlay asks to close ([`super::Event::Dismiss`]).
    pub const DISMISS: u32 = 1024;
    /// A secondary press (right-click, Control-click) over the node ([`super::Event::Context`]).
    pub const CONTEXT: u32 = 2048;
    /// A range control's keyboard and assistive technology ([`super::Event::Adjust`]); the node
    /// becomes focusable and takes the slider role unless it has another.
    pub const ADJUST: u32 = 4096;
    /// The pointer pressed on the node, followed until release ([`super::Event::Track`]).
    pub const TRACK: u32 = 8192;
    /// The pointer moving over the node ([`super::Event::Pointer`]).
    pub const POINTER: u32 = 16384;
    /// An image element's picture is on screen ([`super::Event::Load`]).
    pub const LOAD: u32 = 32768;
    /// An image element's picture cannot be drawn ([`super::Event::LoadFailed`]).
    pub const LOAD_FAILED: u32 = 65536;
    /// The focus entering or leaving the node's subtree ([`super::Event::FocusWithin`]).
    pub const FOCUS_WITHIN: u32 = 131072;
    /// The caret or the selection of a text input ([`super::Event::Selection`]).
    pub const SELECTION: u32 = 262144;
    /// A press of the pointer held still on the node ([`super::Event::LongPress`]).
    pub const LONG_PRESS: u32 = 524288;
    /// Something dragged from outside the window is let go over the node ([`super::Event::Drop`]).
    pub const DROP: u32 = 1048576;
    /// Option (Alt) going down or up while the node has the focus ([`super::Event::AltKey`]).
    pub const ALT_KEY: u32 = 2097152;
    /// A drag that the node takes came over it, or left it ([`super::Event::DragOver`]).
    pub const DRAG_OVER: u32 = 4194304;
    /// Two fingers on a trackpad swiped sideways along the node ([`super::Event::Swipe`]).
    pub const SWIPE: u32 = 8388608;
    /// Which line of a multi-line input's text is at its top ([`super::Event::TextTop`]).
    pub const TEXT_TOP: u32 = 16777216;
    /// A drag that began on the node, with its offer, and its end ([`super::Event::OfferStart`],
    /// [`super::Event::OfferEnd`]).
    pub const OFFER_DRAG: u32 = 33554432;
}

fn id_at(a: &[Value], i: usize) -> Result<NodeId, String> {
    let v = a.get(i).unwrap_or(&Value::Null);
    v.as_u64().map(|n| n as NodeId).ok_or_else(|| format!("expected an id, got {v}"))
}

fn str_at(a: &[Value], i: usize) -> String {
    a.get(i).and_then(Value::as_str).unwrap_or("").to_string()
}

fn obj_at(a: &[Value], i: usize) -> Map<String, Value> {
    match a.get(i) {
        Some(Value::Object(m)) => m.clone(),
        _ => Map::new(),
    }
}

fn f32_at(a: &[Value], i: usize) -> f32 {
    a.get(i).and_then(Value::as_f64).unwrap_or(0.0) as f32
}

fn u64_at(a: &[Value], i: usize) -> u64 {
    a.get(i).and_then(Value::as_u64).unwrap_or(0)
}

/// Decodes one batch (`{"seq": N, "notify": bool, "animate": bool, "ops": [...]}`) that uses no
/// shared styles from earlier batches (tests and tools).
pub fn decode_batch(s: &str) -> Result<Batch, String> {
    decode_batch_with(&mut StyleTable::default(), s)
}

/// A batch as it is read: its own fields, and its ops.
#[derive(Default)]
struct Sent {
    own: Map<String, Value>,
    ops: Option<Vec<SentOp>>,
}

/// An op's parts, `[tag, ...]`. The records of an `rd` are read as a list keeps them, never as JSON
/// objects: a folder's records are nearly all of its batch.
struct SentOp {
    parts: Vec<Value>,
    records: Option<Vec<Record>>,
}

struct ReadBatch<'a>(&'a mut Reader);
struct ReadOps<'a>(&'a mut Reader);
struct ReadOp<'a>(&'a mut Reader);

impl<'de> Visitor<'de> for ReadBatch<'_> {
    type Value = Sent;
    fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str("a batch")
    }
    fn visit_map<A: MapAccess<'de>>(self, mut a: A) -> Result<Sent, A::Error> {
        let mut sent = Sent::default();
        while let Some(key) = a.next_key::<String>()? {
            if key == "ops" {
                sent.ops = Some(a.next_value_seed(ReadOps(self.0))?);
            } else {
                sent.own.insert(key, a.next_value()?);
            }
        }
        Ok(sent)
    }
}

impl<'de> DeserializeSeed<'de> for ReadOps<'_> {
    type Value = Vec<SentOp>;
    fn deserialize<D: Deserializer<'de>>(self, d: D) -> Result<Vec<SentOp>, D::Error> {
        d.deserialize_seq(self)
    }
}

impl<'de> Visitor<'de> for ReadOps<'_> {
    type Value = Vec<SentOp>;
    fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str("a list of ops")
    }
    fn visit_seq<A: SeqAccess<'de>>(self, mut a: A) -> Result<Vec<SentOp>, A::Error> {
        let mut ops = vec![];
        while let Some(op) = a.next_element_seed(ReadOp(self.0))? {
            ops.push(op);
        }
        Ok(ops)
    }
}

impl<'de> DeserializeSeed<'de> for ReadOp<'_> {
    type Value = SentOp;
    fn deserialize<D: Deserializer<'de>>(self, d: D) -> Result<SentOp, D::Error> {
        d.deserialize_seq(self)
    }
}

impl<'de> Visitor<'de> for ReadOp<'_> {
    type Value = SentOp;
    fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str("an op, which is an array")
    }
    fn visit_seq<A: SeqAccess<'de>>(self, mut a: A) -> Result<SentOp, A::Error> {
        let mut op = SentOp { parts: vec![], records: None };
        while let Some(part) = a.next_element()? {
            op.parts.push(part);
            if op.parts.len() == 4 && op.parts[0] == "rd" {
                op.records = a.next_element_seed(ReadRecords(self.0))?;
                while a.next_element::<IgnoredAny>()?.is_some() {}
                break;
            }
        }
        Ok(op)
    }
}

/// Decodes one batch of an interface whose shared styles and glyphs are in `styles`: its `st` and
/// `gl` ops define them there, and the `tws` and `gls` ids of its elements are replaced by what
/// they name ([`crate::styles`]).
pub fn decode_batch_with(styles: &mut StyleTable, s: &str) -> Result<Batch, String> {
    let mut json = serde_json::Deserializer::from_str(s);
    let sent = json.deserialize_map(ReadBatch(&mut styles.records)).and_then(|sent| json.end().map(|()| sent));
    let Sent { own: v, ops: list } = sent.map_err(|e| e.to_string())?;
    let seq = v.get("seq").and_then(Value::as_u64).unwrap_or(0);
    let notify = v.get("notify").and_then(Value::as_bool).unwrap_or(false);
    let animate = v.get("animate").and_then(Value::as_bool).unwrap_or(false);
    let answers = v.get("answers").and_then(Value::as_u64);
    let loading = v.get("loading").and_then(Value::as_bool);
    let controls = v.get("controls").map(|c| serde_json::from_value(c.clone())).transpose().map_err(|e| format!("controls: {e}"))?;
    let content_size = v.get("content_size").map(content_size);
    let min_size = v.get("min_size").map(size);
    let first_size = v.get("first_size").map(size);
    let tells_late_size = v.get("tells_late_size").and_then(Value::as_bool).unwrap_or(false);
    let trace = v.get("trace").filter(|t| !t.is_null()).cloned();
    let input = v.get("input").and_then(|i| {
        let f = |k: &str| i.get(k).and_then(Value::as_f64).unwrap_or(0.0);
        Some(InputAnswer { n: i.get("n")?.as_u64()?, received: f("received"), handled: f("handled"), committing: f("committing"), sent: f("sent") })
    });
    // Kept whole until all of it is read: freed op by op, the elements made here would lie scattered
    // in the holes, and a window of 3,000 of them is then slower to draw.
    let mut list = list.ok_or("no ops")?;
    let mut ops = Vec::with_capacity(list.len());
    for SentOp { parts, records } in &mut list {
        let a = &parts[..];
        let tag = a.first().and_then(Value::as_str).ok_or("op without tag")?;
        ops.push(match tag {
            "st" => {
                let id = a.get(1).and_then(Value::as_u64).ok_or("st: expected a style id")?;
                styles.define(id, a.get(2).cloned().unwrap_or(Value::Null));
                continue;
            }
            "gl" => {
                let id = a.get(1).and_then(Value::as_u64).ok_or("gl: expected a glyph id")?;
                styles.define_glyph(id, a.get(2).cloned().unwrap_or(Value::Null));
                continue;
            }
            "c" => {
                let kind = a.get(2).and_then(Value::as_str).unwrap_or("");
                let mut props = obj_at(a, 3);
                let classes = styles.expand(&mut props)?.flatten();
                Op::Create { id: id_at(a, 1)?, kind: Kind::parse(kind).ok_or_else(|| format!("bad kind {kind:?}"))?, props, classes }
            }
            "u" => {
                let mut changes = obj_at(a, 2);
                let classes = styles.expand(&mut changes)?;
                Op::Patch { id: id_at(a, 1)?, changes, classes }
            }
            "t" => Op::Text { id: id_at(a, 1)?, text: str_at(a, 2) },
            "v" => Op::Value { id: id_at(a, 1)?, value: str_at(a, 2), ack: u64_at(a, 3) },
            "a" => Op::Insert { parent: id_at(a, 1)?, child: id_at(a, 2)?, before: u64_at(a, 3) as NodeId },
            "d" => Op::Remove { parent: id_at(a, 1)?, child: id_at(a, 2)? },
            "an" => Op::Animate { on: a.get(1).and_then(Value::as_bool).unwrap_or(false) },
            "f" => Op::Focus { id: id_at(a, 1)? },
            "b" => Op::Blur,
            "s" => Op::ScrollTo { id: id_at(a, 1)?, x: f32_at(a, 2), y: f32_at(a, 3) },
            "sh" => Op::Show {
                id: id_at(a, 1)?,
                place: serde_json::from_value(a.get(2).cloned().unwrap_or(Value::Null)).map_err(|e| format!("show: {e}"))?,
                animated: a.get(3).and_then(Value::as_bool),
            },
            "zt" => Op::ZoomTo {
                id: id_at(a, 1)?,
                zoom: serde_json::from_value(a.get(2).cloned().unwrap_or(Value::Null)).map_err(|e| format!("zt: {e}"))?,
                about: a.get(3).and_then(|at| serde_json::from_value(at.clone()).ok()),
            },
            "zm" => Op::ZoomMove {
                id: id_at(a, 1)?,
                x: a.get(2).and_then(Value::as_f64).map(|x| x as f32),
                y: f32_at(a, 3),
                animated: a.get(4).and_then(Value::as_bool).unwrap_or(false),
            },
            "it" => Op::InsertText { id: id_at(a, 1)?, text: a.get(2).and_then(Value::as_str).ok_or("it: no text")?.to_string() },
            "ed" => Op::Edit {
                id: id_at(a, 1)?,
                edit: serde_json::from_value(a.get(2).cloned().unwrap_or(Value::Null)).map_err(|e| format!("edit: {e}"))?,
            },
            "cp" => Op::ClearPassword { id: id_at(a, 1)? },
            "rv" => Op::Reveal { id: id_at(a, 1)? },
            "sa" => Op::Say { id: id_at(a, 1)?, words: str_at(a, 2) },
            "fl" => Op::Fling { id: id_at(a, 1)?, speed: f32_at(a, 2) },
            "ff" => Op::FocusFirst { id: id_at(a, 1)?, ask: u64_at(a, 2) },
            "fp" => Op::FocusPlace { id: id_at(a, 1)?, ask: u64_at(a, 2) },
            "pi" => Op::PresentedIn { id: id_at(a, 1)?, ask: u64_at(a, 2) },
            "hd" => Op::Handed { ask: u64_at(a, 1) },
            "rs" => Op::Rest,
            "rd" => {
                let mut records = records.take().ok_or("rd: records must be an array")?;
                let drawings = styles.expand_records(&mut records);
                Op::Records { id: id_at(a, 1)?, start: u64_at(a, 2) as usize, delete: u64_at(a, 3) as usize, records, drawings }
            }
            "sv" => Op::SetValue { name: str_at(a, 1), value: f32_at(a, 2) },
            "cm" => Op::Commands { root: if a.len() > 2 { id_at(a, 2)? } else { ROOT }, doc: a.get(1).cloned().unwrap_or(Value::Null) },
            t => return Err(format!("unknown op {t}")),
        });
    }
    let pixels = crate::image::named_in(&ops);
    Ok(Batch { seq, notify, animate, ops, answers, trace, input, loading, controls, content_size, min_size, first_size, tells_late_size, pixels })
}

/// Encodes a batch in the wire format. The React renderer builds this JSON itself; the Rust
/// interface will apply ops in process. Used by tests and tools. The drawings that records name are
/// not written.
pub fn encode_batch(b: &Batch) -> String {
    use serde_json::json;
    let inline = |props: &Map<String, Value>, classes: Option<Value>| {
        let mut props = props.clone();
        props.extend(classes.map(|tw| ("tw".to_string(), tw)));
        props
    };
    let sent = |list: &Arc<ClassList>| Value::clone(&list.sent);
    let ops: Vec<Value> = b
        .ops
        .iter()
        .map(|op| match op {
            Op::Create { id, kind, props, classes } => json!(["c", id, kind.name(), inline(props, classes.as_ref().map(sent))]),
            Op::Patch { id, changes, classes } => {
                json!(["u", id, inline(changes, classes.as_ref().map(|c| c.as_ref().map(sent).unwrap_or_default()))])
            }
            Op::Text { id, text } => json!(["t", id, text]),
            Op::Value { id, value, ack } => json!(["v", id, value, ack]),
            Op::Insert { parent, child, before } => json!(["a", parent, child, before]),
            Op::Remove { parent, child } => json!(["d", parent, child]),
            Op::Animate { on } => json!(["an", on]),
            Op::Focus { id } => json!(["f", id]),
            Op::Blur => json!(["b"]),
            Op::ScrollTo { id, x, y } => json!(["s", id, x, y]),
            Op::Show { id, place, animated: None } => json!(["sh", id, place]),
            Op::Show { id, place, animated: Some(animated) } => json!(["sh", id, place, animated]),
            Op::ZoomTo { id, zoom, about } => json!(["zt", id, zoom, about]),
            Op::ZoomMove { id, x, y, animated } => json!(["zm", id, x, y, animated]),
            Op::InsertText { id, text } => json!(["it", id, text]),
            Op::Edit { id, edit } => json!(["ed", id, edit]),
            Op::ClearPassword { id } => json!(["cp", id]),
            Op::Reveal { id } => json!(["rv", id]),
            Op::Say { id, words } => json!(["sa", id, words]),
            Op::Fling { id, speed } => json!(["fl", id, speed]),
            Op::FocusFirst { id, ask } => json!(["ff", id, ask]),
            Op::FocusPlace { id, ask } => json!(["fp", id, ask]),
            Op::PresentedIn { id, ask } => json!(["pi", id, ask]),
            Op::Handed { ask } => json!(["hd", ask]),
            Op::Rest => json!(["rs"]),
            Op::Records { id, start, delete, records, .. } => json!(["rd", id, start, delete, records]),
            Op::SetValue { name, value } => json!(["sv", name, value]),
            Op::Commands { root: ROOT, doc } => json!(["cm", doc]),
            Op::Commands { root, doc } => json!(["cm", doc, root]),
        })
        .collect();
    let mut v = json!({"seq": b.seq, "notify": b.notify, "animate": b.animate, "ops": ops});
    if let Some(a) = b.answers {
        v["answers"] = json!(a);
    }
    if let Some(t) = &b.trace {
        v["trace"] = t.clone();
    }
    if let Some(l) = b.loading {
        v["loading"] = json!(l);
    }
    if let Some(c) = b.controls {
        v["controls"] = json!(c);
    }
    if let Some(size) = b.content_size {
        v["content_size"] = match size {
            Some(s) if s.is_proportional => json!({"width": s.width, "height": s.height, "is_proportional": true}),
            Some(s) => json!({"width": s.width, "height": s.height}),
            None => Value::Null,
        };
    }
    let size = |size: Option<(f32, f32)>| size.map_or(Value::Null, |(width, height)| json!({"width": width, "height": height}));
    if let Some(s) = b.min_size {
        v["min_size"] = size(s);
    }
    if let Some(s) = b.first_size {
        v["first_size"] = size(s);
    }
    if b.tells_late_size {
        v["tells_late_size"] = json!(true);
    }
    if let Some(i) = &b.input {
        v["input"] = json!({"n": i.n, "received": i.received, "handled": i.handled, "committing": i.committing, "sent": i.sent});
    }
    v.to_string()
}

/// The modifier keys held during a press, and which press of a run it is. Each modifier is sent
/// only when held. `cmd` is the platform's shortcut modifier (Command on macOS, Control
/// elsewhere). `count` is the press's place in a run of quick presses by the pointer (2 for the
/// second press of a double press, 3 for a triple), sent only when above 1, counted against the
/// platform's double-press interval. `early`: [`Event::DoublePress`]'s. `activating`: the press
/// is the one that brought its window forward (D213); sent only then.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub struct PressMods {
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub shift: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub cmd: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub alt: bool,
    #[serde(skip_serializing_if = "single")]
    pub count: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub early: Option<&'static str>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub activating: bool,
    /// When the pointer or the key that made this press went down, in
    /// ms since 1970, as the program read it. None for a press that no device made.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub began: Option<u64>,
    /// A held key that came again.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub repeat: bool,
    /// An arrow key, Home or End moved to the node in a group whose choice follows the focus.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub arrow: bool,
}

fn single(n: &u32) -> bool {
    *n <= 1
}

/// What the desktop says of an order to quit copies of an app.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum QuitWord {
    /// Their windows are asked to close.
    Asked,
    /// None of them has a window.
    NoWindow,
    /// Not taken, or taken back.
    Refused,
    /// A window of the copy stays.
    Kept,
    /// The order is over: nothing more is said of it. A copy that had no answer is not asked.
    Done,
}

/// A place in a multi-line input's text ([`Event::TextTop`]), as `scroll_start` takes it.
#[derive(Serialize, Clone, Copy, Debug, PartialEq)]
pub struct TextTop {
    pub at: usize,
    pub into: f32,
}

/// What the core reports back to the interface.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "t")]
pub enum Event {
    /// `mods`: the modifier keys held, for a press by the pointer (Shift-click extends a list's
    /// selection, the shortcut modifier toggles a row); none for a key or assistive technology.
    #[serde(rename = "press")]
    Press {
        id: NodeId,
        #[serde(flatten)]
        mods: PressMods,
    },
    /// `early`: this input came too early to confirm something in its window. `shown`: it began less
    /// than half a second after the window's content was first on the screen, or before. `focus`: less
    /// than that after the window got the keyboard. `pointer`: it is a press in a window without the
    /// keyboard, less than that after the pointer came into it. `repeat`: it is a held key that came
    /// again. Absent for any other, and for one in no window's node.
    #[serde(rename = "dpress")]
    DoublePress {
        id: NodeId,
        #[serde(skip_serializing_if = "Option::is_none")]
        early: Option<&'static str>,
    },
    /// The pointer held still on the node for half a second, sent while it is still down. The
    /// press ends with it: no `press` follows when it lifts. Never from a key or assistive
    /// technology ([`listen::LONG_PRESS`]).
    #[serde(rename = "longpress")]
    LongPress {
        id: NodeId,
        #[serde(flatten)]
        mods: PressMods,
    },
    /// Assistive technology asked for the node's action at place `n` of `Props::actions`.
    #[serde(rename = "action")]
    Action {
        id: NodeId,
        n: usize,
        #[serde(skip_serializing_if = "Option::is_none")]
        early: Option<&'static str>,
    },
    /// The user edited a text input. `seq` counts the user's edits of this field. Never of a
    /// password field: [`Event::Password`].
    #[serde(rename = "input")]
    Input { id: NodeId, v: String, seq: u64 },
    /// What the interface may know of a password field ([`crate::props::Password`]), when it
    /// changes: whether it is `empty`, whether it is the `same` as the one it repeats (never while
    /// empty), and that it was emptied because nobody had touched it for its time (`expired`).
    /// Its `submit` carries no text.
    #[serde(rename = "password")]
    Password {
        id: NodeId,
        empty: bool,
        same: bool,
        #[serde(skip_serializing_if = "std::ops::Not::not")]
        expired: bool,
    },
    #[serde(rename = "submit")]
    Submit {
        id: NodeId,
        v: String,
        seq: u64,
        #[serde(skip_serializing_if = "Option::is_none")]
        early: Option<&'static str>,
    },
    #[serde(rename = "focus")]
    Focus {
        id: NodeId,
        on: bool,
        /// The focus came by the keyboard: the one a ring is drawn for.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        keyboard: bool,
    },
    /// The focus entered the node or one of its descendants (`on`), or left the subtree: moved
    /// elsewhere in the window, or the focused descendant was removed. A move between two
    /// descendants sends nothing, nor does the window losing the keyboard (the focus stays where
    /// it is in the window) ([`listen::FOCUS_WITHIN`]).
    #[serde(rename = "focuswithin")]
    FocusWithin { id: NodeId, on: bool },
    /// The caret of a text input moved, or its selection changed, however it did: typing, a key, a
    /// press, undo, a text the interface gave ([`listen::SELECTION`]). In UTF-16 code units of its
    /// text, the ends in order; equal for a caret. At most one a frame, and none for a secure
    /// input.
    #[serde(rename = "selection")]
    Selection { id: NodeId, start: usize, end: usize },
    /// The text input with the focus, and the edits it can do now ([`Op::Edit`]): when either
    /// changes. A menu takes the focus while it is open; the input it opened over is told of all the
    /// same. `id` and `can` are absent when no input has the focus. `root`: the surface it is about,
    /// as for [`Event::DisplayScale`].
    #[serde(rename = "edits")]
    Edits {
        #[serde(skip_serializing_if = "Option::is_none")]
        id: Option<NodeId>,
        #[serde(skip_serializing_if = "Vec::is_empty")]
        can: Vec<FieldEdit>,
        #[serde(skip_serializing_if = "Option::is_none")]
        root: Option<NodeId>,
    },
    #[serde(rename = "hover")]
    Hover { id: NodeId, on: bool },
    #[serde(rename = "scroll")]
    Scroll { id: NodeId, x: f32, y: f32 },
    /// What is at the top of a multi-line input's text changed, as it scrolled or was laid out anew
    /// ([`listen::TEXT_TOP`]): the form `scroll_start` takes back as `line`. `top` is absent where
    /// the input is not scrolled at all. At most one a frame, none for its first frame, and none for
    /// a secure input.
    #[serde(rename = "texttop")]
    TextTop {
        id: NodeId,
        #[serde(skip_serializing_if = "Option::is_none")]
        top: Option<TextTop>,
    },
    /// The user asked to zoom over a node listening for it ([`listen::ZOOM`]): a pinch on a
    /// trackpad or touchscreen, or the platform's zoom on a wheel (Control with the wheel).
    /// `scale` multiplies the current zoom (above 1 zooms in); `x`, `y` are where, in the node's
    /// own points; `phase` is `begin`, `change` or `end` (a wheel step is a lone `change`);
    /// `wheel` says it came from a wheel rather than a pinch.
    #[serde(rename = "zoom")]
    Zoom { id: NodeId, scale: f32, x: f32, y: f32, phase: &'static str, wheel: bool },
    /// A zoomable scroll area came to rest and shows something else than last told.
    #[serde(rename = "zoomed")]
    Zoomed {
        id: NodeId,
        #[serde(flatten)]
        shown: crate::zoom_view::Shown,
    },
    /// What a zoomable scroll area that tells its moves has in view now: x, y, width, height, in
    /// its content's points, as in [`Event::Zoomed`].
    #[serde(rename = "moved")]
    Moved { id: NodeId, visible: [f32; 4] },
    /// PROTOTYPE (T973): a sideways stroke over a node with the `backSwipe` prop. `phase` is `begin`,
    /// `move`, `end` (the fingers lifted) or `cancel`; `x`, `y` how far it has moved, in points,
    /// right and down; `speed` how fast it moved right at the lift, in points a second.
    #[serde(rename = "back_swipe")]
    BackSwipe { id: NodeId, phase: &'static str, x: f32, y: f32, speed: f32 },
    /// The rows a virtual list shows, from `first` up to `last` (exclusive). Sent when they
    /// change; `first <= last <= count`, empty only for an empty list (T471). A list whose items lie
    /// side by side tells its items in view, and `columns`, how many stand in a line.
    #[serde(rename = "range")]
    Range {
        id: NodeId,
        first: usize,
        last: usize,
        #[serde(skip_serializing_if = "Option::is_none")]
        columns: Option<usize>,
    },
    /// A frame being drawn needs rows of a virtual list that the core does not have, and waits
    /// for them (D70: no frame shows an empty slot that should have content). The interface
    /// renders rows `first` up to `last` (exclusive) at once, ahead of other work, and marks the
    /// batch that brings them with `answers: req`.
    #[serde(rename = "rows")]
    Rows { id: NodeId, first: usize, last: usize, req: u64 },
    /// A row of a template list was acted on: `key` is its record's key, `action` the number the
    /// template gave the handler (`docs/lists.md`). `at`: for a secondary press, where it was, in
    /// window points.
    #[serde(rename = "row")]
    Row {
        id: NodeId,
        key: String,
        action: u32,
        #[serde(flatten)]
        mods: PressMods,
        #[serde(skip_serializing_if = "Option::is_none")]
        at: Option<[f32; 2]>,
    },
    /// The answer to [`Op::FocusFirst`] `ask`: whether something in the node can take the focus,
    /// and so was given it.
    #[serde(rename = "focusedfirst")]
    FocusedFirst { ask: u64, found: bool },
    /// The answer to [`Op::FocusPlace`] `ask`: `x`, `y`, width and height of what has the focus,
    /// in window points, whole (`rect`) and what the areas around it leave of it in view
    /// (`visible`); both absent when nothing in the node has the focus.
    #[serde(rename = "focusplace")]
    FocusPlace {
        ask: u64,
        #[serde(skip_serializing_if = "Option::is_none")]
        rect: Option<[f32; 4]>,
        #[serde(skip_serializing_if = "Option::is_none")]
        visible: Option<[f32; 4]>,
    },
    /// The frame containing batch `seq` is on screen; `ms` is wall-clock milliseconds.
    #[serde(rename = "presented")]
    Presented { seq: u64, ms: f64 },
    /// The answer to [`Op::PresentedIn`] `ask`: whether that window has the batch on the screen. Not
    /// `shown`: it went before it had.
    #[serde(rename = "presentedin")]
    PresentedIn { ask: u64, shown: bool },
    /// The answer to [`Op::Handed`] `ask`: whether each of them has. Not `handed`: one went or was
    /// hidden before it had, or none is shown.
    #[serde(rename = "handed")]
    Handed { ask: u64, handed: bool },
    #[serde(rename = "error")]
    Error { message: String },
    /// Asks the app to call `pong(seq)` as soon as it reaches this event: every event sent
    /// before it has then been handled. Sent only while events wait for the app, so a stuck or
    /// stopped app is noticed and the window drawn busy (docs/threads.md, "Busy state"); never
    /// sent to an app on the interface thread.
    #[serde(rename = "ping")]
    Ping { seq: u64 },
    /// A key that no focused element used (a window-level shortcut). `key` is the character
    /// typed (lower case when a command modifier is held), or a named key: `ArrowUp`,
    /// `ArrowDown`, `ArrowLeft`, `ArrowRight`, `Enter`, `Escape`, `Tab`, `Backspace`, `Delete`,
    /// `Home`, `End`, `PageUp`, `PageDown`. `cmd` is the platform's shortcut modifier (Command
    /// on macOS, Control elsewhere). `repeat`: the key was held down and came again by itself.
    /// `root`: the window or surface that had the keyboard, by its node, as for
    /// [`Event::DisplayScale`].
    #[serde(rename = "key")]
    Key {
        key: String,
        shift: bool,
        cmd: bool,
        alt: bool,
        ctrl: bool,
        repeat: bool,
        #[serde(skip_serializing_if = "Option::is_none")]
        root: Option<NodeId>,
        #[serde(skip_serializing_if = "Option::is_none")]
        early: Option<&'static str>,
        /// From a popup's surface: the popup's node. For the element inside it that has the keyboard
        /// alone, never one behind it, nor the window's.
        #[serde(skip_serializing_if = "Option::is_none")]
        popup: Option<NodeId>,
    },
    /// The person asked for the place before (`back`) or after (`forward`) with something other
    /// than a key: a mouse's back or forward button, as it goes down. Not sent while another
    /// button's press is held, nor while a menu or a popover is open. `root`: the window the pointer
    /// was in, by its node.
    #[serde(rename = "navigate")]
    Navigate {
        to: &'static str,
        #[serde(skip_serializing_if = "Option::is_none")]
        root: Option<NodeId>,
    },
    /// An item of a window's menu bar is run from outside the app: the one that the window's commands
    /// ([`Op::Commands`]) give this number. The app runs it as its key would, or nothing where it is
    /// gone or cannot run now. `root`: that window, by its node.
    #[serde(rename = "menuitem")]
    MenuItem {
        number: u32,
        #[serde(skip_serializing_if = "Option::is_none")]
        root: Option<NodeId>,
    },
    /// A key named in a node's `keys` prop, pressed while that node or a descendant had focus.
    /// The key does nothing else (the node handles it). Names as for [`Event::Key`].
    #[serde(rename = "keydown")]
    KeyDown {
        id: NodeId,
        key: String,
        shift: bool,
        cmd: bool,
        alt: bool,
        ctrl: bool,
        repeat: bool,
        #[serde(skip_serializing_if = "Option::is_none")]
        early: Option<&'static str>,
        /// As [`PressMods::began`].
        #[serde(skip_serializing_if = "Option::is_none")]
        began: Option<u64>,
    },
    /// The app's last window closed.
    #[serde(rename = "closed")]
    Closed,
    /// The person closed one of the app's windows and the process goes on: any window of an app that
    /// runs without one (`kit.runsWithoutWindow`; docs/app-structure.md, "An app that runs without a
    /// window"), and of any other app one that was not the last open, whose close ends the process.
    /// `root`: the window it was, by its node; none for a window that no node was in.
    ///
    /// While the app has work under way the window is still there (`hold: "asked"`): it stays until
    /// the app has taken its node away or answered with [`Request::Window`], or a bound has passed
    /// (`hold: "over"`: it is gone after all).
    #[serde(rename = "windowclosed")]
    WindowClosed {
        #[serde(skip_serializing_if = "Option::is_none")]
        root: Option<NodeId>,
        #[serde(skip_serializing_if = "Option::is_none")]
        hold: Option<Hold>,
        /// It closes because the app was asked to quit (or the session is ending), not by the
        /// person's close of this window (`onClose`'s `quit`; T3032).
        #[serde(rename = "isQuit", skip_serializing_if = "std::ops::Not::not")]
        is_quit: bool,
    },
    /// The person asked the app to quit, and it has work under way ([`Request::Unfinished`]): it
    /// goes on, and quits when it says so itself ([`Request::Quit`]).
    #[serde(rename = "quitrequest")]
    QuitRequest,
    /// A launch reached the app (docs/app-structure.md, "Launches"): its own start, or a later
    /// one handed to it on the session bus, accepted by [`crate::launch`]'s rules:
    /// `{"t":"launch","kind":"open","paths":[…],"ask":3}`. With `ask`, the interface answers which
    /// window comes forward for it ([`Request::Launched`]), within half a second.
    #[serde(rename = "launch")]
    Launch {
        #[serde(flatten)]
        launch: crate::launch::Launch,
        #[serde(skip_serializing_if = "Option::is_none")]
        ask: Option<u64>,
        /// Of an `activate`: it came with a press's activation token, so a person asked for it (T2075).
        #[serde(rename = "isByPress", skip_serializing_if = "std::ops::Not::not")]
        is_by_press: bool,
    },
    /// The answer to [`Request::ActivationToken`], once for each: the variables that the started
    /// program is given ([`crate::launch::token_environment`]), none where the desktop gives no
    /// token. A secret for a few seconds: never written to a log.
    #[serde(rename = "activationtoken")]
    ActivationToken { req: u64, environment: BTreeMap<&'static str, String> },
    /// The answer to [`Request::Copy`], once for each: whether the clipboard took the text.
    #[serde(rename = "copied")]
    Copied { req: u64, taken: bool },
    /// The answer to [`Request::ReadClipboard`], once for each: the local files on the clipboard, in
    /// their order, and its plain text. `error`: why neither is given, one word: `notPressed`,
    /// `tooLarge`, `unreadableName` or `noAnswer`.
    #[serde(rename = "clipboardread")]
    ClipboardRead {
        req: u64,
        files: Vec<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        text: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        error: Option<&'static str>,
    },
    /// What kinds the clipboard offers, for an app that watches it ([`Request::WatchClipboard`]): at
    /// once, and when they may have changed. Nothing of the content is read.
    #[serde(rename = "clipboard")]
    Clipboard {
        #[serde(rename = "hasFiles")]
        has_files: bool,
        #[serde(rename = "hasText")]
        has_text: bool,
    },
    /// The answer to [`Request::HeldWindows`], once for each: the `id`s of the app's windows that the
    /// desktop may still ask it to bring back. Without `windows` nobody knows which they are, which is
    /// never the same as none.
    #[serde(rename = "heldwindows")]
    HeldWindows {
        req: u64,
        #[serde(skip_serializing_if = "Option::is_none")]
        windows: Option<Vec<String>>,
    },
    /// What the desktop says of a [`Request::QuitCopies`]: `refused` for the whole order, or `asked`
    /// or `noWindow` once for each copy (`copy`: its place in the request); after `asked`, `kept` if
    /// a window of that copy stays. With `kept`, `answers` says whether its app answers (T2656): a
    /// desktop that says it sends `kept` also at once for one that does not answer, and again each
    /// time that changes; none from an older desktop, which does not say.
    #[serde(rename = "quitcopies")]
    QuitCopies {
        req: u64,
        said: QuitWord,
        #[serde(skip_serializing_if = "Option::is_none")]
        copy: Option<u32>,
        #[serde(skip_serializing_if = "Option::is_none")]
        answers: Option<bool>,
    },
    /// The answer to [`Request::CutText`], once for each: the whole of the text and its drawn
    /// rectangle `[x, y, width, height]` in window points, or neither when none is drawn cut there.
    #[serde(rename = "cuttext")]
    CutText {
        req: u64,
        #[serde(skip_serializing_if = "Option::is_none")]
        text: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        rect: Option<[f32; 4]>,
    },
    /// The app's process is about to end (docs/app-structure.md, "When the process ends"): the
    /// app's last moment to finish a write it holds. The process ends when the app answers
    /// ([`crate::backend::Backend::closing_done`]) or [`crate::backend::CLOSING_BOUND`] after
    /// this was sent, whichever comes first. Sent once, and never after a crash, a kill, a failed
    /// start or a power cut.
    #[serde(rename = "closing")]
    Closing { reason: ClosingReason },
    /// The person's key for shortcuts changed (D257): what the app asked of the module's
    /// `isCommandLogo` has another answer now, and what shows a shortcut is drawn again.
    #[serde(rename = "commandkey")]
    CommandKey,
    /// The person chose another accent (T1530): the module's `accent` has another answer, and what
    /// the app draws in it in code is drawn again. Classes follow it by themselves.
    #[serde(rename = "accent")]
    Accent,
    /// The scale of the display the app's window (or its shell surface) is on, in pixels a point,
    /// 1.5 included: sent when it changes, and as the app connects when it is known already and
    /// not 1, which is what an app takes it to be until told. `root`: the surface it is of, by its
    /// node; none for the one window of an app that has no node for it.
    #[serde(rename = "displayscale")]
    DisplayScale {
        scale: f64,
        #[serde(skip_serializing_if = "Option::is_none")]
        root: Option<NodeId>,
    },
    /// Whether the person has Reduce Motion on: sent when it changes, and as the app connects when
    /// it is known already and on, as an app takes it to be off until told.
    #[serde(rename = "motionreduced")]
    MotionReduced { on: bool },
    /// The person resized the window by an edge or a corner, and has let go: its size now, in
    /// points. Never for a size the app, the framework or the display server chose, nor for a
    /// window that is maximized, tiled or full screen. `root`: the window, by its node.
    #[serde(rename = "windowresized")]
    WindowResized {
        width: f32,
        height: f32,
        #[serde(skip_serializing_if = "Option::is_none")]
        root: Option<NodeId>,
    },
    /// The first frame with the content of a window's node is on the screen: once for each node, also
    /// for one that takes over a window that is open. `ms`: since when, on the wall clock. `shown`:
    /// `display` when the display said so, `sent` when it says nothing and `ms` is the time of this
    /// event. A window's loading state is content.
    #[serde(rename = "windowshown")]
    WindowShown { root: NodeId, ms: f64, shown: &'static str },
    /// The window or shell surface of a node has the keyboard (`on`), or has it no more; a menu of the
    /// window's own that takes it changes nothing. `ms`: since when, on the wall clock. A node hears nothing until its
    /// window has the keyboard, and at once when it takes over a window that has it.
    #[serde(rename = "windowfocus")]
    WindowFocus { root: NodeId, on: bool, ms: f64 },
    /// The laid-out size of a node with the `follows_size` prop, in points: after its first layout,
    /// then when it changes. A move is no change, nor is hiding it.
    #[serde(rename = "size")]
    Size { id: NodeId, w: f32, h: f32 },
    /// A modal overlay asks to close: a press outside it, or Escape. The client closes it by
    /// removing it; nothing closes by itself.
    #[serde(rename = "dismiss")]
    Dismiss { id: NodeId },
    /// An image element's picture is on screen: its own size in pixels (`docs/images.md`).
    #[serde(rename = "load")]
    Load { id: NodeId, width: u32, height: u32 },
    /// An image element's picture cannot be drawn: its kind (`notFound`, `unreadable`,
    /// `unsupported`, `corrupt`, `tooLarge`) and the text for a log. The element draws its style
    /// alone.
    #[serde(rename = "loadfailed")]
    LoadFailed { id: NodeId, kind: crate::image::FailKind, detail: String },
    /// A secondary press over a node listening for it, at `x`, `y` in window points: where a
    /// context menu opens.
    #[serde(rename = "context")]
    Context { id: NodeId, x: f32, y: f32 },
    /// A range control (a node listening for [`listen::ADJUST`]) asked to change its value. One
    /// of: `step`, a number of the control's steps (the arrow keys move by 1 and the Page keys by
    /// 10, increasing toward the end of the reading direction, and assistive technology's
    /// increment and decrement by 1); `limit`, `min` or `max` (Home and End); `value`, a value
    /// assistive technology set. The client moves, snaps and clamps the value.
    #[serde(rename = "adjust")]
    Adjust {
        id: NodeId,
        #[serde(skip_serializing_if = "Option::is_none")]
        step: Option<i32>,
        #[serde(skip_serializing_if = "Option::is_none")]
        limit: Option<&'static str>,
        #[serde(skip_serializing_if = "Option::is_none")]
        value: Option<f64>,
    },
    /// The pointer pressed on a node listening for [`listen::TRACK`], and is followed until it is
    /// released: `phase` is `down`, `move` or `up`; `x`, `y` are where, in the node's own points
    /// from its start edge (the left, or the right in a right-to-left layout) and its top; `w`,
    /// `h` its size; on `up`, `canceled` says the gesture was taken away (Escape, the window
    /// lost focus) and whatever it moved should go back; `dx`, `dy` the pointer's travel since
    /// the press in window points, which does not depend on where the node is drawn, so a node
    /// that moves under its own drag (a window by its title bar) places itself at its place at
    /// the press plus the travel. `input` numbers the window's pointer inputs; the commit the app
    /// makes after handling one names it back ([`Batch::input`]), for the delay measure. `early`: on
    /// `up`, [`Event::DoublePress`]'s.
    #[serde(rename = "track")]
    Track {
        id: NodeId,
        phase: &'static str,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        dx: f32,
        dy: f32,
        canceled: bool,
        input: u64,
        /// The modifiers held at this input, as [`PressMods`]'s.
        #[serde(skip_serializing_if = "std::ops::Not::not")]
        shift: bool,
        #[serde(skip_serializing_if = "std::ops::Not::not")]
        cmd: bool,
        #[serde(skip_serializing_if = "Option::is_none")]
        early: Option<&'static str>,
        /// [`PressMods::activating`], of the press that is followed: on `down` and `up`.
        #[serde(skip_serializing_if = "std::ops::Not::not")]
        activating: bool,
    },
    /// Two fingers swipe along a node listening for [`listen::SWIPE`]: a stroke of theirs that
    /// began over it and went sideways, which is its until they lift (`phase` `down`, `move`,
    /// `up`). `dx` is their travel since the stroke began, in window points, rightward; `w` the
    /// node's width. A mouse's wheel and the system's momentum are never told.
    #[serde(rename = "swipe")]
    Swipe { id: NodeId, phase: &'static str, dx: f32, w: f32 },
    /// The user drags a `draggable` node, by itself or by its handle ([`crate::drag`]): `phase` is
    /// `down`, `move` or `up`; `placed` is the place its constraints gave, its start edge and top
    /// in its parent, which the client usually takes; `room` how far it can go in its parent (the
    /// parent's size less its own); on `up`, `canceled` says the gesture was taken away, and
    /// `placed` is then the place at the press. `input` as [`Event::Track`]'s.
    #[serde(rename = "drag")]
    Drag { id: NodeId, phase: &'static str, placed: [f32; 2], room: [f32; 2], canceled: bool, input: u64 },
    /// The user dragged the row keyed `key` of template list `id` to another place ([`crate::reorder`]):
    /// before the row keyed `before`, or after the last one that moves. `input` as [`Event::Track`]'s:
    /// the list shows the place until the batch that names it.
    #[serde(rename = "reorder")]
    Reorder {
        id: NodeId,
        key: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        before: Option<String>,
        input: u64,
    },
    /// A drag from outside the window that the node takes came over it, or left it: by moving off it
    /// or out of the window, by a drop, or by the drag's end elsewhere (Escape).
    #[serde(rename = "drag_over")]
    DragOver {
        id: NodeId,
        /// Something of a kind the node takes is over it now. Nothing else is told before the drop.
        is_over: bool,
    },
    /// A drag began on the node, or on a row of the list: `drag` numbers it, `files` and `text`
    /// are exactly what it carries. Said before any receiver can have them.
    #[serde(rename = "offer_start")]
    OfferStart {
        id: NodeId,
        drag: u32,
        #[serde(serialize_with = "crate::launch::given_paths", skip_serializing_if = "Vec::is_empty")]
        files: Vec<std::ffi::OsString>,
        #[serde(skip_serializing_if = "Option::is_none")]
        text: Option<String>,
    },
    /// The drag numbered `drag` ended.
    #[serde(rename = "offer_end")]
    OfferEnd {
        id: NodeId,
        drag: u32,
        /// A receiver took what it carried. Else it was canceled: by Escape, let go where nothing
        /// takes it, refused, or its row or window went away.
        is_dropped: bool,
    },
    /// Something dragged from outside the window was let go over a node that takes it (its `takes`
    /// prop): `files`, their paths as [`crate::launch::Launch::Open`] gives them, or `text`.
    #[serde(rename = "drop")]
    Drop {
        id: NodeId,
        #[serde(serialize_with = "crate::launch::given_paths", skip_serializing_if = "Vec::is_empty")]
        files: Vec<std::ffi::OsString>,
        #[serde(skip_serializing_if = "Option::is_none")]
        text: Option<String>,
    },
    /// The pointer moved over a node listening for [`listen::POINTER`], to `x`, `y` in window
    /// points (a menu following the pointer toward its open submenu).
    #[serde(rename = "pointer")]
    Pointer { id: NodeId, x: f32, y: f32 },
    /// For a node listening for [`listen::ALT_KEY`] that has the focus: whether Option (Alt) is held,
    /// at each change of a modifier; false as the keyboard is lost.
    #[serde(rename = "altkey")]
    AltKey { id: NodeId, held: bool },
    /// The menu the system showed for the [`Request::SystemMenu`] numbered `id` is gone: `value`
    /// is the chosen item's, or null when nothing was chosen. Sent once for each such request.
    #[serde(rename = "system-menu-closed")]
    SystemMenuClosed {
        id: u64,
        value: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        early: Option<&'static str>,
    },
}

impl Event {
    pub fn encode(&self) -> String {
        serde_json::to_string(self).unwrap_or_else(|_| "{\"t\":\"error\",\"message\":\"unencodable event\"}".into())
    }
}

/// Synchronous reads of what the drawing thread publishes, answered without a round trip
/// through the event queue.
#[derive(Clone, Debug, PartialEq)]
pub enum Request {
    /// Counters: batches, ops, view runs and their time.
    Stats,
    /// The drawn rectangle of a node with the `measure` prop: `[x, y, width, height]` or null.
    Rect { id: NodeId },
    /// A scroll area's offset `[x, y]`, or null.
    Scroll { id: NodeId },
    /// A text input's selection as last drawn, `{"start", "end"}` as [`Event::Selection`] gives it,
    /// and `"rect"`, where its caret's line is in the window; null for a secure input, one not
    /// drawn yet, and any other node.
    Caret { id: NodeId },
    /// Where a zoomable scroll area is going, or stands: `{"op":"zoom","id":5}`.
    Zoom { id: NodeId },
    /// A named shared value (a scroll offset or a drag), or null.
    Value { name: String },
    /// Test only: stands in for the desktop's colour-scheme signal. `None` follows the system.
    Appearance { dark: Option<bool> },
    /// The app's language as a BCP 47 tag (D217), for the whole process: the text engine shapes
    /// and falls back in it (Han's regional forms, a script's own font). `None`: no language.
    /// `words` are that language's, by name, for the menus we do not draw (a text field's own, on
    /// macOS): `cut`, `copy`, `paste`, `learnSpelling`, `noGuesses`. One left out stays English.
    Language { tag: Option<String>, words: HashMap<String, String> },
    /// The backend's own start-up marks, as wall-clock milliseconds by name (measurements).
    Marks,
    /// How fast a flick's glide starts, for the whole process (T080; the default is `native`):
    /// `{"op":"launch","launch":"chosen"|"native"}`.
    Launch { launch: crate::backend::GlideLaunch },
    /// The delay of the recent drags, from each pointer input to the frame that showed it, with
    /// its stages, and the frame intervals meanwhile (docs/protocol.md, "Drag delay").
    Drags,
    /// An app that runs without a window opens (`true`) or closes (`false`) the window that no
    /// `window` node is in, after the batches sent before this request are applied, so that the
    /// window's first frame draws them: `{"op":"window","open":true}`. A window with a node opens
    /// and closes with it, and this does nothing to one. An error for any other app.
    Window { open: bool },
    /// Whether the system shows this app's menus: when it does, the interface asks for each with
    /// `SystemMenu` instead of drawing it. The same for the life of the process.
    SystemMenus,
    /// Opens a menu shown by the system, numbered `id` by the interface; answered by one
    /// [`Event::SystemMenuClosed`]. An error where the system shows none.
    SystemMenu { id: u64, menu: SystemMenu },
    /// A token that lets a program the app starts now bring its window forward, for the person's
    /// press the app is answering (T511): `{"op":"activationToken","req":1}`. Answered by one
    /// [`Event::ActivationToken`] with the same number. With `"canOpenNothing":true` it is for a press
    /// that may open no window: a piece of the shell then leaves the keyboard where it is (T2301).
    ActivationToken { req: u64, can_open_nothing: bool },
    /// Puts plain text on the clipboard, for the person's press or key that the app is answering
    /// (T143): `{"op":"copy","req":1,"text":"84"}`. The system may refuse it at any other time.
    /// Answered by one [`Event::Copied`] with the same number. With `files`, whole paths, they go as
    /// a `text/uri-list`, and `text` beside them, their names when it is not given (T3076):
    /// `{"op":"copy","req":1,"files":["/home/u/a"]}`. Refused, with no event, for a path that is not
    /// a whole one and for more than [`crate::clipboard`]'s bounds.
    Copy { req: u64, text: String, files: Vec<String> },
    /// The files and the text on the clipboard, for the person's press, key or command that the app
    /// is answering, and refused at any other time: `{"op":"readClipboard","req":1}`. Answered by one
    /// [`Event::ClipboardRead`] with the same number.
    ReadClipboard { req: u64 },
    /// Whether the app is told by [`Event::Clipboard`] what kinds the clipboard offers:
    /// `{"op":"watchClipboard","on":true}`.
    WatchClipboard { on: bool },
    /// Which windows of the app the desktop may still ask it to bring back (`forgottenWindows`,
    /// T1771): `{"op":"heldWindows","req":1}`. Answered by one [`Event::HeldWindows`] with the same
    /// number, a few seconds later at the most.
    HeldWindows { req: u64 },
    /// For the system's Task Manager, at the person's press: the windows of these copies are asked to
    /// close (T1151), each copy the service manager's ids of its live units' starts:
    /// `{"op":"quitCopies","req":1,"copies":[["…","…"],["…"]],"within":3000}`. Answered by [`Event::QuitCopies`]
    /// with the same number. `within`: how many milliseconds there are for the desktop to take it.
    /// The desktop takes it from no other app.
    QuitCopies { req: u64, copies: Vec<Vec<String>>, within: u64 },
    /// Whether the text under `at` (window points), inside the node `id`, is drawn cut (one line or
    /// a clamp that does not hold it all): `{"op":"cutText","req":1,"id":7,"at":[120,48]}`. Read
    /// from the last frame, so it is for a pointer at rest, not for every move. Answered by one
    /// [`Event::CutText`] with the same number.
    CutText { req: u64, id: NodeId, at: [f32; 2] },
    /// What the app is doing that a quit would cut short, in one line, or nothing any more
    /// (`setUnfinishedWork`): `{"op":"unfinished","summary":"Copying 214 photos"}`. Answers whether
    /// it may start: false once the app is quitting, and then nothing is kept.
    /// `window`: the `id` of the window the work is in, when it is one's: only that one's close
    /// then waits for the app, and the last one's.
    Unfinished { summary: Option<String>, window: Option<String> },
    /// Ends the app: `{"op":"quit"}`. With `asks`, as its Quit command does: an app with work under
    /// way is asked first ([`Event::QuitRequest`]). In an app that runs without a window, that one
    /// with `asks` ends nothing: its windows close, each as at the person's close.
    Quit { asks: bool },
    /// The interface's answer to the [`Event::Launch`] numbered `ask`, after the batches sent before
    /// it: `{"op":"launched","ask":3,"root":7}`, `"window":"b"`, `"refused":true` or nothing more.
    Launched { ask: u64, answer: LaunchAnswer },
    /// An open window comes to the front, with the keyboard (`bringForward`):
    /// `{"op":"bringForward","root":7}`, after the batches sent before it.
    BringForward { root: NodeId },
    /// The app's Close Window command: the window closes as if the person had pressed its close
    /// control, or stays if that would do nothing: `{"op":"closeWindow","root":7}`. `root`: the
    /// window, by its node; without one, the window used last.
    CloseWindow { root: Option<NodeId> },
}

/// Which window comes forward for a launch ([`Request::Launched`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LaunchAnswer {
    /// The one with this node.
    Root(NodeId),
    /// The one with this `id`, once a batch opens it.
    Named(String),
    /// The app named none: the one used last.
    Any,
    /// None: the app refused what was asked.
    Refused,
}

impl Request {
    pub fn decode(s: &str) -> Result<Request, String> {
        let v: Value = serde_json::from_str(s).map_err(|e| e.to_string())?;
        let id = v.get("id").and_then(Value::as_u64).unwrap_or(0) as NodeId;
        Ok(match v.get("op").and_then(Value::as_str).unwrap_or("") {
            "stats" => Request::Stats,
            "rect" => Request::Rect { id },
            "scroll" => Request::Scroll { id },
            "caret" => Request::Caret { id },
            "zoom" => Request::Zoom { id },
            "value" => Request::Value { name: v.get("name").and_then(Value::as_str).unwrap_or("").to_string() },
            "appearance" => Request::Appearance { dark: v.get("dark").and_then(Value::as_bool) },
            "language" => Request::Language {
                tag: v.get("tag").and_then(Value::as_str).filter(|t| !t.is_empty()).map(str::to_string),
                words: v.get("words").and_then(Value::as_object).into_iter().flatten().filter_map(|(k, w)| Some((k.clone(), w.as_str()?.to_string()))).collect(),
            },
            "marks" => Request::Marks,
            "drags" => Request::Drags,
            "window" => Request::Window {
                open: v.get("open").and_then(Value::as_bool).ok_or("window: `open` must be true or false")?,
            },
            "copy" => {
                let req = v.get("req").and_then(Value::as_u64).ok_or("copy: `req` must be a number")?;
                let text = match v.get("text") {
                    None => None,
                    Some(text) => Some(text.as_str().ok_or("copy: `text` must be a string")?.to_string()),
                };
                let files: Vec<String> = match v.get("files") {
                    None => Vec::new(),
                    Some(files) => serde_json::from_value(files.clone()).map_err(|_| "copy: `files` must be a list of paths")?,
                };
                if files.is_empty() && v.get("files").is_some() {
                    return Err("copy: `files` is empty".into());
                }
                let text = match files.is_empty() {
                    true => text.ok_or("copy: `text` must be a string")?,
                    false => crate::clipboard::copy_text(&files, text).map_err(|e| format!("copy: {e}"))?,
                };
                Request::Copy { req, text, files }
            }
            "readClipboard" => Request::ReadClipboard {
                req: v.get("req").and_then(Value::as_u64).ok_or("readClipboard: `req` must be a number")?,
            },
            "watchClipboard" => Request::WatchClipboard {
                on: v.get("on").and_then(Value::as_bool).ok_or("watchClipboard: `on` must be true or false")?,
            },
            "cutText" => Request::CutText {
                req: v.get("req").and_then(Value::as_u64).ok_or("cutText: `req` must be a number")?,
                id,
                at: v
                    .get("at")
                    .and_then(|at| serde_json::from_value(at.clone()).ok())
                    .ok_or("cutText: `at` must be a point")?,
            },
            "system-menus" => Request::SystemMenus,
            "system-menu" => Request::SystemMenu {
                id: v.get("id").and_then(Value::as_u64).ok_or("system-menu: `id` must be a number")?,
                menu: SystemMenu::decode(&v)?,
            },
            "activationToken" => Request::ActivationToken {
                req: v.get("req").and_then(Value::as_u64).ok_or("activationToken: `req` must be a number")?,
                can_open_nothing: v.get("canOpenNothing").and_then(Value::as_bool).unwrap_or(false),
            },
            "heldWindows" => Request::HeldWindows {
                req: v.get("req").and_then(Value::as_u64).ok_or("heldWindows: `req` must be a number")?,
            },
            "quitCopies" => Request::QuitCopies {
                req: v.get("req").and_then(Value::as_u64).ok_or("quitCopies: `req` must be a number")?,
                copies: v
                    .get("copies")
                    .and_then(|copies| Vec::<Vec<String>>::deserialize(copies).ok())
                    .ok_or("quitCopies: `copies` must be a list of lists of texts")?,
                within: v.get("within").and_then(Value::as_u64).ok_or("quitCopies: `within` must be a number")?,
            },
            "unfinished" => {
                let text = |field: &str| v.get(field).and_then(Value::as_str).map(str::to_string);
                Request::Unfinished { summary: text("summary"), window: text("window") }
            }
            "quit" => Request::Quit { asks: v.get("asks").and_then(Value::as_bool).unwrap_or(false) },
            "launched" => Request::Launched {
                ask: v.get("ask").and_then(Value::as_u64).ok_or("launched: `ask` must be a number")?,
                answer: match (v.get("root").and_then(Value::as_u64), v.get("window").and_then(Value::as_str)) {
                    _ if v.get("refused").and_then(Value::as_bool) == Some(true) => LaunchAnswer::Refused,
                    (Some(root), _) => LaunchAnswer::Root(root as NodeId),
                    (None, Some(id)) => LaunchAnswer::Named(id.to_string()),
                    (None, None) => LaunchAnswer::Any,
                },
            },
            "bringForward" => Request::BringForward {
                root: v.get("root").and_then(Value::as_u64).ok_or("bringForward: `root` must be a number")? as NodeId,
            },
            "closeWindow" => Request::CloseWindow { root: v.get("root").and_then(Value::as_u64).map(|r| r as NodeId) },
            "launch" => {
                let l = v.get("launch").and_then(Value::as_str).unwrap_or("");
                Request::Launch { launch: crate::backend::GlideLaunch::parse(l).ok_or_else(|| format!("unknown launch {l}"))? }
            }
            o => return Err(format!("unknown request {o}")),
        })
    }
}

/// An edit that a text input does itself: the platforms' own, by their keys and from the Edit menu,
/// and a document's.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum FieldEdit {
    Undo,
    Redo,
    Cut,
    Copy,
    Paste,
    SelectAll,
    /// The selected lines of a document become tasks, or text again; from its title, a new task
    /// under it.
    TaskList,
}

/// Where the held close of a window is ([`Event::WindowClosed`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Hold {
    /// The window stays on screen, for the app to answer.
    Asked,
    /// The app did not answer in time: the window is gone.
    Over,
}

/// Why the app's process is about to end ([`Event::Closing`]), the same on every platform.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ClosingReason {
    /// The person closed the app's last window (its close button, the window menu, a shortcut).
    /// Never for an app that runs without a window, whose window's close leaves its process.
    Closed,
    /// The app was asked to quit with its windows open: its Quit command, the Dock, its own call.
    Quit,
    /// The system ended it: the session ending, an update restarting it, a terminal closed or
    /// Ctrl-C (a termination, hang-up or interrupt signal).
    Ended,
}
