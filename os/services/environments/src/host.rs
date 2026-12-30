//! `org.freedesktop.Flatpak.Development`: what an app calls to run a command
//! on the computer. The command of an app that the person linked runs in the
//! environment's container (`rouge-env host`); every other call is refused.
//! Nothing is ever run on the computer for an app (spec 43 section 3; task
//! T2356).

use crate::link;
use crate::record::{Person, dev_mode_of};
use std::collections::HashMap;
use std::ffi::OsString;
use std::os::fd::{AsFd, AsRawFd, FromRawFd, OwnedFd};
use std::os::unix::ffi::OsStringExt;
use std::os::unix::process::ExitStatusExt;
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use tokio::io::Interest;
use tokio::io::unix::AsyncFd;
use zbus::export::ordered_stream::OrderedStreamExt;
use zbus::message::Header;
use zbus::zvariant;

pub const PATH: &str = "/org/freedesktop/Flatpak/Development";
const INTERFACE: &str = "org.freedesktop.Flatpak.Development";
/// Starts the environment and passes the command into its container.
const ROUGE_ENV: &str = "/usr/libexec/rouge-environments/rouge-env";
const DENIED: &str = "this app is not linked to a dev environment";
/// `FLATPAK_HOST_COMMAND_FLAGS_WATCH_BUS`: ended when the caller leaves the bus.
const WATCH_BUS: u32 = 2;
/// Commands running at once, all apps together.
const MOST: usize = 128;

/// A command that runs, by the pid that the caller was given.
#[derive(Clone)]
struct Running {
    /// The caller's name on the bus: only it may signal the command.
    sender: String,
    environment: String,
    /// The value of the command's mark, `APP:N`.
    mark: String,
}

#[derive(Default)]
struct Commands {
    running: HashMap<u32, Running>,
    begun: u64,
}

#[derive(Default)]
pub struct Development(Arc<Mutex<Commands>>);

/// The app that calls: its id, its sandbox and the install it is of.
struct Caller {
    app: String,
    instance: String,
    install: Option<String>,
}

/// A key of `[Instance]` in a `.flatpak-info`.
fn instance_key(info: &str, key: &str) -> Option<String> {
    let mut lines = info.lines().skip_while(|l| *l != "[Instance]").skip(1).take_while(|l| !l.starts_with('['));
    lines.find_map(|l| Some(l.strip_prefix(key)?.strip_prefix('=')?.to_owned()))
}

/// Who `pid`, a connection's process, is: an app in its sandbox, of a person
/// who is an administrator. `pidfd` is the bus's own descriptor of it, where
/// it gave one.
fn identify(pid: u32, pidfd: Option<OwnedFd>) -> Option<(Caller, bool)> {
    let found = rouge_peer::process(pid).ok()?;
    let rouge_peer::Kind::User { sandbox: rouge_peer::Sandbox::Flatpak { app_id } } = found.kind() else {
        return None;
    };
    // SAFETY: no conditions.
    if found.uid() != unsafe { libc::getuid() } {
        return None;
    }
    let info = std::fs::read_to_string(format!("/proc/{pid}/root/.flatpak-info")).ok()?;
    // Still the same process as the bus saw: what was read is its own.
    if let Some(pidfd) = pidfd {
        let mut ended = libc::pollfd { fd: pidfd.as_raw_fd(), events: libc::POLLIN, revents: 0 };
        // SAFETY: one, as said.
        if unsafe { libc::poll(&mut ended, 1, 0) } != 0 {
            return None;
        }
    }
    let caller = Caller {
        app: app_id.clone(),
        instance: instance_key(&info, "instance-id").unwrap_or_default(),
        install: instance_key(&info, "rouge-app-install"),
    };
    // Asked of this process, which is the same person outside any sandbox.
    let is_administrator = rouge_peer::process(std::process::id()).is_ok_and(|own| own.is_administrator());
    Some((caller, is_administrator))
}

async fn caller(bus: &zbus::Connection, sender: &str) -> Option<(Caller, bool)> {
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
    let mut said: HashMap<String, zvariant::OwnedValue> = reply.body().deserialize().ok()?;
    let pid = u32::try_from(said.remove("ProcessID")?).ok()?;
    let pidfd = said
        .remove("ProcessFD")
        .and_then(|v| v.downcast_ref::<zvariant::Fd>().ok()?.as_fd().try_clone_to_owned().ok());
    tokio::task::spawn_blocking(move || identify(pid, pidfd)).await.ok()?
}

/// Where the command of `caller` runs, if the person linked it. Where they did
/// not and could, the request for the link is kept.
fn environment_of(person: &Person, caller: &Caller, is_administrator: bool) -> Option<String> {
    // Both: the account's list follows a right that was taken a moment later.
    if dev_mode_of(person.uid) != Some(true) || !is_administrator {
        return None;
    }
    let mut found = link::load(person, &caller.app);
    if found.is_some() {
        let install = caller.install.clone().or_else(|| link::install_of(&caller.app));
        found = found.filter(|l| install.as_ref() == Some(&l.install));
    }
    if let Some(found) = found {
        if found.refused {
            return None;
        }
        if let Some(id) = found.environments.iter().find(|id| person.load(id).is_ok()) {
            return Some(id.clone());
        }
    }
    link::ask_for(person, &caller.app, &caller.instance);
    None
}

/// Bytes as D-Bus carries a path or an argument: they end in a NUL.
fn word(mut bytes: Vec<u8>) -> OsString {
    if bytes.last() == Some(&0) {
        bytes.pop();
    }
    OsString::from_vec(bytes)
}

/// The command's own descriptors, the standard three.
fn descriptors(mut fds: HashMap<u32, zvariant::OwnedFd>) -> Option<[Stdio; 3]> {
    let mut take = |n| fds.remove(&n).map_or_else(Stdio::null, |fd| Stdio::from(OwnedFd::from(fd)));
    let three = [take(0), take(1), take(2)];
    fds.is_empty().then_some(three)
}

fn start(command: &mut Command) -> std::io::Result<Child> {
    use std::os::unix::process::CommandExt;
    // SAFETY: only calls that may be made between a fork and an exec.
    unsafe {
        command.pre_exec(|| {
            // A terminal becomes the command's own, so that it hears of a new
            // size. One that is another's already stays so.
            if libc::isatty(0) == 1 {
                libc::setsid();
                libc::ioctl(0, libc::TIOCSCTTY, 0);
            }
            Ok(())
        });
    }
    command.spawn()
}

fn send(pid: u32, signal: i32) {
    // SAFETY: a child of ours that has not been waited for.
    unsafe { libc::kill(pid as libc::pid_t, signal) };
}

/// Ends the command: what runs in the environment, and the client.
fn end(pid: u32, running: &Running) {
    send(pid, libc::SIGKILL);
    let unit = link::engine(&running.environment);
    link::signal(&unit, |m| m == running.mark.as_bytes(), libc::SIGKILL, false);
}

/// Waits for the command and tells the caller how it ended. Where `watched`,
/// a caller that leaves the bus ends it.
async fn wait(bus: zbus::Connection, commands: Arc<Mutex<Commands>>, mut child: Child, is_watched: bool) {
    let pid = child.id();
    let running = commands.lock().unwrap().running.get(&pid).cloned();
    let Some(running) = running else { return };
    // SAFETY: no conditions; a new descriptor of ours.
    let fd = unsafe { libc::syscall(libc::SYS_pidfd_open, pid as libc::pid_t, 0) };
    // SAFETY: as above.
    let fd = (fd >= 0).then(|| unsafe { OwnedFd::from_raw_fd(fd as i32) });
    // SAFETY: the descriptor is this one's alone.
    let ended = fd.and_then(|fd| unsafe { AsyncFd::register_with_interest(fd, Interest::READABLE) }.ok());
    let gone = async {
        let watching = async {
            let dbus = zbus::fdo::DBusProxy::new(&bus).await.ok()?;
            let mut changes = dbus.receive_name_owner_changed_with_args(&[(0, &running.sender)]).await.ok()?;
            // It may have left before this listened.
            let name = zbus::names::BusName::try_from(running.sender.as_str()).ok()?;
            if dbus.name_has_owner(name).await.ok()? {
                changes.next().await?;
            }
            Some(())
        };
        if !is_watched || watching.await.is_none() {
            std::future::pending::<()>().await;
        }
    };
    let exited = async {
        if let Some(ended) = &ended {
            drop(ended.readable().await);
        }
    };
    let left = tokio::select! {
        () = exited => false,
        () = gone => true,
    };
    if left {
        end(pid, &running);
    }
    // Over at once, but where no descriptor of the process could be had.
    let status = tokio::task::spawn_blocking(move || child.wait()).await;
    commands.lock().unwrap().running.remove(&pid);
    let Ok(Ok(status)) = status else { return };
    let said = (pid, status.into_raw() as u32);
    let told = bus
        .emit_signal(Some(running.sender.as_str()), PATH, INTERFACE, "HostCommandExited", &said)
        .await;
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
        let sender = header.sender().ok_or_else(denied)?.to_string();
        let (caller, is_administrator) = caller(bus, &sender).await.ok_or_else(denied)?;
        let person = Person::of(
            // SAFETY: no conditions.
            unsafe { libc::getuid() },
        )
        .map_err(Error::Failed)?;
        let app = caller.app.clone();
        let (environment, person) = tokio::task::spawn_blocking(move || {
            (environment_of(&person, &caller, is_administrator), person)
        })
        .await
        .map_err(|e| Error::Failed(e.to_string()))?;
        drop(person);
        let environment = environment.ok_or_else(denied)?;

        let argv: Vec<OsString> = argv.into_iter().map(word).collect();
        let cwd = word(cwd_path);
        // `rouge-env` and Podman take words that are text.
        if argv.is_empty() || argv.iter().any(|a| a.to_str().is_none()) || cwd.to_str().is_none() {
            return Err(Error::InvalidArgs("a command is text".into()));
        }
        let [input, output, errors] = descriptors(fds)
            .ok_or_else(|| Error::NotSupported("only the standard descriptors are passed on".into()))?;

        let mut commands = self.0.lock().unwrap();
        if commands.running.len() >= MOST {
            return Err(Error::LimitsExceeded("too many commands at once".into()));
        }
        commands.begun += 1;
        let number = commands.begun;
        let mark = format!("{app}:{}-{number}", std::process::id());
        let mut command = Command::new(ROUGE_ENV);
        command
            .args(["host", &environment, &app])
            .arg(mark.rsplit(':').next().unwrap_or_default())
            .arg("--cwd")
            .arg(cwd);
        let given = envs.iter().filter(|(name, value)| {
            !name.is_empty() && !name.contains(['=', '\0']) && !value.contains('\0')
        });
        for (n, (name, value)) in given.enumerate() {
            command.env(format!("{}{n}", link::GIVEN), format!("{name}={value}"));
        }
        // The mark on the client too, so that a link taken away ends it. None of
        // the app's variables is set by its own name for a program here.
        command.env(link::MARK, &mark).arg("--").args(argv);
        command.stdin(input).stdout(output).stderr(errors);
        let child = start(&mut command).map_err(|e| Error::Failed(format!("the command: {e}")))?;
        let pid = child.id();
        let running = Running { sender, environment, mark };
        commands.running.insert(pid, running);
        drop(commands);
        tokio::spawn(wait(bus.clone(), self.0.clone(), child, flags & WATCH_BUS != 0));
        Ok(pid)
    }

    async fn host_command_signal(
        &self,
        #[zbus(header)] header: Header<'_>,
        pid: u32,
        signal: u32,
        to_process_group: bool,
    ) -> zbus::fdo::Result<()> {
        let unknown = || zbus::fdo::Error::UnixProcessIdUnknown("No such pid".into());
        let sender = header.sender().ok_or_else(unknown)?.to_string();
        let found = self.0.lock().unwrap().running.get(&pid).filter(|r| r.sender == sender).cloned();
        let running = found.ok_or_else(unknown)?;
        let signal = i32::try_from(signal).ok().filter(|s| (1..=64).contains(s)).ok_or_else(unknown)?;
        // A new size of the terminal is the client's to read and pass on.
        if signal == libc::SIGWINCH {
            send(pid, signal);
            return Ok(());
        }
        let commands = self.0.clone();
        tokio::task::spawn_blocking(move || {
            let unit = link::engine(&running.environment);
            let found = link::signal(&unit, |m| m == running.mark.as_bytes(), signal, !to_process_group);
            // Not in the environment yet: the client is all there is of it.
            if found == 0 && commands.lock().unwrap().running.contains_key(&pid) {
                send(pid, signal);
            }
        })
        .await
        .map_err(|e| zbus::fdo::Error::Failed(e.to_string()))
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
        assert_eq!(word(b"ls\0".to_vec()), "ls");
        assert_eq!(word(b"ls".to_vec()), "ls");
        assert!(descriptors(HashMap::new()).is_some());
        let extra = std::fs::File::open("/dev/null").map(OwnedFd::from).unwrap();
        assert!(descriptors(HashMap::from([(3, zvariant::OwnedFd::from(extra))])).is_none());
    }

    #[test]
    fn the_instance_is_read_from_its_own_part() {
        let info = "[Application]\nname=a.b\ninstance-id=1\n[Instance]\ninstance-id=42\nrouge-app-install=a-b\n[Context]\nx=1\n";
        assert_eq!(instance_key(info, "instance-id").as_deref(), Some("42"));
        assert_eq!(instance_key(info, "rouge-app-install").as_deref(), Some("a-b"));
        assert_eq!(instance_key(info, "x"), None);
    }
}
