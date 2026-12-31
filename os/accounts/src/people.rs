//! The accounts of the computer, told to each person who is signed in (task
//! T1813; spec 26 section 18.4). com.rougeos.Accounts.varlink is the truth for
//! what is in it and what a reader may take from it.
//!
//! No request: the service writes one file for each signed-in account,
//! `/run/rouge/accounts-list/<uid>.json`, root's, readable by that account's
//! group. An administrator's has everybody, anyone else's their own account
//! alone. `look` reads the accounts as they are, `Files` writes what changed.

use crate::answer;
use crate::ask::{self, Administrators};
use crate::events::Events;
use crate::pair;
use crate::record::{Privacy, Record, Res, KIND_PASSWORD, KIND_RECOVERY};
use crate::store::Area;
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

pub const DIR: &str = "/run/rouge/accounts-list";
/// The highest whole number that every reader of JSON has exactly.
pub const REVISION_MAX: u64 = (1 << 53) - 1;

/// An account, and what `own::state` says of its folder.
pub struct Person {
    record: Record,
    state: &'static str,
    /// Whether an administrator can be asked at their desktop (question.rs).
    can_ask: bool,
    /// What happened to their keys, for themself alone.
    events: Res<Events>,
}

/// Every account whose record can be read, by name.
pub struct All {
    people: Vec<Person>,
    /// The names of the others.
    missed: Vec<String>,
    administrators: Administrators,
}

/// The accounts as they are now. `key`: the area's.
pub fn look(area: &Area, key: &[u8], state: impl Fn(&str) -> &'static str, can_ask: impl Fn(&str) -> bool) -> Res<All> {
    // Of a record that cannot be read `missed` says enough: this is asked at each
    // change.
    let mut all = All { people: Vec::new(), missed: Vec::new(), administrators: Administrators::look(area, key, |_| ())? };
    for name in area.record_names()? {
        match area.read_record(&name) {
            Ok(Some(record)) if record.generation <= REVISION_MAX => all.people.push(Person { record, state: state(&name), can_ask: can_ask(&name), events: area.events(&name) }),
            // Wiped since the names were read.
            Ok(None) => {}
            _ => all.missed.push(name),
        }
    }
    Ok(all)
}

/// What the file of `reader` says.
fn list(all: &All, reader: &Record) -> Value {
    let rows = all.people.iter().filter(|p| reader.admin || p.record.user_name == reader.user_name);
    let rows: Vec<_> = rows.map(|p| row(p, reader, &all.administrators)).collect();
    json!({"version": 1, "complete": all.missed.is_empty() || !reader.admin, "accounts": rows})
}

/// What `reader` is told of `p`: themself or, for an administrator, anybody.
fn row(p: &Person, reader: &Record, all: &Administrators) -> Value {
    let (r, pair) = (&p.record, all.pair.as_deref());
    let own = r.user_name == reader.user_name;
    // Before that they cannot become an administrator, nor take the last one's place.
    let needs_sign_in = !own && r.public.is_none();
    let mut may = Vec::new();
    // What one's own call would be refused is not offered: each word goes by the rule
    // that the call asks before it looks at the password.
    if !own || !r.provisional {
        if own {
            may.extend(["change", "password", "recovery_key"]);
        }
        if ask::is_dispensable(all, &reader.user_name, r, false).is_ok() {
            may.push("remove");
        }
        if (!own || r.admin) && ask::is_settable(all, &reader.user_name, r, !r.admin, false).is_ok() {
            may.push("administrator");
        }
    }
    // Off by anybody for themselves, on by an administrator alone (D534), who can
    // say yes to it at the person's desktop.
    if !own || r.admin || r.app_data_changes || p.can_ask {
        may.push("app_data_changes");
    }
    if own && r.admin && !r.provisional {
        may.push("add");
    }
    if own && !r.provisional && ask::may_switch_protection(r, pair).is_ok() {
        may.push("advanced_protection");
    }
    // By the record as it will be too, as the call goes: a change that was cut may be
    // taking the right or the switch away. On is said once it is done.
    let will_be = all.who.iter().find(|a| a.user_name == r.user_name).filter(|_| own && r.admin);
    if will_be.is_some() {
        may.push("dev_mode");
    }
    if !own && ask::is_resettable(reader, r, pair).is_ok() {
        may.push("reset_password");
    }
    let mut v = json!({"account": r.luks_uuid, "revision": r.generation, "own": own, "name": r.user_name, "administrator": r.admin,
                       "app_data_changes": r.app_data_changes, "may": may});
    if p.state != "unknown" {
        v["signed_in"] = json!(p.state != "inactive");
    }
    if own && !r.known.is_empty() {
        let mut words: Vec<_> = r.known.iter().map(|k| match k.as_str() {
            KIND_PASSWORD => "password",
            KIND_RECOVERY => "recovery_key",
            _ => "unknown",
        }).collect();
        // `unknown` last, and once.
        words.sort();
        words.dedup();
        v["known_to_administrator"] = json!(words);
    }
    if needs_sign_in {
        v["needs_sign_in"] = json!(true);
    }
    if own {
        if r.admin {
            v["dev_mode"] = json!(r.dev_mode && will_be.is_some_and(|a| a.dev_mode));
        } else {
            v["advanced_protection"] = json!(!pair::has_key(r));
        }
        if let Some(word) = ask::reset_waits_for(r, pair) {
            v["reset_waits_for"] = json!(word);
        }
        if let Some(events) = p.events.as_ref().ok().filter(|e| !e.is_empty()) {
            (v["events"], v["event_counts"]) = events.told();
        }
    }
    // Of a record taken back in, these are not known before the next sign-in,
    // and cannot be changed until then.
    if r.provisional {
        return v;
    }
    if !r.real_name.is_empty() {
        v["display_name"] = json!(r.real_name);
    }
    if own {
        if let Some(language) = &r.language {
            v["language"] = json!(language);
        }
        if !r.more_languages.is_empty() {
            v["more_languages"] = json!(r.more_languages);
        }
        if let Some(formats) = &r.formats {
            v["formats"] = json!(formats);
        }
        if let Some(layout) = &r.layout {
            v["keyboard"] = json!({"layout": layout, "variant": r.variant.as_deref().unwrap_or("")});
        }
        if r.privacy != Privacy::default() {
            v["privacy"] = json!(r.privacy);
        }
        if r.is_setup_due {
            v["personal_setup"] = json!("due");
        }
    }
    v
}

/// The files, in a folder of root's that anyone may list and watch.
pub struct Files {
    dir: PathBuf,
    /// What went wrong with them at the last try, said once.
    fault: Option<String>,
    /// Whether every file was written then that there was a text for.
    is_whole: bool,
    /// The accounts of which not all could be read then, nor whether somebody is signed
    /// in to them.
    missed: BTreeSet<String>,
    /// Those that a file is for.
    readers: BTreeSet<String>,
}

impl Files {
    pub fn new(dir: &Path) -> Files {
        Files { dir: dir.into(), fault: None, is_whole: true, missed: BTreeSet::new(), readers: BTreeSet::new() }
    }

    /// Whether all was written at the last try, and the account `name` was read whole
    /// for it or was not there. Another that could not be read is no matter of theirs: a
    /// damaged one would leave no change known.
    pub fn tell(&self, name: &str) -> bool {
        self.is_whole && !self.missed.contains(name)
    }

    /// Whether all was written then, and the account `name` has a file.
    pub fn has_file(&self, name: &str) -> bool {
        self.is_whole && self.readers.contains(name)
    }

    /// Each signed-in account's file, where its text changed, and no other: no
    /// file says "not known", so an old one is not left where there is no new
    /// one, whatever the reason.
    pub fn write(&mut self, all: &Res<All>) {
        let (mut faults, mut unread) = (Vec::new(), Vec::new());
        self.missed.clear();
        self.readers.clear();
        let files: BTreeMap<String, (u32, String)> = match all {
            Ok(all) => {
                self.missed.extend(all.missed.iter().cloned());
                self.missed.extend(all.people.iter().filter(|p| p.state == "unknown").map(|p| p.record.user_name.clone()));
                for p in all.people.iter().filter(|p| p.state == "active") {
                    if let Err(e) = &p.events {
                        self.missed.insert(p.record.user_name.clone());
                        unread.push(e.clone());
                    }
                }
                // Without what happened to their keys nobody is told the rest, as if
                // nothing had.
                let readers = || all.people.iter().filter(|p| p.state == "active" && p.events.is_ok()).map(|p| &p.record);
                self.readers.extend(readers().map(|r| r.user_name.clone()));
                readers().map(|r| (format!("{}.json", r.uid), (r.gid, format!("{}\n", list(all, r))))).collect()
            }
            Err(e) => {
                faults.push(e.clone());
                BTreeMap::new()
            }
        };
        faults.extend(answer::make_dir(&self.dir).err());
        faults.extend(answer::keep_only(&self.dir, |name| files.contains_key(name)).err());
        for (name, (gid, text)) in &files {
            let path = self.dir.join(name);
            if std::fs::read(&path).is_ok_and(|b| b == text.as_bytes()) {
                continue;
            }
            if let Err(e) = answer::replace(&path, *gid, text.as_bytes()) {
                faults.push(format!("{name}: {e}"));
            }
        }
        self.is_whole = faults.is_empty();
        answer::say_once(&mut self.fault, "accounts", &self.dir, faults.into_iter().chain(unread).next());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::events::{Event, What};
    use crate::record::{sample, Key, Locked, KIND_ADMINISTRATOR};
    use crate::ask::{Said, Target};
    use crate::steps::tests::{ann_and_ben, no_lock, one, Bed, Imgs};
    use crate::steps::{self, NewAccount, NoHook};
    use crate::store::{temp_dir, Intent};
    use std::os::unix::fs::{MetadataExt, PermissionsExt};

    fn person(uid: u32, name: &str, admin: bool, state: &'static str) -> Person {
        // SAFETY: no arguments. The group a test may give a file to.
        let gid = unsafe { libc::getgid() };
        let public = Some("d".repeat(64));
        Person { record: Record { uid, gid, admin, public, luks_uuid: format!("id-{name}"), ..sample(name) }, state, can_ask: false, events: Ok(Events::default()) }
    }

    const PAIR: &str = "cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc";

    /// With what the pair locked for them: an administrator's copy, or anybody
    /// else's key for the administrators.
    fn open(mut r: Record) -> Record {
        let locked = Some(Locked { pair: PAIR.into(), text: vec![1] });
        if r.admin {
            r.copy = locked;
        } else {
            r.way_in = locked;
            r.keys.push(Key { slot: 2, kind: KIND_ADMINISTRATOR.into(), fp: "d".repeat(64) });
        }
        r
    }

    fn everybody() -> Vec<Person> {
        vec![person(1000, "ann", true, "active"), person(1001, "ben", false, "active"), person(1002, "cat", false, "active"),
             person(1003, "dan", true, "active"), person(1004, "eve", true, "inactive")]
    }

    /// `people` as `look` would give them.
    fn all_of(people: Vec<Person>, complete: bool, pair: Option<&str>) -> All {
        let who = people.iter().filter(|p| p.record.admin).map(|p| p.record.clone()).collect();
        let missed = if complete { vec![] } else { vec!["missed".into()] };
        All { people, missed, administrators: Administrators { who, pair: pair.map(String::from) } }
    }

    /// The row of `p` for themself or for an administrator, who is there beside them
    /// where `another` says so, and `resets` where nothing keeps them from it.
    fn seen(p: &Person, own: bool, another: bool, pair: Option<&str>, resets: bool) -> Value {
        let copy = pair.filter(|_| resets).map(|p| Locked { pair: p.into(), text: vec![1] });
        let reader = Record { copy, ..person(1999, "reader", true, "active").record };
        let who = [another.then_some(&reader), p.record.admin.then_some(&p.record)].into_iter().flatten().cloned().collect();
        row(p, if own { &p.record } else { &reader }, &Administrators { who, pair: pair.map(String::from) })
    }

    fn copies(people: &[Person]) -> Vec<Person> {
        people.iter().map(|p| Person { record: p.record.clone(), state: p.state, can_ask: p.can_ask, events: p.events.clone() }).collect()
    }

    /// The files of `dir`: each one's name, its inode and what it says.
    fn says(dir: &Path) -> BTreeMap<String, (u64, Value)> {
        std::fs::read_dir(dir).unwrap().map(|e| {
            let e = e.unwrap();
            let v = serde_json::from_slice(&std::fs::read(e.path()).unwrap()).unwrap();
            (e.file_name().into_string().unwrap(), (e.metadata().unwrap().ino(), v))
        }).collect()
    }

    /// The readers whose file is another one than before.
    fn written(before: &BTreeMap<String, (u64, Value)>, after: &BTreeMap<String, (u64, Value)>) -> Vec<String> {
        after.iter().filter(|(n, a)| before.get(*n).map(|b| b.0) != Some(a.0)).map(|(n, _)| n.clone()).collect()
    }

    #[test]
    fn every_kind_of_file_is_as_its_example() {
        let mut seen = 0;
        for line in include_str!("../examples.jsonl").lines() {
            let e: Value = serde_json::from_str(line).unwrap();
            let Some(want) = e.get("list") else { continue };
            let text = |v: &Value| v.as_str().map(String::from);
            let known = |a: &Value| {
                let says = |word: &str| a["known_to_administrator"].as_array().is_some_and(|all| all.iter().any(|w| w == word));
                [("password", KIND_PASSWORD), ("recovery_key", KIND_RECOVERY)].iter()
                    .filter_map(|(word, kind)| if says(word) { Some(kind.to_string()) } else { says("unknown").then(|| format!("{kind}?")) }).collect()
            };
            // What an administrator is told of who can give a new password follows
            // from the copy and the key that each has.
            let has_lock = |a: &Value| if a["administrator"] == true { a["reset_waits_for"] != "another_administrator" && a["needs_sign_in"] != true } else {
                a["advanced_protection"] == false || a["may"].as_array().unwrap().iter().any(|w| w == "reset_password")
            };
            let events = |a: &Value| {
                let mut all = Events::default();
                for e in a["events"].as_array().into_iter().flatten().rev() {
                    let by = text(&e["by"]["name"]).map(|n| Record { real_name: text(&e["by"]["display_name"]).unwrap(), ..sample(&n) });
                    let what: What = serde_json::from_value(e["what"].clone()).unwrap();
                    let mut event = Event::now(what, by.as_ref()).unwrap();
                    event.time = e["time"].as_u64().unwrap();
                    all.add(&event);
                    // An old one is from before all the sign-ins.
                    while e["new"] == false && all.told().0[0]["new"] == true {
                        all.signed_in(&sample("x"));
                    }
                }
                Ok(all)
            };
            let with = |lock: bool, r: Record| if lock { open(r) } else { r };
            let mut people: Vec<Person> = want["accounts"].as_array().unwrap().iter().map(|a| Person {
                events: events(a),
                can_ask: e["stage"] == 5,
                record: with(has_lock(a), Record {
                    public: a.get("needs_sign_in").is_none().then(|| "d".repeat(64)),
                    user_name: text(&a["name"]).unwrap(),
                    luks_uuid: text(&a["account"]).unwrap(),
                    generation: a["revision"].as_u64().unwrap(),
                    admin: a["administrator"].as_bool().unwrap(),
                    app_data_changes: a["app_data_changes"].as_bool().unwrap(),
                    dev_mode: a["dev_mode"] == true,
                    provisional: a.get("display_name").is_none(),
                    real_name: text(&a["display_name"]).unwrap_or_default(),
                    language: text(&a["language"]),
                    more_languages: a["more_languages"].as_array().into_iter().flatten().filter_map(text).collect(),
                    formats: text(&a["formats"]),
                    known: known(a),
                    layout: text(&a["keyboard"]["layout"]),
                    // Not said in a record that was made with a layout alone.
                    variant: text(&a["keyboard"]["variant"]).filter(|v| !v.is_empty()),
                    privacy: a.get("privacy").map(|p| serde_json::from_value(p.clone()).unwrap()).unwrap_or_default(),
                    is_setup_due: a["personal_setup"] == "due",
                    ..sample("x")
                }),
                state: match a.get("signed_in") {
                    None => "unknown",
                    Some(v) if v == true => "active",
                    Some(_) => "inactive",
                },
            }).collect();
            let own: Vec<usize> = (0..people.len()).filter(|i| want["accounts"][*i]["own"] == true).collect();
            assert_eq!(own.len(), 1, "{line}");
            let reader = people[own[0]].record.clone();
            // Of what an administrator alone is told, nobody else has a trace.
            if !reader.admin {
                people.push(person(1009, "marked", true, "active"));
            }
            let all = all_of(people, want["complete"] == true && reader.admin, Some(PAIR));
            assert_eq!(list(&all, &reader), *want, "{}", e["name"]);
            seen += 1;
        }
        assert_eq!(seen, 31);
    }

    #[test]
    fn privacy_and_the_due_setup_are_said_on_ones_own_row_alone() {
        let mut p = person(1000, "ann", false, "active");
        let said = |p: &Person, own| ["privacy", "personal_setup"].map(|k| seen(p, own, true, None, false).get(k).cloned());
        assert_eq!(said(&p, true), [None, None]);
        (p.record.privacy.usage, p.record.is_setup_due) = (Some(false), true);
        assert_eq!(said(&p, true), [Some(json!({"usage": false})), Some(json!("due"))]);
        // Not to an administrator either.
        assert_eq!(said(&p, false), [None, None]);
    }

    /// The interface ties the three together: no display name, and nothing is
    /// known of the other two.
    #[test]
    fn of_a_record_taken_back_in_nothing_is_said_that_is_not_known() {
        let mut p = person(1000, "ann", false, "active");
        (p.record.language, p.record.layout) = (Some("de_CH.UTF-8".into()), Some("ch".into()));
        let said = |p: &Person| ["display_name", "language", "keyboard"].map(|k| seen(p, true, false, None, false).get(k).is_some());
        assert_eq!((said(&p), &seen(&p, true, false, None, false)["may"]), ([true; 3], &json!(["change", "password", "recovery_key", "remove"])));
        p.record.provisional = true;
        assert_eq!((said(&p), &seen(&p, true, false, None, false)["may"]), ([false; 3], &json!([])));
        // To an administrator it is an account like the others.
        let theirs = seen(&p, false, true, None, true);
        assert_eq!((&theirs["may"], &theirs["name"], theirs.get("display_name")), (&json!(["remove", "administrator", "app_data_changes"]), &json!("ann"), None));
    }

    /// Who may switch it, the row says; that it is on, every reader of the row.
    #[test]
    fn the_app_data_switch_is_offered_to_who_may_set_it() {
        for (own, admin, on, want) in [(true, false, false, false), (true, false, true, true), (true, true, false, true), (true, true, true, true),
                                       (false, false, false, true), (false, false, true, true)] {
            let mut p = person(1000, "ann", admin, "active");
            p.record.app_data_changes = on;
            // With an administrator who can be asked at their desktop, anybody.
            p.can_ask = true;
            assert!(seen(&p, own, true, None, false)["may"].as_array().unwrap().contains(&json!("app_data_changes")));
            p.can_ask = false;
            for provisional in [false, true] {
                p.record.provisional = provisional;
                let r = seen(&p, own, true, None, false);
                assert_eq!(r["app_data_changes"], json!(on));
                assert_eq!(r["may"].as_array().unwrap().contains(&json!("app_data_changes")), want, "{own} {admin} {on} {provisional}");
            }
        }
    }

    /// Nobody else is told, another administrator neither.
    #[test]
    fn dev_mode_is_said_on_an_administrators_own_row_alone() {
        for (own, admin, on) in [(true, true, false), (true, true, true), (true, false, false), (false, true, true), (false, false, false)] {
            let mut p = person(1000, "ann", admin, "active");
            p.record.dev_mode = on;
            for provisional in [false, true] {
                p.record.provisional = provisional;
                let r = seen(&p, own, true, None, false);
                let has_word = r["may"].as_array().unwrap().contains(&json!("dev_mode"));
                assert_eq!((r.get("dev_mode"), has_word), ((own && admin).then_some(&json!(on)), own && admin), "{own} {admin} {on} {provisional}");
            }
        }
    }

    /// Of two administrators one removes their own account: the other is the last
    /// one, and may do neither to themself from then on. An administrator who has
    /// not signed in since their account was taken back in counts as any other.
    #[test]
    fn who_is_left_as_the_only_administrator_may_not_be_removed() {
        let two = [person(1000, "ann", true, "active"), person(1001, "ben", true, "active"), person(1002, "cat", false, "active")];
        let mut people = Vec::from(two);
        let may = |people: &[Person]| {
            let all = all_of(copies(people), true, None);
            let rows = list(&all, &all.people[0].record)["accounts"].as_array().unwrap().clone();
            rows.into_iter().map(|r| r["may"].clone()).collect::<Vec<_>>()
        };
        let another = json!(["remove", "administrator", "app_data_changes"]);
        for provisional in [false, true] {
            people[1].record.provisional = provisional;
            assert_eq!(may(&people), [json!(["change", "password", "recovery_key", "remove", "administrator", "app_data_changes", "add", "dev_mode"]), another.clone(), another.clone()]);
        }
        people.remove(1);
        assert_eq!(may(&people), [json!(["change", "password", "recovery_key", "app_data_changes", "add", "dev_mode"]), another]);
    }

    /// Every word of `may`, against what the call itself is refused before a password is
    /// looked at, and after it, when the caller's copy has gone to who can have one: with each kind of other administrator, of person and of reader, with a
    /// pair and without, and while a change that was cut waits for its end.
    #[test]
    fn a_word_is_there_where_its_call_is_not_refused_and_nowhere_else() {
        let b = Bed::new("people-may");
        ann_and_ben(&b);
        let images = Imgs(b.disk.clone());
        let ctx = b.ctx(&images, &NoHook);
        steps::create(&ctx, &NewAccount { pair: Some(&b.pair("ann", "pw")), ..one("eve", 1002) }).unwrap();
        let read = |name: &str| b.area.read_record(name).unwrap().unwrap();
        let (ann, ben, eve) = (read("ann"), read("ben"), read("eve"));
        let anns = [ann.clone(), Record { copy: None, ..ann.clone() }, Record { public: None, copy: None, ..ann.clone() }, Record { known: vec![KIND_RECOVERY.into()], ..ann.clone() }];
        let bens = [ben.clone(), Record { known: vec![], ..ben.clone() }, Record { public: None, ..ben.clone() },
                    Record { way_in: None, keys: ben.keys[..2].into(), app_data_changes: true, ..ben.clone() }];
        let older = Record { public: None, copy: None, ..eve.clone() };
        let eves = [Some(eve.clone()), Some(Record { copy: None, ..eve.clone() }), Some(older.clone()), Some(Record { provisional: true, ..older }),
                    Some(Record { admin: false, copy: None, ..eve.clone() }), None];
        let leaves = [None, Some(Intent::Wipe { uuid: eve.luks_uuid.clone(), vk_check: eve.vk_check.clone() }),
                      Some(Intent::Update { record: Record { admin: false, copy: None, generation: 2, ..eve.clone() }, sweep: vec![], entry: None })];
        let pair = b.area.read_pair(&b.key).unwrap().unwrap();
        let pair_of_ann = Some(b.pair("ann", "pw"));
        let mut some = BTreeSet::new();
        let number = 2 * anns.len() * bens.len() * eves.len() * leaves.len();
        for n in 0..number {
            // The case by its digits.
            let mut n = n;
            let mut one_of = |m: usize| {
                let digit = n % m;
                n /= m;
                digit
            };
            let (has_pair, ann, ben) = (one_of(2) == 1, &anns[one_of(anns.len())], &bens[one_of(bens.len())]);
            let (eve, leaves) = (&eves[one_of(eves.len())], &leaves[one_of(leaves.len())]);
            // The area as it is in this case. Nobody waits for a change of nobody.
            if eve.is_none() && leaves.is_some() {
                continue;
            }
            match has_pair {
                true => b.area.write_pair(&pair, &b.key).unwrap(),
                false => drop(std::fs::remove_file(b.dir.join("accounts/administrators"))),
            }
            [Some(ann), Some(ben), eve.as_ref()].into_iter().flatten().for_each(|r| b.area.write_record(r).unwrap());
            if eve.is_none() {
                b.area.remove_record("eve").unwrap();
            }
            match leaves {
                Some(i) => b.area.write_intent("eve", i).unwrap(),
                None => drop(b.area.remove_intent("eve").unwrap()),
            }
            let all = look(&b.area, &b.key, |_| "active", |_| false).unwrap();
            let mut later = Vec::new();
            for reader in [ann, ben] {
                let by = (reader.uid, &reader.user_name[..]);
                for a in list(&all, reader)["accounts"].as_array().unwrap() {
                    let r = read(a["name"].as_str().unwrap());
                    let (own, seen) = (r.user_name == reader.user_name, || Target { account: r.luks_uuid.clone(), revision: r.generation });
                    let remove = |is_given| if own { ask::may_be_removed(&ctx, r.uid, &r.user_name, r.generation, is_given).is_ok() } else {
                        ask::may_be_removed_by(&ctx, by, &seen(), true, |_| "active", is_given).is_ok()
                    };
                    let calls = [
                        ("remove", remove(false)), ("administrator", ask::may_be_set_by(&ctx, by, &seen(), !r.admin, false).is_ok()),
                        ("app_data_changes", ask::may_be_switched_by(&b.area, by, &seen(), !r.app_data_changes).is_ok()),
                        ("reset_password", ask::may_be_reset_by(&ctx, by, &seen()).is_ok()),
                        ("dev_mode", own && ask::may_set_dev_mode(&b.area, r.uid, &r.user_name, r.generation, !r.dev_mode).is_ok()),
                        ("add", own && ask::may_be_added_by(&ctx, by, "new", false).is_ok()),
                        ("change", own), ("password", own), ("recovery_key", own),
                    ];
                    for (word, is_allowed) in calls {
                        let is_there = a["may"].as_array().unwrap().iter().any(|w| w == word);
                        assert_eq!(is_there, is_allowed, "{word} of {} for {}: pair {has_pair}, {ann:?} {ben:?} {eve:?} {leaves:?}", r.user_name, reader.user_name);
                        some.insert((word, own, is_there));
                        if is_there && ["remove", "administrator"].contains(&word) {
                            later.push((word, reader, own, Target { account: r.luks_uuid.clone(), revision: r.generation }, r.admin));
                        }
                    }
                }
            }
            if let Some(copies) = pair_of_ann.as_ref().filter(|p| has_pair && pair::has_copy(ann, &p.public)) {
                pair::give_to_all(&ctx, copies, &no_lock).unwrap();
            }
            for (word, reader, own, of, admin) in later {
                let by = (reader.uid, &reader.user_name[..]);
                let is_done = match (word, own) {
                    ("remove", true) => ask::may_be_removed(&ctx, by.0, by.1, of.revision, true).map(drop),
                    ("remove", false) => ask::may_be_removed_by(&ctx, by, &of, true, |_| "active", true).map(drop),
                    _ => ask::may_be_set_by(&ctx, by, &of, !admin, true).map(drop),
                };
                assert_eq!(is_done, Ok(()), "{word}, own {own}: pair {has_pair}, {ann:?} {ben:?} {eve:?} {leaves:?}");
            }
        }
        // What can be refused was, and was not.
        assert_eq!(some.len(), 26, "{some:?}");
    }

    /// Who added the account is told nothing of it afterwards.
    #[test]
    fn what_an_administrator_knows_is_said_on_ones_own_row_alone() {
        let mut p = person(1000, "ann", false, "active");
        assert_eq!(seen(&p, true, false, None, false).get("known_to_administrator"), None);
        p.record.known = vec!["password".into(), KIND_RECOVERY.into()];
        assert_eq!(seen(&p, true, false, None, false)["known_to_administrator"], json!(["password", "recovery_key"]));
        assert_eq!(seen(&p, false, true, None, true).get("known_to_administrator"), None);
        for provisional in [false, true] {
            p.record.provisional = provisional;
            for (known, want) in [(["password?", "recovery?"], json!(["unknown"])), (["password", "recovery?"], json!(["password", "unknown"])),
                                  (["password?", "recovery"], json!(["recovery_key", "unknown"]))] {
                p.record.known = known.map(String::from).into();
                assert_eq!(seen(&p, true, false, None, false)["known_to_administrator"], want);
                assert_eq!(seen(&p, false, true, None, true).get("known_to_administrator"), None);
            }
        }
    }

    /// Who may give a new password to whom, and switch protection, by what each has.
    #[test]
    fn a_way_in_is_said_to_its_person_and_to_who_can_use_it() {
        let ben = |known: &[&str], is_open: bool| {
            let p = person(1001, "ben", false, "active");
            let r = Record { known: known.iter().map(|k| k.to_string()).collect(), ..p.record };
            Person { record: if is_open { open(r) } else { r }, ..p }
        };
        let says = |r: &Value, word: &str| r["may"].as_array().unwrap().iter().any(|w| w == word);
        for (known, is_open, pair, is_protected, may) in [(&[][..], true, Some(PAIR), false, true), (&["recovery"], true, Some(PAIR), false, true),
            (&["password", "recovery"], true, Some(PAIR), false, false), (&["password?"], true, Some(PAIR), false, false),
            (&["password?"], false, Some(PAIR), true, true), (&[], false, Some(PAIR), true, true),
            // The key counts, whoever can open the lock on it: a pair may only be out of sight.
            (&[], true, Some("another"), false, true), (&[], true, None, false, true), (&["password"], true, None, false, false),
            // Without one and without a pair there is nothing to switch.
            (&[], false, None, true, false)] {
            let p = ben(known, is_open);
            let own = seen(&p, true, true, pair, false);
            assert_eq!((&own["advanced_protection"], says(&own, "advanced_protection")), (&json!(is_protected), may), "{known:?} {is_open} {pair:?}");
            assert!(!says(&own, "reset_password"));
            for resets in [true, false] {
                let theirs = seen(&p, false, true, pair, resets);
                assert_eq!((says(&theirs, "reset_password"), theirs.get("advanced_protection")), (resets && is_open && pair == Some(PAIR), None));
            }
        }
        // What the reader waits for is theirs to know, and nobody else is offered it.
        let mut ann = person(1000, "ann", true, "active");
        let mut waits = |known: &[&str], has_copy: bool| {
            ann.record.known = known.iter().map(|k| k.to_string()).collect();
            ann.record.copy = None;
            let ann = Person { record: if has_copy { open(ann.record.clone()) } else { ann.record.clone() }, state: "active", can_ask: false, events: Ok(Events::default()) };
            let all = all_of(vec![ann, ben(&[], true)], true, Some(PAIR));
            let rows = list(&all, &all.people[0].record)["accounts"].clone();
            assert_eq!(rows[0].get("advanced_protection"), None);
            (rows[0]["reset_waits_for"].clone(), says(&rows[1], "reset_password"))
        };
        assert_eq!(waits(&[], true), (Value::Null, true));
        for known in ["password", "recovery", "password?"] {
            assert_eq!(waits(&[known], true), (json!("own_keys"), false));
        }
        assert_eq!(waits(&[], false), (json!("another_administrator"), false));
    }

    /// Nor is anybody told of their keys as if nothing had happened to them.
    #[test]
    fn who_cannot_be_told_what_happened_to_their_keys_is_told_nothing() {
        let d = temp_dir("people-events");
        let mut files = Files::new(&d.join("list"));
        let mut people = everybody();
        let mut used = Events::default();
        used.add(&Event::now(What::RecoveryKeyUsed, None).unwrap());
        people[1].events = Ok(used);
        people[2].events = Err("cat: the entries: Input/output error".into());
        files.write(&Ok(all_of(people, true, None)));
        assert_eq!(files.fault.as_deref(), Some("cat: the entries: Input/output error"));
        // A change of hers is not known to be done, and one of Ben's is.
        assert_eq!((files.tell("cat"), files.tell("ben")), (false, true));
        // Nor is any other call of hers. Eve is not signed in.
        assert_eq!(["ann", "ben", "cat", "dan", "eve"].map(|n| files.has_file(n)), [true, true, false, true, false]);
        let now = says(&d.join("list"));
        assert_eq!(now.keys().collect::<Vec<_>>(), ["1000.json", "1001.json", "1003.json"]);
        assert_eq!(now["1001.json"].1["accounts"][0]["events"][0]["what"], "recovery_key_used");
        assert_eq!(now["1000.json"].1["accounts"][1].get("events"), None);

        // It cannot be told whether Ben is signed in, so he has no file. Neither a call of
        // his is known to be done, nor another's change of his account.
        let mut people = everybody();
        people[1].state = "unknown";
        files.write(&Ok(all_of(people, true, None)));
        assert_eq!(says(&d.join("list")).into_keys().collect::<Vec<_>>(), ["1000.json", "1002.json", "1003.json"]);
        assert_eq!((files.has_file("ben"), files.tell("ben"), files.has_file("cat"), files.tell("eve")), (false, false, true, true));
        // Nor is there anything to go by where one could not be written.
        files.write(&Err("users: Input/output error".into()));
        assert!(!files.has_file("ann") && !files.tell("ann"));
        std::fs::remove_dir_all(d).unwrap();
    }

    /// A change that was cut, and not finished yet: from the moment that it is written
    /// down nobody reads "on" whose right goes, or who switched it off, and who
    /// switches it on reads it once it is done.
    #[test]
    fn dev_mode_is_on_only_where_it_stays_so() {
        let d = temp_dir("people-dev");
        let area = Area::open(&d.join("area")).unwrap();
        let ann = |admin, dev_mode, generation| Record { admin, dev_mode, generation, ..sample("ann") };
        let row = || {
            let all = look(&area, &[7; 32], |_| "active", |_| false).unwrap();
            let row = list(&all, &all.people[0].record)["accounts"][0].clone();
            (row["administrator"] == true, row["dev_mode"].clone(), row["may"].as_array().unwrap().contains(&json!("dev_mode")))
        };
        for (was, will_be, want) in [(true, None, (true, json!(true), true)), (true, Some((false, false)), (true, json!(false), false)),
                                     (true, Some((true, false)), (true, json!(false), true)), (false, Some((true, true)), (true, json!(false), true)),
                                     (true, Some((true, true)), (true, json!(true), true))] {
            area.write_record(&ann(true, was, 7)).unwrap();
            if let Some((admin, dev_mode)) = will_be {
                area.write_intent("ann", &Intent::Update { record: ann(admin, dev_mode, 8), sweep: vec![], entry: None }).unwrap();
            }
            assert_eq!(row(), want, "{was} {will_be:?}");
            // The word is there where the call is not refused.
            assert_eq!(ask::may_set_dev_mode(&area, 1000, "ann", 7, false).is_ok(), want.2);
            let _ = area.remove_intent("ann").unwrap();
        }
        std::fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn from_the_first_step_of_a_sign_in_to_the_last_of_a_sign_out() {
        for (state, want) in [("inactive", json!(false)), ("opening", json!(true)), ("active", json!(true)), ("closing", json!(true)),
                              ("unknown", Value::Null)] {
            assert_eq!(seen(&person(1000, "ann", false, state), false, false, None, false)["signed_in"], want, "{state}");
        }
    }

    #[test]
    fn a_change_of_one_account_is_written_for_that_one_and_the_administrators() {
        let d = temp_dir("people");
        let dir = d.join("list");
        let mut files = Files::new(&dir);
        let mut people = everybody();
        let mut now = |people: &[Person], complete: bool| {
            files.write(&Ok(all_of(copies(people), complete, None)));
            assert_eq!(files.fault, None);
            says(&dir)
        };
        let first = now(&people, true);
        // Of those signed in, each their own, and an administrator all.
        assert_eq!(first.keys().collect::<Vec<_>>(), ["1000.json", "1001.json", "1002.json", "1003.json"]);
        for (name, (_, v)) in &first {
            let rows = v["accounts"].as_array().unwrap();
            assert_eq!(rows.len(), if ["1000.json", "1003.json"].contains(&name.as_str()) { 5 } else { 1 }, "{name}");
            assert_eq!(rows.iter().filter(|r| r["own"] == true).count(), 1, "{name}");
        }
        let mode = |p: &Path| std::fs::metadata(p).unwrap().permissions().mode() & 0o7777;
        assert_eq!((mode(&dir), mode(&dir.join("1001.json"))), (0o755, 0o440));
        // The same again: nothing is touched.
        assert_eq!(now(&people, true), first);

        // Ben's display name: his file, Ann's and Dan's, and not Cat's.
        people[1].record.real_name = "Benjamin".into();
        people[1].record.generation += 1;
        let second = now(&people, true);
        assert_eq!(written(&first, &second), ["1000.json", "1001.json", "1003.json"]);
        assert_eq!(second["1000.json"].1["accounts"][1]["display_name"], "Benjamin");

        // Dan no administrator any more: he has his own row alone, and every
        // row that did not change has the revision it had.
        people[3].record.admin = false;
        people[3].record.generation += 1;
        let third = now(&people, true);
        assert_eq!(written(&second, &third), ["1000.json", "1003.json"]);
        assert_eq!(third["1003.json"].1["accounts"], json!([seen(&people[3], true, true, None, false)]));

        // Somebody's record cannot be read: the administrators are told that
        // the list is not whole, with every revision as it was.
        let eve = people.pop().unwrap();
        let fourth = now(&people, false);
        assert_eq!(written(&third, &fourth), ["1000.json"]);
        assert_eq!((&fourth["1000.json"].1["complete"], &fourth["1003.json"].1["complete"]), (&json!(false), &json!(true)));
        // Readable again, and Cat's not, nor is she told anything.
        people.push(eve);
        let cat = people.remove(2);
        let fifth = now(&people, false);
        assert_eq!(fifth.keys().collect::<Vec<_>>(), ["1000.json", "1001.json", "1003.json"]);
        // Ben has a file only while his folder is open, and the administrator
        // is told from the first step of a sign-out to the last.
        people.insert(2, cat);
        for (state, signed_in) in [("closing", json!(true)), ("inactive", json!(false)), ("opening", json!(true)), ("unknown", Value::Null)] {
            people[1].state = state;
            let without = now(&people, true);
            assert_eq!(without.keys().collect::<Vec<_>>(), ["1000.json", "1002.json", "1003.json"], "{state}");
            assert_eq!(without["1000.json"].1["accounts"][1]["signed_in"], signed_in, "{state}");
        }
        std::fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn where_there_is_no_new_file_there_is_no_old_one() {
        let d = temp_dir("people-fault");
        let dir = d.join("list");
        let mut files = Files::new(&dir);
        let names = || says(&dir).into_keys().collect::<Vec<_>>();
        files.write(&Ok(all_of(everybody(), true, None)));
        // What a killed service left half written, and a stranger's.
        std::fs::write(dir.join("1000.new"), "{").unwrap();
        std::fs::write(dir.join("7.json"), "{}").unwrap();
        files.write(&Ok(all_of(everybody(), true, None)));
        assert_eq!((names(), &files.fault), (vec!["1000.json".into(), "1001.json".into(), "1002.json".into(), "1003.json".into()], &None));

        // Ben's new one cannot be written: his goes, the others' are written.
        std::fs::create_dir(dir.join("1001.new")).unwrap();
        let mut people = everybody();
        people[1].record.generation = 2;
        files.write(&Ok(all_of(people, true, None)));
        let left = |n: &str| dir.join(n).exists();
        assert_eq!(["1000.json", "1001.json", "1002.json", "1003.json"].map(left), [true, false, true, true]);
        let ann: Value = serde_json::from_slice(&std::fs::read(dir.join("1000.json")).unwrap()).unwrap();
        assert_eq!(ann["accounts"][1]["revision"], 2);
        assert!(files.fault.is_some());
        // Tried again at the next writing.
        std::fs::remove_dir(dir.join("1001.new")).unwrap();
        files.write(&Ok(all_of(everybody(), true, None)));
        assert_eq!((names().len(), &files.fault), (4, &None));

        // It is made, but cannot be put in place, nor what is there be taken
        // away: nothing half done is left, and both are said.
        let ben = dir.join("1001.json");
        std::fs::remove_file(&ben).unwrap();
        std::fs::create_dir(&ben).unwrap();
        files.write(&Ok(all_of(everybody(), true, None)));
        assert!(!dir.join("1001.new").exists());
        let fault = files.fault.clone().unwrap();
        assert!(fault.starts_with("1001.json: ") && fault.contains("the old one cannot be taken away"), "{fault}");
        assert!(!files.has_file("ben") && !files.tell("ben"));
        std::fs::remove_dir(&ben).unwrap();
        files.write(&Ok(all_of(everybody(), true, None)));
        assert_eq!((names().len(), &files.fault, files.has_file("ben")), (4, &None, true));

        // The accounts cannot be listed at all: nobody is told anything.
        files.write(&Err("users: Input/output error".into()));
        assert_eq!((names().len(), files.fault.as_deref()), (0, Some("users: Input/output error")));
        std::fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn a_record_that_cannot_be_read_is_missed_and_not_shown() {
        let d = temp_dir("people-look");
        let area = Area::open(&d.join("area")).unwrap();
        for (name, admin, generation) in [("ann", true, REVISION_MAX), ("ben", false, 0), ("cat", false, 1)] {
            area.write_record(&Record { admin, generation, ..sample(name) }).unwrap();
        }
        let look = || {
            let all = look(&area, &[7; 32], |_| "active", |_| false).unwrap();
            (all.people.iter().map(|p| (p.record.user_name.clone(), p.record.generation)).collect::<Vec<_>>(), all.missed)
        };
        let row = |name: &str, generation| (name.to_string(), generation);
        // What the caller of a change of `name` is told, once every file is written.
        let mut files = Files::new(&d.join("list"));
        let mut said = |name: &str| {
            files.write(&super::look(&area, &[7; 32], |_| "inactive", |_| false));
            ask::once_written(Said::Done(8), || files.tell(name))
        };
        assert_eq!(["ann", "ben"].map(&mut said), [Said::Done(8), Said::Done(8)]);
        assert_eq!(look(), (vec![row("ann", REVISION_MAX), row("ben", 0), row("cat", 1)], vec![]));
        // One that no reader has exactly.
        area.write_record(&Record { generation: REVISION_MAX + 1, ..sample("ann") }).unwrap();
        assert_eq!(look(), (vec![row("ben", 0), row("cat", 1)], vec!["ann".into()]));
        std::fs::write(d.join("area/users/ben.json"), "{").unwrap();
        assert_eq!(look(), (vec![row("cat", 1)], vec!["ann".into(), "ben".into()]));
        // Of what was changed itself it is not known. Another's damage costs nobody else
        // an answer, for as long as it lasts.
        assert_eq!(["ann", "ben", "cat", "gone"].map(&mut said), [Said::NotKnown, Said::NotKnown, Said::Done(8), Said::Done(8)]);
        std::fs::remove_dir_all(d.join("area/users")).unwrap();
        assert!(super::look(&area, &[7; 32], |_| "active", |_| false).is_err());
        assert_eq!(["ben", "cat"].map(&mut said), [Said::NotKnown, Said::NotKnown]);
        std::fs::remove_dir_all(d).unwrap();
    }
}
