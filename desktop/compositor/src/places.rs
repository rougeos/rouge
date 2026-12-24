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
//! - **A share each** (`AN_APP`, `SESSIONS`): an app that fills its own loses its
//!   oldest, by when the window was opened last. When all are full (`ALL`), the
//!   app that was used longest ago loses all its places, one with open windows
//!   last. So an app cannot see from its own that others have opened windows.

use serde::{Deserialize, Serialize};

/// The longest name kept, in bytes. (The protocol allows about 4,000.)
pub const NAME_MAX: usize = 128;
/// The sessions known of one app.
pub const SESSIONS: usize = 16;
/// The places of one app, those of its open windows included, and of all.
const AN_APP: usize = 64;
const ALL: usize = 500;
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
    /// When it was opened last, as a count (`Places::next_use`).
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

    /// Whether it may be used as it was read from the disk.
    fn is_sane(&self) -> bool {
        let far = |v: &i32| (-FAR..=FAR).contains(v);
        let sane = |r: &Rect| r.iter().all(far) && r[2] >= 0 && r[3] >= 0;
        self.name.len() <= NAME_MAX && sane(&self.place.room) && self.place.rect.as_ref().is_none_or(|r| sane(r) && r[2] > 0 && r[3] > 0)
    }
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
        // Counted anew: whatever number a file says, the next one is above it.
        all.sort_by_key(|k| k.used);
        let mut places = Places::default();
        for mut k in all {
            k.used = places.next_use();
            places.put(k, |_| false);
        }
        places
    }

    pub fn all(&self) -> &[Known] {
        &self.all
    }

    /// A window is opened: its number.
    pub fn next_use(&mut self) -> u64 {
        self.last += 1;
        self.last
    }

    pub fn knows(&self, app: &Owner, session: &str) -> bool {
        self.all.iter().any(|k| k.of(app, session))
    }

    pub fn get(&self, app: &Owner, session: &str, name: &str) -> Option<&Place> {
        self.all.iter().find(|k| k.is(app, session, name)).map(|k| &k.place)
    }

    /// Kept, in the shares there are. `is_open`: whether an app has a window
    /// open now. Whether anything changed.
    pub fn put(&mut self, known: Known, is_open: impl Fn(&Owner) -> bool) -> bool {
        let app = known.app.clone();
        match self.all.iter_mut().find(|k| k.is(&known.app, &known.session, &known.name)) {
            Some(k) if *k == known => return false,
            Some(k) => {
                *k = known;
                return true;
            }
            None => {}
        }
        // One that would go again at once changes nothing.
        let new = (known.session.clone(), known.name.clone());
        self.all.push(known);
        let before = self.all.len();
        self.make_room(&app, is_open);
        self.all.len() == before || self.get(&app, &new.0, &new.1).is_some()
    }

    fn make_room(&mut self, app: &Owner, is_open: impl Fn(&Owner) -> bool) {
        while self.all.iter().filter(|k| k.app == *app).count() > AN_APP {
            let Some(n) = (0..self.all.len()).filter(|n| self.all[*n].app == *app).min_by_key(|n| self.all[*n].used) else { break };
            self.all.remove(n);
        }
        loop {
            // Each session of the app, with its last use.
            let mut sessions: Vec<(&str, u64)> = Vec::new();
            for k in self.all.iter().filter(|k| k.app == *app) {
                match sessions.iter_mut().find(|(id, _)| *id == k.session) {
                    Some((_, used)) => *used = k.used.max(*used),
                    None => sessions.push((&k.session, k.used)),
                }
            }
            if sessions.len() <= SESSIONS {
                break;
            }
            let Some(oldest) = sessions.iter().min_by_key(|(_, used)| *used).map(|(id, _)| (*id).to_string()) else { break };
            self.all.retain(|k| !k.of(app, &oldest));
        }
        while self.all.len() > ALL {
            let last_use = |app: &Owner| self.all.iter().filter(|k| k.app == *app).map(|k| k.used).max();
            let Some(oldest) = self.all.iter().map(|k| &k.app).min_by_key(|a| (is_open(a), last_use(a))).cloned() else { break };
            self.all.retain(|k| k.app != oldest);
        }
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

    pub fn rename(&mut self, app: &Owner, session: &str, from: &str, to: &str) -> bool {
        let Some(k) = self.all.iter_mut().find(|k| k.is(app, session, from)) else { return false };
        k.name = to.to_string();
        true
    }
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

    /// A window opened now, at `x`.
    fn opened(p: &mut Places, a: &Owner, session: &str, name: &str, x: i32) -> bool {
        let used = p.next_use();
        p.put(Known { app: a.clone(), session: session.into(), name: name.into(), used, place: at(x) }, |_| false)
    }

    #[test]
    fn a_place_is_found_by_its_app_its_session_and_its_name_together() {
        let (a, b, none) = (app("a"), app("b"), Owner(None));
        let mut p = Places::default();
        assert!(opened(&mut p, &a, "s", "w", 1));
        assert_eq!(p.get(&a, "s", "w"), Some(&at(1)));
        for (who, session, name) in [(&b, "s", "w"), (&none, "s", "w"), (&a, "t", "w"), (&a, "s", "v")] {
            assert_eq!(p.get(who, session, name), None, "{who:?} {session} {name}");
        }
        assert!(p.knows(&a, "s") && !p.knows(&b, "s") && !p.knows(&a, "t"));
        // The same again is no change; another place is.
        let same = p.all()[0].clone();
        assert!(!p.put(same.clone(), |_| false));
        assert!(p.put(Known { place: at(2), ..same }, |_| false));
        assert_eq!((p.all().len(), p.get(&a, "s", "w")), (1, Some(&at(2))));
    }

    #[test]
    fn a_name_is_changed_and_forgotten() {
        let a = app("a");
        let mut p = Places::default();
        for (n, name) in ["one", "two"].iter().enumerate() {
            opened(&mut p, &a, "s", name, n as i32);
        }
        opened(&mut p, &a, "t", "one", 9);
        assert!(p.rename(&a, "s", "one", "three") && !p.rename(&a, "s", "one", "four"));
        assert_eq!((p.get(&a, "s", "one"), p.get(&a, "s", "three")), (None, Some(&at(0))));
        assert!(p.forget(&a, "s", "three") && !p.forget(&a, "s", "three"));
        assert!(p.forget_session(&a, "s") && !p.knows(&a, "s"));
        assert_eq!(p.get(&a, "t", "one"), Some(&at(9)));
    }

    #[test]
    fn an_app_that_fills_its_share_loses_its_own_oldest() {
        let (a, b) = (app("a"), app("b"));
        let mut p = Places::default();
        opened(&mut p, &b, "s", "old", 0);
        for n in 0..AN_APP + 3 {
            opened(&mut p, &a, "s", &n.to_string(), n as i32);
        }
        let its: Vec<&str> = p.all().iter().filter(|k| k.app == a).map(|k| k.name.as_str()).collect();
        assert_eq!((its.len(), its[0]), (AN_APP, "3"));
        assert!(p.knows(&b, "s"));
        // An open window that has lost its place does not take another's again.
        let kept = p.clone();
        assert!(!p.put(Known { app: a.clone(), session: "s".into(), name: "0".into(), used: 2, place: at(5) }, |_| true));
        assert_eq!(p, kept);
        // Its sessions: the one used longest ago, whole.
        let mut p = Places::default();
        for n in 0..=SESSIONS {
            opened(&mut p, &a, &n.to_string(), "x", 0);
            if n == 1 {
                opened(&mut p, &a, "0", "y", 0);
            }
        }
        assert!(p.knows(&a, "0") && !p.knows(&a, "1") && p.knows(&a, "2"));
    }

    #[test]
    fn when_all_are_full_the_app_used_longest_ago_goes_and_an_open_one_last() {
        let ids: Vec<Owner> = (0..9).map(|n| app(&n.to_string())).collect();
        let fill = |is_open: &dyn Fn(&Owner) -> bool| {
            let mut p = Places::default();
            for a in &ids {
                for n in 0..AN_APP {
                    let used = p.next_use();
                    p.put(Known { app: a.clone(), session: "s".into(), name: n.to_string(), used, place: at(0) }, is_open);
                }
            }
            p
        };
        // 9 times 64 is 576: the first two go, whole.
        let p = fill(&|_| false);
        assert!(p.all().len() <= ALL);
        let left: Vec<bool> = ids.iter().map(|a| p.knows(a, "s")).collect();
        assert_eq!(left, [false, false, true, true, true, true, true, true, true]);
        assert!(ids[2..].iter().all(|a| p.all().iter().filter(|k| k.app == *a).count() == AN_APP));
        let p = fill(&|a| *a == ids[0]);
        assert!(p.knows(&ids[0], "s") && !p.knows(&ids[1], "s"));
    }

    #[test]
    fn what_the_disk_says_is_bounded() {
        let known = |name: &str, used: u64, rect: Option<Rect>, room: Rect| Known {
            app: app("a"),
            session: "s".into(),
            name: name.into(),
            used,
            place: Place { rect, room, ..at(0) },
        };
        let room = [0, 0, 100, 100];
        let mut p = Places::from_disk(vec![
            known("last", u64::MAX, Some([1, 1, 1, 1]), room),
            known("first", 7, None, room),
            known("far", 8, Some([i32::MAX, 0, 1, 1]), room),
            known("negative", 8, Some([0, 0, -1, 1]), room),
            known("empty", 8, Some([0, 0, 0, 1]), room),
            known("room", 8, None, [0, 0, i32::MAX, 1]),
            known(&"x".repeat(NAME_MAX + 1), 8, None, room),
        ]);
        let names: Vec<(&str, u64)> = p.all().iter().map(|k| (k.name.as_str(), k.used)).collect();
        assert_eq!(names, [("first", 1), ("last", 2)]);
        assert_eq!(p.next_use(), 3);
        let many = (0..5000).map(|n| Known { app: app(&(n / 100).to_string()), ..known(&n.to_string(), n, None, room) }).collect();
        assert!(Places::from_disk(many).all().len() <= ALL);
    }
}
