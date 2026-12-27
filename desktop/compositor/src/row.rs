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
//! **Not yet:** only the check's `test_row` puts the row anywhere but at a desktop, and there it stands.
//! The pointer finds what is on the desktop in sight, wherever that one is drawn.

use smithay::{
    backend::renderer::{gles::GlesTexture, pixman::PixmanTexture},
    desktop::Window,
};

use crate::{
    desktops::{DesktopId, Row},
    render::Picture,
    screens::ScreenId,
    state::Comp,
};

/// Between two desktops, in points: the design's (the page, section 5).
pub const GAP: f64 = 24.0;

/// A desktop seen while the row moves.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CardAt {
    pub desktop: DesktopId,
    /// Where its windows are kept: none for the desktop in sight (placed.rs).
    pub away: Option<DesktopId>,
    /// How far from its place at rest, in points.
    pub x: f64,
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
    /// The cards of a screen `width` points wide, left to right; none at rest.
    pub fn cards(&self, width: f64) -> Vec<CardAt> {
        let Some(at) = self.stands else { return Vec::new() };
        let x = |i: usize| (i as f64 - at) * (width + GAP);
        self.desktops()
            .iter()
            .enumerate()
            .filter(|(i, _)| x(*i).abs() < width)
            .map(|(i, d)| CardAt { desktop: *d, away: Some(*d).filter(|d| *d != self.in_sight()), x: x(i) })
            .collect()
    }
}

impl Comp {
    /// The cards that a screen shows; none at rest.
    pub fn cards(&self, screen: ScreenId) -> Vec<CardAt> {
        self.screens[screen].row.cards(f64::from(self.output_rect(screen).size.w))
    }

    /// The windows that a pass of `screen` may have: those in sight, and while its row moves those of
    /// the other desktops seen. Back to front, the ones in sight last.
    pub fn windows_seen(&self, screen: ScreenId) -> impl DoubleEndedIterator<Item = &Window> {
        let away: Vec<DesktopId> = self.cards(screen).iter().filter_map(|c| c.away).collect();
        away.into_iter().flat_map(|d| self.space.of(Some(d))).chain(self.windows_in_sight())
    }

    /// The check's: the row of `screen` stands at `at`, in desktops from the first; none: at rest, where
    /// it was.
    pub fn row_stands(&mut self, screen: ScreenId, at: Option<f64>) -> Result<(), &'static str> {
        let row = &self.screens[screen].row;
        if at.is_some_and(|at| !(-1.0..=row.desktops().len() as f64).contains(&at)) {
            return Err("no such place in the row");
        }
        let before: Vec<Window> = self.windows_seen(screen).filter(|w| self.space.away(w).is_some()).cloned().collect();
        self.screens[screen].row.stands = at;
        for w in &before {
            self.forget_window(w);
        }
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
        assert_eq!(at(&mut row, 0.0), [CardAt { desktop: first, away: None, x: 0.0 }]);
        assert_eq!(at(&mut row, 1.5), [CardAt { desktop: second, away: Some(second), x: -512.0 }, CardAt { desktop: third, away: Some(third), x: 512.0 }]);
        assert_eq!(at(&mut row, -0.25), [CardAt { desktop: first, away: None, x: 256.0 }], "past the end there is nothing");
        // 1000 of 1024: only the gap is left of the first one's way.
        assert_eq!(at(&mut row, 1000.0 / 1024.0).len(), 1);
    }
}
