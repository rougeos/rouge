//! The app that each person chose for a kind of link (D473): one file a person
//! beside their answers, `<user number>.links.json`, bound to their folder and
//! replaced whole as theirs is. A file of its own, because an image from before
//! it cannot read a field that it does not know, and it goes on with the
//! answers as they are.

use crate::folder::is_uuid;
use crate::messages::{is_scheme, Chosen, Error, Link};
use crate::store::{failed, lock, Store, Unsure};
use rouge_peer::state::{self, SaveError};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// The most kinds of one person, and the most their file holds: of its own, so
/// that no number of choices takes room from their answers' file.
const KINDS_MAX: usize = 256;
const FILE_MAX: usize = 32 << 10;
const VERSION: u32 = 1;

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Choices {
    version: u32,
    folder: String,
    links: BTreeMap<String, Chosen>,
}

impl Choices {
    fn parse(b: &[u8]) -> Result<Choices, String> {
        let c: Choices = serde_json::from_slice(b).map_err(|e| e.to_string())?;
        if c.version != VERSION {
            return Err(format!("version {}", c.version));
        }
        if !is_uuid(&c.folder) || !c.links.iter().all(|(scheme, chosen)| is_scheme(scheme) && chosen.is_one()) {
            return Err("a folder, a kind or an app that is none".into());
        }
        Ok(c)
    }
}

fn link((scheme, chosen): (String, Chosen)) -> Link {
    Link { scheme, chosen }
}

impl Store {
    pub fn read_link(&self, uid: u32, scheme: &str) -> Result<Option<Link>, Error> {
        let mut c = self.with_links(uid, |c, _| Ok(c))?;
        Ok(c.links.remove_entry(scheme).map(link))
    }

    pub fn list_links(&self, uid: u32) -> Result<Vec<Link>, Error> {
        let c = self.with_links(uid, |c, _| Ok(c))?;
        Ok(c.links.into_iter().map(link).collect())
    }

    pub fn save_link(&self, uid: u32, scheme: String, chosen: Chosen, is_there: &dyn Fn() -> bool) -> Result<Link, Error> {
        self.with_links(uid, |mut c, unsure| {
            c.links.insert(scheme.clone(), chosen.clone());
            if c.links.len() > KINDS_MAX || serde_json::to_vec(&c).expect("strings").len() > FILE_MAX {
                return Err(Error::Full);
            }
            self.keep_links(uid, &c, unsure, is_there)
        })?;
        Ok(Link { scheme, chosen })
    }

    pub fn forget_link(&self, uid: u32, scheme: &str, is_there: &dyn Fn() -> bool) -> Result<(), Error> {
        self.with_links(uid, |mut c, unsure| match c.links.remove(scheme) {
            Some(_) => self.keep_links(uid, &c, unsure, is_there),
            None => Ok(()),
        })
    }

    /// Every kind that leads to this app, whatever its source and install.
    pub fn forget_links_to(&self, uid: u32, app: &str, is_there: &dyn Fn() -> bool) -> Result<(), Error> {
        self.with_links(uid, |mut c, unsure| {
            let before = c.links.len();
            c.links.retain(|_, chosen| chosen.id != app);
            if c.links.len() == before {
                return Ok(());
            }
            self.keep_links(uid, &c, unsure, is_there)
        })
    }

    /// The person's choices as they are on the disk, for the folder they have
    /// now, under their lock. Those of an earlier account are nobody's.
    fn with_links<T>(&self, uid: u32, call: impl FnOnce(Choices, &mut Unsure) -> Result<T, Error>) -> Result<T, Error> {
        let person = lock(&self.people).entry(uid).or_default().clone();
        let mut unsure = lock(&person);
        let folder = self.open(uid, &mut unsure)?;
        let kept = state::load(&self.dir, &format!("{uid}.links.json"), FILE_MAX)
            .map_err(|e| e.to_string())
            .and_then(|b| b.map(|b| Choices::parse(&b)).transpose())
            .map_err(|e| failed(&format!("uid {uid}: the chosen links"), e))?;
        let choices = kept.filter(|c| c.folder == folder).unwrap_or_else(|| Choices { version: VERSION, folder, links: BTreeMap::new() });
        call(choices, &mut unsure)
    }

    fn keep_links(&self, uid: u32, c: &Choices, unsure: &mut Unsure, is_there: &dyn Fn() -> bool) -> Result<(), Error> {
        if !is_there() {
            return Err(Error::Failed);
        }
        let bytes = serde_json::to_vec(c).expect("strings");
        state::save(&self.dir, &format!("{uid}.links.json"), &bytes, FILE_MAX).map_err(|e| {
            *unsure = matches!(e, SaveError::Unsure(_));
            failed("the chosen links", e)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::folder::tests::{sys, ONE, TWO};
    use crate::messages::{Answer, Origin};
    use crate::store::tests::{again, store, there, ANN, BOB};

    const A: &str = "org.example.A";
    const BANK: &str = "org.example.Bank";

    fn app(id: &str, installation: &str) -> Chosen {
        Chosen { id: id.into(), source: "flathub".into(), installation: Some(installation.into()) }
    }

    fn save(s: &Store, uid: u32, scheme: &str, chosen: Chosen) -> Result<(), Error> {
        s.save_link(uid, scheme.into(), chosen, &there).map(|_| ())
    }

    fn of(s: &Store, uid: u32, scheme: &str) -> Option<Chosen> {
        s.read_link(uid, scheme).unwrap().map(|l| l.chosen)
    }

    /// The person says yes to A for `a-link://`. An update of A declares
    /// `bank://` too, which the bank's app declares and nobody was asked about:
    /// the yes says nothing of it.
    #[test]
    fn a_yes_for_one_kind_hands_no_other_kind_to_the_app() {
        let s = store("bank");
        assert_eq!(of(&s, ANN, "a-link"), None);
        save(&s, ANN, "a-link", app(A, "1-1")).unwrap();
        assert_eq!(of(&again(&s), ANN, "a-link"), Some(app(A, "1-1")));
        assert_eq!(of(&s, ANN, "bank"), None);
        save(&s, ANN, "bank", app(BANK, "2-1")).unwrap();
        assert_eq!((of(&s, ANN, "a-link"), of(&s, ANN, "bank")), (Some(app(A, "1-1")), Some(app(BANK, "2-1"))));
        // One app a kind: another choice takes its place.
        save(&s, ANN, "bank", app(A, "1-1")).unwrap();
        assert_eq!(of(&s, ANN, "bank"), Some(app(A, "1-1")));
        assert_eq!(s.list_links(ANN).unwrap().iter().map(|l| l.scheme.as_str()).collect::<Vec<_>>(), ["a-link", "bank"]);
        assert_eq!(of(&s, BOB, "bank"), None);
        s.forget_link(ANN, "bank", &there).unwrap();
        s.forget_link(ANN, "bank", &there).unwrap();
        assert_eq!((of(&s, ANN, "bank"), of(&s, ANN, "a-link")), (None, Some(app(A, "1-1"))));
    }

    /// A is removed and installed again: the choice goes with `Forget`, and one
    /// that no `Forget` took names the install that is gone.
    #[test]
    fn a_choice_does_not_outlive_the_apps_removal() {
        let s = store("removed");
        save(&s, ANN, "a-link", app(A, "1-1")).unwrap();
        save(&s, ANN, "a-too", app(A, "1-1")).unwrap();
        save(&s, ANN, "bank", app(BANK, "2-1")).unwrap();
        s.forget(ANN, A, &there).unwrap();
        assert_eq!(s.list_links(ANN).unwrap().len(), 1);
        assert_eq!((of(&s, ANN, "a-link"), of(&s, ANN, "bank")), (None, Some(app(BANK, "2-1"))));
        save(&s, ANN, "a-link", app(A, "1-2")).unwrap();
        assert_eq!(of(&s, ANN, "a-link"), Some(app(A, "1-2")));
        // The first start of another install drops the answers and leaves the
        // choice, which the reader holds against `Links`.
        let about = crate::messages::Asked { installation: "1-3".into(), commit: "a".repeat(64) };
        let files = [Answer { word: "files".into(), yes: true }];
        s.save(ANN, A, Origin::First, &files, None, Some(about), &there).unwrap();
        assert_eq!(of(&s, ANN, "a-link"), Some(app(A, "1-2")));
    }

    /// The answers' file is as it was before there were links: an older image
    /// reads it, and does not look at the other.
    #[test]
    fn the_answers_file_holds_no_link() {
        let s = store("apart");
        s.save(ANN, A, Origin::Alone, &[Answer { word: "notifications".into(), yes: true }], None, None, &there).unwrap();
        let answers = || std::fs::read_to_string(s.dir.join("1000.json")).unwrap();
        let before = answers();
        save(&s, ANN, "a-link", app(A, "1-1")).unwrap();
        assert_eq!(answers(), before);
        assert_eq!(
            std::fs::read_to_string(s.dir.join("1000.links.json")).unwrap(),
            format!(r#"{{"version":1,"folder":"{ONE}","links":{{"a-link":{{"id":"{A}","source":"flathub","installation":"1-1"}}}}}}"#)
        );
    }

    /// A damaged file costs the links alone, and `Forget` still drops the
    /// answers.
    #[test]
    fn a_links_file_that_cannot_be_read_is_left() {
        let s = store("links-damaged");
        let file = s.dir.join("1000.links.json");
        for bad in ["{", &format!(r#"{{"version":2,"folder":"{ONE}","links":{{}}}}"#), &format!(r#"{{"version":1,"folder":"{ONE}","links":{{"X":{{"id":"a.b","source":"s"}}}}}}"#)] {
            s.save(ANN, A, Origin::Alone, &[Answer { word: "notifications".into(), yes: true }], None, None, &there).ok();
            std::fs::write(&file, bad).unwrap();
            assert_eq!(s.list_links(ANN), Err(Error::Failed), "{bad}");
            assert_eq!(save(&s, ANN, "a-link", app(A, "1-1")), Err(Error::Failed));
            assert_eq!(s.forget(ANN, A, &there), Err(Error::Failed));
            assert_eq!(s.read(ANN, None).unwrap().0, []);
            assert_eq!(std::fs::read_to_string(&file).unwrap(), bad);
        }
    }

    #[test]
    fn an_earlier_accounts_choices_are_nobodys_and_go_with_it() {
        let s = store("links-account");
        save(&s, ANN, "bank", app(BANK, "2-1")).unwrap();
        assert_eq!(s.save_link(ANN, "x2".into(), app(A, "1-1"), &|| false), Err(Error::Failed));
        sys(&s.folders.sys, &[(TWO, TWO, "dm-1", Some("home-ann"))]);
        assert_eq!(s.list_links(ANN), Ok(vec![]));
        sys(&s.folders.sys, &[]);
        assert_eq!(s.read_link(ANN, "bank"), Err(Error::Failed));
        // An account that is gone.
        std::fs::write(s.dir.join("1002.links.json"), "x").unwrap();
        let s = again(&s);
        sys(&s.folders.sys, &[(ONE, ONE, "dm-1", Some("home-ann"))]);
        s.list_links(ANN).unwrap();
        assert!(!s.dir.join("1002.links.json").exists() && s.dir.join("1000.links.json").exists());
    }

    #[test]
    fn a_full_list_refuses_a_new_kind_and_nothing_else() {
        for (name, id, most) in [("kinds", A.to_string(), KINDS_MAX), ("bytes", format!("a.{}", "x".repeat(253)), 0)] {
            let s = store(name);
            let mut n = 0;
            while save(&s, ANN, &format!("k{n:03}"), app(&id, "1-1")).is_ok() {
                n += 1;
            }
            assert_eq!(save(&s, ANN, "other", app(&id, "1-1")), Err(Error::Full));
            if most > 0 {
                assert_eq!(n, most, "{name}");
            } else {
                assert!((50..KINDS_MAX).contains(&n), "{n}");
                assert!(std::fs::metadata(s.dir.join("1000.links.json")).unwrap().len() <= FILE_MAX as u64);
            }
            save(&s, ANN, "k000", app(&id, "1-1")).unwrap();
            s.forget_link(ANN, "k000", &there).unwrap();
            save(&s, ANN, "other", app(&id, "1-1")).unwrap();
            // The answers have their own room.
            s.save(ANN, A, Origin::Alone, &[Answer { word: "notifications".into(), yes: true }], None, None, &there).unwrap();
        }
    }
}
