//! What is said of a page's pointer, and how often a picture: a page may give a new one as often as it likes.

use std::sync::Arc;
use std::time::{Duration, Instant};

use kit_core::surface::{Cursor, CursorPicture};

/// The least time between two pictures of a page: the newest one wins.
pub const PICTURE_EVERY: Duration = Duration::from_millis(33);

/// The pictures of one page.
#[derive(Default)]
pub struct Pace {
    at: Option<Instant>,
    /// The one the app shows: an equal one is not said again.
    said: Option<Arc<CursorPicture>>,
    /// The newest one that has to wait.
    waits: Option<Arc<CursorPicture>>,
    is_timed: bool,
}

/// What is to be done with a picture.
pub enum Step {
    Say(Arc<CursorPicture>),
    /// Ask [`Pace::due`] once this long from now.
    Later(Duration),
    Nothing,
}

impl Pace {
    pub fn offer(&mut self, picture: Arc<CursorPicture>, now: Instant) -> Step {
        if self.said.as_ref() == Some(&picture) {
            self.waits = None;
            return Step::Nothing;
        }
        let wait = self.at.map_or(Duration::ZERO, |at| PICTURE_EVERY.saturating_sub(now.saturating_duration_since(at)));
        if wait.is_zero() {
            return Step::Say(self.says(picture, now));
        }
        self.waits = Some(picture);
        if std::mem::replace(&mut self.is_timed, true) { Step::Nothing } else { Step::Later(wait) }
    }

    /// The time asked for by [`Step::Later`] has come: what is to be said now.
    pub fn due(&mut self, now: Instant) -> Option<Arc<CursorPicture>> {
        self.is_timed = false;
        let picture = self.waits.take()?;
        Some(self.says(picture, now))
    }

    /// When the one that waits is to be said.
    pub fn deadline(&self) -> Option<Instant> {
        self.waits.as_ref().and(self.at).map(|at| at + PICTURE_EVERY)
    }

    /// The app shows no picture of this page any more: none waits, and the next is said, equal or not.
    pub fn forget(&mut self) {
        (self.said, self.waits) = (None, None);
    }

    fn says(&mut self, picture: Arc<CursorPicture>, now: Instant) -> Arc<CursorPicture> {
        (self.at, self.said, self.waits) = (Some(now), Some(picture.clone()), None);
        picture
    }
}

/// A page's pointer as its engine has it.
#[derive(Clone)]
pub enum Shape {
    Named(Cursor),
    Picture(Arc<CursorPicture>),
}

impl Default for Shape {
    fn default() -> Shape {
        Shape::Named(Cursor::default())
    }
}

/// What the app is to be told, by the engine's program.
pub enum Tell {
    Named(Cursor),
    Picture(Arc<CursorPicture>),
    /// Ask [`PageCursor::due`] once this long from now.
    Later(Duration),
}

/// A page's pointer as the engine's program keeps it. With a button held and the pointer beside the page, the
/// shape stays as it is, as a drag's does over our own elements: the engine's word is kept for when the
/// pointer is back.
#[derive(Default)]
pub struct PageCursor {
    is_beside: bool,
    said: Shape,
    pace: Pace,
}

impl PageCursor {
    /// The engine's word on the cursor.
    pub fn engine_says(&mut self, shape: Shape, now: Instant) -> Option<Tell> {
        self.said = shape;
        if self.is_beside { None } else { self.shows(now) }
    }

    pub fn set_beside(&mut self, is_beside: bool, now: Instant) -> Option<Tell> {
        if std::mem::replace(&mut self.is_beside, is_beside) && !is_beside { self.shows(now) } else { None }
    }

    /// The button was let go beside the page: the shape is nobody's.
    pub fn lets_go_beside(&mut self) {
        self.is_beside = false;
    }

    /// The document that gave the shape is not there, or not seen: the app has our arrow, wherever the pointer is,
    /// until the engine says a cursor again, which under a still pointer it may not.
    pub fn drop_shape(&mut self) -> Tell {
        self.said = Shape::default();
        self.pace.forget();
        Tell::Named(Cursor::default())
    }

    /// The app shows no picture of this page any more: none waits, and the next is said, equal or not.
    pub fn forget(&mut self) {
        self.pace.forget();
    }

    /// The time asked for by [`Tell::Later`] has come.
    pub fn due(&mut self, now: Instant) -> Option<Tell> {
        let picture = self.pace.due(now);
        if self.is_beside {
            self.pace.forget();
            return None;
        }
        picture.map(Tell::Picture)
    }

    fn shows(&mut self, now: Instant) -> Option<Tell> {
        match self.said.clone() {
            Shape::Named(cursor) => {
                self.pace.forget();
                Some(Tell::Named(cursor))
            }
            Shape::Picture(picture) => match self.pace.offer(picture, now) {
                Step::Say(picture) => Some(Tell::Picture(picture)),
                Step::Later(wait) => Some(Tell::Later(wait)),
                Step::Nothing => None,
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_picture_is_said_at_most_once_in_a_while_and_the_newest_wins() {
        let picture = |shade: u8| Arc::new(CursorPicture::new(1, 1, [0, 0], 1.0, vec![shade; 4]).unwrap());
        let is_said = |step: Step, shade: u8| matches!(step, Step::Say(said) if said == picture(shade));
        let (mut pace, start) = (Pace::default(), Instant::now());
        let at = |ms: u64| start + Duration::from_millis(ms);
        assert!(is_said(pace.offer(picture(1), at(0)), 1));
        assert!(matches!(pace.offer(picture(1), at(100)), Step::Nothing), "an equal one");
        assert!(is_said(pace.offer(picture(2), at(100)), 2));
        assert!(matches!(pace.offer(picture(3), at(110)), Step::Later(wait) if wait == Duration::from_millis(23)));
        assert!(matches!(pace.offer(picture(4), at(120)), Step::Nothing), "one timer");
        assert!(pace.due(at(133)) == Some(picture(4)), "the newest");
        assert!(pace.due(at(200)).is_none());
        assert!(matches!(pace.offer(picture(5), at(140)), Step::Later(_)));
        assert!(matches!(pace.offer(picture(4), at(141)), Step::Nothing), "back to the one shown");
        assert!(pace.due(at(180)).is_none(), "so nothing is left to say");
        pace.forget();
        assert!(is_said(pace.offer(picture(4), at(300)), 4), "said again once forgotten");
    }

    #[test]
    fn a_dropped_shape_is_told_and_nothing_is_said_beside_the_page() {
        let picture = |shade: u8| Arc::new(CursorPicture::new(1, 1, [0, 0], 1.0, vec![shade; 4]).unwrap());
        let is_picture = |told: Option<Tell>, shade: u8| matches!(told, Some(Tell::Picture(said)) if said == picture(shade));
        let is_arrow = |told: Option<Tell>| matches!(told, Some(Tell::Named(Cursor::Default)));
        let (mut page, start) = (PageCursor::default(), Instant::now());
        let at = |ms: u64| start + Duration::from_millis(ms);
        assert!(is_picture(page.engine_says(Shape::Picture(picture(1)), at(0)), 1));
        assert!(page.set_beside(true, at(1)).is_none());
        assert!(is_arrow(Some(page.drop_shape())), "told beside the page too");
        assert!(is_arrow(page.set_beside(false, at(2))));
        assert!(is_picture(page.engine_says(Shape::Picture(picture(2)), at(100)), 2));
        assert!(matches!(page.engine_says(Shape::Picture(picture(3)), at(110)), Some(Tell::Later(_))));
        page.set_beside(true, at(111));
        assert!(page.due(at(140)).is_none(), "nothing beside the page");
        assert!(matches!(page.set_beside(false, at(150)), Some(Tell::Later(_))), "and it is said once back");
        assert!(is_picture(page.due(at(200)), 3));
        assert!(matches!(page.engine_says(Shape::Picture(picture(4)), at(210)), Some(Tell::Later(_))));
        page.drop_shape();
        assert!(page.due(at(300)).is_none(), "none waits for a shape that was dropped");
    }
}
