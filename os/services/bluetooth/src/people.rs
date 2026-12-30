// SPDX-License-Identifier: GPL-3.0-only
//! Who paired which device first (D465), in one small file of the service's own
//! folder: it may be forgotten by that person and by an administrator. A device
//! that is not in it was paired by nobody knows whom.
//!
//! An account is its number and the folder it has now (folder.rs), so that one
//! that is made later under the same number does not inherit the pairings of
//! the first.

use std::collections::BTreeMap;
use std::io;
use std::path::PathBuf;

use rouge_peer::state;
use serde::{Deserialize, Serialize};

use crate::folder::{Account as Found, Folders};

const FILE: &str = "people.json";
/// Some 500 pairings.
const MAX: usize = 64 << 10;

#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Account {
    number: u32,
    folder: String,
}

impl Account {
    pub fn number(&self) -> u32 {
        self.number
    }
}

pub struct People {
    place: PathBuf,
    folders: Folders,
    /// By the adapter's address and the device's.
    kept: BTreeMap<String, Account>,
}

impl People {
    /// As it was kept. A file that cannot be read counts as empty: each device
    /// is nobody's then, and the next change writes a new file.
    pub fn new(place: PathBuf, folders: Folders) -> People {
        // What an interrupted save left.
        for left in std::fs::read_dir(&place).into_iter().flatten().flatten() {
            if left.file_name().as_encoded_bytes().starts_with(b".") {
                let _ = std::fs::remove_file(left.path());
            }
        }
        // Not the parser's words: they can quote the file, and it holds addresses.
        let read = |bytes: Vec<u8>| serde_json::from_slice(&bytes).map_err(|_| io::Error::other("not as it was written"));
        let kept = state::load(&place, FILE, MAX).and_then(|b| b.map_or(Ok(BTreeMap::new()), read)).unwrap_or_else(|e| {
            rouge_peer::log!("rouge-bluetooth: who paired what cannot be read, so nobody: {e}");
            BTreeMap::new()
        });
        let mut people = People { place, folders, kept };
        people.drop_gone();
        people
    }

    /// The account of somebody who is signed in.
    pub fn account(&self, number: u32) -> io::Result<Account> {
        Ok(Account { number, folder: self.folders.uuid(number)? })
    }

    pub fn by(&self, pairing: &str) -> Option<&Account> {
        self.kept.get(pairing)
    }

    /// From now on this pairing is that one's; with None it is nobody's.
    pub fn set(&mut self, pairing: &str, by: Option<Account>) {
        let mut kept = self.kept.clone();
        match by {
            Some(by) => kept.insert(pairing.to_owned(), by),
            None => kept.remove(pairing),
        };
        self.keep(kept);
    }

    /// Keeps the pairings for which `stays` says so.
    pub fn retain(&mut self, stays: impl Fn(&str) -> bool) {
        let mut kept = self.kept.clone();
        kept.retain(|pairing, _| stays(pairing));
        self.keep(kept);
    }

    /// This one has come to the screen. An earlier account with its number is
    /// gone, and so is each account that the account service says is gone.
    pub fn came(&mut self, account: &Account) {
        let mut kept = self.kept.clone();
        kept.retain(|_, a| a.number != account.number || a == account);
        self.keep(kept);
        self.drop_gone();
    }

    /// Accounts that are gone leave nothing. Only what the account service says
    /// is gone, and never what it does not answer for.
    pub fn drop_gone(&mut self) {
        let mut numbers: Vec<u32> = self.kept.values().map(|a| a.number).collect();
        numbers.sort_unstable();
        numbers.dedup();
        let mut kept = self.kept.clone();
        for number in numbers {
            match self.folders.account(number) {
                Ok(Found::Named(_)) => {}
                Ok(Found::Gone) => kept.retain(|_, a| a.number != number),
                // Nor the others: each question may take 2 s.
                Err(_) => break,
            }
        }
        self.keep(kept);
    }

    /// In memory in any case: where it cannot be written it holds until the
    /// service ends, and the next change writes all of it again.
    fn keep(&mut self, kept: BTreeMap<String, Account>) {
        if kept == self.kept {
            return;
        }
        self.kept = kept;
        let text = serde_json::to_vec(&self.kept).expect("numbers and strings");
        if let Err(e) = state::save(&self.place, FILE, &text, MAX) {
            rouge_peer::log!("rouge-bluetooth: who paired what is not written: {e}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::folder::tests::{ONE, TWO, accounts, sys};

    #[test]
    fn an_account_that_is_gone_or_made_anew_inherits_nothing() {
        let at = std::env::temp_dir().join(format!("rouge-bluetooth-people-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&at);
        std::fs::create_dir_all(at.join("state")).unwrap();
        accounts(&at.join("accounts"), &[(1000, "ann"), (1001, "bob")]);
        sys(&at.join("sys"), &[(ONE, ONE, "dm-1", Some("home-ann")), (TWO, TWO, "dm-2", Some("home-bob"))]);
        let folders = || Folders { accounts: at.join("accounts"), sys: at.join("sys") };
        let mut people = People::new(at.join("state"), folders());
        let (ann, bob) = (people.account(1000).unwrap(), people.account(1001).unwrap());
        people.set("a/h", Some(ann.clone()));
        people.set("a/i", Some(bob.clone()));
        // The account service does not answer: nothing is forgotten.
        std::fs::rename(at.join("accounts"), at.join("away")).unwrap();
        people.drop_gone();
        assert_eq!(people.by("a/h"), Some(&ann));
        // Ann's account is removed: at the next start her device is nobody's.
        accounts(&at.join("accounts"), &[(1001, "bob")]);
        let mut people = People::new(at.join("state"), folders());
        assert_eq!((people.by("a/h"), people.by("a/i")), (None, Some(&bob)));
        // Her number is given to another: never "me", and nothing once that
        // one has come to the screen.
        people.set("a/h", Some(ann.clone()));
        sys(&at.join("sys"), &[(TWO, TWO, "dm-1", Some("home-ann"))]);
        accounts(&at.join("accounts"), &[(1000, "ann"), (1001, "bob")]);
        let new = people.account(1000).unwrap();
        assert!(people.by("a/h") != Some(&new));
        people.came(&new);
        assert_eq!(people.by("a/h"), None);
        // A file that cannot be read is nobody's, and a save that was cut off
        // is taken away.
        std::fs::write(at.join("state").join(FILE), "half").unwrap();
        std::fs::write(at.join("state/.people.json.7.0.tmp"), "half").unwrap();
        assert_eq!(People::new(at.join("state"), folders()).by("a/i"), None);
        assert!(!at.join("state/.people.json.7.0.tmp").exists());
        let _ = std::fs::remove_dir_all(&at);
    }
}
