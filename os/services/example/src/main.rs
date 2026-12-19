//! rouge-example: the system half of the skeleton of a service on Rouge
//! (os/docs/service.md). Socket-activated, as its own user, with no
//! capability. It speaks Varlink on /run/rouge-example/socket, one call
//! per connection:
//!
//!   org.rouge.Example.Count()  a user's own processes and root: adds one to
//!                              the caller's counter, kept in the machine
//!                              area, and returns it signed with the
//!                              service's secret. Refused to a sandbox and
//!                              to a system unit that is not root.
//!   org.rouge.Example.Reset()  root only: sets every counter to zero.
//!
//! The order on each connection is the guide's: the caller is checked
//! first (rouge_peer::caller), then it takes a slot, then one bounded
//! message is read. A refused caller gets `NotAllowed` and the connection
//! is closed; nothing of it is read.

mod common;

use common::*;
use rouge_peer::{write_message, Caller, Kind, Slots};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::os::fd::{AsFd, FromRawFd};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

const READ_TIME: Duration = Duration::from_secs(10);
const WRITE_TIME: Duration = Duration::from_secs(5);
/// Per user ID and in all (root apart); TasksMax= in the unit is above.
const PER_UID: usize = 4;
const TOTAL: usize = 32;

struct Service {
    dir: PathBuf,
    secret: Vec<u8>,
    counts: Mutex<BTreeMap<u32, u64>>,
}

fn load_counts(dir: &Path) -> BTreeMap<u32, u64> {
    match read_small(&dir.join("counts.json"), 64 << 10) {
        Ok(b) => serde_json::from_slice::<BTreeMap<String, u64>>(&b)
            .map(|m| m.into_iter().filter_map(|(k, v)| k.parse().ok().map(|k| (k, v))).collect())
            .unwrap_or_else(|e| {
                // Refuse to guess: a counter file we cannot read stops us.
                eprintln!("rouge-example: counts.json is unreadable ({e}); stopping");
                std::process::exit(1)
            }),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => BTreeMap::new(),
        Err(e) => {
            eprintln!("rouge-example: counts.json: {e}; stopping");
            std::process::exit(1)
        }
    }
}

fn error(name: &str) -> Value {
    json!({ "error": format!("{INTERFACE}.{name}"), "parameters": {} })
}

impl Service {
    fn save(&self, m: &BTreeMap<u32, u64>) -> std::io::Result<()> {
        let s: BTreeMap<String, u64> = m.iter().map(|(k, v)| (k.to_string(), *v)).collect();
        write_atomic(&self.dir, "counts.json", serde_json::to_string(&s).unwrap().as_bytes())
    }

    fn call(&self, c: &Caller, req: &Value) -> Value {
        let method = req.get("method").and_then(Value::as_str).unwrap_or("");
        match method {
            "org.rouge.Example.Count" => {
                if !(c.is_user_unsandboxed() || *c.kind() == Kind::Root) {
                    eprintln!("rouge-example: Count refused to uid {} ({})", c.uid(), c.class());
                    return error("NotAllowed");
                }
                let mut m = self.counts.lock().unwrap_or_else(|e| e.into_inner());
                let n = m.get(&c.uid()).copied().unwrap_or(0) + 1;
                m.insert(c.uid(), n);
                if let Err(e) = self.save(&m) {
                    eprintln!("rouge-example: saving: {e}");
                    m.insert(c.uid(), n - 1);
                    return error("Failed");
                }
                let mac = mac(&self.secret, &format!("{}:{n}", c.uid()));
                json!({ "parameters": { "uid": c.uid(), "count": n, "class": c.class(), "mac": mac } })
            }
            "org.rouge.Example.Reset" => {
                if *c.kind() != Kind::Root {
                    eprintln!("rouge-example: Reset refused to uid {} ({})", c.uid(), c.class());
                    return error("NotAllowed");
                }
                let mut m = self.counts.lock().unwrap_or_else(|e| e.into_inner());
                let empty = BTreeMap::new();
                if self.save(&empty).is_err() {
                    return error("Failed");
                }
                *m = empty;
                json!({ "parameters": {} })
            }
            _ => json!({ "error": "org.varlink.service.MethodNotFound", "parameters": { "method": method } }),
        }
    }
}

fn serve(svc: &Service, slots: &Slots, mut s: UnixStream) {
    // 1. The check, before anything else.
    let c = match rouge_peer::caller(s.as_fd()) {
        Ok(c) => c,
        Err(r) => {
            eprintln!("rouge-example: {r}");
            let _ = write_message(&mut s, error("NotAllowed").to_string().as_bytes(), Duration::from_secs(1));
            return;
        }
    };
    // 2. A slot for this caller, or the connection is closed.
    let Some(_slot) = slots.take(&c) else {
        eprintln!("rouge-example: uid {} holds too many connections", c.uid());
        return;
    };
    // 3. One bounded message, then one reply.
    let req = match rouge_peer::read_message(&mut s, MESSAGE_MAX, READ_TIME) {
        Ok(b) => match serde_json::from_slice::<Value>(&b) {
            Ok(v) => v,
            Err(_) => error("BadRequest"),
        },
        Err(_) => return,
    };
    let reply = if req.get("error").is_some() { req } else { svc.call(&c, &req) };
    let _ = write_message(&mut s, reply.to_string().as_bytes(), WRITE_TIME);
}

fn listener() -> UnixListener {
    // Socket activation (sd_listen_fds): one socket, descriptor 3.
    let pid_ok = std::env::var("LISTEN_PID").ok().and_then(|p| p.parse::<u32>().ok()) == Some(std::process::id());
    let n_ok = std::env::var("LISTEN_FDS").ok().as_deref() == Some("1");
    if !(pid_ok && n_ok) {
        eprintln!("rouge-example: start me through rouge-example.socket");
        std::process::exit(1);
    }
    // SAFETY: systemd passed us descriptor 3, a listening Unix socket.
    unsafe { UnixListener::from_raw_fd(3) }
}

fn main() {
    let l = listener();
    let dir = state_dir().unwrap_or_else(|e| {
        eprintln!("rouge-example: {e}");
        std::process::exit(1)
    });
    let secret = secret(&dir).unwrap_or_else(|e| {
        eprintln!("rouge-example: the secret: {e}");
        std::process::exit(1)
    });
    let counts = Mutex::new(load_counts(&dir));
    let svc = Arc::new(Service { dir, secret, counts });
    let slots = Slots::new(PER_UID, TOTAL);
    eprintln!("rouge-example: ready");
    for conn in l.incoming() {
        let Ok(s) = conn else { continue };
        let svc = svc.clone();
        let slots = slots.clone();
        // A thread per connection; TasksMax= bounds them, and a caller
        // that is refused costs its thread a few microseconds.
        if std::thread::Builder::new().stack_size(128 << 10).spawn(move || serve(&svc, &slots, s)).is_err() {
            eprintln!("rouge-example: no thread for a connection");
        }
    }
}
