//! rouge-example: the system half of the skeleton of a service on Rouge
//! (os/docs/service.md). Socket-activated, as its own user, with no
//! capability. It speaks Varlink on /run/rouge-example/socket, one call
//! per connection:
//!
//!   org.rouge.Example.Count()  a user's own processes and root: adds one to
//!                              the caller's counter, kept in the machine
//!                              area, and returns it with a MAC made with the
//!                              service's secret. Refused to a sandbox and
//!                              to a system unit that is not root.
//!   org.rouge.Example.Reset()  root only: sets every counter to zero.
//!
//! The accept path is rouge_peer::serve: on the accepting thread the caller
//! is checked, then it takes a slot, and only then is a thread made, which
//! reads one bounded message and answers it. A refused caller gets
//! `NotAllowed` and the connection is closed; nothing of it is read.

mod common;

use common::*;
use rouge_peer::state::{self, SaveError};
use rouge_peer::{read_message, write_message, Caller, Kind, Sandbox, Slots};
use std::collections::BTreeMap;
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

const READ_TIME: Duration = Duration::from_secs(10);
const WRITE_TIME: Duration = Duration::from_secs(5);
/// Per user ID and in all (root apart): PER_UID + TOTAL threads serve
/// callers, made at the start; with the accepting thread, 37, which is
/// TasksMax= in the unit.
const PER_UID: usize = 4;
const TOTAL: usize = 32;
/// The longest counts.json, for the writer and the reader alike.
const COUNTS_MAX: usize = 64 << 10;
const COUNTS: &str = "counts.json";

struct Service {
    dir: PathBuf,
    secret: Vec<u8>,
    counts: Mutex<Counters>,
    /// state::save; another in the tests.
    save: fn(&std::path::Path, &str, &[u8], usize) -> Result<(), SaveError>,
}

/// The counters, and whether a save may have left the disk unlike them.
/// Once `broken`, set under the same lock as the save, nothing more is
/// saved: every call is told to restart, until the process has exited.
#[derive(Default)]
struct Counters {
    map: BTreeMap<u32, u64>,
    broken: Option<String>,
}

/// What a call ends in: a reply, or the end of the service (a save that
/// may or may not be on the disk: start again from what the disk holds).
#[derive(Debug, PartialEq, Eq)]
enum Answer {
    Reply(String),
    Restart(String),
}

/// counts.json: `[[uid, count], ...]`, user IDs in increasing order, each
/// once. Anything else stops the service: it does not guess, and does not
/// start again from zero.
fn parse_counts(b: &[u8]) -> Result<BTreeMap<u32, u64>, String> {
    let v: Vec<(u32, u64)> = serde_json::from_slice(b).map_err(|e| e.to_string())?;
    if !v.windows(2).all(|w| w[0].0 < w[1].0) {
        return Err("user IDs out of order or repeated".into());
    }
    Ok(v.into_iter().collect())
}

fn format_counts(m: &BTreeMap<u32, u64>) -> Vec<u8> {
    serde_json::to_vec(&m.iter().collect::<Vec<_>>()).expect("numbers")
}

fn error(name: &str) -> String {
    let e = ErrorReply { error: format!("{INTERFACE}.{name}"), parameters: NoParameters {} };
    serde_json::to_string(&e).expect("strings")
}

/// The caller, for the log: its user ID and class, and a sandbox's app.
fn who(c: &Caller) -> String {
    match c.kind() {
        Kind::User { sandbox: Sandbox::Flatpak { app_id } } => format!("uid {} (sandbox {app_id})", c.uid()),
        _ => format!("uid {} ({})", c.uid(), c.class()),
    }
}

impl Service {
    /// The counters, unless a save has made them unsure.
    fn counters(&self) -> Result<std::sync::MutexGuard<'_, Counters>, Answer> {
        let m = self.counts.lock().unwrap_or_else(|e| e.into_inner());
        match &m.broken {
            Some(why) => Err(Answer::Restart(why.clone())),
            None => Ok(m),
        }
    }

    /// Publish `next` as the counters: on disk first, then in memory. A
    /// save that did not happen leaves both as they were (a user with no
    /// counter still has none). A save that may have happened marks them
    /// broken before the lock is let go.
    fn publish(&self, m: &mut Counters, next: BTreeMap<u32, u64>) -> Result<(), Answer> {
        match (self.save)(&self.dir, COUNTS, &format_counts(&next), COUNTS_MAX) {
            Ok(()) => {
                m.map = next;
                Ok(())
            }
            Err(SaveError::NotSaved(e)) => {
                rouge_peer::log!("rouge-example: not saved: {e}");
                Err(Answer::Reply(error("Failed")))
            }
            Err(e @ SaveError::Unsure(_)) => {
                m.broken = Some(e.to_string());
                Err(Answer::Restart(e.to_string()))
            }
        }
    }

    /// One more for `uid`.
    fn count(&self, uid: u32) -> Result<u64, Answer> {
        let mut m = self.counters()?;
        let Some(n) = m.map.get(&uid).copied().unwrap_or(0).checked_add(1) else {
            return Err(Answer::Reply(error("Failed")));
        };
        let mut next = m.map.clone();
        next.insert(uid, n);
        self.publish(&mut m, next)?;
        Ok(n)
    }

    /// Every counter to zero.
    fn reset(&self) -> Result<(), Answer> {
        let mut m = self.counters()?;
        self.publish(&mut m, BTreeMap::new())
    }

    fn call(&self, c: &Caller, call: &Call) -> Answer {
        match call.method.as_str() {
            "org.rouge.Example.Count" => {
                if !(c.is_user_unsandboxed() || *c.kind() == Kind::Root) {
                    rouge_peer::log!("rouge-example: {}: Count refused", who(c));
                    return Answer::Reply(error("NotAllowed"));
                }
                let n = match self.count(c.uid()) {
                    Ok(n) => n,
                    Err(a) => return a,
                };
                rouge_peer::log!("rouge-example: {}: Count {n}", who(c));
                let mac = mac(&self.secret, &mac_text(c.uid(), n));
                let r = CountReply { parameters: Counted { uid: c.uid(), count: n, class: c.class().into(), mac } };
                Answer::Reply(serde_json::to_string(&r).expect("plain fields"))
            }
            "org.rouge.Example.Reset" => {
                if *c.kind() != Kind::Root {
                    rouge_peer::log!("rouge-example: {}: Reset refused", who(c));
                    return Answer::Reply(error("NotAllowed"));
                }
                if let Err(a) = self.reset() {
                    return a;
                }
                rouge_peer::log!("rouge-example: {}: Reset", who(c));
                Answer::Reply(serde_json::to_string(&EmptyReply { parameters: NoParameters {} }).expect("empty"))
            }
            _ => {
                rouge_peer::log!("rouge-example: {}: no such method", who(c));
                Answer::Reply(serde_json::to_string(&ErrorReply { error: "org.varlink.service.MethodNotFound".into(), parameters: NoParameters {} }).expect("strings"))
            }
        }
    }
}

/// One checked caller holding a slot, on its own thread.
fn handle(svc: &Service, mut s: UnixStream, c: Caller) {
    let b = match read_message(&mut s, MESSAGE_MAX, READ_TIME) {
        Ok(b) => b,
        Err(e) => {
            // Costs the caller nothing but a connection: logged sparingly
            // (the first, then one in a thousand), so that it cannot fill
            // the journal and push the other lines out (seen in SV12).
            static N: AtomicU64 = AtomicU64::new(0);
            let n = N.fetch_add(1, Ordering::Relaxed);
            if n % 1000 == 0 {
                rouge_peer::log!("rouge-example: {}: no message ({e:?}; {} so far)", who(&c), n + 1);
            }
            return;
        }
    };
    let answer = match serde_json::from_slice::<Call>(&b) {
        Ok(call) => svc.call(&c, &call),
        Err(_) => {
            rouge_peer::log!("rouge-example: {}: bad request", who(&c));
            Answer::Reply(error("BadRequest"))
        }
    };
    match answer {
        Answer::Reply(r) => {
            let _ = write_message(&mut s, r.as_bytes(), WRITE_TIME);
        }
        Answer::Restart(why) => {
            rouge_peer::log!("rouge-example: {why}; stopping, to start again from the disk");
            std::process::exit(1);
        }
    }
}

fn die(what: &str, e: impl std::fmt::Display) -> ! {
    rouge_peer::log!("rouge-example: {what}: {e}");
    std::process::exit(1)
}

fn main() {
    let l = rouge_peer::listen_activated().unwrap_or_else(|e| die("the socket", e));
    let dir = state::state_dir().unwrap_or_else(|e| die("the state folder", e));
    let secret = state::secret(&dir, "secret", SECRET_LEN).unwrap_or_else(|e| die("the secret", e));
    let counts = match state::load(&dir, COUNTS, COUNTS_MAX) {
        Ok(None) => BTreeMap::new(),
        Ok(Some(b)) => parse_counts(&b).unwrap_or_else(|e| die("counts.json is unreadable; stopping", e)),
        Err(e) => die("counts.json; stopping", e),
    };
    let svc = Arc::new(Service { dir, secret, counts: Mutex::new(Counters { map: counts, broken: None }), save: state::save });
    let slots = Slots::new(PER_UID, TOTAL);
    rouge_peer::log!("rouge-example: ready");
    let e = rouge_peer::serve(&l, &slots, error("NotAllowed").into_bytes(), move |s, c| handle(&svc, s, c));
    die("accepting; stopping", e)
}

#[cfg(test)]
mod tests {
    use super::*;

    // Astra C7, Neon C1 and S5: a call is a Call or a BadRequest; what a
    // caller sends is never sent back, and nothing nested is walked.
    #[test]
    fn calls_are_typed() {
        let ok = |s: &str| serde_json::from_slice::<Call>(s.as_bytes()).is_ok();
        assert!(ok(r#"{"method":"org.rouge.Example.Count"}"#));
        assert!(ok(r#"{"method":"org.rouge.Example.Count","parameters":{}}"#));
        assert!(!ok(r#"{"error":"spoofed","parameters":{}}"#));
        assert!(!ok(r#"{"method":"org.rouge.Example.Count","parameters":{"a":1}}"#));
        assert!(!ok(r#"{"method":"org.rouge.Example.Count","oneway":true}"#));
        assert!(!ok(r#"{"method":7}"#));
        // Astra F5: parameters are {} or absent; objects only.
        assert!(!ok(r#"{"method":"org.rouge.Example.Count","parameters":null}"#));
        assert!(!ok(r#"{"method":"org.rouge.Example.Count","parameters":[]}"#));
        assert!(!ok(r#"["org.rouge.Example.Count"]"#));
        assert!(!ok(r#"["org.rouge.Example.Count",{}]"#));
        assert!(!ok(r#"{"method":"org.rouge.Example.Count","method":"org.rouge.Example.Reset"}"#));
        assert!(!ok(r#"{"method":"org.rouge.Example.Count","parameters":{},"parameters":{}}"#));
        assert!(!ok(r#"{}"#));
        assert!(!ok(""));
        let deep = format!(r#"{{"method":"x","parameters":{}1{}}}"#, r#"{"a":"#.repeat(2000), "}".repeat(2000));
        assert!(!ok(&deep));
        let deep = format!(r#"{{"x":{}1{}}}"#, "[".repeat(100_000), "]".repeat(100_000));
        assert!(!ok(&deep));
    }

    // Astra C3, Neon C6: counts.json is read strictly.
    #[test]
    fn counts_are_read_strictly() {
        let m = parse_counts(b"[[1000,4],[1001,7]]").unwrap();
        assert_eq!(m.into_iter().collect::<Vec<_>>(), vec![(1000, 4), (1001, 7)]);
        for bad in [
            r#"{"1000":4}"#,
            r#"[[1000,4],[1000,5]]"#,
            r#"[[1001,1],[1000,1]]"#,
            r#"[[1000.0,4]]"#,
            r#"[["1000",4]]"#,
            r#"[[-1,4]]"#,
            r#"[[4294967296,4]]"#,
            r#"[[1000,4,5]]"#,
            r#"[[1000,4]] x"#,
        ] {
            assert!(parse_counts(bad.as_bytes()).is_err(), "{bad}");
        }
        let m: BTreeMap<u32, u64> = [(0, 1), (1000, u64::MAX), (u32::MAX - 1, 3)].into_iter().collect();
        assert_eq!(parse_counts(&format_counts(&m)).unwrap(), m, "round trip");
    }

    fn svc(dir: PathBuf) -> Service {
        Service { dir, secret: vec![7; 32], counts: Mutex::default(), save: state::save }
    }

    // Astra F1, Neon 3: after a save that may or may not be on the disk, the
    // service is between that answer and its exit. Nothing more is saved in
    // that time, by any call: each is told to restart, and the disk keeps
    // what the unsure save left.
    #[test]
    fn after_an_unsure_save_nothing_more_is_saved() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        static SAVES: AtomicUsize = AtomicUsize::new(0);
        fn first_unsure(_: &std::path::Path, _: &str, _: &[u8], _: usize) -> Result<(), SaveError> {
            match SAVES.fetch_add(1, Ordering::SeqCst) {
                0 => Ok(()),
                1 => Err(SaveError::Unsure(std::io::Error::other("sync"))),
                _ => Ok(()),
            }
        }
        let mut s = svc(PathBuf::from("/nonexistent"));
        s.save = first_unsure;
        assert_eq!(s.count(1000), Ok(1));
        // The unsure one; this thread now stands where handle() would exit.
        assert!(matches!(s.count(1001), Err(Answer::Restart(_))));
        // Another call, on another thread, before that exit.
        let s = Arc::new(s);
        let s2 = s.clone();
        let other = std::thread::spawn(move || s2.count(1000)).join().unwrap();
        assert!(matches!(other, Err(Answer::Restart(_))), "{other:?}");
        assert!(matches!(s.reset(), Err(Answer::Restart(_))));
        assert_eq!(SAVES.load(Ordering::SeqCst), 2, "a save after the unsure one");
    }

    // Astra C5, Neon C6: a failed save leaves the counters as they were; a
    // user who had none still has none.
    #[test]
    fn a_failed_save_restores_absence() {
        let s = svc(PathBuf::from("/nonexistent/rouge-example-test"));
        assert_eq!(s.count(1000), Err(Answer::Reply(error("Failed"))));
        assert!(s.counts.lock().unwrap().map.is_empty());
    }

    #[test]
    fn counts_are_saved_then_kept() {
        let d = std::env::temp_dir().join(format!("rouge-example-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir(&d).unwrap();
        let s = svc(d.clone());
        assert_eq!(s.count(1000), Ok(1));
        assert_eq!(s.count(1000), Ok(2));
        assert_eq!(s.count(1001), Ok(1));
        assert_eq!(std::fs::read(d.join(COUNTS)).unwrap(), b"[[1000,2],[1001,1]]");
        s.counts.lock().unwrap().map.insert(5, u64::MAX);
        assert_eq!(s.count(5), Err(Answer::Reply(error("Failed"))), "no overflow");
        let _ = std::fs::remove_dir_all(&d);
    }
}
