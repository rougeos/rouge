//! A linked app's host commands (spec 43 section 3; task T2356), in
//! `rouge-env serve`. The service that answers host commands passes each call
//! here (command.rs). Here the caller is proved by its pidfd, dev mode and the
//! link are looked at, and the command is run by `rouge-env host`.

use crate::command::{self, Call};
use crate::link;
use crate::record::{Person, dev_mode_of};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::io::{ErrorKind, Read};
use std::os::fd::{AsFd, AsRawFd, FromRawFd, OwnedFd};
use std::os::unix::net::{UnixListener, UnixStream};
use std::os::unix::process::{CommandExt, ExitStatusExt};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// Commands running at once: of one app, and of all.
const OF_ONE: usize = 32;
const MOST: usize = 128;
/// Connections at once: the commands and some that are being refused.
const CONNECTIONS: usize = MOST + 16;
/// How long the service has to send a call.
const CALL: Duration = Duration::from_secs(10);
/// How often it is looked whether the engine has taken a command: at first,
/// and at the longest, while an environment is still starting.
const SOON: i32 = 20;
const LATE: i32 = 500;

static RUNNING: Mutex<Option<HashMap<String, usize>>> = Mutex::new(None);
static BEGUN: AtomicU64 = AtomicU64::new(0);

/// A place among the running commands, given back when dropped.
struct Place(String);

impl Place {
    fn of(app: &str) -> Option<Place> {
        let mut running = RUNNING.lock().unwrap();
        let running = running.get_or_insert_default();
        if running.values().sum::<usize>() >= MOST || running.get(app).is_some_and(|&n| n >= OF_ONE) {
            return None;
        }
        *running.entry(app.to_owned()).or_default() += 1;
        Some(Place(app.to_owned()))
    }
}

impl Drop for Place {
    fn drop(&mut self) {
        let mut running = RUNNING.lock().unwrap();
        if let Some(n) = running.get_or_insert_default().get_mut(&self.0) {
            *n -= 1;
        }
        running.get_or_insert_default().retain(|_, n| *n > 0);
    }
}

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

/// The number of the process that `pidfd` names, while it runs.
fn pid_of(pidfd: &OwnedFd) -> Option<u32> {
    let said = std::fs::read_to_string(format!("/proc/self/fdinfo/{}", pidfd.as_raw_fd())).ok()?;
    let pid = said.lines().find_map(|l| l.strip_prefix("Pid:"))?.trim().parse::<i64>().ok()?;
    u32::try_from(pid).ok().filter(|&p| p > 0)
}

/// Whether what `pidfd` names has ended.
fn has_ended(pidfd: &OwnedFd) -> bool {
    let mut ended = libc::pollfd { fd: pidfd.as_raw_fd(), events: libc::POLLIN, revents: 0 };
    // SAFETY: one, as said.
    unsafe { libc::poll(&mut ended, 1, 0) != 0 }
}

/// The app of the process that the bus gave a descriptor of: its bus proxy.
fn identify(person: &Person, pidfd: &OwnedFd) -> Option<Caller> {
    let pid = pid_of(pidfd)?;
    let found = rouge_peer::process(pid).ok()?;
    let rouge_peer::Kind::User { sandbox: rouge_peer::Sandbox::Flatpak { app_id } } = found.kind() else {
        return None;
    };
    if found.uid() != person.uid {
        return None;
    }
    let info = std::fs::read_to_string(format!("/proc/{pid}/root/.flatpak-info")).ok()?;
    // Still the same process: what was read by its number is its own.
    if has_ended(pidfd) {
        return None;
    }
    Some(Caller {
        app: app_id.clone(),
        instance: instance_key(&info, "instance-id").unwrap_or_default(),
        install: instance_key(&info, "rouge-app-install"),
    })
}

/// Where the command of `caller` runs, if the person linked it. Where they did
/// not and could, the request for the link is kept.
fn environment_of(person: &Person, caller: &Caller) -> Option<String> {
    // Both: the account's list follows a right that was taken a moment later.
    // Asked of this process, which is the same person outside any sandbox.
    if dev_mode_of(person.uid) != Some(true)
        || !rouge_peer::process(std::process::id()).is_ok_and(|own| own.is_administrator())
    {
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

fn is_linked(person: &Person, app: &str, environment: &str) -> bool {
    link::load(person, app).is_some_and(|l| !l.refused && l.environments.iter().any(|e| e == environment))
}

fn start(command: &mut Command) -> std::io::Result<Child> {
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

/// A command that was started.
struct Running {
    child: Child,
    app: String,
    environment: String,
    /// The value of its mark, `APP:N`.
    mark: String,
}

/// Runs the call of an app that is linked, or says why not.
fn begin(person: &Person, message: &[u8], mut fds: Vec<OwnedFd>) -> Result<(Running, Place), &'static str> {
    let call: Call = serde_json::from_slice(message).map_err(|_| "failed")?;
    if call.argv.is_empty() || fds.len() != call.fds.len() + 1 || call.fds.iter().any(|&n| n > 2) {
        return Err("failed");
    }
    let pidfd = fds.remove(0);
    let caller = identify(person, &pidfd).ok_or("denied")?;
    let environment = environment_of(person, &caller).ok_or("denied")?;
    let place = Place::of(&caller.app).ok_or("limit")?;
    let mut given: HashMap<u32, OwnedFd> = call.fds.iter().copied().zip(fds).collect();
    let mut take = |n| given.remove(&n).map_or_else(Stdio::null, Stdio::from);
    let number = format!("{}-{}", std::process::id(), BEGUN.fetch_add(1, Ordering::Relaxed));
    let mark = format!("{}:{number}", caller.app);
    let own = std::env::current_exe().map_err(|_| "failed")?;
    let mut command = Command::new(own);
    command.args(["host", &environment, &caller.app, &number, "--cwd", &call.cwd]);
    let variables = call.env.iter().filter(|(name, value)| {
        !name.is_empty() && !name.contains(['=', '\0']) && !value.contains('\0')
    });
    for (n, (name, value)) in variables.enumerate() {
        command.env(format!("{}{n}", link::GIVEN), format!("{name}={value}"));
    }
    // The mark on the client too, so that a link taken away ends it. None of
    // the app's variables is set by its own name for a program here.
    command.env(link::MARK, &mark).arg("--").args(&call.argv);
    command.stdin(take(0)).stdout(take(1)).stderr(take(2));
    let child = start(&mut command).map_err(|e| {
        rouge_peer::log!("rouge-env: a command of {}: {e}", caller.app);
        "failed"
    })?;
    Ok((Running { child, app: caller.app, environment, mark }, place))
}

fn send(child: &Child, signal: i32) {
    // SAFETY: a child of ours that has not been waited for.
    unsafe { libc::kill(child.id() as libc::pid_t, signal) };
}

impl Running {
    fn signal_inside(&self, signal: i32, leaders: bool) -> usize {
        let unit = link::engine(&self.environment);
        link::signal(&unit, |m| m == self.mark.as_bytes(), signal, leaders)
    }

    /// Ends the command: the client, and what runs in the environment.
    fn end(&self) {
        send(&self.child, libc::SIGKILL);
        self.signal_inside(libc::SIGKILL, false);
    }

    /// What the service says about a command that runs.
    fn told(&self, said: &Value) {
        let signal = said.get("signal").and_then(Value::as_u64).and_then(|s| i32::try_from(s).ok());
        let Some(signal) = signal.filter(|s| (1..=64).contains(s)) else { return };
        let group = said.get("group").and_then(Value::as_bool) == Some(true);
        // A new size of the terminal is the client's to read and pass on. And
        // what is not in the environment yet is the client alone.
        if signal == libc::SIGWINCH || self.signal_inside(signal, !group) == 0 {
            send(&self.child, signal);
        }
    }

    /// Waits for the command, passing on what the service says, and gives its
    /// wait status. A link that was taken away while the engine was taking the
    /// command ends it here: `Unlink` may have looked before it was there.
    fn wait(mut self, person: &Person, conn: &mut UnixStream) -> std::io::Result<i32> {
        // SAFETY: no conditions; a new descriptor of ours.
        let fd = unsafe { libc::syscall(libc::SYS_pidfd_open, self.child.id() as libc::pid_t, 0) };
        if fd < 0 {
            self.end();
            let status = self.child.wait()?;
            return Ok(status.into_raw());
        }
        // SAFETY: as above.
        let exited = unsafe { OwnedFd::from_raw_fd(fd as i32) };
        conn.set_nonblocking(true)?;
        let (mut said, mut is_heard, mut is_taken, mut pause) = (Vec::new(), true, false, SOON);
        loop {
            let mut polled = [
                libc::pollfd { fd: exited.as_raw_fd(), events: libc::POLLIN, revents: 0 },
                libc::pollfd { fd: if is_heard { conn.as_raw_fd() } else { -1 }, events: libc::POLLIN, revents: 0 },
            ];
            // SAFETY: as many as are named.
            unsafe { libc::poll(polled.as_mut_ptr(), 2, if is_taken { -1 } else { pause }) };
            if polled[0].revents != 0 {
                break;
            }
            if polled[1].revents != 0 {
                let mut bytes = [0; 512];
                match conn.read(&mut bytes) {
                    Ok(n) if n > 0 => said.extend_from_slice(&bytes[..n]),
                    Err(e) if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::Interrupted) => {}
                    // The service ended: the command goes on.
                    _ => is_heard = false,
                }
                while let Some(end) = said.iter().position(|&b| b == 0) {
                    let message: Vec<u8> = said.drain(..=end).take(end).collect();
                    if let Ok(message) = serde_json::from_slice(&message) {
                        self.told(&message);
                    }
                }
                is_heard &= said.len() < 4096;
            } else if !is_taken {
                is_taken = self.signal_inside(0, false) > 0;
                if is_taken && !is_linked(person, &self.app, &self.environment) {
                    self.end();
                }
                pause = (pause * 2).min(LATE);
            }
        }
        let status = self.child.wait()?;
        // One that ended before it was seen may have left something running.
        if !is_linked(person, &self.app, &self.environment) {
            self.signal_inside(libc::SIGKILL, false);
        }
        conn.set_nonblocking(false)?;
        Ok(status.into_raw())
    }
}

fn say(conn: &mut UnixStream, message: &Value) -> std::io::Result<()> {
    conn.set_write_timeout(Some(CALL))?;
    command::send(conn, message.to_string().as_bytes(), &[])
}

fn connection(person: &Person, mut conn: UnixStream) {
    if conn.set_read_timeout(Some(CALL)).is_err() {
        return;
    }
    let Ok((message, fds)) = command::receive(&conn) else { return };
    match begin(person, &message, fds) {
        Ok((running, _place)) => {
            // A service that has gone hears nothing; the command runs.
            let _ = say(&mut conn, &json!({"pid": running.child.id()}));
            if let Ok(status) = running.wait(person, &mut conn) {
                let _ = say(&mut conn, &json!({"exit": status}));
            }
        }
        Err(why) => {
            let _ = say(&mut conn, &json!({ "error": why }));
        }
    }
}

/// Serves the socket of commands: the person's own programs outside a sandbox
/// alone, as the sessions'.
pub fn serve(person: Arc<Person>, listener: UnixListener) {
    let held = Arc::new(AtomicUsize::new(0));
    loop {
        let conn = match listener.accept() {
            Ok((conn, _)) => conn,
            Err(e) => {
                rouge_peer::log!("rouge-env: accepting: {e}");
                std::thread::sleep(Duration::from_millis(100));
                continue;
            }
        };
        match rouge_peer::caller(conn.as_fd()) {
            Ok(caller) if caller.uid() == person.uid && caller.is_user_unsandboxed() => {}
            _ => continue,
        }
        if held.fetch_add(1, Ordering::Relaxed) >= CONNECTIONS {
            held.fetch_sub(1, Ordering::Relaxed);
            continue;
        }
        let (person, count) = (Arc::clone(&person), Arc::clone(&held));
        let made = std::thread::Builder::new().stack_size(512 << 10).spawn(move || {
            connection(&person, conn);
            count.fetch_sub(1, Ordering::Relaxed);
        });
        if let Err(e) = made {
            held.fetch_sub(1, Ordering::Relaxed);
            rouge_peer::log!("rouge-env: a thread: {e}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_app_has_32_places_and_all_have_128() {
        let held: Vec<Place> = (0..OF_ONE).map(|_| Place::of("a.b").unwrap()).collect();
        assert!(Place::of("a.b").is_none());
        let others: Vec<Place> =
            (0..MOST - OF_ONE).map(|n| Place::of(&format!("c.d{}", n / OF_ONE)).unwrap()).collect();
        assert!(Place::of("e.f").is_none());
        drop(held);
        assert!(Place::of("e.f").is_some());
        drop(others);
    }

    #[test]
    fn the_instance_is_read_from_its_own_part() {
        let info = "[Application]\nname=a.b\ninstance-id=1\n[Instance]\ninstance-id=42\nrouge-app-install=a-b\n[Context]\nx=1\n";
        assert_eq!(instance_key(info, "instance-id").as_deref(), Some("42"));
        assert_eq!(instance_key(info, "rouge-app-install").as_deref(), Some("a-b"));
        assert_eq!(instance_key(info, "x"), None);
    }
}
