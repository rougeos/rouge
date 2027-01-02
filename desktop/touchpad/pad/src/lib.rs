//! What the fingers on a touchpad make: the pointer, scrolls both ways at
//! once, pinch, swipe and hold (D222, T3196;
//! ../../compositor/docs/proposals/touchpad.md, section 6).
//!
//! It is plain arithmetic: no device, no file and no clock of its own. It is
//! given whole frames with their times, ticks of the caller's clock and a few
//! facts, so a recorded trace gives the same events everywhere, to the bit.
//! Only `+ - * /` and square roots are used on a measure: other functions of
//! the C library round differently from one machine to the next.
//!
//! Clean room (../README.md): every rule and value is ours or from public
//! documentation, and each says which it is where it stands. All is judged in
//! millimeters and seconds, so that no value leans on a pad's size or rate. A
//! frame goes through: when it was (`clock`), which contacts count and the fingers followed (`contacts`), what
//! they are doing (`pad`), and for one finger the pointer's curve (`pointer`).

mod clock;
mod contacts;
mod pad;
mod pointer;
mod vector;

pub use pad::Pad;
pub use rouge_touchpad_trace::{Button, Contact, Frame, Header, Tool};

/// What a pad is. One `Pad` reads one device, and shares nothing with another.
#[derive(Clone, Debug, PartialEq)]
pub struct Description {
    /// A trace's header, which a reader of a device fills the same way: its
    /// axes, slots, properties and buttons, and in `msc` whether it has a
    /// clock of its own.
    pub header: Header,
    /// Whether it is the computer's own: typing and the lid concern only
    /// those (T3197).
    pub is_built_in: bool,
}

/// What a person has set.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Settings {
    pub tap_to_click: bool,
    pub tap_and_drag: bool,
    pub natural_scrolling: bool,
    pub disable_while_typing: bool,
    /// How a pad that is one button is told a secondary click from a primary.
    pub secondary_click: SecondaryClick,
    /// The pointer's speed, from -1 to 1, 0 the middle.
    pub speed: f64,
}

impl Default for Settings {
    /// The session's start values (../../compositor/src/touchpad.rs), and
    /// natural scrolling on.
    fn default() -> Settings {
        Settings { tap_to_click: true, tap_and_drag: false, natural_scrolling: true, disable_while_typing: true, secondary_click: SecondaryClick::TwoFingers, speed: 0.0 }
    }
}

/// A pad with real left and right buttons passes those as they are, whatever
/// is set here.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SecondaryClick {
    /// A press with two fingers is secondary, with three the middle button.
    #[default]
    TwoFingers,
    /// A press in that bottom corner, by any number of fingers.
    BottomRight,
    BottomLeft,
}

/// What is known from outside the pad.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Fact {
    /// A key of the computer's own keyboard was pressed. `is_typing`: one
    /// that writes or edits text, with no Ctrl, Alt or Super held. It is
    /// false for those keys themselves, Shift and the rest of a shortcut,
    /// which leave the pad to be used beside them.
    Key { is_typing: bool },
    /// The lid closed (true) or opened.
    Lid(bool),
    /// A glide that the caller makes from the last scroll began (true) or
    /// ended by itself. A touch that stops one is no tap.
    Glide(bool),
    Settings(Settings),
}

/// Something the fingers did, and when, in microseconds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Event {
    /// When the frame that made it came (or when a hold was due), on the
    /// caller's clock: never decreasing, and never later than the frame or
    /// tick that made it. The one for apps and for a glide's start.
    pub t: u64,
    /// When the fingers were there, evenly spaced, for speed alone (the
    /// pointer's curve, a scroll's factor, a glide's launch): frames that come
    /// in bunches do not bunch here. Only the difference of two of them means
    /// anything; it is on no clock.
    pub even: u64,
    pub what: What,
}

/// Places and travel are (to the right, down), as on the pad and the screen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum What {
    /// The first contact after none: a glide stops.
    Touched,
    /// The pointer moves: by so many points of the screen, and the fingers by
    /// so many millimeters.
    Motion { points: [f64; 2], raw_mm: [f64; 2] },
    Button { which: Button, is_down: bool },
    /// A finger scroll, in millimeters of the fingers' travel, turned about
    /// already if scrolling is natural: positive is right and down the page.
    Scroll { mm: [f64; 2] },
    /// The scroll is over. A glide may start only if `is_cancelled` is false:
    /// a finger lifted. It is true when a finger was added to them, or the
    /// pad was left (`end`).
    ScrollLifted { is_cancelled: bool },
    Hold(Hold),
    Pinch(Pinch),
    Swipe(Swipe),
}

/// Fingers that rest.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hold {
    Begin { fingers: u32 },
    End { is_cancelled: bool },
}

/// Two fingers that spread, close or turn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Pinch {
    Begin,
    /// `scale`: the fingers' gap over what it was at the begin; `rotation`:
    /// degrees clockwise since the last update; `mm`: the travel of the
    /// fingers' middle since then.
    Update { scale: f64, rotation: f64, mm: [f64; 2] },
    End { is_cancelled: bool },
}

/// Three or four fingers that move together.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Swipe {
    Begin { fingers: u32 },
    /// The travel of the fingers' middle since the last update, not turned
    /// about by natural scrolling.
    Update { mm: [f64; 2] },
    End { is_cancelled: bool },
}
