//! What an engine knows of the place in a page where text goes, from what the pages' own processes say of the element
//! that has the focus there. The app is told a [`Caret`], and an input method writes only while there is one.
//!
//! A page's processes speak in no order with one another, and any of them may be a hostile page's. So a thing is
//! believed only of the frame and the focus that it was said of, and a page can only make the rules stricter:
//!
//! - **The kind is asked at each letter**, and whenever the selection changes: a page may turn a field into another
//!   kind, or a box into a field, and nothing says so by itself. An answer is never waited for.
//! - **A password's field stays one** until the focus moves, whatever becomes of it.
//! - **What is not known takes no text** from an input method.
//! - **The browser says which frame has the keyboard**, and only that one's element counts. Another frame that says
//!   it took the focus can turn the input method off, and never on.
//!
//! An element's place is as its process counts it: from the corner of the outermost frame of the same process. Where
//! that is not the page itself, the documents above are asked for that frame's own place. A field whose place is not
//! found has its list in the view's lower left corner, until the first letter says where the text is.

use kit_core::surface::{Caret, SurfaceSize};

/// How many documents above a frame are asked for its place.
const ABOVE: usize = 8;

/// What a page's process says of the element that has the focus.
#[derive(Clone, Debug, PartialEq)]
pub struct Element {
    /// That one can write in it.
    pub takes_text: bool,
    pub is_password: bool,
    /// Its lower left corner, in pixels.
    pub corner: [i32; 2],
    /// The frame whose corner that is counted from, when it is not the page itself.
    pub within: Option<String>,
}

/// A frame's element in the document that holds it.
#[derive(Clone, Debug, PartialEq)]
pub struct Held {
    pub address: String,
    /// Its upper left corner, in pixels.
    pub corner: [i32; 2],
}

/// Something to ask of a page's process. The answer brings `focus` back.
#[derive(Clone, Debug, PartialEq)]
pub enum Ask {
    /// What has the focus in this frame: answered with [`Focus::is`].
    Element { frame: String, focus: u32 },
    /// The frames in the document that holds this one: answered with [`Focus::holds`].
    Frames { of: String, focus: u32 },
}

/// One page's.
#[derive(Default)]
pub struct Focus {
    holder: Option<Holder>,
    /// Counts the times that an element took it.
    focus: u32,
    is_asked: bool,
    asks_again: bool,
    is_composing: bool,
    /// Where the text is that is being composed, in points.
    word: Option<[f32; 4]>,
}

struct Holder {
    frame: String,
    element: Element,
    is_secret: bool,
    origin: Origin,
}

/// Where the element's place is counted from, in the page.
enum Origin {
    Known([i32; 2]),
    /// `of` is the frame whose place is asked for: the element is at `at` in it. `asked`: how many documents were.
    Sought { of: String, at: [i32; 2], asked: usize },
    Unknown,
}

impl Focus {
    /// An element took the focus.
    pub fn takes(&mut self, frame: &str, element: Element) -> Option<Ask> {
        *self = Focus { focus: self.focus.wrapping_add(1), ..Focus::default() };
        let (is_secret, within) = (element.is_password, element.within.clone());
        let origin = within.clone().map_or(Origin::Known([0; 2]), |of| Origin::Sought { of, at: [0; 2], asked: 1 });
        self.holder = Some(Holder { frame: frame.into(), element, is_secret, origin });
        within.map(|of| Ask::Frames { of, focus: self.focus })
    }

    /// Nothing in this frame has the focus any more, or the frame is gone. Another one's element may have it already.
    pub fn leaves(&mut self, frame: &str) {
        if self.holder.as_ref().is_some_and(|h| h.frame == frame) {
            self.ends();
        }
    }

    /// The page is gone, with every frame.
    pub fn ends(&mut self) {
        self.holder = None;
    }

    /// Something happened that may have changed the element. One question at a time: a page that does not answer is
    /// not asked again and again.
    pub fn ask(&mut self) -> Option<Ask> {
        let holder = self.holder.as_ref()?;
        if std::mem::replace(&mut self.is_asked, true) {
            self.asks_again = true;
            return None;
        }
        Some(Ask::Element { frame: holder.frame.clone(), focus: self.focus })
    }

    /// The answer of a frame: what has the focus there now, if anything has.
    pub fn is(&mut self, frame: &str, focus: u32, element: Option<Element>) -> Option<Ask> {
        let holder = self.holder.as_mut().filter(|h| h.frame == frame && focus == self.focus)?;
        match element {
            Some(element) => {
                holder.is_secret |= element.is_password;
                holder.element = element;
            }
            None => holder.element.takes_text = false,
        }
        self.is_asked = false;
        if std::mem::take(&mut self.asks_again) { self.ask() } else { None }
    }

    /// The answer of the document that holds the frame `of`, which has this address now: the frames in it.
    /// `within`: the frame that their places are counted from, as in [`Element::within`].
    pub fn holds(&mut self, of: &str, focus: u32, address: &str, frames: &[Held], within: Option<String>) -> Option<Ask> {
        let holder = self.holder.as_mut().filter(|_| focus == self.focus)?;
        let ([x, y], asked) = match &holder.origin {
            Origin::Sought { of: sought, at, asked } if sought == of => (*at, *asked),
            _ => return None,
        };
        holder.origin = Origin::Unknown;
        let mut same = frames.iter().filter(|f| f.address == address);
        let held = match (same.next(), same.next(), frames) {
            (Some(held), None, _) => held,
            // It has gone to another address since.
            (None, _, [held]) => held,
            _ => return None,
        };
        let origin = [x.saturating_add(held.corner[0]), y.saturating_add(held.corner[1])];
        match within {
            None => holder.origin = Origin::Known(origin),
            Some(of) if asked < ABOVE => {
                holder.origin = Origin::Sought { of: of.clone(), at: origin, asked: asked + 1 };
                return Some(Ask::Frames { of, focus });
            }
            Some(_) => {}
        }
        None
    }

    /// Whether what has the focus in the frame `focused` is, or was, a password's field: nothing of it is copied.
    pub fn is_secret(&self, focused: &str) -> bool {
        self.holder.as_ref().is_some_and(|h| h.frame == focused && h.is_secret)
    }

    /// An input method's text is in the page and not yet written, or no more.
    pub fn composes(&mut self, on: bool) {
        self.is_composing = on;
        if !on {
            self.word = None;
        }
    }

    /// Where that text is.
    pub fn word(&mut self, place: [f32; 4]) {
        // It may be told once more after the last of it.
        if self.is_composing {
            self.word = Some(place);
        }
    }

    /// What the app is told, in a view of this size. `focused`: the frame that has the keyboard, as the browser
    /// knows it.
    pub fn caret(&self, size: SurfaceSize, focused: &str) -> Option<Caret> {
        let holder = self.holder.as_ref().filter(|h| h.element.takes_text && h.frame == focused)?;
        let [x, y] = match holder.origin {
            Origin::Known([x, y]) => [x.saturating_add(holder.element.corner[0]), y.saturating_add(holder.element.corner[1])].map(|pixels| pixels as f32 / size.scale),
            _ => [0.0, size.height],
        };
        let place = self.word.unwrap_or([x.clamp(0.0, size.width), y.clamp(0.0, size.height), 1.0, 0.0]);
        Some(Caret { place, is_secret: holder.is_secret })
    }
}

#[cfg(test)]
#[path = "focus_tests.rs"]
mod tests;
