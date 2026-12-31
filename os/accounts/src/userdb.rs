//! systemd's user database interface (io.systemd.UserDatabase over Varlink),
//! served from the records: how the rest of the OS (nss-systemd, so getent,
//! id, ls, logind, polkit) learns about our users without /etc/passwd
//! (spec 26 section 9). <https://systemd.io/USER_GROUP_API/>
//!
//! Varlink: one JSON object per message, each followed by a NUL byte. A call
//! with "more" gets every match, each reply but the last marked "continues".
//! The answers come from an in-memory copy of the records, so a lookup never
//! waits for an account operation.
//!
//! A person's language goes to their sessions this way too (task T1776):
//! pam_systemd, which is in the PAM stack of every sign-in and of the user's
//! service manager, sets LANG to the record's `preferredLanguage`, and what the
//! record has as `environment` (their other languages and their formats, T172).

use crate::record::{valid_language, Record};
use serde_json::{json, Map, Value};
use std::collections::HashSet;
use std::io::{BufRead, BufReader, Read, Write};
use std::os::fd::AsFd;
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
use std::os::unix::net::{UnixListener, UnixStream};
use std::sync::{Arc, RwLock};

pub const SERVICE: &str = "com.rougeos.Accounts";
pub const DIR: &str = "/run/systemd/userdb";
const ADMIN_GROUP: &str = "wheel";

/// What the computer itself was set to (os/docs/computer-answers.md).
const COMPUTER: &str = "/run/rouge-computer/answered.json";
/// The longest list that is read; it has some 200 bytes.
const COMPUTER_MAX: u64 = 4096;

pub type Snapshot = Arc<RwLock<Vec<Record>>>;

// Limits (security review finding 3). The socket is open to every local
// user, so one user must not be able to take what the others need:
// - connections: 16 per UID (64 for root, which logind, the sign-in screen and
//   system services share), 256 in all. A lookup by nss-systemd holds one
//   connection for one call; 16 at once is far above what one user's
//   programs do, and 256 connections cost at most 512 descriptors (the unit
//   allows 4096). A connection over a limit is closed at once.
// - a request: at most 64 KiB (a real one is a few hundred bytes), and it
//   must arrive within 30 s; otherwise the connection is closed.
// - an answer: written within 10 s, or the connection is closed.
const PER_UID_MAX: usize = 16;
const ROOT_MAX: usize = 64;
const TOTAL_MAX: usize = 256;
const REQUEST_MAX: usize = 64 << 10;
const REQUEST_TIME: std::time::Duration = std::time::Duration::from_secs(30);
const WRITE_TIME: std::time::Duration = std::time::Duration::from_secs(10);

fn cap(uid: u32) -> usize {
    if uid == 0 { ROOT_MAX } else { PER_UID_MAX }
}

/// Connections held, per UID.
type Held = Arc<std::sync::Mutex<std::collections::HashMap<u32, usize>>>;

/// One connection counted against its UID, released when dropped.
struct Slot {
    held: Held,
    uid: u32,
}

impl Slot {
    fn take(held: &Held, uid: u32) -> Option<Slot> {
        let mut m = held.lock().unwrap_or_else(|e| e.into_inner());
        // Root has its own cap and is not counted against the others': users
        // holding every other connection never lock out logind or a
        // sign-in (security re-review finding 6).
        let others: usize = m.iter().filter(|(u, _)| **u != 0).map(|(_, n)| n).sum();
        let mine = m.get(&uid).copied().unwrap_or(0);
        if (uid != 0 && others >= TOTAL_MAX) || mine >= cap(uid) {
            return None;
        }
        m.insert(uid, mine + 1);
        Some(Slot { held: held.clone(), uid })
    }
}

impl Drop for Slot {
    fn drop(&mut self) {
        let mut m = self.held.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(n) = m.get_mut(&self.uid) {
            *n -= 1;
            if *n == 0 {
                m.remove(&self.uid);
            }
        }
    }
}

/// One request: the bytes up to its NUL, if it arrives whole, within the
/// size limit and before `deadline`.
fn read_request(r: &mut BufReader<UnixStream>, deadline: std::time::Instant) -> Option<Vec<u8>> {
    let mut buf = Vec::new();
    loop {
        let left = deadline.checked_duration_since(std::time::Instant::now()).filter(|d| !d.is_zero())?;
        r.get_ref().set_read_timeout(Some(left)).ok()?;
        let avail = r.fill_buf().ok()?;
        if avail.is_empty() {
            return None;
        }
        if let Some(i) = avail.iter().position(|b| *b == 0) {
            buf.extend_from_slice(&avail[..i]);
            r.consume(i + 1);
            return (buf.len() <= REQUEST_MAX).then_some(buf);
        }
        let n = avail.len();
        buf.extend_from_slice(avail);
        r.consume(n);
        if buf.len() > REQUEST_MAX {
            return None;
        }
    }
}

/// A language that systemd takes too: one that it does not would cost the whole
/// record, and the user with it. It has a byte less than `record::LOCALE_MAX`.
fn language(s: &str) -> Option<&str> {
    (valid_language(s) && s.len() < 128).then_some(s)
}

/// The computer's language, by its list of answers. None: not chosen, or not
/// known.
fn computers_language(list: &str) -> Option<String> {
    let f = std::fs::OpenOptions::new().read(true).custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK).open(list).ok()?;
    if !f.metadata().ok()?.is_file() {
        return None;
    }
    let mut text = Vec::new();
    f.take(COMPUTER_MAX + 1).read_to_end(&mut text).ok()?;
    if text.len() as u64 > COMPUTER_MAX {
        return None;
    }
    let v: Value = serde_json::from_slice(&text).ok()?;
    language(v["kept"]["language"].as_str()?).map(String::from)
}

/// The image's locales: a folder each, and nothing but them.
const LOCALES: &str = "/usr/lib/locale";
/// Read once, for the image does not change under the service. None: could not
/// be read. libc is never asked: it keeps each name that it does not find for
/// as long as the program runs, and a person can make up any number of them.
static IMAGES: std::sync::OnceLock<Option<HashSet<String>>> = std::sync::OnceLock::new();

fn images() -> Option<&'static HashSet<String>> {
    IMAGES
        .get_or_init(|| {
            locales(std::path::Path::new(LOCALES))
                .map_err(|e| rouge_peer::log!("{LOCALES}: {e}: every language counts as one that the image has"))
                .ok()
        })
        .as_ref()
}

/// Whether the image has it; yes where that is not known.
fn has_locale(images: Option<&HashSet<String>>, name: &str) -> bool {
    images.is_none_or(|all| all.contains(&locale_key(name)))
}

/// A locale's name as libc compares it: of the character set, after the dot,
/// only the letters and digits count, in small letters (UTF-8 is utf8).
fn locale_key(name: &str) -> String {
    let (name, modifier) = name.find('@').map_or((name, ""), |i| name.split_at(i));
    let (place, set) = name.split_once('.').unwrap_or((name, ""));
    let set: String = set.chars().filter(char::is_ascii_alphanumeric).map(|c| c.to_ascii_lowercase()).collect();
    if set.is_empty() { format!("{place}{modifier}") } else { format!("{place}.{set}{modifier}") }
}

/// The keys of the locales in `dir`. A folder may leave its character set out of
/// its name: hi_IN is the one of hi_IN.UTF-8 too.
fn locales(dir: &std::path::Path) -> std::io::Result<HashSet<String>> {
    let mut all = HashSet::new();
    for folder in std::fs::read_dir(dir)? {
        let folder = folder?;
        let (name, letters) = (folder.file_name(), folder.path().join("LC_CTYPE"));
        let Some(name) = name.to_str().filter(|_| letters.is_file()) else { continue };
        all.insert(locale_key(name));
        if !name.contains('.') {
            let (place, modifier) = name.find('@').map_or((name, ""), |i| name.split_at(i));
            all.insert(locale_key(&format!("{place}.{}{modifier}", character_set(&letters)?)));
        }
    }
    if all.is_empty() {
        return Err(std::io::Error::other("no locale is there"));
    }
    // libc has these in itself.
    all.extend(["C", "POSIX", "C.utf8"].map(String::from));
    Ok(all)
}

/// The character set that a locale's LC_CTYPE names, in libc's own form of the
/// file: a mark, the number of its items, where each begins, and the items. This
/// one is a text that ends with a NUL.
fn character_set(letters: &std::path::Path) -> std::io::Result<String> {
    use std::os::unix::fs::FileExt;
    const ITEM: u64 = libc::CODESET as u64;
    let f = std::fs::File::open(letters)?;
    let number = |at: u64| {
        let mut n = [0; 4];
        f.read_exact_at(&mut n, at).map(|()| u32::from_ne_bytes(n) as u64)
    };
    let bad = || std::io::Error::other(format!("{}: no character set", letters.display()));
    if number(4)? <= ITEM {
        return Err(bad());
    }
    let mut text = [0; 64];
    let read = f.read_at(&mut text, number(8 + 4 * ITEM)?)?;
    let end = text[..read].iter().position(|b| *b == 0).filter(|end| *end > 0).ok_or_else(bad)?;
    String::from_utf8(text[..end].to_vec()).map_err(|_| bad())
}

/// What the person's formats are for (task T172). Not the words, nor the order
/// of letters.
const FORMATS: [&str; 8] =
    ["LC_NUMERIC", "LC_TIME", "LC_MONETARY", "LC_MEASUREMENT", "LC_PAPER", "LC_ADDRESS", "LC_TELEPHONE", "LC_NAME"];

/// The first language of the person's sessions, and the variables for the others
/// and for the formats. What the image lacks (`has`) is left out: one LC_ that
/// it lacks turns a whole program to English. With none of the person's own there
/// is the computer's (`computers`), and without that one none.
fn session<'a>(r: &'a Record, computers: impl FnOnce() -> Option<&'a str>, has: impl Fn(&str) -> bool) -> (Option<&'a str>, Vec<String>) {
    let there = |l: &&str| language(l).is_some() && has(l);
    let mut all: Vec<&str> = Vec::new();
    for l in r.language.iter().chain(&r.more_languages).map(String::as_str).filter(there) {
        if !all.iter().any(|a| locale_key(a) == locale_key(l)) {
            all.push(l);
        }
    }
    if all.is_empty() {
        all.extend(computers().filter(there));
    }
    // Programs are written in English and say of no translation to it, so with
    // one after it LANGUAGE would give that one.
    let is_english = |l: &&str| matches!(l.split(['_', '.', '@']).next(), Some("en" | "C" | "POSIX"));
    let words = all.iter().position(is_english).map_or(all.len(), |i| i + 1);
    let mut set = Vec::new();
    if words > 1 {
        set.push(format!("LANGUAGE={}", all[..words].join(":")));
    }
    // For the shapes of Chinese, Japanese and Korean.
    if words < all.len() {
        set.push(format!("PANGO_LANGUAGE={}", all.join(":")));
    }
    if let Some(l) = r.formats.as_deref().filter(there) {
        set.extend(FORMATS.map(|k| format!("{k}={l}")));
    }
    (all.first().copied(), set)
}

/// `language`: of the person's sessions. With none they have the image's.
fn user_record(r: &Record, language: Option<&str>, environment: &[String]) -> Value {
    let mut v = json!({"userName": r.user_name, "uid": r.uid, "gid": r.gid, "realName": r.real_name,
                       "homeDirectory": format!("/home/{}", r.user_name), "shell": "/bin/bash",
                       "disposition": "regular", "service": SERVICE});
    if r.admin {
        v["memberOf"] = json!([ADMIN_GROUP]);
    }
    // Never `additionalLanguages`: LANGUAGE would have what comes after English.
    if let Some(l) = language {
        v["preferredLanguage"] = json!(l);
    }
    if !environment.is_empty() {
        v["environment"] = json!(environment);
    }
    v
}

pub fn group_record(r: &Record) -> Value {
    json!({"groupName": r.user_name, "gid": r.gid, "disposition": "regular", "service": SERVICE})
}

fn err(name: &str) -> Value {
    json!({"error": name, "parameters": {}})
}

/// The replies to one call (each a full message), or an error.
pub fn answer(call: &Value, records: &[Record]) -> Vec<Value> {
    answer_with(call, records, || computers_language(COMPUTER), |l| has_locale(images(), l))
}

/// `computers`: the language where the image has none of the account's (D421),
/// asked only for such a one, and once. `has`: whether the image has a locale.
fn answer_with(call: &Value, records: &[Record], computers: impl FnOnce() -> Option<String>, has: impl Fn(&str) -> bool) -> Vec<Value> {
    // Never serve a record that names a system account or an ID outside the
    // accounts' range, however it got here (security re-review finding 1).
    let records: Vec<&Record> =
        records.iter().filter(|r| crate::record::check_identity(&r.user_name, r.uid, r.gid).is_ok()).collect();
    let method = call.get("method").and_then(Value::as_str).unwrap_or("");
    let empty = Map::new();
    let p = call.get("parameters").and_then(Value::as_object).unwrap_or(&empty);
    let more = call.get("more").and_then(Value::as_bool).unwrap_or(false);
    if let Some(s) = p.get("service").and_then(Value::as_str) {
        if s != SERVICE {
            return vec![err("io.systemd.UserDatabase.BadService")];
        }
    }
    let s = |k: &str| p.get(k).and_then(Value::as_str);
    let n = |k: &str| p.get(k).and_then(Value::as_u64);
    let computers = std::cell::LazyCell::new(computers);
    let items: Vec<Value> = match method {
        "io.systemd.UserDatabase.GetUserRecord" => records
            .iter()
            .filter(|r| s("userName").map(|x| x == r.user_name).unwrap_or(true))
            .filter(|r| n("uid").map(|x| x == r.uid as u64).unwrap_or(true))
            .map(|r| {
                let (language, environment) = session(r, || computers.as_deref(), &has);
                json!({"record": user_record(r, language, &environment), "incomplete": false})
            })
            .collect(),
        "io.systemd.UserDatabase.GetGroupRecord" => records
            .iter()
            .filter(|r| s("groupName").map(|x| x == r.user_name).unwrap_or(true))
            .filter(|r| n("gid").map(|x| x == r.gid as u64).unwrap_or(true))
            .map(|r| json!({"record": group_record(r), "incomplete": false}))
            .collect(),
        "io.systemd.UserDatabase.GetMemberships" => records
            .iter()
            .filter(|r| r.admin)
            .filter(|r| s("userName").map(|x| x == r.user_name).unwrap_or(true))
            .filter(|_| s("groupName").map(|x| x == ADMIN_GROUP).unwrap_or(true))
            .map(|r| json!({"userName": r.user_name, "groupName": ADMIN_GROUP}))
            .collect(),
        "org.varlink.service.GetInfo" => {
            return vec![json!({"parameters": {"vendor": "Rouge", "product": "rouge-accounts", "version": "1",
                                              "url": "", "interfaces": ["io.systemd.UserDatabase"]}})];
        }
        _ => return vec![err("org.varlink.service.MethodNotFound")],
    };
    if items.is_empty() {
        return vec![err("io.systemd.UserDatabase.NoRecordFound")];
    }
    if !more {
        return vec![json!({"parameters": items[0]})];
    }
    let last = items.len() - 1;
    items
        .into_iter()
        .enumerate()
        .map(|(i, it)| if i < last { json!({"parameters": it, "continues": true}) } else { json!({"parameters": it}) })
        .collect()
}

fn serve_conn(stream: UnixStream, snap: Snapshot) {
    let mut w = match stream.try_clone() {
        Ok(s) => s,
        Err(_) => return,
    };
    let _ = w.set_write_timeout(Some(WRITE_TIME));
    let mut r = BufReader::new(stream);
    loop {
        let Some(buf) = read_request(&mut r, std::time::Instant::now() + REQUEST_TIME) else { return };
        let call: Value = match serde_json::from_slice(&buf) {
            Ok(v) => v,
            Err(_) => return,
        };
        let oneway = call.get("oneway").and_then(Value::as_bool).unwrap_or(false);
        // Copied, so that nothing waits for this answer, which may read a file.
        let recs = snap.read().unwrap_or_else(|e| e.into_inner()).clone();
        let replies = answer(&call, &recs);
        if oneway {
            continue;
        }
        for m in replies {
            let mut b = m.to_string().into_bytes();
            b.push(0);
            if w.write_all(&b).is_err() {
                return;
            }
        }
    }
}

/// Listen on /run/systemd/userdb/com.rougeos.Accounts, in a thread of its own.
pub fn start(snap: Snapshot) -> Result<(), String> {
    images();
    std::fs::create_dir_all(DIR).map_err(|e| format!("mkdir {DIR}: {e}"))?;
    start_at(&format!("{DIR}/{SERVICE}"), snap)
}

fn start_at(path: &str, snap: Snapshot) -> Result<(), String> {
    let _ = std::fs::remove_file(path);
    let l = UnixListener::bind(path).map_err(|e| format!("bind {path}: {e}"))?;
    // Every user's lookups come here; the records hold nothing secret.
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o666)).map_err(|e| e.to_string())?;
    let held: Held = Arc::default();
    std::thread::Builder::new()
        .name("userdb".into())
        .spawn(move || {
            for s in l.incoming() {
                let s = match s {
                    Ok(s) => s,
                    // Out of descriptors or memory: wait instead of spinning.
                    Err(_) => {
                        std::thread::sleep(std::time::Duration::from_millis(100));
                        continue;
                    }
                };
                // Every user is answered, so the user ID only counts the
                // connection; the whole caller check would refuse some who
                // look up users (os/docs/service.md, "Who is calling").
                // Over a limit: closed at once (dropped).
                let Some(slot) = rouge_peer::peer_uid(s.as_fd()).and_then(|u| Slot::take(&held, u.number())) else { continue };
                let snap = snap.clone();
                // A thread that cannot be made costs this connection only;
                // the listener goes on.
                // A small stack: the caps above bound the threads, this bounds their memory.
                let _ = std::thread::Builder::new().stack_size(256 << 10).spawn(move || {
                    let _slot = slot;
                    serve_conn(s, snap)
                });
            }
        })
        .map_err(|e| format!("userdb thread: {e}"))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::record::sample;

    #[test]
    fn lookups() {
        let mut a = sample("u1");
        a.uid = 1000;
        let mut b = sample("u2");
        b.uid = 1001;
        b.gid = 1001;
        b.admin = false;
        let recs = vec![a, b];
        let by_name = answer(&json!({"method": "io.systemd.UserDatabase.GetUserRecord",
                                     "parameters": {"userName": "u2", "service": SERVICE}}), &recs);
        assert_eq!(by_name.len(), 1);
        assert_eq!(by_name[0]["parameters"]["record"]["uid"], 1001);
        assert!(by_name[0]["parameters"]["record"].get("memberOf").is_none());
        let all = answer(&json!({"method": "io.systemd.UserDatabase.GetUserRecord", "parameters": {}, "more": true}), &recs);
        assert_eq!(all.len(), 2);
        assert_eq!(all[0]["continues"], true);
        assert!(all[1].get("continues").is_none());
        let none = answer(&json!({"method": "io.systemd.UserDatabase.GetUserRecord", "parameters": {"uid": 5}}), &recs);
        assert_eq!(none[0]["error"], "io.systemd.UserDatabase.NoRecordFound");
        let bad = answer(&json!({"method": "io.systemd.UserDatabase.GetUserRecord", "parameters": {"service": "x"}}), &recs);
        assert_eq!(bad[0]["error"], "io.systemd.UserDatabase.BadService");
        let m = answer(&json!({"method": "io.systemd.UserDatabase.GetMemberships", "parameters": {"userName": "u1"}, "more": true}), &recs);
        assert_eq!(m.len(), 1);
        assert_eq!(m[0]["parameters"]["groupName"], "wheel");
        let g = answer(&json!({"method": "io.systemd.UserDatabase.GetGroupRecord", "parameters": {"gid": 1001}}), &recs);
        assert_eq!(g[0]["parameters"]["record"]["groupName"], "u2");
    }

    // Task T1776: the person's own, else the computer's, else nothing.
    #[test]
    fn a_record_says_the_language_of_the_sessions() {
        let d = crate::store::temp_dir("udb-language");
        let list = d.join("answered.json").to_string_lossy().into_owned();
        let asked = std::cell::Cell::new(0);
        let says = |own: Option<&str>| {
            let r = Record { language: own.map(String::from), ..sample("u1") };
            asked.set(0);
            let computers = || {
                asked.set(asked.get() + 1);
                computers_language(&list)
            };
            let a = answer_with(&json!({"method": "io.systemd.UserDatabase.GetUserRecord", "parameters": {"userName": "u1"}}), &[r], computers, |l| l != "sv_SE.UTF-8");
            let v = a[0]["parameters"]["record"].clone();
            assert!(v["userName"] == "u1" && v.get("additionalLanguages").is_none() && v.get("environment").is_none(), "{v}");
            v.get("preferredLanguage").map(|l| l.as_str().unwrap().to_string())
        };
        let has = |s: &str| Some(s.to_string());
        assert_eq!((says(None), says(Some("fr_CH.UTF-8"))), (None, has("fr_CH.UTF-8")));
        std::fs::write(&list, r#"{"answered": ["language"], "kept": {"language": "de_DE.UTF-8"}, "looked": 5}"#).unwrap();
        assert_eq!((says(None), asked.get()), (has("de_DE.UTF-8"), 1));
        // The computer's is not looked at for a person with their own.
        assert_eq!((says(Some("fr_CH.UTF-8")), asked.get()), (has("fr_CH.UTF-8"), 0));
        // The image lacks the person's own: the computer's, also with neither
        // further languages nor formats.
        assert_eq!((says(Some("sv_SE.UTF-8")), asked.get()), (has("de_DE.UTF-8"), 1));
        // One that systemd would refuse, with the whole record.
        let long = "a".repeat(128);
        assert!(valid_language(&long));
        for bad in [long.as_str(), "fr CH", "fr\nLANGUAGE=de", "../x", ""] {
            assert_eq!(says(Some(bad)), has("de_DE.UTF-8"), "{bad:?}");
        }
        assert_eq!(says(Some(&long[1..])), has(&long[1..]));
        for list_has in [r#"{"answered": [], "kept": {}, "looked": 5}"#, r#"{"kept": {"language": "de DE"}}"#, r#"{"kept": 7}"#, "{", ""] {
            std::fs::write(&list, list_has).unwrap();
            assert_eq!((says(None), says(Some("fr_CH.UTF-8"))), (None, has("fr_CH.UTF-8")), "{list_has}");
        }
        // As long as it may be, a byte longer, and what is no file.
        let whole = r#"{"kept": {"language": "de_DE.UTF-8"}}"#;
        for (length, said) in [(4096, has("de_DE.UTF-8")), (4097, None)] {
            std::fs::write(&list, format!("{whole:length$}")).unwrap();
            assert_eq!(says(None), said, "{length}");
        }
        std::fs::remove_file(&list).unwrap();
        std::fs::write(d.join("other"), whole).unwrap();
        std::os::unix::fs::symlink(d.join("other"), &list).unwrap();
        assert_eq!(says(None), None);
        std::fs::remove_file(&list).unwrap();
        std::fs::create_dir(&list).unwrap();
        assert_eq!(says(None), None);
        std::fs::remove_dir_all(d).unwrap();
    }

    // Task T172. The image of this test lacks sv and is_IS.
    #[test]
    fn a_record_says_the_other_languages_and_the_formats() {
        let formats = |l: &str| FORMATS.map(|k| format!("{k}={l}")).to_vec();
        for (own, more, dates, lang, set) in [
            (Some("fr"), vec!["de"], None, Some("fr"), vec!["LANGUAGE=fr:de".to_string()]),
            (Some("fr"), vec!["en_GB.UTF-8", "de"], None, Some("fr"), vec!["LANGUAGE=fr:en_GB.UTF-8".into(), "PANGO_LANGUAGE=fr:en_GB.UTF-8:de".into()]),
            (Some("en_US.UTF-8"), vec!["ko"], None, Some("en_US.UTF-8"), vec!["PANGO_LANGUAGE=en_US.UTF-8:ko".into()]),
            (Some("fr"), vec!["en"], None, Some("fr"), vec!["LANGUAGE=fr:en".into()]),
            (Some("en"), vec![], Some("de_CH.UTF-8"), Some("en"), formats("de_CH.UTF-8")),
            (Some("de"), vec!["fr"], Some("fr"), Some("de"), [vec!["LANGUAGE=de:fr".into()], formats("fr")].concat()),
            // Formats alone, in the computer's language.
            (None, vec![], Some("fr"), Some("it"), formats("fr")),
            // Not there: left out, and the next one is the first.
            (Some("sv"), vec!["de", "fr"], Some("is_IS"), Some("de"), vec!["LANGUAGE=de:fr".into()]),
            (Some("de"), vec!["sv"], None, Some("de"), vec![]),
            // None is there: the computer's.
            (Some("sv"), vec!["sv"], None, Some("it"), vec![]),
            (Some("sv"), vec![], Some("fr"), Some("it"), formats("fr")),
            // What no call can make.
            (Some("fr"), vec!["de:x", "a\nB=1"], Some("a b"), Some("fr"), vec![]),
        ] {
            let r = Record { language: own.map(String::from), more_languages: more.iter().map(|l| l.to_string()).collect(),
                             formats: dates.map(String::from), ..sample("u1") };
            let call = json!({"method": "io.systemd.UserDatabase.GetUserRecord", "parameters": {"userName": "u1"}});
            let a = answer_with(&call, &[r], || Some("it".into()), |l| !matches!(l, "sv" | "is_IS"));
            let v = &a[0]["parameters"]["record"];
            let said: Vec<String> = v.get("environment").map_or(vec![], |e| serde_json::from_value(e.clone()).unwrap());
            assert_eq!((v["preferredLanguage"].as_str(), said), (lang, set), "{own:?} {more:?} {dates:?}");
        }
    }

    #[test]
    fn a_language_twice_counts_once_however_it_is_written() {
        for (own, more, set) in [("fr", vec!["fr"], vec![]), ("fr", vec!["de", "fr", "de"], vec!["LANGUAGE=fr:de"]),
                                 ("fr_CH.UTF-8", vec!["fr_CH.utf8", "de"], vec!["LANGUAGE=fr_CH.UTF-8:de"])] {
            let r = Record { language: Some(own.into()), more_languages: more.iter().map(|l| l.to_string()).collect(), ..sample("u1") };
            let call = json!({"method": "io.systemd.UserDatabase.GetUserRecord", "parameters": {"userName": "u1"}});
            let a = answer_with(&call, &[r], || None, |_| true);
            let said = a[0]["parameters"]["record"].get("environment").cloned().unwrap_or(json!([]));
            assert_eq!(said, json!(set), "{own} {more:?}");
        }
    }

    /// A locale's LC_CTYPE as far as it is read.
    fn letters(set: &str) -> Vec<u8> {
        let items = libc::CODESET as u32 + 1;
        let mut all: Vec<u8> = [0x20090720, items].into_iter().chain((0..items).map(|_| 8 + 4 * items)).flat_map(u32::to_ne_bytes).collect();
        all.extend_from_slice(set.as_bytes());
        all.push(0);
        all
    }

    #[test]
    fn the_images_locales_are_compared_as_libc_does() {
        let d = crate::store::temp_dir("udb-locales");
        for (name, set) in [("fr_CH.utf8", "UTF-8"), ("de_CH.UTF-8", "UTF-8"), ("hi_IN", "UTF-8"), ("ca_ES@valencia", "UTF-8"), ("sv_SE", "ISO-8859-1")] {
            std::fs::create_dir(d.join(name)).unwrap();
            std::fs::write(d.join(name).join("LC_CTYPE"), letters(set)).unwrap();
        }
        std::fs::create_dir(d.join("xx_XX.utf8")).unwrap();
        let all = locales(&d).unwrap();
        for (name, there) in [("fr_CH.UTF-8", true), ("fr_CH.utf8", true), ("fr_CH", false), ("de_CH.utf-8", true), ("hi_IN", true),
                              ("hi_IN.UTF-8", true), ("ca_ES.UTF-8@valencia", true), ("ca_ES@valencia", true), ("ca_ES.UTF-8", false),
                              ("sv_SE", true), ("sv_SE.ISO-8859-1", true), ("sv_SE.UTF-8", false), ("FR_ch.UTF-8", false),
                              ("xx_XX.UTF-8", false), ("C", true), ("C.UTF-8", true), ("POSIX", true), ("", false)] {
            assert_eq!(has_locale(Some(&all), name), there, "{name}");
        }
        // Not known: each counts as there.
        assert!(has_locale(None, "xx_XX.UTF-8"));
        for broken in [&b""[..], &letters("")[..], &letters("UTF-8")[..40]] {
            std::fs::write(d.join("hi_IN/LC_CTYPE"), broken).unwrap();
            assert!(locales(&d).is_err(), "{broken:?}");
        }
        assert!(locales(&d.join("none")).is_err() && locales(&d.join("xx_XX.utf8")).is_err());
        std::fs::remove_dir_all(d).unwrap();
    }

    // The form of the file is libc's: what is read is what libc says of each
    // locale of the machine under the test.
    #[test]
    fn a_character_set_is_the_one_libc_says() {
        for f in std::fs::read_dir(LOCALES).into_iter().flatten() {
            let f = f.unwrap();
            let letters = f.path().join("LC_CTYPE");
            if !letters.is_file() {
                continue;
            }
            let name = std::ffi::CString::new(f.file_name().into_encoded_bytes()).unwrap();
            // SAFETY: a text that lives through the call; what it gives is
            // checked, read and then freed once.
            let said = unsafe {
                let l = libc::newlocale(libc::LC_CTYPE_MASK, name.as_ptr(), std::ptr::null_mut());
                assert!(!l.is_null(), "{name:?}");
                let said = std::ffi::CStr::from_ptr(libc::nl_langinfo_l(libc::CODESET, l)).to_str().unwrap().to_string();
                libc::freelocale(l);
                said
            };
            assert_eq!(character_set(&letters).unwrap(), said, "{name:?}");
        }
    }

    // Neither the person's nor the computer's is there: none, which gives the
    // image's own.
    #[test]
    fn a_language_that_is_not_there_is_not_said() {
        for own in [None, Some("sv")] {
            let r = Record { language: own.map(String::from), ..sample("u1") };
            let call = json!({"method": "io.systemd.UserDatabase.GetUserRecord", "parameters": {"userName": "u1"}});
            let a = answer_with(&call, &[r], || Some("is_IS".into()), |_| false);
            assert_eq!(a[0]["parameters"]["record"].get("preferredLanguage"), None, "{own:?}");
        }
    }

    // libc keeps every name that newlocale was asked for and did not find, for
    // as long as the program runs, and a person can make up any number.
    #[test]
    fn the_service_never_asks_libc_for_a_locale() {
        for f in std::fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/src")).unwrap() {
            let f = f.unwrap().path();
            // A module's folder: its tests (space/).
            if f.is_dir() {
                continue;
            }
            let text = std::fs::read_to_string(&f).unwrap();
            let service = text.split("#[cfg(test)]").next().unwrap();
            assert!(!service.contains("newlocale(") && !service.contains("setlocale("), "{}", f.display());
        }
    }

    fn server(tag: &str) -> (std::path::PathBuf, String) {
        let d = crate::store::temp_dir(tag);
        let path = d.join("sock").to_string_lossy().into_owned();
        start_at(&path, Arc::new(RwLock::new(vec![sample("u1")]))).unwrap();
        (d, path)
    }

    fn lookup(path: &str) -> Option<Value> {
        use std::io::Read;
        let mut c = UnixStream::connect(path).ok()?;
        c.set_read_timeout(Some(std::time::Duration::from_secs(3))).ok()?;
        let mut q = json!({"method": "io.systemd.UserDatabase.GetUserRecord", "parameters": {"userName": "u1"}}).to_string().into_bytes();
        q.push(0);
        c.write_all(&q).ok()?;
        let mut b = Vec::new();
        let mut one = [0u8; 1];
        while c.read(&mut one).ok()? == 1 && one[0] != 0 {
            b.push(one[0]);
        }
        serde_json::from_slice(&b).ok()
    }

    /// Whether the server closes `c` within `secs` (a read gives end of file).
    fn closed_within(c: &mut UnixStream, secs: u64) -> bool {
        use std::io::Read;
        c.set_read_timeout(Some(std::time::Duration::from_secs(secs))).unwrap();
        let mut b = [0u8; 64];
        matches!(c.read(&mut b), Ok(0)) || matches!(c.read(&mut b), Err(e) if e.kind() == std::io::ErrorKind::ConnectionReset)
    }

    // Task T309: every user is answered, whatever kind; the caller check proper would refuse
    // `nobody` and whoever runs in a control group it does not know.
    #[test]
    #[ignore = "needs root (accounts-root.yml)"]
    fn every_kind_of_user_is_answered() {
        let (d, path) = server("userdb-kinds");
        std::fs::set_permissions(&d, std::fs::Permissions::from_mode(0o755)).unwrap();
        // Root, a person, a system service's user, `nobody`.
        for uid in [0, 1000, 850, 65534] {
            let found = crate::util::as_user(uid, || lookup(&path));
            assert_eq!(found.map(|v| v["parameters"]["record"]["userName"].clone()), Some(json!("u1")), "{uid}");
        }
        // Counted by that user ID: a person's seventeenth is closed, another
        // person and root are not. A user who has not asked yet: the place of
        // a lookup above may still be held for a moment after its answer.
        let held: Vec<UnixStream> = crate::util::as_user(1002, || (0..PER_UID_MAX).map(|_| UnixStream::connect(&path).unwrap()).collect());
        assert!(crate::util::as_user(1002, || lookup(&path)).is_none(), "over the cap");
        assert!(crate::util::as_user(1001, || lookup(&path)).is_some());
        assert!(lookup(&path).is_some());
        drop(held);
        let _ = std::fs::remove_dir_all(d);
    }

    // Security review finding 3: a request that never ends is cut off at a
    // size limit, and the server goes on answering.
    #[test]
    fn an_endless_request_is_cut_off() {
        let (d, path) = server("udb-big");
        let mut c = UnixStream::connect(&path).unwrap();
        let chunk = vec![b'x'; 64 << 10];
        let mut sent = 0usize;
        while sent < (4 << 20) && c.write_all(&chunk).is_ok() {
            sent += chunk.len();
        }
        assert!(sent < (4 << 20) || closed_within(&mut c, 3), "4 MiB without an end were all taken");
        assert_eq!(lookup(&path).unwrap()["parameters"]["record"]["userName"], "u1");
        let _ = std::fs::remove_dir_all(d);
    }

    // Security review finding 3: one user cannot hold more than a few
    // connections; the ones over the limit are closed at once.
    #[test]
    fn one_user_holds_a_bounded_number_of_connections() {
        let (d, path) = server("udb-many");
        // SAFETY: getuid cannot fail.
        let me = unsafe { libc::getuid() };
        let held: Vec<UnixStream> = (0..cap(me)).map(|_| UnixStream::connect(&path).unwrap()).collect();
        std::thread::sleep(std::time::Duration::from_millis(200));
        let mut over = UnixStream::connect(&path).unwrap();
        assert!(closed_within(&mut over, 3), "a connection over the limit was kept");
        drop(held);
        std::thread::sleep(std::time::Duration::from_millis(200));
        assert_eq!(lookup(&path).unwrap()["parameters"]["record"]["userName"], "u1");
        let _ = std::fs::remove_dir_all(d);
    }

    // Security re-review finding 1: a record naming UID 0 is not served,
    // even if one got past the parser.
    #[test]
    fn a_system_id_is_never_served() {
        let mut r = crate::record::sample("eve");
        r.uid = 0;
        let recs = vec![r];
        for call in [json!({"method": "io.systemd.UserDatabase.GetUserRecord", "parameters": {"userName": "eve"}}),
                     json!({"method": "io.systemd.UserDatabase.GetUserRecord", "parameters": {"uid": 0}}),
                     json!({"method": "io.systemd.UserDatabase.GetUserRecord", "parameters": {}, "more": true})] {
            let a = answer(&call, &recs);
            assert!(a.iter().all(|v| v.get("parameters").and_then(|p| p.get("record")).is_none()), "{call}: {a:?}");
        }
    }

    // Security re-review finding 6: sixteen users holding every connection
    // they may still leave root its own.
    #[test]
    fn users_at_every_cap_do_not_lock_out_root() {
        let held: Held = Default::default();
        let mut slots = Vec::new();
        for uid in 1000..1000 + (TOTAL_MAX / PER_UID_MAX) as u32 {
            for _ in 0..PER_UID_MAX {
                slots.push(Slot::take(&held, uid).expect("under the caps"));
            }
        }
        assert!(Slot::take(&held, 2000).is_none(), "a seventeenth user over the total");
        for _ in 0..ROOT_MAX {
            slots.push(Slot::take(&held, 0).expect("root locked out"));
        }
        assert!(Slot::take(&held, 0).is_none(), "root over its own cap");
    }
}
