//! What a person's own programs may ask of the service (task T1813; spec 26
//! section 18.4): the socket `/run/rouge/accounts-ask`, Varlink's messages, one
//! call a connection. com.rougeos.Accounts.varlink is the truth for the calls and for
//! how each can end; what there is to read is in people.rs's files.
//!
//! The kernel says who calls (os/peer). A caller that is not a person's program
//! outside a sandbox is refused before anything is read, and no call names the
//! account that it is about where that is the caller's own.

use crate::check;
use crate::own;
use crate::people::REVISION_MAX;
use crate::record::{self, Record, Res};
use crate::steps::{self, Ctx};
use crate::store::Area;
use crate::turns;
use crate::util;
use rouge_peer::{read_message, write_message, ReadError, Slots};
use serde::de::IgnoredAny;
use serde::{Deserialize, Deserializer};
use serde_json::{json, Value};
use std::io;
use std::os::unix::net::UnixStream;
use std::time::Duration;

pub const SOCKET: &str = "/run/rouge/accounts-ask";
const INTERFACE: &str = "com.rougeos.Accounts";
/// The longest call.
const MESSAGE_MAX: usize = 8192;
/// The longest a call takes to arrive, and its reply to be taken.
const TIME: Duration = Duration::from_secs(10);
/// Connections at once: of one person, and of all of them.
const PER_PERSON: usize = 4;
const TOTAL: usize = 32;

/// How a call ended.
#[derive(Debug, PartialEq)]
pub enum Said {
    /// Changed, or so already: the account's revision.
    Done(u64),
    Refused(&'static str),
    /// Refused for the value of this parameter.
    Value(&'static str),
    NotKnown,
    NotYet,
    BadRequest,
}

impl Said {
    fn message(&self) -> String {
        let (error, parameters) = match self {
            Said::Done(revision) => return json!({"parameters": {"revision": revision}}).to_string(),
            Said::Refused(reason) => ("Refused", json!({"reason": reason})),
            Said::Value(field) => ("Refused", json!({"reason": "value", "field": field})),
            Said::NotKnown => ("NotKnown", json!({})),
            Said::NotYet => ("NotYet", json!({})),
            Said::BadRequest => ("BadRequest", json!({})),
        };
        json!({"error": format!("{INTERFACE}.{error}"), "parameters": parameters}).to_string()
    }

    /// The end of a change that was begun, for ops.log.
    pub fn logged(&self) -> Value {
        match self {
            Said::Done(_) => json!({"ok": true}),
            Said::Refused(reason) => json!({"ok": false, "error": reason}),
            _ => json!({"ok": false, "error": "not known whether it was done"}),
        }
    }
}

// --- the calls ----------------------------------------------------------------------

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Call<P> {
    method: String,
    parameters: Option<P>,
    #[serde(default)]
    more: bool,
}

/// What a person changes of their own account: only what is named.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Change {
    revision: u64,
    #[serde(default, deserialize_with = "given")]
    display_name: Option<String>,
    #[serde(default, deserialize_with = "given")]
    language: Option<String>,
    #[serde(default, deserialize_with = "given")]
    keyboard: Option<Keyboard>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Keyboard {
    layout: String,
    variant: String,
}

/// A field that is there has a value: null is none.
fn given<'de, D: Deserializer<'de>, T: Deserialize<'de>>(d: D) -> Result<Option<T>, D::Error> {
    T::deserialize(d).map(Some)
}

impl Change {
    /// The parameter that cannot be like that.
    fn fault(&self) -> Option<&'static str> {
        let name = |n: &String| !n.is_empty() && record::valid_real_name(n);
        // Empty: the computer's again.
        let language = |l: &String| l.is_empty() || record::valid_language(l);
        let keyboard = |k: &Keyboard| match k.layout.as_str() {
            "" => k.variant.is_empty(),
            // A variant is that of the layout in its place.
            layout => {
                let parts = |s: &str| s.split(',').count();
                record::valid_layout(layout) && record::valid_variant(&k.variant) && parts(&k.variant) <= parts(layout)
            }
        };
        if !self.display_name.as_ref().is_none_or(name) {
            Some("display_name")
        } else if !self.language.as_ref().is_none_or(language) {
            Some("language")
        } else if !self.keyboard.as_ref().is_none_or(keyboard) {
            Some("keyboard")
        } else {
            None
        }
    }

    fn put(&self, r: &mut Record) {
        if let Some(name) = &self.display_name {
            r.real_name = name.clone();
        }
        if let Some(language) = &self.language {
            r.language = Some(language.clone()).filter(|l| !l.is_empty());
        }
        if let Some(Keyboard { layout, variant }) = &self.keyboard {
            // A record may have a layout without saying that its variant is "".
            let now = (r.layout.as_deref().unwrap_or(""), r.variant.as_deref().unwrap_or(""));
            if now != (layout, variant) {
                (r.layout, r.variant) = if layout.is_empty() { (None, None) } else { (Some(layout.clone()), Some(variant.clone())) };
            }
        }
    }
}

/// The reply to a call. `is_administrator`: the caller, by the record as it is
/// now; `change`: does what it is asked.
fn answer(message: &[u8], is_administrator: impl FnOnce() -> Res<bool>, change: impl FnOnce(&Change) -> Said) -> Said {
    // The name alone at first: the rest of a call that is not looked at is
    // copied nowhere.
    let Ok(Call::<IgnoredAny> { method, .. }) = serde_json::from_slice(message) else { return Said::BadRequest };
    match method.strip_prefix(INTERFACE).and_then(|m| m.strip_prefix('.')) {
        Some("Change") => match serde_json::from_slice(message) {
            Ok(Call::<Change> { parameters: Some(asked), more: false, .. }) if asked.revision <= REVISION_MAX => {
                asked.fault().map_or_else(|| change(&asked), Said::Value)
            }
            _ => Said::BadRequest,
        },
        Some("SetPassword" | "RemoveOwn" | "NewRecoveryKey" | "Confirm") => Said::NotYet,
        Some("Add" | "Remove" | "SetAdministrator") => match is_administrator() {
            Ok(true) => Said::NotYet,
            Ok(false) => Said::Refused("not_allowed"),
            Err(_) => Said::Refused("failed"),
        },
        _ => Said::BadRequest,
    }
}

// --- who asks -----------------------------------------------------------------------

/// The name of the account of the user `uid`. `known`: the records as they
/// were last served. One that could not be read then may be readable again,
/// and its person's file says so already.
pub fn account(known: &[Record], area: &Area, uid: u32) -> Option<String> {
    let name = |v: &[Record]| v.iter().find(|r| r.uid == uid).map(|r| r.user_name.clone());
    name(known).or_else(|| match area.records() {
        Ok(v) => name(&v),
        Err(e) => {
            eprintln!("the account of user {uid}: {e}");
            None
        }
    })
}

/// Whether `name`, still the account of the user `uid`, is an administrator's.
pub fn is_administrator(area: &Area, uid: u32, name: &str) -> Res<bool> {
    match area.read_record(name) {
        Ok(r) => Ok(r.is_some_and(|r| r.uid == uid && r.admin)),
        Err(e) => {
            eprintln!("whether {name:?} is an administrator: {e}");
            Err(e)
        }
    }
}

// --- the change ---------------------------------------------------------------------

/// `want` made of the account `name` of the user `uid`, the caller holding its
/// lock with nothing left under way. `begin` is called before the first thing
/// is written, and not at all where nothing is.
pub fn change(ctx: &Ctx, uid: u32, name: &str, want: &Change, begin: impl FnOnce()) -> Said {
    let before = match ctx.area.read_record(name) {
        Ok(Some(r)) if r.uid == uid && r.generation == want.revision => r,
        // Changed, or gone since the caller was looked up, the name perhaps
        // another's by now.
        Ok(_) => return Said::Refused("changed"),
        Err(e) => {
            eprintln!("change {name:?}: {e}");
            return Said::Refused("failed");
        }
    };
    let failed = |why: &str| {
        eprintln!("change {name:?}: {why}");
        Said::Refused("failed")
    };
    // Before anything is compared: what is there is not what the person has.
    if before.provisional {
        return failed("the display name, language and keyboard are not known before the next sign-in");
    }
    let mut after = before.clone();
    want.put(&mut after);
    if after == before {
        return Said::Done(before.generation);
    }
    if before.generation == REVISION_MAX {
        return failed("there is no revision after this one");
    }
    after.generation += 1;
    begin();
    match steps::update(ctx, name, |r| want.put(r)) {
        Ok(r) => Said::Done(r.generation),
        Err(e) => {
            eprintln!("change {name:?}: {e}");
            // Finished or undone now, as after every request that fails, and
            // then looked at.
            match steps::recover(ctx, name) {
                Ok(Some(done)) => eprintln!("recovered: {done}"),
                Ok(None) => {}
                Err(e) => eprintln!("{name}: recovery after a failed request: {e}"),
            }
            match (ctx.area.read_intent(name), ctx.area.read_record(name)) {
                (Ok(None), Ok(Some(r))) if r == before => Said::Refused("failed"),
                (Ok(None), Ok(Some(r))) if r == after => Said::Done(r.generation),
                _ => Said::NotKnown,
            }
        }
    }
}

/// What an error from before the change began is called here.
pub fn not_begun(e: &str) -> Said {
    if e == turns::BUSY {
        Said::Refused("busy")
    } else if e.starts_with(steps::NEEDS_REPAIR) {
        Said::Refused("repair")
    } else {
        Said::Refused("failed")
    }
}

// --- the connection -----------------------------------------------------------------

/// One call of `account`, the caller's; None for one that may ask nothing,
/// which is told so before a byte of it is read.
fn serve_one(s: &mut UnixStream, account: Option<&str>, is_administrator: impl FnOnce(&str) -> Res<bool>,
             change: impl FnOnce(&UnixStream, &str, &Change) -> Said) {
    let said = match account {
        None => Said::Refused("not_allowed"),
        Some(name) => match read_message(s, MESSAGE_MAX, TIME) {
            Ok(mut message) => {
                let said = answer(&message, || is_administrator(name), |asked| change(s, name, asked));
                util::zero_bytes(&mut message);
                said
            }
            Err(ReadError::TooLong) => Said::BadRequest,
            // Gone, or not a whole call in all that time.
            Err(_) => return,
        },
    };
    let _ = write_message(s, said.message().as_bytes(), TIME);
}

/// Make the socket and answer on it, on threads of its own.
pub fn start() -> io::Result<()> {
    let listener = check::listen(SOCKET, None)?;
    std::thread::Builder::new().name("ask".into()).spawn(move || loop {
        let refusal = Said::Refused("not_allowed").message().into_bytes();
        let e = rouge_peer::serve(&listener, &Slots::new(PER_PERSON, TOTAL), refusal, |mut s, caller| {
            let uid = caller.uid();
            let account = caller.is_user_unsandboxed().then(|| own::account(uid)).flatten();
            serve_one(&mut s, account.as_deref(), |name| own::is_administrator(uid, name), |s, name, asked| own::change(s, uid, name, asked));
        });
        eprintln!("accounts-ask: {e}; again in 10 s");
        std::thread::sleep(Duration::from_secs(10));
    })?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::steps::tests::{Bed, Imgs};
    use crate::steps::NoHook;
    use crate::store::crash;
    use std::io::{Read, Write};
    use std::time::Instant;

    fn examples() -> Vec<Value> {
        include_str!("../examples.jsonl").lines().map(|l| serde_json::from_str(l).unwrap()).collect()
    }

    /// The answer to a call of an ordinary person, and whether the change was
    /// asked for.
    fn said(message: &[u8]) -> (Said, bool) {
        let mut asked = false;
        let said = answer(message, || Ok(false), |_| {
            asked = true;
            Said::Done(8)
        });
        (said, asked)
    }

    fn asked(parameters: Value) -> Change {
        serde_json::from_value(parameters).unwrap()
    }

    /// How a change ends, and whether it was begun.
    fn changed(ctx: &Ctx, uid: u32, name: &str, parameters: Value) -> (Said, bool) {
        let mut begun = false;
        let said = change(ctx, uid, name, &asked(parameters), || begun = true);
        (said, begun)
    }

    #[test]
    fn every_example_of_a_call_is_answered_by_its_stage() {
        let (mut now, mut later) = (0, 0);
        for e in examples() {
            let Some(call) = e.get("request") else { continue };
            let message = call.to_string();
            let as_administrator = answer(message.as_bytes(), || Ok(true), |c| Said::Done(c.revision + 1));
            if e.get("stage").is_none() {
                assert_eq!(as_administrator, Said::Done(8), "{call}");
                now += 1;
            } else {
                assert_eq!(as_administrator, Said::NotYet, "{call}");
                later += 1;
            }
        }
        assert_eq!((now, later), (7, 8));
    }

    #[test]
    fn every_end_is_as_its_example() {
        for (name, said) in [
            ("change-done", Said::Done(8)),
            ("refused-not-allowed", Said::Refused("not_allowed")),
            ("refused-changed", Said::Refused("changed")),
            ("refused-value-display-name", Said::Value("display_name")),
            ("refused-value-language", Said::Value("language")),
            ("refused-value-keyboard", Said::Value("keyboard")),
            ("refused-busy", not_begun(turns::BUSY)),
            ("refused-repair", not_begun(&format!("{}: ann: the password slot is gone", steps::NEEDS_REPAIR))),
            ("refused-failed", not_begun("an image that cannot be read")),
            ("not-known", Said::NotKnown),
            ("not-yet", Said::NotYet),
            ("bad-request", Said::BadRequest),
        ] {
            let example = examples().into_iter().find(|e| e["name"] == name).unwrap();
            assert_eq!(serde_json::from_str::<Value>(&said.message()).unwrap(), example["answer"], "{name}");
        }
    }

    #[test]
    fn every_call_of_the_interface_is_known_and_no_other() {
        let methods: Vec<&str> = include_str!("../com.rougeos.Accounts.varlink").lines()
            .filter_map(|l| l.strip_prefix("method ")?.split('(').next()).collect();
        assert_eq!(methods.len(), 8);
        for m in methods {
            let call = |name: &str| json!({"method": name, "parameters": {"revision": 7}}).to_string();
            assert_ne!(said(call(&format!("{INTERFACE}.{m}")).as_bytes()).0, Said::BadRequest, "{m}");
            for other in [m.to_string(), format!("{INTERFACE}{m}"), format!("{INTERFACE}.{m}2"), format!("com.rougeos.Account.{m}")] {
                assert_eq!(said(call(&other).as_bytes()).0, Said::BadRequest, "{other}");
            }
        }
    }

    #[test]
    fn a_call_that_is_not_as_written_asks_for_nothing() {
        let of = |parameters: &str| format!(r#"{{"method":"com.rougeos.Accounts.Change","parameters":{parameters}}}"#);
        assert_eq!(said(of(r#"{"revision":0}"#).as_bytes()), (Said::Done(8), true));
        assert_eq!(said(of(r#"{"revision":9007199254740991}"#).as_bytes()), (Said::Done(8), true));
        for bad in [
            "", "{", "[]", "null", "{}", r#"{"method":7}"#, r#"{"method":"com.rougeos.Accounts.Change"}"#,
            r#"{"method":"com.rougeos.Accounts.Change","parameters":null}"#,
            r#"{"method":"com.rougeos.Accounts.Change","parameters":{"revision":7},"more":true}"#,
            r#"{"method":"com.rougeos.Accounts.Change","parameters":{"revision":7},"oneway":true}"#,
            r#"{"method":"com.rougeos.Accounts.Change","parameters":{"revision":7}} {}"#,
            r#"{"method":"com.rougeos.Accounts.SetPassword","method":"com.rougeos.Accounts.Change","parameters":{"revision":7}}"#,
        ].map(String::from).into_iter().chain([
            "{}", r#"{"revision":-1}"#, r#"{"revision":7.0}"#, r#"{"revision":"7"}"#, r#"{"revision":9007199254740992}"#,
            r#"{"revision":7,"revision":8}"#, r#"{"revision":7,"display_name":null}"#, r#"{"revision":7,"language":null}"#,
            r#"{"revision":7,"keyboard":null}"#, r#"{"revision":7,"keyboard":{"layout":"ch"}}"#, r#"{"revision":7,"keyboard":"ch"}"#,
            r#"{"revision":7,"keyboard":{"layout":"ch","variant":"","model":""}}"#, r#"{"revision":7,"administrator":true}"#,
            r#"{"revision":7,"account":"4f0c6a52-9d1e-4b7a-8c35-2e6f1b90d7a1"}"#, r#"{"revision":7,"display_name":7}"#,
        ].map(of)) {
            assert_eq!(said(bad.as_bytes()), (Said::BadRequest, false), "{bad}");
        }
        assert_eq!(said(b"{\"method\":\"\xff\"}"), (Said::BadRequest, false));
    }

    #[test]
    fn who_asks_for_more_than_their_own_is_refused_whatever_else_the_call_says() {
        for m in ["Add", "Remove", "SetAdministrator"] {
            for parameters in ["{}", "7", r#"{"account":"x","password":"x","signed_in":"perhaps"}"#] {
                let call = format!(r#"{{"method":"com.rougeos.Accounts.{m}","parameters":{parameters}}}"#);
                for (administrator, want) in [(Ok(false), Said::Refused("not_allowed")), (Ok(true), Said::NotYet), (Err("ann: no such account".into()), Said::Refused("failed"))] {
                    assert_eq!(answer(call.as_bytes(), || administrator, |_| unreachable!()), want, "{call}");
                }
            }
        }
    }

    #[test]
    fn a_value_that_cannot_be_is_named_as_the_call_names_it() {
        let long = |n: usize| "é".repeat(n);
        for (parameters, want) in [
            (json!({"display_name": ""}), Some("display_name")),
            (json!({"display_name": "Ann\nB"}), Some("display_name")),
            (json!({"display_name": "Ann:B"}), Some("display_name")),
            (json!({"display_name": long(257)}), Some("display_name")),
            (json!({"display_name": long(256)}), None),
            (json!({"language": "fr CH"}), Some("language")),
            (json!({"language": "../x"}), Some("language")),
            (json!({"language": ""}), None),
            (json!({"keyboard": {"layout": "", "variant": "fr"}}), Some("keyboard")),
            (json!({"keyboard": {"layout": "ch\nX", "variant": ""}}), Some("keyboard")),
            (json!({"keyboard": {"layout": "ch", "variant": "f r"}}), Some("keyboard")),
            (json!({"keyboard": {"layout": "", "variant": ""}}), None),
            (json!({"keyboard": {"layout": "us,ch", "variant": ",fr"}}), None),
            (json!({"keyboard": {"layout": "us,ch", "variant": "intl"}}), None),
            (json!({"keyboard": {"layout": "us", "variant": ",fr"}}), Some("keyboard")),
            (json!({"keyboard": {"layout": "us,ch", "variant": ",fr,"}}), Some("keyboard")),
        ] {
            let mut call = parameters.clone();
            call["revision"] = json!(7);
            let message = json!({"method": "com.rougeos.Accounts.Change", "parameters": call}).to_string();
            assert_eq!(said(message.as_bytes()), want.map_or((Said::Done(8), true), |f| (Said::Value(f), false)), "{parameters}");
        }
    }

    #[test]
    fn a_change_is_of_what_is_named_and_of_the_revision_that_was_seen() {
        let b = Bed::new("ask");
        b.account("ann", "pw");
        let images = Imgs(b.disk.clone());
        let ctx = b.ctx(&images, &NoHook);
        let record = || b.area.read_record("ann").unwrap().unwrap();
        let first = record();
        let ask = |parameters: Value| {
            let before = record().generation;
            let (said, begun) = changed(&ctx, first.uid, "ann", parameters);
            // Begun is what the logs have, and what everybody's files are looked at after.
            assert_eq!(begun, record().generation != before, "{said:?}");
            said
        };
        let now = |r: &Record| (r.generation, r.real_name.clone(), r.language.clone(), r.layout.clone(), r.variant.clone());
        let some = |s: &str| Some(s.to_string());

        assert_eq!(ask(json!({"revision": 1, "display_name": "Ann M"})), Said::Done(2));
        assert_eq!(now(&record()), (2, "Ann M".into(), None, None, None));
        // Pressed again: the first press counted.
        assert_eq!(ask(json!({"revision": 1, "display_name": "Ann M"})), Said::Refused("changed"));
        assert_eq!(ask(json!({"revision": 2, "language": "de_CH.UTF-8", "keyboard": {"layout": "us", "variant": ""}})), Said::Done(3));
        assert_eq!(now(&record()), (3, "Ann M".into(), some("de_CH.UTF-8"), some("us"), some("")));
        // What is so already stays, and the revision with it, also where the
        // record leaves out that there is no variant.
        let same = json!({"revision": 3, "display_name": "Ann M", "language": "de_CH.UTF-8", "keyboard": {"layout": "us", "variant": ""}});
        b.area.write_record(&Record { variant: None, ..record() }).unwrap();
        for nothing in [same, json!({"revision": 3})] {
            assert_eq!(ask(nothing), Said::Done(3));
            assert_eq!(now(&record()), (3, "Ann M".into(), some("de_CH.UTF-8"), some("us"), None));
        }
        assert_eq!(ask(json!({"revision": 3, "language": "", "keyboard": {"layout": "", "variant": ""}})), Said::Done(4));
        // Nothing but what was asked is another than at first.
        assert_eq!(record(), Record { generation: 4, real_name: "Ann M".into(), ..first.clone() });

        // The name is another person's by now, or nobody's.
        let want = json!({"revision": 4, "display_name": "X"});
        assert_eq!(changed(&ctx, first.uid + 1, "ann", want.clone()), (Said::Refused("changed"), false));
        assert_eq!(changed(&ctx, first.uid, "ben", want.clone()), (Said::Refused("changed"), false));
        // Not known what it would change, nor what is so already; and no
        // revision left.
        b.area.write_record(&Record { provisional: true, ..record() }).unwrap();
        for any in [want.clone(), json!({"revision": 4, "display_name": "Ann M"}), json!({"revision": 4})] {
            assert_eq!(ask(any), Said::Refused("failed"));
        }
        b.area.write_record(&Record { provisional: false, generation: REVISION_MAX, ..record() }).unwrap();
        assert_eq!(ask(json!({"revision": REVISION_MAX, "display_name": "X"})), Said::Refused("failed"));
        assert_eq!(record().real_name, "Ann M");
        std::fs::write(b.dir.join("accounts/users/ann.json"), "{").unwrap();
        assert_eq!(changed(&ctx, first.uid, "ann", want), (Said::Refused("failed"), false));
    }

    /// The change is cut short, and the record that is found then has the next
    /// revision, but is not the one that was to be written.
    #[test]
    fn another_record_with_the_revision_that_was_to_be_is_not_this_change() {
        struct Meanwhile<'a>(&'a Area);
        impl steps::Hook for Meanwhile<'_> {
            fn at(&self, op: &str, user: &str, step: u32) -> Res<()> {
                assert_eq!((op, step), ("update", 1));
                let r = self.0.read_record(user)?.unwrap();
                self.0.write_record(&Record { generation: r.generation + 1, real_name: "Another".into(), ..r })?;
                self.0.remove_intent(user)?;
                Err("cut short".into())
            }
        }
        let b = Bed::new("ask-another");
        b.account("ann", "pw");
        let images = Imgs(b.disk.clone());
        let hook = Meanwhile(&b.area);
        let ctx = b.ctx(&images, &hook);
        let uid = b.area.read_record("ann").unwrap().unwrap().uid;
        assert_eq!(changed(&ctx, uid, "ann", json!({"revision": 1, "display_name": "Ann M"})), (Said::NotKnown, true));
    }

    #[test]
    fn whose_program_it_is_and_what_they_may_is_read_from_the_records_as_they_are() {
        let b = Bed::new("ask-who");
        b.account("ann", "pw");
        let ann = b.area.read_record("ann").unwrap().unwrap();
        let path = b.dir.join("accounts/users/ann.json");
        let whole = std::fs::read(&path).unwrap();
        let known = [ann.clone()];
        let name = Some("ann".to_string());
        assert_eq!(account(&known, &b.area, ann.uid), name);
        assert_eq!(account(&known, &b.area, ann.uid + 1), None);
        let administrator = |uid| is_administrator(&b.area, uid, "ann");
        assert_eq!((administrator(ann.uid), administrator(ann.uid + 1)), (Ok(true), Ok(false)));
        assert_eq!(is_administrator(&b.area, ann.uid, "ben"), Ok(false));

        // It could not be read as the records were served, and still cannot.
        std::fs::write(&path, "{").unwrap();
        let served = b.area.records().unwrap();
        assert_eq!((served.len(), account(&served, &b.area, ann.uid)), (0, None));
        assert!(administrator(ann.uid).is_err());
        // Readable again, before they are served again.
        std::fs::write(&path, whole).unwrap();
        assert_eq!(account(&served, &b.area, ann.uid), name);
        b.area.write_record(&Record { admin: false, ..ann.clone() }).unwrap();
        assert_eq!(administrator(ann.uid), Ok(false));
    }

    #[test]
    fn the_log_has_the_end_that_the_caller_is_told() {
        assert_eq!(Said::Done(8).logged(), json!({"ok": true}));
        assert_eq!(Said::Refused("failed").logged(), json!({"ok": false, "error": "failed"}));
        assert_eq!(Said::NotKnown.logged()["ok"], false);
    }

    /// The change with a fault at each point where something is written: one
    /// that passes, and one that lasts. What it says is what the next look at
    /// the account finds.
    #[test]
    fn what_a_change_says_is_so_whatever_failed() {
        for passing in [true, false] {
            let (mut ends, mut n) = (Vec::new(), 0);
            loop {
                n += 1;
                let b = Bed::new(&format!("ask-fault-{passing}-{n}"));
                b.account("ann", "pw");
                let images = Imgs(b.disk.clone());
                let ctx = b.ctx(&images, &NoHook);
                let uid = b.area.read_record("ann").unwrap().unwrap().uid;
                crash::ST.set(crash::State { armed: true, passing, kill_at: Some(n), ..Default::default() });
                let (said, begun) = changed(&ctx, uid, "ann", json!({"revision": 1, "display_name": "Ann M"}));
                assert!(begun);
                let reached = crash::ST.take().count >= n;
                // The service's next look, with nothing failing any more.
                steps::recover(&ctx, "ann").unwrap();
                let r = b.area.read_record("ann").unwrap().unwrap();
                assert!([(1, "ann"), (2, "Ann M")].contains(&(r.generation, r.real_name.as_str())), "{r:?}");
                match said {
                    Said::Done(2) => assert_eq!(r.generation, 2, "point {n}"),
                    Said::Refused("failed") => assert_eq!(r.generation, 1, "point {n}"),
                    Said::NotKnown => {}
                    ref other => panic!("{other:?} at point {n}"),
                }
                assert!(b.area.read_intent("ann").unwrap().is_none());
                if !reached {
                    assert_eq!(said, Said::Done(2));
                    break;
                }
                ends.push(said);
            }
            // Each end was met; only a fault that lasts leaves something not
            // known.
            assert!(ends.contains(&Said::Refused("failed")) && ends.contains(&Said::Done(2)), "{ends:?}");
            assert_eq!(ends.contains(&Said::NotKnown), !passing, "{ends:?}");
        }
    }

    /// What the service sends to a caller that has sent `bytes`.
    fn told(account: Option<&str>, bytes: &[u8]) -> Vec<u8> {
        let (mut near, mut far) = UnixStream::pair().unwrap();
        far.write_all(bytes).unwrap();
        serve_one(&mut near, account, |_| Ok(false), |_, name, asked| {
            assert_eq!((name, asked.revision), ("ann", 7));
            Said::Done(8)
        });
        drop(near);
        let mut got = Vec::new();
        let _ = far.read_to_end(&mut got);
        got
    }

    #[test]
    fn a_connection_is_one_call_of_no_more_than_its_length() {
        let framed = |s: Said| [s.message().as_bytes(), b"\0"].concat();
        let call = |length: usize| {
            let mut m = br#"{"method":"com.rougeos.Accounts.Change","parameters":{"revision":7}}"#.to_vec();
            m.resize(length, b' ');
            m.push(0);
            m
        };
        assert_eq!(told(Some("ann"), &call(80)), framed(Said::Done(8)));
        assert_eq!(told(Some("ann"), &call(8192)), framed(Said::Done(8)));
        assert_eq!(told(Some("ann"), &call(8193)), framed(Said::BadRequest));
        // Refused with nothing read: nothing was sent, and it is not waited for.
        let t = Instant::now();
        assert_eq!(told(None, b""), framed(Said::Refused("not_allowed")));
        assert!(t.elapsed() < TIME / 2);
    }
}
