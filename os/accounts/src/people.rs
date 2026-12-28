//! The accounts of the computer, told to each person who is signed in (task
//! T1813; spec 26 section 18.4). com.rougeos.Accounts.varlink is the truth for
//! what is in it and what a reader may take from it.
//!
//! No request: the service writes one file for each signed-in account,
//! `/run/rouge/accounts-list/<uid>.json`, root's, readable by that account's
//! group. An administrator's has everybody, anyone else's their own account
//! alone. `look` reads the accounts as they are, `Files` writes what changed.

use crate::answer;
use crate::ask;
use crate::events::Events;
use crate::pair;
use crate::record::{Record, Res, KIND_PASSWORD, KIND_RECOVERY};
use crate::store::Area;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

pub const DIR: &str = "/run/rouge/accounts-list";
/// The highest whole number that every reader of JSON has exactly.
pub const REVISION_MAX: u64 = (1 << 53) - 1;

/// An account, and what `own::state` says of its folder.
pub struct Person {
    record: Record,
    state: &'static str,
    /// What happened to their keys, for themself alone.
    events: Res<Events>,
}

/// Every account whose record can be read, by name.
pub struct All {
    people: Vec<Person>,
    /// Whether that is every account there is.
    complete: bool,
    /// The administrators' pair, where there is one that somebody can open.
    pair: Option<String>,
}

/// The accounts as they are now. `key`: the area's.
pub fn look(area: &Area, key: &[u8], state: impl Fn(&str) -> &'static str) -> Res<All> {
    let mut all = All { people: Vec::new(), complete: true, pair: pair::current_in(area, key)? };
    for name in area.record_names()? {
        match area.read_record(&name) {
            Ok(Some(record)) if record.generation <= REVISION_MAX => all.people.push(Person { record, state: state(&name), events: area.events(&name) }),
            // Wiped since the names were read.
            Ok(None) => {}
            _ => all.complete = false,
        }
    }
    Ok(all)
}

/// What the file of `reader` says.
fn list(all: &All, reader: &Record) -> Value {
    let another = all.people.iter().any(|p| p.record.admin && p.record.user_name != reader.user_name);
    let pair = all.pair.as_deref();
    let resets = reader.admin && ask::reset_waits_for(reader, pair).is_none();
    let rows = all.people.iter().filter_map(|p| {
        let own = p.record.user_name == reader.user_name;
        (own || reader.admin).then(|| row(p, own, another, pair, resets))
    });
    json!({"version": 1, "complete": all.complete || !reader.admin, "accounts": rows.collect::<Vec<_>>()})
}

/// `another`: there is an administrator beside the reader; `pair`: as in `All`;
/// `resets`: the reader could give others a new password.
fn row(p: &Person, own: bool, another: bool, pair: Option<&str>, resets: bool) -> Value {
    let r = &p.record;
    let has_way_in = pair.is_some_and(|p| pair::has_way_in(r, p));
    // They cannot become an administrator before they have signed in once.
    let needs_sign_in = !own && !r.admin && r.public.is_none();
    let mut may = match (own, r.provisional, r.admin, another) {
        // Only an administrator has another's row, so that one is never the last
        // (D131).
        (false, ..) if needs_sign_in => vec!["remove"],
        (false, ..) => vec!["remove", "administrator"],
        (true, true, ..) => vec![],
        (true, false, false, _) => vec!["change", "password", "recovery_key", "remove"],
        // The last administrator stays one (D131).
        (true, false, true, false) => vec!["change", "password", "recovery_key"],
        (true, false, true, true) => vec!["change", "password", "recovery_key", "remove", "administrator"],
    };
    // Off by anybody for themselves, on by an administrator alone (D534).
    if !own || r.admin || r.app_data_changes {
        may.push("app_data_changes");
    }
    if own && r.admin && !r.provisional {
        may.push("add");
    }
    if own && !r.provisional && ask::may_switch_protection(r, pair).is_ok() {
        may.push("advanced_protection");
    }
    if !own && has_way_in && resets {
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
        if !r.admin {
            v["advanced_protection"] = json!(!has_way_in);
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
    }
    v
}

/// The files, in a folder of root's that anyone may list and watch.
pub struct Files {
    dir: PathBuf,
    /// What could not be done with them at the last try, said once.
    fault: Option<String>,
}

impl Files {
    pub fn new(dir: &Path) -> Files {
        Files { dir: dir.into(), fault: None }
    }

    /// Whether all was done at the last try.
    pub fn is_whole(&self) -> bool {
        self.fault.is_none()
    }

    /// Each signed-in account's file, where its text changed, and no other: no
    /// file says "not known", so an old one is not left where there is no new
    /// one, whatever the reason.
    pub fn write(&mut self, all: &Res<All>) {
        let mut faults = Vec::new();
        let files: BTreeMap<String, (u32, String)> = match all {
            Ok(all) => {
                // Without what happened to their keys nobody is told the rest, as if
                // nothing had.
                let mut is_whole = |p: &&Person| p.events.as_ref().inspect_err(|e| faults.push(e.to_string())).is_ok();
                let readers = all.people.iter().filter(|p| p.state == "active").filter(&mut is_whole).map(|p| &p.record);
                readers.map(|r| (format!("{}.json", r.uid), (r.gid, format!("{}\n", list(all, r))))).collect()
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
        answer::say_once(&mut self.fault, "accounts", &self.dir, faults.into_iter().next());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::events::{Event, What};
    use crate::record::{sample, Key, Locked, KIND_ADMINISTRATOR};
    use crate::store::temp_dir;
    use std::os::unix::fs::{MetadataExt, PermissionsExt};

    fn person(uid: u32, name: &str, admin: bool, state: &'static str) -> Person {
        // SAFETY: no arguments. The group a test may give a file to.
        let gid = unsafe { libc::getgid() };
        let public = Some("d".repeat(64));
        Person { record: Record { uid, gid, admin, public, luks_uuid: format!("id-{name}"), ..sample(name) }, state, events: Ok(Events::default()) }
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

    fn everybody() -> All {
        All { people: vec![person(1000, "ann", true, "active"), person(1001, "ben", false, "active"), person(1002, "cat", false, "active"),
                           person(1003, "dan", true, "active"), person(1004, "eve", true, "inactive")], complete: true, pair: None }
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
            // The files of a later stage say what is not built yet.
            let Some(want) = e.get("list").filter(|_| e["stage"] != 5) else { continue };
            let text = |v: &Value| v.as_str().map(String::from);
            let known = |a: &Value| {
                let says = |word: &str| a["known_to_administrator"].as_array().is_some_and(|all| all.iter().any(|w| w == word));
                [("password", KIND_PASSWORD), ("recovery_key", KIND_RECOVERY)].iter()
                    .filter_map(|(word, kind)| if says(word) { Some(kind.to_string()) } else { says("unknown").then(|| format!("{kind}?")) }).collect()
            };
            // What an administrator is told of who can give a new password follows
            // from the copy and the key that each has.
            let has_lock = |a: &Value| if a["administrator"] == true { a["reset_waits_for"] != "another_administrator" } else {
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
                record: with(has_lock(a), Record {
                    public: a.get("needs_sign_in").is_none().then(|| "d".repeat(64)),
                    user_name: text(&a["name"]).unwrap(),
                    luks_uuid: text(&a["account"]).unwrap(),
                    generation: a["revision"].as_u64().unwrap(),
                    admin: a["administrator"].as_bool().unwrap(),
                    app_data_changes: a["app_data_changes"].as_bool().unwrap(),
                    provisional: a.get("display_name").is_none(),
                    real_name: text(&a["display_name"]).unwrap_or_default(),
                    language: text(&a["language"]),
                    more_languages: a["more_languages"].as_array().into_iter().flatten().filter_map(text).collect(),
                    formats: text(&a["formats"]),
                    known: known(a),
                    layout: text(&a["keyboard"]["layout"]),
                    // Not said in a record that was made with a layout alone.
                    variant: text(&a["keyboard"]["variant"]).filter(|v| !v.is_empty()),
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
            let all = All { people, complete: want["complete"] == true && reader.admin, pair: Some(PAIR.into()) };
            assert_eq!(list(&all, &reader), *want, "{}", e["name"]);
            seen += 1;
        }
        assert_eq!(seen, 24);
    }

    /// The interface ties the three together: no display name, and nothing is
    /// known of the other two.
    #[test]
    fn of_a_record_taken_back_in_nothing_is_said_that_is_not_known() {
        let mut p = person(1000, "ann", false, "active");
        (p.record.language, p.record.layout) = (Some("de_CH.UTF-8".into()), Some("ch".into()));
        let said = |p: &Person| ["display_name", "language", "keyboard"].map(|k| row(p, true, false, None, false).get(k).is_some());
        assert_eq!((said(&p), &row(&p, true, false, None, false)["may"]), ([true; 3], &json!(["change", "password", "recovery_key", "remove"])));
        p.record.provisional = true;
        assert_eq!((said(&p), &row(&p, true, false, None, false)["may"]), ([false; 3], &json!([])));
        // To an administrator it is an account like the others.
        let theirs = row(&p, false, true, None, true);
        assert_eq!((&theirs["may"], &theirs["name"], theirs.get("display_name")), (&json!(["remove", "administrator", "app_data_changes"]), &json!("ann"), None));
    }

    /// Who may switch it, the row says; that it is on, every reader of the row.
    #[test]
    fn the_app_data_switch_is_offered_to_who_may_set_it() {
        for (own, admin, on, want) in [(true, false, false, false), (true, false, true, true), (true, true, false, true), (true, true, true, true),
                                       (false, false, false, true), (false, false, true, true)] {
            let mut p = person(1000, "ann", admin, "active");
            p.record.app_data_changes = on;
            for provisional in [false, true] {
                p.record.provisional = provisional;
                let r = row(&p, own, true, None, false);
                assert_eq!(r["app_data_changes"], json!(on));
                assert_eq!(r["may"].as_array().unwrap().contains(&json!("app_data_changes")), want, "{own} {admin} {on} {provisional}");
            }
        }
    }

    /// Of two administrators one removes their own account: the other is the last
    /// one, and may do neither to themself from then on. An administrator who has
    /// not signed in since their account was taken back in counts as any other.
    #[test]
    fn who_is_left_as_the_only_administrator_may_not_be_removed() {
        let two = [person(1000, "ann", true, "active"), person(1001, "ben", true, "active"), person(1002, "cat", false, "active")];
        let mut all = All { people: two.into(), complete: true, pair: None };
        let may = |all: &All| {
            let rows = list(all, &all.people[0].record)["accounts"].as_array().unwrap().clone();
            rows.into_iter().map(|r| r["may"].clone()).collect::<Vec<_>>()
        };
        let another = json!(["remove", "administrator", "app_data_changes"]);
        for provisional in [false, true] {
            all.people[1].record.provisional = provisional;
            assert_eq!(may(&all), [json!(["change", "password", "recovery_key", "remove", "administrator", "app_data_changes", "add"]), another.clone(), another.clone()]);
        }
        all.people.remove(1);
        assert_eq!(may(&all), [json!(["change", "password", "recovery_key", "app_data_changes", "add"]), another]);
    }

    /// Who added the account is told nothing of it afterwards.
    #[test]
    fn what_an_administrator_knows_is_said_on_ones_own_row_alone() {
        let mut p = person(1000, "ann", false, "active");
        assert_eq!(row(&p, true, false, None, false).get("known_to_administrator"), None);
        p.record.known = vec!["password".into(), KIND_RECOVERY.into()];
        assert_eq!(row(&p, true, false, None, false)["known_to_administrator"], json!(["password", "recovery_key"]));
        assert_eq!(row(&p, false, true, None, true).get("known_to_administrator"), None);
        for provisional in [false, true] {
            p.record.provisional = provisional;
            for (known, want) in [(["password?", "recovery?"], json!(["unknown"])), (["password", "recovery?"], json!(["password", "unknown"])),
                                  (["password?", "recovery"], json!(["recovery_key", "unknown"]))] {
                p.record.known = known.map(String::from).into();
                assert_eq!(row(&p, true, false, None, false)["known_to_administrator"], want);
                assert_eq!(row(&p, false, true, None, true).get("known_to_administrator"), None);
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
            // A lock of a pair that is no more opens nothing, and without one there is nothing to switch.
            (&[], true, Some("another"), true, true), (&[], true, None, true, false)] {
            let p = ben(known, is_open);
            let own = row(&p, true, true, pair, false);
            assert_eq!((&own["advanced_protection"], says(&own, "advanced_protection")), (&json!(is_protected), may), "{known:?} {is_open} {pair:?}");
            assert!(!says(&own, "reset_password"));
            for resets in [true, false] {
                let theirs = row(&p, false, true, pair, resets);
                assert_eq!((says(&theirs, "reset_password"), theirs.get("advanced_protection")), (resets && !is_protected, None));
            }
        }
        // What the reader waits for is theirs to know, and nobody else is offered it.
        let mut ann = person(1000, "ann", true, "active");
        let mut waits = |known: &[&str], has_copy: bool| {
            ann.record.known = known.iter().map(|k| k.to_string()).collect();
            ann.record.copy = None;
            let ann = Person { record: if has_copy { open(ann.record.clone()) } else { ann.record.clone() }, state: "active", events: Ok(Events::default()) };
            let all = All { people: vec![ann, ben(&[], true)], complete: true, pair: Some(PAIR.into()) };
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
        let mut all = everybody();
        let mut used = Events::default();
        used.add(&Event::now(What::RecoveryKeyUsed, None).unwrap());
        all.people[1].events = Ok(used);
        all.people[2].events = Err("cat: the entries: Input/output error".into());
        files.write(&Ok(all));
        assert_eq!(files.fault.as_deref(), Some("cat: the entries: Input/output error"));
        let now = says(&d.join("list"));
        assert_eq!(now.keys().collect::<Vec<_>>(), ["1000.json", "1001.json", "1003.json"]);
        assert_eq!(now["1001.json"].1["accounts"][0]["events"][0]["what"], "recovery_key_used");
        assert_eq!(now["1000.json"].1["accounts"][1].get("events"), None);
        std::fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn from_the_first_step_of_a_sign_in_to_the_last_of_a_sign_out() {
        for (state, want) in [("inactive", json!(false)), ("opening", json!(true)), ("active", json!(true)), ("closing", json!(true)),
                              ("unknown", Value::Null)] {
            assert_eq!(row(&person(1000, "ann", false, state), false, false, None, false)["signed_in"], want, "{state}");
        }
    }

    #[test]
    fn a_change_of_one_account_is_written_for_that_one_and_the_administrators() {
        let d = temp_dir("people");
        let dir = d.join("list");
        let mut files = Files::new(&dir);
        let mut all = everybody();
        let mut now = |all: &All| {
            files.write(&Ok(All { people: all.people.iter().map(|p| Person { record: p.record.clone(), state: p.state, events: p.events.clone() }).collect(),
                                 complete: all.complete, pair: None }));
            assert_eq!(files.fault, None);
            says(&dir)
        };
        let first = now(&all);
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
        assert_eq!(now(&all), first);

        // Ben's display name: his file, Ann's and Dan's, and not Cat's.
        all.people[1].record.real_name = "Benjamin".into();
        all.people[1].record.generation += 1;
        let second = now(&all);
        assert_eq!(written(&first, &second), ["1000.json", "1001.json", "1003.json"]);
        assert_eq!(second["1000.json"].1["accounts"][1]["display_name"], "Benjamin");

        // Dan no administrator any more: he has his own row alone, and every
        // row that did not change has the revision it had.
        all.people[3].record.admin = false;
        all.people[3].record.generation += 1;
        let third = now(&all);
        assert_eq!(written(&second, &third), ["1000.json", "1003.json"]);
        assert_eq!(third["1003.json"].1["accounts"], json!([row(&all.people[3], true, true, None, false)]));

        // Somebody's record cannot be read: the administrators are told that
        // the list is not whole, with every revision as it was.
        let eve = all.people.pop().unwrap();
        all.complete = false;
        let fourth = now(&all);
        assert_eq!(written(&third, &fourth), ["1000.json"]);
        assert_eq!((&fourth["1000.json"].1["complete"], &fourth["1003.json"].1["complete"]), (&json!(false), &json!(true)));
        // Readable again, and Cat's not, nor is she told anything.
        all.people.push(eve);
        let cat = all.people.remove(2);
        let fifth = now(&all);
        assert_eq!(fifth.keys().collect::<Vec<_>>(), ["1000.json", "1001.json", "1003.json"]);
        // Ben has a file only while his folder is open, and the administrator
        // is told from the first step of a sign-out to the last.
        all.people.insert(2, cat);
        all.complete = true;
        for (state, signed_in) in [("closing", json!(true)), ("inactive", json!(false)), ("opening", json!(true)), ("unknown", Value::Null)] {
            all.people[1].state = state;
            let without = now(&all);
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
        files.write(&Ok(everybody()));
        // What a killed service left half written, and a stranger's.
        std::fs::write(dir.join("1000.new"), "{").unwrap();
        std::fs::write(dir.join("7.json"), "{}").unwrap();
        files.write(&Ok(everybody()));
        assert_eq!((names(), &files.fault), (vec!["1000.json".into(), "1001.json".into(), "1002.json".into(), "1003.json".into()], &None));

        // Ben's new one cannot be written: his goes, the others' are written.
        std::fs::create_dir(dir.join("1001.new")).unwrap();
        let mut all = everybody();
        all.people[1].record.generation = 2;
        files.write(&Ok(all));
        let left = |n: &str| dir.join(n).exists();
        assert_eq!(["1000.json", "1001.json", "1002.json", "1003.json"].map(left), [true, false, true, true]);
        let ann: Value = serde_json::from_slice(&std::fs::read(dir.join("1000.json")).unwrap()).unwrap();
        assert_eq!(ann["accounts"][1]["revision"], 2);
        assert!(files.fault.is_some());
        // Tried again at the next writing.
        std::fs::remove_dir(dir.join("1001.new")).unwrap();
        files.write(&Ok(everybody()));
        assert_eq!((names().len(), &files.fault), (4, &None));

        // It is made, but cannot be put in place, nor what is there be taken
        // away: nothing half done is left, and both are said.
        let ben = dir.join("1001.json");
        std::fs::remove_file(&ben).unwrap();
        std::fs::create_dir(&ben).unwrap();
        files.write(&Ok(everybody()));
        assert!(!dir.join("1001.new").exists());
        let fault = files.fault.clone().unwrap();
        assert!(fault.starts_with("1001.json: ") && fault.contains("the old one cannot be taken away"), "{fault}");
        std::fs::remove_dir(&ben).unwrap();
        files.write(&Ok(everybody()));
        assert_eq!((names().len(), &files.fault), (4, &None));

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
            let all = look(&area, &[7; 32], |_| "active").unwrap();
            (all.people.iter().map(|p| (p.record.user_name.clone(), p.record.generation)).collect::<Vec<_>>(), all.complete)
        };
        let row = |name: &str, generation| (name.to_string(), generation);
        assert_eq!(look(), (vec![row("ann", REVISION_MAX), row("ben", 0), row("cat", 1)], true));
        // One that no reader has exactly.
        area.write_record(&Record { generation: REVISION_MAX + 1, ..sample("ann") }).unwrap();
        assert_eq!(look(), (vec![row("ben", 0), row("cat", 1)], false));
        std::fs::write(d.join("area/users/ben.json"), "{").unwrap();
        assert_eq!(look(), (vec![row("cat", 1)], false));
        std::fs::remove_dir_all(d.join("area/users")).unwrap();
        assert!(super::look(&area, &[7; 32], |_| "active").is_err());
        std::fs::remove_dir_all(d).unwrap();
    }
}
