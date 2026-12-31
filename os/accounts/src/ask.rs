//! What a person's own programs may ask of the service (task T1813; spec 26
//! section 18.4): the socket `/run/rouge/accounts-ask`, Varlink's messages, one
//! call a connection, and `Confirm` after one that shows a recovery key. com.rougeos.Accounts.varlink is the truth for the calls and for
//! how each can end; what there is to read is in people.rs's files.
//!
//! The kernel says who calls (os/peer). A caller that is not a person's program
//! outside a sandbox is refused before anything is read, and a call that can only
//! be about the caller's own account names none. A call with a
//! password leaves no copy of it here: rouge_peer::read_secret, then
//! signin::Password, and the parser only points into the first.

use crate::check::{self, Block};
use crate::first;
use crate::own;
use crate::pair::{self, Pair};
use crate::people::REVISION_MAX;
use crate::events::{Event, What};
use crate::record::{self, given, Privacy, Record, Res, KIND_PASSWORD, KIND_RECOVERY};
use crate::signin::Password;
use crate::steps::{self, Ctx, Did, NewKey, RecoveryKey};
use crate::store::Area;
use crate::tries;
use crate::turns;
use crate::util;
use rouge_peer::{read_message, read_secret, write_message, ReadError, Slots};
use serde::de::{Error, IgnoredAny};
use serde::{Deserialize, Deserializer};
use serde_json::{json, Value};
use std::io;
use std::os::fd::AsRawFd;
use std::os::unix::net::UnixStream;
use std::time::{Duration, Instant};

pub const SOCKET: &str = "/run/rouge/accounts-ask";
const INTERFACE: &str = "com.rougeos.Accounts";
/// The longest call.
const MESSAGE_MAX: usize = 8192;
/// The longest `Confirm`.
const CONFIRM_MAX: usize = 256;
/// The longest a call takes to arrive, and its reply to be taken.
const TIME: Duration = Duration::from_secs(10);
/// Connections at once: of one person, and of all of them.
const PER_PERSON: usize = 4;
const TOTAL: usize = 32;

/// How a call ended.
#[derive(Clone, Debug, PartialEq)]
pub enum Said {
    /// Changed, or so already: the account's revision.
    Done(u64),
    /// The caller's account is being removed.
    Begun,
    /// Another person's account is removed.
    Removed,
    /// The recovery key counts: the account it opens, and its revision.
    Confirmed(String, u64),
    Refused(&'static str),
    /// Refused for the value of this parameter.
    Value(&'static str),
    /// Refused: this parameter belongs to another account.
    Taken(&'static str),
    /// Refused until the person of this account has signed in once.
    NeedsSignIn(String),
    /// `password` is not right: the seconds until the next try.
    Wrong(u64),
    /// `password` was not looked at: the seconds until it can be.
    Early(u64),
    NotKnown,
    NotYet,
    BadRequest,
}

impl Said {
    fn message(&self) -> String {
        let (error, parameters) = match self {
            Said::Done(revision) => return json!({"parameters": {"revision": revision}}).to_string(),
            Said::Begun | Said::Removed => return json!({"parameters": {}}).to_string(),
            Said::Confirmed(account, revision) => return json!({"parameters": {"account": account, "revision": revision}}).to_string(),
            Said::Refused(reason) => ("Refused", json!({"reason": reason})),
            Said::Value(field) => ("Refused", json!({"reason": "value", "field": field})),
            Said::Taken(field) => ("Refused", json!({"reason": "taken", "field": field})),
            Said::NeedsSignIn(account) => ("Refused", json!({"reason": "needs_sign_in", "account": account})),
            Said::Wrong(seconds) => ("Refused", json!({"reason": "wrong", "seconds": seconds})),
            Said::Early(seconds) => ("Refused", json!({"reason": "early", "seconds": seconds})),
            Said::NotKnown => ("NotKnown", json!({})),
            Said::NotYet => ("NotYet", json!({})),
            Said::BadRequest => ("BadRequest", json!({})),
        };
        json!({"error": format!("{INTERFACE}.{error}"), "parameters": parameters}).to_string()
    }

    /// The end of a change that was begun, for ops.log.
    pub fn logged(&self) -> Value {
        match self {
            Said::Done(_) | Said::Begun | Said::Removed | Said::Confirmed(..) => json!({"ok": true}),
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

/// The parameters of a call that is as written.
fn parameters<'a, P: Deserialize<'a>>(message: &'a [u8]) -> Result<P, Said> {
    match serde_json::from_slice(message) {
        Ok(Call { parameters: Some(p), more: false, .. }) => Ok(p),
        _ => Err(Said::BadRequest),
    }
}

fn revision<'de, D: Deserializer<'de>>(d: D) -> Result<u64, D::Error> {
    u64::deserialize(d).and_then(|n| if n <= REVISION_MAX { Ok(n) } else { Err(D::Error::custom("a revision is below 2^53")) })
}

/// A call to be done. Its passwords are in memory of their own: nothing of the
/// message is needed any more.
enum Asked {
    Change(Change),
    SetPassword(SetPassword),
    /// `protects`: advanced protection goes on with the new key.
    NewRecoveryKey { own: Own, protects: bool },
    Unprotect(Own),
    RemoveOwn(Own),
    Add { password: Password, new: Add },
    Remove { password: Password, target: Target, signed_in: bool },
    SetAdministrator { password: Password, target: Target, administrator: bool },
    ResetPassword { password: Password, target: Target, new_password: Password },
    SetAppDataChanges { target: Target, on: bool },
    /// On with the password, else off.
    SetDevMode { revision: u64, on: Option<Password> },
}

/// The account that a call names, as its caller saw it.
pub struct Target {
    pub account: String,
    pub revision: u64,
}

/// The caller's own account, as they saw it, and their password.
pub struct Own {
    pub revision: u64,
    pub password: Password,
}

pub struct SetPassword {
    pub own: Own,
    pub new_password: Password,
}

/// The account that an administrator adds.
pub struct Add {
    pub name: String,
    pub display_name: String,
    pub first_password: Password,
    pub administrator: bool,
}

/// What a person changes of their own account: only what is named.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Change {
    #[serde(deserialize_with = "revision")]
    revision: u64,
    #[serde(default, deserialize_with = "given")]
    display_name: Option<String>,
    #[serde(default, deserialize_with = "given")]
    language: Option<String>,
    #[serde(default, deserialize_with = "given")]
    more_languages: Option<Vec<String>>,
    #[serde(default, deserialize_with = "given")]
    formats: Option<String>,
    #[serde(default, deserialize_with = "given")]
    keyboard: Option<Keyboard>,
    #[serde(default, deserialize_with = "given")]
    privacy: Option<Privacy>,
    /// "" alone: take "due" away.
    #[serde(default, deserialize_with = "given")]
    personal_setup: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Keyboard {
    layout: String,
    variant: String,
}

fn valid_display_name(n: &str) -> bool {
    !n.is_empty() && record::valid_new_real_name(n)
}

impl Change {
    /// The parameter that cannot be like that.
    fn fault(&self) -> Option<&'static str> {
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
        if !self.display_name.as_deref().is_none_or(valid_display_name) {
            Some("display_name")
        } else if !self.language.as_ref().is_none_or(language) {
            Some("language")
        } else if !self.more_languages.as_ref().is_none_or(|l| record::valid_more_languages(l)) {
            Some("more_languages")
        } else if !self.formats.as_ref().is_none_or(language) {
            Some("formats")
        } else if !self.keyboard.as_ref().is_none_or(keyboard) {
            Some("keyboard")
        } else if self.privacy.as_ref().is_some_and(|p| p.location == Some(true) && p.place.is_some()) {
            Some("place")
        } else if !self.privacy.as_ref().is_none_or(Privacy::is_askable) {
            Some("privacy")
        } else if !self.personal_setup.as_ref().is_none_or(String::is_empty) {
            Some("personal_setup")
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
        if let Some(more) = &self.more_languages {
            r.more_languages = more.clone();
        }
        if let Some(formats) = &self.formats {
            r.formats = Some(formats.clone()).filter(|l| !l.is_empty());
        }
        if let Some(Keyboard { layout, variant }) = &self.keyboard {
            // A record may have a layout without saying that its variant is "".
            let now = (r.layout.as_deref().unwrap_or(""), r.variant.as_deref().unwrap_or(""));
            if now != (layout, variant) {
                (r.layout, r.variant) = if layout.is_empty() { (None, None) } else { (Some(layout.clone()), Some(variant.clone())) };
            }
        }
        if let Some(privacy) = &self.privacy {
            r.privacy.change(privacy);
        }
        if self.personal_setup.is_some() {
            r.is_setup_due = false;
        }
    }
}

/// The password that is written as `base64`, the call's parameter `field`.
fn password(base64: &str, field: &'static str) -> Result<Password, Said> {
    let mut block = Block::new().map_err(|e| {
        rouge_peer::log!("accounts-ask: the password's memory: {e}");
        Said::Refused("memory")
    })?;
    let length = decode(base64.as_bytes(), block.parts().0).ok_or(Said::BadRequest)?;
    length.and_then(|n| Password::formed(block, n)).ok_or(Said::Value(field))
}

/// The bytes that `text`, base64 with its padding, stands for, written to `out`:
/// how many, or none where they are more than it holds. None where it is not
/// base64.
fn decode(text: &[u8], out: &mut [u8]) -> Option<Option<usize>> {
    let six = |c: u8| {
        Some(u32::from(match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => return None,
        }))
    };
    let padding = text.iter().rev().take(2).take_while(|c| **c == b'=').count();
    if text.len() % 4 != 0 {
        return None;
    }
    let length = text.len() / 4 * 3 - padding;
    let mut bits = 0;
    for (i, c) in text[..text.len() - padding].iter().enumerate() {
        bits = bits << 6 | six(*c)?;
        // A byte is whole with each letter but the first of four.
        if i % 4 > 0 {
            let over = 6 - 2 * (i % 4);
            if let Some(b) = out.get_mut(i / 4 * 3 + i % 4 - 1) {
                *b = (bits >> over) as u8;
            }
            bits &= (1 << over) - 1;
        }
    }
    // What is left of the last letter stands for nothing.
    (bits == 0).then_some(Some(length).filter(|n| *n <= out.len()))
}

/// The call that `message` is, or the reply to one that is not to be done.
/// `is_administrator`: the caller, by the record as it is now.
fn read(message: &[u8], is_administrator: impl FnOnce() -> Res<bool>) -> Result<Asked, Said> {
    // The name alone at first: the rest of a call that is not looked at is
    // copied nowhere.
    let Ok(Call::<IgnoredAny> { method, .. }) = serde_json::from_slice(message) else { return Err(Said::BadRequest) };
    match method.strip_prefix(INTERFACE).and_then(|m| m.strip_prefix('.')) {
        Some("Change") => {
            let asked: Change = parameters(message)?;
            asked.fault().map_or(Ok(Asked::Change(asked)), |field| Err(Said::Value(field)))
        }
        // The parser would copy a text with an escape, to read it.
        Some("SetPassword" | "RemoveOwn" | "NewRecoveryKey" | "Protect" | "Unprotect") if message.contains(&b'\\') => Err(Said::BadRequest),
        Some("SetPassword") => {
            #[derive(Deserialize)]
            #[serde(deny_unknown_fields)]
            struct Written<'a> {
                #[serde(deserialize_with = "revision")]
                revision: u64,
                password: &'a str,
                new_password: &'a str,
            }
            let w: Written = parameters(message)?;
            let mut asked = SetPassword {
                own: Own { revision: w.revision, password: password(w.password, "password")? },
                new_password: password(w.new_password, "new_password")?,
            };
            own::fit_to_set(asked.new_password.bytes()).map_err(|_| Said::Value("new_password"))?;
            Ok(Asked::SetPassword(asked))
        }
        Some(method @ ("RemoveOwn" | "NewRecoveryKey" | "Protect" | "Unprotect")) => {
            #[derive(Deserialize)]
            #[serde(deny_unknown_fields)]
            struct Written<'a> {
                #[serde(deserialize_with = "revision")]
                revision: u64,
                password: &'a str,
            }
            let w: Written = parameters(message)?;
            let own = Own { revision: w.revision, password: password(w.password, "password")? };
            Ok(match method {
                "RemoveOwn" => Asked::RemoveOwn(own),
                "Unprotect" => Asked::Unprotect(own),
                _ => Asked::NewRecoveryKey { own, protects: method == "Protect" },
            })
        }
        Some("SetAppDataChanges") => {
            #[derive(Deserialize)]
            #[serde(deny_unknown_fields)]
            struct Written {
                account: String,
                #[serde(deserialize_with = "revision")]
                revision: u64,
                app_data_changes: bool,
            }
            let w: Written = parameters(message)?;
            Ok(Asked::SetAppDataChanges { target: Target { account: w.account, revision: w.revision }, on: w.app_data_changes })
        }
        // Nothing waits for it on this connection, or not any more.
        Some("Confirm") => Err(if is_confirm(message) { Said::Refused("changed") } else { Said::BadRequest }),
        Some(method @ ("Add" | "Remove" | "SetAdministrator" | "ResetPassword" | "SetDevMode")) => match is_administrator() {
            Ok(true) => read_administrators(method, message),
            Ok(false) => Err(Said::Refused("not_allowed")),
            Err(_) => Err(Said::Refused("failed")),
        },
        _ => Err(Said::BadRequest),
    }
}

fn is_confirm(message: &[u8]) -> bool {
    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Nothing {}
    let call: serde_json::Result<Call<Nothing>> = serde_json::from_slice(message);
    // It has no parameters, so they may be left out.
    call.is_ok_and(|c| c.method.strip_prefix(INTERFACE) == Some(".Confirm") && !c.more)
}

/// The same for a call of an administrator's.
fn read_administrators(method: &str, message: &[u8]) -> Result<Asked, Said> {
    match method {
        _ if message.contains(&b'\\') => Err(Said::BadRequest),
        "Add" => {
            #[derive(Deserialize)]
            #[serde(deny_unknown_fields)]
            struct Written<'a> {
                password: &'a str,
                name: String,
                display_name: String,
                first_password: &'a str,
                administrator: bool,
            }
            let w: Written = parameters(message)?;
            let proof = password(w.password, "password")?;
            if !util::valid_name(&w.name) || record::system_names_and_ids().0.contains(&w.name) {
                return Err(Said::Value("name"));
            }
            if !valid_display_name(&w.display_name) {
                return Err(Said::Value("display_name"));
            }
            let mut first_password = password(w.first_password, "first_password")?;
            own::fit_to_set(first_password.bytes()).map_err(|_| Said::Value("first_password"))?;
            let new = Add { name: w.name, display_name: w.display_name, first_password, administrator: w.administrator };
            Ok(Asked::Add { password: proof, new })
        }
        "Remove" => {
            #[derive(Deserialize)]
            #[serde(deny_unknown_fields)]
            struct Written<'a> {
                password: &'a str,
                account: String,
                #[serde(deserialize_with = "revision")]
                revision: u64,
                signed_in: bool,
            }
            let w: Written = parameters(message)?;
            let target = Target { account: w.account, revision: w.revision };
            Ok(Asked::Remove { password: password(w.password, "password")?, target, signed_in: w.signed_in })
        }
        "ResetPassword" => {
            #[derive(Deserialize)]
            #[serde(deny_unknown_fields)]
            struct Written<'a> {
                password: &'a str,
                account: String,
                #[serde(deserialize_with = "revision")]
                revision: u64,
                new_password: &'a str,
            }
            let w: Written = parameters(message)?;
            let target = Target { account: w.account, revision: w.revision };
            let (proof, mut new_password) = (password(w.password, "password")?, password(w.new_password, "new_password")?);
            own::fit_to_set(new_password.bytes()).map_err(|_| Said::Value("new_password"))?;
            Ok(Asked::ResetPassword { password: proof, target, new_password })
        }
        "SetDevMode" => {
            #[derive(Deserialize)]
            #[serde(deny_unknown_fields)]
            struct Written<'a> {
                #[serde(deserialize_with = "revision")]
                revision: u64,
                dev_mode: bool,
                #[serde(borrow, default, deserialize_with = "given")]
                password: Option<&'a str>,
            }
            let w: Written = parameters(message)?;
            let on = match (w.dev_mode, w.password) {
                (true, Some(typed)) => Some(password(typed, "password")?),
                (true, None) => return Err(Said::Value("password")),
                (false, None) => None,
                (false, Some(_)) => return Err(Said::BadRequest),
            };
            Ok(Asked::SetDevMode { revision: w.revision, on })
        }
        _ => {
            #[derive(Deserialize)]
            #[serde(deny_unknown_fields)]
            struct Written<'a> {
                password: &'a str,
                account: String,
                #[serde(deserialize_with = "revision")]
                revision: u64,
                administrator: bool,
            }
            let w: Written = parameters(message)?;
            let target = Target { account: w.account, revision: w.revision };
            Ok(Asked::SetAdministrator { password: password(w.password, "password")?, target, administrator: w.administrator })
        }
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
            rouge_peer::log!("the account of user {uid}: {e}");
            None
        }
    })
}

/// Whether `name`, still the account of the user `uid`, is an administrator's.
pub fn is_administrator(area: &Area, uid: u32, name: &str) -> Res<bool> {
    match area.record_to_be(name) {
        Ok(r) => Ok(r.is_some_and(|r| r.uid == uid && r.admin)),
        Err(e) => {
            rouge_peer::log!("whether {name:?} is an administrator: {e}");
            Err(e)
        }
    }
}

// --- the changes --------------------------------------------------------------------

/// The account is not as its person saw it: changed, or gone, the name perhaps
/// another's by now.
pub const CHANGED: &str = "Changed: the account is not as it was seen";
const LAST: &str = "LastAdministrator: the computer needs one";
/// Before the account whose person has to sign in first: they have no public half
/// yet, so no copy of the administrators' pair can be theirs.
const NEEDS_SIGN_IN: &str = "NeedsSignIn: ";
/// Who asks for something about another account.
pub const NOT_ALLOWED: &str = "NotAllowed: no administrator, or not any more";
pub const ITSELF: &str = "Itself: the account is the caller's own";
const SIGNED_IN: &str = "SignedIn: its person is signed in, and the call said they were not";
pub const TAKEN: &str = "Taken: another account has the name";
const SAME: &str = "Same: the new password is the one before";
/// Refusals that go by the word that the caller gets.
/// Nobody can give this person a new password.
const PROTECTED: &str = "protected";
/// Somebody else had a key of the caller's, or may have: whoever has it could give
/// others a new password as the caller.
const OWN_KEYS: &str = "own_keys";
/// The caller has no copy of the administrators' pair before another one uses their
/// password.
const ANOTHER: &str = "another_administrator";
/// An administrator knows the person's password, or may, and could still open
/// everything.
const OWN_PASSWORD: &str = "own_password";

/// The refusal `e` as one of these.
pub fn word(e: &str) -> Option<&'static str> {
    if e == steps::NO_WAY_IN {
        return Some(PROTECTED);
    }
    [PROTECTED, OWN_KEYS, ANOTHER, OWN_PASSWORD].into_iter().find(|w| *w == e)
}

/// The record of the account `name`, if it is still that of the user `uid` and
/// as it was at `revision`.
pub fn as_seen(area: &Area, uid: u32, name: &str, revision: u64) -> Res<Record> {
    area.read_record(name)?.filter(|r| r.uid == uid && r.generation == revision).ok_or_else(|| CHANGED.into())
}

/// The administrators (D131). By the records: one who has not signed in since theirs
/// was taken back in counts too. One whose right or account a change that was cut
/// takes away does not, nor one whose record cannot be read, of which `said` is
/// told.
fn administrators(area: &Area, said: impl Fn(String)) -> Res<Vec<Record>> {
    Ok(accounts_to_be(area, said)?.into_iter().filter(|r| r.admin).collect())
}

/// The accounts, administrators and others, by the same rule.
pub fn accounts_to_be(area: &Area, said: impl Fn(String)) -> Res<Vec<Record>> {
    let one = |name: String| match area.record_to_be(&name) {
        Ok(r) => r,
        Err(e) => {
            said(format!("whether {name:?} is an administrator: {e}"));
            None
        }
    };
    Ok(area.record_names()?.into_iter().filter_map(one).collect())
}

fn to_the_journal(e: String) {
    rouge_peer::log!("{e}");
}

pub fn has_another_administrator(area: &Area, name: &str) -> Res<bool> {
    Ok(administrators(area, to_the_journal)?.iter().any(|r| r.user_name != name))
}

/// What the rules ask of all accounts together.
pub struct Administrators {
    pub who: Vec<Record>,
    /// Their pair, where there is one that somebody can open.
    pub pair: Option<String>,
}

impl Administrators {
    /// `key`: the area's; `said`: as in `administrators`.
    pub fn look(area: &Area, key: &[u8], said: impl Fn(String)) -> Res<Administrators> {
        Ok(Administrators { who: administrators(area, said)?, pair: pair::current_in(area, key)? })
    }

    fn of(ctx: &Ctx) -> Res<Administrators> {
        Administrators::look(ctx.area, &ctx.key, to_the_journal)
    }
}

/// Whether the computer can do without the administrator `r`, by a call of the account
/// `by`, theirs or another administrator's. Where they have a copy of the
/// administrators' pair, so must another one: with the last copy nobody could give
/// anybody a new password any more. `is_given`: whoever could get a copy by this
/// call has got it.
pub fn is_dispensable(all: &Administrators, by: &str, r: &Record, is_given: bool) -> Res<()> {
    if !r.admin {
        return Ok(());
    }
    let others: Vec<_> = all.who.iter().filter(|o| o.user_name != r.user_name).collect();
    let Some(other) = others.first() else { return Err(LAST.into()) };
    let pair = all.pair.as_ref().filter(|p| pair::has_copy(r, p));
    if pair.is_none_or(|p| others.iter().any(|o| pair::has_copy(o, p))) {
        Ok(())
    } else if by != r.user_name {
        // Whoever asks has none either, so this call gives none.
        Err(ANOTHER.into())
    } else if others.iter().all(|o| o.public.is_none()) {
        Err(format!("{NEEDS_SIGN_IN}{}", other.luks_uuid))
    } else if is_given {
        Err("no other administrator could be given a copy of the pair".into())
    } else {
        Ok(())
    }
}

/// Whether the right of an administrator may be given to `r`, or taken from them.
/// `by` and `is_given`: as in `is_dispensable`.
pub fn is_settable(all: &Administrators, by: &str, r: &Record, administrator: bool, is_given: bool) -> Res<()> {
    if !administrator {
        is_dispensable(all, by, r, is_given)
    } else if !r.admin && all.who.iter().any(|o| o.user_name == by && !are_own_keys(o)) {
        Err(OWN_KEYS.into())
    } else if !r.admin && r.public.is_none() {
        Err(format!("{NEEDS_SIGN_IN}{}", r.luks_uuid))
    } else {
        Ok(())
    }
}

/// Whether the account may be removed by its person: as they saw it, and not the
/// last administrator's. `is_given`: as in `is_dispensable`.
pub fn may_be_removed(ctx: &Ctx, uid: u32, name: &str, revision: u64, is_given: bool) -> Res<()> {
    is_dispensable(&Administrators::of(ctx)?, name, &as_seen(ctx.area, uid, name, revision)?, is_given)
}

/// The name of the account that `target` is about, whatever became of it since.
pub fn name_of(area: &Area, target: &Target) -> Res<Option<String>> {
    Ok(area.records()?.into_iter().find(|r| r.luks_uuid == target.account).map(|r| r.user_name))
}

/// The record of the account that `by`, a user ID and its account's name, asks
/// about: `by` is still an administrator, and the account as they saw it. Its
/// name is no sign of that, since it can be another's by now.
fn seen_by(area: &Area, by: (u32, &str), target: &Target) -> Res<Record> {
    if !is_administrator(area, by.0, by.1)? {
        return Err(NOT_ALLOWED.into());
    }
    let seen = |r: &Record| r.luks_uuid == target.account && r.generation == target.revision;
    area.records()?.into_iter().find(seen).ok_or_else(|| CHANGED.into())
}

/// That the administrator `by` does not ask about themself. Whatever they saw of the
/// account: that never becomes another answer.
fn not_itself(area: &Area, by: (u32, &str), target: &Target) -> Res<()> {
    let is_own = area.read_record(by.1)?.is_some_and(|own| own.uid == by.0 && own.luks_uuid == target.account);
    if is_own && is_administrator(area, by.0, by.1)? {
        return Err(ITSELF.into());
    }
    Ok(())
}

/// Whether nobody else is known to have a key of the person of `r`, nor may. Before
/// that an administrator gives nobody a new password, and nobody the right to.
fn are_own_keys(r: &Record) -> bool {
    r.known.is_empty()
}

/// What the administrator `r` still waits for before they can give anybody a new
/// password, by the word of the interface. `pair`: the administrators', where there
/// is one that somebody can open.
pub fn reset_waits_for(r: &Record, pair: Option<&str>) -> Option<&'static str> {
    if !r.admin {
        None
    } else if !are_own_keys(r) {
        Some(OWN_KEYS)
    } else {
        pair.filter(|p| !pair::has_copy(r, p)).map(|_| ANOTHER)
    }
}

/// Whether the administrator `own` can give the person of `r` a new password. What
/// keeps `own` from it comes first: whoever can do it for nobody is not told who is
/// protected. `pair`: as in `reset_waits_for`.
pub fn is_resettable(own: &Record, r: &Record, pair: Option<&str>) -> Res<()> {
    if let Some(word) = reset_waits_for(own, pair) {
        return Err(word.into());
    }
    pair.is_some_and(|p| pair::has_way_in(r, p)).then_some(()).ok_or_else(|| PROTECTED.into())
}

/// The other account whose person the administrator `by` may give a new password.
pub fn may_be_reset_by(ctx: &Ctx, by: (u32, &str), target: &Target) -> Res<Record> {
    not_itself(ctx.area, by, target)?;
    let r = seen_by(ctx.area, by, target)?;
    let own = ctx.area.read_record(by.1)?.ok_or(NOT_ALLOWED)?;
    is_resettable(&own, &r, pair::current(ctx)?.as_deref()).map(|()| r)
}

/// Whether the person of `r` may switch advanced protection to what it is not now.
/// An administrator has no key of the others in their folder, so there is nothing to
/// switch. T2340, before the first release: a child may not switch it on.
pub fn may_switch_protection(r: &Record, pair: Option<&str>) -> Res<()> {
    if r.admin {
        Err(NOT_ALLOWED.into())
    } else if !pair::has_key(r) {
        // Off is what it would be for nobody.
        pair.map(drop).ok_or_else(|| steps::NO_PAIR.into())
    } else if r.known.iter().any(|k| k.trim_end_matches('?') == KIND_PASSWORD) {
        // It would say that nobody else has a way in.
        Err(OWN_PASSWORD.into())
    } else {
        Ok(())
    }
}

/// That the person of `r` may switch advanced protection off, or find it off: the
/// pair that their new key is locked for.
pub fn may_be_unprotected(ctx: &Ctx, r: &Record) -> Res<String> {
    if r.admin {
        return Err(NOT_ALLOWED.into());
    }
    pair::current(ctx)?.ok_or_else(|| steps::NO_PAIR.into())
}

/// That the person of `r` may switch advanced protection on. It takes no pair to end
/// a key.
pub fn may_be_protected(r: &Record) -> Res<()> {
    if !r.admin && !pair::has_key(r) {
        return Err(PROTECTED.into());
    }
    may_switch_protection(r, None)
}

/// The other account that the administrator `by` may remove. `signed_in`: they
/// know that its person's session ends with it; `state` is `own::state`.
/// `is_given`: as in `is_dispensable`.
pub fn may_be_removed_by(ctx: &Ctx, by: (u32, &str), target: &Target, signed_in: bool, state: impl Fn(&str) -> &'static str, is_given: bool) -> Res<Record> {
    not_itself(ctx.area, by, target)?;
    let r = seen_by(ctx.area, by, target)?;
    is_dispensable(&Administrators::of(ctx)?, by.1, &r, is_given)?;
    match state(&r.user_name) {
        "unknown" => Err("whether its person is signed in cannot be read".into()),
        "inactive" => Ok(r),
        _ if signed_in => Ok(r),
        _ => Err(SIGNED_IN.into()),
    }
}

/// The account whose right the administrator `by` may set. `is_given`: as in
/// `is_dispensable`.
pub fn may_be_set_by(ctx: &Ctx, by: (u32, &str), target: &Target, administrator: bool, is_given: bool) -> Res<Record> {
    let r = seen_by(ctx.area, by, target)?;
    is_settable(&Administrators::of(ctx)?, by.1, &r, administrator, is_given).map(|()| r)
}

/// The account whose app data switch (D534) `by` may set to `on`: an
/// administrator any, anyone else their own, and that only off. What is so already
/// stays. An old press may switch it off, and never on.
pub fn may_be_switched_by(area: &Area, by: (u32, &str), target: &Target, on: bool) -> Res<Record> {
    let own = area.read_record(by.1)?.filter(|r| r.uid == by.0 && r.luks_uuid == target.account);
    let r = match own {
        Some(own) if !on => Some(own),
        _ if is_administrator(area, by.0, by.1)? => area.records()?.into_iter().find(|r| r.luks_uuid == target.account),
        _ => return Err(NOT_ALLOWED.into()),
    };
    r.filter(|r| !on || r.app_data_changes || r.generation == target.revision).ok_or_else(|| CHANGED.into())
}

/// The account of `by`, no administrator, who asks for their own switch to be on: an
/// administrator can say yes to that at the desktop. Not to an old press.
pub fn may_be_asked_for(area: &Area, by: (u32, &str), target: &Target) -> Res<Record> {
    let own = area.read_record(by.1)?.filter(|r| r.uid == by.0 && r.luks_uuid == target.account).ok_or(NOT_ALLOWED)?;
    (own.app_data_changes || own.generation == target.revision).then_some(own).ok_or_else(|| CHANGED.into())
}

/// The account `name` of the user `uid`, an administrator's, whose dev mode (D432)
/// they may set to `on`. An old press may switch it off, and never on.
pub fn may_set_dev_mode(area: &Area, uid: u32, name: &str, revision: u64, on: bool) -> Res<Record> {
    if !is_administrator(area, uid, name)? {
        return Err(NOT_ALLOWED.into());
    }
    let is_seen = |r: &Record| r.uid == uid && (!on || r.dev_mode || r.generation == revision);
    area.read_record(name)?.filter(is_seen).ok_or_else(|| CHANGED.into())
}

/// Whether the administrator `by` may add an account of this `name`, and give it their
/// right.
pub fn may_be_added_by(ctx: &Ctx, by: (u32, &str), name: &str, administrator: bool) -> Res<()> {
    if !is_administrator(ctx.area, by.0, by.1)? {
        Err(NOT_ALLOWED.into())
    } else if administrator && !ctx.area.read_record(by.1)?.is_some_and(|own| are_own_keys(&own)) {
        Err(OWN_KEYS.into())
    } else if steps::is_taken(ctx, name)? {
        Err(TAKEN.into())
    } else {
        Ok(())
    }
}

/// `want` made of the account `name` of the user `uid`, the caller holding its
/// lock with nothing left under way. `begin` is called before the first thing
/// is written, and not at all where nothing is.
pub fn change(ctx: &Ctx, uid: u32, name: &str, want: &Change, begin: impl FnOnce()) -> Said {
    let op = "change";
    match as_seen(ctx.area, uid, name, want.revision) {
        // Before anything is compared: what is there is not what the person has.
        Ok(r) if r.provisional => not_begun(op, name, "the display name, languages, formats and keyboard are not known before the next sign-in"),
        Ok(r) => {
            let mut after = r.clone();
            want.put(&mut after);
            // They come after the person's own, not after the computer's.
            if after.language.is_none() && !after.more_languages.is_empty() {
                return Said::Value("language");
            }
            // A city while the computer is to find the place itself.
            if after.privacy.location == Some(true) && after.privacy.place.is_some() {
                return Said::Value("place");
            }
            put(op, ctx, &r, after, begin)
        }
        Err(e) => not_begun(op, name, &e),
    }
}

/// The right of the account `name` given or taken by the administrator `by`, as
/// `change` makes a change, with the administrators' lock held too. `pair`: theirs,
/// for a copy.
pub fn set_administrator(ctx: &Ctx, by: (u32, &str), name: &str, target: &Target, administrator: bool, pair: Option<&Pair>, begin: impl FnOnce()) -> Said {
    let op = "set-administrator";
    match may_be_set_by(ctx, by, target, administrator, true) {
        Ok(r) if r.user_name == name => {
            let mut after = r.clone();
            match pair::set_right(&mut after, administrator, pair) {
                Ok(()) => put(op, ctx, &r, after, begin),
                Err(e) => not_begun(op, name, &e),
            }
        }
        Ok(_) => not_begun(op, name, CHANGED),
        Err(e) => not_begun(op, name, &e),
    }
}

/// The app data switch of the account `name` set by `by`, as `change` makes a change.
pub fn set_app_data_changes(ctx: &Ctx, by: (u32, &str), name: &str, target: &Target, on: bool, begin: impl FnOnce()) -> Said {
    let op = "set-app-data-changes";
    match may_be_switched_by(ctx.area, by, target, on) {
        Ok(r) if r.user_name == name => put(op, ctx, &r, Record { app_data_changes: on, ..r.clone() }, begin),
        Ok(_) => not_begun(op, name, CHANGED),
        Err(e) => not_begun(op, name, &e),
    }
}

/// Dev mode of the account `name` set to `on`, as `change` makes a change.
pub fn set_dev_mode(ctx: &Ctx, uid: u32, name: &str, revision: u64, on: bool, begin: impl FnOnce()) -> Said {
    let op = "set-dev-mode";
    match may_set_dev_mode(ctx.area, uid, name, revision, on) {
        Ok(r) => put(op, ctx, &r, Record { dev_mode: on, ..r.clone() }, begin),
        Err(e) => not_begun(op, name, &e),
    }
}

/// `after` in the place of the record `before`, which may be changed so.
fn put(op: &str, ctx: &Ctx, before: &Record, mut after: Record, begin: impl FnOnce()) -> Said {
    let name = &before.user_name;
    if after == *before {
        return Said::Done(before.generation);
    }
    if before.generation == REVISION_MAX {
        return not_begun(op, name, "there is no revision after this one");
    }
    // Told to their person: any program of theirs can ask for it, with no password.
    let entry = match (after.privacy != before.privacy).then(|| Event::now(What::PrivacyChanged, None)).transpose() {
        Ok(entry) => entry,
        Err(e) => return not_begun(op, name, &e),
    };
    begin();
    let updated = steps::update_told(ctx, name, entry, |r| r.clone_from(&after));
    after.generation += 1;
    match updated {
        Ok(r) => Said::Done(r.generation),
        Err(e) => after_error(op, ctx, name, &e, before, |r| *r == after),
    }
}

/// How the removal of the account `before`, by an administrator, ended with the
/// error `e`. It is finished now where it was written down, as after every
/// request that fails, and the account's lock is still held. `was_closed`: nobody
/// was signed in to it, so no sign-out had begun; `left`: what is left of it now
/// (`steps::left`).
pub fn removal_cut(area: &Area, before: &Record, was_closed: bool, left: &[String], e: &str) -> Said {
    let name = &before.user_name;
    rouge_peer::log!("remove {name:?}: {e}; left now: {left:?}");
    match (area.read_intent(name), area.read_record(name)) {
        (Ok(None), Ok(None)) if left.is_empty() => Said::Removed,
        // Nothing was touched.
        (Ok(None), Ok(Some(r))) if was_closed && r == *before => Said::Refused("failed"),
        _ => Said::NotKnown,
    }
}

/// The new password set, as `change` makes a change. `proven` is called once the
/// one before, or the recovery key, was found right, and `begin` before anything is
/// written.
pub fn set_password(ctx: &Ctx, uid: u32, name: &str, own: &mut Own, new: &mut Password, proven: impl FnOnce(), begin: impl FnOnce()) -> Said {
    let op = "set-password";
    let before = match to_change(ctx.area, uid, name, own.revision) {
        Ok(r) => r,
        Err(e) => return not_begun(op, name, &e),
    };
    let (old, new) = (own.password.bytes(), new.bytes());
    let mut begun = false;
    let r = steps::passwd_proven(ctx, name, old, new, || {
        proven();
        // It would count as one that nobody else knows.
        let is_same = old == new || tries::is_recovery_key(old) && match steps::check(ctx, name, new) {
            Ok(()) => true,
            Err(e) if e.starts_with(steps::BAD_PASSWORD) => false,
            Err(e) => return Err(e),
        };
        if is_same {
            return Err(SAME.into());
        }
        begun = true;
        begin();
        Ok(())
    });
    match r {
        Ok(()) => Said::Done(before.generation + 1),
        Err(e) if !begun => not_begun(op, name, &e),
        Err(e) => after_error(op, ctx, name, &e, &before, |r| has_another_key(&before, r, KIND_PASSWORD)),
    }
}

/// The account as its person saw it, for a change that leaves it with a revision
/// that every reader has exactly.
fn to_change(area: &Area, uid: u32, name: &str, revision: u64) -> Res<Record> {
    can_change(as_seen(area, uid, name, revision)?)
}

fn can_change(r: Record) -> Res<Record> {
    if r.generation == REVISION_MAX { Err("there is no revision after this one".into()) } else { Ok(r) }
}

/// A new password for the account `name` by the administrator `by`, whose copy of
/// the `pair` is open, as `change` makes a change, with the administrators' lock held
/// too. It is not said that it is the one before: they would learn that one.
pub fn reset_password(ctx: &Ctx, by: (u32, &str), name: &str, target: &Target, pair: &Pair, new: &mut Password, begin: impl FnOnce()) -> Said {
    let op = "reset-password";
    let look = || {
        let r = can_change(may_be_reset_by(ctx, by, target)?)?;
        let own = ctx.area.read_record(by.1)?.filter(|own| own.grant == pair.grant && r.user_name == name).ok_or(CHANGED)?;
        Ok::<_, String>((r, own))
    };
    let (before, own) = match look() {
        Ok(found) => found,
        Err(e) => return not_begun(op, name, &e),
    };
    let mut begun = false;
    let r = steps::reset(ctx, name, pair, &own, new.bytes(), || {
        begun = true;
        begin();
        Ok(())
    });
    let known = Record { known: [KIND_PASSWORD].iter().map(|k| k.to_string()).chain(before.known.iter().filter(|k| k.trim_end_matches('?') != KIND_PASSWORD).cloned()).collect(),
                         ..before.clone() };
    match r {
        Ok(()) => Said::Done(before.generation + 1),
        Err(e) if !begun => not_begun(op, name, &e),
        // Which password is known is all that differs from any other change of it.
        Err(e) => after_error(op, ctx, name, &e, &before, |r| r.known == known.known && has_another_key(&before, &Record { known: before.known.iter()
            .filter(|k| k.trim_end_matches('?') != KIND_PASSWORD).cloned().collect(), ..r.clone() }, KIND_PASSWORD)),
    }
}

/// Advanced protection off, as `change` makes a change: the administrators have a
/// key to the folder again. `proven` and `begin` as in `set_password`.
pub fn unprotect(ctx: &Ctx, uid: u32, name: &str, want: &mut Own, proven: impl FnOnce(), begin: impl FnOnce()) -> Said {
    let op = "unprotect";
    let look = || {
        let r = to_change(ctx.area, uid, name, want.revision)?;
        let pair = may_be_unprotected(ctx, &r)?;
        Ok::<_, String>((r, pair))
    };
    let (before, public) = match look() {
        Ok(found) => found,
        Err(e) => return not_begun(op, name, &e),
    };
    if pair::has_way_in(&before, &public) {
        return match steps::check(ctx, name, want.password.bytes()) {
            Ok(()) => {
                proven();
                Said::Done(before.generation)
            }
            Err(e) => not_begun(op, name, &e),
        };
    }
    let mut begun = false;
    let r = steps::unprotect(ctx, name, want.password.bytes(), || {
        proven();
        begun = true;
        begin();
        Ok(())
    });
    let without = |r: &Record| {
        let mut r = Record { grant: 0, generation: 0, ..r.clone() };
        pair::end_way_in(&mut r);
        r
    };
    match r {
        Ok(r) => Said::Done(r.generation),
        Err(e) if !begun => not_begun(op, name, &e),
        Err(e) => after_error(op, ctx, name, &e, &before, |r| {
            r.generation == before.generation + 1 && pair::has_way_in(r, &public) && without(r) == without(&before)
        }),
    }
}

/// Whether `after` is `before`, but for the slot of its key of this `kind`.
fn has_another_key(before: &Record, after: &Record, kind: &str) -> bool {
    let (Some(old), Some(new)) = (before.slot(kind), after.slot(kind)) else { return false };
    let fp = after.keys.iter().find(|k| k.slot == new).map_or("", |k| &k.fp);
    new != old && *after == before.with_slot(kind, old, new, fp)
}

/// The recovery key that its person has kept, set as `change` makes a change.
/// `before`: the account as it was when `new` was made. `protects`: advanced
/// protection goes on with it.
pub fn set_recovery_key(ctx: &Ctx, before: &Record, new: NewKey, protects: bool, begin: impl FnOnce()) -> Said {
    let op = if protects { "protect" } else { "new-recovery-key" };
    let name = &before.user_name;
    match ctx.area.read_record(name) {
        Ok(Some(r)) if r == *before => {}
        Ok(_) => return not_begun(op, name, CHANGED),
        Err(e) => return not_begun(op, name, &e),
    }
    let mut to_be = before.clone();
    if protects {
        if let Err(e) = may_be_protected(before) {
            return not_begun(op, name, &e);
        }
        pair::end_way_in(&mut to_be);
    }
    let mut begun = false;
    let r = steps::set_recovery_key(ctx, before, new, protects, || {
        begun = true;
        begin();
    });
    let said = match r {
        Ok(()) => Said::Done(before.generation + 1),
        Err(e) if !begun => not_begun(op, name, &e),
        Err(e) => after_error(op, ctx, name, &e, before, |r| has_another_key(&to_be, r, KIND_RECOVERY)),
    };
    match said {
        Said::Done(revision) => Said::Confirmed(before.luks_uuid.clone(), revision),
        said => said,
    }
}

/// How a change that was begun ended with the error `e`. It is finished or
/// undone now, as after every request that fails, and then looked at.
fn after_error(op: &str, ctx: &Ctx, name: &str, e: &str, before: &Record, is_after: impl Fn(&Record) -> bool) -> Said {
    rouge_peer::log!("{op} {name:?}: {e}");
    let did = match steps::recover(ctx, name) {
        Ok(done) => done.map(|r| {
            rouge_peer::log!("recovered: {}", r.text);
            r.did
        }),
        Err(e) => {
            rouge_peer::log!("{name}: recovery after a failed request: {e}");
            e.starts_with(steps::NEEDS_REPAIR).then_some(Did::NeedsRepair)
        }
    };
    match did {
        Some(Did::NeedsRepair) => return Said::Refused("repair"),
        Some(Did::Dropped) => return Said::NotKnown,
        _ => {}
    }
    match (ctx.area.read_intent(name), ctx.area.read_record(name)) {
        (Ok(None), Ok(Some(r))) if r == *before => Said::Refused(if e == turns::NO_MEMORY { "memory" } else { "failed" }),
        (Ok(None), Ok(Some(r))) if is_after(&r) => Said::Done(r.generation),
        _ => Said::NotKnown,
    }
}

/// What the error `e`, from before anything was written, is called here. The
/// journal has a line for one that is a fault, and none for what a caller can
/// make as often as they like.
pub fn not_begun(op: &str, name: &str, e: &str) -> Said {
    if e.starts_with(steps::BAD_PASSWORD) {
        return Said::Wrong(0);
    }
    if e == ITSELF {
        return Said::Value("account");
    }
    if e == TAKEN {
        return Said::Taken("name");
    }
    if e == SAME {
        return Said::Value("new_password");
    }
    if let Some(account) = e.strip_prefix(NEEDS_SIGN_IN) {
        return Said::NeedsSignIn(account.into());
    }
    let reason = if e.starts_with("Busy") {
        "busy"
    } else if let Some(word) = word(e) {
        word
    } else if e == CHANGED || e == steps::GONE || e.ends_with(steps::NO_ACCOUNT) {
        "changed"
    } else if e == LAST {
        "last_administrator"
    } else if e == NOT_ALLOWED {
        "not_allowed"
    } else if e == SIGNED_IN {
        "signed_in"
    } else if e.starts_with("NoDiskSpace") {
        "space"
    } else if e == turns::NO_MEMORY {
        "memory"
    } else if e.starts_with(steps::NEEDS_REPAIR) {
        "repair"
    } else {
        "failed"
    };
    if ["space", "memory", "repair", "failed"].contains(&reason) {
        rouge_peer::log!("{op} {name:?}: {e}");
    }
    Said::Refused(reason)
}

// --- the connection -----------------------------------------------------------------

/// Whether `said` was sent whole. It is short, and never waits for the caller.
pub fn reply(s: &mut UnixStream, said: &Said) -> bool {
    write_message(s, said.message().as_bytes(), TIME).is_ok()
}

/// What the caller is told: a change is done once the files say so, the caller's own
/// too, and where one cannot be written it is not known to be. So also where there was
/// nothing to change.
pub fn once_written(said: Said, are_written: impl Fn() -> bool) -> Said {
    match said {
        Said::Done(_) | Said::Removed | Said::Confirmed(..) if !are_written() => Said::NotKnown,
        said => said,
    }
}

type Asking = Box<dyn FnOnce(&UnixStream) -> (Said, own::UnderWay<'static>)>;
type Confirming = Box<dyn FnOnce(&UnixStream, Instant) -> Said>;

/// What a call came to.
enum Next {
    Said(Said),
    /// The caller has its reply, or nobody is to be told.
    Nothing,
    Waits(Waits),
    /// An administrator is asked first, at the desktop. With the reply, what a stop
    /// of the service waits for until that is sent.
    Asks(Asking),
}

/// A recovery key that counts once its `Confirm` comes.
pub struct Waits {
    pub key: RecoveryKey,
    /// Makes it count, or says why it does not. It waits for no lock after the
    /// time that it is given.
    pub confirm: Confirming,
    /// Leaves nothing of what waited, and waits as `confirm` does. Also after one
    /// that refused, for whatever reason: the key opens nothing then.
    pub undo: Box<dyn FnOnce(Instant)>,
    /// Until all is over there is no other for this person.
    pub one: own::OneKey,
}

impl Waits {
    /// The key sent, and its `Confirm` waited for: `hold` at most, and no longer
    /// than the connection stands. No lock is held meanwhile, and a stop of the
    /// service does not wait for the person.
    fn serve(self, s: &mut UnixStream, hold: Duration, has_file: impl Fn() -> bool) {
        let Waits { key, confirm, undo, one } = self;
        let end = Instant::now() + hold;
        let _ = s.set_write_timeout(Some(TIME));
        let sent = first::send_key(s, key, ["{\"parameters\":{\"recovery_key\":\"", "\"}}\0"]);
        // No process to watch beside the connection.
        let is_there = sent && check::awaited(s.as_raw_fd(), -1, Some(end)).is_some();
        let left = end.saturating_duration_since(Instant::now());
        let asked = is_there.then(|| match read_message(s, CONFIRM_MAX, TIME.min(left)) {
            Ok(message) => Some(is_confirm(&message)),
            Err(ReadError::TooLong) => Some(false),
            // Gone, or not a whole call in all that time.
            Err(_) => None,
        }).flatten().filter(|_| Instant::now() < end);
        let _answering = own::under_way();
        own::serving(s);
        // Of all the waits from here on together.
        let end = Instant::now() + own::CHECK_WAIT;
        let said = match asked {
            Some(true) => Some(confirm(s, end)),
            not => {
                // With the keys that it holds, before anybody is told.
                drop(confirm);
                not.map(|_| Said::BadRequest)
            }
        };
        if !matches!(said, Some(Said::Confirmed(..) | Said::NotKnown)) {
            undo(end);
        }
        drop(one);
        if let Some(said) = said {
            reply(s, &once_written(said, has_file));
        }
    }
}

/// One call of `account`, the caller's; None for one that may ask nothing,
/// which is told so before a byte of it is read. Any call can be one with a
/// password: which it is, only its text says. `has_file`: whether the caller has their
/// file, asked whatever `make` changed, and also where it changed nothing.
fn serve_one(s: &mut UnixStream, account: Option<&str>, is_administrator: impl FnOnce(&str) -> Res<bool>, has_file: impl Fn(&str) -> bool,
             make: impl FnOnce(&mut UnixStream, &str, Asked) -> Next) {
    let Some(name) = account else {
        reply(s, &Said::Refused("not_allowed"));
        return;
    };
    // The message is wiped here, before anything is done.
    let asked = match read_secret(s, MESSAGE_MAX, TIME) {
        Ok(message) => read(&message, || is_administrator(name)),
        Err(ReadError::TooLong) => Err(Said::BadRequest),
        Err(ReadError::NoMemory(e)) => {
            rouge_peer::log!("accounts-ask: no locked memory for a call: {e}");
            Err(Said::Refused("memory"))
        }
        // Gone, or not a whole call in all that time.
        Err(_) => return,
    };
    // A stop of the service waits for this answer (own.rs, `Requests`).
    let answering = own::under_way();
    match asked.map_or_else(Next::Said, |asked| make(s, name, asked)) {
        Next::Said(said) => {
            reply(s, &once_written(said, || has_file(name)));
        }
        Next::Nothing => {}
        Next::Waits(waits) => {
            drop(answering);
            waits.serve(s, first::HOLD, || has_file(name));
        }
        Next::Asks(ask) => {
            // Nor is a stop held up by a question that waits for a person.
            drop(answering);
            let (said, _answering) = ask(s);
            reply(s, &once_written(said, || has_file(name)));
        }
    }
}

/// Make the socket and answer on it, on threads of its own.
pub fn start() -> io::Result<()> {
    let listener = check::listen(SOCKET, check::Open::All)?;
    std::thread::Builder::new().name("ask".into()).spawn(move || loop {
        let refusal = Said::Refused("not_allowed").message().into_bytes();
        let e = rouge_peer::serve(&listener, &Slots::new(PER_PERSON, TOTAL), refusal, |mut s, caller| {
            let uid = caller.uid();
            let account = caller.is_user_unsandboxed().then(|| own::account(uid)).flatten();
            own::serving(&s);
            serve_one(&mut s, account.as_deref(), |name| own::is_administrator(uid, name), own::has_file, |s, name, asked| Next::Said(match asked {
                Asked::Change(want) => own::change(s, uid, name, &want),
                Asked::SetPassword(want) => own::set_password(s, uid, name, want),
                Asked::NewRecoveryKey { own, protects } => return own::new_recovery_key(s, uid, name, own, protects).map_or_else(Next::Said, Next::Waits),
                Asked::Unprotect(own) => own::unprotect(s, uid, name, own),
                Asked::RemoveOwn(own) => return own::remove_own(s, uid, name, own).map_or(Next::Nothing, Next::Said),
                Asked::Add { password, new } => return own::add(s, (uid, name), password, new).map_or_else(Next::Said, Next::Waits),
                Asked::Remove { password, target, signed_in } => own::remove(s, (uid, name), password, &target, signed_in),
                Asked::SetAdministrator { password, target, administrator } => own::set_administrator(s, (uid, name), password, &target, administrator),
                Asked::ResetPassword { password, target, new_password } => own::reset_password(s, (uid, name), password, &target, new_password),
                Asked::SetAppDataChanges { target, on: true } if matches!(own::is_administrator(uid, name), Ok(false)) => {
                    let name = name.to_string();
                    return Next::Asks(Box::new(move |s| own::show_own_app_data(s, (uid, &name), &target)));
                }
                Asked::SetAppDataChanges { target, on } => own::set_app_data_changes(s, (uid, name), &target, on),
                Asked::SetDevMode { revision, on } => own::set_dev_mode(s, uid, name, revision, on),
            }));
        });
        rouge_peer::log!("accounts-ask: {e}; again in 10 s");
        std::thread::sleep(Duration::from_secs(10));
    })?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::steps::tests::{ann_and_ben, no_lock, At, Bed, Imgs};
    use crate::steps::NoHook;
    use crate::store::{crash, Intent};
    use std::io::{Read, Write};
    use std::time::Instant;

    fn examples() -> Vec<Value> {
        include_str!("../examples.jsonl").lines().map(|l| serde_json::from_str(l).unwrap()).collect()
    }

    /// The answer to a call of an ordinary person, and whether it is to be done:
    /// `Done(8)` stands for what then becomes of it.
    fn said(message: &[u8]) -> (Said, bool) {
        read(message, || Ok(false)).map_or_else(|said| (said, false), |_| (Said::Done(8), true))
    }

    fn asked(parameters: Value) -> Change {
        serde_json::from_value(parameters).unwrap()
    }

    fn password_of(text: &str) -> Password {
        let mut block = Block::new().unwrap();
        block.parts().0[..text.len()].copy_from_slice(text.as_bytes());
        Password::formed(block, text.len()).unwrap()
    }

    /// How a change of the password ends, and whether `old` was found right.
    fn password_set(ctx: &Ctx, uid: u32, name: &str, revision: u64, old: &str, new: &str) -> (Said, bool) {
        let mut proven = false;
        let mut own = Own { revision, password: password_of(old) };
        let said = set_password(ctx, uid, name, &mut own, &mut password_of(new), || proven = true, || {});
        (said, proven)
    }

    /// How a change ends, and whether it was begun.
    fn changed(ctx: &Ctx, uid: u32, name: &str, parameters: Value) -> (Said, bool) {
        let mut begun = false;
        let said = change(ctx, uid, name, &asked(parameters), || begun = true);
        (said, begun)
    }

    #[test]
    fn every_example_of_a_call_is_answered_by_its_stage() {
        let mut now = 0;
        for e in examples() {
            let Some(call) = e.get("request") else { continue };
            let message = call.to_string();
            let as_administrator = read(message.as_bytes(), || Ok(true));
            assert_ne!(e["stage"], 5, "{call}");
            if e["name"] == "confirm" {
                // First on its connection, where nothing waits for it.
                assert_eq!((as_administrator.err(), is_confirm(message.as_bytes())), (Some(Said::Refused("changed")), true));
                now += 1;
                continue;
            }
            let another = |mut password: Password, target: &Target, account: &str| {
                assert_eq!((password.bytes(), target.account.as_str()), (&b"an example, not a password"[..], account));
            };
            const BEN: &str = "c83e17d4-05b2-4f96-a1ce-7d42f6830b5c";
            const EVE: &str = "91b7d2ee-6a4f-4c08-b3d9-50e8c7fa1326";
            let revision = match as_administrator {
                Ok(Asked::Remove { password, target, signed_in }) => {
                    another(password, &target, if signed_in { EVE } else { BEN });
                    assert_eq!(target.revision, if signed_in { 12 } else { 3 });
                    7
                }
                Ok(Asked::SetAdministrator { password, target, administrator }) => {
                    another(password, &target, BEN);
                    assert_eq!((target.revision, administrator), (3, true));
                    7
                }
                Ok(Asked::SetAppDataChanges { target, on }) => {
                    assert_eq!((target.account.as_str(), target.revision), if on { (BEN, 3) } else { ("4f0c6a52-9d1e-4b7a-8c35-2e6f1b90d7a1", 7) });
                    7
                }
                Ok(Asked::SetDevMode { revision, on }) => {
                    let is_on = on.is_some();
                    assert!(on.is_none_or(|mut p| p.bytes() == b"an example, not a password"));
                    // Off is asked for after on.
                    revision - u64::from(!is_on)
                }
                Ok(Asked::Change(want)) => want.revision,
                Ok(Asked::SetPassword(mut want)) => {
                    assert_eq!((want.own.password.bytes(), want.new_password.bytes()), (&b"an example, not a password"[..], &b"another example"[..]));
                    want.own.revision
                }
                Ok(Asked::RemoveOwn(mut own) | Asked::Unprotect(mut own)) => {
                    assert_eq!(own.password.bytes(), b"an example, not a password");
                    own.revision
                }
                Ok(Asked::NewRecoveryKey { mut own, protects }) => {
                    assert_eq!((own.password.bytes(), protects), (&b"an example, not a password"[..], e["name"] == "protect"));
                    own.revision
                }
                Ok(Asked::ResetPassword { password, target, mut new_password }) => {
                    another(password, &target, BEN);
                    assert_eq!((target.revision, new_password.bytes()), (3, &b"another example"[..]));
                    7
                }
                Ok(Asked::Add { mut password, mut new }) => {
                    assert_eq!((password.bytes(), new.first_password.bytes()), (&b"an example, not a password"[..], &b"another example"[..]));
                    assert_eq!((new.name.as_str(), new.display_name.as_str(), new.administrator), ("ben", "Ben", false));
                    7
                }
                Err(said) => panic!("{said:?}: {call}"),
            };
            assert_eq!(revision, 7, "{call}");
            now += 1;
        }
        assert_eq!(now, 27);
    }

    #[test]
    fn every_end_is_as_its_example() {
        for (name, said) in [
            ("change-done", Said::Done(8)),
            ("refused-not-allowed", not_begun("test", "ann", NOT_ALLOWED)),
            ("refused-changed", Said::Refused("changed")),
            ("refused-value-display-name", Said::Value("display_name")),
            ("refused-value-language", Said::Value("language")),
            ("refused-value-more-languages", Said::Value("more_languages")),
            ("refused-value-formats", Said::Value("formats")),
            ("refused-value-keyboard", Said::Value("keyboard")),
            ("refused-value-privacy", Said::Value("privacy")),
            ("refused-value-place", Said::Value("place")),
            ("refused-value-personal-setup", Said::Value("personal_setup")),
            ("refused-value-new-password", Said::Value("new_password")),
            ("set-password-done", Said::Done(8)),
            ("remove-own-begun", Said::Begun),
            ("remove-done", Said::Removed),
            ("set-administrator-done", Said::Done(4)),
            ("set-app-data-changes-done", Said::Done(4)),
            ("set-dev-mode-done", Said::Done(8)),
            ("confirm-done", Said::Confirmed("4f0c6a52-9d1e-4b7a-8c35-2e6f1b90d7a1".into(), 8)),
            ("confirm-done-add", Said::Confirmed("c83e17d4-05b2-4f96-a1ce-7d42f6830b5c".into(), 1)),
            ("refused-value-first-password", Said::Value("first_password")),
            ("refused-value-name", Said::Value("name")),
            ("refused-taken", not_begun("test", "ann", TAKEN)),
            ("refused-space", not_begun("test", "ann", "NoDiskSpace: not enough free space")),
            ("refused-value-account", not_begun("test", "ann", ITSELF)),
            ("refused-signed-in", not_begun("test", "ann", SIGNED_IN)),
            ("refused-wrong", not_begun("test", "ann", &format!("{}: slot 0", steps::BAD_PASSWORD))),
            ("refused-wrong-wait", Said::Wrong(60)),
            ("refused-early", Said::Early(48)),
            ("refused-memory", not_begun("test", "ann", turns::NO_MEMORY)),
            ("refused-last-administrator", not_begun("test", "ann", LAST)),
            ("refused-busy", not_begun("test", "ann", turns::BUSY)),
            ("reset-password-done", Said::Done(4)),
            ("unprotect-done", Said::Done(8)),
            ("refused-needs-sign-in", not_begun("test", "ann", &format!("{NEEDS_SIGN_IN}c83e17d4-05b2-4f96-a1ce-7d42f6830b5c"))),
            ("refused-protected", not_begun("test", "ann", steps::NO_WAY_IN)),
            ("refused-own-keys", not_begun("test", "ann", OWN_KEYS)),
            ("refused-another-administrator", not_begun("test", "ann", ANOTHER)),
            ("refused-own-password", not_begun("test", "ann", OWN_PASSWORD)),
            ("refused-repair", not_begun("test", "ann", &format!("{}: ann: the password slot is gone", steps::NEEDS_REPAIR))),
            ("refused-failed", not_begun("test", "ann", "an image that cannot be read")),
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
        assert_eq!(methods.len(), 13);
        for m in methods {
            // With what each needs.
            let parameters = match m {
                "SetPassword" => json!({"revision": 7, "password": "eA==", "new_password": "eQ=="}),
                "RemoveOwn" | "NewRecoveryKey" | "Protect" | "Unprotect" => json!({"revision": 7, "password": "eA=="}),
                "Confirm" => json!({}),
                "SetAppDataChanges" => json!({"account": "x", "revision": 7, "app_data_changes": false}),
                _ => json!({"revision": 7}),
            };
            let call = |name: &str| json!({"method": name, "parameters": parameters}).to_string();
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
            r#"{"revision":7,"more_languages":null}"#, r#"{"revision":7,"more_languages":"de"}"#, r#"{"revision":7,"formats":null}"#,
            r#"{"revision":7,"keyboard":null}"#, r#"{"revision":7,"keyboard":{"layout":"ch"}}"#, r#"{"revision":7,"keyboard":"ch"}"#,
            r#"{"revision":7,"keyboard":{"layout":"ch","variant":"","model":""}}"#, r#"{"revision":7,"administrator":true}"#,
            r#"{"revision":7,"account":"4f0c6a52-9d1e-4b7a-8c35-2e6f1b90d7a1"}"#, r#"{"revision":7,"display_name":7}"#,
            r#"{"revision":7,"privacy":null}"#, r#"{"revision":7,"privacy":{"location":null}}"#, r#"{"revision":7,"privacy":{"usage":1}}"#,
            r#"{"revision":7,"privacy":{"telemetry":true}}"#, r#"{"revision":7,"privacy":{"place":null}}"#, r#"{"revision":7,"privacy":{"place":{}}}"#,
            r#"{"revision":7,"privacy":{"place":{"city":1,"name":"A","latitude":0,"longitude":0,"country":"x"}}}"#,
            r#"{"revision":7,"privacy":{"place":{"city":-1,"name":"A","latitude":0,"longitude":0}}}"#,
            r#"{"revision":7,"personal_setup":null}"#, r#"{"revision":7,"personal_setup":false}"#,
        ].map(of)) {
            assert_eq!(said(bad.as_bytes()), (Said::BadRequest, false), "{bad}");
        }
        assert_eq!(said(b"{\"method\":\"\xff\"}"), (Said::BadRequest, false));
        // Read for anybody: whose account it is, only the records say.
        let of = |parameters: &str| format!(r#"{{"method":"com.rougeos.Accounts.SetAppDataChanges","parameters":{parameters}}}"#);
        assert_eq!(said(of(r#"{"account":"x","revision":7,"app_data_changes":true}"#).as_bytes()), (Said::Done(8), true));
        for bad in [
            r#"{"account":"x","revision":7}"#, r#"{"account":"x","app_data_changes":false}"#, r#"{"revision":7,"app_data_changes":false}"#,
            r#"{"account":"x","revision":7,"app_data_changes":null}"#, r#"{"account":"x","revision":7,"app_data_changes":"true"}"#,
            r#"{"account":"x","revision":7,"app_data_changes":1}"#, r#"{"account":7,"revision":7,"app_data_changes":true}"#,
            r#"{"account":"x","revision":9007199254740992,"app_data_changes":true}"#,
            r#"{"account":"x","revision":7,"app_data_changes":true,"password":"eA=="}"#,
            r#"{"account":"x","revision":7,"app_data_changes":false,"app_data_changes":true}"#,
        ] {
            assert_eq!(said(of(bad).as_bytes()), (Said::BadRequest, false), "{bad}");
        }
    }

    #[test]
    fn a_call_with_a_password_is_as_written_or_nothing() {
        let of = |m: &str, parameters: &str| format!(r#"{{"method":"com.rougeos.Accounts.{m}","parameters":{parameters}}}"#);
        for m in ["RemoveOwn", "NewRecoveryKey"] {
            assert_eq!(said(of(m, r#"{"revision":7,"password":"eA=="}"#).as_bytes()), (Said::Done(8), true));
        }
        for bad in [
            r#"{"revision":7}"#, r#"{"password":"eA=="}"#, r#"{"revision":7,"password":null}"#, r#"{"revision":7,"password":["eA=="]}"#,
            r#"{"revision":9007199254740992,"password":"eA=="}"#, r#"{"revision":7,"password":"eA==","password":"eA=="}"#,
            r#"{"revision":7,"password":"eA==","account":"ben"}"#,
            // Not base64 with its padding, or that of nothing.
            r#"{"revision":7,"password":"x"}"#, r#"{"revision":7,"password":"eA"}"#, r#"{"revision":7,"password":"eA=" }"#,
            r#"{"revision":7,"password":"eB=="}"#, r#"{"revision":7,"password":"eHl="}"#, r#"{"revision":7,"password":"===="}"#, r#"{"revision":7,"password":"A==="}"#,
            r#"{"revision":7,"password":"eA==eA=="}"#, r#"{"revision":7,"password":"eH-_"}"#, r#"{"revision":7,"password":" eA="}"#,
            r#"{"revision":7,"password":"eé="}"#,
            // An escape, wherever it is and though it is right.
            r#"{"revision":7,"password":"eA=\u003d"}"#, r#"{"revision":7,"p\u0061ssword":"eA=="}"#, r#"{"revision":7,"password":"eH\/v"}"#,
        ] {
            for m in ["RemoveOwn", "NewRecoveryKey"] {
                assert_eq!(said(of(m, bad).as_bytes()), (Said::BadRequest, false), "{m} {bad}");
            }
        }
        // The same two of an administrator, and each with a field that is not as
        // written, is the other's, or is missing.
        for (m, own, others) in [("Remove", "signed_in", "administrator"), ("SetAdministrator", "administrator", "signed_in")] {
            let whole = json!({"password": "eA==", "account": "x", "revision": 7, own: true});
            let but = |field: &str, v: Value| {
                let mut p = whole.clone();
                p[field] = v;
                p.to_string()
            };
            let without = |field: &str| {
                let mut p = whole.clone();
                p.as_object_mut().unwrap().remove(field);
                p.to_string()
            };
            let ends = |parameters: &str| read(of(m, parameters).as_bytes(), || Ok(true)).err();
            assert_eq!(ends(&whole.to_string()), None);
            for bad in [but(own, json!(1)), but(own, Value::Null), but(others, json!(true)), but("account", json!(7)), but("revision", json!(-1)),
                        but("password", json!("eA")), but("account", json!("x\"")), without(own), without("account"), without("revision"),
                        without("password")] {
                assert_eq!(ends(&bad), Some(Said::BadRequest), "{m} {bad}");
            }
            assert_eq!(ends(&but("password", json!(""))), Some(Said::Value("password")));
        }
        for (old, new, want) in [
            ("eA==", "eQ==", None),
            ("", "eQ==", Some("password")),
            ("/w==", "eQ==", Some("password")),
            ("eA==", "", Some("new_password")),
            ("eA==", "/w==", Some("new_password")),
        ] {
            let call = of("SetPassword", &json!({"revision": 7, "password": old, "new_password": new}).to_string());
            assert_eq!(said(call.as_bytes()), want.map_or((Said::Done(8), true), |f| (Said::Value(f), false)), "{call}");
        }
        // By their length and form: base64 of "aaa" is "YWFh".
        let call = |old: usize, new: &str| said(of("SetPassword", &json!({"revision": 7, "password": "YWFh".repeat(old), "new_password": new}).to_string()).as_bytes()).0;
        assert_eq!(call(341, &"YWFh".repeat(85)), Said::Done(8));
        assert_eq!(call(342, "eQ=="), Said::Value("password"));
        assert_eq!(call(1, &format!("{}YQ==", "YWFh".repeat(85))), Said::Done(8), "256 bytes");
        assert_eq!(call(1, &"YWFh".repeat(86)), Said::Value("new_password"), "258 bytes");
        let key = "Y2JkZWZnaGktamtsbnJ0dXYtY2JkZWZnaGktamtsbnJ0dXYtY2JkZWZnaGktamtsbnJ0dXYtY2JkZWZnaGktamtsbnJ0dXY=";
        assert_eq!(call(1, key), Said::Value("new_password"), "a recovery key's form");
        // Dev mode: on with a password, off without one, and an administrator's alone,
        // before anything else of the call is looked at.
        let dev = |parameters: &str, is_administrator: bool| read(of("SetDevMode", parameters).as_bytes(), || Ok(is_administrator)).err();
        for (parameters, want) in [
            (r#"{"revision":7,"dev_mode":true,"password":"eA=="}"#, None),
            (r#"{"revision":7,"dev_mode":false}"#, None),
            (r#"{"revision":7,"dev_mode":true}"#, Some(Said::Value("password"))),
            (r#"{"revision":7,"dev_mode":true,"password":""}"#, Some(Said::Value("password"))),
            (r#"{"revision":7,"dev_mode":false,"password":"eA=="}"#, Some(Said::BadRequest)),
            (r#"{"revision":7,"dev_mode":false,"password":null}"#, Some(Said::BadRequest)),
            (r#"{"revision":7,"dev_mode":true,"password":"eA=\u003d"}"#, Some(Said::BadRequest)),
            (r#"{"revision":7,"dev_mode":1,"password":"eA=="}"#, Some(Said::BadRequest)),
            (r#"{"dev_mode":false}"#, Some(Said::BadRequest)),
            (r#"{"revision":7}"#, Some(Said::BadRequest)),
            (r#"{"revision":7,"dev_mode":false,"account":"x"}"#, Some(Said::BadRequest)),
        ] {
            assert_eq!((dev(parameters, true), dev(parameters, false)), (want, Some(Said::Refused("not_allowed"))), "{parameters}");
        }
        // The same form for the one that an administrator gives.
        let given = |new: &str| read(of("ResetPassword", &json!({"password": "eA==", "account": "x", "revision": 7, "new_password": new}).to_string()).as_bytes(), || Ok(true)).err();
        assert_eq!(given(&format!("{}YQ==", "YWFh".repeat(85))), None);
        for bad in ["", "/w==", &"YWFh".repeat(86), key] {
            assert_eq!(given(bad), Some(Said::Value("new_password")), "{bad}");
        }
    }

    #[test]
    fn base64_is_read_as_the_standard_writes_it() {
        for (text, want) in [("", ""), ("Zg==", "f"), ("Zm8=", "fo"), ("Zm9v", "foo"), ("Zm9vYg==", "foob"), ("Zm9vYmE=", "fooba"), ("Zm9vYmFy", "foobar")] {
            let mut out = [0u8; 6];
            assert_eq!((decode(text.as_bytes(), &mut out), &out[..want.len()]), (Some(Some(want.len())), want.as_bytes()), "{text}");
        }
        let mut out = [0u8; 48];
        assert_eq!(decode(b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/", &mut out), Some(Some(48)));
        let six = |i: usize| (u32::from_be_bytes([0, out[i / 4 * 3], out[i / 4 * 3 + 1], out[i / 4 * 3 + 2]]) >> (18 - 6 * (i % 4))) & 63;
        assert_eq!((0..64).map(six).collect::<Vec<_>>(), (0..64).collect::<Vec<_>>());
        assert_eq!(decode(b"Zm9vYg==", &mut [0; 3]), Some(None), "more than there is room for");
    }

    /// Whether 24 bytes or more of `unit`, repeated, are anywhere in this
    /// process's memory. `unit` is given with every bit turned.
    fn is_in_memory(unit: &[u8]) -> bool {
        use std::os::unix::fs::FileExt;
        let mem = std::fs::File::open("/proc/self/mem").unwrap();
        // Which leaves nothing of what it finds.
        let mut some = rouge_peer::SecretMemory::new(1 << 16).unwrap();
        for line in std::fs::read_to_string("/proc/self/maps").unwrap().lines().filter(|l| l.contains(" rw")) {
            let (from, to) = line.split(' ').next().unwrap().split_once('-').unwrap();
            let (from, to) = (u64::from_str_radix(from, 16).unwrap(), u64::from_str_radix(to, 16).unwrap());
            for at in (from..to).step_by(some.len()) {
                let size = some.len().min((to - at) as usize);
                // A part of it may be gone by now, another test's: what is there still
                // is looked at.
                if mem.read_exact_at(&mut some[..size], at).is_err() {
                    some.wipe();
                    for (page, at) in some[..size].chunks_mut(4096).zip((at..).step_by(4096)) {
                        let _ = mem.read_exact_at(page, at);
                    }
                }
                // Nothing but one byte, as in a stack that was never used.
                if some[1..size] == some[..size - 1] {
                    continue;
                }
                let starts = some[..size].iter().enumerate().filter(|(_, b)| **b == !unit[0]).map(|(i, _)| i);
                if starts.filter(|i| i + 24 <= size).any(|i| (0..24).all(|n| some[i + n] == !unit[n % unit.len()])) {
                    return true;
                }
            }
        }
        false
    }

    /// From the socket until it is done with, a password is only in the memory
    /// that is wiped: neither it nor its base64 is anywhere else, or later.
    #[test]
    fn no_copy_of_a_password_is_left() {
        // The password is "x7Q", its base64 "eDdR", 60 times over; the new one
        // "k2W" and "azJX". Never more than one of them in one piece here.
        let turned = [*b"x7Q", *b"k2W"].map(|u| u.map(|b| !b));
        let turned64 = [*b"eDdR", *b"azJX"].map(|u| u.map(|b| !b));
        let left = || turned.iter().any(|u| is_in_memory(u)) || turned64.iter().any(|u| is_in_memory(u));
        for (method, ends) in [("SetPassword", "}}\0"), ("RemoveOwn", "}}\0"), ("SetPassword", ",}}\0"), ("SetPassword", ""),
                               ("Remove", ",\"account\":\"x\",\"signed_in\":true}}\0"), ("Remove", "}}\0"),
                               ("SetAdministrator", ",\"account\":\"x\",\"administrator\":true}}\0")] {
            let (mut near, mut far) = UnixStream::pair().unwrap();
            let send = |s: &mut UnixStream, field: &str, unit: &[u8; 4]| {
                s.write_all(field.as_bytes()).unwrap();
                (0..60).for_each(|_| s.write_all(&unit.map(|b| !b)).unwrap());
                s.write_all(b"\"").unwrap();
            };
            far.write_all(format!("{{\"method\":\"{INTERFACE}.{method}\",\"parameters\":{{\"revision\":7").as_bytes()).unwrap();
            send(&mut far, ",\"password\":\"", &turned64[0]);
            if method == "SetPassword" {
                send(&mut far, ",\"new_password\":\"", &turned64[1]);
            }
            far.write_all(ends.as_bytes()).unwrap();
            far.shutdown(std::net::Shutdown::Write).unwrap();
            let mut made = false;
            serve_one(&mut near, Some("ann"), |_| Ok(true), |_| true, |_, _, asked| Next::Said({
                made = true;
                // Of the message nothing is left already.
                assert!(is_in_memory(&turned[0]), "{method}: the password was not found while it is held");
                assert!(!turned64.iter().any(|u| is_in_memory(u)), "{method}: its base64 is there");
                drop(asked);
                Said::Done(8)
            }));
            assert_eq!(made, ends.ends_with("true}}\0") || ends == "}}\0" && method != "Remove", "{method}{ends:?}");
            assert!(!left(), "{method}{ends:?}");
        }
    }

    /// Nor of what an administrator's folder key makes: the bytes of their own pair, the
    /// key on the way there, as HMAC takes it in too, and what the pair opened.
    #[test]
    fn no_copy_of_an_administrators_pair_is_left() {
        // Every bit turned, so that they are not in one piece here.
        let turned = |hex: &str, pad: u8| (0..32).map(|i| !(u8::from_str_radix(&hex[2 * i..2 * i + 2], 16).unwrap() ^ pad)).collect::<Vec<u8>>();
        let (seed, key) = ("df30777ecaf8a9e69e5f5eb623383b99e0d7511a6c36e748935c0b6228578d21", "a9935e87cc11c15d3813a6132e11b7ecda4e55a788ad916b0dceb77574cb5544");
        let looked_for = [("the pair", turned(seed, 0)), ("the key", turned(key, 0)), ("the key's inner block", turned(key, 0x36)), ("its outer block", turned(key, 0x5c)),
                          ("what was locked", (0..32).map(|i| !(3 * i + 90)).collect())];
        let found = || looked_for.iter().filter(|(_, u)| is_in_memory(u)).map(|(what, _)| *what).collect::<Vec<_>>();
        let vk = steps::VolumeKey::new((0..64u8).map(|i| 255 - 3 * i).collect());
        let person = crate::seal::persons_seed("memory-test", &vk).unwrap();
        drop(vk);
        let locked = {
            let mut secret = rouge_peer::SecretMemory::new(32).unwrap();
            secret.iter_mut().zip(0..).for_each(|(b, i)| *b = 3 * i + 90);
            crate::seal::lock(&crate::seal::public(&person).unwrap(), crate::seal::COPY, b"", &secret).unwrap()
        };
        assert_eq!(found(), ["the pair"]);
        let opened = crate::seal::open(&person, crate::seal::COPY, b"", &locked).unwrap();
        assert_eq!(found(), ["the pair", "what was locked"]);
        drop((person, opened));
        assert_eq!(found(), Vec::<&str>::new());
    }

    #[test]
    fn who_asks_for_more_than_their_own_is_refused_whatever_else_the_call_says() {
        for m in ["Add", "Remove", "SetAdministrator"] {
            for parameters in ["{}", "7", r#"{"account":"x","password":"x","signed_in":"perhaps"}"#] {
                let call = format!(r#"{{"method":"com.rougeos.Accounts.{m}","parameters":{parameters}}}"#);
                    for (administrator, want) in [(Ok(false), Said::Refused("not_allowed")), (Ok(true), Said::BadRequest), (Err("ann: no such account".into()), Said::Refused("failed"))] {
                    assert_eq!(read(call.as_bytes(), || administrator).err(), Some(want), "{call}");
                }
            }
        }
    }

    #[test]
    fn an_account_to_add_is_as_written_and_each_value_that_cannot_be_is_named() {
        let whole = json!({"password": "eA==", "name": "ben", "display_name": "Ben", "first_password": "eQ==", "administrator": false});
        let ends = |but: &[(&str, Value)]| {
            let mut p = whole.clone();
            for (field, v) in but {
                p[*field] = v.clone();
            }
            read(json!({"method": "com.rougeos.Accounts.Add", "parameters": p}).to_string().as_bytes(), || Ok(true)).err()
        };
        let long = |n: usize| json!("b".repeat(n));
        for (field, good) in [("name", json!("ben-2")), ("name", long(31)), ("display_name", json!("é".repeat(256))), ("administrator", json!(true)),
                              ("first_password", json!(format!("{}YQ==", "YWFh".repeat(85))))] {
            assert_eq!(ends(&[(field, good.clone())]), None, "{field} {good}");
        }
        let key = "Y2JkZWZnaGktamtsbnJ0dXYtY2JkZWZnaGktamtsbnJ0dXYtY2JkZWZnaGktamtsbnJ0dXYtY2JkZWZnaGktamtsbnJ0dXY=";
        for (field, bad) in [("password", json!("")), ("name", json!("")), ("name", json!("Ben")), ("name", json!("../ben")),
                             ("name", long(256)), ("display_name", json!("")), ("display_name", json!("Ben:B")), ("display_name", json!("é".repeat(257))),
                             ("first_password", json!("")), ("first_password", json!(key)), ("first_password", json!("YWFh".repeat(86)))] {
            assert_eq!(ends(&[(field, bad.clone())]), Some(Said::Value(field)), "{field} {bad}");
        }
        // The names of the machine that this runs on, if it has any: AC14 asks for root.
        for name in record::system_names_and_ids().0.iter().filter(|n| util::valid_name(n)) {
            assert_eq!(ends(&[("name", json!(name))]), Some(Said::Value("name")), "{name}");
        }
        // The first of several, in the order of the call.
        let all = [("password", json!("")), ("name", json!("")), ("display_name", json!("")), ("first_password", json!(""))];
        for i in 0..all.len() {
            assert_eq!(ends(&all[i..]), Some(Said::Value(all[i].0)));
        }
        for (field, bad) in [("password", json!("eA")), ("name", json!("b\"")), ("display_name", json!("Ben \"B\"")), ("display_name", json!("Ben\\B")), ("name", Value::Null), ("administrator", json!(1)), ("revision", json!(1)),
                             ("first_password", json!("eA"))] {
            assert_eq!(ends(&[(field, bad.clone())]), Some(Said::BadRequest), "{field} {bad}");
        }
        for field in whole.as_object().unwrap().keys() {
            let mut p = whole.clone();
            p.as_object_mut().unwrap().remove(field);
            let call = json!({"method": "com.rougeos.Accounts.Add", "parameters": p}).to_string();
            assert_eq!(read(call.as_bytes(), || Ok(true)).err(), Some(Said::BadRequest), "without {field}");
        }
    }

    #[test]
    fn who_adds_an_account_is_an_administrator_and_the_name_nobodys() {
        let b = Bed::new("ask-add");
        let [ann, ben, _] = three(&b, false);
        let images = Imgs(b.disk.clone());
        let ctx = b.ctx(&images, &NoHook);
        let may = |who: &Record, name: &str| may_be_added_by(&ctx, by(who), name, true).map_err(|e| not_begun("add", name, &e));
        assert_eq!((may(&ann, "dan"), may(&ann, "cat")), (Ok(()), Err(Said::Taken("name"))));
        // Who is none hears nothing of who there is.
        for name in ["dan", "cat"] {
            assert_eq!(may(&ben, name), Err(Said::Refused("not_allowed")));
        }
        // The record gone, the folder not.
        b.area.remove_record("cat").unwrap();
        assert_eq!(may(&ann, "cat"), Err(Said::Taken("name")));
    }

    /// What a new recovery key waits on: the account as it was, whole.
    #[test]
    fn a_recovery_key_counts_only_for_the_account_that_it_was_made_for() {
        let b = Bed::new("ask-key");
        let old = b.account("ann", "pw");
        let images = Imgs(b.disk.clone());
        let ctx = b.ctx(&images, &NoHook);
        let record = || b.area.read_record("ann").unwrap().unwrap();
        let new = || {
            let (_, vk) = steps::opened(&ctx, "ann", b"pw").unwrap();
            let (new, key) = NewKey::new(&vk).unwrap();
            (new, key.take())
        };
        let set = |ctx: &Ctx, before: &Record, new: NewKey| {
            let mut begun = false;
            let said = set_recovery_key(ctx, before, new, false, || begun = true);
            (said, begun)
        };
        let opens = |k: &str| b.disk.opens("ann", k.as_bytes());
        let changed = (Said::Refused("changed"), false);
        let first = record();

        // The display name changed, or the account was removed, or made again.
        for other in [Record { real_name: "X".into(), generation: 2, ..first.clone() }, Record { luks_uuid: "0".repeat(36), ..first.clone() },
                      Record { app_data_changes: true, ..first.clone() }] {
            b.area.write_record(&other).unwrap();
            assert_eq!(set(&ctx, &first, new().0), changed);
        }
        b.area.write_record(&first).unwrap();
        let (key, shown) = new();
        b.area.remove_record("ann").unwrap();
        assert_eq!(set(&ctx, &first, key), changed);
        assert_eq!((opens(&shown), opens(&old)), (false, true));
        b.area.write_record(&first).unwrap();

        let (key, shown) = new();
        assert_eq!(set(&ctx, &first, key), (Said::Confirmed(first.luks_uuid.clone(), 2), true));
        assert_eq!((opens(&shown), opens(&old), opens("pw")), (true, false, true));
        assert_eq!(record(), Record { generation: 2, keys: record().keys, ..first.clone() });
        // Another for the account as it was before does nothing.
        assert_eq!(set(&ctx, &first, new().0), changed);

        // Cut by an error after each step: the old one up to the third, the new
        // one from the fourth, and what is said is so.
        for step in 1..=7 {
            let (before, (key, shown)) = (record(), new());
            let hook = At { op: "recovery-key", step, check: None };
            let (said, begun) = set(&b.ctx(&images, &hook), &before, key);
            let done = step >= 4;
            let want = if done { Said::Confirmed(first.luks_uuid.clone(), before.generation + 1) } else { Said::Refused("failed") };
            assert_eq!((said, begun, opens(&shown), opens("pw")), (want, true, done, true), "{step}");
            assert_eq!((record().generation, b.area.read_intent("ann").unwrap()), (before.generation + u64::from(done), None), "{step}");
        }
    }

    /// How a key that waits ends: what the program read after it, and what was
    /// done, in order.
    fn waited(then: Option<&[u8]>, closes: bool, hold: Duration, confirms: Said) -> (String, Vec<&'static str>) {
        waited_told(then, closes, hold, confirms, true)
    }

    fn waited_told(then: Option<&[u8]>, closes: bool, hold: Duration, confirms: Said, is_told: bool) -> (String, Vec<&'static str>) {
        use std::sync::{Arc, Mutex};
        let (mut program, mut s) = UnixStream::pair().unwrap();
        let did = Arc::new(Mutex::new(Vec::new()));
        let (confirmed, undone) = (did.clone(), did.clone());
        let one = own::OneKey::take(&s, Instant::now() + TIME, 1, None).unwrap();
        // What `confirm` holds is gone before anything else is done.
        let held = Arc::new(());
        let is_held = Arc::downgrade(&held);
        let waits = Waits {
            key: steps::key_for_tests("abcd-efgh"),
            confirm: Box::new(move |_, end| {
                assert!(Arc::strong_count(&held) == 1 && end > Instant::now());
                confirmed.lock().unwrap().push("confirm");
                confirms
            }),
            undo: Box::new(move |end| {
                assert!(is_held.upgrade().is_none() && end > Instant::now());
                undone.lock().unwrap().push("undo")
            }),
            one,
        };
        let after = std::thread::scope(|sc| {
            let after = sc.spawn(|| {
                let told = b"{\"parameters\":{\"recovery_key\":\"abcd-efgh\"}}\0";
                let mut key = vec![0; told.len()];
                program.read_exact(&mut key).unwrap();
                assert_eq!(key, told);
                if let Some(message) = then {
                    program.write_all(message).unwrap();
                }
                if closes {
                    program.shutdown(std::net::Shutdown::Write).unwrap();
                }
                let mut after = String::new();
                let _ = program.read_to_string(&mut after);
                after
            });
            waits.serve(&mut s, hold, || is_told);
            s.shutdown(std::net::Shutdown::Both).unwrap();
            after.join().unwrap()
        });
        // There may be another for this person by now.
        drop(own::OneKey::take(&program, Instant::now(), 1, None).unwrap());
        let did = did.lock().unwrap().clone();
        (after, did)
    }

    // One of `waited` at a time: they are the same person's.
    #[test]
    fn a_recovery_key_counts_at_its_confirm_and_at_nothing_else() {
        let yes = b"{\"method\":\"com.rougeos.Accounts.Confirm\",\"parameters\":{}}\0";
        let short = b"{\"method\":\"com.rougeos.Accounts.Confirm\"}\0";
        let long = Duration::from_secs(60);
        let done = Said::Confirmed("x".into(), 2);
        let told = |said: &Said| format!("{}\0", said.message());
        for word in [&yes[..], short] {
            assert_eq!(waited(Some(word), false, long, done.clone()), (told(&done), vec!["confirm"]));
        }
        // Nobody can tell what is so: nothing more is done to it.
        assert_eq!(waited(Some(yes), false, long, Said::NotKnown), (told(&Said::NotKnown), vec!["confirm"]));
        assert_eq!(waited_told(Some(yes), false, long, done.clone(), false), (told(&Said::NotKnown), vec!["confirm"]));
        for no in [Said::Refused("changed"), Said::Refused("not_allowed"), Said::Refused("busy")] {
            assert_eq!(waited(Some(yes), false, long, no.clone()), (told(&no), vec!["confirm", "undo"]));
        }
        let more = "x".repeat(CONFIRM_MAX + 1);
        for other in ["{}\0", "\0", "{\"method\":\"com.rougeos.Accounts.Confirm\",\"parameters\":{\"revision\":7}}\0",
                      "{\"method\":\"com.rougeos.Accounts.Confirm\",\"parameters\":{},\"more\":true}\0",
                      "{\"method\":\"com.rougeos.Accounts.Change\",\"parameters\":{\"revision\":7}}\0", &more] {
            assert_eq!(waited(Some(other.as_bytes()), false, long, done.clone()), (told(&Said::BadRequest), vec!["undo"]), "{other}");
        }
        // Gone, gone in the middle of its word, or silent.
        for (message, closes, hold) in [(None, true, long), (Some(&yes[..20]), true, long), (None, false, Duration::ZERO)] {
            assert_eq!(waited(message, closes, hold, done.clone()), (String::new(), vec!["undo"]));
        }
        // Begun in time and not whole by the end of it.
        let t = Instant::now();
        assert_eq!(waited(Some(&yes[..20]), false, Duration::from_millis(300), done.clone()), (String::new(), vec!["undo"]));
        assert!(t.elapsed() < TIME / 2);
    }

    #[test]
    fn a_change_whose_file_is_not_written_is_not_said_to_be_done() {
        for said in [Said::Done(8), Said::Removed, Said::Confirmed("x".into(), 2)] {
            assert_eq!(once_written(said.clone(), || true), said);
            assert_eq!(once_written(said, || false), Said::NotKnown);
        }
        // Nothing has changed, or it has only begun.
        for said in [Said::Refused("busy"), Said::Value("name"), Said::BadRequest, Said::NotKnown, Said::Begun] {
            assert_eq!(once_written(said.clone(), || panic!("{said:?}")), said);
        }
    }

    /// Whoever set the password before would be taken for not knowing it.
    #[test]
    fn a_new_password_that_is_the_old_one_is_refused_to_who_knows_it() {
        let b = Bed::new("ask-same");
        b.account("ann", "pw");
        let images = Imgs(b.disk.clone());
        let ctx = b.ctx(&images, &NoHook);
        let first = Record { known: vec![KIND_PASSWORD.into()], ..b.area.read_record("ann").unwrap().unwrap() };
        b.area.write_record(&first).unwrap();
        assert_eq!(password_set(&ctx, first.uid, "ann", 1, "pw", "pw"), (Said::Value("new_password"), true));
        assert_eq!(password_set(&ctx, first.uid, "ann", 1, "not it", "not it"), (Said::Wrong(0), false));
        assert_eq!((b.area.read_record("ann").unwrap(), b.area.read_intent("ann").unwrap()), (Some(first.clone()), None));
        // It is not begun, so ops.log has nothing of it. Another one is.
        for (new, said_to_be) in [("pw", &["proven"][..]), ("new", &["proven", "begun"])] {
            let said = std::cell::RefCell::new(Vec::new());
            let mut own = Own { revision: 1, password: password_of("pw") };
            set_password(&ctx, first.uid, "ann", &mut own, &mut password_of(new), || said.borrow_mut().push("proven"), || said.borrow_mut().push("begun"));
            assert_eq!(*said.borrow(), said_to_be, "{new}");
        }
    }

    #[test]
    fn a_creation_that_was_undone_meanwhile_is_changed() {
        assert_eq!(not_begun("add", "ben", steps::GONE), Said::Refused("changed"));
    }

    /// The volume key that a new recovery key waits with goes when that does.
    #[test]
    fn no_copy_of_the_volume_key_is_left_of_a_recovery_key_that_waited() {
        let turned = b"q9Z".map(|b| !b);
        let mut bytes = Vec::with_capacity(60);
        (0..20).for_each(|_| bytes.extend(turned.map(|b| !b)));
        let vk = steps::VolumeKey::new(bytes);
        let (new, _) = NewKey::new(&vk).unwrap();
        drop(vk);
        assert!(is_in_memory(&turned), "it was not found while it is held");
        drop(new);
        assert!(!is_in_memory(&turned));
    }

    #[test]
    fn privacy_answers_are_changed_one_at_a_time() {
        use crate::record::Place;
        let b = Bed::new("privacy-change");
        ann_and_ben(&b);
        let imgs = Imgs(b.disk.clone());
        let ctx = b.ctx(&imgs, &NoHook);
        let record = || b.area.read_record("ann").unwrap().unwrap();
        b.area.write_record(&Record { is_setup_due: true, ..record() }).unwrap();
        let first = record();
        let ask = |v: Value| changed(&ctx, first.uid, "ann", v).0;
        // How often the person is told of a change.
        let told = || b.area.events("ann").unwrap().told().1.as_array().unwrap().iter()
            .find(|c| c["what"] == "privacy_changed").map_or(0, |c| c["count"].as_u64().unwrap());
        let start = first.generation;
        let zurich = json!({"city": 2657896, "name": "Zürich", "latitude": 47.3744, "longitude": 8.5410});
        let kept = Place { city: 2657896, name: "Zürich".into(), latitude: 47.37, longitude: 8.54 };
        let none = json!({"city": 0, "name": "", "latitude": 0.0, "longitude": 0});

        assert_eq!(ask(json!({"revision": start, "privacy": {"usage": true}})), Said::Done(start + 1));
        assert_eq!((record().privacy, told()), (Privacy { usage: Some(true), ..Privacy::default() }, 1));
        let all = json!({"revision": start + 1, "privacy": {"location": false, "errors": false, "place": zurich}});
        assert_eq!(ask(all), Said::Done(start + 2));
        let full = Privacy { location: Some(false), usage: Some(true), errors: Some(false), place: Some(kept.clone()) };
        assert_eq!((record().privacy, told()), (full.clone(), 2));
        // Nothing, or what is so already: the revision stays and nothing is told.
        for nothing in [json!({"usage": true}), json!({"place": zurich}), json!({})] {
            assert_eq!(ask(json!({"revision": start + 2, "privacy": nothing})), Said::Done(start + 2), "{nothing}");
        }
        assert_eq!((record().privacy, told()), (full.clone(), 2));
        assert_eq!(ask(json!({"revision": start + 2, "privacy": {"place": none}})), Said::Done(start + 3));
        assert_eq!(record().privacy, Privacy { place: None, ..full.clone() });
        assert_eq!(ask(json!({"revision": start + 3, "privacy": {"place": zurich}})), Said::Done(start + 4));
        // The computer finds the place from now on.
        assert_eq!(ask(json!({"revision": start + 4, "privacy": {"location": true}})), Said::Done(start + 5));
        assert_eq!(record().privacy, Privacy { location: Some(true), place: None, ..full.clone() });
        // A city meanwhile is refused, also in a call that does not name location.
        assert_eq!(changed(&ctx, first.uid, "ann", json!({"revision": start + 5, "privacy": {"place": zurich}})), (Said::Value("place"), false));
        assert_eq!(ask(json!({"revision": start + 5, "privacy": {"place": none}})), Said::Done(start + 5));
        assert_eq!(ask(json!({"revision": start + 5, "privacy": {"location": false, "place": zurich}})), Said::Done(start + 6));
        assert_eq!((record().privacy.place, told()), (Some(kept), 6));

        // The setup is finished: nothing is told of it, and it stays finished.
        assert!(record().is_setup_due);
        for revision in [start + 6, start + 7] {
            assert_eq!(ask(json!({"revision": revision, "personal_setup": ""})), Said::Done(start + 7));
        }
        assert_eq!((record().is_setup_due, told()), (false, 6));
    }

    #[test]
    fn a_value_that_cannot_be_is_named_as_the_call_names_it() {
        let long = |n: usize| "é".repeat(n);
        for (parameters, want) in [
            (json!({"display_name": ""}), Some("display_name")),
            (json!({"display_name": "Ann\nB"}), Some("display_name")),
            (json!({"display_name": "Ann:B"}), Some("display_name")),
            (json!({"display_name": "Ann \"B\""}), Some("display_name")),
            (json!({"display_name": "Ann\\B"}), Some("display_name")),
            (json!({"display_name": long(257)}), Some("display_name")),
            (json!({"display_name": long(256)}), None),
            (json!({"language": "fr CH"}), Some("language")),
            (json!({"language": "../x"}), Some("language")),
            (json!({"language": ""}), None),
            (json!({"more_languages": [""]}), Some("more_languages")),
            (json!({"more_languages": ["de_CH.UTF-8", "fr:de"]}), Some("more_languages")),
            (json!({"more_languages": vec!["de"; 9]}), Some("more_languages")),
            (json!({"more_languages": vec!["de"; 8]}), None),
            (json!({"more_languages": []}), None),
            (json!({"formats": "de CH"}), Some("formats")),
            (json!({"formats": ""}), None),
            (json!({"personal_setup": "due"}), Some("personal_setup")),
            (json!({"personal_setup": "done"}), Some("personal_setup")),
            (json!({"personal_setup": ""}), None),
            (json!({"privacy": {}}), None),
            (json!({"privacy": {"location": true}}), None),
            (json!({"privacy": {"location": true, "place": {"city": 1, "name": "A", "latitude": 0, "longitude": 0}}}), Some("place")),
            (json!({"privacy": {"location": true, "place": {"city": 0, "name": "", "latitude": 0, "longitude": 0}}}), Some("place")),
            (json!({"privacy": {"place": {"city": 0, "name": "", "latitude": 0, "longitude": 0}}}), None),
            (json!({"privacy": {"place": {"city": 0, "name": "A", "latitude": 0, "longitude": 0}}}), Some("privacy")),
            (json!({"privacy": {"place": {"city": 1, "name": "", "latitude": 0, "longitude": 0}}}), Some("privacy")),
            (json!({"privacy": {"place": {"city": 1, "name": "A\"B", "latitude": 0, "longitude": 0}}}), Some("privacy")),
            (json!({"privacy": {"place": {"city": 1, "name": "A", "latitude": 90.1, "longitude": 0}}}), Some("privacy")),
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
        // More languages come after one's own only.
        assert_eq!(ask(json!({"revision": 4, "more_languages": ["de_CH.UTF-8"]})), Said::Value("language"));
        assert_eq!(ask(json!({"revision": 4, "language": "en_US.UTF-8", "more_languages": ["de_CH.UTF-8"], "formats": "fr_CH.UTF-8"})), Said::Done(5));
        let r = record();
        assert_eq!((r.language, r.more_languages, r.formats), (some("en_US.UTF-8"), vec!["de_CH.UTF-8".to_string()], some("fr_CH.UTF-8")));
        assert_eq!(ask(json!({"revision": 5, "language": ""})), Said::Value("language"));
        assert_eq!(ask(json!({"revision": 5, "language": "", "more_languages": [], "formats": ""})), Said::Done(6));
        b.area.write_record(&Record { generation: 4, ..record() }).unwrap();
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

    /// The change is cut short, and what is found then is not what it was made on:
    /// a password's slot is gone, or the whole image is another.
    #[test]
    fn a_change_cut_over_a_damaged_or_another_image_is_not_said_to_have_done_nothing() {
        for (step, lost, want) in [(1, "old", Said::Refused("repair")), (2, "old", Said::Refused("repair")), (4, "new", Said::NotKnown),
                                   (1, "image", Said::NotKnown), (4, "image", Said::NotKnown)] {
            let b = Bed::new(&format!("ask-damage-{step}-{lost}"));
            b.account("ann", "old");
            let images = Imgs(b.disk.clone());
            let first = b.area.read_record("ann").unwrap().unwrap();
            let free = (0..).find(|n| first.keys.iter().all(|k| k.slot != *n)).unwrap();
            let damage = |at: u32| match lost {
                _ if at != step => {}
                "old" => b.disk.lose_slot("ann", first.password_slot().unwrap()),
                "new" => b.disk.lose_slot("ann", free),
                _ => b.disk.replace("ann"),
            };
            let hook = At { op: "passwd", step, check: Some(&damage) };
            assert_eq!(password_set(&b.ctx(&images, &hook), first.uid, "ann", 1, "old", "new"), (want, true), "{step} {lost}");
        }
    }

    /// The change is cut short, and the record that is found then has the next
    /// revision, but is not the one that was to be written.
    #[test]
    fn another_record_with_the_revision_that_was_to_be_is_not_this_change() {
        struct Meanwhile<'a>(&'a Area);
        impl steps::Hook for Meanwhile<'_> {
            fn at(&self, op: &str, user: &str, step: u32) -> Res<()> {
                assert!(["update", "passwd"].contains(&op) && step == 1);
                let r = self.0.read_record(user)?.unwrap();
                let slot = r.password_slot()?;
                let another = Record { real_name: "Another".into(), ..r.with_slot(KIND_PASSWORD, slot, slot + 5, &r.keys[0].fp) };
                self.0.write_record(&another)?;
                assert_eq!(self.0.read_record(user), Ok(Some(another)));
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
        b.account("ben", "pw");
        assert_eq!(password_set(&ctx, uid, "ben", 1, "pw", "new"), (Said::NotKnown, true));
    }

    #[test]
    fn a_new_password_is_set_by_who_knows_the_old_one_at_the_revision_they_saw() {
        let b = Bed::new("ask-password");
        let key = b.account("ann", "old");
        let images = Imgs(b.disk.clone());
        let ctx = b.ctx(&images, &NoHook);
        let record = || b.area.read_record("ann").unwrap().unwrap();
        let first = record();
        let opens = |p: &str| b.disk.opens("ann", p.as_bytes());

        assert_eq!(password_set(&ctx, first.uid, "ann", 1, "wrong", "new"), (Said::Wrong(0), false));
        for (uid, name, revision) in [(first.uid + 1, "ann", 1), (first.uid, "ben", 1), (first.uid, "ann", 0), (first.uid, "ann", 2)] {
            assert_eq!(password_set(&ctx, uid, name, revision, "old", "new"), (Said::Refused("changed"), false));
        }
        assert_eq!((record(), opens("old"), opens("new")), (first.clone(), true, false));

        assert_eq!(password_set(&ctx, first.uid, "ann", 1, "old", "new"), (Said::Done(2), true));
        assert_eq!((record().generation, opens("old"), opens("new"), opens(&key)), (2, false, true, true));
        // Pressed again: the first press counted.
        assert_eq!(password_set(&ctx, first.uid, "ann", 1, "old", "new"), (Said::Refused("changed"), false));
        // Nothing but the slot is another than at first.
        assert_eq!(record(), Record { generation: 2, keys: record().keys, ..first.clone() });
        assert_eq!(password_set(&ctx, first.uid, "ann", 2, "new", "new"), (Said::Value("new_password"), true));
        assert_eq!(record().generation, 2);

        b.disk.slot_fails.set(Some(record().password_slot().unwrap()));
        assert_eq!(password_set(&ctx, first.uid, "ann", 2, "new", "x"), (Said::Refused("failed"), false));
        b.disk.slot_fails.set(None);
        // Memory for the check, and then none for the new one's slot.
        let mut own = Own { revision: 2, password: password_of("new") };
        let said = set_password(&ctx, first.uid, "ann", &mut own, &mut password_of("x"), || b.disk.no_turn.set(Some(turns::NO_MEMORY)), || {});
        assert_eq!((said, record().generation, opens("new"), opens("x")), (Said::Refused("memory"), 2, true, false));
        b.disk.no_turn.set(None);
        b.area.write_record(&Record { generation: REVISION_MAX, ..record() }).unwrap();
        assert_eq!(password_set(&ctx, first.uid, "ann", REVISION_MAX, "new", "x"), (Said::Refused("failed"), false));
    }

    /// Their own recovery key does for a password that was forgotten, but not to set
    /// the one that is there: whoever knows that would be taken for not knowing it.
    #[test]
    fn a_new_password_is_set_by_ones_own_recovery_key_too() {
        let b = Bed::new("ask-password-key");
        let key = b.account("ann", "old");
        let images = Imgs(b.disk.clone());
        let ctx = b.ctx(&images, &NoHook);
        let uid = b.area.read_record("ann").unwrap().unwrap().uid;
        let other = steps::new_recovery_key().unwrap();
        assert_eq!(password_set(&ctx, uid, "ann", 1, &other, "new"), (Said::Wrong(0), false));
        assert_eq!(password_set(&ctx, uid, "ann", 1, &key, "old"), (Said::Value("new_password"), true));
        b.disk.no_turn.set(Some(turns::NO_MEMORY));
        assert_eq!(password_set(&ctx, uid, "ann", 1, &key, "new").0, Said::Refused("memory"));
        b.disk.no_turn.set(None);
        assert!(b.area.events("ann").unwrap().is_empty());
        assert_eq!(password_set(&ctx, uid, "ann", 1, &key, "new"), (Said::Done(2), true));
        assert_eq!((["old", "new", &key].map(|p| b.disk.opens("ann", p.as_bytes())), b.area.events("ann").unwrap().is_empty()), ([false, true, true], false));
    }

    /// How a reset by Ann ends, and whether it was begun.
    fn reset(ctx: &Ctx, pair: &Pair, ann: &Record, target: &Target, new: &str) -> (Said, bool) {
        let mut begun = false;
        let said = reset_password(ctx, by(ann), "ben", target, pair, &mut password_of(new), || begun = true);
        (said, begun)
    }

    #[test]
    fn an_administrator_gives_a_new_password_only_where_there_is_a_way_in() {
        let b = Bed::new("ask-reset");
        let key = ann_and_ben(&b);
        let images = Imgs(b.disk.clone());
        let ctx = b.ctx(&images, &NoHook);
        let record = |name: &str| b.area.read_record(name).unwrap().unwrap();
        let (ann, ben, pair) = (record("ann"), record("ben"), b.pair("ann", "pw"));
        let refused = |why| (Said::Refused(why), false);
        let put = |r: &Record| b.area.write_record(r).unwrap();
        // Whose it is, and as it was seen.
        assert_eq!(reset(&ctx, &pair, &ann, &target(&ann), "x"), (Said::Value("account"), false));
        assert_eq!(reset(&ctx, &pair, &ben, &target(&ben), "x"), refused("not_allowed"));
        assert_eq!(reset(&ctx, &pair, &ann, &Target { revision: 9, ..target(&ben) }, "x"), refused("changed"));
        assert_eq!(reset(&ctx, &pair, &ann, &Target { account: "another".into(), revision: 1 }, "x"), refused("changed"));
        // What Ann waits for, and then that nobody could: while she waits, a protected
        // account is to her as any other.
        for (theirs, own, why) in [
            (Record { way_in: None, ..ben.clone() }, ann.clone(), "protected"),
            (Record { admin: true, way_in: None, ..ben.clone() }, ann.clone(), "protected"),
            (Record { way_in: None, ..ben.clone() }, Record { known: vec!["password".into()], ..ann.clone() }, "own_keys"),
            (ben.clone(), Record { known: vec!["password".into()], ..ann.clone() }, "own_keys"),
            (ben.clone(), Record { known: vec!["recovery?".into()], ..ann.clone() }, "own_keys"),
            // Her right taken and given again meanwhile.
            (ben.clone(), Record { grant: 9, ..ann.clone() }, "changed"),
        ] {
            (put(&theirs), put(&own));
            assert_eq!(reset(&ctx, &pair, &ann, &target(&ben), "x"), refused(why));
        }
        // Another administrator has the last copy.
        (put(&Record { copy: None, ..ann.clone() }), put(&Record { user_name: "dan".into(), uid: 1009, luks_uuid: "dan".into(), ..ann.clone() }));
        for ben in [Record { way_in: None, ..ben.clone() }, ben.clone()] {
            put(&ben);
            assert_eq!(reset(&ctx, &pair, &ann, &target(&ben), "x"), refused("another_administrator"));
        }
        put(&ann);
        assert_eq!(["old-pw", "x", &key].map(|p| b.disk.opens("ben", p.as_bytes())), [true, false, true]);
        assert_eq!((record("ben"), b.area.read_intent("ben").unwrap()), (ben.clone(), None));

        // Nothing is said of the one before, and it is known to Ann from now on.
        put(&Record { known: vec!["recovery".into()], ..ben.clone() });
        assert_eq!(reset(&ctx, &pair, &ann, &target(&ben), "old-pw"), (Said::Done(2), true));
        assert_eq!(record("ben").known, ["password", "recovery"]);
        assert_eq!(reset(&ctx, &pair, &ann, &target(&ben), "x"), refused("changed"));
        assert_eq!(reset(&ctx, &pair, &ann, &target(&record("ben")), "x"), (Said::Done(3), true));
        assert_eq!(["old-pw", "x", &key].map(|p| b.disk.opens("ben", p.as_bytes())), [false, true, true]);
        let (events, _) = b.area.events("ben").unwrap().told();
        assert_eq!((events.as_array().unwrap().len(), &events[0]["what"], &events[0]["by"]["name"]), (2, &json!("password_by_administrator"), &json!("ann")));
    }

    /// Cut by an error after each step of each of the two: what the caller is told is
    /// so.
    #[test]
    fn a_reset_or_an_end_of_protection_that_is_cut_says_which_it_is() {
        for step in 1..=7 {
            let b = Bed::new(&format!("ask-reset-cut-{step}"));
            ann_and_ben(&b);
            let images = Imgs(b.disk.clone());
            let record = |name: &str| b.area.read_record(name).unwrap().unwrap();
            let (ann, ben, pair) = (record("ann"), record("ben"), b.pair("ann", "pw"));
            let said = reset(&b.ctx(&images, &At { op: "reset", step, check: None }), &pair, &ann, &target(&ben), "x");
            let done = step >= 4;
            assert_eq!((said, record("ben").generation), ((if done { Said::Done(2) } else { Said::Refused("failed") }, true), 1 + done as u64), "{step}");
            assert_eq!(["old-pw", "x"].map(|p| b.disk.opens("ben", p.as_bytes())), [!done, done], "{step}");

            let protected = Record { way_in: None, keys: record("ben").keys[..2].to_vec(), ..record("ben") };
            b.area.write_record(&protected).unwrap();
            b.disk.lose_slot("ben", 2);
            let password = if done { "x" } else { "old-pw" };
            let mut own = Own { revision: protected.generation, password: password_of(password) };
            // Seven only where a slot goes too.
            let said = unprotect(&b.ctx(&images, &At { op: "unprotect", step, check: None }), ben.uid, "ben", &mut own, || {}, || {});
            let revision = protected.generation;
            assert_eq!(said, if done { Said::Done(revision + 1) } else { Said::Refused("failed") }, "{step}");
            assert_eq!((record("ben").generation, pair.way_in(&record("ben")).unwrap().is_some()), (revision + done as u64, done), "{step}");
        }
    }

    #[test]
    fn protection_goes_on_with_a_key_of_ones_own_and_off_by_the_password() {
        let b = Bed::new("ask-protect");
        ann_and_ben(&b);
        let images = Imgs(b.disk.clone());
        let ctx = b.ctx(&images, &NoHook);
        let record = |name: &str| b.area.read_record(name).unwrap().unwrap();
        let (ann, ben, pair) = (record("ann"), record("ben"), b.pair("ann", "pw"));
        let protect = |of: &Record| {
            let new = NewKey::new(&steps::opened(&ctx, &of.user_name, if of.admin { b"pw" } else { b"old-pw" }).unwrap().1).unwrap().0;
            set_recovery_key(&ctx, of, new, true, || {})
        };
        let off = |of: &Record, password: &str| {
            let (mut proven, mut begun) = (false, false);
            let mut own = Own { revision: of.generation, password: password_of(password) };
            (unprotect(&ctx, of.uid, &of.user_name, &mut own, || proven = true, || begun = true), proven, begun)
        };
        // An administrator has nothing to switch, and nobody a folder that an
        // administrator could still open with the password that they typed.
        assert_eq!((protect(&ann), off(&ann, "pw")), (Said::Refused("not_allowed"), (Said::Refused("not_allowed"), false, false)));
        // Said before a try is spent on it (own.rs).
        assert_eq!((may_be_unprotected(&ctx, &ann), may_be_unprotected(&ctx, &ben)), (Err(NOT_ALLOWED.into()), Ok(pair.public.clone())));
        assert_eq!(protect(&ben), Said::Refused("own_password"));
        let ben = Record { known: vec!["recovery".into()], ..ben };
        b.area.write_record(&ben).unwrap();
        // It is off: the password is asked for all the same.
        assert_eq!(off(&ben, "wrong"), (Said::Wrong(0), false, false));
        assert_eq!(off(&ben, "old-pw"), (Said::Done(1), true, false));

        assert_eq!(protect(&ben), Said::Confirmed(ben.luks_uuid.clone(), 2));
        assert_eq!((pair.way_in(&record("ben")).unwrap().is_some(), record("ben").known, record("ben").keys.len()), (false, vec![], 2));
        assert_eq!(protect(&record("ben")), Said::Refused("protected"));
        assert_eq!(reset(&ctx, &pair, &ann, &target(&record("ben")), "x").0, Said::Refused("protected"));

        assert_eq!(off(&record("ben"), "wrong"), (Said::Wrong(0), false, false));
        assert_eq!(off(&Record { generation: 1, ..record("ben") }, "old-pw"), (Said::Refused("changed"), false, false));
        assert_eq!(off(&record("ben"), "old-pw"), (Said::Done(3), true, true));
        assert_eq!(reset(&ctx, &pair, &ann, &target(&record("ben")), "x").0, Said::Done(4));
        // Without a pair that somebody can open there is nothing to lock it for, but the
        // key that there is ends all the same: a copy may only be out of sight.
        b.area.write_record(&Record { copy: None, ..ann }).unwrap();
        let ben = Record { known: vec![], ..record("ben") };
        b.area.write_record(&ben).unwrap();
        let new = NewKey::new(&steps::opened(&ctx, "ben", b"x").unwrap().1).unwrap().0;
        assert_eq!((may_be_protected(&ben), pair::current(&ctx)), (Ok(()), Ok(None)));
        assert_eq!(set_recovery_key(&ctx, &ben, new, true, || {}), Said::Confirmed(ben.luks_uuid.clone(), 5));
        assert_eq!(may_be_protected(&record("ben")), Err(PROTECTED.into()));
        assert_eq!(off(&record("ben"), "x"), (Said::Refused("failed"), false, false));
    }

    /// Cut by an error after each step of spec 26 section 6.1. The caller is told
    /// what is so: the old password up to the third, the new one from the fourth.
    #[test]
    fn a_password_change_that_is_cut_is_the_old_one_or_the_new_one_and_says_which() {
        for step in 1..=7 {
            let b = Bed::new(&format!("ask-password-cut-{step}"));
            b.account("ann", "old");
            let images = Imgs(b.disk.clone());
            let hook = At { op: "passwd", step, check: None };
            let first = b.area.read_record("ann").unwrap().unwrap();
            let said = password_set(&b.ctx(&images, &hook), first.uid, "ann", 1, "old", "new");
            let after = b.area.read_record("ann").unwrap().unwrap();
            assert_eq!(b.area.read_intent("ann").unwrap(), None);
            let opens = ["old", "new"].map(|p| b.disk.opens("ann", p.as_bytes()));
            if step < 4 {
                assert_eq!((said, opens, after), ((Said::Refused("failed"), true), [true, false], first), "{step}");
            } else {
                assert_eq!((said, opens, after.generation), ((Said::Done(2), true), [false, true], 2), "{step}");
            }
        }
    }

    #[test]
    fn a_persons_account_may_be_removed_as_they_saw_it_and_the_last_administrators_never() {
        let b = Bed::new("ask-remove");
        b.account("ann", "pw");
        let ann = b.area.read_record("ann").unwrap().unwrap();
        let images = Imgs(b.disk.clone());
        let ctx = b.ctx(&images, &NoHook);
        let may = |uid, name: &str, revision| may_be_removed(&ctx, uid, name, revision, true).map_err(|e| not_begun("test", name, &e));
        assert_eq!(may(ann.uid, "ann", 1), Err(Said::Refused("last_administrator")));
        // Another account changes nothing in that, but for an administrator's.
        let ben = Record { user_name: "ben".into(), uid: ann.uid + 1, admin: false, ..ann.clone() };
        b.area.write_record(&ben).unwrap();
        assert_eq!(may(ann.uid, "ann", 1), Err(Said::Refused("last_administrator")));
        assert_eq!(may(ben.uid, "ben", 1), Ok(()));
        for (uid, name, revision) in [(ann.uid, "ben", 1), (ben.uid, "ben", 2), (ben.uid, "cat", 1)] {
            assert_eq!(may(uid, name, revision), Err(Said::Refused("changed")));
        }
        b.area.write_record(&Record { admin: true, copy: ann.copy.clone(), ..ben.clone() }).unwrap();
        assert_eq!(may(ann.uid, "ann", 1), Ok(()));
        // Of no administrator at all, one is not the last.
        for r in [&ben, &Record { admin: false, ..ann.clone() }] {
            b.area.write_record(r).unwrap();
        }
        assert_eq!(may(ann.uid, "ann", 1), Ok(()));
        std::fs::write(b.dir.join("accounts/users/ann.json"), "{").unwrap();
        assert_eq!(may(ann.uid, "ann", 1), Err(Said::Refused("failed")));
    }

    /// Ann, an administrator, Ben, one too where `ben` says so, and Cat, who is
    /// none, each with an image. A bed's accounts are all administrators at first.
    fn three(b: &Bed, ben: bool) -> [Record; 3] {
        let all = [("ann", true), ("ben", ben), ("cat", false)];
        for (name, admin) in all {
            b.account(name, "pw");
            let n = name.as_bytes()[0] as u32;
            b.area.write_record(&Record { admin, uid: 1000 + n, gid: 1000 + n, ..b.area.read_record(name).unwrap().unwrap() }).unwrap();
        }
        pair::give_to_all(&b.ctx(&Imgs(b.disk.clone()), &NoHook), &b.pair("ann", "pw"), &no_lock).unwrap();
        all.map(|(name, _)| b.area.read_record(name).unwrap().unwrap())
    }

    fn by(r: &Record) -> (u32, &str) {
        (r.uid, &r.user_name)
    }

    fn target(r: &Record) -> Target {
        Target { account: r.luks_uuid.clone(), revision: r.generation }
    }

    #[test]
    fn an_administrator_may_remove_another_account_as_they_saw_it() {
        let b = Bed::new("ask-remove-another");
        let [ann, ben, cat] = three(&b, true);
        let images = Imgs(b.disk.clone());
        let ctx = b.ctx(&images, &NoHook);
        let may = |who: &Record, t: &Target, signed_in, state: &'static str| {
            may_be_removed_by(&ctx, by(who), t, signed_in, |name| {
                assert_eq!(name, "ben");
                state
            }, true).map(|r| r.user_name).map_err(|e| not_begun("test", "ben", &e))
        };
        let (done, refused) = (Ok("ben".to_string()), |why| Err(Said::Refused(why)));
        // The page said they were signed out, or that their session ends.
        for (state, unsaid, said) in [("inactive", &done, &done), ("opening", &refused("signed_in"), &done), ("active", &refused("signed_in"), &done),
                                      ("closing", &refused("signed_in"), &done), ("unknown", &refused("failed"), &refused("failed"))] {
            assert_eq!((&may(&ann, &target(&ben), false, state), &may(&ann, &target(&ben), true, state)), (unsaid, said), "{state}");
        }
        // Their own, whatever they saw of it; not as it was seen; the name made
        // again, at the same revision.
        for revision in [1, 9] {
            assert_eq!(may(&ann, &Target { revision, ..target(&ann) }, true, "active"), Err(Said::Value("account")));
        }
        let old = Target { account: "0".repeat(36), revision: 1 };
        for t in [Target { revision: 2, ..target(&ben) }, old, Target { account: String::new(), revision: 1 }] {
            assert_eq!(may(&ann, &t, true, "active"), refused("changed"));
        }
        // Who is no administrator, or whose name is another's by now, hears nothing else.
        for (uid, name) in [by(&cat), (ann.uid + 1, "ann"), (ann.uid, "dan")] {
            for t in [target(&ben), Target { revision: 2, ..target(&ben) }, target(&cat)] {
                let r = Record { uid, user_name: name.into(), ..ann.clone() };
                assert_eq!(may(&r, &t, false, "active"), refused("not_allowed"));
            }
        }
        // One whose display name is not known may be removed as any other.
        b.area.write_record(&Record { provisional: true, ..ben.clone() }).unwrap();
        assert_eq!(may(&ann, &target(&ben), false, "inactive"), done);
        assert_eq!(name_of(&b.area, &Target { revision: 9, ..target(&ben) }), Ok(Some("ben".into())));
        assert_eq!(name_of(&b.area, &Target { account: "x".into(), revision: 1 }), Ok(None));
    }

    #[test]
    fn an_administrator_gives_and_takes_the_right_and_the_last_one_keeps_it() {
        let b = Bed::new("ask-right");
        let [ann, ben, _] = three(&b, false);
        let images = Imgs(b.disk.clone());
        let ctx = b.ctx(&images, &NoHook);
        let record = |name: &str| b.area.read_record(name).unwrap().unwrap();
        let pair = b.pair("ann", "pw");
        let set = |who: &Record, of: &Record, on| {
            let (mut begun, before) = (false, record(&of.user_name).generation);
            let said = set_administrator(&ctx, by(who), &of.user_name, &target(of), on, Some(&pair), || begun = true);
            assert_eq!(begun, record(&of.user_name).generation != before, "{said:?}");
            said
        };
        // The only one keeps it, and what is so already stays.
        assert_eq!(set(&ann, &ann, false), Said::Refused("last_administrator"));
        assert_eq!((set(&ann, &ann, true), set(&ann, &ben, false)), (Said::Done(1), Said::Done(1)));
        assert_eq!(set(&ben, &ann, false), Said::Refused("not_allowed"));

        assert_eq!(set(&ann, &ben, true), Said::Done(2));
        // Nothing but the right is another than before, and what comes with it.
        assert_eq!(record("ben"), Record { admin: true, generation: 2, copy: record("ben").copy, grant: 1, ..ben.clone() });
        assert_eq!(b.pair("ben", "pw").public, pair.public);
        assert_eq!(set(&ann, &ben, false), Said::Refused("changed"));
        // The account that was locked is the one that is meant, whatever it is called.
        assert_eq!(set_administrator(&ctx, by(&ann), "cat", &target(&record("ben")), false, None, || panic!()), Said::Refused("changed"));

        // Ben's account came back with its folder and has not been signed in to
        // since: it counts, and its right can be taken as well.
        b.area.write_record(&Record { provisional: true, ..record("ben") }).unwrap();
        assert_eq!(may_be_set_by(&ctx, by(&ann), &target(&ann), false, true), Ok(ann.clone()));
        assert_eq!(may_be_removed(&ctx, ann.uid, "ann", 1, true), Ok(()));
        assert_eq!(set(&ann, &record("ben"), false), Said::Done(3));
        assert!(!record("ben").admin && record("ben").provisional);
        assert_eq!(set(&ann, &ann, false), Said::Refused("last_administrator"));
        b.area.write_record(&Record { generation: REVISION_MAX, ..record("ben") }).unwrap();
        assert_eq!(set(&ann, &record("ben"), true), Said::Refused("failed"));
    }

    /// An administrator can be asked at the desktop for one's own switch, as it was
    /// seen, and for nobody else's.
    #[test]
    fn only_ones_own_app_data_switch_may_be_asked_for() {
        let b = Bed::new("ask-asked-for");
        let [ann, ben, cat] = three(&b, false);
        let looks = |who: (u32, &str), of: &Record, revision| may_be_asked_for(&b.area, who, &Target { revision, ..target(of) }).map(|r| r.user_name).map_err(|e| e.to_string());
        let (not_allowed, changed) = (Err(NOT_ALLOWED.to_string()), Err(CHANGED.to_string()));
        assert_eq!(looks(by(&ben), &ben, ben.generation), Ok("ben".into()));
        assert_eq!(looks(by(&ben), &ben, ben.generation + 1), changed);
        for of in [&ann, &cat] {
            assert_eq!(looks(by(&ben), of, of.generation), not_allowed);
        }
        // His name with another number, and somebody without an account.
        assert_eq!(looks((cat.uid, "ben"), &ben, ben.generation), not_allowed);
        assert_eq!(looks((4000, "nobody"), &ben, ben.generation), not_allowed);
        // What is on already is, whatever the press saw.
        b.area.write_record(&Record { app_data_changes: true, ..ben.clone() }).unwrap();
        assert_eq!(looks(by(&ben), &ben, ben.generation + 1), Ok("ben".into()));
    }

    #[test]
    fn the_app_data_switch_is_an_administrators_to_set_and_anyones_to_switch_off_for_themselves() {
        let b = Bed::new("ask-switch");
        let [ann, ben, cat] = three(&b, false);
        let images = Imgs(b.disk.clone());
        let ctx = b.ctx(&images, &NoHook);
        let record = |name: &str| b.area.read_record(name).unwrap().unwrap();
        // Of the account `of` as it was at `revision`.
        let set = |who: &Record, of: &Record, revision, on| {
            let (mut begun, before) = (false, record(&of.user_name));
            let said = set_app_data_changes(&ctx, by(who), &of.user_name, &Target { revision, ..target(of) }, on, || begun = true);
            let after = record(&of.user_name);
            // Nothing but the switch is another than before, and only where it is.
            let generation = before.generation + u64::from(begun);
            assert_eq!(after, Record { app_data_changes: before.app_data_changes != begun, generation, ..before }, "{said:?}");
            if let Said::Done(revision) = said {
                assert_eq!((after.app_data_changes, revision), (on, generation));
            } else {
                assert!(!begun, "{said:?}");
            }
            said
        };
        let (allowed, not_allowed, changed) = (Said::Done, Said::Refused("not_allowed"), Said::Refused("changed"));
        assert!([&ann, &ben, &cat].iter().all(|r| !r.app_data_changes));

        // An administrator: anybody's and their own, on as it was seen.
        assert_eq!(set(&ann, &ben, 2, true), changed);
        assert_eq!((set(&ann, &ben, 1, true), set(&ann, &ann, 1, true)), (allowed(2), allowed(2)));
        // So already, whatever was seen.
        assert_eq!((set(&ann, &ben, 1, true), set(&ann, &cat, 9, false)), (allowed(2), allowed(1)));

        // Anyone else: their own, off, whatever was seen; nothing else, and it
        // makes no difference how it is now or whether there is such an account.
        assert_eq!((set(&ben, &ben, 2, true), set(&ben, &cat, 1, true), set(&ben, &cat, 1, false), set(&ben, &ann, 2, false)),
                   (not_allowed, Said::Refused("not_allowed"), Said::Refused("not_allowed"), Said::Refused("not_allowed")));
        let nobodys = Target { account: "0".repeat(36), revision: 1 };
        for (who, want) in [(&ben, NOT_ALLOWED), (&ann, CHANGED)] {
            for on in [true, false] {
                assert_eq!(may_be_switched_by(&b.area, by(who), &nobodys, on), Err(want.to_string()));
            }
        }
        assert_eq!(set(&ben, &ben, 1, false), allowed(3));
        assert_eq!(set(&ben, &ben, 3, false), allowed(3));
        assert_eq!(set(&ben, &ben, 3, true), Said::Refused("not_allowed"));

        // The press that switched it on before does not do so again, and off
        // needs no page that is new.
        assert_eq!(set(&ann, &ben, 1, true), Said::Refused("changed"));
        assert_eq!((set(&ann, &ben, 3, true), set(&ann, &ben, 1, false)), (allowed(4), allowed(5)));

        // The name is another person's by now, or the account that was locked
        // is not the one that is meant.
        for uid in [ben.uid + 7, cat.uid] {
            assert_eq!(may_be_switched_by(&b.area, (uid, "ben"), &target(&ben), false), Err(NOT_ALLOWED.into()));
        }
        assert_eq!(set_app_data_changes(&ctx, by(&ann), "cat", &target(&ben), false, || panic!()), Said::Refused("changed"));

        // It stays with who is no administrator any more, theirs to switch off;
        // and one that was taken back in is set as any other.
        b.area.write_record(&Record { admin: false, ..record("ann") }).unwrap();
        assert_eq!((set(&ann, &ann, 2, true), set(&ann, &ben, 5, true)), (Said::Refused("not_allowed"), Said::Refused("not_allowed")));
        assert_eq!(set(&ann, &ann, 2, false), allowed(3));
        b.area.write_record(&Record { admin: true, ..record("ann") }).unwrap();
        b.area.write_record(&Record { provisional: true, ..record("ben") }).unwrap();
        assert_eq!(set(&ann, &ben, 5, true), allowed(6));
    }

    #[test]
    fn dev_mode_is_an_administrators_for_themself() {
        let b = Bed::new("ask-dev");
        let [ann, ben, _] = three(&b, false);
        let images = Imgs(b.disk.clone());
        let ctx = b.ctx(&images, &NoHook);
        let record = |name: &str| b.area.read_record(name).unwrap().unwrap();
        let set = |who: &Record, revision, on| {
            let (mut begun, before) = (false, record(&who.user_name));
            let said = set_dev_mode(&ctx, who.uid, &who.user_name, revision, on, || begun = true);
            let after = record(&who.user_name);
            // Nothing but the switch is another than before, and only where it is.
            assert_eq!(after, Record { dev_mode: before.dev_mode != begun, generation: before.generation + u64::from(begun), ..before }, "{said:?}");
            if let Said::Done(revision) = said {
                assert_eq!((after.dev_mode, revision), (on, after.generation));
            } else {
                assert!(!begun, "{said:?}");
            }
            said
        };
        let (not_allowed, changed) = (|| Said::Refused("not_allowed"), || Said::Refused("changed"));
        // On as it was seen, and so already whatever was seen; off whatever was seen.
        assert_eq!((set(&ann, 2, true), set(&ann, 1, true), set(&ann, 1, true)), (changed(), Said::Done(2), Said::Done(2)));
        assert_eq!((set(&ann, 9, false), set(&ann, 1, false)), (Said::Done(3), Said::Done(3)));
        // The press that switched it on does not do so again.
        assert_eq!(set(&ann, 1, true), changed());
        // Nobody else's, and nobody's who has the name by now.
        assert_eq!((set(&ben, 1, true), set(&ben, 1, false)), (not_allowed(), not_allowed()));
        assert_eq!(may_set_dev_mode(&b.area, ann.uid + 7, "ann", 3, false), Err(NOT_ALLOWED.into()));

        // It goes with the right, taken by whoever takes it, and does not come back with it.
        assert_eq!(set_administrator(&ctx, by(&ann), "ben", &target(&ben), true, None, || {}), Said::Done(2));
        for at in [3, 6] {
            assert_eq!(set(&ben, at - 1, true), Said::Done(at));
            let taken = |on| set_administrator(&ctx, if at == 3 { by(&ann) } else { by(&ben) }, "ben", &target(&record("ben")), on, None, || {});
            assert_eq!((taken(false), record("ben").dev_mode, record("ben").admin), (Said::Done(at + 1), false, false));
            assert_eq!(set(&ben, at + 1, true), not_allowed());
            assert_eq!(set_administrator(&ctx, by(&ann), "ben", &target(&record("ben")), true, None, || {}), Said::Done(at + 2));
            assert!(!record("ben").dev_mode);
        }
        // Being taken is taken.
        b.area.write_intent("ben", &Intent::Update { record: Record { admin: false, generation: 9, ..record("ben") }, sweep: vec![], entry: None }).unwrap();
        for on in [true, false] {
            assert_eq!(may_set_dev_mode(&b.area, ben.uid, "ben", 8, on), Err(NOT_ALLOWED.into()));
        }
    }

    /// An administrator's on and the person's own off at once: both were let through
    /// at first, and it ends as one after the other, whichever came first.
    #[test]
    fn on_and_off_at_once_end_as_one_after_the_other() {
        let changed = || Said::Refused("changed");
        for (was, on_first, first, second, is) in [(false, true, Said::Done(2), Said::Done(3), false), (false, false, Said::Done(1), Said::Done(2), true),
                                                   (true, true, Said::Done(1), Said::Done(2), false), (true, false, Said::Done(2), changed(), false)] {
            let b = Bed::new("ask-switch-both");
            let [ann, ben, _] = three(&b, false);
            b.area.write_record(&Record { app_data_changes: was, ..ben.clone() }).unwrap();
            let images = Imgs(b.disk.clone());
            let ctx = b.ctx(&images, &NoHook);
            let seen = target(&ben);
            for (who, on) in [(&ann, true), (&ben, false)] {
                assert!(may_be_switched_by(&b.area, by(who), &seen, on).is_ok());
            }
            let press = |on| set_app_data_changes(&ctx, by(if on { &ann } else { &ben }), "ben", &seen, on, || {});
            assert_eq!((press(on_first), press(!on_first)), (first, second), "{was} {on_first}");
            assert_eq!(b.area.read_record("ben").unwrap().unwrap().app_data_changes, is, "{was} {on_first}");
        }
    }

    /// A right that is being taken is none, and the switch of a change that was cut
    /// is as that change left it.
    #[test]
    fn a_cut_change_of_the_right_or_the_switch_counts_as_finished() {
        let b = Bed::new("ask-switch-cut");
        let [ann, ben, cat] = three(&b, true);
        b.area.write_intent("ben", &Intent::Update { record: Record { admin: false, generation: 2, ..ben.clone() }, sweep: vec![], entry: None }).unwrap();
        assert_eq!(may_be_switched_by(&b.area, by(&ben), &target(&cat), true), Err(NOT_ALLOWED.into()));
        assert_eq!(may_be_switched_by(&b.area, by(&ann), &target(&cat), true).map(|r| r.user_name), Ok("cat".into()));
        let images = Imgs(b.disk.clone());
        for step in 1..=3 {
            let before = b.area.read_record("cat").unwrap().unwrap();
            let hook = At { op: "update", step, check: None };
            let on = !before.app_data_changes;
            assert!(steps::update(&b.ctx(&images, &hook), "cat", |r| r.app_data_changes = on).is_err(), "{step}");
            steps::recover(&b.ctx(&images, &NoHook), "cat").unwrap();
            assert_eq!(b.area.read_record("cat"), Ok(Some(Record { app_data_changes: on, generation: before.generation + 1, ..before })), "{step}");
        }
    }

    /// The last copy of the pair is as the last administrator: it stays until
    /// somebody else has one.
    #[test]
    fn the_last_administrator_with_a_copy_stays_until_another_has_one() {
        let b = Bed::new("ask-last-copy");
        let [ann, ben, cat] = three(&b, true);
        let images = Imgs(b.disk.clone());
        let ctx = b.ctx(&images, &NoHook);
        let refused = |why| Err(Said::Refused(why));
        // Ann's own right and account, then both of Ben's by her.
        let may = |is_given| {
            let ben = b.area.read_record("ben").unwrap().unwrap();
            let said = |r: Res<()>| r.map_err(|e| not_begun("test", "x", &e));
            [said(may_be_set_by(&ctx, by(&ann), &target(&ann), false, is_given).map(drop)), said(may_be_removed(&ctx, ann.uid, "ann", 1, is_given)),
             said(may_be_set_by(&ctx, by(&ann), &target(&ben), false, is_given).map(drop)),
             said(may_be_removed_by(&ctx, by(&ann), &target(&ben), true, |_| "active", is_given).map(drop))]
        };
        for (what, copy, public, first, then) in [
            ("has one", ben.copy.clone(), ben.public.clone(), Ok(()), Ok(())),
            ("can get one", None, ben.public.clone(), Ok(()), refused("failed")),
            ("has to sign in", None, None, Err(Said::NeedsSignIn(ben.luks_uuid.clone())), Err(Said::NeedsSignIn(ben.luks_uuid.clone()))),
        ] {
            b.area.write_record(&Record { copy, public, ..ben.clone() }).unwrap();
            assert_eq!(may(false), [first.clone(), first, Ok(()), Ok(())], "{what}");
            assert_eq!(may(true), [then.clone(), then, Ok(()), Ok(())], "{what}");
        }
        // Ben's is the only one, and Ann has none to give: his right and account stay,
        // whatever she typed, until he used his password. His own hang on her sign-in.
        let ann_with = |copy, public| b.area.write_record(&Record { copy, public, ..ann.clone() }).unwrap();
        b.area.write_record(&ben).unwrap();
        for (public, his) in [(ann.public.clone(), Ok(())), (None, Err(Said::NeedsSignIn(ann.luks_uuid.clone())))] {
            ann_with(None, public);
            for is_given in [false, true] {
                assert_eq!(may(is_given), [Ok(()), Ok(()), refused("another_administrator"), refused("another_administrator")], "{is_given}");
            }
            assert_eq!(may_be_removed(&ctx, ben.uid, "ben", ben.generation, false).map_err(|e| not_begun("test", "x", &e)), his);
        }
        ann_with(ann.copy.clone(), ann.public.clone());
        // Where there is no pair, any administrator counts.
        std::fs::remove_file(b.dir.join("accounts/administrators")).unwrap();
        assert_eq!(may(true), [Ok(()), Ok(()), Ok(()), Ok(())]);

        // Nobody becomes one by who has a key that another may have too, and nothing else
        // waits for that.
        for (known, pair) in [("password", true), ("recovery", true), ("password?", true), ("recovery?", false)] {
            b.area.write_record(&Record { known: vec![known.into()], ..ann.clone() }).unwrap();
            if pair {
                b.area.write_pair(&ann.copy.as_ref().unwrap().pair, &b.key).unwrap();
            } else {
                std::fs::remove_file(b.dir.join("accounts/administrators")).unwrap();
            }
            let set = |of: &Record, on| may_be_set_by(&ctx, by(&ann), &target(of), on, false).map(drop).map_err(|e| not_begun("test", "x", &e));
            assert_eq!((set(&cat, true), set(&ben, true), set(&ben, false)), (refused("own_keys"), Ok(()), Ok(())), "{known}");
            assert_eq!(reset_waits_for(&b.area.read_record("ann").unwrap().unwrap(), None), Some("own_keys"));
            let add = |administrator| may_be_added_by(&ctx, by(&ann), "new", administrator).map_err(|e| not_begun("test", "x", &e));
            assert_eq!((add(true), add(false), may_be_added_by(&ctx, by(&ben), "new", true)), (refused("own_keys"), Ok(()), Ok(())), "{known}");
            assert_eq!(set_administrator(&ctx, by(&ann), "cat", &target(&cat), true, None, || panic!()), Said::Refused("own_keys"));
        }
        b.area.write_record(&ann).unwrap();

        // Who has not signed in since cannot become one.
        let set = |of: &Record, on| may_be_set_by(&ctx, by(&ann), &target(of), on, false).map(drop).map_err(|e| not_begun("test", "x", &e));
        assert_eq!((set(&cat, true), set(&ben, true)), (Ok(()), Ok(())));
        b.area.write_record(&Record { public: None, ..cat.clone() }).unwrap();
        assert_eq!((set(&cat, true), set(&cat, false)), (Err(Said::NeedsSignIn(cat.luks_uuid.clone())), Ok(())));
    }

    /// Two administrators at each other: both were let through at first, then one
    /// is done, and the other is judged by what that left.
    #[test]
    fn of_two_administrators_at_once_the_second_is_judged_by_what_the_first_left() {
        for (first, second, want) in [("ben", "ann", "not_allowed"), ("ann", "ann", "changed"), ("ann", "ben", "last_administrator")] {
            let b = Bed::new(&format!("ask-two-{first}-{second}"));
            let [ann, ben, _] = three(&b, true);
            let images = Imgs(b.disk.clone());
            let ctx = b.ctx(&images, &NoHook);
            let of = |name| if name == "ann" { &ann } else { &ben };
            for (who, whose) in [(&ann, of(first)), (&ben, of(second))] {
                assert!(may_be_set_by(&ctx, by(who), &target(whose), false, true).is_ok());
            }
            assert_eq!(set_administrator(&ctx, by(&ann), first, &target(of(first)), false, None, || {}), Said::Done(2));
            assert_eq!(set_administrator(&ctx, by(&ben), second, &target(of(second)), false, None, || panic!()), Said::Refused(want), "{first} {second}");
            // A removal is judged the same way.
            let removes = may_be_removed_by(&ctx, by(&ben), &target(&ann), true, |_| "active", true).map_err(|e| not_begun("test", "ann", &e));
            assert_eq!(removes.err(), Some(Said::Refused(if first == "ben" { "not_allowed" } else { "changed" })));
            assert_eq!(b.area.records().unwrap().iter().filter(|r| r.admin).count(), 1);
        }
    }

    /// Cut by an error after each step, and once finished as the service does it:
    /// up to the first the account is whole, then it is removed.
    #[test]
    fn a_removal_that_is_cut_says_whether_the_account_is_gone() {
        let b = Bed::new("ask-remove-cut");
        let [_, ben, _] = three(&b, false);
        let images = Imgs(b.disk.clone());
        let left = |mapping, image| steps::left(&b.area, "ben", mapping, image);
        // Nothing was touched, or their sign-out had begun, whether it ended or not.
        assert_eq!(removal_cut(&b.area, &ben, true, &left(Ok(None), Ok(true)), "x"), Said::Refused("failed"));
        assert_eq!(removal_cut(&b.area, &ben, false, &left(Ok(None), Ok(true)), "still in use"), Said::NotKnown);
        // Another account by now, or nobody can tell.
        assert_eq!(removal_cut(&b.area, &Record { generation: 9, ..ben.clone() }, true, &[], "x"), Said::NotKnown);
        for step in 1..=4 {
            if step > 1 {
                b.account("ben", "pw");
            }
            let before = b.area.read_record("ben").unwrap().unwrap();
            let hook = At { op: "wipe", step, check: None };
            let e = steps::wipe(&b.ctx(&images, &hook), "ben").unwrap_err();
            assert_eq!(removal_cut(&b.area, &before, true, &[], &e), Said::NotKnown, "{step}");
            steps::recover(&b.ctx(&images, &NoHook), "ben").unwrap();
            // Removed is said only where the kernel and the disk say so too.
            let no = || Err("no answer".to_string());
            for (mapping, image, want) in [(Ok(None), Ok(false), Said::Removed), (Ok(None), Ok(true), Said::NotKnown), (Ok(None), no().map(|()| false), Said::NotKnown),
                                           (Ok(Some("home-ben".into())), Ok(false), Said::NotKnown), (no().map(|()| None), Ok(false), Said::NotKnown)] {
                let left = left(mapping, image);
                assert_eq!(removal_cut(&b.area, &before, false, &left, &e), want, "{step} {left:?}");
            }
            assert_eq!(b.area.read_record("ben"), Ok(None), "{step}");
        }
        assert_eq!(left(Ok(None), Ok(false)), Vec::<String>::new());
        std::fs::write(b.dir.join("accounts/users/ben.json"), "{").unwrap();
        assert_eq!(left(Ok(None), Ok(false)).len(), 1, "a record that cannot be read is there");
    }

    /// An administrator whose right or account a change that was cut takes away is
    /// none for what is asked meanwhile, and one who is being given it is one.
    #[test]
    fn a_change_that_was_cut_counts_as_finished_for_who_is_an_administrator() {
        for (cut, was, is) in [("wipe", true, false), ("create", true, true), ("update", true, false), ("update", false, true)] {
            let b = Bed::new("ask-cut-right");
            let [ann, ben, _] = three(&b, was);
            let intent = match cut {
                "wipe" => Intent::Wipe { uuid: ben.luks_uuid.clone(), vk_check: ben.vk_check.clone() },
                "create" => Intent::Create { uid: ben.uid, published: true },
                _ => Intent::Update { record: Record { admin: is, copy: ann.copy.clone().filter(|_| is), generation: 2, ..ben.clone() }, sweep: vec![], entry: None },
            };
            b.area.write_intent("ben", &intent).unwrap();
            let images = Imgs(b.disk.clone());
            let ctx = b.ctx(&images, &NoHook);
            assert_eq!(is_administrator(&b.area, ben.uid, "ben"), Ok(is), "{intent:?}");
            assert_eq!(has_another_administrator(&b.area, "ann"), Ok(is), "{intent:?}");
            let last = if is { Ok(()) } else { Err(LAST.to_string()) };
            assert_eq!(may_be_removed(&ctx, ann.uid, "ann", 1, true), last, "{intent:?}");
            assert_eq!(may_be_set_by(&ctx, by(&ann), &target(&ann), false, true).map(drop), last, "{intent:?}");
            // The one who is judged is counted by no other name.
            assert_eq!(has_another_administrator(&b.area, "ben"), Ok(true));
            // What cannot be read counts for nobody, and is no answer about its own.
            std::fs::write(b.dir.join("accounts/intents/ben.json"), "{").unwrap();
            assert!(is_administrator(&b.area, ben.uid, "ben").is_err());
            assert_eq!(has_another_administrator(&b.area, "ann"), Ok(false));
        }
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
        for done in [Said::Done(8), Said::Removed, Said::Confirmed("x".into(), 2)] {
            assert_eq!(done.logged(), json!({"ok": true}));
        }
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

    /// The same for a new password, which more has to be written for. A fault that
    /// lasts leaves the account to the next look, and what was said holds then.
    #[test]
    fn what_a_password_change_says_is_so_whatever_failed() {
        for passing in [true, false] {
            let (mut ends, mut n) = (Vec::new(), 0);
            loop {
                n += 1;
                let b = Bed::new(&format!("ask-password-fault-{passing}-{n}"));
                b.account("ann", "old");
                let images = Imgs(b.disk.clone());
                let ctx = b.ctx(&images, &NoHook);
                let uid = b.area.read_record("ann").unwrap().unwrap().uid;
                crash::ST.set(crash::State { armed: true, passing, kill_at: Some(n), ..Default::default() });
                let (said, proven) = password_set(&ctx, uid, "ann", 1, "old", "new");
                assert!(proven);
                let reached = crash::ST.take().count >= n;
                steps::recover(&ctx, "ann").unwrap();
                let revision = b.area.read_record("ann").unwrap().unwrap().generation;
                let now = (revision, steps::check(&ctx, "ann", b"old").is_ok(), steps::check(&ctx, "ann", b"new").is_ok());
                assert!([(1, true, false), (2, false, true)].contains(&now), "{now:?} at point {n}");
                match said {
                    Said::Done(2) => assert_eq!(revision, 2, "point {n}"),
                    Said::Refused("failed") => assert_eq!(revision, 1, "point {n}"),
                    Said::NotKnown => {}
                    ref other => panic!("{other:?} at point {n}"),
                }
                if !reached {
                    assert_eq!(said, Said::Done(2));
                    break;
                }
                ends.push(said);
            }
            assert!(ends.contains(&Said::Refused("failed")) && ends.contains(&Said::Done(2)) || !passing, "{ends:?}");
            assert_eq!(ends.contains(&Said::NotKnown), !passing, "{ends:?}");
        }
    }

    /// What the service sends to a caller that has sent `bytes`.
    fn told(account: Option<&str>, bytes: &[u8]) -> Vec<u8> {
        told_once(account, bytes, |name| name == "ann")
    }

    fn told_once(account: Option<&str>, bytes: &[u8], has_file: impl Fn(&str) -> bool) -> Vec<u8> {
        let (mut near, mut far) = UnixStream::pair().unwrap();
        far.write_all(bytes).unwrap();
        serve_one(&mut near, account, |_| Ok(false), has_file, |_, name, asked| {
            assert!(name == "ann" && matches!(asked, Asked::Change(Change { revision: 7, .. })));
            Next::Said(Said::Done(8))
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
        // The caller has no file, whatever was changed or not.
        assert_eq!(told_once(Some("ann"), &call(80), |name| name != "ann"), framed(Said::NotKnown));
        // Refused with nothing read: nothing was sent, and it is not waited for.
        let t = Instant::now();
        assert_eq!(told(None, b""), framed(Said::Refused("not_allowed")));
        assert!(t.elapsed() < TIME / 2);
    }
}
