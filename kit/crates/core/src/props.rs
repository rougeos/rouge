//! A node's props, decoded from the JSON object an interface sends. Each is defined by what it
//! means; `docs/protocol.md` lists them.

use std::sync::{Arc, LazyLock};

use serde::Deserialize;
use serde::de::value::MapDeserializer;

use crate::role::Role;
use crate::style::Style;

/// What a text input does with misspelled words (the `spelling` prop, D216): nothing, mark them,
/// or also correct a typing slip when the correction is near certain. Until the correcting rule
/// exists (T343), `Correct` marks exactly as `Check` does. Absent is `Off`; a secure input is
/// always `Off` ([`Props::effective_spelling`]).
#[derive(Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Spelling {
    #[default]
    Off,
    Check,
    Correct,
}

/// A part of a text input's text that the input selects before it first takes the focus (the
/// `initial_selection` prop, T639): a rename field showing "Book list.txt" with "Book list"
/// selected, so that typing replaces the name and keeps the extension. Ends are offsets into the
/// text in [`TextUnit`]s; [`Self::byte_range`] turns them into a byte range of the text the input
/// holds. On the wire it is `[start, end]` in UTF-16 code units, the unit of the JavaScript string
/// an app computes with (`lastIndexOf(".")`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InitialSelection {
    pub start: usize,
    pub end: usize,
    pub unit: TextUnit,
}

/// What is said where assistive technology is refused (`assistive_refusal`).
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct AssistiveRefusal {
    /// While the window or the shell surface has the keyboard.
    pub with_keyboard: String,
    /// While it has not: its keys go elsewhere.
    pub without: String,
}

/// What an [`InitialSelection`]'s offsets count.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextUnit {
    /// UTF-16 code units: JavaScript's string indexes, the wire's unit.
    Utf16,
    /// Bytes of UTF-8: a Rust `str`'s indexes (`str::rfind`), for the Rust interface.
    Byte,
}

/// Two byte offsets of `text` (an editor's anchor and focus) as a range in UTF-16 code units, its
/// ends in order: where a field's caret is, as the app counts and as [`InitialSelection`] takes it
/// back.
pub fn utf16_range(text: &str, a: usize, b: usize) -> (usize, usize) {
    let (lo, hi) = (a.min(b), a.max(b));
    let (mut start, mut end) = (0, 0);
    for (at, c) in text.char_indices().take_while(|&(at, _)| at < hi) {
        if at < lo {
            start += c.len_utf16();
        }
        end += c.len_utf16();
    }
    (start, end)
}

impl<'de> Deserialize<'de> for InitialSelection {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        // As JavaScript's numbers: a negative end (`lastIndexOf` finding nothing) is 0, by the
        // cast, and `Infinity`, which JSON writes as `null`, is the text's end.
        let [start, end] = <[Option<f64>; 2]>::deserialize(d)?;
        let offset = |n: Option<f64>| n.map_or(usize::MAX, |n| n as usize);
        Ok(Self { start: offset(start), end: offset(end), unit: TextUnit::Utf16 })
    }
}

impl InitialSelection {
    /// A range in UTF-16 code units, as the wire carries it.
    pub fn utf16(start: usize, end: usize) -> Self {
        Self { start, end, unit: TextUnit::Utf16 }
    }

    /// A range in bytes of a Rust string.
    pub fn bytes(range: std::ops::Range<usize>) -> Self {
        Self { start: range.start, end: range.end, unit: TextUnit::Byte }
    }

    /// The selection as a byte range of `text`: the ends in order, each clamped to the text, and
    /// snapped outward to whole graphemes (a start inside an emoji sequence or before a
    /// combining mark moves to the grapheme's start, an end to its end), so that typing replaces
    /// whole characters as a person sees them. An empty range stays empty, at the start of the
    /// grapheme it falls in.
    pub fn byte_range(&self, text: &str) -> (usize, usize) {
        use unicode_segmentation::UnicodeSegmentation;
        let (lo, hi) = (self.start.min(self.end), self.start.max(self.end));
        // The byte at `offset` units, rounding an offset inside a character down or up.
        let byte = |offset: usize, up: bool| -> usize {
            let mut at = 0;
            for (b, c) in text.char_indices() {
                let len = match self.unit {
                    TextUnit::Utf16 => c.len_utf16(),
                    TextUnit::Byte => c.len_utf8(),
                };
                if offset <= at {
                    return b;
                }
                if offset < at + len {
                    return if up { b + c.len_utf8() } else { b };
                }
                at += len;
            }
            text.len()
        };
        let down = |b: usize| text.grapheme_indices(true).map(|(i, _)| i).chain([text.len()]).take_while(|&i| i <= b).last().unwrap_or(0);
        let up = |b: usize| text.grapheme_indices(true).map(|(i, g)| i + g.len()).find(|&e| e >= b).unwrap_or(text.len());
        if lo == hi {
            let at = down(byte(lo, false));
            return (at, at);
        }
        (down(byte(lo, false)), up(byte(hi, true)))
    }
}

/// A light or dark appearance for a part of a window (the `appearance` prop).
#[derive(Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Appearance {
    Light,
    Dark,
}

/// A property a binding drives.
#[derive(Deserialize, Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[serde(rename_all = "lowercase")]
pub enum BindTarget {
    Opacity,
    /// Horizontal offset in points.
    X,
    /// Vertical offset in points.
    Y,
    Scale,
    /// Rotation in degrees.
    Rotate,
    /// Blur radius in points.
    Blur,
    /// Width in points: a layout size, laid out again in the frame (no view run).
    W,
    /// Height in points, as `W`.
    H,
    #[serde(other)]
    Unknown,
}

impl BindTarget {
    /// Every target, for a table keyed by (node, target) to remove a node's entries.
    pub const ALL: [BindTarget; 9] = [Self::Opacity, Self::X, Self::Y, Self::Scale, Self::Rotate, Self::Blur, Self::W, Self::H, Self::Unknown];
}

// A target added to the enum fails here until it is in `ALL`.
const _: fn(BindTarget) = |t| match t {
    BindTarget::Opacity | BindTarget::X | BindTarget::Y | BindTarget::Scale | BindTarget::Rotate | BindTarget::Blur | BindTarget::W | BindTarget::H | BindTarget::Unknown => {}
};

/// A text input that asks for a password (D248): its text stays in the backend, which tells the
/// interface what [`crate::protocol::Event::Password`] has and no more. Always a secure input of one
/// line, whatever else the element says.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
pub struct Password {
    /// The interface's number for it, by which another input repeats it.
    pub key: u64,
    /// The password this one has to be the same as.
    #[serde(default)]
    pub repeats: Option<u64>,
}

impl Password {
    /// The most bytes it takes: the most the accounts service reads of a password as typed.
    pub const MAX_BYTES: usize = 1024;
}

/// A binding from a named shared value (a scroll offset or a drag) to one property, evaluated
/// on the drawing thread every frame the source moves: no rebuild and no event to the interface.
#[derive(Deserialize, Clone, Debug, PartialEq)]
pub struct Bind {
    #[serde(rename = "p")]
    pub target: BindTarget,
    /// The shared value's name.
    pub src: String,
    /// Input range of the source.
    pub i: [f32; 2],
    /// Output range of the property.
    pub o: [f32; 2],
    /// Extrapolate beyond the ranges instead of clamping.
    #[serde(default)]
    pub extend: bool,
}

/// The axes a drag follows.
#[derive(Deserialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
#[serde(rename_all = "lowercase")]
pub enum Axis {
    X,
    Y,
    #[default]
    #[serde(other)]
    Both,
}

/// The element follows the pointer while pressed and springs back on release.
#[derive(Deserialize, Clone, Debug, PartialEq)]
pub struct Drag {
    #[serde(default)]
    pub axis: Axis,
    /// The shared value the drag publishes (its travel along the axis, x for both).
    #[serde(default)]
    pub value: Option<String>,
    /// The spring back to rest: duration, bounce.
    #[serde(default)]
    pub spring: Option<[f32; 2]>,
}

/// What an `icon` element draws: path data on a square grid of `v` units (SVG path syntax). The
/// outline `o` is stroked with round caps and joins at the element's stroke width; the filled
/// form `f`, when there is one, is filled (non-zero winding) and drawn instead when `filled`, and
/// always when the outline is empty: such a drawing is only filled. `faint` is filled under
/// either, in the same color at a fraction of its strength: the parts that are not lit (a
/// signal's missing bars).
#[derive(Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct Glyph {
    /// The grid's size, in units (24 for most sets).
    #[serde(default = "grid24")]
    pub v: u32,
    /// The outline: strokes.
    pub o: String,
    /// The filled twin: fill only.
    #[serde(default)]
    pub f: Option<String>,
    /// The parts drawn faint: fill only.
    #[serde(default)]
    pub faint: Option<String>,
}

impl Glyph {
    /// Whether the filled form is what is drawn, when the element's `filled` is `is_asked`.
    pub fn is_drawn_filled(&self, is_asked: bool) -> bool {
        self.f.is_some() && (is_asked || self.o.is_empty())
    }
}

fn grid24() -> u32 {
    24
}

/// Interaction states an element is painted in whatever the pointer and keyboard do, for
/// previews (the canvas) and snapshots. A shipping app does not set them. Two ways set them: the
/// `force` prop (a component inside a preview) and a review tool's `force` request
/// (kit_core::overrides); `Overrides::effective_style` joins both and `Style::forced` paints them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Forced {
    /// Painted as hovered (review requests only).
    pub hover: bool,
    /// Painted as pressed.
    pub press: bool,
    /// Painted as focused from the keyboard: the focus style and the focus ring.
    pub focus: bool,
}

/// A place in a list or scroll area to show: its start, its end, a template list's row by its
/// record's key, centred unless it is already in view (`{"row": "<key>"}`), or the same row
/// brought into view by the smallest move, none if it is already fully visible
/// (`{"visible": "<key>"}`: the keyboard moving a selection), or that row as the first in view
/// (`{"top": {"key": "<key>", "inset": 8}}`: a section's header), or so many points from its start
/// (`{"offset": 240}` or `{"offset": {"x": 0, "y": 240}}`, [`ScrollOffset`]: a document shown
/// where the person left it). `inset` is how far below the
/// list's edge the row's top lands, in points; without one it lands clear of the list's whole
/// `scroll-fade` there. `"start"` and `"end"` on the wire.
#[derive(Deserialize, serde::Serialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum ScrollPlace {
    Start,
    End,
    Row(String),
    Visible(String),
    Offset(ScrollOffset),
    Top { key: String, inset: Option<f32> },
    /// A multi-line input only, when it is built (`{"line": {"at": 120, "into": 0.5}}`): the line of
    /// its text that holds offset `at`, in UTF-16 code units as a selection's, `into` of the line's
    /// height above the top edge (negative: that much room above it). Said in the text, so that it
    /// holds at another width or text size. An offset past the text is its end.
    Line { at: usize, into: f32 },
}

/// How many points from its start a scroll area shows.
#[derive(Deserialize, serde::Serialize, Clone, Copy, Debug, PartialEq)]
#[serde(untagged)]
pub enum ScrollOffset {
    /// Along the way it scrolls: down, or sideways for one that scrolls sideways only. One that
    /// scrolls both ways stays where it is sideways.
    Along(f32),
    /// Both ways, as the `scroll` event tells it. A way it does not scroll is left out.
    Both { x: f32, y: f32 },
}

/// When an element is shown, against the row (the nearest `group`) around it: a control a row
/// reveals, as a sidebar row's disclosure chevron. `hover`: hidden at rest, shown while the
/// pointer is over the row, or while the row is the selected one of a list that has focus from
/// the keyboard. `rest`: the other way round (what the revealed control takes the place of).
/// It changes only opacity: the element keeps its place and still takes presses.
#[derive(Deserialize, serde::Serialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Reveal {
    Hover,
    Rest,
}

/// What the app says of one of its windows (the `window` prop of a `window` node).
#[derive(Deserialize, Clone, PartialEq)]
#[serde(default)]
pub struct WindowProps {
    /// The app's own name for it, the same after a restart. None in an app with one window.
    pub id: Option<String>,
    /// What a person reads and hears it called: where the desktop lists windows, in the platform's
    /// title bar, by a screen reader. None: the app's name.
    pub title: Option<String>,
    /// It shows its loading state (`isLoading`): its first present waits a little more for its
    /// content while it does (docs/proposals/first-content.md).
    pub loading: bool,
    /// The person may close it.
    pub closable: bool,
    /// The person may minimize it.
    pub minimizable: bool,
    /// The size it is first shown at (`initialSize`), its width and height in points; over
    /// `content_size`. What counts is what it says when it is shown.
    pub first_size: Option<(f32, f32)>,
    /// The size the app gives it (`size`): at its first showing, over `first_size`, and whenever
    /// the value changes.
    pub size: Option<(f32, f32)>,
    /// `size` with `height: "content"`: the width, the height being that of its `<WindowFit>`.
    pub size_content: Option<f32>,
    /// Changes of the size of an open window take the standard resize motion.
    pub should_animate_resize: bool,
    /// The size its content has, for its first size (`initialContentSize`;
    /// docs/proposals/window-content-size.md).
    pub content_size: Option<crate::backend::ContentSize>,
    /// The smallest it may be made (`minSize`), in points. None: the one the app declares
    /// ([`crate::backend::window_min_size`]).
    pub min_size: Option<(f32, f32)>,
    /// The interface runs in development: a `content_size` that comes too late to be used, or one
    /// used while the window's layout was still changing, is said in the app's log.
    pub tells_late_size: bool,
    /// The handle of the window that this one belongs to, one of another program
    /// (`wayland:...`), as it came. None: it belongs to none.
    pub parent: Option<String>,
    /// Whether it holds that window while it is open. Without one, nothing.
    pub modal: bool,
    /// The desktop keeps its place for when it is opened again (`isRestorable`), by its `id`. One with a
    /// `parent` has none.
    pub restorable: bool,
    /// It stays out of captures as a whole (`isHiddenFromCaptures`).
    pub hidden_from_captures: bool,
}

/// Without the handle: whoever has it can hold that window, so it is in no log.
impl std::fmt::Debug for WindowProps {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let WindowProps { id, title, loading, closable, minimizable, first_size, size, size_content, should_animate_resize, content_size, min_size, tells_late_size, parent, modal, restorable, hidden_from_captures } = self;
        f.debug_struct("WindowProps")
            .field("id", id)
            .field("title", title)
            .field("loading", loading)
            .field("closable", closable)
            .field("minimizable", minimizable)
            .field("first_size", first_size)
            .field("size", size)
            .field("size_content", size_content)
            .field("should_animate_resize", should_animate_resize)
            .field("content_size", content_size)
            .field("min_size", min_size)
            .field("tells_late_size", tells_late_size)
            .field("has_parent", &parent.is_some())
            .field("modal", modal)
            .field("restorable", restorable)
            .field("hidden_from_captures", hidden_from_captures)
            .finish()
    }
}

impl Default for WindowProps {
    fn default() -> WindowProps {
        WindowProps {
            id: None,
            title: None,
            loading: false,
            closable: true,
            minimizable: true,
            first_size: None,
            size: None,
            size_content: None,
            should_animate_resize: false,
            content_size: None,
            min_size: None,
            tells_late_size: false,
            parent: None,
            modal: false,
            restorable: true,
            hidden_from_captures: false,
        }
    }
}

/// PROTOTYPE (T973): which ways a sideways stroke over an element is told to it.
#[derive(Deserialize, serde::Serialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum BackSwipe {
    Back,
    Forward,
    Both,
}

/// How a trackpad gesture moves a scroll area that scrolls both ways.
#[derive(Deserialize, serde::Serialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Panning {
    /// Along the gesture's dominant axis only, as lists, tables and text want: the default.
    #[default]
    Locked,
    /// Along both axes at once, following the fingers in any direction (a canvas, a map, a
    /// large image): each axis glides on from its own speed and stretches at its own edges.
    Free,
}

/// The order a column header sorts its table in.
#[derive(Deserialize, serde::Serialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum SortDirection {
    Ascending,
    Descending,
}

/// What a node offers to a drag: one thing, in each form it has.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct Offer {
    /// Absolute paths.
    pub files: Vec<String>,
    pub text: Option<String>,
}

/// A form of a drag that a node takes.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Taken {
    Files,
    Text,
}

/// Makes the two types a node's props are kept in, and the one they are read as: what is sent is one
/// flat object, whatever is kept where.
macro_rules! kept_apart {
    ($(#[$of_props:meta])* pub struct Props { $($(#[$a:meta])* pub $f:ident: $t:ty,)* }
     $(#[$of_rare:meta])* pub struct Rare { $($(#[$b:meta])* pub $g:ident: $u:ty,)* }) => {
        $(#[$of_props])*
        #[derive(Clone, Debug, Default, PartialEq)]
        pub struct Props {
            $($(#[$a])* pub $f: $t,)*
            /// The props few elements have, when this one has any: read as if they were here.
            pub rare: Option<Arc<Rare>>,
        }

        $(#[$of_rare])*
        #[derive(Clone, Debug, Default, PartialEq)]
        pub struct Rare { $($(#[$b])* pub $g: $u,)* }

        impl<'de> Deserialize<'de> for Props {
            fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
                #[derive(Deserialize, Default)]
                #[serde(default)]
                struct Sent { $($f: $t,)* $($g: $u,)* }
                let Sent { $($f,)* $($g,)* } = Sent::deserialize(d)?;
                let rare = Rare { $($g,)* };
                let rare = (rare != *NONE_RARE).then(|| Arc::new(rare));
                Ok(Props { $($f,)* rare })
            }
        }
    };
}

/// What an element with none of the rare props reads.
static NONE_RARE: LazyLock<Rare> = LazyLock::new(Rare::default);

kept_apart! {
/// An element's props. Every element in every open app holds one of these, and so does each row a
/// list keeps, so it is small (T566): what few elements have is in [`Rare`], and a style or a
/// drawing is one for all the rows of a list. A new prop goes in `Rare`, unless most elements have
/// it or it is a flag; the test `an_element_stays_small` holds the size.
pub struct Props {
    /// Compiled classes.
    pub tw: Option<Arc<Style>>,
    /// Inline style, the same shape; merged after `tw`.
    pub style: Option<Arc<Style>>,
    /// The stable id for agents, tests and accessibility (React's `testID`).
    pub id: Option<String>,
    pub role: Option<Role>,
    /// The accessible name.
    pub label: Option<String>,
    pub checked: Option<bool>,
    /// Neither on nor off (a checkbox for some of a group); `checked` is then true for styles.
    pub mixed: bool,
    pub disabled: bool,
    /// A popup or a region this element controls is open (ARIA's `expanded`, three-valued as
    /// ARIA's is): absent when the element does not expand (a leaf), false when collapsed.
    pub expanded: Option<bool>,
    pub selected: bool,
    /// The item keyboard or pointer tracking is on, in a menu or a list.
    pub highlighted: bool,
    /// The element's value is not valid.
    pub invalid: bool,
    /// How a column header sorts its table (ARIA's `sort`): absent when the table is not sorted
    /// by this column.
    pub sort: Option<SortDirection>,
    /// Several of the options or rows inside may be selected at once (a list or a table).
    pub multiselectable: bool,
    /// The element and everything inside it is left out of what assistive technology and agents
    /// are told (ARIA's `hidden`): decoration, or a second copy of what another element says. It
    /// still draws and takes input.
    pub assistive_hidden: bool,
    /// A press selects the node and does nothing else (a list's row). It is then reported as
    /// selected or not selected, and assistive technology is offered the press only while it is not:
    /// the platforms ask to take a node out of the selection by pressing it.
    pub press_selects: bool,
    /// A template list that follows its end, as a conversation or a log does: it opens at its
    /// end (unless `scroll_start` says otherwise), and while it is at its end, records added
    /// there are drawn in view in their first frame; scrolled away from the end, it stays where
    /// it is.
    pub follow_end: bool,
    /// Draw this element and everything in it as in a window that is not the active one
    /// (`inactive:` styles apply): a preview of an inactive window, or a window frame drawn so.
    pub inactive: bool,
    /// Draw this element and everything in it in this appearance, whatever the window's: its
    /// styles, the colours that follow the appearance and the `dark:` variants resolve as in it,
    /// overlays opened from inside included; the innermost element that says wins
    /// ([`crate::style::Env::within`]). Content on a surface that is black in both appearances
    /// (the desktop's column on black), or a light island in a dark window.
    pub appearance: Option<Appearance>,
    pub focusable: Option<bool>,
    /// Shown only with the row around it hovered or keyboard-focused, or only without ([`Reveal`]).
    pub reveal: Option<Reveal>,
    /// Event listeners present, as [`crate::protocol::listen`] bits.
    pub ev: u32,
    /// A text node's text.
    pub text: Option<String>,
    /// A password field.
    pub secure: bool,
    /// The password field draws its letters in the place of dots, and keeps all else that a secure
    /// field has. Only of an input that asks for a `password`.
    pub revealed: bool,
    pub multiline: bool,
    /// A multi-line field whose text is a document (document.rs, T791): its first line is drawn as
    /// the title, `value` carries its lists as marks, and typing a mark starts one.
    pub document: bool,
    /// A multi-line field where Return submits and Shift+Return or Option+Return starts a new
    /// line (a message's compose field), instead of Return starting a line.
    pub return_submits: bool,
    /// A multi-line field where Tab types a tab and Control+Tab moves the focus on (Shift+Control+Tab
    /// or Shift+Tab back), as in a document. Nothing in a one-line or a secure field.
    pub inserts_tab: bool,
    /// What the input does with misspelled words, as asked. Read through
    /// [`Props::effective_spelling`], which keeps a secure input out whatever it is given.
    pub spelling: Spelling,
    /// The element takes the keyboard focus as it appears (a field, or a focusable element such as
    /// a list): the first such element a batch creates, when nothing in the window has the focus
    /// (one the batch deletes does not count) and the batch moves none, never inside an
    /// `ignores_autofocus` element.
    pub autofocus: bool,
    /// An element inside this one, at any depth, that asks for the focus at start
    /// (`autofocus`) does not take it as it appears (a preview: the canvas's stage). Nothing
    /// else changes: a press, Tab, a focus the app asks for and a dialog's own focus as it opens
    /// work as everywhere.
    pub ignores_autofocus: bool,
    /// Animate changes of position and size.
    pub layout: bool,
    /// Tell the client this node's laid-out size ([`crate::protocol::Event::Size`]).
    pub follows_size: bool,
    /// A scroll area that scrolls horizontally; with `vertical` too, both ways.
    pub horizontal: bool,
    /// With `horizontal`, a scroll area that scrolls both ways (alone, vertical is the default).
    pub vertical: bool,
    /// How a trackpad gesture moves a scroll area that scrolls both ways ([`Panning`]).
    pub panning: Panning,
    /// Draw no scroll bar on this scroll area or list (`scrollBar={false}`); every scrolling
    /// element draws one by default ([`crate::theme::scroll_bar`]).
    pub no_scroll_bar: bool,
    /// A scroll area that shows its ends by strips this many points high, as a long menu does: it
    /// does not bounce or pass a scroll on, what lies under a strip at an end with more is not
    /// drawn, a row brought into view stops clear of the strips, and the points hidden at each end
    /// are published as the shared values `<scroll_value>.above` and `.below`.
    pub end_strips: Option<f32>,
    /// Drawn, and passed through by the pointer, the keyboard and assistive tools.
    pub inert: bool,
    /// Publish the drawn rectangle for [`crate::protocol::Request::Rect`].
    pub measure: bool,
    /// What an `icon` element draws.
    pub glyph: Option<Arc<Glyph>>,
    /// The width of an icon's outline strokes, in grid units (Lucide's own is 2).
    pub stroke: Option<f32>,
    /// Draw the icon's filled form, when it has one.
    pub filled: bool,
    /// Arrow keys move focus among the focusable elements inside; Tab enters at the selected one.
    pub focus_group: bool,
    /// In a focus group, moving focus also presses the element focused (selection follows focus).
    pub focus_follows: bool,
    /// The window's default action: Return presses it unless the focused control uses Return.
    pub default_action: bool,
    /// The window's cancel action: Escape presses it unless something inside (a field, a popup)
    /// uses Escape first.
    pub cancel_action: bool,
    /// Assistive technology is told that this element has the focus, wherever the keyboard's is: a
    /// submenu's highlighted row, whose keys come through the menu it opened from.
    pub reader_focus: bool,
    /// Pressing and dragging this element moves the window, as a title bar does; the controls and
    /// fields inside it keep their presses, and a double press does what the platform does on a
    /// title bar.
    pub moves_window: bool,
    /// An element that listens for `track` takes the press of what is in it once the pointer has
    /// travelled along this axis (`x` or `y`): a sweep that begins on a list's row. What drags out
    /// by itself (`offer`) keeps its press.
    pub claims_drag: Option<Axis>,
    /// In a shell surface whose pointer is by regions (`shell::Pointer::Regions`): this
    /// element's box takes presses and hovering; elsewhere they go through to what is under the
    /// surface. Elsewhere it does nothing (T555).
    pub takes_pointer: bool,
    /// A panel beside the work (Quick Look): a press on it stops at it and leaves the keyboard
    /// focus where it is, also a press on a control in it that takes no focus.
    pub floating_panel: bool,
    /// A press on it destroys something (a delete's button): the press that brings its window
    /// forward does nothing to it (D213).
    pub is_destructive: bool,
    /// This element's background is the material of its window or shell surface: where the platform
    /// blurs what is behind it (our compositor), it is asked to do so behind this element's
    /// rectangle, cut to the window's corners or, in a shell surface, to the element's own, and
    /// `translucent:` styles apply. Elsewhere it does nothing.
    pub is_window_material: bool,
    /// This element is the window's content, inside its bar and insets: the size the window is to
    /// be first shown at (`Batch::content_size`) is this element's. Of one inside another, the
    /// inner counts; none marked: the whole window.
    pub is_window_content: bool,
    /// A `<WindowFit>`: the window's height is worked out from this element's, when the app says
    /// that it follows the content.
    pub is_window_fit: bool,
    /// The room a `<WindowFit>` is given: what the window draws around it is not in it.
    pub is_window_fit_room: bool,
}

/// The props that few elements have (under 1 in 100, over our apps and the canvas): apart, so that
/// the others pay one empty pointer for them. Read through [`Props`] (`props.overlay`), changed
/// through [`Props::rare_mut`].
pub struct Rare {
    /// The accessible description: a longer text that assistive technology offers after the name.
    pub description: Option<String>,
    /// Nothing inside is pressed or given the focus by assistive technology: what it asks leaves all
    /// as it is, and this is said. For what only a key or a pointer may answer. The `actions` inside
    /// are not offered. A link in a text is not covered. Given as the node is made: what is in it
    /// already does not hear of it.
    pub assistive_refusal: Option<AssistiveRefusal>,
    /// What assistive technology can do with the node beside pressing it, by name, in the order of
    /// the interface's list ([`crate::protocol::Event::Action`] carries the place in it). Neither
    /// the pointer nor a key reaches them. None while the node is disabled. An action that is not to
    /// be had now has no name (`null`) and is not offered; it keeps its place.
    pub actions: Vec<Option<String>>,
    /// Where a list, a scroll area or a multi-line input shows from when it is built, applied
    /// before its first frame is drawn (a thread opening at its end, a table showing the row the
    /// user came back to, a document where it was left). Read when the node is created; later, the
    /// `show` op moves it.
    pub scroll_start: Option<ScrollPlace>,
    pub value: Option<String>,
    pub placeholder: Option<String>,
    /// A part of the text the input selects before it first takes the focus ([`InitialSelection`],
    /// T639). Spent at that first focus, however it comes: focus by code, Tab or `autofocus`
    /// shows it; a click places its own caret.
    pub initial_selection: Option<InitialSelection>,
    /// The input asks for a password, whose text the interface is never told ([`Password`]).
    pub password: Option<Password>,
    /// A text that draws the recovery key of this number, which the interface does not have
    /// ([`crate::recovery_keys`]).
    pub recovery_key: Option<u32>,
    /// The spring for this node's layout and paint changes: duration, bounce.
    pub spring: Option<[f32; 2]>,
    /// Shared-element transition id: an element leaving and one arriving with the same id
    /// morph into each other.
    pub matched: Option<String>,
    /// Number of rows.
    pub count: Option<usize>,
    /// Row height in points.
    pub estimate: Option<f32>,
    /// A template list's items lie side by side, each this wide, as many to a line as fit
    /// ([`crate::bindings::columns`]); `estimate` is then a line's height.
    pub item_width: Option<f32>,
    /// The item, by its record's key, that stays where it is when the lines come to hold another
    /// number of items, while it is in view.
    pub kept_key: Option<String>,
    /// A row's index, on a child of a virtual list.
    pub index: Option<usize>,
    /// A scroll area that zooms and pans what is in it ([`crate::zoom_view`]).
    pub zoomable: Option<crate::zoom_view::Zoomable>,
    /// Publish this scroll area's vertical offset as a shared value of this name.
    pub scroll_value: Option<String>,
    pub bind: Option<Vec<Bind>>,
    pub drag: Option<Drag>,
    /// The user drags this node: how it is held and where it may go ([`crate::drag`]).
    pub draggable: Option<crate::drag::Draggable>,
    /// What a drag that begins on this node carries out of its window.
    pub offer: Option<Offer>,
    /// What this node takes of a drag from outside its window, told by [`crate::protocol::Event::Drop`].
    pub takes: Vec<Taken>,
    /// A press on this node drags the `draggable` node of this id (itself, when it has no handle
    /// of its own).
    pub handle_of: Option<crate::NodeId>,
    /// PROTOTYPE (T973): tell the client of a sideways stroke over this node that nothing under
    /// the pointer can scroll ([`crate::protocol::Event::BackSwipe`]).
    pub back_swipe: Option<BackSwipe>,
    /// A surface's source: the name its producer presents frames under ([`crate::surface`]).
    pub source: Option<String>,
    /// A terminal's text size in points (docs/terminal.md, "Text size"); without it, the control's own.
    pub text_size: Option<f32>,
    /// A scene element's built-in scene, by name (`dust`).
    pub scene: Option<String>,
    /// A scene element's numbers, by name; a scene documents the ones it reads and their
    /// defaults, and ignores the others.
    pub params: Option<std::collections::BTreeMap<String, f32>>,
    /// A scene element's shape: the id of another element whose shape the scene takes (the
    /// clock it draws around; docs/scenes.md).
    pub shape: Option<String>,
    /// A shell surface's place on the display ([`crate::shell::ShellSurface`]).
    pub shell: Option<crate::shell::ShellSurface>,
    /// What a `window` node says of its window ([`WindowProps`]).
    pub window: Option<Box<WindowProps>>,
    /// An image element's picture: where from, how it fits, where it sits ([`crate::image`]).
    pub image: Option<crate::image::Image>,
    /// A run's name for its place in a message (a paragraph's arrangement names it;
    /// [`crate::paragraph`]).
    pub slot: Option<String>,
    /// Keys this element handles while it or a descendant has focus: names as in the `key` event
    /// (`ArrowUp`, `Escape`, `Enter`, ` ` for Space, a character). Each sends `keydown` and does
    /// nothing else. A name claims the key without the shortcut modifier (Command on macOS,
    /// Control elsewhere), Shift or Alt held or not; with it, the key is claimed only when named
    /// so (`Mod+a`), and on macOS Control is `Ctrl+`. Every other chord goes on to the window, as
    /// a focused text field passes them on ([`claims_key`]).
    pub keys: Option<Vec<String>>,
    /// The kind of popup this element opens (`menu`, `listbox`, `dialog`), for assistive
    /// technology; with `expanded`, whether it is open.
    pub popup: Option<String>,
    /// The key of the element inside that is the active one while this one has the focus (a menu's
    /// highlighted row), for assistive technology: ARIA's `activedescendant`.
    pub active_descendant: Option<String>,
    /// Interaction states painted regardless of input (`press`, `focus`), for previews.
    pub force: Option<Vec<String>>,
    /// The shortest time, in seconds, the element is drawn pressed.
    pub press_hold: Option<f32>,
    /// Drawn in the window's overlay layer, placed against an anchor (`crate::overlay`).
    pub overlay: Option<crate::overlay::Overlay>,
    /// A range control's value, for assistive technology (a slider's, a progress bar's).
    pub range: Option<RangeValue>,
    /// The window's own controls go here ([`WindowControls`]).
    pub window_controls: Option<WindowControls>,
    /// This element takes room only while the window has controls of its own over its content, so
    /// that where it has none (full screen, the platform's title bar) an app sees its window's
    /// title centered. The components' `WindowTitleRow` says it for the room that balances the
    /// controls; an app does not.
    pub needs_window_controls: bool,
    /// The window's corners are this round, in points, where the platform rounds and shades the
    /// window for the app (a window opened without its title bar). Elsewhere it does nothing.
    pub window_radius: Option<f32>,
    /// In the shell surface that is the desktop's dock: the compositor draws a minimized window's
    /// small picture over this element ([`WindowPicture`]). Elsewhere it does nothing (T2393).
    pub window_picture: Option<WindowPicture>,
}
}

impl std::ops::Deref for Props {
    type Target = Rare;

    fn deref(&self) -> &Rare {
        match &self.rare {
            Some(rare) => rare,
            None => &NONE_RARE,
        }
    }
}

/// Where the window's own controls (macOS's three buttons) go, in a window opened without its
/// title bar: the first one's start edge and their vertical center, in window points from the
/// window's top and start edge. The element holding them is as wide as they are, and takes no
/// room when the window has none over its content (a title bar of the platform's, full screen,
/// a platform where the request changes nothing).
#[derive(Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct WindowControls {
    pub start: f32,
    pub center: f32,
}

/// Whose small picture the compositor draws over the element, cut to its corners.
#[derive(Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct WindowPicture {
    /// The compositor's number for the window.
    pub window: u64,
    /// Where what the surface draws stays in front of the picture, from the element's corner: x, y,
    /// width, height and the radius of its corners, in points.
    #[serde(default)]
    pub front: Option<[f32; 5]>,
    /// How strong the black over the picture is, 0 to 1.
    #[serde(default)]
    pub shade: f32,
}

/// A range control's value and bounds: `v` between `min` and `max`, moved `step` at a time, and the
/// words assistive technology says in place of the number.
#[derive(Deserialize, Clone, Debug, PartialEq)]
pub struct RangeValue {
    pub v: f64,
    pub min: f64,
    pub max: f64,
    #[serde(default)]
    pub step: Option<f64>,
    #[serde(default)]
    pub text: Option<String>,
}

impl Props {
    /// Decodes props, all of them or none ([`crate::unread`] keeps those that can be read). Read
    /// from the map in place: copying it first was a whole copy of every node's props per
    /// create and patch (T075).
    pub fn decode(raw: &serde_json::Map<String, serde_json::Value>) -> Result<Props, String> {
        Props::deserialize(raw).map_err(|e| format!("bad props: {e}"))
    }

    /// The names of the props that are shared, not copied: a patch that changes none of them has
    /// them from the element as it was ([`Props::decode_again`]).
    pub const SHARED: [&str; 3] = ["tw", "style", "glyph"];

    /// Decodes the props of an element that was `was`, after a patch: `is_changed` says which of
    /// [`Props::SHARED`] it names. The others are not read again: a class list is most of what an
    /// element is sent, and most patches change a text or a flag beside it.
    pub fn decode_again(raw: &serde_json::Map<String, serde_json::Value>, was: &Props, is_changed: [bool; 3]) -> Result<Props, String> {
        let is_read = |key: &str| Self::SHARED.iter().zip(is_changed).all(|(shared, is_changed)| is_changed || key != *shared);
        let read = raw.iter().filter(|(key, _)| is_read(key)).map(|(key, value)| (key.as_str(), value));
        let mut props = Props::deserialize(MapDeserializer::<_, serde_json::Error>::new(read)).map_err(|e| format!("bad props: {e}"))?;
        let [tw, style, glyph] = is_changed;
        if !tw {
            props.tw = was.tw.clone();
        }
        if !style {
            props.style = was.style.clone();
        }
        if !glyph {
            props.glyph = was.glyph.clone();
        }
        Ok(props)
    }

    /// The rare props, to change one: this element's own from then on, if a list's rows shared them.
    pub fn rare_mut(&mut self) -> &mut Rare {
        Arc::make_mut(self.rare.get_or_insert_default())
    }

    pub fn listens(&self, bit: u32) -> bool {
        self.ev & bit != 0
    }

    /// Whether the element takes the keyboard's focus, where its props say so: what `focusable`
    /// says, or yes for one that is pressed (the window controls and a field's clear button say
    /// `focusable: false`). `None` leaves it to the element's kind ([`crate::tree::Node::takes_focus`]).
    pub fn focusable(&self) -> Option<bool> {
        self.focusable.or(self.listens(crate::protocol::listen::PRESS).then_some(true))
    }

    /// What a text input does with spelling: what it asked for, and never anything in a secure
    /// input, so a password is never handed to a spell checker (T317, D216).
    pub fn effective_spelling(&self) -> Spelling {
        if self.secure { Spelling::Off } else { self.spelling }
    }

    /// The component states that select a style's state parts.
    pub fn states(&self) -> crate::style::States {
        crate::style::States {
            open: self.expanded == Some(true),
            checked: self.checked == Some(true),
            selected: self.selected,
            highlighted: self.highlighted,
            invalid: self.invalid,
            disabled: self.disabled,
        }
    }

    /// The interaction states painted regardless of input.
    pub fn forced(&self) -> Forced {
        let has = |s: &str| self.force.as_ref().is_some_and(|f| f.iter().any(|x| x == s));
        Forced { hover: false, press: has("press"), focus: has("focus") }
    }

    /// Whether a style here has lengths relative to the window.
    pub fn uses_window(&self) -> bool {
        self.tw.as_ref().is_some_and(|s| s.uses_window()) || self.style.as_ref().is_some_and(|s| s.uses_window())
    }
}

/// Whether a press is one of the strokes that `list` names in the published commands `doc` of a window
/// (docs/commands.md, "Keys and focus"). An element that takes every key (a web page's surface) leaves the
/// `kept` ones to the window, and the `silent` ones while its page does not answer; each lists only what can
/// run. The other arguments are the `key` event's.
pub fn is_listed_stroke(doc: &serde_json::Value, list: &str, key: &str, cmd: bool, ctrl: bool, alt: bool, shift: bool) -> bool {
    let is_mac = doc["platform"] == "mac";
    let typed = if key.chars().count() == 1 { key.to_lowercase() } else { key.to_string() };
    doc[list].as_array().into_iter().flatten().any(|stroke| {
        let has = |m: &str| stroke["modifiers"].as_array().is_some_and(|all| all.iter().any(|x| x == m));
        // As `matches` in @rouge-kit/commands (stroke.ts).
        let is_held = if is_mac {
            cmd == (has("mod") || has("meta")) && ctrl == has("ctrl")
        } else {
            !has("meta") && (cmd || ctrl) == (has("mod") || has("ctrl"))
        };
        let is_key = stroke["keys"].as_array().is_some_and(|all| all.iter().enumerate().any(|(at, x)| {
            let is_own = x.as_str() == Some(typed.as_str());
            // The first is the stroke's own; another is what a US layout types for it with Shift.
            if at > 0 {
                return is_own && has("shift") && shift;
            }
            let needs_no_shift = !has("shift") && typed.chars().count() == 1 && !typed.chars().all(|c| c.is_ascii_lowercase());
            is_own && (shift == has("shift") || needs_no_shift)
        }));
        is_held && alt == has("alt") && is_key
    })
}

/// Whether an element's `keys` claim a key event: `key` as the `key` event names it, `cmd` the
/// shortcut modifier (Command on macOS, Control elsewhere), `ctrl` the Control key, `typed`
/// whether it is a printable character typed without either (`*` claims those). A focused list
/// claims its arrows and keeps Shift and Alt with them; Command-Up, which it does not name, goes
/// on to the window's commands (kit/docs/commands.md, "Keys and focus").
pub fn claims_key(keys: &[String], key: &str, cmd: bool, ctrl: bool, typed: bool) -> bool {
    let name = if cmd {
        format!("Mod+{key}")
    } else if ctrl {
        format!("Ctrl+{key}")
    } else {
        key.to_string()
    };
    keys.iter().any(|x| *x == name || (x == "*" && typed && !cmd && !ctrl))
}

#[cfg(test)]
mod listed_stroke_tests {
    use super::is_listed_stroke;
    use serde_json::json;

    #[test]
    fn the_published_strokes_are_matched_as_the_commands_match_them() {
        let other = json!({"platform": "other", "kept": [{"keys": ["q"], "modifiers": ["mod"]}]});
        assert!(is_listed_stroke(&other, "kept", "q", true, true, false, false));
        assert!(is_listed_stroke(&other, "kept", "Q", true, false, false, false));
        assert!(!is_listed_stroke(&other, "kept", "q", false, false, false, false), "a letter typed");
        assert!(!is_listed_stroke(&other, "kept", "q", true, true, false, true), "with Shift it is another chord");
        assert!(!is_listed_stroke(&other, "kept", "q", true, true, true, false), "with Alt it is another chord");
        assert!(!is_listed_stroke(&other, "kept", "w", true, true, false, false), "another key");
        let mac = json!({"platform": "mac", "kept": [{"keys": ["q"], "modifiers": ["mod"]}]});
        assert!(is_listed_stroke(&mac, "kept", "q", true, false, false, false));
        assert!(!is_listed_stroke(&mac, "kept", "q", false, true, false, false), "Control is the page's there");
        let shifted = json!({"platform": "other", "kept": [{"keys": ["/", "?"], "modifiers": ["shift", "mod"]}]});
        assert!(is_listed_stroke(&shifted, "kept", "?", true, true, false, true));
        assert!(!is_listed_stroke(&shifted, "kept", "?", true, true, false, false));
        assert!(!is_listed_stroke(&json!({"platform": "other"}), "kept", "q", true, true, false, false), "no Quit that can run");
        assert!(!is_listed_stroke(&serde_json::Value::Null, "kept", "q", true, true, false, false), "no commands at all");
    }
}
