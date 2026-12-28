//! The list of words that a typing method offers for what is unfinished (T1922;
//! docs/proposals/input-methods.md, section 7). A piece of the desktop draws it, and the compositor shows it
//! and says where it stands. Without one the keys choose among the same words, unseen.
//!
//! - **Which surface**: the one whose namespace the piece's file gives (`words = NAMESPACE`; kept.rs has the
//!   surface). The piece may keep it: off the screen it costs nothing.
//! - **What that piece is told**, and no other (feed.rs): `"words":{"n":7,"rows":["你好","你"],"marked":0,
//!   "before":false,"after":true}` while there are words, else `"words":null`. With `"text":"ni hao"`, what is
//!   unfinished, in an app that does not say where its caret is: the person may see it nowhere else.
//! - **It says** `{"words":"drawn","n":7}` once its picture of that is committed, and
//!   `{"words":"choose","n":7,"at":2}` for a press on a word. That is asked of the method as the key of the
//!   word's number, and only if it is the list that the person pressed on.
//! - **It is seen** as soon as it is drawn, and goes with the word. A list that is not the newest is taken off
//!   after `OLD`: its words are not those that the keys choose.
//! - **Where** (`place`): under the caret where the word began, or above it where there is no room below; in
//!   the middle of the window's bottom edge in an app that does not say. Whole, and inside the area that
//!   windows may use: that part of the surface which takes the pointer, for its shadow is around it.
//! - **Never** over the locked screen, nor for a password's field, one that has just become it included
//!   (`typing_offers`).
//! - No word is written to the log.

use std::time::Duration;

use serde_json::{Value, json};
use smithay::{
    reexports::{
        calloop::{
            RegistrationToken,
            timer::{TimeoutAction, Timer},
        },
        wayland_server::protocol::wl_surface::WlSurface,
    },
    utils::{Logical, Point, Rectangle, Size},
    wayland::{
        compositor::{RectangleKind, SurfaceAttributes, with_states},
        shell::wlr_layer::{Anchor, ExclusiveZone, LayerSurfaceCachedState, Margins},
    },
};

use crate::{
    kept::{Kept, Whose},
    screens::ScreenId,
    shape::sane_rect,
    state::Comp,
    text_input::Place,
    typing::Words,
};

/// How long a list stays that is not the newest.
const OLD: Duration = Duration::from_millis(150);
/// Between the caret and the list, and between the list and the window's bottom edge.
const GAP: i32 = 4;
const GAP_AT_THE_BOTTOM: i32 = 24;

type Rect = Rectangle<i32, Logical>;

#[derive(Default)]
pub struct WordList {
    pub kept: Kept,
    told: Option<Told>,
    /// The caret where the word began, from the corner of its window. None: its app does not say.
    caret: Option<Rect>,
    /// The words are still the first of this word.
    is_first: bool,
    /// Where it stands on the screen (`seen_in`), and whether that is above the caret.
    at: Point<i32, Logical>,
    is_above: bool,
    /// The person's last press was on it.
    is_pressed: bool,
    /// Runs while it is on the screen and not the newest.
    old: Option<RegistrationToken>,
}

#[derive(Clone, PartialEq)]
struct Told {
    words: Words,
    text: Option<String>,
}

impl WordList {
    /// The feed's `words`.
    pub fn told(&self) -> Value {
        let Some(Told { words, text }) = &self.told else { return Value::Null };
        let mut told = json!({"n": self.kept.number(), "rows": words.rows, "marked": words.marked, "before": words.has_before, "after": words.has_after});
        if let Some(text) = text {
            told["text"] = text.as_str().into();
        }
        told
    }
}

/// The part of the surface that the person sees as the list: what of it takes the pointer. Around that it has
/// its shadow, which may lie outside the room.
fn seen_in(surface: &WlSurface, size: Size<i32, Logical>) -> Rect {
    let whole = Rectangle::from_size(size);
    let taken = with_states(surface, |states| {
        let mut attributes = states.cached_state.get::<SurfaceAttributes>();
        let region = attributes.current().input_region.as_ref()?;
        region.rects.iter().filter(|(kind, _)| matches!(kind, RectangleKind::Add)).map(|(_, r)| sane_rect(*r)).reduce(|a, b| a.merge(b))
    });
    taken.and_then(|r| r.intersection(whole)).filter(|r| !r.is_empty()).unwrap_or(whole)
}

/// The caret that counts, of the one that did and the one the app says now. In the same line it stays where
/// the word began; the app may have scrolled, or its word gone to the next line.
fn followed(was: Option<Rect>, now: Rect) -> Rect {
    let Some(was) = was else { return now };
    let bottom = |r: &Rect| r.loc.y.saturating_add(r.size.h);
    let shared = bottom(&was).min(bottom(&now)) - was.loc.y.max(now.loc.y);
    if shared * 2 >= was.size.h.min(now.size.h) { Rectangle::new((was.loc.x, now.loc.y).into(), now.size) } else { now }
}

/// Where a list of this size stands, and whether above the caret, where it stays once it was there.
fn place(size: Size<i32, Logical>, caret: Option<Rect>, window: Rect, room: Rect, was_above: bool) -> (Point<i32, Logical>, bool) {
    let end = room.loc + room.size.to_point();
    let (x, y, is_above) = match caret {
        Some(caret) => {
            let above = caret.loc.y.saturating_sub(GAP + size.h);
            let below = caret.loc.y.saturating_add(caret.size.h + GAP);
            let is_above = above >= room.loc.y && (was_above || below.saturating_add(size.h) > end.y);
            (caret.loc.x, if is_above { above } else { below }, is_above)
        }
        None => (window.loc.x + (window.size.w - size.w) / 2, window.loc.y + window.size.h - size.h - GAP_AT_THE_BOTTOM, false),
    };
    let inside = |at: i32, len: i32, from: i32, to: i32| at.min(to.saturating_sub(len)).max(from);
    ((inside(x, size.w, room.loc.x, end.x), inside(y, size.h, room.loc.y, end.y)).into(), is_above)
}

impl Comp {
    /// (For the check.)
    pub fn word_list_report(&self) -> Value {
        let list = &self.word_list;
        let mut report = list.kept.report();
        (report["at"], report["above"], report["has_words"]) = (json!([list.at.x, list.at.y]), list.is_above.into(), list.told.is_some().into());
        report
    }

    /// At the end of each turn of the loop, when what came in it is done.
    pub fn word_list_turn(&mut self) {
        if self.kept_piece(Whose::Words).is_none() {
            return;
        }
        let place = self.typing_offers().and_then(|_| self.text_place());
        let now = place.zip(self.typing_offers()).map(|((caret, _), words)| Told { words: words.clone(), text: caret.is_none().then(|| self.typing.shown().to_owned()) });
        if now != self.word_list.told {
            let had = std::mem::replace(&mut self.word_list.told, now).is_some();
            self.word_list.is_first = !had;
            self.word_list.kept.changes();
            self.feed_words();
        }
        self.kept_turn(Whose::Words);
        let Some((caret, window)) = place else {
            self.word_list_is_old(false);
            self.kept_hide(Whose::Words);
            (self.word_list.caret, self.word_list.is_above, self.word_list.is_pressed) = (None, false, false);
            return;
        };
        let list = &mut self.word_list;
        // (An app may say where the caret is only after the first letter, and until then it is the last word's.)
        let was = list.caret.filter(|_| !list.is_first);
        list.caret = caret.map(|c| followed(was, Rectangle::new(c.loc - window.loc, c.size)));
        let (is_drawn, is_shown) = (list.kept.is_drawn(), list.kept.is_shown());
        self.word_list_is_old(is_shown && !is_drawn);
        if is_shown {
            self.kept_follow(Whose::Words);
        } else if is_drawn {
            self.kept_show(Whose::Words);
        }
    }

    /// The timer that takes an old list off runs from now, or no more.
    fn word_list_is_old(&mut self, is_old: bool) {
        if is_old == self.word_list.old.is_some() {
            return;
        }
        if let Some(timer) = self.word_list.old.take() {
            return self.handle.remove(timer);
        }
        let timer = self.handle.insert_source(Timer::from_duration(OLD), |_, _, state: &mut Comp| {
            state.word_list.old = None;
            state.kept_hide(Whose::Words);
            TimeoutAction::Drop
        });
        match timer {
            Ok(timer) => self.word_list.old = Some(timer),
            // None is better than an old one.
            Err(_) => self.kept_hide(Whose::Words),
        }
    }

    /// The word's caret, on the desktop, and its window.
    fn word_list_by(&self) -> Option<Place> {
        let (_, window) = self.text_place()?;
        Some((self.word_list.caret.map(|c| Rectangle::new(c.loc + window.loc, c.size)), window))
    }

    /// The screen that the word is on.
    pub fn word_list_screen(&self) -> ScreenId {
        self.word_list_by().map_or_else(|| self.main_screen(), |(caret, window)| self.screen_at(caret.unwrap_or(window).loc.to_f64()))
    }

    /// The surface is put where it belongs now, at this size. Whether that is another place than before.
    pub fn word_list_place(&mut self, surface: &WlSurface, size: Size<i32, Logical>) -> bool {
        let Some((caret, window)) = self.word_list_by() else { return false };
        let screen = self.word_list_screen();
        let seen = seen_in(surface, size);
        let (at, is_above) = place(seen.size, caret, window, self.usable_rect(screen), self.word_list.is_above);
        let from_corner = at - seen.loc - self.output_rect(screen).loc;
        with_states(surface, |states| {
            let mut state = states.cached_state.get::<LayerSurfaceCachedState>();
            let state = state.current();
            (state.anchor, state.exclusive_zone, state.size) = (Anchor::TOP | Anchor::LEFT, ExclusiveZone::DontCare, size);
            state.margin = Margins { top: from_corner.y, left: from_corner.x, ..Margins::default() };
        });
        self.word_list.is_above = is_above;
        std::mem::replace(&mut self.word_list.at, at) != at
    }

    /// A button goes down at `pos`. True: on the list, so the word goes on.
    pub fn word_list_press(&mut self, pos: Point<f64, Logical>) -> bool {
        let kept = &self.word_list.kept;
        let is_on = kept.is_shown() && self.surface_under(pos).is_some_and(|(under, _)| kept.is_it(&under));
        self.word_list.is_pressed = is_on;
        is_on
    }

    /// The piece says that the word at `at` of the list `n` was pressed on.
    pub fn word_list_chosen(&mut self, n: u64, at: usize) {
        let list = &mut self.word_list;
        if list.kept.is_shown() && n == list.kept.number() && std::mem::take(&mut list.is_pressed) {
            self.typing_chooses(at);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rect(x: i32, y: i32, w: i32, h: i32) -> Rect {
        Rectangle::new((x, y).into(), (w, h).into())
    }

    #[test]
    fn the_list_stands_by_the_word_and_is_whole() {
        let (size, window, room) = (Size::from((200, 300)), rect(100, 100, 600, 500), rect(0, 28, 1000, 700));
        for (caret, was_above, at, is_above) in [
            // Under it, and above it where there is no room.
            (Some(rect(150, 200, 1, 20)), false, (150, 224), false),
            (Some(rect(150, 404, 1, 20)), false, (150, 428), false),
            (Some(rect(150, 405, 1, 20)), false, (150, 101), true),
            // Once above it stays there, as long as there is room.
            (Some(rect(150, 332, 1, 20)), true, (150, 28), true),
            (Some(rect(150, 331, 1, 20)), true, (150, 355), false),
            // At the end edge, and off the start edge.
            (Some(rect(900, 200, 1, 20)), false, (800, 224), false),
            (Some(rect(-50, 200, 1, 20)), false, (0, 224), false),
            // The app does not say.
            (None, false, (300, 276), false),
        ] {
            assert_eq!(place(size, caret, window, room, was_above), (at.into(), is_above), "{caret:?} {was_above}");
        }
        // No room on either side: whole all the same, and from the top of the room where it can't be.
        assert_eq!(place(size, Some(rect(150, 200, 1, 20)), window, rect(0, 28, 1000, 380), false), ((150, 108).into(), false));
        assert_eq!(place(size, None, window, rect(0, 28, 150, 100), false), ((0, 28).into(), false));
        let far = i32::MAX;
        assert_eq!(place(size, Some(rect(far, far, 1, 1)), window, room, false), ((800, 428).into(), true));
    }

    #[test]
    fn the_caret_stays_where_the_word_began() {
        let was = Some(rect(50, 100, 1, 20));
        for (now, counts) in [
            // It walks with the letters, in a line that grows a little for them; the page scrolls a little.
            (rect(80, 100, 1, 20), rect(50, 100, 1, 20)),
            (rect(80, 97, 1, 24), rect(50, 97, 1, 24)),
            (rect(80, 110, 1, 20), rect(50, 110, 1, 20)),
            // The word goes to the next line, and the page scrolls far.
            (rect(10, 120, 1, 20), rect(10, 120, 1, 20)),
            (rect(80, 20, 1, 20), rect(80, 20, 1, 20)),
        ] {
            assert_eq!(followed(was, now), counts, "{now:?}");
        }
        assert_eq!(followed(None, rect(80, 20, 1, 20)), rect(80, 20, 1, 20));
    }
}
