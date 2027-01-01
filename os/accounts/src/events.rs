//! What happened to an account's keys (task T2341; spec 26 section 18.4), for its
//! person to read: a password that somebody else gave it, their own in its place, each
//! use of its recovery key, a new one, and advanced protection. Kept in the machine area, one file an
//! account, for as long as there is the account. No call removes or marks anything.

use crate::record::{Record, Res, KIND_PASSWORD};
use crate::store::random;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::BTreeMap;

/// The last ones of each kind that are kept, so that many of one push out none of
/// another.
const KEPT: usize = 5;
/// The sign-ins for which one is new.
const NEW_FOR: u32 = 5;

/// Seconds since 1970, by the clock of the computer.
fn clock() -> u64 {
    #[cfg(test)]
    if crate::store::fixed::is_on() {
        return 0;
    }
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

/// By these words in the file and to the person.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum What {
    PasswordByAdministrator,
    /// It was begun, and nothing says that it was finished: at its end the one above
    /// takes this one's place.
    PasswordByAdministratorBegun,
    PasswordByRecoveryKey,
    PasswordByRepair,
    /// One of their own, set with the one before, which somebody else had or may have
    /// had.
    OwnPassword,
    /// A sign-in or an unlock.
    RecoveryKeyUsed,
    NewRecoveryKey,
    ProtectionOn,
    ProtectionOff,
    /// On, since the administrators' key was of no use to anybody any more.
    ProtectionByRepair,
    /// Their privacy answers or place (T2945), by their own `Change`.
    PrivacyChanged,
}

/// The administrator who did it, as they were called then.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct By {
    pub name: String,
    /// None where they had none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
}

/// An intent has one too, and what its change does goes by `what` (`finish_replace`):
/// an entry that could not be read would leave a new password unmarked, and the
/// administrators' key where it should end. So this only ever grows by fields that may
/// be missing.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Event {
    /// A change that is finished twice writes its event once.
    id: String,
    pub what: What,
    pub by: Option<By>,
    pub time: u64,
    /// The fingerprint of the slot that a new password got: whether it is still
    /// the account's.
    #[serde(default)]
    pub fp: Option<String>,
}

impl Event {
    pub fn now(what: What, by: Option<&Record>) -> Res<Event> {
        let by = by.map(|r| By { name: r.user_name.clone(), display_name: Some(r.real_name.clone()).filter(|n| !n.is_empty()) });
        Ok(Event { id: crate::record::hex(&random(16)?), what, by, time: clock(), fp: None })
    }

    /// The same, not finished yet.
    pub fn begun(&self) -> Event {
        Event { what: What::PasswordByAdministratorBegun, ..self.clone() }
    }

    pub fn is_password(&self) -> bool {
        matches!(self.what, What::PasswordByAdministrator | What::PasswordByRecoveryKey | What::PasswordByRepair)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct Kept {
    event: Event,
    /// The sign-ins since that count (`signed_in`), no further than is asked.
    signins: u32,
}

impl Kept {
    fn is_new(&self) -> bool {
        self.signins <= NEW_FOR
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
struct Count {
    count: u64,
    last: u64,
}

/// All that is kept of an account, the oldest first.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Events {
    events: Vec<Kept>,
    counts: BTreeMap<What, Count>,
}

impl Events {
    /// What the file says. A word of a later version costs its own entry alone.
    pub fn read(text: &[u8]) -> Option<Events> {
        let v: Value = serde_json::from_slice(text).ok()?;
        Some(Events {
            events: v.get("events")?.as_array()?.iter().filter_map(|k| Kept::deserialize(k).ok()).collect(),
            counts: v.get("counts")?.as_object()?.iter().filter_map(|(k, c)| Some((What::deserialize(&json!(k)).ok()?, Count::deserialize(c).ok()?))).collect(),
        })
    }

    /// With `event`, if it is not there already, and without what said that it was
    /// begun.
    pub fn add(&mut self, event: &Event) -> bool {
        if let Some(at) = self.events.iter().position(|k| k.event.id == event.id) {
            if self.events[at].event.what != What::PasswordByAdministratorBegun || event.what == What::PasswordByAdministratorBegun {
                return false;
            }
            self.events.remove(at);
            self.uncount(What::PasswordByAdministratorBegun);
        }
        let count = self.counts.entry(event.what).or_default();
        *count = Count { count: count.count.saturating_add(1), last: event.time };
        self.events.push(Kept { event: event.clone(), signins: 0 });
        let mut over = self.events.iter().filter(|k| k.event.what == event.what).count().saturating_sub(KEPT);
        self.events.retain(|k| k.event.what != event.what || over == 0 || {
            over -= 1;
            false
        });
        true
    }

    /// One of `what` less, which was the last.
    fn uncount(&mut self, what: What) {
        let before = self.events.iter().map(|k| &k.event).rev().find(|e| e.what == what).map(|e| e.time);
        let left = self.counts.remove(&what).map(|c| c.count.saturating_sub(1)).filter(|n| *n > 0);
        self.counts.extend(left.zip(before).map(|(count, last)| (what, Count { count, last })));
    }

    /// The person of `rec` signed in with their password. It says that they were
    /// there only where nobody else is known to have it.
    pub fn signed_in(&mut self, rec: &Record) -> bool {
        let is_theirs_alone = !rec.known.iter().any(|k| k.trim_end_matches('?') == KIND_PASSWORD);
        let mut some = false;
        for k in self.events.iter_mut().filter(|k| is_theirs_alone && k.is_new()) {
            k.signins += 1;
            some = true;
        }
        some
    }

    /// How the password that the account has now was set, where that was not with
    /// the one before.
    pub fn of_password(&self, rec: &Record) -> Option<&Event> {
        let fp = &rec.keys.iter().find(|k| k.kind == KIND_PASSWORD)?.fp;
        self.events.iter().map(|k| &k.event).rev().find(|e| e.is_password() && e.fp.as_ref() == Some(fp))
    }

    /// The two fields of the person's own row: the events, the last first, and of
    /// each kind how many there were and when the last one was.
    pub fn told(&self) -> (Value, Value) {
        let event = |k: &Kept| {
            let mut v = json!({"what": k.event.what, "time": k.event.time, "new": k.is_new()});
            if let Some(by) = &k.event.by {
                v["by"] = json!(by);
            }
            v
        };
        let count = |(what, c): (&What, &Count)| json!({"what": what, "count": c.count, "last": c.last});
        (self.events.iter().rev().map(event).collect(), self.counts.iter().map(count).collect())
    }

    pub fn is_empty(&self) -> bool {
        self.events.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::record::sample;

    fn event(what: What, time: u64) -> Event {
        Event { time, ..Event::now(what, None).unwrap() }
    }

    fn times(e: &Events, what: What) -> Vec<u64> {
        e.events.iter().filter(|k| k.event.what == what).map(|k| k.event.time).collect()
    }

    #[test]
    fn the_last_five_of_each_kind_stay_and_every_one_is_counted_once() {
        let mut all = Events::default();
        assert!(all.add(&event(What::PasswordByAdministrator, 1)));
        for time in 2..=20 {
            let used = event(What::RecoveryKeyUsed, time);
            assert_eq!((all.add(&used), all.add(&used)), (true, false));
        }
        assert_eq!((times(&all, What::PasswordByAdministrator), times(&all, What::RecoveryKeyUsed)), (vec![1], vec![16, 17, 18, 19, 20]));
        let (events, counts) = all.told();
        assert_eq!(counts, json!([{"what": "password_by_administrator", "count": 1, "last": 1}, {"what": "recovery_key_used", "count": 19, "last": 20}]));
        assert_eq!((events[0].clone(), events.as_array().unwrap().len()), (json!({"what": "recovery_key_used", "time": 20, "new": true}), 6));
        // As it is read again.
        assert_eq!(Events::read(json!(all).to_string().as_bytes()), Some(all.clone()));
        // With a word that we do not know, and with none of ours.
        let mut later = json!(all);
        later["events"][0]["event"]["what"] = json!("another");
        later["counts"]["another"] = json!({"count": 1, "last": 1});
        let read = Events::read(later.to_string().as_bytes()).unwrap();
        assert_eq!((times(&read, What::PasswordByAdministrator), times(&read, What::RecoveryKeyUsed).len(), &read.counts), (vec![], 5, &all.counts));
        assert!(["", "{", "[]", "{}", r#"{"events": []}"#].iter().all(|t| Events::read(t.as_bytes()).is_none()));
    }

    /// Of a change that is not finished its person hears too, and of one that is, once.
    #[test]
    fn what_was_begun_stays_until_its_end_takes_its_place() {
        let ann = sample("ann");
        let mut all = Events::default();
        let one = |time| Event { time, ..Event::now(What::PasswordByAdministrator, Some(&ann)).unwrap() };
        let words = |all: &Events| all.told().0.as_array().unwrap().iter().map(|e| e["what"].as_str().unwrap()["password_by_administrator".len()..].to_string()).collect::<Vec<_>>();
        let (first, second) = (one(1), one(2));
        assert_eq!((all.add(&first.begun()), all.add(&first.begun()), words(&all)), (true, false, vec!["_begun".into()]));
        assert_eq!((&all.told().0[0]["by"]["name"], all.told().1), (&json!("ann"), json!([{"what": "password_by_administrator_begun", "count": 1, "last": 1}])));
        assert!(all.add(&second.begun()));
        assert_eq!((all.add(&second), all.add(&second), all.add(&second.begun()), words(&all)), (true, false, false, vec!["".into(), "_begun".into()]));
        assert_eq!(all.told().1, json!([{"what": "password_by_administrator", "count": 1, "last": 2}, {"what": "password_by_administrator_begun", "count": 1, "last": 1}]));
        assert!(all.add(&first));
        assert_eq!((words(&all), all.told().1), (vec!["".into(), "".into()], json!([{"what": "password_by_administrator", "count": 2, "last": 1}])));
        // It is no word of whose password the account has.
        assert!(!first.begun().is_password() && first.is_password());
    }

    #[test]
    fn one_is_new_for_five_sign_ins_with_a_password_that_nobody_else_knows() {
        let ann = Record { real_name: "Ann M".into(), ..sample("ann") };
        let mut all = Events::default();
        all.add(&Event::now(What::PasswordByAdministrator, Some(&ann)).unwrap());
        let is_new = |all: &Events| all.told().0[0]["new"].clone();
        for known in ["password", "password?"] {
            assert!((0..9).all(|_| !all.signed_in(&Record { known: vec![known.into()], ..sample("ben") })));
        }
        let own = Record { known: vec!["recovery".into()], ..sample("ben") };
        for _ in 0..NEW_FOR {
            assert!(all.signed_in(&own));
            assert_eq!(is_new(&all), true);
        }
        assert!(all.signed_in(&own));
        assert_eq!((is_new(&all), all.signed_in(&own)), (json!(false), false));
        // It stays, and says who.
        assert_eq!(all.told().0[0]["by"], json!({"name": "ann", "display_name": "Ann M"}));
        // Nobody is called by an empty name.
        let mut unnamed = Events::default();
        unnamed.add(&Event::now(What::PasswordByAdministrator, Some(&Record { real_name: String::new(), ..sample("ann") })).unwrap());
        assert_eq!(unnamed.told().0[0]["by"], json!({"name": "ann"}));
        assert_eq!(Events::read(json!(unnamed).to_string().as_bytes()), Some(unnamed));
    }

    #[test]
    fn how_the_password_was_set_is_said_for_as_long_as_it_is_the_accounts() {
        let of = |fp: &str| sample("ben").with_slot(KIND_PASSWORD, 0, 5, fp);
        let mut all = Events::default();
        for (what, fp) in [(What::PasswordByAdministrator, Some("a")), (What::PasswordByRecoveryKey, Some("b")), (What::RecoveryKeyUsed, None)] {
            all.add(&Event { fp: fp.map(String::from), ..event(what, 1) });
        }
        for (fp, what) in [("a", Some(What::PasswordByAdministrator)), ("b", Some(What::PasswordByRecoveryKey)), ("c", None)] {
            assert_eq!(all.of_password(&of(fp)).map(|e| e.what), what, "{fp}");
        }
    }
}
