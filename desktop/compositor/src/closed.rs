//! Which apps closed their last window themselves (T2883): an end of their
//! program after that is no fault that the person is told of
//! (desktop/apps/shell-app-states, joinAppStates.ts).
//!
//! - **By itself**: the program took the window away (`xdg_toplevel.destroy`,
//!   or a picture of nothing) while it was connected.
//! - **As it was asked**: a window that was asked to close (`Comp::send_close`)
//!   in the last `ASKED_FOR`, and goes as its program does. Every window of that
//!   program must have been asked, and none may have come since: else it died
//!   with something on the screen that nobody asked for.
//! - **Else** the window went with its program, which is what a crash looks
//!   like, and the app is not in the list.
//!
//! An app is in the list once no window of it is left, until one shows again.

use std::{
    collections::{BTreeSet, HashMap},
    hash::Hash,
    time::Duration,
};

/// How long after it was asked to close a window may go with its program.
const ASKED_FOR: Duration = Duration::from_secs(5);
/// The most apps kept: as many as the piece is told of (apps.rs).
const APPS: usize = 128;

struct Shown<C> {
    client: C,
    app: String,
    asked: Option<Duration>,
}

pub struct Closed<C> {
    /// The shown windows, by their numbers.
    windows: HashMap<u64, Shown<C>>,
    /// The programs that are going, with windows: whether as they were asked.
    going: Vec<(C, bool)>,
    apps: BTreeSet<String>,
}

impl<C> Default for Closed<C> {
    fn default() -> Self {
        Closed { windows: HashMap::new(), going: Vec::new(), apps: BTreeSet::new() }
    }
}

impl<C: Clone + PartialEq + Eq + Hash> Closed<C> {
    pub fn shown(&mut self, window: u64, client: C, app: String) {
        // (A question in answer to a close: what was asked is taken back.)
        self.windows.values_mut().filter(|w| w.client == client).for_each(|w| w.asked = None);
        self.apps.remove(&app);
        self.windows.insert(window, Shown { client, app, asked: None });
    }

    pub fn asked(&mut self, window: u64, now: Duration) {
        if let Some(w) = self.windows.get_mut(&window) {
            w.asked = Some(now);
        }
    }

    /// A shown window goes; `is_connected`: its program is.
    pub fn goes(&mut self, window: u64, is_connected: bool, now: Duration) {
        let Some(gone) = self.windows.remove(&window) else { return };
        let is_fresh = |w: &Shown<C>| w.asked.is_some_and(|at| now.saturating_sub(at) <= ASKED_FOR);
        let is_closed = is_connected || {
            // Settled at the first window that goes, while all the others are still here.
            match self.going.iter().find(|(c, _)| *c == gone.client) {
                Some((_, verdict)) => *verdict,
                None => {
                    let verdict = is_fresh(&gone) && self.windows.values().filter(|w| w.client == gone.client).all(is_fresh);
                    self.going.push((gone.client.clone(), verdict));
                    verdict
                }
            }
        };
        if !self.windows.values().any(|w| w.client == gone.client) {
            self.going.retain(|(c, _)| *c != gone.client);
        }
        if is_closed && !self.windows.values().any(|w| w.app == gone.app) && self.apps.len() < APPS {
            self.apps.insert(gone.app);
        }
    }

    pub fn apps(&self) -> impl Iterator<Item = &String> {
        self.apps.iter()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const APP: &str = "org.example.Film";

    fn at(seconds: u64) -> Duration {
        Duration::from_secs(seconds)
    }

    fn with(windows: &[(u64, u32)]) -> Closed<u32> {
        let mut closed = Closed::default();
        for &(window, client) in windows {
            closed.shown(window, client, APP.into());
        }
        closed
    }

    fn told(closed: &Closed<u32>) -> Vec<&str> {
        closed.apps().map(String::as_str).collect()
    }

    #[test]
    fn a_window_that_the_program_takes_away_is_closed_once_it_is_the_last() {
        let mut closed = with(&[(1, 7), (2, 7)]);
        closed.goes(1, true, at(1));
        assert_eq!(told(&closed), [] as [&str; 0]);
        closed.goes(2, true, at(1));
        assert_eq!(told(&closed), [APP]);
        closed.shown(3, 8, APP.into());
        assert_eq!(told(&closed), [] as [&str; 0]);
    }

    #[test]
    fn one_that_goes_with_its_program_is_not_closed_also_after_another_was() {
        let mut closed = with(&[(1, 7), (2, 7)]);
        closed.goes(1, true, at(1));
        closed.goes(2, false, at(9));
        assert_eq!(told(&closed), [] as [&str; 0]);
    }

    #[test]
    fn one_that_goes_as_its_program_was_asked_is_closed() {
        let mut closed = with(&[(1, 7), (2, 7)]);
        closed.asked(1, at(1));
        closed.asked(2, at(1));
        closed.goes(2, false, at(3));
        closed.goes(1, false, at(3));
        assert_eq!(told(&closed), [APP]);
    }

    #[test]
    fn an_ask_of_one_window_says_nothing_for_the_others_in_either_order() {
        for order in [[1, 2], [2, 1]] {
            let mut closed = with(&[(1, 7), (2, 7)]);
            closed.asked(1, at(1));
            order.iter().for_each(|&w| closed.goes(w, false, at(2)));
            assert_eq!(told(&closed), [] as [&str; 0], "{order:?}");
        }
    }

    #[test]
    fn an_ask_is_over_after_5_s_and_at_a_window_that_shows_since() {
        let mut closed = with(&[(1, 7)]);
        closed.asked(1, at(1));
        closed.goes(1, false, at(7));
        assert_eq!(told(&closed), [] as [&str; 0]);
        let mut closed = with(&[(1, 7)]);
        closed.asked(1, at(1));
        closed.shown(2, 7, APP.into());
        closed.goes(1, false, at(2));
        closed.goes(2, false, at(2));
        assert_eq!(told(&closed), [] as [&str; 0]);
    }
}
