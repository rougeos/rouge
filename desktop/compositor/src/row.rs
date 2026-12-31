//! A screen's row of desktops while it moves (T629; docs/proposals/several-desktops.md, sections 5
//! and 6).
//!
//! **What moves** is each desktop as a card: its windows, what lies under them and the wallpaper, in
//! the area under the bar, with the desktop's round corners. Two cards are `GAP` points apart, with
//! black between them. **What stays** is over them: the bar, the dock, the overlay, the shell's pieces
//! and what is dragged.
//!
//! **How a card is drawn:** into a picture of its own (`Card`), which is then drawn at its place. The
//! picture keeps its damage, so while only the row moves nothing in it is drawn again. At most two are
//! seen at once, and they are kept only while the row moves. At rest there is no picture: the desktop is
//! drawn as it always was.
//!
//! **How it moves.** The desktop is chosen first (desktops.rs): from then on it is the one in sight, with
//! the keyboard. Then the row goes there from where it stands, by the standard Follow
//! (kit/docs/motion.md): a spring with no bounce, with a step a refresh. Chosen again on the way, it goes
//! on from its place and its speed, however many desktops it is by then. With reduced motion nothing
//! travels: the desktop that was in sight fades over the one that is.
//!
//! **What reaches it:** a key goes to the desktop that is chosen. The pointer finds nothing on a desktop
//! that moves, for nothing is where it is seen; a press or a scroll puts the row at rest first, and goes
//! to what is under the pointer then.

use std::time::Duration;

use smithay::{
    backend::renderer::{gles::GlesTexture, pixman::PixmanTexture},
    desktop::Window,
};

use crate::{
    desktops::{DesktopId, Row},
    render::Picture,
    screens::ScreenId,
    spring::{Spring, counted_from},
    state::Comp,
};

/// Between two desktops, in points: the design's (the page, section 5).
pub const GAP: f64 = 24.0;
/// How long it goes: the standard Follow (kit/docs/motion.md).
const FOLLOW: f64 = 0.3;

/// How a screen comes to show another desktop.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Going {
    /// The next frame has it.
    AtOnce,
    /// The row is seen to go there.
    Seen,
}

/// The desktop that was in sight, as it fades.
#[derive(Clone, Copy, Debug)]
pub struct Fade {
    from: DesktopId,
    /// The refresh it began at, in microseconds, once it has.
    since: Option<u64>,
    strength: f64,
}

impl Fade {
    /// Its step at the refresh of `now`, `frame` after the last; none: nothing of it is left. (It is
    /// whole in its first picture alone, which may be late.)
    fn step(self, now: u64, frame: Duration) -> Option<Fade> {
        let since = self.since.map_or(now, |since| counted_from(Some(since), self.strength == 1.0, now, frame));
        let strength = crate::leaving::faded(Duration::from_micros(now.saturating_sub(since)).as_secs_f64());
        (strength > 0.0).then_some(Fade { since: Some(since), strength, ..self })
    }
}

/// A desktop seen while the row moves.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CardAt {
    pub desktop: DesktopId,
    /// Where its windows are kept: none for the desktop in sight (placed.rs).
    pub away: Option<DesktopId>,
    /// How far from its place at rest, in points.
    pub x: f64,
    /// 1: nothing is seen through it.
    pub strength: f32,
}

/// A desktop's picture, and the materials' in it.
pub struct Card {
    pub desktop: DesktopId,
    pub picture: Picture,
    /// The filter it was last drawn with (render.rs, `Filters`).
    pub sharp: Option<bool>,
    pub blur_gles: crate::blur::Cache<GlesTexture>,
    pub blur_pixman: crate::blur::Cache<PixmanTexture>,
}

/// The picture of that desktop, made if there is none. `gles`, `pixman`: the screen's own materials,
/// whose switches hold for the card's too.
pub fn card<'a>(cards: &'a mut Vec<Card>, desktop: DesktopId, gles: &crate::blur::Cache<GlesTexture>, pixman: &crate::blur::Cache<PixmanTexture>) -> &'a mut Card {
    let i = cards.iter().position(|c| c.desktop == desktop).unwrap_or_else(|| {
        cards.push(Card { desktop, picture: Picture::default(), sharp: None, blur_gles: gles.another(), blur_pixman: pixman.another() });
        cards.len() - 1
    });
    &mut cards[i]
}

impl Row {
    /// Its desktops are not where they are at rest.
    pub fn is_moving(&self) -> bool {
        self.stands.is_some() || self.fades.is_some()
    }

    /// It has a next step to make.
    pub fn goes(&self) -> bool {
        self.way.is_some() || self.fades.is_some()
    }

    /// Where it is, in desktops from the first.
    pub fn place(&self) -> f64 {
        self.stands.unwrap_or_else(|| self.rest())
    }

    /// Where it is at rest.
    pub fn rest(&self) -> f64 {
        self.position(self.in_sight()).unwrap_or(0) as f64
    }

    /// The cards of a screen `width` points wide, front to back; none at rest.
    pub fn cards(&self, width: f64) -> Vec<CardAt> {
        let card = |desktop: DesktopId, x: f64, strength: f64| CardAt { desktop, away: Some(desktop).filter(|d| *d != self.in_sight()), x, strength: strength as f32 };
        if let Some(f) = self.fades.filter(|f| f.from != self.in_sight() && self.position(f.from).is_some()) {
            return vec![card(f.from, 0.0, f.strength), card(self.in_sight(), 0.0, 1.0)];
        }
        let Some(at) = self.stands else { return Vec::new() };
        let x = |i: usize| (i as f64 - at) * (width + GAP);
        self.desktops().iter().enumerate().filter(|(i, _)| x(*i).abs() < width).map(|(i, d)| card(*d, x(i), 1.0)).collect()
    }
}

impl Comp {
    /// The cards that a screen shows; none at rest.
    pub fn cards(&self, screen: ScreenId) -> Vec<CardAt> {
        self.screens[screen].row.cards(f64::from(self.output_rect(screen).size.w))
    }

    /// The desktops out of sight that are seen on their way.
    fn passing(&self, screen: ScreenId) -> Vec<DesktopId> {
        let slides = Some(crate::desktops::SHOWN).filter(|_| self.way_back.is_sliding());
        self.cards(screen).iter().filter_map(|c| c.away).chain(slides).collect()
    }

    /// The windows that a pass of `screen` may have: those in sight, and while its row moves those of
    /// the other desktops seen. Back to front, the ones in sight last.
    pub fn windows_seen(&self, screen: ScreenId) -> impl DoubleEndedIterator<Item = &Window> {
        self.passing(screen).into_iter().flat_map(|d| self.space.of(Some(d))).chain(self.windows_in_sight())
    }

    /// The row of `screen` is changed. The windows of a desktop that is seen no more are in no pass of
    /// it from now on. While it moves, no window of the screen enters or leaves (entering.rs).
    fn row_is(&mut self, screen: ScreenId, change: impl FnOnce(&mut Row)) {
        let before = self.passing(screen);
        change(&mut self.screens[screen].row);
        let now = self.passing(screen);
        for w in before.iter().filter(|d| !now.contains(d)).flat_map(|d| self.space.of(Some(*d))) {
            self.forget_window(w);
        }
        if self.screens[screen].row.is_moving() {
            self.windows_stand(screen);
        }
        self.pointer_recheck = true;
        self.drag_passed = self.drag.is_some();
    }

    /// From one desktop to the next, in points.
    pub fn pitch(&self, screen: ScreenId) -> f64 {
        f64::from(self.output_rect(screen).size.w) + GAP
    }

    /// The row of `screen` stays where it is on its way. Where that is.
    pub fn row_held(&mut self, screen: ScreenId) -> f64 {
        self.row_is(screen, |row| {
            row.stands = row.way.take().and(row.stands);
            row.fades = None;
        });
        self.screens[screen].row.place()
    }

    /// The row of `screen` is under the fingers, and they have it `at` that place.
    pub fn row_follows(&mut self, screen: ScreenId, at: f64) {
        self.row_is(screen, |row| row.stands = Some(at));
        self.schedule_redraw_on(screen.bit());
    }

    /// The fingers on the row of `screen` have it no more (swipe.rs).
    fn row_taken(&mut self, screen: ScreenId) {
        self.swipe.take_if(|s| s.screen == screen && s.has_row);
    }

    /// The row of `screen`, which was at `was` with `from` in sight, goes to the desktop that is in
    /// sight now.
    pub fn row_goes(&mut self, screen: ScreenId, was: f64, from: DesktopId) {
        self.row_taken(screen);
        let (pitch, is_reduced) = (self.pitch(screen), self.reduced_motion);
        self.row_is(screen, |row| {
            if is_reduced {
                (row.stands, row.way) = (None, None);
                row.fades = Some(Fade { from, since: None, strength: 1.0 });
            } else {
                row.way = Some(Spring::new((was - row.rest()) * pitch, FOLLOW, row.way));
                (row.stands, row.fades) = (Some(was), None);
            }
        });
        self.schedule_redraw_on(screen.bit());
    }

    /// A frame of `screen` begins: its row's next step.
    pub fn row_frame(&mut self, screen: ScreenId) {
        if !self.screens[screen].row.goes() {
            return;
        }
        let (now, frame, pitch) = (self.refresh_us(screen), self.frame_duration(screen), self.pitch(screen));
        self.row_is(screen, |row| {
            row.way = row.way.and_then(|w| w.step(now, frame));
            row.stands = row.way.map(|w| row.rest() + w.left / pitch);
            row.fades = row.fades.and_then(|f| f.step(now, frame));
        });
        if !self.screens[screen].row.goes() {
            self.tidy_desktops();
        }
    }

    /// The row of `screen` is at rest, now. Whether it was not.
    pub fn row_rests(&mut self, screen: ScreenId) -> bool {
        self.row_taken(screen);
        if !self.screens[screen].row.is_moving() {
            return false;
        }
        self.row_is(screen, |row| (row.stands, row.way, row.fades) = (None, None, None));
        self.tidy_desktops();
        self.schedule_redraw_on(screen.bit());
        true
    }

    /// The same of every screen's. Whether one was not at rest.
    pub fn rows_rest(&mut self) -> bool {
        let screens: Vec<ScreenId> = self.screens.ids().collect();
        screens.into_iter().fold(false, |any, s| self.row_rests(s) | any)
    }

    /// The check's: the row of `screen` stands at `at`, in desktops from the first; none: at rest.
    pub fn row_stands(&mut self, screen: ScreenId, at: Option<f64>) -> Result<(), &'static str> {
        let Some(at) = at else {
            self.row_rests(screen);
            return Ok(());
        };
        if !(-1.0..=self.screens[screen].row.desktops().len() as f64).contains(&at) {
            return Err("no such place in the row");
        }
        self.row_is(screen, |row| (row.stands, row.way, row.fades) = (Some(at), None, None));
        self.schedule_redraw_on(screen.bit());
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn at_most_two_cards_are_seen() {
        let mut row = Row::default();
        let first = row.in_sight();
        let (second, third) = (row.add(), row.add());
        assert_eq!(row.cards(1000.0), [], "at rest there is none");
        let at = |row: &mut Row, at: f64| {
            row.stands = Some(at);
            row.cards(1000.0)
        };
        let card = |desktop, away, x| CardAt { desktop, away, x, strength: 1.0 };
        assert_eq!(at(&mut row, 0.0), [card(first, None, 0.0)]);
        assert_eq!(at(&mut row, 1.5), [card(second, Some(second), -512.0), card(third, Some(third), 512.0)]);
        assert_eq!(at(&mut row, -0.25), [card(first, None, 256.0)], "past the end there is nothing");
        // 1000 of 1024: only the gap is left of the first one's way.
        assert_eq!(at(&mut row, 1000.0 / 1024.0).len(), 1);
    }

    #[test]
    fn a_desktop_fades_over_the_next_and_is_gone() {
        let mut row = Row::default();
        let (first, second) = (row.in_sight(), row.add());
        const FRAME: Duration = Duration::from_micros(10_000);
        let begun = Fade { from: second, since: None, strength: 1.0 }.step(1_000_000, FRAME).unwrap();
        let next = begun.step(1_010_000, FRAME).unwrap();
        // (Its first picture was late: it goes on from there.)
        assert_eq!(begun.step(1_050_000, FRAME).unwrap().strength, next.strength);
        let half = next.step(1_090_000, FRAME).unwrap();
        row.fades = Some(half);
        let cards = row.cards(1000.0);
        assert_eq!(cards.iter().map(|c| (c.desktop, c.away, c.x)).collect::<Vec<_>>(), [(second, Some(second), 0.0), (first, None, 0.0)]);
        assert!(begun.strength == 1.0 && (half.strength - 0.5).abs() < 0.01 && cards[1].strength == 1.0);
        assert!(half.step(1_180_000, FRAME).is_none() && row.is_moving() && row.goes());
    }
}
