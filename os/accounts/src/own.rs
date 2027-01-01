//! The account service (spec 26, decision D134): one request per connection
//! on a root-only Unix socket, one line of JSON each way. Requests for one
//! user are served one at a time; creating, wiping and changing
//! administrators are serialized with each other, so the last-administrator
//! rule (D131) cannot be raced.
//!
//! Before any request for a user, that user's unfinished change (intent) is
//! finished or undone; at start-up every one is, before the socket opens.

use crate::check::{self, Answer};
use crate::events::{Event, What};
use crate::first;
use crate::folder::{self, Disk};
use crate::form::{self, Formed};
use crate::greet;
use crate::keyboard;
use crate::memory_guard;
use crate::mounts;
use crate::area_key;
use crate::pair::{self, Pair};
use crate::procs;
use crate::reauth;
use crate::question;
use crate::signin;
use crate::slow;
use crate::answer;
use crate::ask;
use crate::people;
use crate::space;
use crate::record::{Record, KIND_RECOVERY};
use crate::subid;
use crate::sys;
use crate::tries;
use crate::turns;
use crate::steps::Hook;
use crate::steps::{self, Created, Ctx, Ended, Images, NewAccount, NotDone, Res};
use crate::store::Area;
#[cfg(test)]
use crate::store::Note;
use crate::userdb::{self, Snapshot};
use crate::home;
use crate::util::{self, RUN_DIR, SOCKET};
use serde_json::{json, Value};
use std::collections::{BTreeSet, HashMap};
use std::io::Write;
use std::os::fd::{AsFd, AsRawFd};
use std::os::unix::fs::PermissionsExt;
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Condvar, Mutex, OnceLock, RwLock};
use std::time::Duration;
use std::time::Instant;

pub(crate) const AREA: &str = "/var/lib/rouge/area/accounts";
#[cfg(feature = "test-hook")]
const PAUSE: &str = "/run/rouge/accounts/test-pause";
#[cfg(feature = "test-hook")]
const PAUSED: &str = "/run/rouge/accounts/test-paused";

type R = Result<Value, String>;

struct Svc {
    area: Area,
    disk: Disk,
    key: Vec<u8>,
    snap: Snapshot,
}

static SVC: OnceLock<Svc> = OnceLock::new();

fn svc() -> &'static Svc {
    SVC.get().expect("service state")
}

/// The test hook of spec 26 section 6.8, built only with the cargo feature
/// `test-hook` (the test image's binary, never the product's): when
/// /run/rouge/accounts/test-pause names this operation, user and step, stop
/// here, say so in /run/rouge/accounts/test-paused, and go on only once that
/// file is removed (or never: the test kills the service or cuts the power).
/// A line of it that reads "fail" followed by the operation, user and step
/// makes that step fail instead, each time, until the test removes the file
/// (error paths that are otherwise hard to reach).
#[cfg(feature = "test-hook")]
struct TestHook;

#[cfg(feature = "test-hook")]
impl Hook for TestHook {
    fn at(&self, op: &str, user: &str, step: u32) -> Res<()> {
        let Ok(want) = std::fs::read_to_string(PAUSE) else { return Ok(()) };
        if want.lines().any(|l| l.trim() == format!("fail {op} {user} {step}")) {
            rouge_peer::log!("rouge-accounts: test-pause {op} {user} {step}: failed here");
            return Err(format!("the test hook failed {op} at step {step}"));
        }
        if want.trim() != format!("{op} {user} {step}") {
            return Ok(());
        }
        let _ = std::fs::remove_file(PAUSE);
        let _ = std::fs::write(PAUSED, format!("{op} {user} {step}\n"));
        rouge_peer::log!("rouge-accounts: test-pause {op} {user} {step}: stopped until {PAUSED} is removed");
        while Path::new(PAUSED).exists() {
            std::thread::sleep(Duration::from_millis(1));
        }
        Ok(())
    }
}

#[cfg(feature = "test-hook")]
static HOOK: TestHook = TestHook;
#[cfg(not(feature = "test-hook"))]
static HOOK: steps::NoHook = steps::NoHook;

/// The test hook's pause at a step outside steps.rs (spec 26 section 6.8).
pub(crate) fn hook_at(op: &str, user: &str, step: u32) -> Res<()> {
    HOOK.at(op, user, step)
}

fn ctx() -> Ctx<'static> {
    let s = svc();
    Ctx { area: &s.area, images: &s.disk, hook: &HOOK, key: s.key.clone(), ended: &ended }
}

/// `Ctx::ended`: the wrong tries were at a password that is gone.
fn ended(name: &str, what: Ended) {
    ended_at(&way(), &svc().area, name, what);
}

/// The same, on the area's image and records given: what a test can hand it.
fn ended_at(way: &area_key::Way, area: &Area, name: &str, what: Ended) {
    // The area's key slot goes with the right to one, and with the account: by
    // the account's ID, whatever record cannot be read.
    if let Ended::NoAreaKey(account) | Ended::Gone(_, account) = &what {
        if let Err(e) = way.drop_account(account) {
            rouge_peer::log!("{name}: their key slot in the machine area was not removed: {e}");
        }
    }
    if let Ended::NoAreaKey(_) = what {
        return;
    }
    tries::forget(name);
    if let Ended::Gone(uid, id) = what {
        question::forget(&id);
        // Not of the account's existence: a name made again starts without it.
        if let Err(e) = area.remove_note(name) {
            rouge_peer::log!("{name}: the note: {e}");
        }
        uid.into_iter().for_each(|uid| forget_notice(name, uid));
    }
}

/// This thread serves a new call, of `caller`: nothing that it kept of the one
/// before is this one's.
pub(crate) fn serving(caller: &UnixStream) {
    turns::serving(caller);
    slow::taken();
}

/// The requests under way, which the service's stop waits for (task T2027):
/// each from before its first line in ops.log until its answer is written.
/// The stop is `signout-all`, then SIGTERM, and an account's lock is dropped
/// before the request's end is logged and answered: waiting for the locks
/// alone loses both.
struct Requests {
    /// The number of the next request, and those not yet over.
    open: Mutex<(u64, BTreeSet<u64>)>,
    over: Condvar,
}

static REQUESTS: Requests = Requests { open: Mutex::new((0, BTreeSet::new())), over: Condvar::new() };

/// One of them, until it is dropped.
pub(crate) struct UnderWay<'a>(&'a Requests, pub(crate) u64);

impl Requests {
    fn begin(&self) -> UnderWay<'_> {
        let mut g = self.open.lock().unwrap_or_else(|e| e.into_inner());
        let n = g.0;
        g.0 += 1;
        g.1.insert(n);
        UnderWay(self, n)
    }

    /// Wait until those that had begun by now are over, `limit` at most; one
    /// that begins meanwhile is not waited for. Whether all of them ended. The
    /// caller is not one of them (it would wait for itself).
    fn wait(&self, limit: Duration) -> bool {
        let g = self.open.lock().unwrap_or_else(|e| e.into_inner());
        let before = g.0;
        let (g, _) = self
            .over
            .wait_timeout_while(g, limit, |g| g.1.range(..before).next().is_some())
            .unwrap_or_else(|e| e.into_inner());
        g.1.range(..before).next().is_none()
    }
}

impl Drop for UnderWay<'_> {
    fn drop(&mut self) {
        self.0.open.lock().unwrap_or_else(|e| e.into_inner()).1.remove(&self.1);
        self.0.over.notify_all();
    }
}

/// A request that a stop waits for, from here until this is dropped.
pub(crate) fn under_way() -> UnderWay<'static> {
    REQUESTS.begin()
}

/// The longest the service's stop waits for the others' answers.
const ANSWERS_WAIT: Duration = Duration::from_secs(2);

fn user_lock(name: &str) -> Arc<Mutex<()>> {
    static LOCKS: OnceLock<Mutex<HashMap<String, Arc<Mutex<()>>>>> = OnceLock::new();
    let m = LOCKS.get_or_init(|| Mutex::new(HashMap::new()));
    let mut g = m.lock().unwrap_or_else(|e| e.into_inner());
    g.entry(name.to_string()).or_default().clone()
}

/// (the step in which a request waits for it)
const USERS_LOCK: &str = "waiting for the user's lock";
const ADMINS_LOCK: &str = "waiting for the administrators' lock";

fn admin_lock() -> &'static Mutex<()> {
    static L: Mutex<()> = Mutex::new(());
    &L
}

fn s<'a>(req: &'a Value, key: &str) -> Option<&'a str> {
    req.get(key).and_then(Value::as_str)
}

fn need<'a>(req: &'a Value, key: &str) -> Result<&'a str, String> {
    s(req, key).filter(|v| !v.is_empty()).ok_or_else(|| format!("missing \"{key}\""))
}

fn user_of(req: &Value) -> Result<&str, String> {
    let u = need(req, "user")?;
    if !util::valid_name(u) {
        return Err(format!("not a valid user name: {u:?}"));
    }
    Ok(u)
}

fn record(name: &str) -> Result<Record, String> {
    svc().area.read_record(name)?.ok_or_else(|| format!("{name}{}", steps::NO_ACCOUNT))
}

/// After any change: the records served to the rest of the system, the
/// IDs given this boot, the subordinate ID files (task T215), the persons'
/// keyboards and what each is told of the accounts. One at a time, so the last
/// to run writes what it read last.
fn refresh() {
    slow::timed("writing the lists of accounts", refresh_now)
}

fn refresh_now() {
    let _l = refresh_lock().lock().unwrap_or_else(|e| e.into_inner());
    match svc().area.records() {
        Ok(v) => {
            // A failure here holds back every creation (op_create checks
            // both) until a later refresh succeeds; it is logged. A wipe's
            // stale line is safe meanwhile: its name goes to no new account
            // (no creation) and its range to no one (its ID is listed).
            if let Err(e) = subid::note_given(&v) {
                rouge_peer::log!("subordinate IDs: the list of given IDs: {e}; no account is created until it is written");
            }
            match subid::write(&v) {
                Ok(notes) => notes.iter().for_each(|n| rouge_peer::log!("subordinate IDs: {n}")),
                Err(e) => rouge_peer::log!("subordinate IDs: {e}; no account is created until they are written"),
            }
            keyboard::publish(&v);
            *svc().snap.write().unwrap_or_else(|e| e.into_inner()) = v;
        }
        Err(e) => rouge_peer::log!("records: {e}"),
    }
    // The slots of accounts that are gone or no administrator any more.
    match way().sweep(|| key_holders(&svc().area)) {
        Ok(0) => {}
        Ok(n) => rouge_peer::log!("the machine area: {n} key slot(s) that were no administrator's are gone"),
        Err(e) => rouge_peer::log!("the machine area's key slots: {e}"),
    }
    tell_people();
}

/// Whose the area's key slots may be, from one reading of the records. An error
/// where one of them cannot be read, so that no slot goes: it may be theirs.
fn key_holders(area: &Area) -> Res<Vec<String>> {
    Ok(area.all_records()?.into_iter().filter(area_key::holds_a_key).map(|r| r.luks_uuid).collect())
}

/// What each signed-in account is told of the accounts (people.rs): nothing
/// before the start's recovery is through.
static PEOPLE: Mutex<Option<people::Files>> = Mutex::new(None);

/// Written from what is read under its lock, so that an older reading never
/// replaces a newer one.
pub(crate) fn tell_people() {
    if let Some(files) = PEOPLE.lock().unwrap_or_else(|e| e.into_inner()).as_mut() {
        files.write(&people::look(&svc().area, &svc().key, state, question::can_be_put));
    }
}

/// Whether the files are as `are_so` asks. What could not be read or written the last
/// time is tried once more.
fn files_are(are_so: impl Fn(&people::Files) -> bool) -> bool {
    let are = || PEOPLE.lock().unwrap_or_else(|e| e.into_inner()).as_ref().is_none_or(&are_so);
    are() || {
        tell_people();
        are()
    }
}

/// Whether everybody was told of what was changed, of the account `name`.
fn are_told(name: &str) -> bool {
    files_are(|files| files.tell(name))
}

/// Whether the caller, of the account `name`, has a file, and everybody was told of
/// all that was changed.
pub(crate) fn has_file(name: &str) -> bool {
    files_are(|files| files.has_file(name))
}

/// The persons' keyboards again, where the last writing left something undone.
fn keyboards_again() {
    if keyboard::due() {
        let _l = refresh_lock().lock().unwrap_or_else(|e| e.into_inner());
        let v = svc().snap.read().unwrap_or_else(|e| e.into_inner()).clone();
        keyboard::publish(&v);
    }
}

fn refresh_lock() -> &'static Mutex<()> {
    static L: Mutex<()> = Mutex::new(());
    &L
}

/// Finish or undo the user's unfinished change. The caller holds the
/// user's lock.
fn recover(name: &str) -> Res<()> {
    if let Some(done) = steps::recover(&ctx(), name)? {
        recovered(&done.text);
    }
    Ok(())
}

fn recovered(done: &str) {
    rouge_peer::log!("recovered: {done}");
    util::log_line("ops.log", &json!({"t": util::now_ns().to_string(), "event": "recover", "result": done}).to_string());
    refresh();
}

/// Run `f` with the user's lock held, after recovering the user, and
/// recover again if it fails (spec 26 section 8).
fn with_user<T>(name: &str, f: impl FnOnce() -> Res<T>) -> Res<T> {
    with_user_as(name, false, f)
}

/// With `despite_repair`, a request still runs when the user's intent is
/// one recovery will not act on by itself (spec 26 section 6.1): sign-in
/// (the recovery key passes the full check), sign-out and wipe.
fn with_user_as<T>(name: &str, despite_repair: bool, f: impl FnOnce() -> Res<T>) -> Res<T> {
    let ul = user_lock(name);
    let _u = slow::lock(USERS_LOCK, &ul);
    with_user_locked(name, despite_repair, f)
}

/// The same for a request that derives a key from a password (sign-in,
/// password change, repair). Not for an account of an earlier or a later
/// layout, which is refused before anything of it is recovered or opened, and
/// left as it is. Asked again after the recovery: a change that was cut can
/// write a record where there was none.
fn with_password_user(name: &str, despite_repair: bool, caller: Option<&UnixStream>, f: impl FnOnce() -> R) -> R {
    refuse_other_layout(name)?;
    let ul = user_lock(name);
    let _u = lock_behind(&ul, name, caller.map(|c| (c, Instant::now() + CHECK_WAIT)))?;
    with_user_locked(name, despite_repair, || {
        refuse_other_layout(name)?;
        f()
    })
}

/// An account whose record says another folder layout than this version's. One
/// without a readable record is left to what reads it next.
fn refuse_other_layout(name: &str) -> Res<()> {
    let Ok(r) = record(name) else { return Ok(()) };
    if r.is_old_layout() {
        return Err(home::OLD.to_string());
    }
    if r.folder_layout > crate::record::FOLDER_LAYOUT {
        return Err(home::NEWER.to_string());
    }
    Ok(())
}

/// The account's lock `ul`, behind a sign-out or a wipe of the account that
/// waits for it (`turns::behind_hurry`). Never given up here, as the lock itself
/// is not, but for the sign-in screen and a person's own program: `caller`, and
/// until when it waits.
fn lock_behind<'a>(ul: &'a Mutex<()>, name: &str, caller: Option<(&UnixStream, Instant)>) -> Res<std::sync::MutexGuard<'a, ()>> {
    let given_up = || caller.is_some_and(|(c, end)| turns::hung_up(c.as_raw_fd()) || Instant::now() >= end);
    slow::timed(USERS_LOCK, || {
        turns::behind_hurry(name, &given_up, || match caller {
            Some((c, end)) => lock_by(ul, end, Some(c)),
            None => Some(ul.lock().unwrap_or_else(|e| e.into_inner())),
        })
    })
    .ok_or_else(|| turns::BUSY.to_string())
}

fn with_user_locked<T>(name: &str, despite_repair: bool, f: impl FnOnce() -> Res<T>) -> Res<T> {
    // Recovery, then, for a password or record change, a refusal while the
    // account is in need of repair, read from its slots (final review, L3).
    match slow::timed("looking for a change that was cut", || steps::begin_request(&ctx(), name, despite_repair)) {
        Ok(Some(e)) if e.starts_with(steps::NEEDS_REPAIR) || steps::is_no_image(&e) => rouge_peer::log!("{name:?}: {e}"),
        Ok(Some(done)) => recovered(&done),
        Ok(None) => {}
        Err(e) => {
            refresh();
            return Err(e);
        }
    }
    let r = f();
    if r.is_err() {
        if let Err(e) = recover(name) {
            rouge_peer::log!("{name}: recovery after a failed request: {e}");
        }
    }
    refresh();
    r
}

fn parse_size(t: &str) -> Result<u64, String> {
    let t = t.trim();
    let (num, mul) = match t.chars().last() {
        Some('K') | Some('k') => (&t[..t.len() - 1], 1u64 << 10),
        Some('M') | Some('m') => (&t[..t.len() - 1], 1 << 20),
        Some('G') | Some('g') => (&t[..t.len() - 1], 1 << 30),
        Some('T') | Some('t') => (&t[..t.len() - 1], 1 << 40),
        _ => (t, 1),
    };
    let n: u64 = num.parse().map_err(|_| format!("not a size: {t:?}"))?;
    // Whole blocks of the folder's loop device (`sys::loop_from`).
    n.checked_mul(mul).map(|bytes| bytes & !4095).ok_or_else(|| format!("{t}: too large"))
}

/// The size of the partition holding /home: by default a folder may grow to
/// all of it (spec 26 section 10).
fn partition_size() -> u64 {
    statvfs(folder::IMAGES).map(|(size, _)| size).unwrap_or(0) & !((1 << 20) - 1)
}

/// (size, free) in bytes.
fn statvfs(path: &str) -> Option<(u64, u64)> {
    let p = std::ffi::CString::new(path).ok()?;
    let mut st: libc::statvfs = unsafe { std::mem::zeroed() };
    // SAFETY: valid path and output struct.
    if unsafe { libc::statvfs(p.as_ptr(), &mut st) } != 0 {
        return None;
    }
    Some((st.f_blocks as u64 * st.f_frsize as u64, st.f_bavail as u64 * st.f_frsize as u64))
}

/// An error from opening a folder while the partition is (nearly) full is
/// reported as such: the stress test's limit 7 allows refusing then.
fn maybe_full(e: String) -> String {
    let free = statvfs(folder::IMAGES).map(|(_, f)| f).unwrap_or(u64::MAX);
    if free < (64 << 20) || e.contains("No space left") {
        format!("NoDiskSpace: {e} (the partition has {} MiB free)", free >> 20)
    } else {
        e
    }
}

// --- requests -------------------------------------------------------------------

/// A password of the request, in its one form (form.rs).
fn password(req: &Value, key: &str) -> Result<Formed, String> {
    Ok(Formed::new(need(req, key)?))
}

/// The same for one that is being set.
fn new_password(req: &Value, key: &str) -> Result<Formed, String> {
    let formed = password(req, key)?;
    fit_to_set(formed.bytes())?;
    Ok(formed)
}

/// Whether a password in its one form may be set, else why not: not a recovery
/// key's form, and short enough that every way of typing it is one a check
/// takes. (An empty one is refused as no password at all.)
pub(crate) fn fit_to_set(password: &[u8]) -> Result<(), String> {
    if tries::is_recovery_key(password) {
        return Err("a password must not have the form of a recovery key".to_string());
    }
    if password.len() > form::NEW_MAX {
        return Err(format!("a password is at most {} bytes", form::NEW_MAX));
    }
    Ok(())
}

/// The longest a check waits for the account's lock and then its turn.
pub(crate) const CHECK_WAIT: std::time::Duration = std::time::Duration::from_secs(10);

/// The password check of the lock screen (check.rs): the account's lock and
/// its turn, as a sign-in takes them, so that a sign-out that comes meanwhile
/// moves it to the front; no recovery and no refresh, since it writes nothing.
/// It waits until `end`, and looks with `look`, under the lock, whether the
/// account is still the one that is meant.
///
/// `right` gets what goes on after a right one, with the lock still held.
fn check_password(name: &str, caller: &UnixStream, secret: &[u8], end: Instant, look: impl Fn() -> Res<()>,
                  right: impl Fn(Record, steps::VolumeKey) -> Res<()>) -> Answer {
    let t0 = Instant::now();
    let started = util::now_ns();
    let _answering = under_way();
    util::log_line("ops.log", &json!({"t": started.to_string(), "event": "start", "op": "check", "user": name}).to_string());
    turns::checking(end);
    let ul = user_lock(name);
    let given_up = || turns::hung_up(caller.as_raw_fd()) || Instant::now() >= end;
    let r = match slow::timed(USERS_LOCK, || turns::behind_hurry(name, &given_up, || lock_by(&ul, end, Some(caller)))) {
        Some(_u) => look().and_then(|()| HOOK.at("check", name, 1)).and_then(|()| steps::opened(&ctx(), name, secret)).and_then(|(r, vk)| right(r, vk)),
        None => Err(turns::BUSY.to_string()),
    };
    let answer = answer_of(&r);
    let (took, steps_taken, limit) = (t0.elapsed(), slow::taken(), slow::limit("check", false));
    let mut log = json!({"t": util::now_ns().to_string(), "started": started.to_string(), "event": "end", "op": "check",
                         "user": name, "ok": answer == Answer::Right, "seconds": took.as_secs_f64(), "limit": limit,
                         "steps": slow::logged(&steps_taken)});
    if let Err(e) = &r {
        log["error"] = json!(e);
        // A wrong password is an answer, not a fault, and so is `look`'s.
        if !matches!(answer, Answer::Wrong(_) | Answer::Unavailable("changed" | "not_allowed")) {
            rouge_peer::log!("\"check\" {name:?}: {e}");
        }
    }
    slow::report("check", name, took, &steps_taken, limit);
    util::log_line("ops.log", &log.to_string());
    answer
}

/// `m`, waited for until `end`, and not once a caller has gone.
fn lock_by<'a>(m: &'a Mutex<()>, end: Instant, caller: Option<&UnixStream>) -> Option<std::sync::MutexGuard<'a, ()>> {
    loop {
        if caller.is_some_and(|c| turns::hung_up(c.as_raw_fd())) {
            return None;
        }
        match m.try_lock() {
            Ok(g) => return Some(g),
            Err(std::sync::TryLockError::Poisoned(e)) => return Some(e.into_inner()),
            Err(std::sync::TryLockError::WouldBlock) if Instant::now() < end => std::thread::sleep(std::time::Duration::from_millis(10)),
            Err(std::sync::TryLockError::WouldBlock) => return None,
        }
    }
}

fn answer_of(r: &Res<()>) -> Answer {
    let Err(e) = r else { return Answer::Right };
    let is = |kind: &str| e.starts_with(kind);
    if is(steps::BAD_PASSWORD) {
        Answer::Wrong(0)
    } else if space::passes(e) {
        // A lock, or a resize or balance of the folder's file system: a try a
        // little later gets past it.
        Answer::Busy
    } else if *e == turns::NO_MEMORY {
        Answer::Unavailable("memory")
    } else if is(steps::IMAGE_MISMATCH) || is(steps::NOT_LUKS) || is(steps::NOT_AN_IMAGE) || is(space::IMAGE_UNSAFE) {
        Answer::Unavailable("image")
    } else if is(home::OLD) {
        Answer::Unavailable("old_layout")
    } else if is(steps::NEEDS_REPAIR) {
        Answer::Unavailable("repair")
    } else if e == ask::CHANGED {
        Answer::Unavailable("changed")
    } else if e == ask::NOT_ALLOWED {
        Answer::Unavailable("not_allowed")
    } else if let Some(word) = ask::word(e) {
        Answer::Unavailable(word)
    } else if e.ends_with(steps::NO_ACCOUNT) {
        Answer::Unavailable("account")
    } else {
        Answer::Unavailable("error")
    }
}

fn op_create(req: &Value) -> R {
    let name = user_of(req)?;
    let pw = new_password(req, "password")?;
    let size = match s(req, "size") {
        Some(t) => parse_size(t)?,
        None => partition_size(),
    };
    let _a = slow::lock(ADMINS_LOCK, admin_lock());
    let t0 = Instant::now();
    let made = make_account(|c, a| {
        give_lines(a.user, a.uid)?;
        slow::timed(MAKING, || steps::create(c, a))
    }, NewAccount {
        user: name,
        uid: 0,
        real_name: s(req, "real_name").unwrap_or(name),
        admin: req.get("admin").and_then(Value::as_bool).unwrap_or(false),
        by_another: false,
        pair: None,
        language: None,
        layout: None,
        variant: None,
        privacy: Default::default(),
        is_setup_due: false,
        size,
        password: pw.bytes(),
    })?;
    let mut v = json!({"user": name, "uid": made.record.uid, "root": made.root, "size": size, "seconds": t0.elapsed().as_secs_f64()});
    // Moved, not copied: the answer is zeroed once sent.
    v["recovery_key"] = Value::String(made.recovery_key.take());
    Ok(v)
}

const MAKING: &str = "making the folder";
const NOTING: &str = "noting the sign-in";

/// A new account by `how`, with the ID it is given here. The caller holds the
/// administrators' lock.
fn make_account(how: impl FnOnce(&Ctx, &NewAccount) -> Res<Created>, new: NewAccount) -> Res<Created> {
    let name = new.user;
    let (sys_names, sys_ids) = crate::record::system_names_and_ids();
    if sys_names.iter().any(|n| n == name) {
        return Err(format!("{name} is a name the system uses"));
    }
    if !crate::record::valid_real_name(new.real_name) {
        return Err("a display name is at most 256 characters, with no control character and no colon".into());
    }
    let size = new.size;
    if size < (256 << 20) {
        return Err(format!("a folder needs at least 256 MiB (asked {size} bytes)"));
    }
    // A record that cannot be read: its ID from the image's signed header
    // copy; if that does not verify either, the ID is unknown and no account
    // is created until it is wiped, so no ID is given twice. An image that
    // cannot be read refuses the creation, to be retried (final review, L1).
    // Each image is read under its own user's lock (L6); creations and
    // wipes are serialized by the administrators' lock held here.
    let mut unreadable_ids = Vec::new();
    for bad in svc().area.unreadable()? {
        if bad == name {
            return Err(format!("{name} already exists (its record cannot be read; wipe it first)"));
        }
        let bl = user_lock(&bad);
        let _b = slow::lock(USERS_LOCK, &bl);
        match steps::header_copy(&ctx(), &bad)? {
            // Another account's image at that name is still signed by this
            // machine: its ID is kept from new accounts (review L-g).
            steps::HeaderCopy::Ours(h) | steps::HeaderCopy::Another(_, h) => unreadable_ids.push(h.uid),
            _ => return Err(format!("the record of {bad:?} cannot be read and its ID is unknown; no account is created until it is wiped")),
        }
    }
    with_user(name, || {
        // Subordinate IDs (task T215): no account without its range, so
        // IDs only from the block's; none given to an account since this
        // boot (its subordinate IDs go with it, and a wiped account's files
        // outside its folder, in memory only, last until the next start);
        // and the ID on that list, and the two files written with the new
        // account's lines, before anything of the account exists.
        subid::files_ok()?;
        let records = svc().area.records()?;
        let mut used: Vec<u32> = records.iter().flat_map(|r| [r.uid, r.gid]).collect();
        used.extend(unreadable_ids.iter().copied());
        used.extend(sys_ids.iter().copied());
        let uid = subid::take(&used)?;
        // Nothing of an account that had the number before, and no wrong
        // tries of one that had the name (tries.rs).
        forget_notice(name, uid);
        tries::forget(name);
        how(&ctx(), &NewAccount { uid, ..new })
    })
}

/// The lines of an account that has no record yet, in the two files of
/// subordinate IDs, beside those of the records.
fn give_lines(name: &str, uid: u32) -> Res<()> {
    let _l = refresh_lock().lock().unwrap_or_else(|e| e.into_inner());
    give_lines_locked(name, uid)
}

/// The same for a caller that holds the refresh lock.
fn give_lines_locked(name: &str, uid: u32) -> Res<()> {
    let mut with_new = svc().area.records()?;
    with_new.push(Record { user_name: name.to_string(), uid, gid: uid, ..Record::default() });
    subid::write(&with_new).map_err(|e| format!("{} and {} could not be written ({e}); no account was created", subid::SUBUID, subid::SUBGID))?;
    Ok(())
}

// --- what the setup screen's requests (first.rs) ask of the service ---------

pub(crate) fn first_is_new() -> Res<bool> {
    steps::is_new(&ctx()).inspect_err(not_known_new)
}

fn not_known_new(e: &String) {
    if e != steps::NOT_NEW {
        rouge_peer::log!("whether this computer is new: {e}");
    }
}

/// The first account's folder, an administrator's that may grow to the whole
/// partition; no account yet. It waits for `first_confirm` or `undo_made` with no
/// lock held, so any other request, or a restart, may undo it meanwhile.
pub(crate) fn first_make(new: NewAccount) -> Res<Created> {
    // Looked at first with no lock and no word in the log: this is all that
    // a request comes to on a computer that is not new.
    let still_new = || steps::still_new(&ctx()).inspect_err(not_known_new);
    still_new()?;
    make_held(NewAccount { admin: true, ..new }, || Some(slow::lock(ADMINS_LOCK, admin_lock())), still_new)
}

/// The folder of an account that waits, once `admins` gives the administrators'
/// lock and `look` still lets it be.
fn make_held(new: NewAccount, admins: impl FnOnce() -> Option<Admins>, look: impl FnOnce() -> Res<()>) -> Res<Created> {
    let since = (Instant::now(), util::now_ns());
    let _a = admins().ok_or(turns::BUSY)?;
    look()?;
    let mut made = None;
    logged_since(since, "create", new.user, || {
        let how = |c: &Ctx, a: &NewAccount| slow::timed(MAKING, || steps::make(c, a));
        made = Some(make_account(how, NewAccount { size: partition_size(), ..new }).map_err(maybe_full)?);
        Ok(Value::Null)
    })?;
    made.ok_or_else(|| "no folder was made".into())
}

type Admins = std::sync::MutexGuard<'static, ()>;

/// The account, once its person has the recovery key.
pub(crate) fn first_confirm(rec: &Record) -> Result<(), NotDone> {
    confirm_made(rec, None, Instant::now() + CHECK_WAIT, || steps::still_new(&ctx()))
}

/// The account that waits, if `look` still lets it be. `end` is that of the waits
/// for all its locks together. Where it certainly is none, it waits no more: the
/// caller calls `undo_made`.
fn confirm_made(rec: &Record, caller: Option<&UnixStream>, end: Instant, look: impl FnOnce() -> Res<()>) -> Result<(), NotDone> {
    let (t0, started, mut begun) = (Instant::now(), util::now_ns(), false);
    let _answering = under_way();
    let name = &rec.user_name;
    let busy = || NotDone::Undone(turns::BUSY.into());
    let _a = slow::timed(ADMINS_LOCK, || lock_by(admin_lock(), end, caller)).ok_or_else(busy)?;
    // Not `with_user`: its recovery is what undoes this creation.
    let ul = user_lock(name);
    let _u = slow::timed(USERS_LOCK, || lock_by(&ul, end, caller)).ok_or_else(busy)?;
    // From the lines to the record: a refresh between them, which any request
    // may ask for, would leave the lines out again.
    let lines = lock_by(refresh_lock(), end, caller).ok_or_else(busy)?;
    let done = steps::confirm(&ctx(), rec, look, || {
        begun = true;
        log_start("confirm", name, started);
        give_lines_locked(name, rec.uid)
    });
    drop(lines);
    if begun {
        refresh();
        let resp = match &done {
            Ok(()) => json!({"ok": true}),
            Err(NotDone::Undone(e) | NotDone::Unknown(e)) => json!({"ok": false, "error": e}),
        };
        if done.is_ok() {
            slow::timed("telling the space", publish);
        }
        log_end("confirm", name, t0, started, &resp);
    }
    done
}

/// Nothing is left of a creation that was not confirmed. Another account of that
/// name, made meanwhile, is not touched. Where the name's lock is not to be had
/// before `end`, the next change of that name does it, or the next start.
pub(crate) fn undo_made(rec: &Record, end: Instant) {
    let name = &rec.user_name;
    let ul = user_lock(name);
    let Some(_u) = slow::timed(USERS_LOCK, || lock_by(&ul, end, None)) else {
        rouge_peer::log!("{name}: its creation was not confirmed, and is undone later: {}", turns::BUSY);
        return;
    };
    match steps::undo(&ctx(), rec) {
        Ok(Some(done)) => recovered(&done),
        Ok(None) => {}
        Err(e) => rouge_peer::log!("{name}: undoing its creation: {e}"),
    }
}

fn op_signin(req: &Value) -> R {
    let name = user_of(req)?;
    let pw = password(req, "password")?;
    signin_with(name, pw, true, None)
}

/// For the root tests: the service's state set to theirs (`area`, their
/// images), and an account made in it.
#[cfg(all(test, feature = "test-hook"))]
pub(crate) fn account_for_tests(area: &Path, user: &str, size: u64, password: &str) -> Res<()> {
    let area = Area::open(area)?;
    let key = area.key()?;
    let _ = SVC.set(Svc { area, disk: Disk { home: PathBuf::from(folder::IMAGES) }, key, snap: Snapshot::default() });
    // Not 1000 or 1001: a build runner's own.
    steps::create(&ctx(), &NewAccount { user, uid: crate::record::UID_MAX - 1, real_name: user, admin: true, by_another: false, pair: None, language: None, layout: None, variant: None,
                                        privacy: Default::default(), is_setup_due: false, size,
                                        password: password.as_bytes() }).map(drop)
}

/// The sign-in as a request of the service's makes it.
#[cfg(all(test, feature = "test-hook"))]
pub(crate) fn sign_in_for_tests(user: &str, password: &str) -> Result<Value, String> {
    op_signin(&json!({"user": user, "password": password}))
}

/// Any request, as the socket makes it.
#[cfg(all(test, feature = "test-hook"))]
pub(crate) fn request_for_tests(req: Value) -> Result<Value, String> {
    dispatch(&req)
}

/// Root's wipe, as a request makes it.
#[cfg(all(test, feature = "test-hook"))]
pub(crate) fn wipe_for_tests(user: &str) -> Result<Value, String> {
    op_wipe(&json!({"user": user}))
}

/// A password in its one form, let go as soon as it has opened the folder.
trait Secret {
    fn secret(&mut self) -> &[u8];
}

impl Secret for Formed {
    fn secret(&mut self) -> &[u8] {
        self.bytes()
    }
}

impl Secret for signin::Password {
    fn secret(&mut self) -> &[u8] {
        self.bytes()
    }
}

/// The sign-in itself. `noted`: whether it is this person's sign-in from now
/// on; the sign-in screen notes its own when the session has been shown.
fn signin_with(name: &str, mut pw: impl Secret, noted: bool, caller: Option<&UnixStream>) -> R {
    with_password_user(name, true, caller, move || {
        let t0 = Instant::now();
        let rec = record(name)?;
        let home = folder::home_of(name);
        if mounts::is_mounted(&home) && !folder::is_closing(name)? {
            // Already open: the full check (spec 26 section 18.1) on the
            // image as it is now, without opening anything.
            let keys = svc().disk.open(name)?;
            let (slot, vk) = steps::authenticate(&rec, &*keys, pw.secret())?;
            drop(pw);
            let by_key = note_key_used(&rec, slot)?;
            note_public(&rec, &vk);
            drop(vk);
            home::ensure_mounted(&home, Some((rec.uid, rec.gid)))?;
            if area_key::holds_a_key(&rec) {
                area_key_in_open_folder(name);
            }
            // Left open and unwatched (a sign-out that failed after its
            // shrink): every block allocated and watched again, or
            // it is not handed over (review 2, finding 2).
            let adopted = if space::is_registered(name) { None } else { Some(adopt(name)?) };
            if noted {
                note_signin(name, by_key);
            }
            let signins = svc().area.read_note(name).signin;
            let lost = svc().area.read_note(name).lost;
            tell_session(Path::new(answer::NOTICES), name, (rec.uid, rec.gid), lost, false, true);
            return Ok(json!({"already": true, "signins": signins, "adopted_bytes": adopted, "seconds": t0.elapsed().as_secs_f64()}));
        }
        // Nothing is opened for a person who would be put out at once. Looked at
        // under the account's lock: a sign-in that looked before everyone was
        // being signed out holds it, and is signed out after.
        if space::signing_all_out() {
            return Err(format!("Busy: the folder of {name} was not opened: stopped: the folder is being closed"));
        }
        let cleared = slow::timed("closing what was left open", || folder::clear_stale(name))?;
        // The full check before anything is opened, mounted or any user ID
        // used; then the volume is opened with the key it gave. Then, under
        // the space lock and before anything is mounted, the folder's file
        // system is given its space (D155): what it needs allocated, and
        // what is free toward its share (spec 26 section 6.5).
        let dev = svc().disk.device(name)?;
        let (slot, by_key) = {
            let (slot, vk) = slow::timed("checking the password", || steps::authenticate(&rec, &dev, pw.secret()))?;
            drop(pw);
            let by_key = slow::timed(NOTING, || note_key_used(&rec, slot))?;
            slow::timed(NOTING, || note_public(&rec, &vk));
            dev.activate_with_key(&folder::new_dm_name(name)?, &vk).map_err(maybe_full)?;
            (slot, by_key)
        };
        let activated = t0.elapsed().as_secs_f64();
        // The folder's own lock first (at most 30 s; no one else resizes it)
        // until it is watched, then the space lock for the plan and the
        // allocation only (spec 26 section 10, "The locks"). Neither is held
        // while a failed sign-in closes the folder.
        let fl = space::folder_lock(name);
        // From before it is given its space until it is watched.
        let moving = space::Moving::begin(name, false);
        let lost = svc().area.read_note(name).lost;
        let mut found = None;
        let r = slow::timed("opening the folder", || -> Res<(Option<String>, space::Plan, u64, bool, std::sync::MutexGuard<'_, ()>)> {
            let held = space::try_lock_for(&fl, space::FOLDER_WAIT)
                .ok_or_else(|| format!("Busy: the folder of {name} is still being resized; try again"))?;
            let mut plan = {
                // Bounded under the user's lock (review 5, F9).
                let _space = space::lock_within(space::FOLDER_WAIT)
                    .ok_or_else(|| format!("Busy: the space of the partition is being rearranged; try again"))?;
                let node = crate::dm::node(&folder::dm_name(name)?)?;
                slow::timed("planning the folder's space", || space::before_mount(name, dev.image(), &node)).map_err(maybe_full)?
            };
            // A note that cannot be kept does not keep the person out: this
            // session is told all the same.
            let mark = |set: bool| note_lost(&svc().area, name, if set { Some(true) } else { lost });
            found = Some(plan.found);
            let (top, set_aside) = slow::timed("mounting the folder", || folder::mount_top_at_sign_in(name, mark)).map_err(maybe_full)?;
            HOOK.at("signin", name, 1)?;
            let sized = slow::timed("giving the folder its space", || space::after_mount(name, &mut plan, dev.image(), &top.to_string_lossy()));
            if plan.failed.is_some() {
                found = None;
            }
            let note = if sized.is_ok() { folder_copy(&top, &rec) } else { None };
            if sized.is_ok() {
                keep_area_key(&top, name);
            }
            // A failure goes straight to the close protocol, which unmounts
            // the stage too, after its checks (review 6, item 8).
            let size = sized.and_then(|s| folder::attach(name, Some((rec.uid, rec.gid))).map(|_| s))?;
            folder::unmount_top(name)?;
            // Watched before the folder is handed over; a folder that cannot
            // be is not (review 5, F6).
            let dir = space::open_folder(name, dev.image())?;
            // An open file description of its own: never the loop
            // device's (review 6, item 6).
            let image = space::reopen(dev.image())?;
            space::register(name, image, dir);
            if let Some(e) = &plan.failed {
                space::mark_failed(name, e);
            }
            Ok((note, plan, size, set_aside, held))
        });
        let (note, plan, size, set_aside, held) = match r {
            Ok(n) => n,
            Err(e) => {
                if let Err(c) = space::close_failed_sign_in(name, dev.image(), found) {
                    rouge_peer::log!("{name}: closing after a failed sign-in: {c}");
                }
                return Err(e);
            }
        };
        drop(moving);
        drop(held);
        let space_v = slow::timed("measuring the space", space::report)["open"][name].clone();
        // Before there is a session to read it.
        let session = slow::timed("making the session's files", || {
            tell_session(Path::new(answer::NOTICES), name, (rec.uid, rec.gid), lost, set_aside, false);
            crate::session::at_signin(&home, rec.uid, rec.gid)
        });
        if noted {
            slow::timed(NOTING, || note_signin(name, by_key));
        }
        let signins = svc().area.read_note(name).signin;
        // Its share comes with a pass: at once, not at the next tick.
        space::wake();
        Ok(json!({"already": false, "signins": signins, "slot": slot, "activate_seconds": activated, "cleared": cleared,
                  "folder_copy": note, "session": session, "seconds": t0.elapsed().as_secs_f64(),
                  "fs_found": plan.found, "fs_size": size, "upgraded": plan.shrink_to.is_some(), "allocated_bytes": plan.allocated,
                  "space_seconds": plan.seconds, "taken_back": plan.taken_back, "space": space_v}))
    })
}

/// Whether the `slot` that a sign-in was made with is the recovery key's. Its use is
/// written down for its person first: without that, the folder stays shut.
fn note_key_used(rec: &Record, slot: u32) -> Res<bool> {
    let by_key = rec.keys.iter().any(|k| k.slot == slot && k.kind == KIND_RECOVERY);
    if by_key {
        key_used(&rec.user_name)?;
    }
    Ok(by_key)
}

fn key_used(name: &str) -> Res<()> {
    svc().area.add_event(name, &Event::now(What::RecoveryKeyUsed, None)?).inspect_err(|e| rouge_peer::log!("{name}: the recovery key's use: {e}"))?;
    tell_people();
    Ok(())
}

/// What a sign-in alone can tell the account's record of its folder's key. One that
/// cannot be written keeps nobody out.
fn note_public(rec: &Record, vk: &steps::VolumeKey) {
    match pair::note_public(&ctx(), rec, vk) {
        Ok(true) => refresh(),
        Ok(false) => {}
        Err(e) => rouge_peer::log!("{}: their public half: {e}", rec.user_name),
    }
}

// --- what a person's own programs (ask.rs) ask of the service ---------------

pub(crate) fn account(uid: u32) -> Option<String> {
    let known = svc().snap.read().unwrap_or_else(|e| e.into_inner()).clone();
    ask::account(&known, &svc().area, uid)
}

pub(crate) fn is_administrator(uid: u32, name: &str) -> Res<bool> {
    ask::is_administrator(&svc().area, uid, name)
}

/// Every account, for the desktop's question.
pub(crate) fn accounts_to_be() -> Res<Vec<Record>> {
    ask::accounts_to_be(&svc().area, |e| rouge_peer::log!("{e}"))
}

/// The password of the administrator `by`, typed into the desktop's question: the
/// lock's check, and a look at their right before it and after it.
pub(crate) fn check_administrator(by: (u32, &str), caller: &UnixStream, secret: &[u8]) -> Answer {
    serving(caller);
    check_password(by.1, caller, secret, Instant::now() + CHECK_WAIT, || still_administrator(by), |_, _| still_administrator(by))
}

/// The password of the person `name` for the question whether it is them: the
/// lock's check.
pub(crate) fn check_own(name: &str, caller: &UnixStream, secret: &[u8]) -> Answer {
    serving(caller);
    check_password(name, caller, secret, Instant::now() + CHECK_WAIT, || Ok(()), |_, _| Ok(()))
}

/// A change that a person's program asks for, of the account `name`: their own, or
/// another that an administrator asks about. By `make` under the account's lock,
/// which calls what it is given before it first writes anything.
/// Every reader's file is new before this returns, whatever it returns. A call
/// that touches no record is not in ops.log, and nothing is written for it. The
/// account's lock is waited for until `end`.
fn asked_change(op: &str, caller: &UnixStream, end: Instant, name: &str, make: impl FnOnce(&mut dyn FnMut()) -> ask::Said) -> ask::Said {
    asked_switch(op, caller, end, name, true, make)
}

/// The same for a switch of the account, set to `on`. Off, it goes on in need of
/// repair too.
fn asked_switch(op: &str, caller: &UnixStream, end: Instant, name: &str, on: bool, make: impl FnOnce(&mut dyn FnMut()) -> ask::Said) -> ask::Said {
    let (t0, started, mut begun) = (Instant::now(), util::now_ns(), false);
    let ul = user_lock(name);
    let said = lock_behind(&ul, name, Some((caller, end))).map(|_u| {
        // What an earlier change left is finished or undone first.
        let left = !matches!(svc().area.read_intent(name), Ok(None));
        let ready = if on { steps::begin_request(&ctx(), name, false) } else { steps::begin_off(&ctx(), name) };
        let said = ready.map(|done| {
            done.iter().for_each(|d| recovered(d));
            make(&mut || {
                begun = true;
                log_start(op, name, started);
            })
        });
        if left || begun {
            refresh();
        }
        said.map(|said| if begun { ask::once_written(said, || are_told(name)) } else { said })
    });
    let said = said.flatten().unwrap_or_else(|e| ask::not_begun(op, name, &e));
    if begun {
        log_end(op, name, t0, started, &said.logged());
        let _ = hook_at(op, name, 1);
    }
    said
}

pub(crate) fn change(caller: &UnixStream, uid: u32, name: &str, want: &ask::Change) -> ask::Said {
    asked_change("change", caller, Instant::now() + CHECK_WAIT, name, |begin| ask::change(&ctx(), uid, name, want, begin))
}

/// `look` without a lock, so that an old press costs no try. What it refuses is
/// looked at again under the account's lock: whoever changed the account has then
/// written every reader's file too.
fn first_look(caller: &UnixStream, end: Instant, name: &str, look: impl Fn() -> Res<()>) -> Res<()> {
    look().or_else(|_| {
        let ul = user_lock(name);
        let _u = lock_behind(&ul, name, Some((caller, end)))?;
        look()
    })
}

/// A change of the caller's own account that their password allows. `look`: that it
/// may be, before a try is spent. `takes_key`: their recovery key does as well.
/// `make` is given what to call once it was found right, and before anything is
/// written.
fn own_change(op: &str, caller: &UnixStream, name: &str, mut own: ask::Own, takes_key: bool, look: impl Fn() -> Res<()>,
              make: impl FnOnce(&mut ask::Own, &mut dyn FnMut(), &mut dyn FnMut()) -> ask::Said) -> ask::Said {
    // Of all its waits together. A derivation that has begun is not cut.
    let end = Instant::now() + CHECK_WAIT;
    if let Err(e) = first_look(caller, end, name, look) {
        return ask::not_begun(op, name, &e);
    }
    let ticket = match tries::asked().enter(name, own.password.bytes(), end, &|| turns::hung_up(caller.as_raw_fd())) {
        Ok(ticket) => ticket,
        Err(tries::Refused::Early(seconds)) => return ask::Said::Early(seconds),
        Err(tries::Refused::Busy) => return ask::Said::Refused("busy"),
    };
    // No password has this form.
    if !takes_key && tries::is_recovery_key(own.password.bytes()) {
        return ask::Said::Wrong(ticket.finish(tries::Said::Wrong));
    }
    turns::checking(end);
    let mut ticket = Some(ticket);
    let said = asked_change(op, caller, end, name, |begin| {
        make(&mut own, &mut || {
            ticket.take().map(|t| t.finish(tries::Said::Right));
        }, begin)
    });
    match (said, ticket) {
        (ask::Said::Wrong(_), Some(ticket)) => ask::Said::Wrong(ticket.finish(tries::Said::Wrong)),
        (said, _) => said,
    }
}

/// One's own recovery key does in the place of a password that was forgotten.
pub(crate) fn set_password(caller: &UnixStream, uid: u32, name: &str, want: ask::SetPassword) -> ask::Said {
    let ask::SetPassword { own, mut new_password } = want;
    let revision = own.revision;
    own_change("set-password", caller, name, own, true, || ask::as_seen(&svc().area, uid, name, revision).map(drop),
               |own, proven, begin| ask::set_password(&ctx(), uid, name, own, &mut new_password, proven, begin))
}

/// Advanced protection of the caller's own account off.
pub(crate) fn unprotect(caller: &UnixStream, uid: u32, name: &str, own: ask::Own) -> ask::Said {
    let revision = own.revision;
    let look = || ask::may_be_unprotected(&ctx(), &ask::as_seen(&svc().area, uid, name, revision)?).map(drop);
    own_change("unprotect", caller, name, own, false, look,
               |own, proven, begin| ask::unprotect(&ctx(), uid, name, own, proven, begin))
}

/// The keys that wait for their `Confirm`: whose program asked, and the name of
/// the account that each will make.
static WAITING: Mutex<Vec<(u32, Option<String>)>> = Mutex::new(Vec::new());

/// The one that a person may have at a time, until it is dropped.
pub(crate) struct OneKey(u32);

impl Drop for OneKey {
    fn drop(&mut self) {
        WAITING.lock().unwrap_or_else(|e| e.into_inner()).retain(|(uid, _)| *uid != self.0);
    }
}

impl OneKey {
    /// `adds`: the name of a new account. No other may be made under it, since
    /// that would undo the one that waits.
    pub(crate) fn take(caller: &UnixStream, end: Instant, uid: u32, adds: Option<&str>) -> Res<OneKey> {
        loop {
            let mut all = WAITING.lock().unwrap_or_else(|e| e.into_inner());
            if !all.iter().any(|(who, _)| *who == uid) {
                if adds.is_some() && all.iter().any(|(_, name)| name.as_deref() == adds) {
                    return Err(ask::TAKEN.into());
                }
                all.push((uid, adds.map(String::from)));
                return Ok(OneKey(uid));
            }
            drop(all);
            // The one before may be on its way out: its page was closed.
            if turns::hung_up(caller.as_raw_fd()) || Instant::now() >= end {
                return Err(turns::BUSY.into());
            }
            std::thread::sleep(Duration::from_millis(10));
        }
    }
}

/// A new recovery key for the caller's own account, which counts at its `Confirm`.
/// Only the password itself will do: whoever has the old key could else have the
/// new one too. `protects`: advanced protection goes on with it.
pub(crate) fn new_recovery_key(caller: &UnixStream, uid: u32, name: &str, own: ask::Own, protects: bool) -> Result<ask::Waits, ask::Said> {
    let ask::Own { revision, mut password } = own;
    let op = if protects { "protect" } else { "new-recovery-key" };
    // Of all its waits together.
    let end = Instant::now() + CHECK_WAIT;
    let look = || match ask::as_seen(&svc().area, uid, name, revision)? {
        r if r.generation == people::REVISION_MAX => Err("there is no revision after this one".to_string()),
        r if protects => ask::may_be_protected(&r),
        _ => Ok(()),
    };
    first_look(caller, end, name, look).map_err(|e| ask::not_begun(op, name, &e))?;
    let one = OneKey::take(caller, end, uid, None).map_err(|e| ask::not_begun(op, name, &e))?;
    let made = std::cell::RefCell::new(None);
    let check = |name: &str, caller: &UnixStream, secret: &[u8]| {
        if tries::is_recovery_key(secret) {
            return Answer::Wrong(0);
        }
        check_password(name, caller, secret, end, look, |before, vk| {
            *made.borrow_mut() = Some((before, steps::NewKey::new(&vk)?));
            Ok(())
        })
    };
    said_of(check::counted(tries::asked(), name, caller, password.bytes(), end, check))?;
    let (before, (new, key)) = made.into_inner().ok_or(ask::Said::Refused("failed"))?;
    let confirm = move |caller: &UnixStream, end| {
        asked_change(op, caller, end, &before.user_name, |begin| ask::set_recovery_key(&ctx(), &before, new, protects, begin))
    };
    Ok(ask::Waits { key, confirm: Box::new(confirm), undo: Box::new(|_| {}), one })
}

/// An account added by the administrator `by`, which is there at its `Confirm`.
pub(crate) fn add(caller: &UnixStream, by: (u32, &str), password: signin::Password, mut new: ask::Add) -> Result<ask::Waits, ask::Said> {
    let op = "add";
    // Of all its waits together. A creation that has begun is not cut.
    let end = Instant::now() + CHECK_WAIT;
    let refused = |e: String| ask::not_begun(op, &new.name, &e);
    let look = || ask::may_be_added_by(&ctx(), by, &new.name, new.administrator);
    first_look(caller, end, &new.name, look).map_err(refused)?;
    let one = OneKey::take(caller, end, by.0, Some(&new.name)).map_err(refused)?;
    let opened = proven(caller, end, by.1, password, || still_administrator(by))?;
    let pair = pair::needed(opened, new.administrator).map_err(refused)?;
    let account = NewAccount { user: &new.name, uid: 0, real_name: &new.display_name, admin: new.administrator, by_another: true, pair: pair.as_ref(), language: None,
                               layout: None, variant: None, privacy: Default::default(), is_setup_due: true, size: 0, password: new.first_password.bytes() };
    let admins = || {
        let admins = admins_by(caller, end)?;
        give_copies(caller, end, pair.as_ref());
        Some(admins)
    };
    let Created { record, recovery_key: key, .. } = make_held(account, admins, look).map_err(refused)?;
    let (by, waits) = ((by.0, by.1.to_string()), record.clone());
    let confirm = move |caller: &UnixStream, end| {
        match confirm_made(&record, Some(caller), end, || still_administrator((by.0, &by.1))) {
            Ok(()) => ask::once_written(ask::Said::Confirmed(record.luks_uuid.clone(), record.generation), || are_told(&record.user_name)),
            Err(NotDone::Undone(e)) => ask::not_begun(op, &record.user_name, &e),
            Err(NotDone::Unknown(_)) => ask::Said::NotKnown,
        }
    };
    Ok(ask::Waits { key, confirm: Box::new(confirm), undo: Box::new(move |end| undo_made(&waits, end)), one })
}

/// The caller's own account removed, with everything in it. The caller, whose
/// session ends with this, is told as it begins, once all is looked at and with
/// the locks held; where they cannot be told, nothing is removed. None from then
/// on: only the logs say how it ended.
pub(crate) fn remove_own(caller: &mut UnixStream, uid: u32, name: &str, own: ask::Own) -> Option<ask::Said> {
    use ask::Said;
    let ask::Own { revision, password } = own;
    let op = "remove-own";
    // Of all its waits together.
    let end = Instant::now() + CHECK_WAIT;
    let look = |is_given| ask::may_be_removed(&ctx(), uid, name, revision, is_given);
    if let Err(e) = first_look(caller, end, name, || look(false)) {
        return Some(ask::not_begun(op, name, &e));
    }
    let pair = match proven(caller, end, name, password, || ask::as_seen(&svc().area, uid, name, revision).map(drop)) {
        // No fault with it keeps anybody from going.
        Ok(pair) => pair.unwrap_or_default(),
        Err(said) => return Some(said),
    };
    // The locks of `op_wipe`, in its order.
    let ul = user_lock(name);
    let Some(admins) = admins_by(caller, end) else { return Some(Said::Refused("busy")) };
    give_copies(caller, end, pair.as_ref());
    drop(pair);
    let hurry = turns::hurry(name);
    let Some(own) = slow::timed(USERS_LOCK, || lock_by(&ul, end, Some(caller))) else { return Some(Said::Refused("busy")) };
    // Also whether the wipe would refuse, which it could say to nobody later.
    if let Err(e) = with_user_locked(name, true, || look(true).and_then(|()| steps::to_wipe(&ctx(), name))) {
        return Some(ask::not_begun(op, name, &e));
    }
    if !ask::reply(caller, &Said::Begun) {
        return None;
    }
    let _ = logged(op, name, move || {
        let _held = (own, hurry, admins);
        with_user_locked(name, true, || wipe_locked(name, true))
    });
    None
}

/// The administrators' lock, waited for until `end`, and not once the caller has
/// gone.
fn admins_by(caller: &UnixStream, end: Instant) -> Option<std::sync::MutexGuard<'static, ()>> {
    slow::timed(ADMINS_LOCK, || lock_by(admin_lock(), end, Some(caller)))
}

/// The password of the account `name`, whose program calls, checked and counted,
/// or how the call ends. `look` is made under the account's lock.
///
/// An administrator's opens their copy of the administrators' pair too: given back
/// for what follows, and gone with that. A copy that does not open is none from then
/// on. Any other fault with it is the error of what needs it, and of nothing else.
fn proven(caller: &UnixStream, end: Instant, name: &str, mut password: signin::Password, look: impl Fn() -> Res<()>) -> Result<Res<Option<Pair>>, ask::Said> {
    let opened = std::cell::RefCell::new(Ok(None));
    let check = |name: &str, caller: &UnixStream, secret: &[u8]| check_password(name, caller, secret, end, &look, |rec, vk| {
        *opened.borrow_mut() = pair::open_or_end(&ctx(), &rec, &vk).inspect_err(|e| rouge_peer::log!("the administrators' pair, by {name:?}: {e}"));
        // Everybody's file goes by who has a copy.
        if rec.copy.is_some() && matches!(*opened.borrow(), Ok(None)) {
            refresh();
        }
        Ok(())
    });
    said_of(check::counted(tries::asked(), name, caller, password.bytes(), end, check))?;
    Ok(opened.into_inner())
}

/// A copy of the `pair` for every administrator who has none and can get one. The
/// caller holds the administrators' lock, and no account's.
fn give_copies(caller: &UnixStream, end: Instant, pair: Option<&Pair>) {
    let Some(pair) = pair else { return };
    let locked = |name: &str, f: &mut dyn FnMut()| {
        let ul = user_lock(name);
        let held = slow::timed(USERS_LOCK, || lock_by(&ul, end, Some(caller)));
        if held.is_some() {
            f();
        }
    };
    match pair::give_to_all(&ctx(), pair, &locked) {
        Ok(done) if done.is_empty() => {}
        Ok(done) => {
            done.iter().for_each(|d| rouge_peer::log!("{d}"));
            refresh();
        }
        Err(e) => rouge_peer::log!("the administrators' copies: {e}"),
    }
}

/// How the call ends whose password was checked so.
fn said_of(answer: Answer) -> Result<(), ask::Said> {
    use ask::Said;
    Err(match answer {
        Answer::Right => return Ok(()),
        Answer::Wrong(seconds) => Said::Wrong(seconds),
        Answer::Early(seconds) => Said::Early(seconds),
        Answer::Busy => Said::Refused("busy"),
        Answer::Unavailable(why @ ("memory" | "repair" | "changed" | "not_allowed")) => Said::Refused(why),
        Answer::Unavailable(why) if ask::word(why).is_some() => Said::Refused(why),
        Answer::Unavailable(_) => Said::Refused("failed"),
    })
}

/// `look` made again, as `first_look` does, with both locks held: whoever took the
/// caller's right, or removed the account, holds the administrators' until every
/// file is written, and whoever changed the account holds the account's. `name`:
/// what the account is called, once nobody can remove it.
fn second_look(caller: &UnixStream, end: Instant, name: impl FnOnce() -> Res<Option<String>>, look: impl FnOnce() -> Res<Record>) -> Res<Record> {
    let _admins = admins_by(caller, end).ok_or(turns::BUSY)?;
    let name = name()?;
    let ul = name.as_deref().map(user_lock);
    let _own = match (&ul, &name) {
        (Some(ul), Some(name)) => Some(lock_behind(ul, name, Some((caller, end)))?),
        _ => None,
    };
    look()
}

/// The first half of a call of the administrator `by` about another account:
/// `look` says which one it is and that it may be, then `by`'s password is
/// checked. No lock is held after it, so `look` is to be made again with both.
/// The account's name and the administrators' pair, or how the call ends.
fn asked_of(op: &str, caller: &UnixStream, end: Instant, by: (u32, &str), password: signin::Password, target: &ask::Target,
            look: impl Fn() -> Res<Record>) -> Result<(String, Res<Option<Pair>>), ask::Said> {
    let found = look().or_else(|e| match e.as_str() {
        // No lock makes another answer of it.
        ask::ITSELF => Err(e),
        _ => second_look(caller, end, || ask::name_of(&svc().area, target), &look),
    });
    let name = found.map_err(|e| ask::not_begun(op, by.1, &e))?.user_name;
    Ok((name, proven(caller, end, by.1, password, || still_administrator(by))?))
}

fn still_administrator(by: (u32, &str)) -> Res<()> {
    is_administrator(by.0, by.1)?.then_some(()).ok_or_else(|| ask::NOT_ALLOWED.to_string())
}

/// Another person's account removed by the administrator `by`. Once the locks are
/// held it is done whole, also where nobody is there any more to be told.
pub(crate) fn remove(caller: &UnixStream, by: (u32, &str), password: signin::Password, target: &ask::Target, signed_in: bool) -> ask::Said {
    use ask::Said;
    let op = "remove";
    // Of all its waits together.
    let end = Instant::now() + CHECK_WAIT;
    let look = |is_given| ask::may_be_removed_by(&ctx(), by, target, signed_in, state, is_given);
    let (name, pair) = match asked_of(op, caller, end, by, password, target, || look(false)) {
        Ok((name, pair)) => (name, pair.unwrap_or_default()),
        Err(said) => return said,
    };
    // The locks of `op_wipe`, in its order.
    let ul = user_lock(&name);
    let Some(admins) = admins_by(caller, end) else { return Said::Refused("busy") };
    give_copies(caller, end, pair.as_ref());
    drop(pair);
    let hurry = turns::hurry(&name);
    let Some(own) = slow::timed(USERS_LOCK, || lock_by(&ul, end, Some(caller))) else { return Said::Refused("busy") };
    let looked = with_user_locked(&name, true, || {
        let r = look(true)?;
        if r.user_name != name {
            return Err(ask::CHANGED.into());
        }
        steps::to_wipe(&ctx(), &name).map(|_| r)
    });
    let before = match looked {
        Ok(r) => r,
        Err(e) => return ask::not_begun(op, &name, &e),
    };
    // Under the account's lock, so nobody signs in to it from here on.
    let was_closed = matches!(folder::is_open(&name), Ok(false));
    let mut said = Said::Removed;
    let _ = logged(op, &name, || {
        let _held = (own, hurry, admins);
        let r = with_user_locked(&name, true, || wipe_locked(&name, true));
        if let Err(e) = &r {
            said = ask::removal_cut(&svc().area, &before, was_closed, &left_of(&name), e);
        }
        r
    });
    said
}

/// The right of an account given or taken by the administrator `by`, their own too.
pub(crate) fn set_administrator(caller: &UnixStream, by: (u32, &str), password: signin::Password, target: &ask::Target, administrator: bool) -> ask::Said {
    let op = "set-administrator";
    // Of all its waits together.
    let end = Instant::now() + CHECK_WAIT;
    let look = || ask::may_be_set_by(&ctx(), by, target, administrator, false);
    let (name, opened) = match asked_of(op, caller, end, by, password, target, look) {
        Ok(found) => found,
        Err(said) => return said,
    };
    let pair = match pair::needed(opened, administrator) {
        Ok(pair) => pair,
        Err(e) => return ask::not_begun(op, by.1, &e),
    };
    // The locks of `op_admin`, in its order.
    let Some(admins) = admins_by(caller, end) else { return ask::Said::Refused("busy") };
    give_copies(caller, end, pair.as_ref());
    let said = asked_change(op, caller, end, &name, |begin| {
        let said = ask::set_administrator(&ctx(), by, &name, target, administrator, pair.as_ref(), begin);
        area_key_in_open_folder(&name);
        said
    });
    drop(pair);
    drop(admins);
    // What an administrator is told of the disk's space is another file's.
    publish();
    said
}

/// A new password for another person from the administrator `by`, who gives their
/// own. Their recovery key does not do: what it opens has an entry in the list of
/// whose it is, and here there would be none.
pub(crate) fn reset_password(caller: &UnixStream, by: (u32, &str), mut password: signin::Password, target: &ask::Target, mut new: signin::Password) -> ask::Said {
    let op = "reset-password";
    // Of all its waits together. A derivation that has begun is not cut.
    let end = Instant::now() + CHECK_WAIT;
    if tries::is_recovery_key(password.bytes()) {
        return ask::Said::Wrong(0);
    }
    let (name, pair) = match asked_of(op, caller, end, by, password, target, || ask::may_be_reset_by(&ctx(), by, target)) {
        Ok(found) => found,
        Err(said) => return said,
    };
    let pair = match pair.and_then(|p| p.ok_or_else(|| ask::CHANGED.into())) {
        Ok(pair) => pair,
        Err(e) => return ask::not_begun(op, by.1, &e),
    };
    let Some(admins) = admins_by(caller, end) else { return ask::Said::Refused("busy") };
    give_copies(caller, end, Some(&pair));
    let said = asked_change(op, caller, end, &name, |begin| ask::reset_password(&ctx(), by, &name, target, &pair, &mut new, begin));
    drop(pair);
    drop(admins);
    said
}

/// The name of the account under whose lock alone a call is judged once more, with
/// `look` as the first judgement. An old press is refused there too. Only of an
/// account that there is not is the answer had with the administrators' lock:
/// whoever removed it holds that until every file is written.
fn whose_lock(caller: &UnixStream, end: Instant, name_of: impl Fn() -> Res<Option<String>>, look: impl Fn() -> Res<Record>) -> Res<String> {
    match look() {
        Ok(r) => Ok(r.user_name),
        Err(e) if e == ask::CHANGED => match name_of()? {
            Some(name) => Ok(name),
            None => second_look(caller, end, name_of, look).map(|r| r.user_name),
        },
        Err(e) => Err(e),
    }
}

/// The app data switch of an account set by `by`. Only the account's lock is held:
/// nobody becomes an administrator by it, and a removal can take minutes.
pub(crate) fn set_app_data_changes(caller: &UnixStream, by: (u32, &str), target: &ask::Target, on: bool) -> ask::Said {
    let op = "set-app-data-changes";
    // Of all its waits together.
    let end = Instant::now() + CHECK_WAIT;
    match whose_lock(caller, end, || ask::name_of(&svc().area, target), || ask::may_be_switched_by(&svc().area, by, target, on)) {
        Ok(name) => asked_switch(op, caller, end, &name, on, |begin| ask::set_app_data_changes(&ctx(), by, &name, target, on, begin)),
        Err(e) => ask::not_begun(op, by.1, &e),
    }
}

/// The same for `by`'s own, on, who is no administrator: the one who says yes at the
/// desktop's question switches it. Nothing is asked for an old press, or for what is
/// so already. With what a stop of the service waits for, until the call is answered.
pub(crate) fn show_own_app_data(caller: &UnixStream, by: (u32, &str), target: &ask::Target) -> (ask::Said, UnderWay<'static>) {
    let looked = ask::may_be_asked_for(&svc().area, by, target).map_err(|e| ask::not_begun("set-app-data-changes", by.1, &e));
    let asked = looked.and_then(|own| match own.app_data_changes {
        true => Err(ask::Said::Done(own.generation)),
        false => question::for_app_data(by.0, caller).map_err(ask::Said::Refused),
    });
    match asked {
        Ok(((uid, name), answering)) => (set_app_data_changes(caller, (uid, &name), target, true), answering),
        Err(said) => (said, under_way()),
    }
}

/// Dev mode of the caller's own account, an administrator's: `on` with their
/// password, else off. Off takes the account's lock alone, and nothing that was
/// forgotten or changed meanwhile keeps anybody from it.
pub(crate) fn set_dev_mode(caller: &UnixStream, uid: u32, name: &str, revision: u64, on: Option<signin::Password>) -> ask::Said {
    let op = "set-dev-mode";
    // Of all its waits together.
    let end = Instant::now() + CHECK_WAIT;
    let is_on = on.is_some();
    let mut admins = None;
    if let Some(password) = on {
        let look = || ask::may_set_dev_mode(&svc().area, uid, name, revision, true).map(drop);
        if let Err(e) = first_look(caller, end, name, look) {
            return ask::not_begun(op, name, &e);
        }
        let pair = match proven(caller, end, name, password, look) {
            // No fault with it keeps them from their own switch.
            Ok(pair) => pair.unwrap_or_default(),
            Err(said) => return said,
        };
        admins = admins_by(caller, end);
        if admins.is_none() {
            return ask::Said::Refused("busy");
        }
        give_copies(caller, end, pair.as_ref());
    }
    let said = asked_switch(op, caller, end, name, is_on, |begin| ask::set_dev_mode(&ctx(), uid, name, revision, is_on, begin));
    drop(admins);
    said
}

// --- what the sign-in screen's requests (greet.rs) ask of the service -------

/// A request made in the service itself, in the logs as one from the socket is.
fn logged(op: &str, user: &str, f: impl FnOnce() -> R) -> R {
    logged_since((Instant::now(), util::now_ns()), op, user, f)
}

/// The same for one whose waits, before it was sure to begin, count too.
fn logged_since((t0, started): (Instant, u128), op: &str, user: &str, f: impl FnOnce() -> R) -> R {
    let _answering = under_way();
    log_start(op, user, started);
    let r = f();
    let resp = match &r {
        Ok(v) => json!({"ok": true, "shrink": v["shrink"]}),
        Err(e) => json!({"ok": false, "error": e}),
    };
    if changes_answers(op, resp["ok"] == true) {
        slow::timed("telling the space", publish);
    }
    log_end(op, user, t0, started, &resp);
    r
}

/// The folder of `name` opened with the sign-in screen's password, as
/// signin.rs answers it. `caller`: a wait is given up once it has gone.
pub(crate) fn screen_signin(caller: Option<&UnixStream>, name: &str, pw: signin::Password) -> Value {
    if space::leaving(name) {
        return signin::refused("closing", "the account is being signed out");
    }
    if let Some(caller) = caller {
        serving(caller);
    }
    let r = logged("signin", name, || signin_with(name, pw, false, caller));
    let mut kind = answer_of(&r.as_ref().map(|_| ()).map_err(Clone::clone));
    // As the lock screen's check: where the password's slot is damaged, no
    // password is "wrong".
    if matches!(kind, Answer::Wrong(_)) {
        screen_locked(name, || {
            if steps::needs_repair(&ctx(), name) == Ok(true) {
                kind = Answer::Unavailable("repair");
            }
        });
    }
    let is_wrong = matches!(kind, Answer::Wrong(_));
    let mut said = signin::answered(r, kind);
    if let Some(set) = is_wrong.then(|| password_set(&svc().area, name)).flatten() {
        said[check::PASSWORD_SET] = set;
    }
    said
}

/// How the password that the account has now was set, for somebody who typed another
/// one: only where that was not with the one before.
fn password_set(area: &Area, name: &str) -> Option<Value> {
    let rec = area.read_record(name).ok().flatten()?;
    let events = area.events(name).inspect_err(|e| rouge_peer::log!("{e}")).ok()?;
    let event = events.of_password(&rec)?;
    let mut set = json!({"what": event.what, "time": event.time});
    if let Some(by) = &event.by {
        set["by"] = json!(by);
    }
    Some(set)
}

/// `f` with the account's lock held, waited for as long as a check waits.
pub(crate) fn screen_locked(name: &str, f: impl FnOnce()) -> bool {
    let ul = user_lock(name);
    let end = Instant::now() + CHECK_WAIT;
    let given_up = || Instant::now() >= end;
    let held = slow::timed(USERS_LOCK, || turns::behind_hurry(name, &given_up, || lock_by(&ul, end, None)));
    held.map(|_held| f()).is_some()
}

/// An account of an earlier layout, which this version does not open.
pub(crate) fn is_old_layout(name: &str) -> bool {
    record(name).is_ok_and(|r| r.is_old_layout())
}

/// Open and not closing. The caller holds the account's lock.
pub(crate) fn screen_stands(name: &str) -> bool {
    mounts::is_mounted(&folder::home_of(name)) && folder::is_closing(name) == Ok(false)
}

/// The count that this account's last sign-in was given.
pub(crate) fn screen_signins(name: &str) -> Option<u64> {
    svc().area.read_note(name).signin
}

/// A folder that a try opened and that did not end at a shown session: closed
/// again, the sign-in screen left where it is. Without giving space back: the
/// next try waits for this one, and the next sign-out does it. False where it
/// stays open. The caller holds the account's lock.
pub(crate) fn screen_signout(name: &str) -> bool {
    let r = logged("signout", name, || with_user_locked(name, true, || signout_locked(name, Duration::ZERO, false)));
    if let Err(e) = &r {
        rouge_peer::log!("greet: the sign-out of {name} after a sign-in that did not end: {e}");
    }
    r.is_ok()
}

/// The session of `name` was shown: the last sign-in is theirs, and what a
/// sign-out could not save has been said. `by_key`: it was made with the recovery
/// key. The caller holds the account's lock.
pub(crate) fn screen_shown(name: &str, by_key: bool) {
    let _ = with_user_locked(name, true, || {
        note_signin(name, by_key);
        Ok(Value::Null)
    });
}

pub(crate) fn screen_list() -> Value {
    dispatch(&json!({"op": "list"})).unwrap_or_else(|e| {
        rouge_peer::log!("greet: list: {e}");
        Value::Null
    })
}

/// The notes are changed under the account's lock, then this one: no sign-out
/// or wipe comes between a sign-in and its note. They are changed one at a time: the count of sign-ins is the greatest
/// of all of them and one.
fn notes_lock() -> &'static Mutex<()> {
    static L: Mutex<()> = Mutex::new(());
    &L
}

fn note_signin(name: &str, by_key: bool) {
    let area = &svc().area;
    // Whoever has the recovery key may be somebody else.
    if !by_key {
        match record(name).and_then(|r| area.change_events(name, |all| all.signed_in(&r))) {
            Ok(true) => tell_people(),
            Ok(false) => {}
            Err(e) => rouge_peer::log!("{name}: the sign-in, for what is new to its person: {e}"),
        }
    }
    let _l = notes_lock().lock().unwrap_or_else(|e| e.into_inner());
    let last = area.record_names().unwrap_or_default().iter().filter_map(|n| area.read_note(n).signin).max();
    let signin = Some(last.map_or(1, |n| n.saturating_add(1)));
    if let Err(e) = area.change_note(name, |n| (n.signin, n.unsaved) = (signin, false)) {
        rouge_peer::log!("{name}: the note of the sign-in: {e}");
    }
}

/// A sign-out could not save everything: said until this person's next
/// sign-in.
fn note_unsaved(name: &str) {
    let _l = notes_lock().lock().unwrap_or_else(|e| e.into_inner());
    let area = &svc().area;
    if let Err(e) = area.change_note(name, |n| n.unsaved = true) {
        rouge_peer::log!("{name}: the note of what was not saved: {e}");
    }
}

/// That a log of this person's folder was set aside (task T1621): kept until
/// a clean sign-out after it was told, so that it is said again after a crash.
fn note_lost(area: &Area, name: &str, lost: Option<bool>) {
    let _l = notes_lock().lock().unwrap_or_else(|e| e.into_inner());
    if let Err(e) = area.change_note(name, |n| n.lost = lost) {
        rouge_peer::log!("{name}: the note of the log set aside: {e}");
    }
}

/// The file the session reads, made at a sign-in from the note's `lost` and
/// from what this sign-in did (`set_aside`). Where the folder was `open`
/// already, a file that says so goes on saying it.
fn tell_session(dir: &Path, name: &str, (uid, gid): (u32, u32), lost: Option<bool>, set_aside: bool, open: bool) {
    let lost = set_aside || lost == Some(true) || open && answer::told(dir, uid);
    if let Err(e) = answer::tell(dir, uid, gid, lost) {
        rouge_peer::log!("{name}: the notice for the session: {e}");
    }
}

/// The session's files taken away: at a sign-out, a wipe and a creation.
fn forget_notice(name: &str, uid: u32) {
    for dir in [answer::NOTICES, answer::ANSWERS] {
        if let Err(e) = answer::forget(Path::new(dir), uid) {
            rouge_peer::log!("{name}: the notice for the session: {dir}: {e}");
        }
    }
}

/// The in-folder copy at sign-in (spec 26 section 3): a provisional record
/// gets its display name back from it; otherwise it is refreshed when it is
/// older. Best effort: a failure is reported, never fatal.
fn folder_copy(top: &Path, rec: &Record) -> Option<String> {
    let inside = folder::read_folder_copy(top);
    if rec.provisional {
        let r = match inside {
            Some(c) if c.uid == rec.uid && c.user_name == rec.user_name => {
                steps::settle_provisional(&ctx(), &rec.user_name, &c).map(|_| "display name taken from the folder".to_string())
            }
            _ => steps::settle_provisional(&ctx(), &rec.user_name, &rec).map(|_| "no copy in the folder".to_string()),
        };
        refresh();
        return Some(r.unwrap_or_else(|e| format!("could not settle the record: {e}")));
    }
    if inside.as_ref().map(|c| c.generation) != Some(rec.generation) {
        return Some(match folder::write_folder_copy(top, rec) {
            Ok(()) => "refreshed".to_string(),
            Err(e) => {
                rouge_peer::log!("{}: the in-folder copy: {e}", rec.user_name);
                format!("not refreshed: {e}")
            }
        });
    }
    None
}

fn way() -> area_key::Way<'static> {
    area_key::Way { image: Path::new(area_key::IMAGE), keeper: &area_key::keeper_key }
}

/// The key to the machine area in the folder of `name`, its top level mounted at
/// `top` (area_key.rs). The account's lock is held. Nothing here keeps anybody
/// out: what fails is said, and tried again at the next sign-in.
fn keep_area_key(top: &Path, name: &str) {
    use area_key::Found;
    let done = slow::timed("keeping the key to the machine area", || record(name).and_then(|r| way().upkeep(top, &r, &svc().key)));
    let wrong = match done {
        Ok(Found::Opens | Found::Nothing) => None,
        Ok(Found::Added) => {
            rouge_peer::log!("{name}: their key to the machine area was added");
            None
        }
        Ok(Found::Removed) => {
            rouge_peer::log!("{name}: no administrator; their key to the machine area is gone");
            None
        }
        Ok(Found::DoesNotOpen) => {
            rouge_peer::log!("{name}: the key in their folder does not open the machine area of this computer. It is not the area that the key was made for, and nothing was added to it (D110: it is not set aside yet)");
            Some("does_not_open")
        }
        Ok(Found::NoRoom) => {
            rouge_peer::log!("{name}: the machine area has no free key slot for another administrator");
            Some("no_room")
        }
        Ok(Found::NoArea) => {
            rouge_peer::log!("{name}: no machine area to keep a key to");
            return;
        }
        Err(e) => {
            rouge_peer::log!("{name}: their key to the machine area was not kept up: {e}");
            return;
        }
    };
    if let Err(e) = svc().area.change_note(name, |n| n.area_key = wrong.map(String::from)) {
        rouge_peer::log!("{name}: the note: {e}");
    }
}

/// The same for an account whose folder is open already: its top level is
/// mounted for the moment. The account's lock is held.
fn area_key_in_open_folder(name: &str) {
    if !matches!((folder::is_open(name), folder::is_closing(name)), (Ok(true), Ok(false))) {
        return;
    }
    let done = folder::mount_top(name).and_then(|top| {
        keep_area_key(&top, name);
        folder::unmount_top(name)
    });
    if let Err(e) = done {
        rouge_peer::log!("{name}: their key to the machine area: {e}");
    }
}

/// All the sign-out waits for the compositor's answer, the start of the unit
/// included (task T1223).
const ENDING_WAIT: Duration = Duration::from_secs(1);

/// Whether `runtime` (a person's XDG_RUNTIME_DIR) holds a socket at the
/// compositor's place. That a socket is there, not that a compositor
/// listens: one whose program is gone refuses the call at once, at the cost
/// of the unit's start. The folder is the person's to write: nothing in it is
/// opened for reading or connected to (O_PATH), no link is followed and no
/// mount entered, so no program of theirs can hold up or mislead the look.
fn has_session_socket(runtime: &str) -> bool {
    let Ok(dir) = sys::open_dir(runtime) else { return false };
    sys::open_beneath(dir.as_raw_fd(), "rouge-compositor/session", libc::O_PATH, sys::Beneath::SameMount)
        .and_then(|s| sys::fstat(s.as_raw_fd()))
        .is_ok_and(|st| st.st_mode & libc::S_IFMT == libc::S_IFSOCK)
}

/// The word before a sign-out: the person's compositor, if it listens, is
/// told that its session ends, so that it can note what is open (spec 34
/// section 5). The call is made by a unit that runs as the person
/// (own/rouge-accounts-ending@.service): the service connects to no socket
/// of theirs and reads nothing from one. Never more than ENDING_WAIT, and
/// the sign-out goes on whatever comes.
fn tell_compositor(uid: u32) {
    if !has_session_socket(&format!("/run/user/{uid}")) {
        return;
    }
    let unit = format!("rouge-accounts-ending@{uid}.service");
    match util::run("systemctl", &["start", &unit], &[], ENDING_WAIT) {
        Ok(o) if o.code == 0 => {}
        Ok(o) => rouge_peer::log!("uid {uid}: the compositor was not told of the sign-out: {}", o.text()),
        Err(e) => rouge_peer::log!("uid {uid}: the compositor was not told of the sign-out: {e}"),
    }
}

/// How long a sign-out waits for the service manager to take the order below.
const SESSION_STOP_WAIT: Duration = Duration::from_secs(5);

/// Order the stop of the unit that runs the person's compositor, before the
/// first program is ended: a compositor that the ending kills would otherwise
/// be started again by its unit, in a new login session (task T1317). Not
/// waited for: a unit that is stopping is not restarted, and
/// `procs::end_programs` then ends the compositor with everything else, all
/// at once and after the same grace as before. Waited for, a sign-out took
/// as long as the compositor takes to end by itself, with its own wait for
/// the desktop's parts. A unit that is not there is not an error, and the
/// sign-out goes on whatever comes.
fn stop_session(name: &str) {
    let unit = format!("rouge-session@{name}.service");
    match util::run("systemctl", &["stop", "--no-block", &unit], &[], SESSION_STOP_WAIT) {
        // 5: there is no such unit (an image without a session).
        Ok(o) if o.code == 0 || o.code == 5 => {}
        Ok(o) => rouge_peer::log!("{name}: the session's unit was not stopped: {}", o.text()),
        Err(e) => rouge_peer::log!("{name}: the session's unit was not stopped: {e}"),
    }
}

/// The note of `name`'s terminal goes once their session's unit has ended. A
/// unit still going is taken for terminal 8 without it; the note then stays,
/// and the next sign-in writes it anew.
fn forget_terminal(name: &str) {
    let unit = format!("rouge-session@{name}.service");
    let state = util::run("systemctl", &["show", "-P", "ActiveState", &unit], &[], std::time::Duration::from_secs(5));
    if state.is_ok_and(|o| o.code == 0 && has_ended(o.stdout.trim())) {
        let _ = std::fs::remove_file(format!("{SESSION_RUN}/{name}.tty"));
    }
}

fn has_ended(state: &str) -> bool {
    matches!(state, "inactive" | "failed")
}

/// Where a session's unit finds its permission to open (greet.rs), and
/// rouge-screen who is being signed out.
pub(crate) const SESSION_RUN: &str = "/run/rouge-session";

/// The word that `name` is being signed out, as long as it is held: its
/// session, still running, is then no reason to keep the sign-in screen back.
/// Held only while the account reads "closing", in which it can have no new one.
struct Leaving(String);

impl Leaving {
    fn say(name: &str) -> Leaving {
        let path = format!("{SESSION_RUN}/{name}.leaving");
        if let Err(e) = std::fs::create_dir_all(SESSION_RUN).and_then(|()| std::fs::write(&path, "")) {
            rouge_peer::log!("{name}: {path}: {e}");
        }
        Leaving(path)
    }
}

impl Drop for Leaving {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

/// What a run of the service that ended under a sign-out left said.
fn forget_leaving() {
    for f in std::fs::read_dir(SESSION_RUN).into_iter().flatten().flatten() {
        if f.path().extension().is_some_and(|e| e == "leaving") {
            let _ = std::fs::remove_file(f.path());
        }
    }
}

/// All a sign-out waits for the sign-in screen to be in front (task T1306).
const SCREEN_WAIT: Duration = Duration::from_secs(2);

/// The sign-in screen forward, before the person's session starts to go. The
/// rules are rouge-screen's, not ours: we start it and wait a little. It goes
/// on by itself past that, and the sign-out goes on whatever comes.
fn show_screen(name: &str) {
    let unit = format!("rouge-screen@{name}.service");
    match util::run("systemctl", &["start", &unit], &[], SCREEN_WAIT) {
        // 5: there is no such unit (an image without the sign-in screen).
        Ok(o) if o.code == 0 || o.code == 5 => {}
        Ok(o) => rouge_peer::log!("{name}: the sign-in screen was not brought forward: {}", o.text()),
        Err(e) => rouge_peer::log!("{name}: the sign-in screen was not waited for: {e}"),
    }
}

/// `budget`: the time for what the folder gives back (`space::sign_out`).
/// `asked`: a person asked for it, of their own account or, for a removal, of
/// another's: the sign-in screen is asked to come. It does only where this
/// session is the one in front (rouge-screen). Not for every account at once, nor
/// for root's wipe.
fn signout_locked(name: &str, budget: std::time::Duration, asked: bool) -> R {
    let t0 = Instant::now();
    if !folder::is_open(name)? {
        return Ok(json!({"already": true}));
    }
    // Shown as "closing" from here until it is closed, or watched again.
    let leaving = space::Moving::begin(name, true);
    // A record that cannot be read does not keep the folder open (review 5,
    // F7): the folder's top says whose it is (home.rs).
    let uid = match record(name) {
        Ok(r) => r.uid,
        Err(e) => {
            rouge_peer::log!("{name}: signing out without a readable record ({e})");
            home::person_of(&folder::home_of(name)).map_err(|m| format!("{e}; and the folder's owner: {m}"))?
        }
    };
    // Before anything is asked of their programs: what the memory guard
    // paused of them goes on.
    memory_guard::release(uid);
    // The sign-in screen in front before the session starts to go: no bare
    // terminal between it and the next one.
    let said = asked.then(|| Leaving::say(name));
    if asked {
        show_screen(name);
    }
    let tt = Instant::now();
    tell_compositor(uid);
    let told = tt.elapsed().as_secs_f64();
    stop_session(name);
    let te = Instant::now();
    let signalled = procs::end_programs(procs::Ids { uid, sub: subid::range(uid) })?;
    let ended = te.elapsed().as_secs_f64();
    // Space and close, in the order of `space::sign_out` (spec 26 sections
    // 6.6 and 10): forgotten; the folder's lock; the flush; what the folder
    // gives back, only if all that was clean; the service's descriptor dropped;
    // then the unmount. If that fails with the folder still mounted here
    // and no close begun, it is registered again as it was before the
    // error is returned (review 6, item 4).
    let ts = Instant::now();
    let (shrink, closed) = slow::timed("closing the folder", || {
        space::sign_out(name, budget, || HOOK.at("signout-space", name, 1))
    });
    let t1 = Instant::now();
    let closed = closed.and_then(|c| match folder::is_open(name) {
        Ok(false) => Ok(c),
        Ok(true) => Err(format!("{name} is still open after sign-out")),
        Err(e) => Err(e),
    });
    let c = match closed {
        Ok(c) => c,
        Err(e) => return Err(readopt_after(name, e)),
    };
    // Noted while the account still reads "closing": who sees it closed sees
    // the note too.
    if c.data_may_be_lost {
        note_unsaved(name);
    }
    // The session is over, and what it was told with it.
    forget_notice(name, uid);
    forget_terminal(name);
    drop(said);
    drop(leaving);
    let image_allocated = svc().disk.image(name).map(|f| space::allocated_bytes(&f)).ok();
    // What it gave back goes to the folders still open at the space manager's
    // next pass.
    // The close's own time: the close without the shrink inside it.
    let closing = ((t1 - ts).as_secs_f64() - shrink["seconds"].as_f64().unwrap_or(0.0)).max(0.0);
    if let Some(r) = &c.retired {
        rouge_peer::log!("{name:?}: signed out; the mapping was still held ({}) and is retired as {r}", c.holders.as_deref().unwrap_or("-"));
    }
    // Writes since the folder's last commit may be lost (review N1): only
    // when something still held the folder and its flush stopped making
    // progress or could not run. Said loudly: `outcome` and a warning in the
    // reply (the client exits 3 and prints it); `close` has logged it in the
    // operations log. A socket client must read `outcome`, not `ok` alone
    // (review L-3).
    let warning = c.data_may_be_lost.then(|| {
        format!("{name}: signed out, but its last writes may not have been saved (the folder was still held by other processes, or its partition is full or failing)")
    });
    let outcome = if c.data_may_be_lost { "closed_data_may_be_lost" } else { "closed" };
    Ok(json!({"already": false, "outcome": outcome, "told_seconds": told, "end_programs_seconds": ended, "processes_signalled": signalled,
              "space_seconds": (t1 - ts).as_secs_f64(), "deactivate_seconds": closing,
              "seconds": t0.elapsed().as_secs_f64(),
              "shrink": shrink, "image_allocated": image_allocated,
              "shut_down": c.shut_down, "flushed": c.flushed, "data_may_be_lost": c.data_may_be_lost, "warning": warning,
              "flush_error": c.flush_error, "not_shut_down": c.not_shut_down, "detached": c.detached, "retired": c.retired, "holders": c.holders}))
}

/// Whether a sign-out went on from the first cut, which moves nothing, to move
/// a part of the folder, or tried to: `shrink`, as `space::give_back` fills it.
fn moved(shrink: &Value) -> bool {
    let tried = shrink["stopped"].as_str().is_some_and(|why| why != space::OUT_OF_TIME);
    shrink["cut"].is_u64() && (shrink["moved"].is_u64() || tried)
}

/// A failed sign-out's error, after the folder, if it is still mounted
/// here, no longer watched and no close of it has begun (no closing mark:
/// a close cut short is finished by the next sign-in or the start-up, never
/// re-adopted, review 3, F3), was registered again as it was (`rewatch`);
/// if that could not be done now, said in the error, and retried by the
/// space manager's loop (spec 26 section 10).
fn readopt_after(name: &str, e: String) -> String {
    if !mounts::is_mounted(&folder::home_of(name)) || space::is_registered(name) || folder::is_closing(name).unwrap_or(true) {
        return e;
    }
    // Registered again as it was: no walk of the image, no allocation, no
    // sync, so the failure stays bounded (review 6, item 4). The caller
    // holds the user's lock.
    match HOOK.at("signout-space", name, 2).and_then(|_| svc().disk.image(name)).and_then(|f| space::rewatch(name, f, space::FOLDER_WAIT)) {
        Ok(()) => {
            rouge_peer::log!("{name}: the sign-out failed ({e}); the folder stays open and is watched again");
            e
        }
        Err(a) => {
            rouge_peer::log!("{name}: the sign-out failed ({e}), and the open folder could not be watched again now: {a}");
            space::rewatch_later(name);
            format!("{e}; the folder stays open and is not watched yet ({a}): the space manager tries again")
        }
    }
}

/// The space manager's retry of `rewatch` (no wait: it holds no lock, and
/// takes the user's lock only if it is free).
fn rewatch_again(name: &str, adopting: bool) -> Res<bool> {
    let ul = user_lock(name);
    let Ok(_u) = ul.try_lock() else { return Ok(false) };
    if !mounts::is_mounted(&folder::home_of(name)) || space::is_registered(name) || folder::is_closing(name).unwrap_or(true) {
        return Ok(true);
    }
    if !adopting {
        space::rewatch(name, svc().disk.image(name)?, std::time::Duration::ZERO)?;
        return Ok(true);
    }
    // As at the start-up. Here a program of the service's own, for another
    // request, can be in the group too: then at the next tick.
    if !others_in_cgroup()?.is_empty() {
        return Ok(false);
    }
    match adopt(name) {
        Err(e) if space::passes(&e) => return Ok(false),
        Err(e) => rouge_peer::log!("{name}: open, not watched for space: {e}"),
        Ok(n) => rouge_peer::log!("{name}: open, watched for space ({} MiB allocated)", n >> 20),
    }
    Ok(true)
}

/// The open folder of `name`, if it is not watched: every block of its file
/// system allocated, then watched (`space::adopt`: the folder's lock, then
/// the space lock, each waited for at most `space::FOLDER_WAIT`).
fn adopt(name: &str) -> Res<u64> {
    let image = svc().disk.image(name)?;
    space::adopt(name, image)
}

fn op_signout(req: &Value) -> R {
    let name = user_of(req)?;
    signout_hurried(name, space::settings().shrink_budget, true)
}

/// A sign-out under the account's lock. Here and in a wipe: the account's
/// password checks that wait for their turn go first, since its lock is
/// waited for.
fn signout_hurried(name: &str, budget: std::time::Duration, asked: bool) -> R {
    let _hurry = turns::hurry(name);
    // Despite NeedsRepair: such a user may be signed in with the recovery key
    // (crash re-check, finding 4).
    with_user_as(name, true, || {
        let told = record(name).is_ok_and(|r| answer::told(Path::new(answer::NOTICES), r.uid));
        let v = signout_locked(name, budget, asked)?;
        // Signed out in order after a session that had it to read. Not so a
        // try of the sign-in screen taken back (`screen_signout`), which
        // showed nothing.
        if told && v["outcome"] == "closed" {
            note_lost(&svc().area, name, Some(false));
        }
        Ok(v)
    })
}

fn op_signout_all(_req: &Value) -> R {
    // All at once, each under its own lock (review N6): the slowest user,
    // not their sum, bounds the service's stop.
    // Every open folder too, whether or not its record can be read (review
    // 5, F7).
    let mut users: Vec<String> = svc().area.records()?.into_iter().map(|r| r.user_name).collect();
    if let Ok(rd) = std::fs::read_dir(folder::IMAGES) {
        for e in rd.flatten() {
            let n = e.file_name().to_string_lossy().into_owned();
            if let Some(u) = n.strip_suffix(".home") {
                if !users.iter().any(|x| x == u) && crate::util::valid_name(u) && folder::is_open(u).unwrap_or(true) {
                    users.push(u.to_string());
                }
            }
        }
    }
    let budget = space::settings().shrink_budget.min(space::SIGNOUT_ALL_BUDGET);
    let (results, threads): (Vec<(String, R)>, Vec<(std::time::Duration, slow::Steps)>) = std::thread::scope(|sc| {
        let hs: Vec<_> = users
            .iter()
            .map(|u| {
                let job = move || {
                    let t0 = Instant::now();
                    let r = signout_hurried(u, budget, false);
                    (r, (t0.elapsed(), slow::taken()))
                };
                (u.clone(), std::thread::Builder::new().spawn_scoped(sc, job))
            })
            .collect();
        hs.into_iter()
            .map(|(u, h)| {
                let (r, took) = match h {
                    Ok(h) => h.join().unwrap_or_else(|_| (Err("the sign-out panicked".into()), Default::default())),
                    // No thread: done here, in turn.
                    Err(_) => (signout_hurried(&u, budget, false), Default::default()),
                };
                ((u, r), took)
            })
            .unzip()
    });
    slow::waited(threads);
    let (mut out, mut failed, mut lost) = (Vec::new(), Vec::new(), Vec::new());
    for (u, r) in results {
        match r {
            Ok(v) if v["already"] == json!(true) => {}
            Ok(v) => {
                if v["data_may_be_lost"] == json!(true) {
                    lost.push(u.clone());
                }
                out.push(u);
            }
            Err(e) => failed.push(format!("{u}: {e}")),
        }
    }
    if !failed.is_empty() {
        return Err(format!("could not sign out: {failed:?} (signed out: {out:?}; data may be lost: {lost:?})"));
    }
    let warning = (!lost.is_empty()).then(|| format!("signed out, but the last writes of {lost:?} may not have been saved"));
    Ok(json!({"signed_out": out, "data_may_be_lost": !lost.is_empty(), "lost": lost, "warning": warning}))
}

fn op_passwd(req: &Value) -> R {
    let name = user_of(req)?;
    let old = password(req, "password")?;
    let new = new_password(req, "new_password")?;
    with_password_user(name, false, None, || {
        let t0 = Instant::now();
        steps::passwd(&ctx(), name, old.bytes(), new.bytes())?;
        Ok(json!({"seconds": t0.elapsed().as_secs_f64(), "signed_in": folder::is_open(name).ok()}))
    })
}

/// NeedsRepair's way out: the recovery key and a new password (spec 26
/// section 6.1). Root only, like every operation but sign-in.
fn op_repair(req: &Value) -> R {
    let name = user_of(req)?;
    let rk = password(req, "recovery_key")?;
    let new = new_password(req, "new_password")?;
    with_password_user(name, true, None, || {
        let t0 = Instant::now();
        steps::repair(&ctx(), name, rk.bytes(), new.bytes())?;
        Ok(json!({"seconds": t0.elapsed().as_secs_f64(), "signed_in": folder::is_open(name).ok()}))
    })
}

fn op_update(req: &Value) -> R {
    let name = user_of(req)?;
    let real = need(req, "real_name")?.to_string();
    if !crate::record::valid_real_name(&real) {
        return Err("a display name is at most 256 characters, with no control character and no colon".into());
    }
    with_user(name, || {
        let t0 = Instant::now();
        let r = steps::update(&ctx(), name, |r| r.real_name = real)?;
        Ok(json!({"seconds": t0.elapsed().as_secs_f64(), "signed_in": folder::is_open(name).ok(), "generation": r.generation}))
    })
}

fn op_admin(req: &Value) -> R {
    let name = user_of(req)?;
    let on = req.get("admin").and_then(Value::as_bool).ok_or("missing \"admin\" (true or false)")?;
    let _a = slow::lock(ADMINS_LOCK, admin_lock());
    with_user(name, || {
        let rec = record(name)?;
        if rec.admin == on {
            return Ok(json!({"changed": false, "admin": on}));
        }
        if !on && !ask::has_another_administrator(&svc().area, name)? {
            return Err(format!("{name} is the last administrator; make another account an administrator first (D131)"));
        }
        let t0 = Instant::now();
        let mut after = rec;
        pair::set_right(&mut after, on, None)?;
        steps::update(&ctx(), name, |r| *r = after)?;
        area_key_in_open_folder(name);
        Ok(json!({"changed": true, "admin": on, "seconds": t0.elapsed().as_secs_f64()}))
    })
}

fn op_wipe(req: &Value) -> R {
    let name = user_of(req)?;
    let _a = slow::lock(ADMINS_LOCK, admin_lock());
    let _hurry = turns::hurry(name);
    with_user_as(name, true, || {
        // A record that cannot be read is no account (nothing signs in with
        // it): it is wiped as it is.
        match svc().area.read_record(name) {
            Ok(Some(rec)) => {
                if rec.admin && !ask::has_another_administrator(&svc().area, name)? {
                    return Err(format!("{name} is the last administrator and cannot be wiped until another account is an administrator (D131)"));
                }
            }
            Ok(None) if !steps::is_only_a_change(&ctx(), name)? => {
                record(name)?;
            }
            Ok(None) => {}
            // Its administrator flag from the signed header copy, for the
            // same check (D131); with no header copy, it is no
            // administrator anyone can use. An image that cannot be read
            // refuses the wipe, to be retried (final review, L1).
            Err(e) => {
                rouge_peer::log!("{name:?}: wiping a record that cannot be read: {e}");
                if steps::unreadable_is_admin(&ctx(), name)? && !ask::has_another_administrator(&svc().area, name)? {
                    return Err(format!("{name} is the last administrator and cannot be wiped until another account is an administrator (D131)"));
                }
            }
        }
        wipe_locked(name, false)
    })
}

/// What is left of the account `name` after its wipe. The mapping is asked of the
/// kernel, not of /dev/mapper (udev's links can lag a retired mapping's rename).
fn left_of(name: &str) -> Vec<String> {
    steps::left(&svc().area, name, folder::live_mapping(name), svc().disk.exists(name))
}

/// The wipe itself, under the administrators' lock and the account's. `asked`: as
/// in `signout_locked`.
fn wipe_locked(name: &str, asked: bool) -> R {
    let t0 = Instant::now();
    let mut shrink = Value::Null;
    // On their way out until nothing of them is left, not only until the folder
    // is closed.
    let _leaving = space::Moving::begin(name, true);
    if folder::is_open(name)? {
        // No time to give anything back: the image goes next.
        shrink = signout_locked(name, std::time::Duration::ZERO, asked)?["shrink"].take();
    }
    // Signed out, and nothing written down of the removal.
    HOOK.at("wipe", name, 0)?;
    let erased = slow::timed("removing the folder", || steps::wipe(&ctx(), name))?;
    let left = left_of(name);
    if !left.is_empty() {
        return Err(format!("{name}: still present after removal: {left:?}"));
    }
    Ok(json!({"erased_keyslots": erased, "shrink": shrink, "seconds": t0.elapsed().as_secs_f64()}))
}

/// Whether there is an account of this name.
pub fn is_account(name: &str) -> bool {
    record(name).is_ok()
}

/// The account's folder, in one word, for `status` and `list`: "inactive"
/// (closed, its key gone), "opening", "active", "closing" (on its way out: a
/// sign-out from its first step to its last, or a close that was cut short) or
/// "unknown". The sign-out is asked for first: one that ends between two of
/// these questions then reads as "closing" or as closed.
pub fn state(name: &str) -> &'static str {
    if space::leaving(name) {
        return "closing";
    }
    let (Ok(closing), Ok(open)) = (folder::is_closing_if_known(name), folder::is_open(name)) else { return "unknown" };
    if closing {
        "closing"
    } else if mounts::is_mounted(&folder::home_of(name)) {
        "active"
    } else if open {
        "opening"
    } else {
        "inactive"
    }
}

fn op_status(req: &Value) -> R {
    let name = user_of(req)?;
    let rec = record(name)?;
    // Read under the user's lock, if it is free (a password change holds it
    // for seconds): null when it is not.
    // What reads the folder (its root's entries, whether it is locked) only
    // under the user's lock, tried: no sign-out can be closing it meanwhile
    // (review 5, F2). Null when the lock is busy.
    let ul = user_lock(name);
    let home = folder::home_of(name);
    let mounted = mounts::is_mounted(&home);
    let (needs_repair, locked, root) = match ul.try_lock() {
        Ok(_g) => (
            match steps::needs_repair(&ctx(), name) {
                Ok(b) => json!(b),
                Err(e) => json!(format!("unknown: {e}")),
            },
            json!(home::locked(&home)),
            if mounts::is_mounted(&home) { json!(mounts::root_entries(&home)) } else { json!(null) },
        ),
        Err(_) => (Value::Null, Value::Null, Value::Null),
    };
    Ok(json!({"user": name, "state": state(name), "uid": rec.uid, "admin": rec.admin, "real_name": rec.real_name,
              "provisional": rec.provisional, "mounted": mounted, "locked": locked,
              "dm_open": folder::live_mapping(name).map(|m| json!(m.is_some())).unwrap_or_else(|e| json!(format!("unknown: {e}"))), "image": format!("{}/{name}.home", folder::IMAGES),
              "keys": rec.keys.iter().map(|k| json!({"slot": k.slot, "kind": k.kind})).collect::<Vec<_>>(),
              "generation": rec.generation, "needs_repair": needs_repair,
              "space": space::report_with(true, Some(name))["open"].get(name).cloned().unwrap_or(Value::Null),
              "root": root}))
}

fn op_list(_req: &Value) -> R {
    let v: Vec<Value> = svc()
        .area
        .records()?
        .iter()
        .map(|r| {
            let note = svc().area.read_note(&r.user_name);
            json!({"user": r.user_name, "state": state(&r.user_name), "admin": r.admin,
                   "real_name": r.real_name, "provisional": r.provisional, "old_layout": r.is_old_layout(),
                   "last_signin": note.signin, "unsaved": note.unsaved, "area_key": note.area_key})
        })
        .collect();
    Ok(json!({"users": v}))
}

/// Processes other than this one in the service's own cgroup.
fn others_in_cgroup() -> Res<Vec<u32>> {
    let cg = std::fs::read_to_string("/proc/self/cgroup").map_err(|e| format!("/proc/self/cgroup: {e}"))?;
    let path = cg.lines().find_map(|l| l.strip_prefix("0::")).ok_or("the service's cgroup: not on cgroup v2")?;
    let procs = format!("/sys/fs/cgroup{}/cgroup.procs", path.trim());
    let me = std::process::id();
    Ok(std::fs::read_to_string(&procs)
        .map_err(|e| format!("{procs}: {e}"))?
        .lines()
        .filter_map(|l| l.trim().parse().ok())
        .filter(|p| *p != me)
        .collect())
}

/// The files that tell each signed-in account where the disk's space is
/// (answer.rs). Under one lock, so that an older reading never replaces a
/// newer one.
static ANSWERS: Mutex<Option<answer::Files>> = Mutex::new(None);

/// Milliseconds since the computer started, sleep included.
fn boot_ms() -> u64 {
    let mut t = libc::timespec { tv_sec: 0, tv_nsec: 0 };
    // SAFETY: the kernel fills the struct.
    unsafe { libc::clock_gettime(libc::CLOCK_BOOTTIME, &mut t) };
    t.tv_sec as u64 * 1000 + t.tv_nsec as u64 / 1_000_000
}

/// The space loop's writing, which commits first: a commit takes as long as
/// the disk does, so it is made before the files' lock is taken, and only here.
/// A request never waits for one.
fn commit_and_publish() {
    // A commit that failed leaves the figures marked as lacking a change.
    let _ = space::commit_changes();
    publish();
    keyboards_again();
}

/// Read the accounts and the disk's space, and write what changed for each
/// signed-in account. The caller holds no lock of a folder. It does not commit:
/// where the partition lacks a change, "system" and "shared" say "busy" until
/// the loop's next pass.
fn publish() {
    tell_people();
    let mut files = ANSWERS.lock().unwrap_or_else(|e| e.into_inner());
    let Some(files) = files.as_mut() else { return };
    // Read from the area each time: a role or an account just changed is in it.
    let (names, known) = match svc().area.record_names() {
        Ok(names) => {
            let (names, known) = listed(names, |n| svc().area.read_record(n).ok().flatten());
            (Some(names), known)
        }
        Err(_) => (None, svc().snap.read().unwrap_or_else(|e| e.into_inner()).clone()),
    };
    let readers: Vec<answer::Reader> = known
        .iter()
        .filter(|r| state(&r.user_name) == "active")
        .map(|r| answer::Reader { uid: r.uid, gid: r.gid, name: r.user_name.clone(), admin: r.admin })
        .collect();
    // Before the reading: a file says no later than its figures.
    let taken = boot_ms() / 1000;
    let (((lacking, partition), images), moved) = answer::steady(&space::changes, || {
        let images = names.as_ref().and_then(|names| {
            answer::images(Path::new(folder::IMAGES), names, &mut folder_now)
                .map_err(|e| rouge_peer::log!("space: the folder files: {e}"))
                .ok()
        });
        (space::partition_as_is(), images)
    });
    let partition = partition.ok();
    let kept = partition.map_or(0, |p| space::Floor::now(p.0).kept());
    files.write(&answer::Reading { partition, kept, images, moved: moved || lacking }, &readers, taken);
}

/// The accounts' names and the records that could be read. A folder is its
/// account's by the name: one record that cannot be read does not make its
/// folder nobody's. That account reads no file; the record is logged where
/// records are served.
fn listed<R>(names: Vec<String>, read: impl FnMut(&String) -> Option<R>) -> (Vec<String>, Vec<R>) {
    let known = names.iter().filter_map(read).collect();
    (names, known)
}

/// The folder of `name`, waited for until `until` at most: a step that holds it
/// says "busy".
fn folder_now(name: &str, until: Instant) -> answer::Now {
    if !space::leaving(name) {
        match space::inside(name, until.saturating_duration_since(Instant::now())) {
            Some(space::Inside::Read { holds, stuck: true, .. }) => return answer::Now::Stuck { holds },
            Some(space::Inside::Read { holds, free, .. }) => return answer::Now::Open { holds, free },
            Some(space::Inside::Busy) => return answer::Now::Busy,
            Some(space::Inside::Unread) => return answer::Now::Unread,
            None => {}
        }
    }
    if state(name) == "inactive" { answer::Now::Closed } else { answer::Now::Busy }
}

/// Whether the files are written anew before this request is answered: who is
/// signed in, an account or a role may have changed. A sign-in or creation that
/// failed has changed nothing; a sign-out or a wipe that failed may have, and
/// so may a change of role, which the next look at the account finishes.
fn changes_answers(op: &str, ok: bool) -> bool {
    matches!(op, "signout" | "signout-all" | "wipe" | "remove-own" | "remove" | "admin" | "reconcile") || (ok && matches!(op, "signin" | "create" | "confirm"))
}

/// `f` with the lock of the account `name` held.
fn locked(name: &str, f: &mut dyn FnMut()) {
    let ul = user_lock(name);
    let _u = slow::lock(USERS_LOCK, &ul);
    f();
}

/// Spec 26 section 6.7: bring the machine to a known state.
fn reconcile() -> R {
    let kernel = |name: &str, done: &mut Vec<String>| {
        // Each step only if the one before it succeeded (review 5, F6).
        match folder::clear_stale(name) {
            Ok(true) => done.push(format!("{name}: closed a device left open")),
            Ok(false) => {}
            Err(e) => return done.push(format!("{name}: could not close a device left open: {e}")),
        }
        let home = folder::home_of(name);
        if mounts::is_mounted(&home) && !home::locked(&home) {
            let person = record(name).ok().map(|r| (r.uid, r.gid));
            match home::ensure_mounted(&home, person) {
                Ok(()) => done.push(format!("{name}: locked")),
                Err(e) => return done.push(format!("{name}: could not lock: {e}")),
            }
        }
        // An open folder (the service was restarted): watched again, and
        // every block of its file system allocated (a sign-out cut after
        // a restart). Never one whose close
        // was begun and could not be finished (review 4, finding 5):
        // `adopt` refuses it, and it is left to the next sign-in or start-up.
        if mounts::is_mounted(&home) && !space::is_registered(name) && !folder::is_closing(name).unwrap_or(true) {
            // A sign-in cut between its attach and its unmount of the
            // stage: the stage's mount goes first (review 6, item 8).
            match folder::unmount_stage_left(name) {
                Ok(true) => done.push(format!("{name}: unmounted the stage left mounted")),
                Ok(false) => {}
                Err(e) => return done.push(format!("{name}: the stage left mounted: {e}")),
            }
            // A program of an earlier run of the service still alive in
            // its cgroup (it should have been ended with it) could resize
            // the folder under the rule's back: not watched until it is
            // gone (review 6, A3). That is the only way one could act later:
            // systemd ends the whole group before it starts the service again
            // (`KillMode=control-group`), a killed program makes no further
            // call, and one whose call has not ended in the kernel stays in
            // the group, and is seen here.
            match others_in_cgroup() {
                Ok(v) if v.is_empty() => {}
                Ok(v) => {
                    space::adopt_later(name);
                    return done.push(format!("{name}: open, not watched for space yet: the service's cgroup holds other processes {v:?}"));
                }
                Err(e) => return done.push(format!("{name}: open, not watched for space: {e}")),
            }
            match adopt(name) {
                Ok(n) => done.push(format!("{name}: open, watched for space ({} MiB allocated)", n >> 20)),
                Err(e) => {
                    if space::passes(&e) {
                        space::adopt_later(name);
                    }
                    done.push(format!("{name}: open, not watched for space: {e}"));
                }
            }
        }
    };
    let mut done = steps::reconcile(&ctx(), &locked, &kernel)?;
    // The stage made a private mount of its own (section 6.6), once every
    // folder left open is closed.
    if let Err(e) = folder::private_stage() {
        done.push(format!("stage: {e}"));
    }
    // Retirements cut short (section 6.6): finished.
    match folder::sweep_retired() {
        Ok(v) => done.extend(v),
        Err(e) => done.push(format!("retired mappings: {e}")),
    }
    refresh();
    Ok(json!({"actions": done}))
}

fn dispatch(req: &Value) -> R {
    match s(req, "op").unwrap_or("") {
        "create" => op_create(req),
        "signin" => op_signin(req),
        "signout" => op_signout(req),
        "signout-all" => op_signout_all(req),
        "passwd" => op_passwd(req),
        "repair" => op_repair(req),
        "update" => op_update(req),
        "admin" => op_admin(req),
        "wipe" => op_wipe(req),
        "status" => op_status(req),
        "list" => op_list(req),
        "reconcile" => reconcile(),
        "space" => Ok(space::report_with(true, None)),
        "computer-state" => Ok(json!({"computer": first::computer(first_is_new()?, svc().area.records()?.len())})),
        "ping" => Ok(json!({"pid": std::process::id(), "service": "own"})),
        other => Err(format!("unknown op {other:?}")),
    }
}

/// `room BYTES` (task T262): keep BYTES of the partition free for an update
/// while the caller keeps this connection open. Root only: the socket is
/// already root's alone (0600 in a 0700 folder); the caller's user ID is
/// read from the socket all the same, so that a change of the socket's mode
/// cannot open this request to others. Where a root caller runs is not
/// checked: root can be anywhere and claim anything (os/peer, "What it
/// cannot tell"), so the user ID alone is asked (`rouge_peer::peer_uid`),
/// not the whole check, which refuses a root process in a control group it
/// does not know (os/docs/service.md, "Who is calling").
///
/// The hold lasts until the caller closes the connection, sends anything
/// more (a protocol error: F15), or `space::HOLD_CEILING` from its start.
/// Bytes after the request's line, even in the same write, are refused
/// (H4). The caller must not half-close its end (shutdown for writing): the
/// service reads that as the end of the hold.
fn op_room(stream: &UnixStream, req: &Value) -> Result<(space::Hold, Value), Value> {
    root_alone(rouge_peer::peer_uid(stream.as_fd()).map(rouge_peer::UncheckedUid::number))?;
    let (bytes, want) = room_args(req)?;
    space::hold_room(bytes, want)
}

/// Who `room` takes, by the caller's user ID.
fn root_alone(uid: Option<u32>) -> Result<(), Value> {
    match uid {
        Some(0) => Ok(()),
        Some(u) => Err(json!({"error": format!("NotAllowed: room is for root only (the caller is user {u})")})),
        None => Err(json!({"error": "NotAllowed: the caller could not be identified"})),
    }
}

/// A room request's (bytes, want): `bytes` what must be free (what bootc
/// checks); `want`, if given, at least `bytes`, what the take-back aims at
/// (what the update is expected to write: H5).
fn room_args(req: &Value) -> Result<(u64, u64), Value> {
    let bytes = req.get("bytes").and_then(Value::as_u64).filter(|b| *b > 0)
        .ok_or_else(|| json!({"error": "bad request: \"bytes\" must be a number more than 0"}))?;
    let want = match req.get("want") {
        None => bytes,
        Some(w) => w.as_u64().filter(|w| *w >= bytes)
            .ok_or_else(|| json!({"error": "bad request: \"want\" must be a number at least \"bytes\""}))?,
    };
    Ok((bytes, want))
}

/// Wait until the caller closes its end ("closed"), sends anything
/// ("sent": the hold ends at once, F15), or `until` ("ceiling").
fn wait_closed(s: &mut UnixStream, until: Instant) -> &'static str {
    use std::io::Read;
    let mut b = [0u8; 1];
    loop {
        let left = until.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return "ceiling";
        }
        // A timeout that cannot be set would make the read below wait past
        // the ceiling: the hold ends instead.
        if s.set_read_timeout(Some(left.min(std::time::Duration::from_secs(60)))).is_err() {
            return "error";
        }
        match s.read(&mut b) {
            Ok(0) => return "closed",
            Ok(_) => return "sent",
            Err(e) if matches!(e.kind(), std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut | std::io::ErrorKind::Interrupted) => {}
            Err(_) => return "closed",
        }
    }
}

/// The longest request read (a real one is a few hundred bytes).
const REQUEST_MAX: usize = 64 << 10;

/// The longest one read of a request waits: a client writes its line as soon
/// as it is connected, so a silent one holds its thread and nothing else.
const REQUEST_WAIT: Duration = Duration::from_millis(if cfg!(test) { 1000 } else { 10_000 });

/// One request line, read straight into a buffer sized up front and zeroed
/// by the caller: no reader's buffer keeps a copy of the password
/// (security re-review finding 9).
fn read_request(s: &mut UnixStream, line: &mut Vec<u8>) -> bool {
    use std::io::Read;
    let mut b = [0u8; 4096];
    if s.set_read_timeout(Some(REQUEST_WAIT)).is_err() {
        return false;
    }
    let ok = loop {
        let n = match s.read(&mut b) {
            Ok(n) => n,
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(_) => break false,
        };
        if n == 0 {
            break !line.is_empty();
        }
        if line.len() + n > REQUEST_MAX {
            break false;
        }
        line.extend_from_slice(&b[..n]);
        if b[..n].contains(&b'\n') {
            break true;
        }
    };
    util::zero_bytes(&mut b);
    ok
}

fn log_start(op: &str, user: &str, started: u128) {
    util::log_line("ops.log", &json!({"t": started.to_string(), "event": "start", "op": op, "user": user}).to_string());
}

/// A request's end in the logs, by its reply: `ok`, `error` and `shrink`.
fn log_end(op: &str, user: &str, t0: Instant, started: u128, resp: &Value) {
    let (took, steps, limit) = (t0.elapsed(), slow::taken(), slow::limit(op, moved(&resp["shrink"])));
    let mut log = json!({"t": util::now_ns().to_string(), "started": started.to_string(), "event": "end", "op": op,
                         "user": user, "ok": resp["ok"], "seconds": took.as_secs_f64(), "limit": limit,
                         "steps": slow::logged(&steps)});
    if let Some(e) = resp.get("error") {
        log["error"] = e.clone();
        // Quoted: a name typed at a sign-in prompt cannot forge a line.
        rouge_peer::log!("{op:?} {user:?}: {e}");
    }
    slow::report(op, user, took, &steps, limit);
    util::log_line("ops.log", &log.to_string());
}

/// Whether this is the `signout-all` of the unit's stop.
fn stops_the_service(req: &Value) -> bool {
    req["op"] == "signout-all" && req["stop"] == true
}

fn serve_one(mut stream: UnixStream) {
    let mut line = Vec::with_capacity(REQUEST_MAX);
    if !read_request(&mut stream, &mut line) {
        util::zero_bytes(&mut line);
        return;
    }
    let t0 = Instant::now();
    let started = util::now_ns();
    let end = line.iter().position(|&c| c == b'\n').unwrap_or(line.len());
    // Anything after the first line (read with it, whatever the grouping).
    let trailing = end + 1 < line.len();
    let parsed = serde_json::from_slice::<Value>(&line[..end]);
    let mut hold: Option<space::Hold> = None;
    let mut answering = None;
    // Raised by `signout-all`, until its own answer is written.
    let mut all_out = None;
    util::zero_bytes(&mut line);
    serving(&stream);
    let (mut resp, op, user) = match parsed {
        Ok(mut req) => {
            let op = s(&req, "op").unwrap_or("").to_string();
            let user = s(&req, "user").unwrap_or("").to_string();
            // The stop's own request is not one that a stop waits for.
            answering = (op != "signout-all").then(under_way);
            all_out = (op == "signout-all").then(space::SigningAllOut::begin);
            if stops_the_service(&req) {
                // Nothing more is opened after its answer either.
                space::SigningAllOut::for_good();
            }
            log_start(&op, &user, started);
            let r = if op == "room" && trailing {
                // A protocol error, however the reads were grouped: nothing
                // is held (H4).
                Err(json!({"error": "bad request: bytes after the room request's line (a caller that holds sends nothing more)"}))
            } else if op == "room" {
                op_room(&stream, &req).map(|(h, v)| {
                    hold = Some(h);
                    v
                })
            } else {
                dispatch(&req).map_err(Value::String)
            };
            let r = match r {
                Ok(mut v) => {
                    v["ok"] = json!(true);
                    v
                }
                Err(Value::Object(mut m)) => {
                    m.insert("ok".into(), json!(false));
                    Value::Object(m)
                }
                Err(e) => json!({"ok": false, "error": e}),
            };
            util::scrub(&mut req);
            (r, op, user)
        }
        Err(e) => (json!({"ok": false, "error": format!("bad request: {e}")}), String::new(), String::new()),
    };
    // The account's lock is dropped by now; the end line and the answer are
    // not written yet. (The test hook holds a request just here.)
    if !user.is_empty() {
        let _ = HOOK.at("answer", &user, 1);
    }
    if op == "signout-all" && !slow::timed("waiting for other requests' answers", || REQUESTS.wait(ANSWERS_WAIT)) {
        rouge_peer::log!("signout-all: a request is still not answered after {} s", ANSWERS_WAIT.as_secs());
    }
    if changes_answers(&op, resp["ok"] == true) {
        slow::timed("telling the space", publish);
    }
    log_end(&op, &user, t0, started, &resp);
    let mut w = stream;
    let mut text = format!("{resp}\n");
    if hold.is_some() {
        // A caller that does not read its answer does not keep the floor.
        let _ = w.set_write_timeout(Some(std::time::Duration::from_secs(10)));
    }
    let wrote = w.write_all(text.as_bytes()).is_ok();
    util::zero(&mut text);
    util::scrub(&mut resp);
    // Answered: what is left is a hold that lasts as long as its caller.
    drop(answering);
    drop(all_out);
    // A floor held for an update lasts as long as the caller's connection,
    // and `HOLD_CEILING` from its start at most.
    if let Some(h) = hold {
        let t = Instant::now();
        let how = if wrote { wait_closed(&mut w, h.end) } else { "unanswered" };
        drop(h);
        rouge_peer::log!("space: the floor held for an update is released ({how}, after {:.0} s)", t.elapsed().as_secs_f64());
        util::log_line("ops.log", &json!({"t": util::now_ns().to_string(), "event": "room_released", "how": how,
                                          "seconds": t.elapsed().as_secs_f64()}).to_string());
    }
}

/// A run folder's mode: who may reach the socket. What cannot be set stops
/// the start.
fn run_folder_mode(path: &str, mode: u32) {
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode)).unwrap_or_else(|e| panic!("the mode of {path}: {e}"));
}

pub fn run() {
    // No core dump and no ptrace by other users' processes: this process
    // holds passwords and volume keys (LimitCORE=0 in the unit too).
    // SAFETY: prctl with integer arguments.
    unsafe { libc::prctl(libc::PR_SET_DUMPABLE, 0, 0, 0, 0) };
    std::fs::create_dir_all(RUN_DIR).expect("run directory");
    run_folder_mode("/run/rouge", 0o755);
    run_folder_mode(RUN_DIR, 0o700);
    let _ = std::fs::remove_file(SOCKET);
    forget_leaving();
    #[cfg(feature = "test-hook")]
    let _ = std::fs::remove_file(PAUSED);
    let area = Area::open(&PathBuf::from(AREA)).expect("the machine area's accounts folder");
    let key = area.key().expect("the machine area's key");
    let snap: Snapshot = Arc::new(RwLock::new(Vec::new()));
    let disk = Disk { home: PathBuf::from(folder::IMAGES) };
    if let Err(e) = disk.prepare() {
        rouge_peer::log!("images directory: {e}");
    }
    let _ = SVC.set(Svc { area, disk, key, snap: snap.clone() });
    // Before recovery: what an earlier run wrote is not left to stand while it
    // runs.
    *ANSWERS.lock().unwrap_or_else(|e| e.into_inner()) = Some(answer::Files::new(Path::new(answer::DIR), boot_ms()));
    if let Err(e) = answer::clear(Path::new(people::DIR)) {
        rouge_peer::log!("accounts: {}: {e}", people::DIR);
    }
    // Recover and reconcile before answering anything, so no request (and
    // no name lookup) sees a half-made change.
    match reconcile() {
        Ok(v) => {
            util::log_line("ops.log", &json!({"t": util::now_ns().to_string(), "event": "reconcile", "result": v}).to_string());
            rouge_peer::log!("reconciled: {v}");
        }
        Err(e) => rouge_peer::log!("reconcile failed: {e}"),
    }
    match pair::settle(&ctx(), &locked) {
        Ok(done) => done.iter().for_each(|d| rouge_peer::log!("{d}")),
        Err(e) => rouge_peer::log!("the administrators' pair: {e}"),
    }
    // The sign-in screen's tries that were left under way are taken back
    // before anything is answered too.
    greet::recover();
    *PEOPLE.lock().unwrap_or_else(|e| e.into_inner()) = Some(people::Files::new(Path::new(people::DIR)));
    commit_and_publish();
    space::start_loop(rewatch_again, commit_and_publish);
    crate::spare::start();
    if let Err(e) = userdb::start(snap) {
        rouge_peer::log!("userdb: {e}");
    }
    let listener = UnixListener::bind(SOCKET).expect("bind socket");
    std::fs::set_permissions(SOCKET, std::fs::Permissions::from_mode(0o600)).expect("socket mode");
    rouge_peer::log!("listening on {SOCKET}");
    let account = |uid| svc().snap.read().unwrap_or_else(|e| e.into_inner()).iter().find(|r| r.uid == uid).map(|r| r.user_name.clone());
    if let Err(e) = check::start(account, |name: &str, caller: &UnixStream, secret: &[u8]| {
        serving(caller);
        // An unlock with the recovery key is written down before it is one.
        let right = |_, _| if tries::is_recovery_key(secret) { key_used(name) } else { Ok(()) };
        check_password(name, caller, secret, Instant::now() + CHECK_WAIT, || Ok(()), right)
    }, |name| password_set(&svc().area, name)) {
        // Sign-in and the rest go on without it.
        rouge_peer::log!("password check: {e}");
    }
    if let Err(e) = ask::start() {
        rouge_peer::log!("accounts-ask: {e}");
    }
    if let Err(e) = question::start() {
        rouge_peer::log!("question: {e}");
    }
    if let Err(e) = reauth::start() {
        rouge_peer::log!("whether it is them: {e}");
    }
    if let Err(e) = greet::start() {
        rouge_peer::log!("greet: {e}");
    }
    if let Err(e) = first::start() {
        rouge_peer::log!("first account: {e}");
    }
    for stream in listener.incoming() {
        match stream {
            Ok(s) => {
                // Only root reaches this socket; a thread that cannot be made
                // costs that request only.
                let _ = std::thread::Builder::new().spawn(move || serve_one(s));
            }
            // Out of descriptors or memory: wait instead of spinning.
            Err(_) => std::thread::sleep(std::time::Duration::from_millis(100)),
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// Whether a stop of the service would wait for this one.
    pub(crate) fn is_waited_for(number: u64) -> bool {
        REQUESTS.open.lock().unwrap().1.contains(&number)
    }

    // Task T1988: the log's reader goes away in the middle of a change, and the
    // change is finished. The service itself, built as the image builds it (a
    // panic ends it), its log a stream socket as the journal's is.
    #[test]
    fn a_connection_that_sends_nothing_is_dropped() {
        let (mut ours, _silent) = UnixStream::pair().unwrap();
        let (done, ended) = std::sync::mpsc::channel();
        std::thread::spawn(move || done.send(read_request(&mut ours, &mut Vec::new())));
        assert_eq!(ended.recv_timeout(Duration::from_secs(5)), Ok(false));
    }

    /// Of the password that counts now alone, and not of one that somebody set with
    /// the one before.
    #[test]
    fn whoever_types_an_old_password_is_told_how_the_new_one_was_set() {
        use crate::steps::tests::{ann_and_ben, Bed, Imgs};
        let b = Bed::new("own-password-set");
        let key = ann_and_ben(&b);
        let images = Imgs(b.disk.clone());
        let ctx = b.ctx(&images, &steps::NoHook);
        let said = || password_set(&b.area, "ben").map(|v| (v["what"].clone(), v["by"]["name"].clone(), v["time"].is_u64()));
        assert_eq!(said(), None);
        let ann = b.area.read_record("ann").unwrap().unwrap();
        steps::reset(&ctx, "ben", &b.pair("ann", "pw"), &ann, b"new", || Ok(())).unwrap();
        assert_eq!(said(), Some((json!("password_by_administrator"), json!("ann"), true)));
        steps::passwd(&ctx, "ben", b"new", b"own").unwrap();
        assert_eq!(said(), None);
        steps::passwd_proven(&ctx, "ben", key.as_bytes(), b"another", || Ok(())).unwrap();
        assert_eq!(said(), Some((json!("password_by_recovery_key"), Value::Null, true)));
        assert_eq!(password_set(&b.area, "nobody"), None);
    }

    /// ann and ben, administrators, with their slots in a real area, and `ended`
    /// as the service has it, on that area.
    fn with_area_keys(tag: &str, then: impl FnOnce(&crate::steps::tests::Bed, &crate::area_key::tests::Bed, &dyn Fn(&str, Ended))) {
        use crate::area_key::tests as area;
        let b = crate::steps::tests::Bed::new(tag);
        crate::steps::tests::ann_and_ben(&b);
        let Some(a) = area::bed(&format!("{tag}-area")) else { return };
        for name in ["ann", "ben"] {
            let mut rec = b.area.read_record(name).unwrap().unwrap();
            rec.admin = true;
            b.area.write_record(&rec).unwrap();
            assert_eq!(a.upkeep(&a.folder(name), &rec), area_key::Found::Added);
        }
        let ended = |name: &str, what: Ended| {
            let way = area_key::Way { image: &a.image, keeper: &area::keeper };
            ended_at(&way, &b.area, name, what);
        };
        then(&b, &a, &ended);
    }

    fn whose(a: &crate::area_key::tests::Bed) -> Vec<String> {
        a.slots().into_iter().map(|s| s.1).collect()
    }

    // The folders are shut here: nothing is mounted, and no sweep runs.
    #[test]
    fn a_demotion_takes_the_accounts_slot_with_it() {
        use crate::steps::tests::Imgs;
        for broken in [false, true] {
            with_area_keys(&format!("own-demote-{broken}"), |b, a, ended| {
                if broken {
                    std::fs::write(b.dir.join("accounts/users/other.json"), "{").unwrap();
                    assert!(b.area.all_records().is_err());
                }
                let images = Imgs(b.disk.clone());
                let ctx = Ctx { ended, ..b.ctx(&images, &steps::NoHook) };
                let ann = b.area.read_record("ann").unwrap().unwrap().luks_uuid;
                steps::update(&ctx, "ben", |r| r.admin = false).unwrap();
                assert_eq!(whose(a), [ann]);
            });
        }
    }

    // A demotion cut before the record was written, finished by the recovery.
    #[test]
    fn a_demotion_that_was_cut_takes_the_slot_when_it_is_finished() {
        use crate::steps::tests::Imgs;
        with_area_keys("own-demote-cut", |b, a, ended| {
            let images = Imgs(b.disk.clone());
            let ctx = Ctx { ended, ..b.ctx(&images, &steps::NoHook) };
            let mut after = b.area.read_record("ben").unwrap().unwrap();
            (after.admin, after.generation) = (false, after.generation + 1);
            b.area.write_intent("ben", &crate::store::Intent::Update { record: after, sweep: vec![], entry: None }).unwrap();
            steps::recover(&ctx, "ben").unwrap();
            assert_eq!(a.slots().len(), 1);
        });
    }

    #[test]
    fn an_erasure_takes_the_accounts_slot_with_it() {
        use crate::steps::tests::Imgs;
        for broken in ["", "other", "ben"] {
            with_area_keys(&format!("own-erase-{broken}"), |b, a, ended| {
                let ann = b.area.read_record("ann").unwrap().unwrap().luks_uuid;
                if !broken.is_empty() {
                    std::fs::write(b.dir.join(format!("accounts/users/{broken}.json")), "{").unwrap();
                }
                let images = Imgs(b.disk.clone());
                let ctx = Ctx { ended, ..b.ctx(&images, &steps::NoHook) };
                steps::wipe(&ctx, "ben").unwrap();
                assert_eq!(whose(a), [ann], "{broken}");
            });
        }
    }

    #[test]
    fn the_sweep_hears_of_administrators_or_nothing() {
        use crate::steps::tests::{ann_and_ben, Bed};
        let b = Bed::new("own-holders");
        ann_and_ben(&b);
        let mut ben = b.area.read_record("ben").unwrap().unwrap();
        ben.admin = false;
        b.area.write_record(&ben).unwrap();
        let mut ann = b.area.read_record("ann").unwrap().unwrap();
        ann.admin = true;
        b.area.write_record(&ann).unwrap();
        assert_eq!(key_holders(&b.area), Ok(vec![ann.luks_uuid]));
        std::fs::write(b.dir.join("accounts/users/ben.json"), "{").unwrap();
        assert!(key_holders(&b.area).is_err());
    }

    // Task T309: who `room` takes, kind by kind, as before the read moved to
    // os/peer: root wherever it runs, nobody else.
    #[test]
    fn room_takes_root_alone() {
        assert!(root_alone(Some(0)).is_ok());
        // A person, the setup, a system service's user, the overflow user
        // (`nobody`), the kernel's "no user", and one that cannot be read.
        for other in [Some(1000), Some(855), Some(850), Some(65534), Some(u32::MAX), None] {
            let said = root_alone(other).unwrap_err().to_string();
            assert!(said.contains("NotAllowed"), "{other:?}: {said}");
        }
    }

    // The request itself, not only the rule: who is not root hears so before
    // anything of what was asked is read.
    #[test]
    #[ignore = "needs root (accounts-root.yml)"]
    fn room_says_who_may_before_it_reads_what_is_asked() {
        let (ours, _theirs) = crate::util::as_user(1000, || UnixStream::pair().unwrap());
        let said = op_room(&ours, &json!({"bytes": "all of it"})).map(|_| ()).unwrap_err().to_string();
        assert!(said.contains("NotAllowed"), "{said}");
    }

    #[test]
    #[ignore = "needs root (accounts-root.yml)"]
    fn room_takes_root_alone_by_the_real_socket() {
        // The socket's credentials are those of whoever made it.
        for uid in [0, 1000, 850, 65534] {
            let (ours, _theirs) = crate::util::as_user(uid, || UnixStream::pair().unwrap());
            let read = rouge_peer::peer_uid(ours.as_fd()).map(rouge_peer::UncheckedUid::number);
            assert_eq!(read, Some(uid));
            assert_eq!(root_alone(read).is_ok(), uid == 0, "{uid}");
        }
    }

    #[test]
    #[should_panic(expected = "the mode of")]
    fn a_run_folder_whose_mode_cannot_be_set_stops_the_start() {
        run_folder_mode("/nonexistent/run", 0o700);
    }

    #[test]
    #[ignore = "needs root and the program beside the tests (accounts-root.yml)"]
    fn a_change_is_finished_with_nobody_reading_the_log() {
        use std::io::{BufRead, BufReader, Read, Write};
        let program = std::env::current_exe().unwrap().with_file_name("rouge-accounts");
        assert!(program.is_file(), "{} is not there", program.display());
        // A mount namespace of its own, with nothing of the machine's in the
        // service's folders. The change: the wipe of a record that cannot be
        // read, which the service says in its log before it removes it.
        let script = "mount -t tmpfs tmpfs /run && mount -t tmpfs tmpfs /var/lib && \
            mkdir -p /var/lib/rouge/area/accounts/users /var/lib/rouge/homes && \
            printf x > /var/lib/rouge/area/accounts/users/ghost.json && exec \"$0\" serve";
        let (log, theirs) = UnixStream::pair().unwrap();
        let mut service = std::process::Command::new("unshare")
            .args(["-m", "--propagation", "private", "sh", "-c", script])
            .arg(&program)
            .stderr(std::os::fd::OwnedFd::from(theirs))
            .spawn()
            .unwrap();
        // Ended whatever the test finds.
        struct End<'a>(&'a mut std::process::Child);
        impl Drop for End<'_> {
            fn drop(&mut self) {
                let _ = self.0.kill();
                let _ = self.0.wait();
            }
        }
        let inside = format!("/proc/{}/root", service.id());
        let service = End(&mut service);
        let mut log = BufReader::new(log);
        let mut said = String::new();
        while !said.contains("listening on") {
            assert!(log.read_line(&mut said).unwrap() > 0, "the service did not start: {said}");
        }
        let connect = || {
            let s = UnixStream::connect(format!("{inside}{}", util::SOCKET)).unwrap();
            s.set_read_timeout(Some(Duration::from_secs(30))).unwrap();
            s
        };
        let answer = |mut s: UnixStream| {
            let mut answer = String::new();
            s.read_to_string(&mut answer).unwrap();
            serde_json::from_str::<Value>(&answer).unwrap_or_else(|e| panic!("no answer ({e}): {answer:?}"))
        };
        let ask = |request: &str| {
            let mut s = connect();
            s.write_all(format!("{request}\n").as_bytes()).unwrap();
            answer(s)
        };
        // It is past what it says as it starts.
        assert_eq!(ask(r#"{"op":"ping"}"#)["ok"], true);
        let mut change = connect();
        change.write_all(br#"{"op":"wipe","user":"ghost"}"#).unwrap();
        // The reader of the log goes away, with the request on its way.
        drop(log);
        change.write_all(b"\n").unwrap();
        let mut done = String::new();
        change.read_to_string(&mut done).unwrap();
        if done.is_empty() {
            std::thread::sleep(Duration::from_millis(200));
            panic!("no answer; the service ended: {:?}", service.0.try_wait());
        }
        let done: Value = serde_json::from_str(&done).unwrap();
        assert_eq!(done["ok"], true, "{done}");
        assert!(!Path::new(&format!("{inside}{AREA}/users/ghost.json")).exists(), "the record is still there");
        assert_eq!(ask(r#"{"op":"ping"}"#)["ok"], true, "the service is gone");
        drop(service);
    }

    // Task T2027: what the service's stop waits for, and for how long.
    #[test]
    fn a_stop_waits_for_what_had_begun_and_no_longer_than_its_limit() {
        let r = Requests { open: Mutex::new((0, BTreeSet::new())), over: Condvar::new() };
        assert!(r.wait(Duration::ZERO), "nothing under way");
        let first = r.begin();
        std::thread::scope(|sc| {
            let waiting = sc.spawn(|| r.wait(Duration::from_secs(30)));
            std::thread::sleep(Duration::from_millis(100));
            assert!(!waiting.is_finished(), "it waits for the one under way");
            // One that begins now is not waited for.
            let later = r.begin();
            let t = Instant::now();
            drop(first);
            assert!(waiting.join().unwrap());
            assert!(t.elapsed() < Duration::from_secs(5));
            drop(later);
        });
        // One that never ends holds it for the limit, and not for more.
        let _never = r.begin();
        let t = Instant::now();
        assert!(!r.wait(Duration::from_millis(200)));
        assert!(t.elapsed() >= Duration::from_millis(200) && t.elapsed() < Duration::from_secs(5));
    }

    #[test]
    fn a_terminal_note_goes_only_once_the_session_has_ended() {
        for (state, goes) in [("inactive", true), ("failed", true), ("active", false), ("activating", false), ("deactivating", false), ("", false)] {
            assert_eq!(has_ended(state), goes, "{state}");
        }
    }

    // Task T1621: the session is told in a file, made at each sign-in from
    // the note; a note that cannot be written does not stop it, and one that
    // cannot be read is not taken to say no.
    #[test]
    fn a_session_is_told_by_a_file_of_what_its_sign_in_set_aside() {
        use std::os::unix::fs::{MetadataExt, PermissionsExt};
        let d = crate::store::temp_dir("notice");
        let area = Area::open(&d.join("area")).unwrap();
        let dir = d.join("notices");
        // SAFETY: no arguments.
        let (uid, gid) = unsafe { (libc::getuid(), libc::getgid()) };
        let file = dir.join(format!("{uid}.json"));
        let says = |lost: bool| assert_eq!(std::fs::read_to_string(&file).unwrap(), format!(r#"{{"last_changes_lost":{lost}}}"#));
        let sign_in = |set_aside, open| tell_session(&dir, "ann", (uid, gid), area.read_note("ann").lost, set_aside, open);
        sign_in(false, false);
        says(false);
        let m = std::fs::metadata(&file).unwrap();
        assert_eq!((m.permissions().mode() & 0o7777, m.gid()), (0o440, gid));
        assert_eq!(std::fs::metadata(&dir).unwrap().permissions().mode() & 0o7777, 0o755);
        note_lost(&area, "ann", Some(true));
        // Every later sign-in says it, until the note is cleared.
        for _ in 0..2 {
            std::fs::remove_file(&file).unwrap();
            sign_in(false, false);
            says(true);
        }
        note_lost(&area, "ann", Some(false));
        // Into a folder that is open, what was said stays said.
        sign_in(false, true);
        says(true);
        sign_in(false, false);
        says(false);
        assert!(!answer::told(&dir, uid));
        std::fs::write(dir.join(format!("{uid}.new")), b"half").unwrap();
        answer::forget(&dir, uid).unwrap();
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 0);
        // A note that cannot be read is written again without saying no.
        std::fs::write(d.join("area/notes/ann.json"), b"{\"lost\": tr").unwrap();
        assert_eq!(area.read_note("ann").lost, None);
        area.write_note("ann", &Note { signin: Some(4), ..area.read_note("ann") }).unwrap();
        assert_eq!(area.read_note("ann"), Note { signin: Some(4), unsaved: false, lost: None, area_key: None });
        // No note can be written: the sign-in that set the log aside says so.
        std::fs::remove_dir_all(d.join("area/notes")).unwrap();
        std::fs::write(d.join("area/notes"), b"").unwrap();
        note_lost(&area, "ann", Some(true));
        assert_ne!(area.read_note("ann").lost, Some(true));
        sign_in(true, false);
        says(true);
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn a_folders_size_is_whole_blocks() {
        assert_eq!(parse_size("1000000001"), Ok(999_997_440));
        assert_eq!(parse_size("300M"), Ok(300 << 20));
        assert!(parse_size("20000000T").is_err());
    }

    #[test]
    fn a_sign_out_that_moves_the_folder_is_told_from_one_that_does_not() {
        // As `space::sign_out` and `give_back` fill it.
        for (shrink, want) in [
            (json!({"lock": true, "skipped": "the folder was not watched"}), false),
            (json!({"from": 9, "to": 5, "cut": 5}), false),
            (json!({"from": 9, "to": 9, "stopped": "resize to 5 MiB: no answer after 10 s; cancelled"}), false),
            (json!({"from": 9, "to": 5, "cut": 5, "stopped": space::OUT_OF_TIME}), false),
            (json!({"from": 9, "to": 3, "cut": 5, "moved": 2}), true),
            (json!({"from": 9, "to": 3, "cut": 5, "moved": 2, "stopped": space::OUT_OF_TIME}), true),
            (json!({"from": 9, "to": 5, "cut": 5, "stopped": "resize to 3 MiB: no answer after 9 s; cancelled"}), true),
            (Value::Null, false),
        ] {
            assert_eq!(moved(&shrink), want, "{shrink}");
        }
    }

    #[test]
    fn a_check_answers_with_a_word_for_each_outcome() {
        use Answer::*;
        for (error, want) in [
            (format!("{}: no key slot of ann accepts it", steps::BAD_PASSWORD), Wrong(0)),
            (turns::BUSY.to_string(), Busy),
            (turns::NO_MEMORY.to_string(), Unavailable("memory")),
            (steps::IMAGE_MISMATCH.to_string(), Unavailable("image")),
            (format!("{}: crypt_load", steps::NOT_LUKS), Unavailable("image")),
            (format!("{}: ann.home is a link", steps::NOT_AN_IMAGE), Unavailable("image")),
            (steps::NEEDS_REPAIR.to_string(), Unavailable("repair")),
            (format!("{}: the image shares its blocks with another file", space::IMAGE_UNSAFE), Unavailable("image")),
            ("an exclusive operation (balance) is under way on the folder's file system".to_string(), Busy),
            ("ann: no such account".to_string(), Unavailable("account")),
            (home::OLD.to_string(), Unavailable("old_layout")),
            ("open ann.home: Input/output error".to_string(), Unavailable("error")),
        ] {
            assert_eq!(answer_of(&Err(error.clone())), want, "{error}");
        }
        assert_eq!(answer_of(&Ok(())), Right);
    }

    #[test]
    fn a_password_is_taken_in_its_one_form_and_a_new_one_is_short_and_not_empty() {
        // The limit is on the form: a longer spelling of 256 bytes is taken.
        let req = json!({"password": "cafe\u{301}\u{a0}1", "over": "x".repeat(form::NEW_MAX + 1),
                         "long": "\u{3000}".repeat(form::NEW_MAX), "empty": "",
                         "key": "CBDEFGHI JKLNRTUV ".repeat(4).trim_end()});
        assert_eq!(password(&req, "password").unwrap().bytes(), "caf\u{e9} 1".as_bytes());
        assert_eq!(new_password(&req, "password").unwrap().bytes(), "caf\u{e9} 1".as_bytes());
        assert!(new_password(&req, "over").is_err());
        assert_eq!(new_password(&req, "long").unwrap().bytes().len(), form::NEW_MAX);
        assert!(new_password(&req, "empty").is_err());
        assert!(new_password(&req, "key").is_err() && password(&req, "key").is_ok());
        // One that exists is checked whatever its length.
        assert!(password(&req, "over").is_ok());
        assert!(password(&req, "absent").is_err());
    }

    #[test]
    fn a_check_does_not_wait_for_an_account_past_its_end_or_its_caller() {
        let m = Mutex::new(());
        let held = m.lock().unwrap();
        let (caller, far) = UnixStream::pair().unwrap();
        let t = Instant::now();
        assert!(lock_by(&m, t + Duration::from_millis(100), Some(&caller)).is_none());
        assert!(t.elapsed() >= Duration::from_millis(100));
        std::thread::scope(|s| {
            s.spawn(|| {
                std::thread::sleep(Duration::from_millis(200));
                far.shutdown(std::net::Shutdown::Both).unwrap();
            });
            let t = Instant::now();
            assert!(lock_by(&m, t + Duration::from_secs(30), Some(&caller)).is_none());
            assert!(t.elapsed() >= Duration::from_millis(100) && t.elapsed() < Duration::from_secs(5), "{:?}", t.elapsed());
        });
        drop(held);
        let (caller, _far) = UnixStream::pair().unwrap();
        assert!(lock_by(&m, Instant::now(), Some(&caller)).is_some());
    }

    #[test]
    fn a_record_that_cannot_be_read_leaves_its_folder_its_accounts() {
        let dir = std::env::temp_dir().join(format!("rouge-space-listed-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("bad.home"), "x").unwrap();
        let (names, known) = listed(vec!["ann".to_string(), "bad".into()], |n| (n != "bad").then(|| n.clone()));
        assert_eq!(known, ["ann"]);
        let l = answer::images(&dir, &names, &mut |_, _| answer::Now::Closed).unwrap();
        assert!(l.iter().any(|i| i.file == "bad.home" && i.user.as_deref() == Some("bad")), "{l:?}");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    // Task T178: after the stop's `signout-all` has been answered, the service
    // still opens nothing.
    #[test]
    fn the_stops_sign_out_of_everyone_holds_until_the_service_ends() {
        assert!(!stops_the_service(&serde_json::json!({"op": "signout-all", "stop": false})));
        assert!(!stops_the_service(&serde_json::json!({"op": "signout", "stop": true})));
        assert!(stops_the_service(&serde_json::json!({"op": "signout-all", "stop": true})));
        space::SigningAllOut::for_good();
        let held = space::signing_all_out();
        // Taken back, for the tests that share this process.
        drop(space::SigningAllOut);
        assert!(held);
        assert!(include_str!("../own/rouge-accounts.service").contains("\nExecStop=/usr/bin/rouge-accounts signout-all stop\n"));
    }

    #[test]
    fn a_request_that_changed_nothing_writes_nothing() {
        for op in ["signin", "create"] {
            assert!(changes_answers(op, true) && !changes_answers(op, false), "{op}");
        }
        for op in ["remove", "signout", "signout-all", "wipe", "admin", "reconcile"] {
            assert!(changes_answers(op, true) && changes_answers(op, false), "{op}");
        }
        assert!(!changes_answers("status", true) && !changes_answers("passwd", true));
    }

    /// A page that is behind is told so only once who changed the account has let
    /// go of it, and every wait of a call ends at the call's one end.
    #[test]
    fn a_first_look_that_refuses_is_one_with_the_accounts_lock() {
        use std::cell::Cell;
        let (caller, _program) = UnixStream::pair().unwrap();
        let (looks, short) = (Cell::new(0), std::time::Duration::from_millis(100));
        let look = |end: Instant, as_seen_from: u32| {
            looks.set(0);
            let r = first_look(&caller, end, "first-look", || {
                looks.set(looks.get() + 1);
                if looks.get() >= as_seen_from { Ok(()) } else { Err(ask::CHANGED.to_string()) }
            });
            (r, looks.get())
        };
        let ul = user_lock("first-look");
        let held = ul.lock().unwrap();
        let t = Instant::now();
        assert_eq!(look(t + short, 9), (Err(turns::BUSY.to_string()), 1));
        assert!(t.elapsed() >= short);
        // What is as it was seen waits for nobody.
        assert_eq!(look(t, 1), (Ok(()), 1));
        drop(held);
        assert_eq!(look(Instant::now() + short, 9), (Err(ask::CHANGED.to_string()), 2));
        // The change that was under way was undone: it goes on.
        assert_eq!(look(Instant::now() + short, 2), (Ok(()), 2));
    }

    /// While another account is removed: an old press waits for nobody, and a call
    /// about an account that there is not for the removal's end.
    #[test]
    fn an_old_press_of_the_switch_does_not_wait_for_a_removal() {
        let (caller, _program) = UnixStream::pair().unwrap();
        let short = std::time::Duration::from_millis(300);
        let changed = || -> Res<Record> { Err(ask::CHANGED.into()) };
        let there = || Ok(Some("ben".to_string()));
        let removal = admin_lock().lock().unwrap_or_else(|e| e.into_inner());
        let t = Instant::now();
        assert_eq!(whose_lock(&caller, t + short, there, || Ok(crate::record::sample("ben"))), Ok("ben".into()));
        assert_eq!(whose_lock(&caller, t + short, there, changed), Ok("ben".into()));
        assert_eq!(whose_lock(&caller, t + short, || panic!("asked for nothing"), || Err(ask::NOT_ALLOWED.into())), Err(ask::NOT_ALLOWED.into()));
        assert!(t.elapsed() < short, "{:?}", t.elapsed());
        assert_eq!(whose_lock(&caller, t + short, || Ok(None), changed), Err(turns::BUSY.into()));
        assert!(t.elapsed() >= short);
        drop(removal);
        assert_eq!(whose_lock(&caller, Instant::now() + 20 * short, || Ok(None), changed), Err(ask::CHANGED.into()));
    }

    /// Between the two locks nobody can make the account another one: both are
    /// held while it is looked at, and neither after it.
    #[test]
    fn a_second_look_is_one_with_both_locks() {
        let (caller, _program) = UnixStream::pair().unwrap();
        let ul = user_lock("second-look");
        let soon = || Instant::now() + std::time::Duration::from_secs(5);
        let held = |lock: &Mutex<()>| matches!(lock.try_lock(), Err(std::sync::TryLockError::WouldBlock));
        for name in [Some("second-look".to_string()), None] {
            let known = name.is_some();
            let r = second_look(&caller, soon(), || {
                assert!(held(admin_lock()), "the name is looked up where nobody can remove the account");
                Ok(name)
            }, || {
                assert_eq!((held(admin_lock()), held(&ul)), (true, known));
                Err(ask::CHANGED.to_string())
            });
            assert_eq!(r.map(|r| r.user_name), Err(ask::CHANGED.to_string()));
            assert!(!held(&ul));
            assert!(lock_by(admin_lock(), soon(), None).is_some());
        }
        let _account = ul.lock().unwrap();
        let t = Instant::now();
        let busy = second_look(&caller, t + std::time::Duration::from_millis(100), || Ok(Some("second-look".into())), || panic!("looked without the lock"));
        assert_eq!(busy.map(|r| r.user_name), Err(turns::BUSY.to_string()));
    }

    /// What another administrator is refused for a name that waits does nothing to
    /// it: only a change that begins would undo it.
    #[test]
    fn a_look_at_a_name_that_waits_leaves_it_to_be_confirmed() {
        use crate::steps::tests::{Bed, Imgs};
        let b = Bed::new("look-waits");
        for user in ["ann", "ben"] {
            b.account(user, "pw");
        }
        let images = Imgs(b.disk.clone());
        let c = b.ctx(&images, &steps::NoHook);
        let ben = Record { admin: false, ..b.area.read_record("ben").unwrap().unwrap() };
        b.area.write_record(&ben).unwrap();
        let new = NewAccount { user: "look-dan", uid: 1009, real_name: "Dan", admin: false, by_another: true, pair: None, language: None, layout: None, variant: None, privacy: Default::default(), is_setup_due: false,
                               size: 1 << 30, password: b"first" };
        let waiting = steps::make(&c, &new).unwrap().record;
        let (caller, _program) = UnixStream::pair().unwrap();
        let end = Instant::now() + CHECK_WAIT;
        assert_eq!(first_look(&caller, end, "look-dan", || ask::may_be_added_by(&c, (ben.uid, "ben"), "look-dan", false)), Err(ask::NOT_ALLOWED.into()));
        assert_eq!(steps::confirm(&c, &waiting, || Ok(()), || Ok(())), Ok(()));
    }

    /// One time for all three locks, and for the undoing's.
    #[test]
    fn a_confirm_and_its_undoing_wait_for_no_lock_longer_than_they_may() {
        let rec = crate::record::sample("confirm-busy");
        let ul = user_lock("confirm-busy");
        let short = Duration::from_millis(100);
        for lock in [admin_lock(), &*ul, refresh_lock()] {
            let _held = lock.lock().unwrap_or_else(|e| e.into_inner());
            let t = Instant::now();
            let r = confirm_made(&rec, None, t + short, || panic!("looked at without the locks"));
            assert_eq!(r, Err(NotDone::Undone(turns::BUSY.into())));
            assert!(t.elapsed() < 20 * short, "{:?}", t.elapsed());
        }
        // Left to the next change of the name: nothing is touched.
        let _held = ul.lock().unwrap();
        let t = Instant::now();
        undo_made(&rec, t + short);
        assert!(t.elapsed() < 20 * short, "{:?}", t.elapsed());
    }

    /// Each person has one key that waits, and each new name one administrator.
    #[test]
    fn a_second_key_of_a_person_waits_for_the_first_and_a_name_is_added_once() {
        let (caller, program) = UnixStream::pair().unwrap();
        let short = std::time::Duration::from_millis(100);
        let take = |uid, adds, wait| OneKey::take(&caller, Instant::now() + wait, uid, adds);
        let ends = |r: Res<OneKey>| r.map(drop).unwrap_err();
        let ann = take(70001, Some("one-key"), short).unwrap();
        let t = Instant::now();
        for adds in [None, Some("one-key"), Some("one-key-2")] {
            assert_eq!(ends(take(70001, adds, short)), turns::BUSY);
        }
        assert!(t.elapsed() >= 3 * short);
        // Told at once: that one may take half an hour.
        let t = Instant::now();
        assert_eq!(ends(take(70002, Some("one-key"), 100 * short)), ask::TAKEN);
        assert!(t.elapsed() < 10 * short, "{:?}", t.elapsed());
        drop((take(70002, Some("one-key-2"), short).unwrap(), take(70003, None, short).unwrap()));
        // The first ends while the second waits.
        std::thread::scope(|s| {
            s.spawn(|| {
                std::thread::sleep(short);
                drop(ann);
            });
            drop(take(70001, None, 100 * short).unwrap());
        });
        drop(take(70002, Some("one-key"), short).unwrap());
        // Nobody is left who waits.
        let _held = take(70001, None, short).unwrap();
        program.shutdown(std::net::Shutdown::Both).unwrap();
        let t = Instant::now();
        assert_eq!(ends(take(70001, None, 100 * short)), turns::BUSY);
        assert!(t.elapsed() < 10 * short, "{:?}", t.elapsed());
    }

    #[test]
    fn a_call_starts_with_nothing_of_the_one_before_on_its_thread() {
        let (caller, _program) = UnixStream::pair().unwrap();
        slow::timed("of the one before", || std::thread::sleep(std::time::Duration::from_millis(2)));
        serving(&caller);
        assert!(slow::taken().is_empty());
    }

    #[test]
    fn an_account_that_changed_meanwhile_is_no_wrong_password() {
        assert_eq!(answer_of(&Err(ask::CHANGED.into())), Answer::Unavailable("changed"));
        assert_eq!(answer_of(&Err(ask::NOT_ALLOWED.into())), Answer::Unavailable("not_allowed"));
        for e in [ask::CHANGED.to_string(), format!("ann{}", steps::NO_ACCOUNT)] {
            assert_eq!(ask::not_begun("test", "ann", &e), ask::Said::Refused("changed"));
        }
    }

    #[test]
    fn a_wait_for_the_space_lock_is_told_from_one_for_a_folder() {
        let short = std::time::Duration::from_millis(20);
        let (space, folder) = (space::lock(), space::folder_lock("slow-test"));
        let held = folder.lock().unwrap();
        assert!(space::lock_within(short).is_none());
        assert_eq!(slow::taken().iter().map(|(s, _)| *s).collect::<Vec<_>>(), ["waiting for the space lock"]);
        assert!(space::try_lock_for(&folder, short).is_none());
        assert_eq!(slow::taken().iter().map(|(s, _)| *s).collect::<Vec<_>>(), ["waiting for the folder's lock"]);
        drop((space, held));
    }

    /// Only a socket, at the socket's own place, is one to call: whatever a
    /// person's program puts there instead, or on the way there, is not
    /// looked through.
    #[test]
    fn only_a_socket_in_its_place_is_called() {
        use std::os::unix::fs::symlink;
        let top = std::env::temp_dir().join(format!("ending-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&top);
        let at = |n: &str| {
            let d = top.join(n);
            std::fs::create_dir_all(&d).unwrap();
            d
        };
        let there = |d: &Path| has_session_socket(d.to_str().unwrap());
        let real = at("real");
        std::fs::create_dir(real.join("rouge-compositor")).unwrap();
        let _listener = UnixListener::bind(real.join("rouge-compositor/session")).unwrap();
        assert!(there(&real));
        assert!(!there(&at("empty")));
        assert!(!there(&top.join("nothing")));
        let file = at("file");
        std::fs::create_dir(file.join("rouge-compositor")).unwrap();
        std::fs::write(file.join("rouge-compositor/session"), "").unwrap();
        assert!(!there(&file));
        let link = at("link");
        std::fs::create_dir(link.join("rouge-compositor")).unwrap();
        symlink(real.join("rouge-compositor/session"), link.join("rouge-compositor/session")).unwrap();
        assert!(!there(&link));
        let folder = at("folder");
        symlink(real.join("rouge-compositor"), folder.join("rouge-compositor")).unwrap();
        assert!(!there(&folder));
        symlink(&real, top.join("runtime")).unwrap();
        assert!(!there(&top.join("runtime")));
        let _ = std::fs::remove_dir_all(&top);
    }

    // F15 (T262): bytes from a caller that holds are a protocol error: the
    // hold ends at once, not at the ceiling.
    #[test]
    fn f15_a_caller_that_sends_while_holding_is_released_at_once() {
        use std::io::Write;
        let (mut a, mut b) = UnixStream::pair().unwrap();
        a.write_all(b"more").unwrap();
        let t = Instant::now();
        let how = wait_closed(&mut b, t + std::time::Duration::from_secs(3));
        assert_eq!(how, "sent");
        assert!(t.elapsed() < std::time::Duration::from_secs(1));
        drop(a);
    }

    // H4 (T262, review round 2): bytes after a room request's first line
    // are a protocol error, however the reads were grouped: answered,
    // nothing held.
    #[test]
    fn h4_bytes_after_the_first_line_of_a_room_request_hold_nothing() {
        use std::io::{BufRead, Write};
        let (mut a, b) = UnixStream::pair().unwrap();
        a.write_all(b"{\"op\":\"room\",\"bytes\":1048576}\n{\"op\":\"ping\"}\n").unwrap();
        let t = std::thread::spawn(move || serve_one(b));
        let mut line = String::new();
        std::io::BufReader::new(&a).read_line(&mut line).unwrap();
        t.join().unwrap();
        let v: Value = serde_json::from_str(&line).unwrap();
        assert_eq!(v["ok"], json!(false), "{v}");
        assert!(v["error"].as_str().unwrap_or("").starts_with("bad request"), "{v}");
    }

    // H5: `want`, at least `bytes`; without it, `bytes`.
    #[test]
    fn h5_a_room_request_may_want_more_than_it_needs() {
        assert_eq!(room_args(&json!({"op": "room", "bytes": 5, "want": 12})).unwrap(), (5, 12));
        assert_eq!(room_args(&json!({"op": "room", "bytes": 5})).unwrap(), (5, 5));
        assert!(room_args(&json!({"op": "room", "bytes": 5, "want": 4})).is_err());
        assert!(room_args(&json!({"op": "room", "bytes": 5, "want": "x"})).is_err());
    }
}
