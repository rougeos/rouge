//! polkit's agent for one person (D475): `rouge-accounts reauth-agent UID`, run
//! by rouge-reauth-agent@UID.service as root with no capability, in that
//! person's slice, which polkit takes for their graphical session. It registers
//! for that session, hands each question of polkit's to the account service
//! (reauth.rs) and returns when that one has answered. It checks no password,
//! and it does not say yes itself. polkit's own helper and PAM are not used.
//!
//! It registers again after polkitd has started again; the questions of one that
//! has gone are taken back. The unit ends with the session, and a new session's
//! start restarts it (a new session has a new number, which an old registration
//! does not serve). The image lets root alone register an agent
//! (own/rouge-reauth-bus.conf).

use crate::reauth::SOCKET;
use crate::util;
use futures_util::StreamExt;
use serde_json::json;
use std::collections::HashMap;
use std::net::Shutdown;
use std::os::unix::net::{SocketAddr, UnixDatagram, UnixStream};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;
use zbus::zvariant::{OwnedValue, Value};

const POLKIT: &str = "org.freedesktop.PolicyKit1";
const AUTHORITY: &str = "/org/freedesktop/PolicyKit1/Authority";
const INTERFACE: &str = "org.freedesktop.PolicyKit1.Authority";
const PATH: &str = "/com/rougeos/ReauthAgent";
/// The longest the account service holds a question (10 minutes) and a little more.
const ANSWER: Duration = Duration::from_secs(660);
const MESSAGE_MAX: usize = 4096;

/// The only error that polkit is given: it says "dismissed" to the app.
#[derive(Debug, zbus::DBusError)]
#[zbus(prefix = "org.freedesktop.PolicyKit1.Error")]
enum Refused {
    Cancelled(String),
    #[zbus(error)]
    ZBus(zbus::Error),
}

fn no() -> Refused {
    Refused::Cancelled("no".into())
}

/// Calls at once, of one person's apps together: the next is no.
const AT_ONCE: usize = 4;
/// The calls taken back before they were begun that are remembered.
const TAKEN_BACK: usize = 64;

/// The connections of the calls that stand, by polkit's cookie. None: polkit took
/// it back before its connection was here (the two are served side by side).
#[derive(Clone, Default)]
struct Standing(Arc<Mutex<HashMap<String, Option<UnixStream>>>>);

impl Standing {
    fn held(&self) -> MutexGuard<'_, HashMap<String, Option<UnixStream>>> {
        self.0.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// The call of `cookie` stands on `s`. False: it was taken back, or enough stand.
    fn begins(&self, cookie: &str, s: UnixStream) -> bool {
        let mut held = self.held();
        if matches!(held.get(cookie), Some(None)) {
            held.remove(cookie);
            return false;
        }
        let is_free = held.values().flatten().count() < AT_ONCE;
        if is_free {
            held.insert(cookie.into(), Some(s));
        }
        is_free
    }

    fn ends(&self, cookie: &str) {
        self.held().remove(cookie);
    }

    /// polkit takes the call back: its connection ends, and the question with it.
    fn take_back(&self, cookie: String) {
        let mut held = self.held();
        if let Some(Some(s)) = held.remove(&cookie) {
            let _ = s.shutdown(Shutdown::Both);
            return;
        }
        // Old ones are of calls that had ended; polkit's cookies are not used twice.
        if held.values().filter(|s| s.is_none()).count() >= TAKEN_BACK {
            held.retain(|_, s| s.is_some());
        }
        held.insert(cookie, None);
    }

    /// Every one of them: the polkitd that asked has gone.
    fn end_all(&self) {
        for s in self.held().drain().filter_map(|(_, s)| s) {
            let _ = s.shutdown(Shutdown::Both);
        }
    }
}

struct Agent {
    uid: u32,
    standing: Standing,
}

/// Whether polkitd is who sent this. The bus lets it alone send these; a second
/// look costs a call.
async fn is_polkit(bus: &zbus::Connection, header: &zbus::message::Header<'_>) -> bool {
    let Ok(daemon) = zbus::fdo::DBusProxy::new(bus).await else { return false };
    let Ok(name) = POLKIT.try_into() else { return false };
    daemon.get_name_owner(name).await.ok().as_ref().map(|o| o.as_str()) == header.sender().map(|s| s.as_str())
}

/// The users of `identities`; anything else among them counts as nobody's.
fn users(identities: &[(String, HashMap<String, OwnedValue>)]) -> Vec<u32> {
    identities
        .iter()
        .map(|(kind, details)| {
            let uid = details.get("uid").and_then(|v| v.downcast_ref::<u32>().ok());
            uid.filter(|_| kind == "unix-user").unwrap_or(u32::MAX)
        })
        .collect()
}

/// The account service's answer, on `s`: whether polkit has taken the yes.
fn ask_service(mut s: UnixStream, call: &str) -> bool {
    if rouge_peer::write_message(&mut s, call.as_bytes(), Duration::from_secs(5)).is_err() {
        return false;
    }
    let Ok(reply) = rouge_peer::read_message(&mut s, MESSAGE_MAX, ANSWER) else { return false };
    serde_json::from_slice::<serde_json::Value>(&reply).is_ok_and(|v| v == json!({"parameters": {}}))
}

#[zbus::interface(name = "org.freedesktop.PolicyKit1.AuthenticationAgent")]
impl Agent {
    #[allow(clippy::too_many_arguments)]
    async fn begin_authentication(&self, #[zbus(header)] header: zbus::message::Header<'_>, #[zbus(connection)] bus: &zbus::Connection,
                                  action_id: String, _message: String, _icon_name: String, details: HashMap<String, String>, cookie: String,
                                  identities: Vec<(String, HashMap<String, OwnedValue>)>) -> Result<(), Refused> {
        if !is_polkit(bus, &header).await {
            return Err(no());
        }
        let pid: u32 = details.get("polkit.caller-pid").and_then(|p| p.parse().ok()).ok_or_else(no)?;
        let call = json!({"method": "com.rougeos.Reauthentication.Ask",
                          "parameters": {"uid": self.uid, "action": action_id, "pid": pid, "cookie": cookie, "identities": users(&identities)}});
        let s = UnixStream::connect(SOCKET).map_err(|e| {
            rouge_peer::log!("the account service is not there: {e}");
            no()
        })?;
        if !self.standing.begins(&cookie, s.try_clone().map_err(|_| no())?) {
            return Err(no());
        }
        let call = call.to_string();
        let yes = tokio::task::spawn_blocking(move || ask_service(s, &call)).await.unwrap_or(false);
        self.standing.ends(&cookie);
        if yes { Ok(()) } else { Err(no()) }
    }

    async fn cancel_authentication(&self, #[zbus(header)] header: zbus::message::Header<'_>, #[zbus(connection)] bus: &zbus::Connection,
                                   cookie: String) {
        if is_polkit(bus, &header).await {
            self.standing.take_back(cookie);
        }
    }
}

/// What `loginctl show-session ID -p Class -p Type -p State` said of each of the
/// person's sessions: the graphical one that is not closing, the active one first,
/// else the newest. One that was just signed out of can still be there.
fn graphical(sessions: &[(String, String)]) -> Option<&str> {
    let has = |said: &str, key: &str, values: &[&str]| {
        said.lines().filter_map(|l| l.split_once('=')).any(|(k, v)| k == key && values.contains(&v))
    };
    let live = sessions.iter().filter(|(_, said)| {
        has(said, "Class", &["user"]) && has(said, "Type", &["wayland", "x11"]) && has(said, "State", &["active", "online", "opening"])
    });
    live.max_by_key(|(id, said)| (has(said, "State", &["active"]), id.parse::<u64>().ok())).map(|(id, _)| id.as_str())
}

/// The person's graphical session. It can be a moment after the session's unit
/// has started.
fn session_of(uid: u32) -> Option<String> {
    let said = |args: &[&str]| util::run("loginctl", args, &[], Duration::from_secs(5)).map(|o| o.stdout).unwrap_or_default();
    for _ in 0..50 {
        let all: Vec<(String, String)> = said(&["show-user", &uid.to_string(), "-p", "Sessions", "--value"])
            .split_whitespace()
            .map(|id| (id.to_string(), said(&["show-session", id, "-p", "Class", "-p", "Type", "-p", "State"])))
            .collect();
        if let Some(id) = graphical(&all) {
            return Some(id.to_string());
        }
        std::thread::sleep(Duration::from_millis(200));
    }
    None
}

/// Registers, and says which polkitd took it (its name on the bus). It takes a
/// moment to serve after it has its name, or after this start of it.
async fn register(bus: &zbus::Connection, session: &str) -> zbus::Result<String> {
    let subject = ("unix-session", HashMap::from([("session-id", Value::from(session))]));
    let body = (subject, "C", PATH);
    let send = || bus.call_method(Some(POLKIT), AUTHORITY, Some(INTERFACE), "RegisterAuthenticationAgent", &body);
    let mut said = send().await;
    for _ in 0..20 {
        if said.is_ok() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(250)).await;
        said = send().await;
    }
    let said = said?;
    Ok(said.header().sender().map(|s| s.to_string()).unwrap_or_default())
}

/// What a change of polkit's name means for an agent that is registered with
/// `registered`: whether that one has gone, and whether to register (with the new
/// one). A start of the one that it is registered with is neither.
fn follow(registered: Option<&str>, old: Option<&str>, new: Option<&str>) -> (bool, bool) {
    let has_gone = registered.is_some() && old == registered && new != registered;
    (has_gone, new.is_some() && (registered.is_none() || has_gone))
}

/// Tells systemd that the agent stands.
fn ready() {
    let Some(to) = std::env::var_os("NOTIFY_SOCKET") else { return };
    let Ok(s) = UnixDatagram::unbound() else { return };
    let to = to.to_string_lossy().into_owned();
    let _ = match to.strip_prefix('@') {
        Some(name) => {
            use std::os::linux::net::SocketAddrExt;
            SocketAddr::from_abstract_name(name).and_then(|a| s.send_to_addr(b"READY=1", &a))
        }
        None => s.send_to(b"READY=1", &to),
    };
}

async fn run(uid: u32, session: String) -> zbus::Result<()> {
    let standing = Standing::default();
    let agent = Agent { uid, standing: standing.clone() };
    let bus = zbus::connection::Builder::system()?.serve_at(PATH, agent)?.build().await?;
    // Heard before the first registration, so that no start of polkitd is missed.
    let daemon = zbus::fdo::DBusProxy::new(&bus).await?;
    let mut owners = daemon.receive_name_owner_changed_with_args(&[(0, POLKIT)]).await?;
    // A refusal is another in our place: said, and tried anew by the unit's restart.
    let mut registered = Some(register(&bus, &session).await?);
    rouge_peer::log!("polkit's agent for session {session} of uid {uid}");
    ready();
    while let Some(change) = owners.next().await {
        let change = change.args()?;
        let (old, new) = (change.old_owner().as_ref().map(|o| o.as_str()), change.new_owner().as_ref().map(|o| o.as_str()));
        let (has_gone, is_new) = follow(registered.as_deref(), old, new);
        if has_gone {
            standing.end_all();
            registered = None;
        }
        if is_new {
            registered = Some(register(&bus, &session).await?);
            rouge_peer::log!("registered again after polkitd started again");
        }
    }
    Ok(())
}

pub fn main(uid: Option<&str>) -> i32 {
    let Some(uid) = uid.and_then(|u| u.parse::<u32>().ok()) else {
        rouge_peer::log!("usage: rouge-accounts reauth-agent UID");
        return 2;
    };
    let Some(session) = session_of(uid) else {
        rouge_peer::log!("polkit's agent: uid {uid} has no graphical session");
        return 1;
    };
    let done = tokio::runtime::Builder::new_current_thread().enable_all().build().map_err(|e| e.to_string())
        .and_then(|rt| rt.block_on(run(uid, session)).map_err(|e| e.to_string()));
    match done {
        Ok(()) => 0,
        Err(e) => {
            rouge_peer::log!("polkit's agent for uid {uid}: REFUSED or lost: {e}");
            1
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Read;

    fn pair() -> (UnixStream, UnixStream) {
        let (near, far) = UnixStream::pair().unwrap();
        far.set_read_timeout(Some(Duration::from_millis(200))).unwrap();
        (near, far)
    }

    /// Whether the other end has seen the connection end.
    fn has_ended(mut far: &UnixStream) -> bool {
        far.read(&mut [0]).is_ok_and(|n| n == 0)
    }

    #[test]
    fn four_calls_at_once_and_the_next_is_no() {
        let standing = Standing::default();
        let far: Vec<UnixStream> = (0..AT_ONCE)
            .map(|i| {
                let (near, far) = pair();
                assert!(standing.begins(&format!("c{i}"), near));
                far
            })
            .collect();
        assert!(!standing.begins("more", pair().0));
        standing.ends("c0");
        assert!(standing.begins("more", pair().0));
        assert!(!has_ended(&far[1]));
    }

    #[test]
    fn a_call_taken_back_ends_whichever_came_first() {
        let standing = Standing::default();
        let (near, far) = pair();
        assert!(standing.begins("after", near));
        standing.take_back("after".into());
        assert!(has_ended(&far));
        standing.take_back("before".into());
        assert!(!standing.begins("before", pair().0));
        for i in 0..TAKEN_BACK * 3 {
            standing.take_back(format!("{i}"));
        }
        assert!(standing.held().len() <= TAKEN_BACK);
    }

    #[test]
    fn the_calls_of_a_polkitd_that_has_gone_end() {
        let standing = Standing::default();
        let (near, far) = pair();
        assert!(standing.begins("c", near));
        standing.end_all();
        assert!(has_ended(&far) && standing.held().is_empty());
    }

    #[test]
    fn only_a_polkitd_that_has_gone_or_a_new_one_is_followed() {
        let ours = Some(":1.5");
        // The start of the one that it is registered with, heard late.
        assert_eq!(follow(ours, None, ours), (false, false));
        // Another's end that was before the registration.
        assert_eq!(follow(ours, Some(":1.2"), None), (false, false));
        assert_eq!(follow(ours, ours, None), (true, false));
        assert_eq!(follow(None, None, Some(":1.9")), (false, true));
        assert_eq!(follow(ours, ours, Some(":1.9")), (true, true));
    }

    #[test]
    fn the_new_session_is_taken_and_not_the_one_that_closes() {
        let of = |list: &[(&str, &str, &str, &str)]| {
            let all: Vec<(String, String)> =
                list.iter().map(|(id, class, kind, state)| (id.to_string(), format!("Class={class}\nType={kind}\nState={state}\n"))).collect();
            graphical(&all).map(String::from)
        };
        let old = ("3", "user", "wayland", "closing");
        let new = ("7", "user", "wayland", "online");
        assert_eq!(of(&[old, new]).as_deref(), Some("7"));
        assert_eq!(of(&[old]), None);
        assert_eq!(of(&[("9", "user", "tty", "active"), ("8", "manager", "unspecified", "active"), new]).as_deref(), Some("7"));
        assert_eq!(of(&[("5", "user", "wayland", "active"), new]).as_deref(), Some("5"));
    }
}
