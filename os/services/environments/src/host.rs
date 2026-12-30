//! `org.freedesktop.Flatpak.Development`: what an app calls to run a command
//! on the computer. Nothing is run here or on the computer. With dev mode off
//! every call is refused. With it on, the call, its descriptors and the bus's
//! descriptor of the caller's process are passed to `rouge-env serve`
//! (command.rs), which proves the caller, looks at the link and runs the
//! command in the linked environment (task T2356). This service hears every
//! app and is shut in; it reads nothing of the caller itself.

use crate::command::{self, Call};
use crate::record::dev_mode_of;
use std::collections::HashMap;
use std::io::Write;
use std::os::fd::{AsFd, AsRawFd, OwnedFd};
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::io::AsyncReadExt;
use zbus::export::ordered_stream::OrderedStreamExt;
use zbus::message::Header;
use zbus::zvariant;

pub const PATH: &str = "/org/freedesktop/Flatpak/Development";
const INTERFACE: &str = "org.freedesktop.Flatpak.Development";
const DENIED: &str = "this app is not linked to a dev environment";
/// `FLATPAK_HOST_COMMAND_FLAGS_WATCH_BUS`: ended when the caller leaves the bus.
const WATCH_BUS: u32 = 2;
/// How long the answer to a call may take: under the bus's own 25 s.
const ANSWER: Duration = Duration::from_secs(20);

/// A command that runs, by the pid that the caller was given.
struct Running {
    /// The caller's name on the bus: only it may signal the command.
    sender: String,
    /// The command's connection to `rouge-env serve`.
    to: Arc<UnixStream>,
}

type Commands = Arc<Mutex<HashMap<u32, Running>>>;

pub struct Development {
    socket: PathBuf,
    running: Commands,
}

impl Development {
    pub fn new(socket: PathBuf) -> Development {
        Development { socket, running: Commands::default() }
    }
}

/// The bus's descriptor of the process of `sender`.
async fn process_of(bus: &zbus::Connection, sender: &str) -> Option<OwnedFd> {
    let reply = bus
        .call_method(
            Some("org.freedesktop.DBus"),
            "/org/freedesktop/DBus",
            Some("org.freedesktop.DBus"),
            "GetConnectionCredentials",
            &(sender,),
        )
        .await
        .ok()?;
    let said: HashMap<String, zvariant::OwnedValue> = reply.body().deserialize().ok()?;
    said.get("ProcessFD")?.downcast_ref::<zvariant::Fd>().ok()?.as_fd().try_clone_to_owned().ok()
}

/// Bytes as D-Bus carries a path or an argument: text that ends in a NUL.
fn word(mut bytes: Vec<u8>) -> Option<String> {
    if bytes.last() == Some(&0) {
        bytes.pop();
    }
    String::from_utf8(bytes).ok()
}

/// The command's own descriptors, the standard three, with their numbers.
fn descriptors(mut fds: HashMap<u32, zvariant::OwnedFd>) -> Option<Vec<(u32, OwnedFd)>> {
    let three = (0..3).filter_map(|n| fds.remove(&n).map(|fd| (n, OwnedFd::from(fd)))).collect();
    fds.is_empty().then_some(three)
}

/// Tells `rouge-env serve` to signal the command. Short, and a socket that has
/// room for it.
fn signal(to: &UnixStream, signal: u32, group: bool) {
    let mut message = format!("{{\"signal\":{signal},\"group\":{group}}}").into_bytes();
    message.push(0);
    let mut to = to;
    if let Err(e) = to.write_all(&message) {
        rouge_peer::log!("rouge-environments: a signal to a command: {e}");
    }
}

/// The next message of `serve`, without its NUL.
async fn heard(from: &mut tokio::net::UnixStream) -> Option<serde_json::Value> {
    let mut said = Vec::new();
    let mut byte = [0];
    while said.len() < 4096 {
        from.read_exact(&mut byte).await.ok()?;
        if byte[0] == 0 {
            return serde_json::from_slice(&said).ok();
        }
        said.push(byte[0]);
    }
    None
}

/// Returns once `sender` has left the bus; never where that cannot be told.
async fn left(bus: &zbus::Connection, sender: &str) {
    let watching = async {
        let dbus = zbus::fdo::DBusProxy::new(bus).await.ok()?;
        let mut changes = dbus.receive_name_owner_changed_with_args(&[(0, sender)]).await.ok()?;
        // It may have left before this listened.
        let name = zbus::names::BusName::try_from(sender).ok()?;
        if dbus.name_has_owner(name).await.ok()? {
            changes.next().await?;
        }
        Some(())
    };
    if watching.await.is_none() {
        std::future::pending::<()>().await;
    }
}

/// Waits for the command's end and tells the caller how it ended. Where
/// `is_watched`, a caller that leaves the bus ends it.
async fn wait(bus: zbus::Connection, running: Commands, pid: u32, mut from: tokio::net::UnixStream, is_watched: bool) {
    let Some((sender, to)) = running.lock().unwrap().get(&pid).map(|r| (r.sender.clone(), r.to.clone())) else {
        return;
    };
    let gone = async {
        if is_watched {
            left(&bus, &sender).await;
            signal(&to, libc::SIGKILL as u32, true);
        }
        std::future::pending::<()>().await;
    };
    let said = tokio::select! {
        said = heard(&mut from) => said,
        () = gone => None,
    };
    running.lock().unwrap().remove(&pid);
    let Some(status) = said.and_then(|s| s.get("exit")?.as_i64()) else { return };
    let ended = (pid, status as u32);
    let told = bus.emit_signal(Some(sender.as_str()), PATH, INTERFACE, "HostCommandExited", &ended).await;
    if let Err(e) = told {
        rouge_peer::log!("rouge-environments: the end of a command: {e}");
    }
}

#[zbus::interface(name = "org.freedesktop.Flatpak.Development")]
impl Development {
    #[allow(clippy::too_many_arguments)]
    async fn host_command(
        &self,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] bus: &zbus::Connection,
        cwd_path: Vec<u8>,
        argv: Vec<Vec<u8>>,
        fds: HashMap<u32, zvariant::OwnedFd>,
        envs: HashMap<String, String>,
        flags: u32,
    ) -> zbus::fdo::Result<u32> {
        use zbus::fdo::Error;
        let denied = || Error::AccessDenied(DENIED.into());
        // SAFETY: no conditions.
        if dev_mode_of(unsafe { libc::getuid() }) != Some(true) {
            return Err(denied());
        }
        let sender = header.sender().ok_or_else(denied)?.to_string();
        let caller = process_of(bus, &sender).await.ok_or_else(denied)?;

        // `rouge-env` and Podman take words that are text.
        let text = || Error::InvalidArgs("a command is text".into());
        let argv = argv.into_iter().map(word).collect::<Option<Vec<_>>>().ok_or_else(text)?;
        let cwd = word(cwd_path).ok_or_else(text)?;
        let fds = descriptors(fds)
            .ok_or_else(|| Error::NotSupported("only the standard descriptors are passed on".into()))?;
        let call = Call { argv, cwd, env: envs, fds: fds.iter().map(|(n, _)| *n).collect() };
        let call = serde_json::to_vec(&call).map_err(|e| Error::Failed(e.to_string()))?;
        if call.len() > command::MOST {
            return Err(Error::LimitsExceeded("the command is too long".into()));
        }

        let failed = |e: std::io::Error| Error::Failed(format!("the environments' service: {e}"));
        let mut to = UnixStream::connect(&self.socket).map_err(failed)?;
        to.set_write_timeout(Some(ANSWER)).map_err(failed)?;
        let passed: Vec<_> =
            std::iter::once(caller.as_raw_fd()).chain(fds.iter().map(|(_, fd)| fd.as_raw_fd())).collect();
        command::send(&mut to, &call, &passed).map_err(failed)?;
        // Its own copies are what the command has.
        drop((fds, caller));
        to.set_nonblocking(true).map_err(failed)?;
        let mut from = tokio::net::UnixStream::from_std(to.try_clone().map_err(failed)?).map_err(failed)?;
        let said = tokio::time::timeout(ANSWER, heard(&mut from)).await.ok().flatten();
        let said = said.ok_or_else(|| Error::Failed("the environments' service did not answer".into()))?;
        match said.get("error").and_then(|e| e.as_str()) {
            Some("denied") => return Err(denied()),
            Some("limit") => return Err(Error::LimitsExceeded("too many commands at once".into())),
            Some(_) => return Err(Error::Failed("the command was not started".into())),
            None => {}
        }
        let pid = said.get("pid").and_then(|p| p.as_u64()).and_then(|p| u32::try_from(p).ok());
        let pid = pid.ok_or_else(|| Error::Failed("the environments' service did not answer".into()))?;
        self.running.lock().unwrap().insert(pid, Running { sender, to: Arc::new(to) });
        tokio::spawn(wait(bus.clone(), self.running.clone(), pid, from, flags & WATCH_BUS != 0));
        Ok(pid)
    }

    async fn host_command_signal(
        &self,
        #[zbus(header)] header: Header<'_>,
        pid: u32,
        signal_number: u32,
        to_process_group: bool,
    ) -> zbus::fdo::Result<()> {
        let unknown = || zbus::fdo::Error::UnixProcessIdUnknown("No such pid".into());
        let sender = header.sender().ok_or_else(unknown)?.to_string();
        let running = self.running.lock().unwrap();
        let found = running.get(&pid).filter(|r| r.sender == sender).ok_or_else(unknown)?;
        signal(&found.to, signal_number, to_process_group);
        Ok(())
    }

    #[zbus(property, name = "version")]
    fn version(&self) -> u32 {
        1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_word_loses_its_one_nul_and_only_three_descriptors_pass() {
        assert_eq!(word(b"ls\0".to_vec()).as_deref(), Some("ls"));
        assert_eq!(word(b"ls".to_vec()).as_deref(), Some("ls"));
        assert_eq!(word(b"\xff\0".to_vec()), None);
        assert!(descriptors(HashMap::new()).is_some());
        let extra = std::fs::File::open("/dev/null").map(OwnedFd::from).unwrap();
        assert!(descriptors(HashMap::from([(3, zvariant::OwnedFd::from(extra))])).is_none());
    }
}
