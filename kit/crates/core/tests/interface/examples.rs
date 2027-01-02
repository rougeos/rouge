//! What the core takes where serde cannot be asked (`shapes.rs`), one example of each form. The
//! tests in `main.rs` hold these to the code: a word or a field the code knows and no example uses
//! is a failure.

use kit_core::image::FailKind;
use kit_core::launch::Launch;
use std::ffi::OsString;
use std::os::unix::ffi::OsStringExt;
use kit_core::protocol::{ClosingReason, Event, FieldEdit, Hold, PressMods, TextTop};
use kit_core::zoom_view::{Shown, Zoom};
use serde_json::{Value, json};

/// A type that reads itself, or that serde reads whole before choosing.
pub struct Opaque {
    /// Its name, as `shapes.rs` meets it.
    pub name: &'static str,
    pub examples: Vec<Value>,
    /// Props that hold such a value, to read it through.
    pub within: fn(Value) -> Value,
    /// Where the words and the fields it knows are written: a file, and how each block begins
    /// (`source.rs`).
    pub source: Vec<(&'static str, &'static str)>,
}

const VALUES: &str = include_str!("../../src/style/values.rs");
const DRAG: &str = include_str!("../../src/drag.rs");
const IMAGE: &str = include_str!("../../src/image.rs");
const PROPS: &str = include_str!("../../src/props.rs");
const ROLE: &str = include_str!("../../src/role.rs");
const ZOOM: &str = include_str!("../../src/zoom_view.rs");

pub fn opaque() -> Vec<Opaque> {
    let o = |name, examples: Value, within, source: &[(&'static str, &'static str)]| {
        let Value::Array(examples) = examples else { panic!("{name}: a list of examples") };
        Opaque { name, examples, within, source: source.to_vec() }
    };
    vec![
        o(
            "drag::Constraint",
            json!([
                {"kind": "axis", "axis": "x"},
                {"kind": "axis", "axis": "y"},
                {"kind": "step", "size": 10.0, "from": "25%"},
                {"kind": "stops", "places": [0.0, "50%"], "distance": 8.0, "measure": "pointer"},
                {"kind": "stops", "places": [0.0], "measure": "placed"},
                {"kind": "within", "area": "parent", "padding": {"start": 1.0, "end": 2.0, "top": 3.0, "bottom": 4.0}},
                {"kind": "within", "area": {"x": [0.0, null], "y": [null, 200.0]}},
            ]),
            |v| json!({"draggable": {"constraints": [v]}}),
            &[
                (DRAG, "pub enum Constraint {"),
                (DRAG, "pub struct StopsOptions {"),
                (DRAG, "pub enum Measure {"),
                (DRAG, "pub struct Padding {"),
                (DRAG, "enum WireArea {"),
            ],
        ),
        o(
            "image::Align",
            json!(["center", "top", "bottom", "left", "right", "topLeft", "topRight", "bottomLeft", "bottomRight"]),
            |v| json!({"image": {"source": {"path": "/a.png"}, "align": v}}),
            &[(IMAGE, "impl Align {")],
        ),
        o("image::Named", json!([1]), |v| json!({"image": {"source": {"pixels": v}}}), &[]),
        o("props::InitialSelection", json!([[1, 3], [0, null]]), |v| json!({"initial_selection": v}), &[]),
        o(
            "props::ScrollOffset",
            json!([40.0, {"x": 1.0, "y": 2.0}]),
            |v| json!({"scroll_start": {"offset": v}}),
            &[(PROPS, "pub enum ScrollOffset {")],
        ),
        o(
            // `group` is left out: it is what an unknown role becomes.
            "role::Role",
            json!([
                "button", "checkbox", "switch", "list", "listitem", "heading", "link", "tab", "tablist", "tabpanel", "textbox", "status", "dialog",
                "window", "toolbar", "region", "main", "navigation", "alert", "separator", "img", "image", "radio", "option", "listbox", "radiogroup",
                "slider", "progressbar", "menu", "menuitem", "tooltip", "tree", "treeitem", "grid", "table", "treegrid", "row", "columnheader", "gridcell", "cell", "none"
            ]),
            |v| json!({"role": v}),
            &[(ROLE, "    pub fn parse(s: &str) -> Role {")],
        ),
        o(
            "style::values::BlurFade",
            json!(["auto", "text", "none", 6.0]),
            |v| json!({"tw": {"blur_fade": v}}),
            &[(VALUES, "impl<'de> Deserialize<'de> for BlurFade {")],
        ),
        o(
            "style::values::ColorValue",
            json!(["#abc", "#aabbcc", "#aabbccdd", {"l": "#ffffff", "d": "#000000"}, {"a": "accent-ink", "l": "#ffffff", "d": "#000000"}]),
            |v| json!({"tw": {"fill": v}}),
            &[(VALUES, "pub enum ColorValue {")],
        ),
        o("style::values::CornerSmoothing", json!([0.6]), |v| json!({"tw": {"cornerSmoothing": v}}), &[]),
        o(
            "style::values::Insets",
            json!([[1.0, 2.0], [1.0, 2.0, 3.0, 4.0], ["50%", null], [null, null, 0.0, 0.0], true, false]),
            |v| json!({"tw": {"abs": v}}),
            &[(VALUES, "impl<'de> Deserialize<'de> for Edge {"), (VALUES, "impl<'de> Deserialize<'de> for Insets {")],
        ),
        o(
            "style::values::Length",
            json!([10.0, "full", "fit", "auto", "50%", {"vw": 1.0, "vh": 0.5, "pt": -8.0}]),
            |v| json!({"tw": {"w": v}}),
            &[(VALUES, "impl<'de> Deserialize<'de> for Length {"), (VALUES, "        struct Win {")],
        ),
        o(
            "style::values::Shadow",
            json!([[0.0, 1.0, 2.0, 0.0, "#00000040"], [0.0, 1.0, 2.0, 0.0, "#00000040", true]]),
            |v| json!({"tw": {"shadow": [v]}}),
            &[],
        ),
        o(
            // The centre alone is left out: it is what a value that cannot be read becomes.
            "style::values::TransformOrigin",
            json!(["top", "bottom", "left", "right", "start", "end", "center top", "50% 0%", "top 25%"]),
            |v| json!({"tw": {"transformOrigin": v}}),
            &[(VALUES, "    pub fn parse(s: &str) -> Option<TransformOrigin> {")],
        ),
        o(
            "style::values::Transition",
            json!(["fade", "scale", "slide-up", "slide-down", "slide-left", "slide-right", "push", "blur", "roll-up", "roll-down", "scale-110", "zoom-94"]),
            |v| json!({"tw": {"enter": v}}),
            &[(VALUES, "impl<'de> Deserialize<'de> for Transition {")],
        ),
        o(
            "style::values::Truncate",
            json!([true, false, "ellipsis", "fade", "middle"]),
            |v| json!({"tw": {"truncate": v}}),
            &[(VALUES, "impl<'de> Deserialize<'de> for Truncate {")],
        ),
        o(
            "zoom_view::Zoom",
            json!(["fit", "fit-width", 1.5]),
            |v| json!({"zoomable": {"size": [300.0, 200.0], "zoom": v, "min": 0.1, "max": 3.0}}),
            &[(ZOOM, "pub enum Fit {")],
        ),
    ]
}

/// Every place that takes a text: the words that are read there later, or none where any text
/// goes (a label, an id, a name the app chose). A new text field fails until it stands here.
pub const TEXTS: &[(&str, &[&str])] = &[
    ("drag::Drives.name", &[]),
    ("image::Source.path", &[]),
    ("overlay::Overlay.anchor", &[]),
    ("overlay::Overlay.opener", &[]),
    ("overlay::Overlay.within", &[]),
    ("props::AssistiveRefusal.with_keyboard", &[]),
    ("props::AssistiveRefusal.without", &[]),
    ("props::Bind.src", &[]),
    ("props::Drag.value", &[]),
    ("props::Glyph.f", &[]),
    ("props::Glyph.faint", &[]),
    ("props::Glyph.o", &[]),
    ("props::Offer.files", &[]),
    ("props::Offer.text", &[]),
    ("props::Props.actions", &[]),
    ("props::Props.active_descendant", &[]),
    ("props::Props.description", &[]),
    ("props::Props.force", &["press", "focus"]),
    ("props::Props.id", &[]),
    // Names of keys, as the `key` event gives them, and `*`.
    ("props::Props.keys", &["Mod+", "Ctrl+", "*"]),
    ("props::Props.kept_key", &[]),
    ("props::Props.label", &[]),
    ("props::Props.matched", &[]),
    ("props::Props.placeholder", &[]),
    ("props::Props.popup", &["menu", "listbox", "dialog"]),
    ("props::Props.scene", &["dust"]),
    ("props::Props.scroll_value", &[]),
    ("props::Props.shape", &[]),
    ("props::Props.slot", &[]),
    ("props::Props.source", &[]),
    ("props::Props.text", &[]),
    ("props::Props.value", &[]),
    ("props::ScrollPlace.row", &[]),
    ("props::RangeValue.text", &[]),
    ("props::ScrollPlace.top.key", &[]),
    ("props::ScrollPlace.visible", &[]),
    ("props::WindowProps.id", &[]),
    ("props::WindowProps.parent", &[]),
    ("props::WindowProps.title", &[]),
    ("shell::ShellSurface.display", &[]),
    ("shell::ShellSurface.name", &[]),
    ("style::Style.edge_fade_band_from_b", &["s", "e"]),
    ("style::Style.edge_fade_band_from_e", &["t", "b"]),
    ("style::Style.edge_fade_band_from_s", &["t", "b"]),
    ("style::Style.edge_fade_band_from_t", &["s", "e"]),
];

/// Batches: every operation, every kind of element and every field of the batch itself.
pub fn batches() -> Vec<Value> {
    vec![
        json!({
            "seq": 12, "notify": true, "animate": true, "answers": 4, "loading": true, "tells_late_size": true,
            "controls": {"closable": true, "minimizable": false},
            "content_size": {"width": 640.0, "height": 480.0, "is_proportional": true},
            "min_size": {"width": 320.0, "height": 240.0},
            "first_size": {"width": 800.0, "height": 600.0},
            "trace": {"render": 1.5},
            "input": {"n": 3, "received": 1.0, "handled": 2.0, "committing": 3.0, "sent": 4.0},
            "ops": [["b"]],
        }),
        json!({"content_size": null, "min_size": null, "first_size": null, "ops": []}),
        json!({"ops": [
            ["st", 1, {"gap": 8.0}],
            ["gl", 2, {"v": 24, "o": "M4 12h16"}],
            ["c", 1, "view", {"id": "a", "tws": 1}],
            ["c", 2, "icon", {"gls": 2}],
            ["c", 3, "raw", {"text": "hi"}],
            ["c", 4, "text", {}],
            ["c", 5, "input", {}],
            ["c", 6, "scroll", {}],
            ["c", 7, "vlist", {}],
            ["c", 8, "tlist", {}],
            ["c", 9, "surface", {}],
            ["c", 10, "scene", {}],
            ["c", 11, "shell_surface", {}],
            ["c", 12, "window", {"window": {"id": "main", "first_size": [800.0, 600.0], "size": [440.0, 175.0], "size_content": 440.0, "content_size": {"width": 640.0, "height": 480.0}}}],
            ["c", 13, "image", {}],
            ["c", 14, "terminal", {}],
        ]}),
        json!({"ops": [
            ["u", 1, {"label": "A", "role": null}],
            ["t", 3, "there"],
            ["v", 5, "abc", 3],
            ["a", 0, 1, 0],
            ["a", 1, 3, 2],
            ["d", 1, 3],
            ["an", true],
            ["f", 5],
            ["b"],
            ["s", 6, 1.5, 20.0],
            ["sh", 6, "end"],
            ["zt", 6, "fit"],
            ["zt", 6, 1.5, [1.5, 2.5]],
            ["zm", 6, 1.5, 2.5, true],
            ["zm", 6, null, 2.5, false],
            ["it", 5, "pasted"],
            ["ed", 5, "undo"],
            ["ed", 5, "redo"],
            ["ed", 5, "cut"],
            ["ed", 5, "copy"],
            ["ed", 5, "paste"],
            ["ed", 5, "selectAll"],
            ["ed", 5, "taskList"],
            ["cp", 5],
            ["rv", 4],
            ["sa", 4, "said"],
            ["fl", 4, -400.0],
            ["ff", 1, 7],
            ["fp", 1, 8],
            ["pi", 1, 9],
            ["hd", 10],
            ["rs"],
            ["rd", 8, 0, 2, [{"id": "r1"}]],
            ["sv", "width", 120.5],
            ["cm", {"menus": []}],
            ["cm", {"menus": []}, 1],
        ]}),
    ]
}

pub fn requests() -> Vec<Value> {
    vec![
        json!({"op": "stats"}),
        json!({"op": "rect", "id": 5}),
        json!({"op": "scroll", "id": 5}),
        json!({"op": "caret", "id": 5}),
        json!({"op": "zoom", "id": 5}),
        json!({"op": "value", "name": "feed"}),
        json!({"op": "appearance", "dark": true}),
        json!({"op": "language", "tag": "fr", "words": {"cut": "Couper"}}),
        json!({"op": "marks"}),
        json!({"op": "drags"}),
        json!({"op": "window", "open": true}),
        json!({"op": "cutText", "req": 5, "id": 7, "at": [120.0, 48.5]}),
        json!({"op": "system-menus"}),
        json!({
            "op": "system-menu", "id": 7, "anchor": "edit", "selected": "copy", "minWidth": 160.0, "gap": 2.0, "iconSize": 14.0, "iconStroke": 1.5,
            "entries": [
                {"value": "copy", "label": "Copy", "icon": {"v": 20, "o": "M4 12h16"}, "shortcut": "Mod+C", "isChecked": true},
                {"separator": true},
                {"group": "Change"},
                {"label": "More", "isDisabled": true, "entries": [{"value": "upper", "label": "Upper", "isDestructive": true}]},
            ],
        }),
        json!({"op": "system-menu", "id": 8, "root": 9, "at": [12.0, 34.5], "entries": []}),
        json!({"op": "activationToken", "req": 3}),
        json!({"op": "activationToken", "req": 3, "canOpenNothing": true}),
        json!({"op": "copy", "req": 2, "text": "84"}),
        json!({"op": "copy", "req": 2, "files": ["/a"], "text": "b"}),
        json!({"op": "readClipboard", "req": 2}),
        json!({"op": "watchClipboard", "on": true}),
        json!({"op": "heldWindows", "req": 4}),
        json!({"op": "quitCopies", "req": 6, "copies": [["0123456789abcdef0123456789abcdef"]], "within": 3000}),
        json!({"op": "unfinished", "summary": "Copying", "window": "transfer"}),
        json!({"op": "quit", "asks": true}),
        json!({"op": "launched", "ask": 3, "root": 7}),
        json!({"op": "launched", "ask": 3, "window": "b"}),
        json!({"op": "launched", "ask": 3, "refused": true}),
        json!({"op": "launched", "ask": 3}),
        json!({"op": "bringForward", "root": 7}),
        json!({"op": "closeWindow", "root": 7}),
        json!({"op": "launch", "launch": "chosen"}),
        json!({"op": "launch", "launch": "native"}),
    ]
}

/// Rows of a template list: every binding, every expression, every format.
pub fn templates() -> Vec<Value> {
    let f = |name: &str| json!({"f": name});
    let fmt = |name: &str| json!({"fmt": name, "of": {"f": "n"}});
    vec![
        json!({
            "kind": "view",
            "props": {"role": "listitem"},
            "bind": {"id": f("id"), "label": f("a.b"), "checked": f("c"), "selected": f("s"), "expanded": f("e"), "description": f("why"), "shown": {"not": f("h")}, "disabled": f("d"), "offer": f("v"),
                "actionsDisabled": [f("x"), null]},
            "styles": [{"by": {"eq": [f("s"), {"lit": true}]}, "cases": {"true": {"gap": 8.0}}}],
            "on": {"press": 3, "longPress": 4, "context": 6, "actions": [5]},
            "children": [
                {"kind": "text", "bind": {"text": {"cat": [fmt("bytes"), fmt("date"), fmt("time"), fmt("datetime"), fmt("number"), fmt("relative")]}}},
                {"kind": "text", "bind": {"text": {"plural": f("n"), "one": "# file", "other": "# files"}}},
                {"kind": "icon", "bind": {"glyph": {"case": f("k"), "cases": {"folder": f("g")}, "else": f("o")}, "filled": f("s")}},
                {"kind": "image", "bind": {"pixels": f("p")}},
            ],
        }),
    ]
}

/// Every event, with every word a field of it may hold. The fields that are left out at times are
/// in one example and not in another.
pub fn events() -> Vec<Event> {
    let mods = PressMods { shift: true, cmd: true, alt: true, count: 2, early: Some("shown"), activating: true, began: Some(9), repeat: true, arrow: true };
    let none = PressMods { count: 1, ..PressMods::default() };
    let zoom = |phase| Event::Zoom { id: 7, scale: 1.5, x: 1.5, y: 2.5, phase, wheel: true };
    let zoomed = |zoom| Event::Zoomed { id: 7, shown: Shown { zoom, scale: 1.5, visible: [1.5, 2.5, 30.5, 40.5], center: [15.5, 20.5] } };
    let track = |phase| Event::Track { id: 7, phase, x: 1.5, y: 2.5, w: 30.5, h: 40.5, dx: 5.5, dy: 6.5, canceled: false, input: 9, shift: phase == "down", cmd: phase == "down", early: (phase == "up").then_some("focus"), activating: phase != "move" };
    let swipe = |phase| Event::Swipe { id: 7, phase, dx: -5.5, w: 30.5 };
    let back_swipe = |phase| Event::BackSwipe { id: 7, phase, x: -5.5, y: 1.5, speed: -30.5 };
    let drag = |phase| Event::Drag { id: 7, phase, placed: [1.5, 2.5], room: [30.5, 40.5], canceled: false, input: 9 };
    let adjust = |step, limit, value| Event::Adjust { id: 7, step, limit, value };
    let mut all = vec![
        Event::Press { id: 7, mods },
        Event::Press { id: 7, mods: none },
        Event::DoublePress { id: 7, early: Some("focus") },
        Event::DoublePress { id: 7, early: None },
        Event::LongPress { id: 7, mods },
        Event::LongPress { id: 7, mods: none },
        Event::Action { id: 7, n: 1, early: Some("shown") },
        Event::Action { id: 7, n: 1, early: None },
        Event::Input { id: 7, v: "a".into(), seq: 3 },
        Event::Password { id: 7, empty: true, same: false, expired: true },
        Event::Password { id: 7, empty: false, same: true, expired: false },
        Event::Submit { id: 7, v: "a".into(), seq: 3, early: Some("shown") },
        Event::Submit { id: 7, v: "a".into(), seq: 3, early: None },
        Event::Focus { id: 7, on: true, keyboard: true },
        Event::FocusWithin { id: 7, on: true },
        Event::Selection { id: 7, start: 1, end: 3 },
        Event::Edits { id: Some(7), can: vec![FieldEdit::Undo, FieldEdit::Redo, FieldEdit::Cut, FieldEdit::Copy, FieldEdit::Paste, FieldEdit::SelectAll, FieldEdit::TaskList], root: Some(1) },
        Event::Edits { id: None, can: vec![], root: None },
        Event::Hover { id: 7, on: true },
        Event::Scroll { id: 7, x: 1.5, y: 2.5 },
        Event::TextTop { id: 7, top: Some(TextTop { at: 3, into: 1.5 }) },
        Event::TextTop { id: 7, top: None },
        zoom("begin"),
        zoom("change"),
        zoom("end"),
        zoomed(Zoom::FIT),
        zoomed(Zoom::Scale(1.5)),
        Event::Moved { id: 7, visible: [1.5, 2.5, 30.5, 40.5] },
        Event::Range { id: 7, first: 1, last: 20, columns: None },
        Event::Range { id: 7, first: 1, last: 20, columns: Some(4) },
        Event::Reorder { id: 7, key: "r1".into(), before: Some("r2".into()), input: 4 },
        Event::Reorder { id: 7, key: "r1".into(), before: None, input: 4 },
        Event::Rows { id: 7, first: 1, last: 20, req: 4 },
        Event::Row { id: 7, key: "r1".into(), action: 3, mods, at: None },
        Event::Row { id: 7, key: "r1".into(), action: 3, mods: none, at: None },
        Event::Row { id: 7, key: "r1".into(), action: 3, mods: none, at: Some([1.5, 2.5]) },
        Event::FocusedFirst { ask: 7, found: true },
        Event::FocusPlace { ask: 8, rect: Some([1.5, 2.5, 3.5, 4.5]), visible: Some([1.5, 2.5, 3.5, 4.5]) },
        Event::FocusPlace { ask: 8, rect: None, visible: None },
        Event::Presented { seq: 3, ms: 1.5 },
        Event::PresentedIn { ask: 9, shown: true },
        Event::Handed { ask: 10, handed: true },
        Event::Error { message: "bad batch".into() },
        Event::Ping { seq: 3 },
        Event::Key { key: "a".into(), shift: true, cmd: true, alt: true, ctrl: true, repeat: true, root: None, early: Some("repeat"), popup: None },
        Event::Key { key: "a".into(), shift: true, cmd: true, alt: true, ctrl: true, repeat: true, root: Some(7), early: None, popup: Some(9) },
        Event::Navigate { to: "back", root: Some(7) },
        Event::Navigate { to: "forward", root: None },
        Event::MenuItem { number: 12, root: Some(7) },
        Event::MenuItem { number: 12, root: None },
        Event::KeyDown { id: 7, key: "Enter".into(), shift: true, cmd: true, alt: true, ctrl: true, repeat: true, early: Some("repeat"), began: Some(9) },
        Event::KeyDown { id: 7, key: "Enter".into(), shift: true, cmd: true, alt: true, ctrl: true, repeat: true, early: None, began: None },
        Event::Closed,
        Event::WindowClosed { root: None, hold: None, is_quit: false },
        Event::WindowClosed { root: Some(7), hold: None, is_quit: false },
        Event::WindowClosed { root: Some(7), hold: None, is_quit: true },
        Event::QuitRequest,
        Event::ActivationToken { req: 3, environment: kit_core::launch::token_environment(Some("t")) },
        Event::ActivationToken { req: 3, environment: kit_core::launch::token_environment(None) },
        Event::HeldWindows { req: 4, windows: Some(vec!["a".into()]) },
        Event::HeldWindows { req: 4, windows: None },
        Event::QuitCopies { req: 6, said: kit_core::protocol::QuitWord::Asked, copy: Some(0), answers: None },
        Event::QuitCopies { req: 6, said: kit_core::protocol::QuitWord::NoWindow, copy: Some(1), answers: None },
        Event::QuitCopies { req: 6, said: kit_core::protocol::QuitWord::Refused, copy: None, answers: None },
        Event::QuitCopies { req: 6, said: kit_core::protocol::QuitWord::Kept, copy: Some(0), answers: None },
        Event::QuitCopies { req: 6, said: kit_core::protocol::QuitWord::Kept, copy: Some(0), answers: Some(false) },
        Event::QuitCopies { req: 6, said: kit_core::protocol::QuitWord::Done, copy: None, answers: None },
        Event::CutText { req: 5, text: Some("a.pdf".into()), rect: Some([1.5, 2.5, 3.5, 4.5]) },
        Event::CutText { req: 5, text: None, rect: None },
        Event::Copied { req: 2, taken: true },
        Event::ClipboardRead { req: 2, files: vec!["/a".into()], text: Some("a".into()), error: None },
        Event::ClipboardRead { req: 2, files: Vec::new(), text: None, error: Some("noAnswer") },
        Event::Clipboard { has_files: true, has_text: false },
        Event::CommandKey,
        Event::Accent,
        Event::DisplayScale { scale: 1.5, root: None },
        Event::DisplayScale { scale: 1.5, root: Some(7) },
        Event::MotionReduced { on: true },
        Event::WindowResized { width: 640.5, height: 480.5, root: None },
        Event::WindowResized { width: 640.5, height: 480.5, root: Some(7) },
        Event::WindowShown { root: 7, ms: 1765.5, shown: "display" },
        Event::WindowFocus { root: 7, on: true, ms: 1765.5 },
        Event::Size { id: 7, w: 30.5, h: 40.5 },
        Event::Dismiss { id: 7 },
        Event::Load { id: 7, width: 640, height: 480 },
        Event::Context { id: 7, x: 1.5, y: 2.5 },
        Event::DragOver { id: 7, is_over: true },
        Event::Drop { id: 7, files: vec!["/a".into(), OsString::from_vec(b"/a\xff".to_vec())], text: None },
        Event::Drop { id: 7, files: Vec::new(), text: Some("a".into()) },
        Event::OfferStart { id: 7, drag: 1, files: vec!["/a".into(), OsString::from_vec(b"/a\xff".to_vec())], text: None },
        Event::OfferStart { id: 7, drag: 2, files: Vec::new(), text: Some("a".into()) },
        Event::OfferEnd { id: 7, drag: 1, is_dropped: true },
        adjust(Some(10), None, None),
        adjust(None, Some("min"), None),
        adjust(None, Some("max"), None),
        adjust(None, None, Some(1.5)),
        track("down"),
        track("move"),
        track("up"),
        drag("down"),
        drag("move"),
        drag("up"),
        swipe("down"),
        swipe("move"),
        swipe("up"),
        back_swipe("begin"),
        back_swipe("move"),
        back_swipe("end"),
        back_swipe("cancel"),
        Event::Pointer { id: 7, x: 1.5, y: 2.5 },
        Event::AltKey { id: 7, held: true },
        Event::SystemMenuClosed { id: 3, value: Some("copy".into()), early: Some("shown") },
        Event::SystemMenuClosed { id: 3, value: None, early: None },
    ];
    all.extend([Hold::Asked, Hold::Over].map(|h| Event::WindowClosed { root: None, hold: Some(h), is_quit: false }));
    all.extend([ClosingReason::Closed, ClosingReason::Quit, ClosingReason::Ended].map(|reason| Event::Closing { reason }));
    all.extend(
        [FailKind::NotFound, FailKind::Unreadable, FailKind::Unsupported, FailKind::Corrupt, FailKind::TooLarge]
            .map(|kind| Event::LoadFailed { id: 7, kind, detail: "why".into() }),
    );
    all.extend(
        [
            Launch::Activate,
            Launch::Restore { windows: vec!["a".into()] },
            Launch::Open { paths: vec!["/a".into()], is_in_new_window: false },
            Launch::Open { paths: vec![OsString::from_vec(b"/a\xff".to_vec())], is_in_new_window: false },
            Launch::Link { uri: "one:a".into() },
            Launch::Action { name: "new".into(), input: Some("a".into()) },
            Launch::Action { name: "new".into(), input: None },
        ]
        .map(|launch| Event::Launch { launch, ask: None, is_by_press: false }),
    );
    all.push(Event::Launch { launch: Launch::Open { paths: vec!["/a".into()], is_in_new_window: false }, ask: Some(3), is_by_press: false });
    all.push(Event::Launch { launch: Launch::Activate, ask: None, is_by_press: true });
    all
}

/// Not called: a word added to one of these does not compile until it stands here, and in
/// [`events`] above.
#[allow(dead_code)]
fn every_word(e: FieldEdit, h: Hold, r: ClosingReason, k: FailKind, l: Launch) {
    match e {
        FieldEdit::Undo | FieldEdit::Redo | FieldEdit::Cut | FieldEdit::Copy | FieldEdit::Paste | FieldEdit::SelectAll | FieldEdit::TaskList => {}
    }
    match h {
        Hold::Asked | Hold::Over => {}
    }
    match r {
        ClosingReason::Closed | ClosingReason::Quit | ClosingReason::Ended => {}
    }
    match k {
        FailKind::NotFound | FailKind::Unreadable | FailKind::Unsupported | FailKind::Corrupt | FailKind::TooLarge => {}
    }
    match l {
        Launch::Activate | Launch::Restore { .. } | Launch::Open { .. } | Launch::Link { .. } | Launch::Action { .. } => {}
    }
}
