//! Where each window was, for when it is opened again (T423, T426;
//! kit/docs/proposals/restoring-apps.md, "The window's name" and "Limits").
//! Neither protocol nor file is here: sessions.rs has the one, record.rs the
//! other.
//!
//! - **The key** is the app, its session and the window's name in it. So a new
//!   session of an app finds nothing of its old one, and no app finds another's
//!   by a session's id that it learned.
//! - **A place** is the window's own rectangle in points, in the room that it
//!   was in: a maximized window's is the one it goes back to. A window that a
//!   change of scale has fitted keeps the one from before (scale.rs, `Home`), so
//!   that a place does not shrink a little at each opening.
//! - **A share each** (`AN_APP`, `SESSIONS`), and one for all (`ALL`). Where there
//!   is no room, the closed window that was used longest ago makes it: of the app
//!   that has filled its own share, else of all. Of an app's sessions, the one
//!   used longest ago without an open window goes whole.
//! - **An open window's place never goes.** With no closed one to make room, the
//!   new one is not kept. A window is used as it opens, as it changes and as it
//!   closes.
//! - **What is kept can be read again:** nothing longer or further than the
//!   reader takes (`is_kept`) is kept at all.

use serde::{Deserialize, Serialize};

/// The longest name kept, in bytes. (The protocol allows about 4,000.)
const NAME_MAX: usize = 128;
/// The longest of the other words: an app's id (awake.rs, `MAX_ID`), a session's
/// (foreign.rs, `LENGTH`), and what a screen says of itself.
const APP_MAX: usize = 255;
const WORD_MAX: usize = 64;
/// The sessions known of one app.
pub const SESSIONS: usize = 16;
/// The places of one app, those of its open windows included, and of all.
pub const AN_APP: usize = 64;
pub const ALL: usize = 500;
/// The furthest a kept coordinate may be from the origin, and the longest side:
/// far past any screen, and far from where sums would overflow.
const FAR: i32 = 1 << 20;

/// Whose a session is: the app that its sandbox or its unit names, never what
/// a program says of itself. The person's programs in no app's unit are one.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Owner(pub Option<String>);

/// Which screen: by what it says of itself, and where it is plugged in. Two
/// may say the same, and one may say nothing: then the connector decides.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Screen {
    pub connector: String,
    pub maker: String,
    pub model: String,
    pub serial: String,
}

/// x, y, width and height, in points.
pub type Rect = [i32; 4];

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Place {
    /// None: it was never of a size of its own (maximized from its start).
    pub rect: Option<Rect>,
    /// The room for windows that it was in.
    pub room: Rect,
    pub is_maximized: bool,
    pub is_fullscreen: bool,
    pub screen: Screen,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Known {
    pub app: Owner,
    pub session: String,
    pub name: String,
    /// When it was used last, as a count.
    pub used: u64,
    pub place: Place,
}

impl Known {
    fn is(&self, app: &Owner, session: &str, name: &str) -> bool {
        self.name == name && self.of(app, session)
    }

    fn of(&self, app: &Owner, session: &str) -> bool {
        self.session == session && self.app == *app
    }

    fn is_sane(&self) -> bool {
        is_kept(&self.app, &self.session, &self.name, &self.place)
    }
}

/// Whether a window of these words and this place may be kept, and used as it
/// was read from the disk.
pub fn is_kept(app: &Owner, session: &str, name: &str, place: &Place) -> bool {
    let far = |v: &i32| (-FAR..=FAR).contains(v);
    let sane = |r: &Rect| r.iter().all(far) && r[2] >= 0 && r[3] >= 0;
    let Place { rect, room, screen, .. } = place;
    name.len() <= NAME_MAX
        && app.0.as_ref().is_none_or(|id| id.len() <= APP_MAX)
        && [session, &screen.connector, &screen.maker, &screen.model, &screen.serial].iter().all(|w| w.len() <= WORD_MAX)
        && sane(room)
        && rect.as_ref().is_none_or(|r| sane(r) && r[2] > 0 && r[3] > 0)
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Places {
    all: Vec<Known>,
    /// The last use counted.
    last: u64,
}

impl Places {
    /// Those read from the disk: what is not sane is left out, and the shares
    /// hold for the rest.
    pub fn from_disk(mut all: Vec<Known>) -> Self {
        all.retain(Known::is_sane);
        all.sort_by_key(|k| k.used);
        all.drain(..all.len().saturating_sub(ALL));
        // Counted anew: whatever number a file says, the next one is above it.
        let mut places = Places::default();
        for k in all {
            places.put(k, true, |_| false);
        }
        places
    }

    pub fn all(&self) -> &[Known] {
        &self.all
    }

    pub fn knows(&self, app: &Owner, session: &str) -> bool {
        self.all.iter().any(|k| k.of(app, session))
    }

    pub fn get(&self, app: &Owner, session: &str, name: &str) -> Option<&Place> {
        self.all.iter().find(|k| k.is(app, session, name)).map(|k| &k.place)
    }

    /// Kept, if there is room; its number is given here. `is_used`: it opens or
    /// closes, so it is the one used last also where it has not changed.
    /// `is_open`: whether a place's window is open. Whether anything changed.
    pub fn put(&mut self, mut new: Known, is_used: bool, is_open: impl Fn(&Known) -> bool) -> bool {
        if !new.is_sane() {
            return false;
        }
        let there = self.all.iter().position(|k| k.is(&new.app, &new.session, &new.name));
        if let Some(k) = there.map(|n| &self.all[n])
            && k.place == new.place
            && (!is_used || k.used == self.last)
        {
            return false;
        }
        if there.is_none() && !self.make_room(&new.app, &new.session, is_open) {
            return false;
        }
        self.last += 1;
        new.used = self.last;
        match there {
            Some(n) => self.all[n] = new,
            None => self.all.push(new),
        }
        true
    }

    /// Room for one more window of a session: whether there is. Nothing goes
    /// where there is none.
    fn make_room(&mut self, app: &Owner, session: &str, is_open: impl Fn(&Known) -> bool) -> bool {
        // Each session of the app: its last use, and whether it has an open window.
        let mut sessions: Vec<(&str, u64, bool)> = Vec::new();
        for k in self.all.iter().filter(|k| k.app == *app) {
            match sessions.iter_mut().find(|(id, ..)| *id == k.session) {
                Some((_, used, is_in_use)) => (*used, *is_in_use) = (k.used.max(*used), *is_in_use || is_open(k)),
                None => sessions.push((&k.session, k.used, is_open(k))),
            }
        }
        if sessions.len() >= SESSIONS && !sessions.iter().any(|(id, ..)| *id == session) {
            let oldest = sessions.iter().filter(|(.., is_in_use)| !is_in_use).min_by_key(|(_, used, _)| *used);
            let Some(oldest) = oldest.map(|(id, ..)| (*id).to_string()) else { return false };
            return self.forget_session(app, &oldest);
        }
        let its = self.all.iter().filter(|k| k.app == *app).count();
        let is_its_share_full = its >= AN_APP;
        if !is_its_share_full && self.all.len() < ALL {
            return true;
        }
        let goes = |k: &Known| (!is_its_share_full || k.app == *app) && !is_open(k);
        let oldest = (0..self.all.len()).filter(|n| goes(&self.all[*n])).min_by_key(|n| self.all[*n].used);
        oldest.map(|n| self.all.remove(n)).is_some()
    }

    /// Whether there was one.
    pub fn forget(&mut self, app: &Owner, session: &str, name: &str) -> bool {
        self.drop_those(|k| k.is(app, session, name))
    }

    pub fn forget_session(&mut self, app: &Owner, session: &str) -> bool {
        self.drop_those(|k| k.of(app, session))
    }

    fn drop_those(&mut self, goes: impl Fn(&Known) -> bool) -> bool {
        let before = self.all.len();
        self.all.retain(|k| !goes(k));
        self.all.len() != before
    }

    /// Under a name that is too long it is kept no more.
    pub fn rename(&mut self, app: &Owner, session: &str, from: &str, to: &str) -> bool {
        if to.len() > NAME_MAX {
            return self.forget(app, session, from);
        }
        let Some(k) = self.all.iter_mut().find(|k| k.is(app, session, from)) else { return false };
        k.name = to.to_string();
        true
    }
}

/// As many as are kept, each as long as it may be: the longest file there is
/// (record.rs).
#[cfg(test)]
pub fn longest() -> Places {
    let word = |n: usize| "\u{1}".repeat(n);
    let screen = Screen { connector: word(WORD_MAX), maker: word(WORD_MAX), model: word(WORD_MAX), serial: word(WORD_MAX) };
    let place = Place { rect: Some([-FAR, -FAR, FAR, FAR]), room: [-FAR, -FAR, FAR, FAR], is_maximized: false, is_fullscreen: false, screen };
    let known = |n: usize| Known {
        app: Owner(Some(format!("{:0>w$}", n / AN_APP, w = 3) + &word(APP_MAX - 3))),
        session: word(WORD_MAX),
        name: format!("{n:03}") + &word(NAME_MAX - 3),
        used: u64::MAX - ALL as u64 + n as u64,
        place: place.clone(),
    };
    let all: Vec<Known> = (0..ALL).map(known).collect();
    assert!(all.iter().all(Known::is_sane));
    Places { all, last: u64::MAX }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app(id: &str) -> Owner {
        Owner(Some(id.into()))
    }

    fn at(x: i32) -> Place {
        Place { rect: Some([x, 0, 100, 100]), room: [0, 30, 1280, 770], is_maximized: false, is_fullscreen: false, screen: Screen::default() }
    }

    fn known(a: &Owner, session: &str, name: &str, place: Place) -> Known {
        Known { app: a.clone(), session: session.into(), name: name.into(), used: 0, place }
    }

    /// A window opened and closed again, at `x`.
    fn closed(p: &mut Places, a: &Owner, session: &str, name: &str, x: i32) -> bool {
        p.put(known(a, session, name, at(x)), true, |_| false)
    }

    fn names<'a>(p: &'a Places, a: &Owner) -> Vec<&'a str> {
        p.all().iter().filter(|k| k.app == *a).map(|k| k.name.as_str()).collect()
    }

    #[test]
    fn a_place_is_found_by_its_app_its_session_and_its_name_together() {
        let (a, b, none) = (app("a"), app("b"), Owner(None));
        let mut p = Places::default();
        assert!(closed(&mut p, &a, "s", "w", 1));
        assert_eq!(p.get(&a, "s", "w"), Some(&at(1)));
        for (who, session, name) in [(&b, "s", "w"), (&none, "s", "w"), (&a, "t", "w"), (&a, "s", "v")] {
            assert_eq!(p.get(who, session, name), None, "{who:?} {session} {name}");
        }
        assert!(p.knows(&a, "s") && !p.knows(&b, "s") && !p.knows(&a, "t"));
        // The same again is no change; another place is.
        assert!(!p.put(known(&a, "s", "w", at(1)), false, |_| true));
        assert!(p.put(known(&a, "s", "w", at(2)), false, |_| true));
        assert_eq!((p.all().len(), p.get(&a, "s", "w")), (1, Some(&at(2))));
    }

    #[test]
    fn a_name_is_changed_and_forgotten() {
        let a = app("a");
        let mut p = Places::default();
        for (n, name) in ["one", "two"].iter().enumerate() {
            closed(&mut p, &a, "s", name, n as i32);
        }
        closed(&mut p, &a, "t", "one", 9);
        assert!(p.rename(&a, "s", "one", "three") && !p.rename(&a, "s", "one", "four"));
        assert_eq!((p.get(&a, "s", "one"), p.get(&a, "s", "three")), (None, Some(&at(0))));
        let long = "x".repeat(NAME_MAX + 1);
        assert!(p.rename(&a, "s", "two", &long) && !p.rename(&a, "s", "two", "two"));
        assert_eq!((p.get(&a, "s", "two"), p.get(&a, "s", &long)), (None, None));
        closed(&mut p, &a, "s", "four", 4);
        assert!(p.forget(&a, "s", "three") && !p.forget(&a, "s", "three"));
        assert!(p.forget_session(&a, "s") && !p.knows(&a, "s"));
        assert_eq!(p.get(&a, "t", "one"), Some(&at(9)));
    }

    #[test]
    fn an_app_that_fills_its_share_loses_the_window_it_used_longest_ago() {
        let (a, b) = (app("a"), app("b"));
        let mut p = Places::default();
        closed(&mut p, &b, "s", "old", 0);
        for n in 0..AN_APP + 3 {
            closed(&mut p, &a, "s", &n.to_string(), 0);
        }
        assert_eq!((names(&p, &a).len(), names(&p, &a)[0], names(&p, &b)), (AN_APP, "3", vec!["old"]));
        // One that closes where it was is the one used last; one that is only looked at is not.
        assert!(closed(&mut p, &a, "s", "3", 0) && !closed(&mut p, &a, "s", "3", 0));
        assert!(!p.put(known(&a, "s", "4", at(0)), false, |_| true));
        closed(&mut p, &a, "s", "new", 0);
        assert!(p.get(&a, "s", "3").is_some() && p.get(&a, "s", "4").is_none());
    }

    #[test]
    fn an_open_window_keeps_its_place_whatever_is_opened_and_closed_after_it() {
        let a = app("a");
        let mut p = Places::default();
        let is_open = |k: &Known| k.name == "main";
        assert!(p.put(known(&a, "s", "main", at(1)), true, is_open));
        for n in 0..3 * AN_APP {
            assert!(p.put(known(&a, "s", &n.to_string(), at(0)), true, is_open));
        }
        assert!(p.put(known(&a, "s", "main", at(2)), false, is_open));
        assert_eq!((p.get(&a, "s", "main"), names(&p, &a).len()), (Some(&at(2)), AN_APP));
        // All of its share are open: one more is not kept, and nothing is touched.
        let kept = p.clone();
        assert!(!p.put(known(&a, "s", "more", at(0)), true, |_| true));
        assert_eq!(p, kept);
    }

    #[test]
    fn an_app_loses_the_session_it_used_longest_ago_without_an_open_window() {
        let a = app("a");
        let mut p = Places::default();
        let is_open = |k: &Known| k.session == "0";
        for n in 0..SESSIONS {
            p.put(known(&a, &n.to_string(), "x", at(0)), true, is_open);
            p.put(known(&a, &n.to_string(), "y", at(0)), true, is_open);
        }
        assert!(p.put(known(&a, "new", "x", at(0)), true, is_open));
        assert!(p.knows(&a, "0") && !p.knows(&a, "1") && p.knows(&a, "2") && p.knows(&a, "new"));
        let kept = p.clone();
        assert!(!p.put(known(&a, "newer", "x", at(0)), true, |_| true));
        assert_eq!(p, kept);
    }

    #[test]
    fn when_all_are_full_the_closed_windows_used_longest_ago_go_one_at_a_time() {
        let mut p = Places::default();
        let all: Vec<(Owner, String)> = (0..ALL).map(|n| (app(&(n / 50).to_string()), n.to_string())).collect();
        // The first app's are open but for one, the second's are closed.
        let is_open = |k: &Known| k.app == app("0") && k.name != "7";
        for (a, name) in &all {
            assert!(p.put(known(a, "s", name, at(0)), true, is_open));
        }
        let new = app("new");
        for n in 0..3 {
            assert!(p.put(known(&new, "s", &n.to_string(), at(0)), true, is_open));
        }
        assert_eq!(p.all().len(), ALL);
        assert_eq!((names(&p, &app("0")).len(), p.get(&app("0"), "s", "7")), (49, None));
        assert_eq!((names(&p, &app("1")).len(), names(&p, &app("1"))[0]), (48, "52"));
        let kept = p.clone();
        assert!(!p.put(known(&new, "s", "more", at(0)), true, |_| true));
        assert_eq!(p, kept);
    }

    /// Whatever is done to them, "changed" is said of another list than before,
    /// and of nothing else.
    #[test]
    fn a_change_is_told_whenever_the_list_is_another() {
        let mut p = Places::default();
        let mut seed = 7u32;
        let mut next = |n: u32| {
            seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12_345);
            (seed >> 16) % n
        };
        let mut told = [0, 0];
        for _ in 0..6000 {
            let (a, session, name) = (app(&next(9).to_string()), next(18).to_string(), next(90).to_string());
            let (x, is_used, open) = (next(2) as i32, next(2) == 0, next(4));
            let before = p.clone();
            let is_changed = p.put(known(&a, &session, &name, at(x)), is_used, |k| k.used % 4 < u64::from(open));
            assert_eq!(is_changed, p.all() != before.all());
            told[usize::from(is_changed)] += 1;
            assert!(p.all().len() <= ALL && names(&p, &a).len() <= AN_APP);
        }
        assert!(told.iter().all(|n| *n > 100), "{told:?}");
    }

    #[test]
    fn what_the_disk_says_is_bounded() {
        let a = app("a");
        let place = |rect: Option<Rect>, room: Rect| Place { rect, room, ..at(0) };
        let of = |name: &str, used: u64, place: Place| Known { used, ..known(&a, "s", name, place) };
        let room = [0, 0, 100, 100];
        let long = "x".repeat(WORD_MAX + 1);
        let mut p = Places::from_disk(vec![
            of("last", u64::MAX, place(Some([1, 1, 1, 1]), room)),
            of("first", 7, place(None, room)),
            of("far", 8, place(Some([i32::MAX, 0, 1, 1]), room)),
            of("negative", 8, place(Some([0, 0, -1, 1]), room)),
            of("empty", 8, place(Some([0, 0, 0, 1]), room)),
            of("room", 8, place(None, [0, 0, i32::MAX, 1])),
            of(&"x".repeat(NAME_MAX + 1), 8, place(None, room)),
            Known { app: app(&"x".repeat(APP_MAX + 1)), ..of("app", 8, at(0)) },
            Known { session: long.clone(), ..of("session", 8, at(0)) },
            of("screen", 8, Place { screen: Screen { serial: long, ..Screen::default() }, ..at(0) }),
        ]);
        let left: Vec<(&str, u64)> = p.all().iter().map(|k| (k.name.as_str(), k.used)).collect();
        assert_eq!(left, [("first", 1), ("last", 2)]);
        closed(&mut p, &a, "s", "next", 0);
        assert_eq!(p.all()[2].used, 3);
        // Of too many, those used last.
        let many = (0..5000).map(|n| Known { app: app(&(n / 100).to_string()), ..of(&n.to_string(), n, at(0)) }).collect();
        let p = Places::from_disk(many);
        assert!(p.all().len() <= ALL && p.all().last().is_some_and(|k| k.name == "4999") && p.all().iter().all(|k| k.name.len() == 4));
    }
}
