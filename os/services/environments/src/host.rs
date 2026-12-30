//! `org.freedesktop.Flatpak.Development`: what an app calls to run a command
//! on the computer. Nothing is run here or on the computer. With dev mode off
//! every call is refused. With it on, the call, its descriptors and the bus's
//! descriptor of the caller's process are passed to `rouge-env serve`
//! (command.rs), which proves the caller, looks at the link and runs the
//! command in the linked environment (task T2356). This service hears every
//! app and is shut in; it reads nothing of the caller itself.

use crate::command::{self, Call};
use crate::record::dev_mode_of;
use serde::de::{self, Deserialize, Deserializer};
use std::collections::HashMap;
use std::os::fd::{AsFd, AsRawFd, OwnedFd};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt, Interest};
use tokio::net::UnixStream;
use tokio::net::unix::{OwnedReadHalf, OwnedWriteHalf};
use tokio::sync::mpsc;
use zbus::export::ordered_stream::OrderedStreamExt;
use zbus::message::Header;
use zbus::object_server::ResponseDispatchNotifier;
use zbus::zvariant;

/// The words and the variables of a command, read no further than a command
/// may be long: a message can hold millions of them, each of which costs far
/// more memory here than in the message, more than the service is given.
struct Words(Vec<Vec<u8>>);
struct Variables(HashMap<String, String>);
/// The folder a command starts in: a path, so as long as one may be.
struct Folder(Vec<u8>);
const PATH_LENGTH: usize = 4096;

impl zvariant::Type for Folder {
    const SIGNATURE: &'static zvariant::Signature = <Vec<u8> as zvariant::Type>::SIGNATURE;
}

impl<'de> Deserialize<'de> for Folder {
    fn deserialize<D: Deserializer<'de>>(from: D) -> Result<Folder, D::Error> {
        struct Read;
        impl<'de> de::Visitor<'de> for Read {
            type Value = Folder;
            fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                f.write_str("a folder")
            }
            fn visit_seq<S: de::SeqAccess<'de>>(self, mut seq: S) -> Result<Folder, S::Error> {
                let mut path = Vec::new();
                while let Some(byte) = seq.next_element::<u8>()? {
                    if path.len() > PATH_LENGTH {
                        return Err(too_long());
                    }
                    path.push(byte);
                }
                Ok(Folder(path))
            }
        }
        from.deserialize_seq(Read)
    }
}

/// A call as `serve` reads it, written no further than it may be long: what
/// JSON writes can be several times what it was read from.
struct Bounded(Vec<u8>);

impl std::io::Write for Bounded {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        if self.0.len() + bytes.len() > command::MOST {
            return Err(std::io::ErrorKind::FileTooLarge.into());
        }
        self.0.extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

fn written(call: &Call) -> Option<Vec<u8>> {
    let mut into = Bounded(Vec::new());
    serde_json::to_writer(&mut into, call).ok()?;
    Some(into.0)
}

/// What a word or a variable is charged on top of its bytes, as each costs
/// about that much more here: a million empty ones are too long early.
const EACH: usize = 64;

fn too_long<E: de::Error>() -> E {
    E::custom("the command is too long")
}

impl zvariant::Type for Words {
    const SIGNATURE: &'static zvariant::Signature = <Vec<Vec<u8>> as zvariant::Type>::SIGNATURE;
}

impl zvariant::Type for Variables {
    const SIGNATURE: &'static zvariant::Signature = <HashMap<String, String> as zvariant::Type>::SIGNATURE;
}

impl<'de> Deserialize<'de> for Words {
    fn deserialize<D: Deserializer<'de>>(from: D) -> Result<Words, D::Error> {
        struct Read;
        impl<'de> de::Visitor<'de> for Read {
            type Value = Words;
            fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                f.write_str("the words of a command")
            }
            fn visit_seq<S: de::SeqAccess<'de>>(self, mut seq: S) -> Result<Words, S::Error> {
                let (mut words, mut length) = (Vec::new(), 0);
                while let Some(word) = seq.next_element::<Vec<u8>>()? {
                    length += word.len() + EACH;
                    if length > command::MOST {
                        return Err(too_long());
                    }
                    words.push(word);
                }
                Ok(Words(words))
            }
        }
        from.deserialize_seq(Read)
    }
}

impl<'de> Deserialize<'de> for Variables {
    fn deserialize<D: Deserializer<'de>>(from: D) -> Result<Variables, D::Error> {
        struct Read;
        impl<'de> de::Visitor<'de> for Read {
            type Value = Variables;
            fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                f.write_str("the variables of a command")
            }
            fn visit_map<M: de::MapAccess<'de>>(self, mut map: M) -> Result<Variables, M::Error> {
                let (mut variables, mut length) = (HashMap::new(), 0);
                while let Some((name, value)) = map.next_entry::<String, String>()? {
                    length += name.len() + value.len() + EACH;
                    if length > command::MOST {
                        return Err(too_long());
                    }
                    variables.insert(name, value);
                }
                Ok(Variables(variables))
            }
        }
        from.deserialize_map(Read)
    }
}

pub const PATH: &str = "/org/freedesktop/Flatpak/Development";
const INTERFACE: &str = "org.freedesktop.Flatpak.Development";
const DENIED: &str = "this app is not linked to a dev environment";
/// `FLATPAK_HOST_COMMAND_FLAGS_CLEAR_ENV`, which is how every command starts
/// here, and `..._WATCH_BUS`: ended when the caller leaves the bus.
const CLEAR_ENV: u32 = 1;
const WATCH_BUS: u32 = 2;
/// How long a call may take, all of it: under the bus's own 25 s.
const ANSWER: Duration = Duration::from_secs(20);
/// Calls being answered at once: of one caller, and of all. A command that
/// runs is not one; `rouge-env serve` counts those.
const OF_ONE: usize = 4;
const AT_ONCE: usize = 16;
/// The status of a command whose end nobody can say: killed.
const LOST: u32 = libc::SIGKILL as u32;

/// A command that runs, by the number that the caller was given.
struct Running {
    /// The caller's name on the bus: only it may signal the command.
    sender: String,
    /// To the one that writes the command's connection.
    signals: mpsc::Sender<(u32, bool)>,
}

type Commands = Arc<Mutex<HashMap<u32, Running>>>;
type Calls = Arc<Mutex<HashMap<String, usize>>>;

/// A call that is being answered, counted while it lives.
struct Answering(Calls, String);

impl Answering {
    /// A place for `key`, which has OF_ONE of them, of `in_all`.
    fn of(calls: &Calls, sender: &str, in_all: usize) -> Option<Answering> {
        let mut held = calls.lock().unwrap();
        if held.values().sum::<usize>() >= in_all || held.get(sender).is_some_and(|&n| n >= OF_ONE) {
            return None;
        }
        *held.entry(sender.to_owned()).or_default() += 1;
        Some(Answering(calls.clone(), sender.to_owned()))
    }
}

impl Drop for Answering {
    fn drop(&mut self) {
        let mut held = self.0.lock().unwrap();
        if let Some(n) = held.get_mut(&self.1) {
            *n -= 1;
        }
        held.retain(|_, n| *n > 0);
    }
}

pub struct Development {
    socket: PathBuf,
    running: Commands,
    /// The calls being answered by the caller's name at the bus, and by its
    /// process.
    names: Calls,
    calls: Calls,
    /// The last number that a caller was given: never one of two commands.
    last: Mutex<u32>,
}

impl Development {
    pub fn new(socket: PathBuf) -> Development {
        Development { socket, running: Commands::default(), names: Calls::default(), calls: Calls::default(), last: Mutex::new(0) }
    }
}

/// The number of the process that `pidfd` names, as text.
fn pid_of(pidfd: &OwnedFd) -> Option<String> {
    let info = std::fs::read_to_string(format!("/proc/self/fdinfo/{}", pidfd.as_raw_fd())).ok()?;
    let pid = info.lines().find_map(|l| l.strip_prefix("Pid:"))?.trim();
    pid.parse::<u32>().ok().filter(|&p| p > 0).map(|_| pid.to_owned())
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
    String::from_utf8(bytes).ok().filter(|w| !w.contains('\0'))
}

/// The command's own descriptors, the standard three, with their numbers.
fn descriptors(mut fds: HashMap<u32, zvariant::OwnedFd>) -> Option<Vec<(u32, OwnedFd)>> {
    let three = (0..3).filter_map(|n| fds.remove(&n).map(|fd| (n, OwnedFd::from(fd)))).collect();
    fds.is_empty().then_some(three)
}

/// The next message of `serve`, without its NUL.
async fn heard<R: AsyncReadExt + Unpin>(from: &mut R) -> Option<serde_json::Value> {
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

/// Passes the call to `rouge-env serve` and gives its connection once it has
/// taken it.
async fn passed(socket: &Path, call: Vec<u8>, fds: Vec<OwnedFd>) -> zbus::fdo::Result<UnixStream> {
    use zbus::fdo::Error;
    let failed = |e: std::io::Error| Error::Failed(format!("the environments' service: {e}"));
    let mut to = UnixStream::connect(socket).await.map_err(failed)?;
    let numbers: Vec<_> = fds.iter().map(|fd| fd.as_raw_fd()).collect();
    let some = to
        .async_io(Interest::WRITABLE, || command::send_some(to.as_raw_fd(), &call, &numbers))
        .await
        .map_err(failed)?;
    to.write_all(&call[some..]).await.map_err(failed)?;
    // Its own copies are what the command has.
    drop(fds);
    let said = heard(&mut to).await;
    let said = said.ok_or_else(|| Error::Failed("the environments' service did not answer".into()))?;
    match said.get("error").and_then(|e| e.as_str()) {
        Some("denied") => Err(Error::AccessDenied(DENIED.into())),
        Some("limit") => Err(Error::LimitsExceeded("too many commands at once".into())),
        Some(_) => Err(Error::Failed("the command was not started".into())),
        None => Ok(to),
    }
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

async fn write_signal(to: &mut OwnedWriteHalf, signal: u32, group: bool) {
    let mut message = format!("{{\"signal\":{signal},\"group\":{group}}}").into_bytes();
    message.push(0);
    // A line that is gone is heard of at the other end of it.
    let _ = to.write_all(&message).await;
}

/// The one writer of a command's line. Waits for the command's end and tells
/// the caller how it ended, once. Where `is_watched`, a caller that leaves the
/// bus ends it.
#[allow(clippy::too_many_arguments)]
async fn wait(
    bus: zbus::Connection,
    running: Commands,
    number: u32,
    sender: String,
    mut from: OwnedReadHalf,
    mut to: OwnedWriteHalf,
    mut signals: mpsc::Receiver<(u32, bool)>,
    mut is_watched: bool,
) {
    let ended = heard(&mut from);
    let gone = left(&bus, &sender);
    tokio::pin!(ended, gone);
    let said = loop {
        tokio::select! {
            said = &mut ended => break said,
            Some((signal, group)) = signals.recv() => write_signal(&mut to, signal, group).await,
            () = &mut gone, if is_watched => {
                is_watched = false;
                write_signal(&mut to, libc::SIGKILL as u32, true).await;
            }
        }
    };
    running.lock().unwrap().remove(&number);
    let status = said.and_then(|s| s.get("exit")?.as_i64()).map_or(LOST, |s| s as u32);
    let told = bus.emit_signal(Some(sender.as_str()), PATH, INTERFACE, "HostCommandExited", &(number, status)).await;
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
        cwd_path: Folder,
        argv: Words,
        fds: HashMap<u32, zvariant::OwnedFd>,
        envs: Variables,
        flags: u32,
    ) -> zbus::fdo::Result<ResponseDispatchNotifier<u32>> {
        use zbus::fdo::Error;
        let denied = || Error::AccessDenied(DENIED.into());
        // SAFETY: no conditions.
        if dev_mode_of(unsafe { libc::getuid() }) != Some(true) {
            return Err(denied());
        }
        if flags & !(CLEAR_ENV | WATCH_BUS) != 0 {
            return Err(Error::InvalidArgs("a flag that is not known".into()));
        }
        let sender = header.sender().ok_or_else(denied)?.to_string();

        // Nothing is made of a call before it is counted. First by its name at
        // the bus, with no number for all, so that one name's flood is refused
        // at once and takes nothing from another.
        let too_many = || Error::LimitsExceeded("too many calls at once".into());
        let _of_name = Answering::of(&self.names, &sender, usize::MAX).ok_or_else(too_many)?;
        // Then by its process: one app has several names, all of its proxy, and
        // so they never fill the places of all.
        let by = tokio::time::Instant::now() + ANSWER;
        let caller = tokio::time::timeout_at(by, process_of(bus, &sender)).await.ok().flatten().ok_or_else(denied)?;
        let _answering =
            Answering::of(&self.calls, &pid_of(&caller).ok_or_else(denied)?, AT_ONCE).ok_or_else(too_many)?;

        // `rouge-env` and Podman take words that are text.
        let text = || Error::InvalidArgs("a command is text".into());
        let argv = argv.0.into_iter().map(word).collect::<Option<Vec<_>>>().ok_or_else(text)?;
        let cwd = word(cwd_path.0).ok_or_else(text)?;
        let fds = descriptors(fds)
            .ok_or_else(|| Error::NotSupported("only the standard descriptors are passed on".into()))?;
        let call = Call { argv, cwd, env: envs.0, fds: fds.iter().map(|(n, _)| *n).collect() };
        let mut call = written(&call).ok_or_else(|| Error::LimitsExceeded("the command is too long".into()))?;
        call.push(0);

        let taken = async {
            let fds = std::iter::once(caller).chain(fds.into_iter().map(|(_, fd)| fd)).collect();
            passed(&self.socket, call, fds).await
        };
        // Given up, the line is closed, and a command on it is ended.
        let to = tokio::time::timeout_at(by, taken)
            .await
            .map_err(|_| Error::Failed("the environments' service did not answer".into()))??;
        let number = {
            let mut last = self.last.lock().unwrap();
            *last = last.wrapping_add(1).max(1);
            *last
        };
        let (from, to) = to.into_split();
        let (signals, told) = mpsc::channel(8);
        self.running.lock().unwrap().insert(number, Running { sender: sender.clone(), signals });
        let watched = flags & WATCH_BUS != 0;
        // The end is told after the number, which is what the caller knows the
        // command by: one that ends at once would otherwise be missed.
        let (reply, sent) = ResponseDispatchNotifier::new(number);
        let waited = wait(bus.clone(), self.running.clone(), number, sender, from, to, told, watched);
        tokio::spawn(async move {
            sent.await;
            waited.await;
        });
        Ok(reply)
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
        found
            .signals
            .try_send((signal_number, to_process_group))
            .map_err(|_| zbus::fdo::Error::Failed("the signal was not passed on".into()))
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
    fn a_command_is_read_no_further_than_it_may_be_long() {
        let read = |words: Vec<Vec<u8>>| {
            let context = zvariant::serialized::Context::new_dbus(zvariant::LE, 0);
            let sent = zvariant::to_bytes(context, &words).unwrap();
            sent.deserialize::<Words>().map(|(words, _)| words.0.len())
        };
        assert_eq!(read(vec![b"true".to_vec()]).unwrap(), 1);
        // Empty words count too: each costs far more than in the message.
        assert!(read(vec![Vec::new(); command::MOST / EACH + 1]).is_err());
    }

    #[test]
    fn a_folder_and_a_written_call_are_no_longer_than_they_may_be() {
        let context = zvariant::serialized::Context::new_dbus(zvariant::LE, 0);
        let read = |length: usize| {
            let sent = zvariant::to_bytes(context, &vec![b'a'; length]).unwrap();
            sent.deserialize::<Folder>().is_ok()
        };
        assert!(read(100));
        assert!(!read(PATH_LENGTH + 2));
        // Six bytes of JSON for one of these.
        let word = "\u{1}".repeat(command::MOST / 2);
        let call = Call { argv: vec![word], cwd: String::new(), env: HashMap::new(), fds: Vec::new() };
        assert!(written(&call).is_none());
    }

    #[test]
    fn a_process_is_known_by_its_descriptor() {
        // SAFETY: no conditions; a new descriptor of ours.
        let fd = unsafe { libc::syscall(libc::SYS_pidfd_open, std::process::id(), 0) };
        assert!(fd >= 0);
        // SAFETY: as above.
        let fd = unsafe { <OwnedFd as std::os::fd::FromRawFd>::from_raw_fd(fd as i32) };
        assert_eq!(pid_of(&fd), Some(std::process::id().to_string()));
    }

    #[test]
    fn a_word_loses_its_one_nul_and_only_three_descriptors_pass() {
        assert_eq!(word(b"ls\0".to_vec()).as_deref(), Some("ls"));
        assert_eq!(word(b"ls".to_vec()).as_deref(), Some("ls"));
        assert_eq!(word(b"\xff\0".to_vec()), None);
        assert!(descriptors(HashMap::new()).is_some());
        let extra = std::fs::File::open("/dev/null").map(OwnedFd::from).unwrap();
        assert!(descriptors(HashMap::from([(3, zvariant::OwnedFd::from(extra))])).is_none());
    }

    #[test]
    fn by_name_one_has_its_places_and_takes_none_from_another() {
        let names = Calls::default();
        let many: Vec<Answering> =
            (0..AT_ONCE * 4).map(|n| Answering::of(&names, &format!(":1.{n}"), usize::MAX).unwrap()).collect();
        let _one: Vec<Answering> =
            (0..OF_ONE - 1).map(|_| Answering::of(&names, ":1.0", usize::MAX).unwrap()).collect();
        assert!(Answering::of(&names, ":1.0", usize::MAX).is_none());
        assert!(Answering::of(&names, ":2.1", usize::MAX).is_some());
        drop(many);
    }

    #[test]
    fn a_fixed_number_of_calls_of_one_and_of_all() {
        let calls = Calls::default();
        let mut held: Vec<Answering> = (0..OF_ONE).map(|_| Answering::of(&calls, ":1.1", AT_ONCE).unwrap()).collect();
        assert!(Answering::of(&calls, ":1.1", AT_ONCE).is_none());
        held.extend((OF_ONE..AT_ONCE).map(|n| Answering::of(&calls, &format!(":2.{n}"), AT_ONCE).unwrap()));
        assert!(Answering::of(&calls, ":3.1", AT_ONCE).is_none());
        drop(held);
        assert!(calls.lock().unwrap().is_empty());
    }
}
