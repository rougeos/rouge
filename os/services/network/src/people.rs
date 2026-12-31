// SPDX-License-Identifier: GPL-3.0-only
//! What is kept of each account, in one small file of the machine area: whether
//! it has Wi-Fi off (D462; one that is not in it has it on), and which networks
//! it saved first (D465; one that is not in it was saved by nobody knows whom).
//!
//! An account is its number and the folder it has now (folder.rs), so that one
//! that is made later under the same number does not find the choice of the
//! first.

use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::path::PathBuf;

use rouge_peer::state;
use serde::{Deserialize, Serialize};

use crate::folder::{Account as Found, Folders};

const FILE: &str = "people.json";
/// 300 networks take 30 KiB.
const MAX: usize = 128 << 10;

#[derive(Clone, Debug, Deserialize, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Account {
    number: u32,
    folder: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
#[serde(deny_unknown_fields)]
struct Kept {
    off: BTreeSet<Account>,
    /// By the network's name in the interface, which is never given again.
    saved: BTreeMap<String, Account>,
}

pub struct People {
    place: PathBuf,
    folders: Folders,
    kept: Kept,
    /// The file says that too.
    is_written: bool,
    /// Whose choice Wi-Fi was set to last. Not kept: at a start it is not known
    /// what has become of the switch since.
    last: Option<Account>,
}

impl People {
    /// As it was kept. A file that cannot be read stops nothing: everybody has
    /// Wi-Fi on then, no network is anybody's, and the next change writes a new
    /// file.
    pub fn new(place: PathBuf, folders: Folders) -> People {
        // What an interrupted save left.
        for left in std::fs::read_dir(&place).into_iter().flatten().flatten() {
            if left.file_name().as_encoded_bytes().starts_with(b".") {
                let _ = std::fs::remove_file(left.path());
            }
        }
        let read = |bytes: Vec<u8>| serde_json::from_slice(&bytes).map_err(io::Error::other);
        let kept = state::load(&place, FILE, MAX).and_then(|b| b.map_or(Ok(Kept::default()), read)).unwrap_or_else(|e| {
            rouge_peer::log!("rouge-network: what is kept of each account cannot be read, so nothing: {e}");
            Kept::default()
        });
        let mut people = People { place, folders, kept, is_written: true, last: None };
        people.drop_gone();
        people
    }

    /// The account of somebody who is signed in.
    pub fn account(&self, number: u32) -> io::Result<Account> {
        Ok(Account { number, folder: self.folders.uuid(number)? })
    }

    pub fn is_last(&self, account: &Account) -> bool {
        self.last.as_ref() == Some(account)
    }

    /// Wi-Fi is about to be set for somebody else: until that is done it is as
    /// nobody left it.
    pub fn nobody(&mut self) {
        self.last = None;
    }

    pub fn is_on(&self, account: &Account) -> bool {
        !self.kept.off.contains(account)
    }

    /// This one is at the screen, with Wi-Fi so: its choice from now on. An
    /// earlier account with its number is gone.
    pub fn set(&mut self, account: Account, is_on: bool) {
        let mut kept = self.kept.clone();
        kept.off.retain(|a| a.number != account.number);
        kept.saved.retain(|_, a| a.number != account.number || *a == account);
        if !is_on {
            kept.off.insert(account.clone());
        }
        self.last = Some(account);
        self.keep(kept);
    }

    /// Who saved this network first.
    pub fn saved_by(&self, network: &str) -> Option<&Account> {
        self.kept.saved.get(network)
    }

    /// This one is about to save a new network. `is_there`: whether there is one
    /// of that name. What is written of those that are gone goes with this, and
    /// not when one is forgotten: a cut can bring that network back, and it is
    /// still theirs then.
    pub fn save(&mut self, network: String, account: Account, is_there: impl Fn(&str) -> bool) {
        let mut kept = self.kept.clone();
        kept.saved.retain(|network, _| is_there(network));
        kept.saved.insert(network, account);
        self.keep(kept);
    }

    /// Accounts that are gone leave nothing. Only what the account service says
    /// is gone, and never what it does not answer for.
    pub fn drop_gone(&mut self) {
        let mut kept = self.kept.clone();
        let numbers: BTreeSet<u32> = kept.off.iter().chain(kept.saved.values()).map(|a| a.number).collect();
        for number in numbers {
            match self.folders.account(number) {
                Ok(Found::Named(_)) => {}
                Ok(Found::Gone) => {
                    kept.off.retain(|a| a.number != number);
                    kept.saved.retain(|_, a| a.number != number);
                }
                // Nor the others: each question may take 2 s.
                Err(_) => break,
            }
        }
        self.keep(kept);
    }

    /// In memory in any case: where it cannot be written it holds until the
    /// service ends, and each later call tries to write it again.
    fn keep(&mut self, kept: Kept) {
        if kept == self.kept && self.is_written {
            return;
        }
        self.kept = kept;
        let text = serde_json::to_vec(&self.kept).expect("numbers and strings");
        let written = state::save(&self.place, FILE, &text, MAX);
        let was_written = std::mem::replace(&mut self.is_written, written.is_ok());
        // Once, and not at each call.
        if let (Err(e), true) = (written, was_written) {
            rouge_peer::log!("rouge-network: what is kept of each account is not written: {e}");
        }
    }
}

#[cfg(test)]
pub mod tests {
    use std::path::Path;

    use super::*;
    use crate::folder::tests::{ONE, TWO, accounts, sys};

    pub const ANN: u32 = 1000;
    pub const BOB: u32 = 1001;

    /// Ann and Bob, both signed in.
    pub fn people(name: &str) -> (PathBuf, impl Fn() -> Folders) {
        let at = std::env::temp_dir().join(format!("rouge-network-people-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&at);
        std::fs::create_dir_all(at.join("state")).unwrap();
        accounts(&at.join("accounts"), &[(ANN, "ann"), (BOB, "bob")]);
        sys(&at.join("sys"), &[(ONE, ONE, "dm-1", Some("home-ann")), (TWO, TWO, "dm-2", Some("home-bob"))]);
        let from = at.clone();
        (at, move || Folders { accounts: from.join("accounts"), sys: from.join("sys") })
    }

    fn is_on(people: &People, number: u32) -> bool {
        people.is_on(&people.account(number).unwrap())
    }

    fn text(at: &Path) -> String {
        std::fs::read_to_string(at.join("state").join(FILE)).unwrap()
    }

    #[test]
    fn each_account_has_its_own_choice_and_it_is_kept() {
        let (at, folders) = people("own");
        let place = at.join("state");
        let mut people = People::new(place.clone(), folders());
        assert!(is_on(&people, ANN) && is_on(&people, BOB));
        let ann = people.account(ANN).unwrap();
        people.set(ann.clone(), false);
        assert!(!is_on(&people, ANN) && is_on(&people, BOB) && people.is_last(&ann));
        people.nobody();
        assert!(!is_on(&people, ANN) && !people.is_last(&ann));
        people.set(ann.clone(), false);
        // What a save that was cut off left is taken away.
        std::fs::write(place.join(".people.json.7.0.tmp"), "half").unwrap();
        let mut people = People::new(place.clone(), folders());
        // Her choice; not that Wi-Fi is as she left it.
        assert!(!is_on(&people, ANN) && is_on(&people, BOB) && !people.is_last(&ann));
        let names: Vec<_> = std::fs::read_dir(&place).unwrap().map(|e| e.unwrap().file_name()).collect();
        assert_eq!(names, [FILE]);
        people.set(people.account(BOB).unwrap(), true);
        assert!(!is_on(&people, ANN) && !people.is_last(&ann));
        people.set(ann, true);
        assert!(is_on(&People::new(place, folders()), ANN));
    }

    #[test]
    fn a_network_is_of_the_one_who_saved_it_until_it_is_gone() {
        let (at, folders) = people("saved");
        let mut people = People::new(at.join("state"), folders());
        let (ann, bob) = (people.account(ANN).unwrap(), people.account(BOB).unwrap());
        people.save("aa".into(), ann.clone(), |_| true);
        people.save("bb".into(), bob.clone(), |_| true);
        let mut people = People::new(at.join("state"), folders());
        assert_eq!((people.saved_by("aa"), people.saved_by("bb"), people.saved_by("cc")), (Some(&ann), Some(&bob), None));
        // One that is gone goes with the next that is saved, which is not there
        // yet itself.
        people.save("cc".into(), bob, |network| network == "bb");
        assert_eq!(people.kept.saved.keys().collect::<Vec<_>>(), ["bb", "cc"]);
        assert!(!text(&at).contains(r#""aa""#));
    }

    #[test]
    fn what_could_not_be_written_is_written_later() {
        let (at, folders) = people("full");
        let (place, away) = (at.join("state"), at.join("away"));
        let mut people = People::new(place.clone(), folders());
        let ann = people.account(ANN).unwrap();
        people.set(ann.clone(), false);
        std::fs::rename(&place, &away).unwrap();
        people.set(ann.clone(), true);
        assert!(is_on(&people, ANN));
        std::fs::rename(&away, &place).unwrap();
        assert!(!is_on(&People::new(place.clone(), folders()), ANN));
        // The same choice once more: nothing is new, and it is written.
        people.set(ann, true);
        assert!(is_on(&People::new(place, folders()), ANN));
    }

    #[test]
    fn an_account_that_is_gone_leaves_nothing() {
        let (at, folders) = people("gone");
        let mut people = People::new(at.join("state"), folders());
        let ann = people.account(ANN).unwrap();
        people.set(ann.clone(), false);
        people.save("aa".into(), ann, |_| true);
        let before = text(&at);
        // The account service does not answer: nothing is forgotten.
        std::fs::rename(at.join("accounts"), at.join("away")).unwrap();
        people.drop_gone();
        assert_eq!(text(&at), before);
        accounts(&at.join("accounts"), &[(BOB, "bob")]);
        let none = r#"{"off":[],"saved":{}}"#;
        people.drop_gone();
        assert_eq!(text(&at), none);
        // And at the next start.
        std::fs::write(at.join("state").join(FILE), before).unwrap();
        People::new(at.join("state"), folders());
        assert_eq!(text(&at), none);
    }

    #[test]
    fn another_account_under_the_same_number_finds_nothing() {
        let (at, folders) = people("again");
        let mut people = People::new(at.join("state"), folders());
        let first = people.account(ANN).unwrap();
        people.set(first.clone(), false);
        people.save("aa".into(), first, |_| true);
        sys(&at.join("sys"), &[(TWO, TWO, "dm-1", Some("home-ann"))]);
        let ann = people.account(ANN).unwrap();
        assert!(people.is_on(&ann) && !people.is_last(&ann) && people.saved_by("aa") != Some(&ann));
        // What the first one had goes when she comes to the screen.
        people.set(ann.clone(), true);
        assert!(people.is_last(&ann) && people.kept == Kept::default());
        // Not signed in: it cannot be told who that is.
        sys(&at.join("sys"), &[]);
        assert!(people.account(ANN).is_err());
    }

    #[test]
    fn a_file_that_is_none_stops_nothing() {
        let (at, folders) = people("broken");
        for text in ["", "[]", r#"{"off":[]}"#, r#"{"off":[1000],"saved":{}}"#, r#"{"off":[],"saved":{},"more":1}"#] {
            std::fs::write(at.join("state").join(FILE), text).unwrap();
            let mut people = People::new(at.join("state"), folders());
            assert_eq!(people.kept, Kept::default(), "{text}");
            people.set(people.account(ANN).unwrap(), false);
            assert!(!is_on(&People::new(at.join("state"), folders()), ANN));
        }
    }

    #[test]
    fn as_many_networks_as_are_kept_fit() {
        let (at, folders) = people("many");
        let mut people = People::new(at.join("state"), folders());
        let ann = people.account(ANN).unwrap();
        (0..300).for_each(|n| people.save(format!("{n:032x}"), ann.clone(), |_| true));
        assert_eq!(People::new(at.join("state"), folders()).kept.saved.len(), 300);
    }
}
