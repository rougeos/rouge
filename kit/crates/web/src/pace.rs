//! How often a page's pointer picture is said: a page may give a new one as often as it likes.

use std::sync::Arc;
use std::time::{Duration, Instant};

use kit_core::surface::CursorPicture;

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
}
