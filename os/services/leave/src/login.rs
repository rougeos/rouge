//! What the login service is asked, on its Varlink socket. Whatever cannot
//! be read is a `Fault`, never an empty list.

use crate::messages::{How, Line};
use crate::rule::{clean, Blocker, SignedIn};
use rouge_peer::write_message;
use serde::Deserialize;
use std::io::Read;
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::time::{Duration, Instant};

/// For one question and all of its replies.
const TIME: Duration = Duration::from_secs(5);
/// For the order to stop, which waits for polkit.
const ORDER_TIME: Duration = Duration::from_secs(10);
/// The longest single reply. A line's text has no bound of the login
/// service's: a longer one is a `Fault`.
const REPLY_MAX: usize = 1 << 20;

/// Why a question has no answer, for the journal.
#[derive(Debug, PartialEq, Eq)]
pub struct Fault(pub String);

/// Why an order was not taken.
#[derive(Debug, PartialEq, Eq)]
pub enum NotTaken {
    /// A line that was not there a moment ago.
    Held,
    Refused(String),
    /// No reply, or one under way already: it may still happen.
    MayBe(String),
}

pub struct Login {
    pub socket: PathBuf,
}

/// A reply, but for its parameters: an error has some of its own.
#[derive(Deserialize)]
struct Head {
    error: Option<String>,
    #[serde(default)]
    continues: bool,
}
#[derive(Deserialize)]
struct Reply<T> {
    parameters: Option<T>,
}

#[derive(Deserialize)]
struct Nothing {}

#[derive(Deserialize)]
struct Seat {
    runtime: SeatNow,
}
#[derive(Deserialize)]
struct SeatNow {
    #[serde(rename = "ActiveSession")]
    active: Option<String>,
}

#[derive(Deserialize)]
struct Session {
    context: SessionIs,
    runtime: SessionNow,
}
#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct SessionIs {
    #[serde(rename = "UID")]
    uid: u32,
    class: String,
}
#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct SessionNow {
    state: String,
}
impl Session {
    /// A person's own session, at the screen or from afar: not the sign-in
    /// screen's, not a service manager's, not a timer's, and not one that
    /// is ending.
    fn is_of_a_person(&self) -> bool {
        self.context.class.starts_with("user") && self.runtime.state != "closing"
    }
}

#[derive(Deserialize)]
struct User {
    context: UserIs,
}
#[derive(Deserialize)]
struct UserIs {
    #[serde(rename = "UID")]
    uid: u32,
    #[serde(rename = "Name")]
    name: String,
}

#[derive(Deserialize)]
struct Inhibitor {
    context: InhibitorIs,
}
#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct InhibitorIs {
    what: Vec<String>,
    who: Option<String>,
    why: Option<String>,
    mode: String,
    #[serde(rename = "UID")]
    uid: u32,
}

impl Login {
    /// Ask `method` and give each reply to `take`. The end is Ok(None), or
    /// the name of the error the login service answered with.
    ///
    /// A last reply of `{}`, without parameters, is how it says that there
    /// is nothing to list, or that an order is taken (seen with systemd
    /// 261.5; its own description of the interface names an error for the
    /// first).
    fn ask<T: for<'a> Deserialize<'a>>(&self, method: &str, parameters: &str, more: bool, time: Duration, mut take: impl FnMut(T)) -> Result<Option<String>, Fault> {
        let fault = |e: String| Fault(format!("{method}: {e}"));
        let end = Instant::now() + time;
        let mut s = UnixStream::connect(&self.socket).map_err(|e| fault(e.to_string()))?;
        let call = format!(r#"{{"method":"{method}","parameters":{parameters},"more":{more}}}"#);
        write_message(&mut s, call.as_bytes(), time).map_err(|e| fault(e.to_string()))?;
        let (mut buf, mut chunk) = (Vec::new(), [0u8; 16 << 10]);
        loop {
            while let Some(i) = buf.iter().position(|b| *b == 0) {
                let head: Head = serde_json::from_slice(&buf[..i]).map_err(|e| fault(e.to_string()))?;
                if head.error.is_some() {
                    return Ok(head.error);
                }
                let r: Reply<T> = serde_json::from_slice(&buf[..i]).map_err(|e| fault(e.to_string()))?;
                match r.parameters {
                    Some(t) => take(t),
                    None if head.continues => return Err(fault("an empty reply inside a list".into())),
                    None => {}
                }
                if !head.continues {
                    return Ok(None);
                }
                buf.drain(..=i);
            }
            if buf.len() > REPLY_MAX {
                return Err(fault("a reply over the bound".into()));
            }
            let left = end.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return Err(fault("no reply in time".into()));
            }
            s.set_read_timeout(Some(left)).map_err(|e| fault(e.to_string()))?;
            match s.read(&mut chunk) {
                Ok(0) => return Err(fault("the connection ended before the reply".into())),
                Ok(n) => buf.extend_from_slice(&chunk[..n]),
                Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
                Err(e) => return Err(fault(e.to_string())),
            }
        }
    }

    /// Every reply to `method`; none when the login service says `none`,
    /// which is how it answers when there is nothing to list.
    fn list<T: for<'a> Deserialize<'a>>(&self, method: &str, parameters: &str, more: bool, none: &str) -> Result<Vec<T>, Fault> {
        let mut out = Vec::new();
        match self.ask(method, parameters, more, TIME, |t| out.push(t))? {
            None => Ok(out),
            Some(e) if e == none && out.is_empty() => Ok(out),
            Some(e) => Err(Fault(format!("{method}: {e}"))),
        }
    }

    /// The person whose session is the active one at the screen.
    pub fn at_the_screen(&self) -> Result<Option<u32>, Fault> {
        let seats: Vec<Seat> = self.list("io.systemd.Login.ListSeats", r#"{"Id":"seat0"}"#, false, "io.systemd.Login.NoSuchSeat")?;
        let Some(id) = seats.into_iter().next().and_then(|s| s.runtime.active) else { return Ok(None) };
        let id = serde_json::json!({ "Id": id }).to_string();
        let sessions: Vec<Session> = self.list("io.systemd.Login.ListSessions", &id, false, "io.systemd.Login.NoSuchSession")?;
        Ok(sessions.iter().find(|s| s.is_of_a_person() && s.runtime.state == "active").map(|s| s.context.uid))
    }

    /// The account name of `uid`, who is signed in.
    pub fn name(&self, uid: u32) -> Result<String, Fault> {
        let users: Vec<User> = self.list("io.systemd.Login.ListUsers", &format!(r#"{{"UID":{uid}}}"#), false, "io.systemd.Login.NoSuchUser")?;
        users.into_iter().find(|u| u.context.uid == uid).map(|u| u.context.name).ok_or_else(|| Fault(format!("no user {uid} is signed in")))
    }

    /// Everyone who is signed in, once each.
    pub fn signed_in(&self) -> Result<Vec<SignedIn>, Fault> {
        let sessions: Vec<Session> = self.list("io.systemd.Login.ListSessions", "{}", true, "io.systemd.Login.NoSuchSession")?;
        let users: Vec<User> = self.list("io.systemd.Login.ListUsers", "{}", true, "io.systemd.Login.NoSuchUser")?;
        let mut uids: Vec<u32> = sessions.iter().filter(|s| s.is_of_a_person()).map(|s| s.context.uid).collect();
        uids.sort_unstable();
        uids.dedup();
        // Someone whose name is not in the second list signed out between
        // the two, or is known by the number alone: named by it, not left out.
        let name = |uid: u32| users.iter().find(|u| u.context.uid == uid).map_or_else(|| uid.to_string(), |u| clean(&u.context.name));
        Ok(uids.into_iter().map(|uid| SignedIn { uid, name: name(uid) }).collect())
    }

    /// The lines that keep the computer from stopping. Those that only
    /// delay it, or are about sleep, are not among them. Only what can be
    /// shown of each is kept, so thousands of them cost little.
    pub fn blockers(&self) -> Result<Vec<Blocker>, Fault> {
        let mut out = Vec::new();
        let end = self.ask("io.systemd.Login.ListInhibitors", "{}", true, TIME, |i: Inhibitor| {
            let c = i.context;
            // Any mode but `delay` counts, one we do not know too.
            if c.mode != "delay" && c.what.iter().any(|w| w == "shutdown") {
                let text = |t: Option<String>| clean(&t.unwrap_or_default());
                out.push(Blocker { uid: c.uid, line: Line { who: text(c.who), why: text(c.why) } });
            }
        })?;
        match end {
            None => Ok(out),
            Some(e) if e == "io.systemd.Login.NoSuchInhibitor" && out.is_empty() => Ok(out),
            Some(e) => Err(Fault(format!("ListInhibitors: {e}"))),
        }
    }

    /// Restart or shut down. Ok once the login service has taken the order.
    pub fn stop(&self, how: How, past_lines: bool) -> Result<(), NotTaken> {
        let method = match how {
            How::Restart => "io.systemd.Shutdown.Reboot",
            How::ShutDown => "io.systemd.Shutdown.PowerOff",
        };
        match self.ask(method, &format!(r#"{{"skipInhibitors":{past_lines}}}"#), false, ORDER_TIME, |_: Nothing| {}) {
            Ok(None) => Ok(()),
            Ok(Some(e)) if e == "io.systemd.Shutdown.BlockedByInhibitor" => Err(NotTaken::Held),
            Ok(Some(e)) if e == "io.systemd.Shutdown.AlreadyInProgress" => Err(NotTaken::MayBe(e)),
            Ok(Some(e)) => Err(NotTaken::Refused(e)),
            Err(Fault(e)) => Err(NotTaken::MayBe(e)),
        }
    }
}
