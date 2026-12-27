// SPDX-License-Identifier: MIT
//! `com.rougeos.Sleep` (com.rougeos.Sleep.varlink): the idle times, read by
//! anyone and set by an administrator. One call a connection; the threads are
//! rouge-peer's and do nothing else.

use std::io::{Read, Write};
use std::os::fd::{AsFd, AsRawFd, BorrowedFd};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

use rouge_peer::state::{self, SaveError};
use rouge_peer::{Caller, Kind, ReadError, Slots, read_message, write_message};
use serde::Deserialize;
use tokio::sync::Notify;

use crate::rule::{self, Stored, Times};

const MESSAGE_MAX: usize = 4096;
const READ_TIME: Duration = Duration::from_secs(10);
const WRITE_TIME: Duration = Duration::from_secs(5);
/// Connections held at once per user ID, and in all (root apart): 20 threads.
const PER_UID: usize = 4;
const TOTAL: usize = 16;
/// Of those, how many may be watchers, so that the rest can still ask and set.
const WATCHERS: usize = 8;

pub struct Shared {
    folder: PathBuf,
    defaults: PathBuf,
    /// A caller set the times: the main loop looks. One notice waits at most.
    set: Arc<Notify>,
    /// A pipe to each watcher: a byte says that the times have changed.
    watchers: Mutex<Vec<UnixStream>>,
    saving: Mutex<()>,
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|e| e.into_inner())
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Call {
    method: String,
    #[serde(default)]
    parameters: Parameters,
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

impl Shared {
    pub fn new(folder: &Path, defaults: &Path, set: Arc<Notify>) -> Shared {
        Shared { folder: folder.into(), defaults: defaults.into(), set, watchers: Mutex::new(Vec::new()), saving: Mutex::new(()) }
    }

    /// Tells the watchers to read the times again.
    pub fn changed(&self) {
        for mut watcher in lock(&self.watchers).iter() {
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
    pub fn answer(&self, message: &[u8], may_set: bool) -> Answer {
        let Ok(call) = serde_json::from_slice::<Call>(message) else {
            return error("BadRequest");
        };
        let Parameters { battery, plugged } = call.parameters;
        let bare = battery.is_none() && plugged.is_none();
        match call.method.as_str() {
            "com.rougeos.Sleep.GetTimes" if bare && !call.more => Answer::Reply(times(self.read(), may_set, false)),
            "com.rougeos.Sleep.Watch" if bare && call.more => Answer::Watch,
            "com.rougeos.Sleep.SetTimes" => {
                if !may_set {
                    return error("NotAllowed");
                }
                match Stored::called(battery, plugged) {
                    Some(new) if !call.more => self.set(new),
                    _ => error("InvalidParameter"),
                }
            }
            "com.rougeos.Sleep.GetTimes" | "com.rougeos.Sleep.Watch" => error("InvalidParameter"),
            _ => Answer::Reply(r#"{"error":"org.varlink.service.MethodNotFound","parameters":{}}"#.into()),
        }
    }

    /// The times now and at each change, until the caller goes.
    fn watch(&self, stream: &mut UnixStream, may_set: bool) {
        let Ok((mut notice, ours)) = UnixStream::pair() else {
            return;
        };
        if notice.set_nonblocking(true).and_then(|()| ours.set_nonblocking(true)).is_err() {
            return;
        }
        let place = ours.as_raw_fd();
        {
            let mut watchers = lock(&self.watchers);
            if watchers.len() >= WATCHERS {
                drop(watchers);
                let Answer::Reply(r) = error("TooManyWatchers") else { return };
                let _ = write_message(stream, r.as_bytes(), WRITE_TIME);
                return;
            }
            watchers.push(ours);
        }
        let mut sent = None;
        loop {
            let now = self.read();
            if sent != Some(now) {
                if write_message(stream, times(now, may_set, true).as_bytes(), WRITE_TIME).is_err() {
                    break;
                }
                sent = Some(now);
            }
            if !told(stream.as_fd(), notice.as_fd()) {
                break;
            }
            let mut bytes = [0u8; 16];
            while notice.read(&mut bytes).is_ok_and(|n| n > 0) {}
        }
        lock(&self.watchers).retain(|w| w.as_raw_fd() != place);
    }
}

/// Waits for a notice. False when the caller has gone, or says more than its
/// one call.
fn told(caller: BorrowedFd<'_>, notice: BorrowedFd<'_>) -> bool {
    let mut both = [caller, notice].map(|fd| libc::pollfd { fd: fd.as_raw_fd(), events: libc::POLLIN, revents: 0 });
    loop {
        // SAFETY: two pollfds of ours, no time limit.
        let r = unsafe { libc::poll(both.as_mut_ptr(), 2, -1) };
        if r > 0 {
            return both[0].revents == 0;
        }
        if std::io::Error::last_os_error().kind() != std::io::ErrorKind::Interrupted {
            return false;
        }
    }
}

/// Who may set the times: root, and an administrator (wheel) outside a
/// sandbox. The one place that says so.
fn may_set(root: bool, unsandboxed_user: bool, groups: &[u32], wheel: Option<u32>) -> bool {
    root || (unsandboxed_user && wheel.is_some_and(|w| groups.contains(&w)))
}

/// The groups the caller's process had when it connected, as the kernel says:
/// its own and the supplementary ones. None where it does not say.
fn groups_of(socket: BorrowedFd<'_>) -> Vec<u32> {
    let mut groups = vec![0u32; 1024];
    let mut len = std::mem::size_of_val(&groups[..]) as libc::socklen_t;
    // SAFETY: at most `len` bytes are written, into a buffer of that size.
    let r = unsafe {
        libc::getsockopt(socket.as_raw_fd(), libc::SOL_SOCKET, libc::SO_PEERGROUPS, groups.as_mut_ptr().cast(), &mut len)
    };
    if r != 0 {
        return Vec::new();
    }
    groups.truncate(len as usize / std::mem::size_of::<u32>());
    let mut cred = libc::ucred { pid: 0, uid: 0, gid: u32::MAX };
    let mut len = std::mem::size_of::<libc::ucred>() as libc::socklen_t;
    // SAFETY: getsockopt fills one ucred.
    let r = unsafe { libc::getsockopt(socket.as_raw_fd(), libc::SOL_SOCKET, libc::SO_PEERCRED, (&mut cred as *mut libc::ucred).cast(), &mut len) };
    if r == 0 {
        groups.push(cred.gid);
    }
    groups
}

fn wheel() -> Option<u32> {
    let group = std::fs::read_to_string("/etc/group").ok()?;
    group.lines().find_map(|l| l.strip_prefix("wheel:")?.split(':').nth(1)?.parse().ok())
}

fn handle(shared: &Shared, mut stream: UnixStream, caller: Caller) {
    let message = match read_message(&mut stream, MESSAGE_MAX, READ_TIME) {
        Ok(message) => message,
        Err(e) => {
            if let (ReadError::TooLong, Answer::Reply(r)) = (e, error("BadRequest")) {
                let _ = write_message(&mut stream, r.as_bytes(), WRITE_TIME);
            }
            return;
        }
    };
    let may = may_set(*caller.kind() == Kind::Root, caller.is_user_unsandboxed(), &groups_of(stream.as_fd()), wheel());
    match shared.answer(&message, may) {
        Answer::Reply(reply) => {
            let _ = write_message(&mut stream, reply.as_bytes(), WRITE_TIME);
        }
        Answer::Watch => shared.watch(&mut stream, may),
        Answer::Restart => std::process::exit(1),
    }
}

/// On a thread of its own; the process ends where accepting does.
pub fn serve(listener: UnixListener, shared: Arc<Shared>) -> std::io::Result<()> {
    let refusal = br#"{"error":"com.rougeos.Sleep.NotAllowed","parameters":{}}"#.to_vec();
    std::thread::Builder::new().name("accept".into()).spawn(move || {
        let slots = Slots::new(PER_UID, TOTAL);
        let e = rouge_peer::serve(&listener, &slots, refusal, move |stream, caller| handle(&shared, stream, caller));
        rouge_peer::log!("rouge-idle-guard: accepting: {e}");
        std::process::exit(1);
    })?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_calls() {
        let folder = std::env::temp_dir().join(format!("rouge-idle-guard-calls-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(folder.join("image")).unwrap();
        std::fs::write(folder.join("image/50.conf"), "battery=600\nplugged=1800\n").unwrap();
        let shared = Shared::new(&folder, &folder.join("image"), Arc::default());
        let call = |m: &str, may| shared.answer(m.as_bytes(), may);
        let get = r#"{"method":"com.rougeos.Sleep.GetTimes"}"#;
        let reply = |s: &str| Answer::Reply(s.into());
        assert_eq!(call(get, false), reply(r#"{"parameters":{"battery":600,"plugged":1800,"may_set":false}}"#));
        let put = |p: &str| format!(r#"{{"method":"com.rougeos.Sleep.SetTimes","parameters":{p}}}"#);
        assert_eq!(call(&put(r#"{"plugged":0}"#), false), error("NotAllowed"));
        assert_eq!(call(&put(r#"{"plugged":0}"#), true), reply(r#"{"parameters":{}}"#));
        assert_eq!(call(get, true), reply(r#"{"parameters":{"battery":600,"plugged":0,"may_set":true}}"#));
        assert_eq!(call(&put(r#"{"battery":300}"#), true), reply(r#"{"parameters":{}}"#));
        assert_eq!(call(get, true), reply(r#"{"parameters":{"battery":300,"plugged":0,"may_set":true}}"#));
        for bad in [put("{}"), put(r#"{"battery":0}"#), put(r#"{"battery":600,"plugged":1}"#),
                    r#"{"method":"com.rougeos.Sleep.Watch"}"#.into(),
                    r#"{"method":"com.rougeos.Sleep.GetTimes","parameters":{"battery":1}}"#.into()] {
            assert_eq!(call(&bad, true), error("InvalidParameter"), "{bad}");
        }
        assert_eq!(call(r#"{"method":"com.rougeos.Sleep.Watch","more":true}"#, false), Answer::Watch);
        assert_eq!(call(r#"{"method":"com.rougeos.Sleep.GetTimes","x":1}"#, true), error("BadRequest"));
        let _ = std::fs::remove_dir_all(&folder);
    }

    #[test]
    fn a_watcher_frees_its_place() {
        let (caller, service) = UnixStream::pair().unwrap();
        let (_notice, other) = UnixStream::pair().unwrap();
        drop(caller);
        assert!(!told(service.as_fd(), other.as_fd()));
    }

    #[test]
    fn who_may_set() {
        assert!(may_set(true, false, &[], None));
        assert!(may_set(false, true, &[1000, 998], Some(998)));
        assert!(!may_set(false, true, &[1000], Some(998)));
        assert!(!may_set(false, false, &[998], Some(998)), "a sandbox or a system unit");
        assert!(!may_set(false, true, &[998], None));
    }
}
