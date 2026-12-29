//! polkit's agent for one person (D475): `rouge-accounts reauth-agent UID`, run
//! by rouge-reauth-agent@UID.service as root with no capability, in that
//! person's slice, which polkit takes for their graphical session. It registers
//! for that session, hands each question of polkit's to the account service
//! (reauth.rs) and returns when that one has answered. It checks no password,
//! and it does not say yes itself. polkit's own helper and PAM are not used.
//!
//! It registers again after polkitd has started again. The unit ends with the
//! session (a new session has a new number, which an old registration does not
//! serve).

use crate::reauth::SOCKET;
use crate::util;
use futures_util::StreamExt;
use serde_json::json;
use std::collections::HashMap;
use std::os::unix::net::{SocketAddr, UnixDatagram, UnixStream};
use std::sync::{Arc, Mutex};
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

/// The connections of the calls that stand, by polkit's cookie.
type Standing = Arc<Mutex<HashMap<String, UnixStream>>>;

struct Agent {
    uid: u32,
    standing: Standing,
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
        // The bus lets polkitd alone send this; a second look costs a call.
        let owner = zbus::fdo::DBusProxy::new(bus).await.map_err(Refused::ZBus)?.get_name_owner(POLKIT.try_into().map_err(|_| no())?).await;
        if owner.ok().as_ref().map(|o| o.as_str()) != header.sender().map(|s| s.as_str()) {
            return Err(no());
        }
        let pid: u32 = details.get("polkit.caller-pid").and_then(|p| p.parse().ok()).ok_or_else(no)?;
        let call = json!({"method": "com.rougeos.Reauthentication.Ask",
                          "parameters": {"uid": self.uid, "action": action_id, "pid": pid, "cookie": cookie, "identities": users(&identities)}});
        let s = UnixStream::connect(SOCKET).map_err(|e| {
            rouge_peer::log!("the account service is not there: {e}");
            no()
        })?;
        let kept = s.try_clone().map_err(|_| no())?;
        let standing = |held: &Standing| held.lock().unwrap_or_else(|e| e.into_inner()).insert(cookie.clone(), kept);
        standing(&self.standing);
        let call = call.to_string();
        let yes = tokio::task::spawn_blocking(move || ask_service(s, &call)).await.unwrap_or(false);
        self.standing.lock().unwrap_or_else(|e| e.into_inner()).remove(&cookie);
        if yes { Ok(()) } else { Err(no()) }
    }

    /// polkit takes the call back: the connection ends, and the question with it.
    async fn cancel_authentication(&self, cookie: String) {
        if let Some(s) = self.standing.lock().unwrap_or_else(|e| e.into_inner()).remove(&cookie) {
            let _ = s.shutdown(std::net::Shutdown::Both);
        }
    }
}

/// The person's graphical session, as the login service names it. It can be a
/// moment after the session's unit has started.
fn session_of(uid: u32) -> Option<String> {
    for _ in 0..50 {
        let said = util::run("loginctl", &["show-user", &uid.to_string(), "-p", "Display", "--value"], &[], Duration::from_secs(5));
        if let Some(id) = said.ok().map(|o| o.stdout.trim().to_string()).filter(|id| !id.is_empty()) {
            return Some(id);
        }
        std::thread::sleep(Duration::from_millis(200));
    }
    None
}

async fn register(bus: &zbus::Connection, session: &str) -> zbus::Result<()> {
    let subject = ("unix-session", HashMap::from([("session-id", Value::from(session))]));
    bus.call_method(Some(POLKIT), AUTHORITY, Some(INTERFACE), "RegisterAuthenticationAgent", &(subject, "C", PATH)).await?;
    Ok(())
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
    let agent = Agent { uid, standing: Standing::default() };
    let bus = zbus::connection::Builder::system()?.serve_at(PATH, agent)?.build().await?;
    // Heard before the first registration, so that no start of polkitd is missed.
    let daemon = zbus::fdo::DBusProxy::new(&bus).await?;
    let mut owners = daemon.receive_name_owner_changed_with_args(&[(0, POLKIT)]).await?;
    register(&bus, &session).await?;
    rouge_peer::log!("polkit's agent for session {session} of uid {uid}");
    ready();
    while let Some(change) = owners.next().await {
        if change.args()?.new_owner().is_none() {
            continue;
        }
        // It takes a moment to serve after it has its name.
        let mut again = register(&bus, &session).await;
        for _ in 0..20 {
            if again.is_ok() {
                break;
            }
            tokio::time::sleep(Duration::from_millis(250)).await;
            again = register(&bus, &session).await;
        }
        // A refusal is another program in our place: said, and tried anew by
        // the unit's restart.
        again?;
        rouge_peer::log!("registered again after polkitd started again");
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
