// SPDX-License-Identifier: MIT
//! `com.rougeos.Sleep` (com.rougeos.Sleep.varlink): the idle times, read by
//! anyone and set by an administrator. One call a connection; the threads are
//! rouge-peer's and do nothing else.

use std::os::fd::{AsFd, AsRawFd, BorrowedFd};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::time::Duration;

use rouge_peer::state::{self, SaveError};
use rouge_peer::{Caller, Kind, Slots, read_message, write_message};
use serde::Deserialize;
use tokio::sync::mpsc::UnboundedSender;

use crate::rule::{self, Times};

const MESSAGE_MAX: usize = 4096;
const FILE_MAX: usize = 4096;
const READ_TIME: Duration = Duration::from_secs(10);
const WRITE_TIME: Duration = Duration::from_secs(5);
/// Connections held at once per user ID, and in all (root apart): 20 threads.
const PER_UID: usize = 4;
const TOTAL: usize = 16;
/// Of those, how many may be watchers, so that the rest can still ask and set.
const WATCHERS: usize = 8;
/// How often a silent watcher is looked at, to see whether it has gone.
const LOOK: Duration = Duration::from_secs(30);

pub struct Shared {
    setting: PathBuf,
    defaults: PathBuf,
    /// A caller set the times: the main loop writes the desktop's file.
    taken: UnboundedSender<()>,
    /// Counts the main loop's turns, for the watchers.
    turns: Mutex<u64>,
    turned: Condvar,
    watchers: AtomicUsize,
    saving: Mutex<()>,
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

fn times(t: Times, more: bool) -> String {
    let (battery, plugged) = (t.battery.unwrap_or(0), t.plugged.unwrap_or(0));
    let continues = if more { r#","continues":true"# } else { "" };
    format!(r#"{{"parameters":{{"battery":{battery},"plugged":{plugged}}}{continues}}}"#)
}

impl Shared {
    pub fn new(setting: &Path, defaults: &Path, taken: UnboundedSender<()>) -> Shared {
        Shared {
            setting: setting.into(),
            defaults: defaults.into(),
            taken,
            turns: Mutex::new(0),
            turned: Condvar::new(),
            watchers: AtomicUsize::new(0),
            saving: Mutex::new(()),
        }
    }

    pub fn changed(&self) {
        *self.turns.lock().unwrap_or_else(|e| e.into_inner()) += 1;
        self.turned.notify_all();
    }

    fn read(&self) -> Times {
        Times::read(&self.setting, &self.defaults)
    }

    fn set(&self, times: Times) -> Answer {
        let _one = self.saving.lock().unwrap_or_else(|e| e.into_inner());
        let (Some(folder), Some(name)) = (self.setting.parent(), self.setting.file_name().and_then(|n| n.to_str())) else {
            return error("Failed");
        };
        match state::save(folder, name, times.file().as_bytes(), FILE_MAX) {
            Ok(()) => {
                let _ = self.taken.send(());
                Answer::Reply(r#"{"parameters":{}}"#.into())
            }
            Err(SaveError::NotSaved(e)) => {
                eprintln!("rouge-idle-guard: not saved: {e}");
                error("Failed")
            }
            Err(e @ SaveError::Unsure(_)) => {
                eprintln!("rouge-idle-guard: {e}");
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
            "com.rougeos.Sleep.GetTimes" if bare && !call.more => Answer::Reply(times(self.read(), false)),
            "com.rougeos.Sleep.Watch" if bare && call.more => Answer::Watch,
            "com.rougeos.Sleep.SetTimes" => {
                if !may_set {
                    return error("NotAllowed");
                }
                match battery.zip(plugged).and_then(|(b, p)| rule::may_be_set(b, p)) {
                    Some(new) if !call.more => self.set(new),
                    _ => error("InvalidParameter"),
                }
            }
            "com.rougeos.Sleep.GetTimes" | "com.rougeos.Sleep.Watch" => error("InvalidParameter"),
            _ => Answer::Reply(r#"{"error":"org.varlink.service.MethodNotFound","parameters":{}}"#.into()),
        }
    }

    fn watch(&self, stream: &mut UnixStream) {
        if self.watchers.fetch_add(1, Ordering::SeqCst) >= WATCHERS {
            let Answer::Reply(r) = error("TooManyWatchers") else { unreachable!() };
            let _ = write_message(stream, r.as_bytes(), WRITE_TIME);
        } else {
            let mut sent = None;
            loop {
                // Counted before the read: a change between them is not missed.
                let seen = *self.turns.lock().unwrap_or_else(|e| e.into_inner());
                let now = self.read();
                if sent != Some(now) {
                    if write_message(stream, times(now, true).as_bytes(), WRITE_TIME).is_err() {
                        break;
                    }
                    sent = Some(now);
                }
                let turns = self.turns.lock().unwrap_or_else(|e| e.into_inner());
                let _ = self.turned.wait_timeout_while(turns, LOOK, |t| *t == seen);
                if gone(stream.as_fd()) {
                    break;
                }
            }
        }
        self.watchers.fetch_sub(1, Ordering::SeqCst);
    }
}

/// The other end has closed, or says more than its one call.
fn gone(socket: BorrowedFd<'_>) -> bool {
    let mut byte = 0u8;
    // SAFETY: a peek of one byte into our own, without waiting.
    let n = unsafe { libc::recv(socket.as_raw_fd(), (&mut byte as *mut u8).cast(), 1, libc::MSG_PEEK | libc::MSG_DONTWAIT) };
    n >= 0 || std::io::Error::last_os_error().kind() != std::io::ErrorKind::WouldBlock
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
    let Ok(message) = read_message(&mut stream, MESSAGE_MAX, READ_TIME) else {
        return;
    };
    let may = may_set(*caller.kind() == Kind::Root, caller.is_user_unsandboxed(), &groups_of(stream.as_fd()), wheel());
    match shared.answer(&message, may) {
        Answer::Reply(reply) => {
            let _ = write_message(&mut stream, reply.as_bytes(), WRITE_TIME);
        }
        Answer::Watch => shared.watch(&mut stream),
        Answer::Restart => std::process::exit(1),
    }
}

/// On a thread of its own; the process ends where accepting does.
pub fn serve(listener: UnixListener, shared: Arc<Shared>) -> std::io::Result<()> {
    let refusal = br#"{"error":"com.rougeos.Sleep.NotAllowed","parameters":{}}"#.to_vec();
    std::thread::Builder::new().name("accept".into()).spawn(move || {
        let slots = Slots::new(PER_UID, TOTAL);
        let e = rouge_peer::serve(&listener, &slots, refusal, move |stream, caller| handle(&shared, stream, caller));
        eprintln!("rouge-idle-guard: accepting: {e}");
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
        let (taken, mut set) = tokio::sync::mpsc::unbounded_channel();
        let shared = Shared::new(&folder.join("times"), &folder.join("image"), taken);
        let call = |m: &str, may| shared.answer(m.as_bytes(), may);
        let get = r#"{"method":"com.rougeos.Sleep.GetTimes"}"#;
        let reply = |s: &str| Answer::Reply(s.into());
        assert_eq!(call(get, false), reply(r#"{"parameters":{"battery":600,"plugged":1800}}"#));
        let put = r#"{"method":"com.rougeos.Sleep.SetTimes","parameters":{"battery":300,"plugged":0}}"#;
        assert_eq!(call(put, false), error("NotAllowed"));
        assert!(set.try_recv().is_err());
        assert_eq!(call(put, true), reply(r#"{"parameters":{}}"#));
        assert!(set.try_recv().is_ok());
        assert_eq!(call(get, false), reply(r#"{"parameters":{"battery":300,"plugged":0}}"#));
        for bad in [
            r#"{"method":"com.rougeos.Sleep.SetTimes","parameters":{"battery":300}}"#,
            r#"{"method":"com.rougeos.Sleep.SetTimes","parameters":{"battery":0,"plugged":600}}"#,
            r#"{"method":"com.rougeos.Sleep.Watch"}"#,
            r#"{"method":"com.rougeos.Sleep.GetTimes","parameters":{"battery":1}}"#,
        ] {
            assert_eq!(call(bad, true), error("InvalidParameter"), "{bad}");
        }
        assert_eq!(call(r#"{"method":"com.rougeos.Sleep.Watch","more":true}"#, false), Answer::Watch);
        assert_eq!(call(r#"{"method":"com.rougeos.Sleep.GetTimes","x":1}"#, true), error("BadRequest"));
        let _ = std::fs::remove_dir_all(&folder);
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
