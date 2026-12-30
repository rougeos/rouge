// SPDX-License-Identifier: GPL-3.0-only
//! `com.rougeos.Sleep` (com.rougeos.Sleep.varlink): the idle times, read by
//! anyone and set by an administrator. One call a connection; the threads are
//! rouge-peer's and do nothing else. A second socket, with connections and
//! watchers of its own, answers `com.rougeos.StartChoice` (choice.rs).

use std::io::{Read, Write};
use std::os::fd::{AsFd, AsRawFd, BorrowedFd, OwnedFd};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

use rouge_peer::state::{self, SaveError};
use rouge_peer::{Caller, Kind, ReadError, Slots, read_message, write_message};
use serde::Deserialize;
use serde_json::{Map, Value};
use tokio::sync::Notify;

use crate::battery::{self, Charge};
use crate::choice::{self, Choice};
use crate::rule::{self, Stored, Times};

const MESSAGE_MAX: usize = 4096;
const READ_TIME: Duration = Duration::from_secs(10);
const WRITE_TIME: Duration = Duration::from_secs(5);
/// Connections held at once per user ID, and in all (root apart): 20 threads.
const PER_UID: usize = 4;
const TOTAL: usize = 16;
/// Of those, how many may be watchers, so that the rest can still ask and set.
const WATCHERS: usize = 8;
const SLEEP: &str = "com.rougeos.Sleep";
const CHOICE: &str = "com.rougeos.StartChoice";

/// The charge in whole percent, the minutes left, and whether to warn.
type Said = (u64, Option<u64>, bool);

pub struct Shared {
    folder: PathBuf,
    defaults: PathBuf,
    /// A caller set the times: the main loop looks. One notice waits at most.
    set: Arc<Notify>,
    /// A pipe to each watcher: a byte says that the times or the charge have changed.
    watchers: Mutex<Vec<UnixStream>>,
    choice_watchers: Mutex<Vec<UnixStream>>,
    saving: Mutex<()>,
    /// Whether it is on battery, and its charge in whole percent and minutes.
    charge: Mutex<(bool, Option<Said>)>,
    choice: Choice,
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|e| e.into_inner())
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Call {
    method: String,
    #[serde(default)]
    parameters: Map<String, Value>,
    #[serde(default)]
    more: bool,
}

#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields)]
struct Parameters {
    battery: Option<u64>,
    plugged: Option<u64>,
}

/// What a call ends in.
#[derive(Debug, PartialEq, Eq)]
pub enum Answer {
    Reply(String),
    Watch,
    WatchCharge,
    WatchChoice,
    /// A save that may or may not be on the disk: start again.
    Restart,
}

fn error(name: &str) -> Answer {
    Answer::Reply(format!(r#"{{"error":"com.rougeos.Sleep.{name}","parameters":{{}}}}"#))
}

fn times(t: Times, may_set: bool, more: bool) -> String {
    let (battery, plugged) = (t.battery.unwrap_or(0), t.plugged.unwrap_or(0));
    let continues = if more { r#","continues":true"# } else { "" };
    format!(r#"{{"parameters":{{"battery":{battery},"plugged":{plugged},"may_set":{may_set}}}{continues}}}"#)
}

fn charged((on_battery, charge): (bool, Option<Said>), more: bool) -> String {
    let mut all = serde_json::json!({"on_battery": on_battery, "low": false, "off_percent": battery::OFF as u64});
    if let Some((percent, minutes, low)) = charge {
        all["percent"] = percent.into();
        all["low"] = low.into();
        if let Some(minutes) = minutes {
            all["minutes"] = minutes.into();
        }
    }
    let continues = if more { r#","continues":true"# } else { "" };
    format!(r#"{{"parameters":{all}{continues}}}"#)
}

impl Shared {
    pub fn new(folder: &Path, defaults: &Path, set: Arc<Notify>) -> Shared {
        Shared { folder: folder.into(), defaults: defaults.into(), set, watchers: Mutex::new(Vec::new()), choice_watchers: Mutex::new(Vec::new()), saving: Mutex::new(()), charge: Mutex::default(), choice: Choice::new() }
    }

    /// Tells the watchers to read the times again.
    pub fn changed(&self) {
        Shared::wake(&self.watchers);
    }

    /// What the main loop read of the battery.
    pub fn charged(&self, on_battery: bool, charge: Option<Charge>, low: bool) {
        let new = (on_battery, charge.map(|c| (c.percent.round() as u64, c.minutes, low)));
        if std::mem::replace(&mut *lock(&self.charge), new) != new {
            self.changed();
        }
    }

    fn charge(&self) -> (bool, Option<Said>) {
        *lock(&self.charge)
    }

    fn wake(watchers: &Mutex<Vec<UnixStream>>) {
        for mut watcher in lock(watchers).iter() {
            // A full pipe has its notice already.
            let _ = watcher.write(&[0]);
        }
    }

    fn read(&self) -> Times {
        Times::read(&self.folder, &self.defaults).0
    }

    fn set(&self, new: Stored) -> Answer {
        let _one = lock(&self.saving);
        let old = match Stored::load(&self.folder) {
            Ok(old) => old,
            // One that makes no sense is replaced.
            Err(e) if e.kind() == std::io::ErrorKind::InvalidData => Stored::default(),
            Err(e) => {
                rouge_peer::log!("rouge-idle-guard: not saved: {e}");
                return error("Failed");
            }
        };
        match state::save(&self.folder, rule::SETTING, old.with(new).file().as_bytes(), rule::SETTING_MAX) {
            Ok(()) => {
                // Here, so that two settings in a row leave no watcher with the first.
                self.changed();
                self.set.notify_one();
                Answer::Reply(r#"{"parameters":{}}"#.into())
            }
            Err(SaveError::NotSaved(e)) => {
                rouge_peer::log!("rouge-idle-guard: not saved: {e}");
                error("Failed")
            }
            Err(e @ SaveError::Unsure(_)) => {
                rouge_peer::log!("rouge-idle-guard: {e}");
                Answer::Restart
            }
        }
    }

    /// The answer to one message; `may_set` says whether this caller may.
    pub fn answer(&self, message: &[u8], may_set: &dyn Fn() -> bool) -> Answer {
        let Ok(call) = serde_json::from_slice::<Call>(message) else {
            return error("BadRequest");
        };
        if let Some(method) = call.method.strip_prefix("com.rougeos.StartChoice.") {
            let changed = || Shared::wake(&self.choice_watchers);
            return self.choice.answer(method, &call.parameters, call.more, may_set, &changed);
        }
        let Ok(Parameters { battery, plugged }) = serde_json::from_value(Value::Object(call.parameters)) else {
            return error("BadRequest");
        };
        let bare = battery.is_none() && plugged.is_none();
        match call.method.as_str() {
            "com.rougeos.Sleep.GetTimes" if bare && !call.more => Answer::Reply(times(self.read(), may_set(), false)),
            "com.rougeos.Sleep.Watch" if bare && call.more => Answer::Watch,
            "com.rougeos.Sleep.GetCharge" if bare && !call.more => Answer::Reply(charged(self.charge(), false)),
            "com.rougeos.Sleep.WatchCharge" if bare && call.more => Answer::WatchCharge,
            "com.rougeos.Sleep.SetTimes" => {
                if !may_set() {
                    return error("NotAllowed");
                }
                match Stored::called(battery, plugged) {
                    Some(new) if !call.more => self.set(new),
                    _ => error("InvalidParameter"),
                }
            }
            "com.rougeos.Sleep.GetTimes" | "com.rougeos.Sleep.Watch" | "com.rougeos.Sleep.GetCharge" | "com.rougeos.Sleep.WatchCharge" => error("InvalidParameter"),
            _ => Answer::Reply(r#"{"error":"org.varlink.service.MethodNotFound","parameters":{}}"#.into()),
        }
    }

    /// The times now and at each change, until the caller goes.
    fn watch(&self, stream: &mut UnixStream, may_set: &dyn Fn() -> bool) {
        let full = || error("TooManyWatchers");
        self.follow(&self.watchers, stream, full, None, || self.read(), |t| (times(*t, may_set(), true), false));
    }

    /// The charge now and at each change, until the caller goes.
    fn watch_charge(&self, stream: &mut UnixStream) {
        let full = || error("TooManyWatchers");
        self.follow(&self.watchers, stream, full, None, || self.charge(), |c| (charged(*c, true), false));
    }

    /// What `now` reads, as `say` words it, at once and at each change: a
    /// notice to `list`, or something to read on `also`. `say` also tells
    /// whether its message ends the watch.
    fn follow<T: PartialEq>(
        &self,
        list: &Mutex<Vec<UnixStream>>,
        stream: &mut UnixStream,
        full: impl Fn() -> Answer,
        also: Option<OwnedFd>,
        now: impl Fn() -> T,
        say: impl Fn(&T) -> (String, bool),
    ) {
        let Ok((mut notice, ours)) = UnixStream::pair() else {
            return;
        };
        if notice.set_nonblocking(true).and_then(|()| ours.set_nonblocking(true)).is_err() {
            return;
        }
        let place = ours.as_raw_fd();
        {
            let mut watchers = lock(list);
            if watchers.len() >= WATCHERS {
                drop(watchers);
                let Answer::Reply(r) = full() else { return };
                let _ = write_message(stream, r.as_bytes(), WRITE_TIME);
                return;
            }
            watchers.push(ours);
        }
        let mut sent = None;
        loop {
            let now = now();
            if sent.as_ref() != Some(&now) {
                let (message, last) = say(&now);
                if write_message(stream, message.as_bytes(), WRITE_TIME).is_err() || last {
                    break;
                }
                sent = Some(now);
            }
            if !told(stream.as_fd(), notice.as_fd(), also.as_ref().map(|f| f.as_fd())) {
                break;
            }
            let mut bytes = [0u8; 16];
            while notice.read(&mut bytes).is_ok_and(|n| n > 0) {}
            if let Some(also) = &also {
                let mut events = [0u8; 4096];
                // SAFETY: reads into our own buffer; the descriptor does not block.
                while unsafe { libc::read(also.as_raw_fd(), events.as_mut_ptr().cast(), events.len()) } > 0 {}
            }
        }
        lock(list).retain(|w| w.as_raw_fd() != place);
    }
}

/// Waits for a notice. False when the caller has gone, or says more than its
/// one call.
fn told(caller: BorrowedFd<'_>, notice: BorrowedFd<'_>, also: Option<BorrowedFd<'_>>) -> bool {
    // poll passes over a descriptor of -1.
    let also = also.map_or(-1, |f| f.as_raw_fd());
    let mut all = [caller.as_raw_fd(), notice.as_raw_fd(), also].map(|fd| libc::pollfd { fd, events: libc::POLLIN, revents: 0 });
    loop {
        // SAFETY: three pollfds of ours, no time limit.
        let r = unsafe { libc::poll(all.as_mut_ptr(), 3, -1) };
        if r > 0 {
            return all[0].revents == 0;
        }
        if std::io::Error::last_os_error().kind() != std::io::ErrorKind::Interrupted {
            return false;
        }
    }
}

/// Who may set the times: root, and an administrator outside a sandbox. The one
/// place that says so. Asked anew for each answer, a watcher's too.
fn may_set(caller: &Caller) -> bool {
    *caller.kind() == Kind::Root || caller.is_administrator()
}

fn refused(interface: &str, name: &str) -> Vec<u8> {
    format!(r#"{{"error":"{interface}.{name}","parameters":{{}}}}"#).into_bytes()
}

fn handle(shared: &Shared, mut stream: UnixStream, caller: Caller, interface: &str) {
    let message = match read_message(&mut stream, MESSAGE_MAX, READ_TIME) {
        Ok(message) => message,
        Err(e) => {
            if matches!(e, ReadError::TooLong) {
                let _ = write_message(&mut stream, &refused(interface, "BadRequest"), WRITE_TIME);
            }
            return;
        }
    };
    let may = || may_set(&caller);
    match shared.answer(&message, &may) {
        Answer::Reply(reply) => {
            let _ = write_message(&mut stream, reply.as_bytes(), WRITE_TIME);
        }
        Answer::Watch => shared.watch(&mut stream, &may),
        Answer::WatchCharge => shared.watch_charge(&mut stream),
        Answer::WatchChoice => {
            let full = || choice::error("TooManyWatchers");
            // A watch that would not see a disk go is none.
            let Some(devices) = shared.choice.disks.watch() else {
                let _ = write_message(&mut stream, &refused(CHOICE, "Failed"), WRITE_TIME);
                return;
            };
            let say = |s: &Option<choice::View>| (choice::message(s.as_ref(), may(), true), s.is_none());
            shared.follow(&shared.choice_watchers, &mut stream, full, Some(devices), || shared.choice.view(), say);
        }
        Answer::Restart => std::process::exit(1),
    }
}

/// Each socket on a thread of its own, with its own connections; the process
/// ends where accepting does.
pub fn serve(sleep: UnixListener, choice: UnixListener, shared: Arc<Shared>) -> std::io::Result<()> {
    for (listener, interface) in [(sleep, SLEEP), (choice, CHOICE)] {
        let shared = shared.clone();
        std::thread::Builder::new().name("accept".into()).spawn(move || {
            let slots = Slots::new(PER_UID, TOTAL);
            let refusal = refused(interface, "NotAllowed");
            let e = rouge_peer::serve(&listener, &slots, refusal, move |stream, caller| handle(&shared, stream, caller, interface));
            rouge_peer::log!("rouge-idle-guard: accepting: {e}");
            std::process::exit(1);
        })?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicBool, Ordering::SeqCst};

    #[test]
    fn the_calls() {
        let folder = std::env::temp_dir().join(format!("rouge-idle-guard-calls-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(folder.join("image")).unwrap();
        std::fs::write(folder.join("image/50.conf"), "battery=600\nplugged=1800\n").unwrap();
        let shared = Shared::new(&folder, &folder.join("image"), Arc::default());
        let call = |m: &str, may| shared.answer(m.as_bytes(), &|| may);
        let get = r#"{"method":"com.rougeos.Sleep.GetTimes"}"#;
        let reply = |s: &str| Answer::Reply(s.into());
        assert_eq!(call(get, false), reply(r#"{"parameters":{"battery":600,"plugged":1800,"may_set":false}}"#));
        let put = |p: &str| format!(r#"{{"method":"com.rougeos.Sleep.SetTimes","parameters":{p}}}"#);
        assert_eq!(call(&put(r#"{"plugged":0}"#), false), error("NotAllowed"));
        assert_eq!(call(&put(r#"{"plugged":0}"#), true), reply(r#"{"parameters":{}}"#));
        assert_eq!(call(get, true), reply(r#"{"parameters":{"battery":600,"plugged":0,"may_set":true}}"#));
        assert_eq!(call(&put(r#"{"battery":300}"#), true), reply(r#"{"parameters":{}}"#));
        assert_eq!(call(get, true), reply(r#"{"parameters":{"battery":300,"plugged":0,"may_set":true}}"#));
        let charge = r#"{"method":"com.rougeos.Sleep.GetCharge"}"#;
        assert_eq!(call(charge, false), reply(r#"{"parameters":{"low":false,"off_percent":3,"on_battery":false}}"#));
        shared.charged(true, Some(Charge { percent: 8.4, minutes: Some(20), charger: false, drains: true }), true);
        assert_eq!(call(charge, false), reply(r#"{"parameters":{"low":true,"minutes":20,"off_percent":3,"on_battery":true,"percent":8}}"#));
        assert_eq!(call(r#"{"method":"com.rougeos.Sleep.WatchCharge","more":true}"#, false), Answer::WatchCharge);
        for bad in [put("{}"), put(r#"{"battery":0}"#), put(r#"{"battery":600,"plugged":1}"#),
                    r#"{"method":"com.rougeos.Sleep.Watch"}"#.into(),
                    r#"{"method":"com.rougeos.Sleep.GetTimes","parameters":{"battery":1}}"#.into()] {
            assert_eq!(call(&bad, true), error("InvalidParameter"), "{bad}");
        }
        assert_eq!(call(r#"{"method":"com.rougeos.Sleep.Watch","more":true}"#, false), Answer::Watch);
        assert_eq!(call(r#"{"method":"com.rougeos.Sleep.GetTimes","x":1}"#, true), error("BadRequest"));
        for bad in [r#"{"seconds":-1}"#, r#"{"seconds":3,"x":1}"#] {
            let m = format!(r#"{{"method":"com.rougeos.StartChoice.SetSeconds","parameters":{bad}}}"#);
            assert_eq!(call(&m, true), choice::error("InvalidParameter"), "{bad}");
        }
        let _ = std::fs::remove_dir_all(&folder);
    }

    #[test]
    fn a_watcher_frees_its_place() {
        let (caller, service) = UnixStream::pair().unwrap();
        let (_notice, other) = UnixStream::pair().unwrap();
        drop(caller);
        assert!(!told(service.as_fd(), other.as_fd(), None));
    }

    #[test]
    fn a_watch_ends_with_its_error() {
        let shared = Shared::new(Path::new("/nonexistent"), Path::new("/nonexistent"), Arc::default());
        let (mut caller, mut service) = UnixStream::pair().unwrap();
        std::thread::scope(|s| {
            let watch = s.spawn(|| {
                let full = || error("TooManyWatchers");
                shared.follow(&shared.choice_watchers, &mut service, full, None, || (), |()| ("an error".into(), true));
            });
            assert_eq!(read_message(&mut caller, MESSAGE_MAX, READ_TIME).unwrap(), b"an error");
            let end = std::time::Instant::now() + Duration::from_secs(5);
            while !watch.is_finished() && std::time::Instant::now() < end {
                std::thread::sleep(Duration::from_millis(10));
            }
            let over = watch.is_finished();
            drop(caller);
            assert!(over, "the watch goes on");
        });
        assert!(lock(&shared.choice_watchers).is_empty());
    }

    /// Whether they may is asked for each message, also on a connection that began
    /// while they could.
    #[test]
    fn a_watcher_hears_whether_they_may_at_that_moment() {
        let folder = std::env::temp_dir().join(format!("rouge-idle-guard-watch-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(folder.join("image")).unwrap();
        std::fs::write(folder.join("image/50.conf"), "battery=600\nplugged=1800\n").unwrap();
        let shared = Shared::new(&folder, &folder.join("image"), Arc::default());
        let right = AtomicBool::new(true);
        let (mut caller, mut service) = UnixStream::pair().unwrap();
        std::thread::scope(|s| {
            s.spawn(|| shared.watch(&mut service, &|| right.load(SeqCst)));
            let mut hears = || String::from_utf8(read_message(&mut caller, MESSAGE_MAX, READ_TIME).unwrap()).unwrap();
            assert_eq!(hears(), times(Times { battery: Some(600), plugged: Some(1800) }, true, true));
            for (plugged, may) in [(300, false), (400, true)] {
                right.store(may, SeqCst);
                assert_ne!(shared.set(Stored::called(None, Some(plugged)).unwrap()), error("Failed"));
                assert_eq!(hears(), times(Times { battery: Some(600), plugged: Some(plugged) }, may, true));
            }
            drop(caller);
        });
        let _ = std::fs::remove_dir_all(&folder);
    }
}
