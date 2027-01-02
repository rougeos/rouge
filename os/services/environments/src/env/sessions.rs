//! `rouge-env serve`: the person's environments and their sessions, for
//! Settings, the desktop and the Terminal (com.rougeos.Environments.varlink;
//! tasks T2354, T2867).
//!
//! A session is held inside its environment (`rouge-session`), not here, so
//! this process keeps nothing and may be restarted at any time. It passes
//! frames on and reads no terminal output. The folder of the holders' sockets
//! is one that programs of the environment can write: a socket there is
//! reached through no symbolic link, and whatever answers is not believed.

use crate::frame;
use crate::link::{self, Link};
use crate::record::{COLORS, Person, Res, by_fd, check_id, dev_mode_of, new_id, open_directory};
use crate::{LOOK, rebuild, add, checked_folders, checked_name, client, first, halt, image, keeps_other_folders, main_container, remove, rename, set_color,
            set_folders, start, state, watch};
use rouge_peer::{Kind, Sandbox};
use serde_json::{Value, json};
use std::ffi::OsStr;
use std::io::{Error, ErrorKind, Read, Write};
use std::os::fd::{AsFd, AsRawFd, FromRawFd, OwnedFd};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

/// Where the image names the Terminal's id.
const TERMINAL: &str = "/usr/share/rouge/flatpak/terminal";
const TERMINAL_HEADER: &str = "rouge-terminal 1";
const INTERFACE: &str = "com.rougeos.Environments";
const DESCRIPTION: &str = include_str!("../../com.rougeos.Environments.varlink");
/// Connections at once: a window that is attached is one.
const CONNECTIONS: usize = 64;
/// `Watch`es at once of the person's programs, and as many of the Terminal's.
/// They are not among the connections, so that they never take the place of
/// another call, and the Terminal cannot take Settings'.
const WATCHERS: usize = 16;
/// How long a refused `Watch`, which holds no place, is waited on.
const REFUSAL: Duration = Duration::from_millis(100);
/// Sessions of one environment.
const SESSIONS: usize = 32;
/// The longest call.
const CALL: usize = 64 << 10;
/// How long a caller has to send a call and to take its answer.
const CALLER: Duration = Duration::from_secs(60);
/// How long a holder has to answer, and the holders of one environment all
/// together when they are listed.
const HOLDER: Duration = Duration::from_secs(2);
/// How long each of those listed has of it, so that one that says nothing
/// hides no other.
const EACH: Duration = Duration::from_millis(500);
/// The longest answer of a holder to `INFO`: a name and a number.
const INFO: usize = 4 << 10;
/// How long Podman has to start a holder.
pub(crate) const EXEC: Duration = Duration::from_secs(60);
/// How long the sessions of one environment have to end, all together.
const ENDING: Duration = Duration::from_secs(5);
/// What waits for one side of a window before the other is no longer read.
const ROOM: usize = 256 << 10;
/// How long what is left has to be taken once a side has gone.
const LEFT: Duration = Duration::from_secs(10);
/// Where the holder's program and the holders' folder are in the container.
pub const PROGRAM: &str = "/run/rouge-session";
pub const FOLDER: &str = "/run/rouge-sessions";

/// The holder that listens at `name` in `folder`: a socket reached through no
/// symbolic link. It does not wait for one that takes no connections.
fn connect(folder: &Path, name: &str) -> std::io::Result<UnixStream> {
    if name.contains('/') || name == ".." {
        return Err(ErrorKind::InvalidInput.into());
    }
    let folder = open_directory(folder)?;
    let path = by_fd(&folder).join(name);
    let path = std::ffi::CString::new(path.as_os_str().as_bytes())?;
    // SAFETY: a text that lives through the call.
    let fd = unsafe { libc::open(path.as_ptr(), libc::O_PATH | libc::O_NOFOLLOW | libc::O_CLOEXEC) };
    if fd < 0 {
        return Err(Error::last_os_error());
    }
    // SAFETY: a descriptor that the call has just made.
    let found = std::fs::File::from(unsafe { OwnedFd::from_raw_fd(fd) });
    if !std::os::unix::fs::FileTypeExt::is_socket(&found.metadata()?.file_type()) {
        return Err(ErrorKind::InvalidInput.into());
    }
    // What is connected to is what was looked at, whatever the name is now.
    let held = format!("/proc/self/fd/{}", found.as_raw_fd());
    // SAFETY: the new descriptor is ours alone.
    let fd = unsafe { libc::socket(libc::AF_UNIX, libc::SOCK_STREAM | libc::SOCK_CLOEXEC | libc::SOCK_NONBLOCK, 0) };
    if fd < 0 {
        return Err(Error::last_os_error());
    }
    // SAFETY: as above.
    let stream = UnixStream::from(unsafe { OwnedFd::from_raw_fd(fd) });
    // SAFETY: zeroed is a valid address, and the path fits and ends in a NUL.
    let mut address: libc::sockaddr_un = unsafe { std::mem::zeroed() };
    address.sun_family = libc::AF_UNIX as libc::sa_family_t;
    for (to, from) in address.sun_path.iter_mut().zip(held.bytes()) {
        *to = from as libc::c_char;
    }
    // SAFETY: an address of the length given.
    let connected = unsafe {
        libc::connect(fd, (&raw const address).cast(), std::mem::size_of::<libc::sockaddr_un>() as libc::socklen_t)
    };
    if connected < 0 {
        return Err(Error::last_os_error());
    }
    stream.set_nonblocking(false)?;
    stream.set_read_timeout(Some(HOLDER))?;
    stream.set_write_timeout(Some(HOLDER))?;
    Ok(stream)
}

/// A name, fit to be shown.
fn shown(name: &str) -> String {
    name.chars().filter(|c| !c.is_control()).take(64).collect()
}

/// A holder's answer to `INFO`.
#[derive(serde::Deserialize)]
struct Info {
    name: String,
    windows: u64,
}

/// A holder's answer to `INFO`, made fit to be shown: its name and windows.
fn info(answer: &[u8]) -> Option<(String, u64)> {
    let said: Info = serde_json::from_slice(answer).ok()?;
    Some((shown(&said.name), said.windows))
}

fn ask(folder: &Path, session: &str, within: Duration) -> std::io::Result<(String, u64)> {
    let began = Instant::now();
    let mut holder = connect(folder, session)?;
    let mut call = Vec::new();
    frame::put(&mut call, frame::INFO, &[]);
    holder.write_all(&call)?;
    let mut reader = frame::Reader::default();
    // The head of a frame and the longest answer: no more is taken.
    let mut bytes = [0; 5 + INFO];
    let mut have = 0;
    while have < bytes.len() {
        let left = within.saturating_sub(began.elapsed());
        if left.is_zero() {
            break;
        }
        holder.set_read_timeout(Some(left))?;
        let n = holder.read(&mut bytes[have..])?;
        if n == 0 {
            break;
        }
        reader.push(&bytes[have..have + n]);
        have += n;
        match reader.next() {
            Ok(Some((frame::INFO, answer))) => {
                return info(&answer).ok_or(ErrorKind::InvalidData.into());
            }
            Ok(None) => {}
            _ => break,
        }
    }
    Err(ErrorKind::InvalidData.into())
}

fn holders(person: &Person, id: &str) -> std::path::PathBuf {
    person.run_of(id).join("sessions")
}

/// The sockets in a holders' folder that may be a session's, by name.
fn sockets(folder: &OwnedFd) -> Vec<String> {
    let Ok(entries) = std::fs::read_dir(by_fd(folder)) else { return Vec::new() };
    // Programs of the environment can write here: not looked at without end.
    let mut names: Vec<String> = entries
        .take(4096)
        .filter_map(Result::ok)
        .filter(|e| e.file_type().is_ok_and(|t| std::os::unix::fs::FileTypeExt::is_socket(&t)))
        .filter_map(|e| e.file_name().into_string().ok())
        .filter(|name| check_id(name).is_ok())
        .collect();
    names.sort();
    names
}

/// The sessions of one environment, as their holders say. Starts nothing.
fn sessions_of(person: &Person, id: &str) -> Vec<Value> {
    let folder = holders(person, id);
    let Ok(open) = open_directory(&folder) else { return Vec::new() };
    let first = person.load(id).ok().and_then(|r| r.folders.first().cloned());
    let began = Instant::now();
    let mut found = Vec::new();
    for name in sockets(&open).into_iter().take(SESSIONS) {
        let left = HOLDER.saturating_sub(began.elapsed());
        if left.is_zero() {
            break;
        }
        match ask(&folder, &name, left.min(EACH)) {
            Ok((title, windows)) => {
                let mut row = json!({"id": name, "environment": id, "name": title, "windows": windows});
                if let Some(first) = &first {
                    row["folder"] = json!(first);
                }
                found.push(row);
            }
            // Left by one that was killed.
            Err(e) if e.kind() == ErrorKind::ConnectionRefused => {
                let _ = std::fs::remove_file(by_fd(&open).join(&name));
            }
            Err(_) => {}
        }
    }
    found
}

/// What `podman exec --detach` of a holder came to. A client that says it
/// failed may have started it all the same: then `there`, whether the
/// session's holder answers, is asked. Ended by a signal or by us, it says
/// nothing.
fn begun(done: std::process::ExitStatus, there: impl FnOnce() -> bool) -> Result<(), Value> {
    match done.code() {
        Some(0) => Ok(()),
        // 124 is `timeout`'s own; above 128, a signal.
        Some(code) if code != 124 && code <= 128 => {
            if there() {
                Ok(())
            } else {
                Err(refused("not_started"))
            }
        }
        _ => Err(not_known()),
    }
}

/// `command`, ended after `limit`, with the exit code 124 then.
pub(crate) fn within(limit: Duration, command: &Command) -> Command {
    let mut bounded = Command::new("/usr/bin/timeout");
    bounded.arg("--kill-after=5").arg(limit.as_secs_f32().to_string()).arg(command.get_program()).args(command.get_args());
    bounded
}

/// Ids of the records, in the order `list` shows them.
fn environments(person: &Person) -> Vec<crate::record::Record> {
    let entries = std::fs::read_dir(person.environments()).into_iter().flatten();
    let mut found: Vec<_> = entries
        .filter_map(|e| person.load(e.ok()?.file_name().to_str()?).ok())
        .collect();
    found.sort_by(|a, b| (&a.name, &a.id).cmp(&(&b.name, &b.id)));
    found
}

fn refused(reason: &str) -> Value {
    json!({"error": format!("{INTERFACE}.Refused"), "parameters": {"reason": reason}})
}

fn not_known() -> Value {
    json!({"error": format!("{INTERFACE}.NotKnown"), "parameters": {}})
}

fn bad() -> Value {
    json!({"error": format!("{INTERFACE}.BadRequest"), "parameters": {}})
}

fn ok(parameters: Value) -> Value {
    json!({ "parameters": parameters })
}

fn text<'a>(parameters: &'a Value, name: &str) -> Option<&'a str> {
    parameters.get(name)?.as_str()
}

fn size(parameters: &Value) -> Option<(u16, u16)> {
    let one = |name| u16::try_from(parameters.get(name)?.as_u64()?).ok().filter(|&n| n > 0);
    Some((one("rows")?, one("columns")?))
}

/// The environment and the session that a call names, if the holder is there.
fn named(person: &Person, parameters: &Value) -> Result<(String, UnixStream), Value> {
    let (Some(id), Some(session)) = (text(parameters, "environment"), text(parameters, "session")) else {
        return Err(bad());
    };
    if person.load(id).is_err() {
        return Err(refused("no_environment"));
    }
    if check_id(session).is_err() {
        return Err(refused("no_session"));
    }
    let holder = connect(&holders(person, id), session).map_err(|_| refused("no_session"))?;
    Ok((id.to_owned(), holder))
}

fn new_session(person: &Person, parameters: &Value) -> Value {
    let (Some(id), Some((rows, columns))) = (text(parameters, "environment"), size(parameters)) else {
        return bad();
    };
    let name = match text(parameters, "name") {
        Some(name) if name.chars().count() > 64 || name.chars().any(char::is_control) => return refused("name"),
        name => name.unwrap_or_default(),
    };
    if person.load(id).is_err() {
        return refused("no_environment");
    }
    if dev_mode_of(person.uid) != Some(true) {
        return refused("not_in_dev_mode");
    }
    let made = || -> Result<String, Value> {
        // The words go to the log: the caller gets a code.
        let failed = |e: String| {
            rouge_peer::log!("rouge-env: a session of {id} is not started: {e}");
            refused("not_started")
        };
        // With the commands that start, change and remove it.
        let _lock = person.lock(id).map_err(failed)?;
        let record = person.load(id).map_err(failed)?;
        start(person, &record).map_err(failed)?;
        // Not downloaded here, with the lock held and a window waiting.
        if image::fetch(person, &_lock, id).map_err(failed)? != image::Fetch::Ready {
            return Err(refused("preparing"));
        }
        let folders = main_container(person, &record).map_err(failed)?;
        if !crate::holds_sessions(person, id).map_err(failed)? {
            return Err(refused("restart_needed"));
        }
        // Every socket counts, answering or not; those left behind go first.
        sessions_of(person, id);
        if open_directory(&holders(person, id)).is_ok_and(|open| sockets(&open).len() >= SESSIONS) {
            return Err(refused("busy"));
        }
        let session = new_id().map_err(failed)?;
        let folder = match folders.first() {
            Some(folder) => folder.clone(),
            None => crate::home_in(person, id).map_err(failed)?,
        };
        let mut run = client(person, id);
        run.args(["exec", "--detach", "--env", "TERM=xterm-256color", "--env", "COLORTERM=truecolor"])
            .arg("--workdir")
            .arg(folder)
            .args([crate::MAIN, PROGRAM, "--socket"])
            .arg(format!("{FOLDER}/{session}"))
            .args(["--rows", &rows.to_string(), "--columns", &columns.to_string()])
            .args([OsStr::new("--name"), OsStr::new(name)]);
        let done = within(EXEC, &run).output().map_err(|e| failed(format!("podman: {e}")))?;
        let folder = holders(person, id);
        let answers = |within: Duration| {
            let began = Instant::now();
            while ask(&folder, &session, EACH).is_err() {
                if began.elapsed() > within {
                    return false;
                }
                std::thread::sleep(Duration::from_millis(20));
            }
            true
        };
        if !done.status.success() {
            let said = String::from_utf8_lossy(&done.stderr);
            rouge_peer::log!("rouge-env: a session of {id}: podman exec: {}: {}", done.status, said.trim());
        }
        begun(done.status, || answers(HOLDER))?;
        if !answers(Duration::from_secs(10)) {
            return Err(not_known());
        }
        Ok(session)
    };
    made().map_or_else(
        |refusal| refusal,
        |session| {
            link::changed(person);
            ok(json!({ "session": session }))
        },
    )
}

fn end_session(person: &Person, parameters: &Value) -> Value {
    let (_, mut holder) = match named(person, parameters) {
        Ok(found) => found,
        Err(refusal) => return refusal,
    };
    let mut call = Vec::new();
    frame::put(&mut call, frame::END, &[]);
    // The holder closes once its program has ended: up to its grace, and more.
    let _ = holder.set_read_timeout(Some(Duration::from_secs(5)));
    let done = holder.write_all(&call).and_then(|()| holder.read(&mut [0; 64]));
    match done {
        Ok(0) => {
            link::changed(person);
            ok(json!({}))
        }
        _ => not_known(),
    }
}

/// Ends every session of it, as `EndSession` does each, and all at once: which
/// they were, with why, as `Ended` of the interface has them. One time limit
/// for them all, as the environment's lock is held.
pub fn end_all(person: &Person, id: &str, cause: &str) -> Vec<Value> {
    let until = Instant::now() + ENDING;
    let mut ended = Vec::new();
    let mut holders_of = Vec::new();
    let mut call = Vec::new();
    frame::put(&mut call, frame::END, &[]);
    for session in sessions_of(person, id) {
        let Some(name) = session["id"].as_str() else { continue };
        let Ok(mut holder) = connect(&holders(person, id), name) else { continue };
        let left = until.saturating_duration_since(Instant::now()).max(Duration::from_millis(1));
        if holder.set_write_timeout(Some(left)).is_ok() && holder.write_all(&call).is_ok() {
            ended.push(json!({"id": name, "name": session["name"], "cause": cause}));
            holders_of.push(holder);
        }
    }
    // A holder closes once its program has ended.
    for mut holder in holders_of {
        let left = until.saturating_duration_since(Instant::now());
        if left.is_zero() || holder.set_read_timeout(Some(left)).is_err() {
            break;
        }
        let _ = holder.read(&mut [0; 64]);
    }
    ended
}

/// The app's link, if it is of the install that is there now.
fn current(person: &Person, app: &str, install: &str) -> Link {
    link::load(person, app)
        .filter(|l| l.install == install)
        .unwrap_or_else(|| Link { install: install.to_owned(), ..Link::default() })
}

/// `Link`, and `Answer` with an environment or without ("Don't Link").
fn answer_link(person: &Person, app: &str, environment: Option<&str>) -> Value {
    if !rouge_peer::valid_app_id(app) {
        return bad();
    }
    // Asked outside the lock, as it starts a program.
    let Some(install) = link::install_of(app) else {
        return refused("not_installed");
    };
    let lock = match link::lock(person, true) {
        Ok(lock) => lock,
        Err(e) => {
            rouge_peer::log!("rouge-env: {e}");
            return refused("failed");
        }
    };
    // With the lock: dev mode may have been turned off, and the environment
    // removed, while it was waited for.
    if dev_mode_of(person.uid) != Some(true) {
        return refused("not_in_dev_mode");
    }
    if environment.is_some_and(|id| person.load(id).is_err()) {
        return refused("no_environment");
    }
    // What an earlier install of the app has running goes with its link.
    let before = link::load(person, app)
        .filter(|l| l.install != install && !l.environments.is_empty())
        .map(|l| link::running(&l.environments, app));
    let mut found = current(person, app, &install);
    match environment {
        Some(id) => {
            found.refused = false;
            if !found.environments.iter().any(|e| e == id) {
                found.environments.push(id.to_owned());
            }
            found.folders = link::folders_of(person, &found.environments);
        }
        // A no does not take away what was linked in the meantime.
        None => found.refused = found.environments.is_empty(),
    }
    if let Err(e) = link::save(person, app, &found) {
        rouge_peer::log!("rouge-env: the link of {app}: {e}");
        return refused("failed");
    }
    link::close_request(person, app, false);
    drop(lock);
    if let Some(before) = before {
        before.end();
    }
    ok(json!({}))
}

fn unlink(person: &Person, app: &str, environment: Option<&str>) -> Value {
    if !rouge_peer::valid_app_id(app) {
        return bad();
    }
    let lock = match link::lock(person, true) {
        Ok(lock) => lock,
        Err(e) => {
            rouge_peer::log!("rouge-env: {e}");
            return refused("failed");
        }
    };
    let Some(mut found) = link::load(person, app) else { return ok(json!({})) };
    let gone: Vec<String> = found
        .environments
        .iter()
        .filter(|e| environment.is_none_or(|id| *e == id))
        .cloned()
        .collect();
    found.environments.retain(|e| !gone.contains(e));
    found.folders = link::folders_of(person, &found.environments);
    if environment.is_none() {
        found.refused = false;
    }
    // Written first: nothing begins from here on. Then what runs is ended.
    if let Err(e) = link::save(person, app, &found) {
        rouge_peer::log!("rouge-env: the link of {app}: {e}");
        return refused("failed");
    }
    let ended = link::running(&gone, app);
    drop(lock);
    ended.end();
    ok(json!({}))
}

/// The links and noes of apps that are still installed as they were.
fn links(person: &Person) -> Vec<(String, Link)> {
    link::all(person)
        .into_iter()
        .filter(|(_, l)| l.refused || !l.environments.is_empty())
        .filter(|(app, l)| link::install_of(app).is_some_and(|now| now == l.install))
        .collect()
}

/// The open requests. One whose app is gone or answered ends here.
fn requests(person: &Person) -> Vec<Value> {
    if dev_mode_of(person.uid) != Some(true) {
        return Vec::new();
    }
    link::requests(person)
        .into_iter()
        .filter_map(|(app, instance)| {
            let open = link::install_of(&app).map(|now| current(person, &app, &now));
            if open.is_none_or(|l| l.refused || !l.environments.is_empty()) {
                link::close_request(person, &app, false);
                return None;
            }
            Some(json!({"app": app, "instance": instance, "reason": "host_command"}))
        })
        .collect()
}

/// What the calls of Settings need, checked before anything is changed: the
/// refusal says which word was wrong.
fn folders_of(person: &Person, parameters: &Value) -> Result<Vec<PathBuf>, Value> {
    let folders = parameters.get("folders").and_then(Value::as_array).ok_or_else(bad)?;
    let folders: Vec<PathBuf> =
        folders.iter().map(|f| f.as_str().map(PathBuf::from).ok_or_else(bad)).collect::<Result<_, _>>()?;
    let refusal = |field: &Path| {
        let mut said = refused("folder");
        if !field.as_os_str().is_empty() {
            said["parameters"]["field"] = json!(field);
        }
        said
    };
    for folder in &folders {
        checked_folders(person, vec![folder.clone()]).map_err(|_| refusal(folder))?;
    }
    Ok(folders)
}

fn name_of(parameters: &Value) -> Result<String, Value> {
    let name = text(parameters, "name").ok_or_else(bad)?;
    checked_name(name.to_owned()).map_err(|_| refused("name"))
}

/// The environment that a call of Settings names.
fn environment_of<'a>(person: &Person, parameters: &'a Value) -> Result<&'a str, Value> {
    let id = text(parameters, "environment").ok_or_else(bad)?;
    person.load(id).map(|_| id).map_err(|_| refused("no_environment"))
}

fn needs_dev_mode(person: &Person) -> Result<(), Value> {
    match dev_mode_of(person.uid) {
        Some(true) => Ok(()),
        Some(false) => Err(refused("not_in_dev_mode")),
        // Not known is not off.
        None => Err(refused("failed")),
    }
}

/// The image that `Create` asked for, of the list: the default where `image` is
/// left out.
fn image_of(list: Res<Vec<image::Image>>, parameters: &Value) -> Result<Res<String>, Value> {
    let asked = match parameters.get("image") {
        None | Some(Value::Null) => None,
        Some(asked) => Some(asked.as_str().ok_or_else(bad)?),
    };
    match list {
        Ok(list) => image::of_list(list, asked).map(Ok).ok_or_else(|| refused("image")),
        Err(e) => Ok(Err(e)),
    }
}

/// `Create`, `Rename`, `SetColor`, `SetFolders`, `Stop`, `Remove`, `Fetch`,
/// `Rebuild` and `CancelRebuild`.
fn change(person: &Person, method: &str, parameters: &Value) -> Result<Value, Value> {
    // The words go to the log: the caller gets a code.
    let failed = |e: String| {
        rouge_peer::log!("rouge-env: {method}: {e}");
        refused("failed")
    };
    if method == "Create" {
        needs_dev_mode(person)?;
        let (name, folders) = (name_of(parameters)?, folders_of(person, parameters)?);
        let image = image_of(image::images(), parameters)?.map_err(failed)?;
        let id = add(person, name, image, folders).map_err(failed)?;
        // It is made, whatever comes of its download.
        if let Err(e) = image::want(person, &id) {
            rouge_peer::log!("rouge-env: {method}: {e}");
        }
        // With its download wanted, which `add` could not say yet.
        link::changed(person);
        image::by_itself(person, false);
        return Ok(json!({ "environment": id }));
    }
    if matches!(method, "Rename" | "SetColor" | "SetFolders" | "Fetch" | "Rebuild") {
        needs_dev_mode(person)?;
    }
    let id = environment_of(person, parameters)?;
    match method {
        "Rename" => rename(person, id, name_of(parameters)?).map_err(failed)?,
        "SetColor" => {
            let color = text(parameters, "color").ok_or_else(bad)?;
            if !COLORS.contains(&color) {
                return Err(refused("color"));
            }
            set_color(person, id, color).map_err(failed)?;
        }
        "SetFolders" => {
            let folders = folders_of(person, parameters)?;
            if rebuild::is_going(person, id) {
                return Err(refused("rebuilding"));
            }
            let running = set_folders(person, id, folders)
                .map_err(|e| if e == "rebuilding" { refused("rebuilding") } else { failed(e) })?;
            return Ok(json!({ "restart_needed": running }));
        }
        "Stop" => halt(person, id).map_err(failed)?,
        "Rebuild" => {
            let _lock = person.lock(id).map_err(failed)?;
            let record = person.load(id).map_err(failed)?;
            rebuild::start(person, &record).map_err(refused)?;
        }
        "CancelRebuild" => rebuild::cancel(person, id).map_err(refused)?,
        "Remove" => remove(person, id).map_err(failed)?,
        _ => {
            let lock = person.lock(id).map_err(failed)?;
            image::fetch(person, &lock, id).map_err(failed)?;
        }
    }
    Ok(json!({}))
}

/// `List`'s answer. Where dev mode is not known it is left out: not known is
/// not off.
fn list_answer(environments: Vec<Value>, dev_mode: Option<bool>) -> Value {
    // `takes_no_folder`: Create and SetFolders take an empty list, which a
    // service from before refuses and does not say.
    let mut said = json!({ "environments": environments, "takes_no_folder": true });
    if let Some(is_on) = dev_mode {
        said["dev_mode"] = is_on.into();
    }
    ok(said)
}

/// Every call but `Attach`, which takes the connection over.
fn call(person: &Person, method: &str, parameters: &Value) -> Value {
    if method == "org.varlink.service.GetInfo" {
        return ok(json!({"vendor": "Rouge", "product": "rouge-environments", "version": "1",
                         "url": "", "interfaces": ["org.varlink.service", INTERFACE]}));
    }
    if method == "org.varlink.service.GetInterfaceDescription" {
        return ok(json!({ "description": DESCRIPTION }));
    }
    match method.strip_prefix(INTERFACE).and_then(|m| m.strip_prefix('.')) {
        Some(name @ ("Create" | "Rename" | "SetColor" | "SetFolders" | "Stop" | "Remove" | "Fetch" | "Rebuild" | "CancelRebuild")) => {
            change(person, name, parameters).map_or_else(|refusal| refusal, ok)
        }
        Some("Link") => match (text(parameters, "app"), text(parameters, "environment")) {
            (Some(app), Some(id)) => answer_link(person, app, Some(id)),
            _ => bad(),
        },
        Some("Answer") => match text(parameters, "app") {
            Some(app) => answer_link(person, app, text(parameters, "environment")),
            None => bad(),
        },
        Some("Unlink") => match text(parameters, "app") {
            Some(app) => unlink(person, app, text(parameters, "environment")),
            None => bad(),
        },
        Some("Images") => match image::images_and_past() {
            Ok((images, past)) => ok(json!({ "images": images, "past": past })),
            Err(e) => {
                rouge_peer::log!("rouge-env: Images: {e}");
                refused("failed")
            }
        },
        Some("Apps") => match link::host_apps() {
            Ok(apps) => ok(json!({ "apps": apps })),
            Err(e) => {
                rouge_peer::log!("rouge-env: Apps: {e}");
                refused("failed")
            }
        },
        Some("Links") => {
            let rows: Vec<Value> = links(person)
                .into_iter()
                .map(|(app, l)| json!({"app": app, "environments": l.environments, "refused": l.refused}))
                .collect();
            ok(json!({ "links": rows }))
        }
        Some("Requests") => ok(json!({ "requests": requests(person) })),
        Some("Dismiss") => match text(parameters, "app") {
            Some(app) => {
                link::close_request(person, app, true);
                ok(json!({}))
            }
            None => bad(),
        },
        Some("List") => {
            if let Err(e) = first::ensure(person) {
                rouge_peer::log!("rouge-env: the first environment: {e}");
            }
            // One that `rouge-env first` made, or that waited for the line.
            image::by_itself(person, false);
            let linked = links(person);
            let rows: Vec<Value> = environments(person)
                .into_iter()
                .map(|r| {
                    let running = state(person, &r.id).is_ok_and(|s| s == "running");
                    let apps: Vec<&String> =
                        linked.iter().filter(|(_, l)| l.environments.contains(&r.id)).map(|(a, _)| a).collect();
                    let mut row = json!({"id": r.id, "name": r.name, "color": r.color(), "folders": r.folders, "image": r.image,
                           "setup": image::setup(person, &r), "can_rebuild": rebuild::can(person, &r),
                           "state": if running { "running" } else { "stopped" }, "apps": apps,
                           "restart_needed": keeps_other_folders(person, &r, running, LOOK),
                           "sessions": sessions_of(person, &r.id), "ended": rebuild::ended(person, &r.id)});
                    if let Some(said) = rebuild::of_list(person, &r.id) {
                        row["rebuild"] = said;
                    }
                    row
                })
                .collect();
            list_answer(rows, dev_mode_of(person.uid))
        }
        Some("Sessions") => {
            let ids = match text(parameters, "environment") {
                Some(id) if person.load(id).is_err() => return refused("no_environment"),
                Some(id) => vec![id.to_owned()],
                None => environments(person).into_iter().map(|r| r.id).collect(),
            };
            let found: Vec<Value> = ids.iter().flat_map(|id| sessions_of(person, id)).collect();
            ok(json!({ "sessions": found }))
        }
        Some("NewSession") => new_session(person, parameters),
        Some("EndSession") => end_session(person, parameters),
        _ => json!({"error": "org.varlink.service.MethodNotFound", "parameters": {"method": method}}),
    }
}

/// Passes frames between a window and its holder until one of them is done,
/// and then what the other is still owed, for `LEFT` at most.
/// Only what each side may send goes on. Neither is read while more than
/// `ROOM` waits for the other, so that a window that stops reading costs no
/// more than that here: its holder drops it. `why` says why a stream stopped
/// with no end of the program.
fn relay(window: UnixStream, holder: UnixStream, early: Vec<u8>, why: impl Fn() -> Option<String>) {
    if window.set_nonblocking(true).is_err() || holder.set_nonblocking(true).is_err() {
        return;
    }
    let mut sides = [window, holder];
    let mut readers = [frame::Reader::default(), frame::Reader::default()];
    readers[0].push(&early);
    // What waits to be written to each side.
    let mut waiting = [Vec::new(), Vec::new()];
    let mut ended = false;
    // Set when one side is done: what waits has until then.
    let mut until: Option<Instant> = None;
    // The side that is not read any more.
    let mut over: [bool; 2] = [false, false];
    // A side has hung up, and what it sent last may not all be read yet.
    let mut hung = [false, false];
    // The window takes nothing any more. What it sent is for the holder all
    // the same: "exit", Enter and closed is such a last word.
    let mut gone = false;
    loop {
        for from in 0..2 {
            loop {
                let (kind, payload) = match readers[from].next() {
                    Ok(Some(next)) => next,
                    Ok(None) => break,
                    Err(()) => return,
                };
                let sized = || frame::read_size(&payload).is_some();
                let may = match (from, kind) {
                    (0, frame::INPUT) => true,
                    (0, frame::SIZE) => sized(),
                    (0, frame::DETACH) if payload.is_empty() => {
                        over[0] = true;
                        until = Some(Instant::now() + LEFT);
                        true
                    }
                    (1, frame::ENDED) if payload.len() == 4 => {
                        ended = true;
                        true
                    }
                    (1, frame::IN_FORCE) => sized(),
                    (1, frame::REPLAYED) => payload.is_empty(),
                    (1, frame::OUTPUT) => true,
                    _ => false,
                };
                if !may {
                    return;
                }
                frame::put(&mut waiting[1 - from], kind, &payload);
            }
        }
        if gone {
            waiting[0].clear();
        }
        // Done, when what was for the side that is left has been taken.
        if until.is_some_and(|u| u <= Instant::now())
            || (over[0] && waiting[1].is_empty())
            || (over[1] && waiting[0].is_empty())
        {
            return;
        }
        let mut polled = [0, 1].map(|i: usize| {
            let mut events = 0;
            if !over[i] && waiting[1 - i].len() < ROOM {
                events |= libc::POLLIN;
            }
            if !waiting[i].is_empty() {
                events |= libc::POLLOUT;
            }
            // A hang-up is told whether asked for or not: once the holder's
            // is known, it is left out while there is nothing to do with it,
            // or it would wake this without end.
            let fd = if events == 0 && hung[i] { -1 } else { sides[i].as_raw_fd() };
            libc::pollfd { fd, events, revents: 0 }
        });
        let timeout = until.map_or(-1, |u| u.saturating_duration_since(Instant::now()).as_millis() as i32 + 1);
        // SAFETY: as many as are named.
        if unsafe { libc::poll(polled.as_mut_ptr(), 2, timeout) } < 0 {
            if Error::last_os_error().kind() == ErrorKind::Interrupted {
                continue;
            }
            return;
        }
        for i in 0..2 {
            let got = polled[i].revents;
            if got & libc::POLLOUT != 0 {
                match sides[i].write(&waiting[i]) {
                    Ok(n) => drop(waiting[i].drain(..n)),
                    Err(e) if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::Interrupted) => {}
                    Err(_) if i == 0 => {
                        gone = true;
                        until.get_or_insert(Instant::now() + LEFT);
                    }
                    // The holder takes no more.
                    Err(_) => waiting[1].clear(),
                }
            }
            if polled[i].events & libc::POLLIN != 0 && got & (libc::POLLIN | libc::POLLHUP | libc::POLLERR) != 0 {
                let mut bytes = [0; 65536];
                match sides[i].read(&mut bytes) {
                    Ok(n) if n > 0 => readers[i].push(&bytes[..n]),
                    Err(e) if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::Interrupted) => {}
                    _ if i == 0 => {
                        over[0] = true;
                        gone = true;
                        until.get_or_insert(Instant::now() + LEFT);
                    }
                    _ => {
                        over[1] = true;
                        until.get_or_insert(Instant::now() + LEFT);
                        if !ended && let Some(why) = why() {
                            let line = format!("\r\n\x1b[0m[{}]\r\n", shown(&why));
                            frame::put(&mut waiting[0], frame::OUTPUT, line.as_bytes());
                        }
                    }
                }
            } else if got & (libc::POLLHUP | libc::POLLERR) != 0 {
                // The window has closed; or the holder dropped it, as it let
                // too much wait, or has ended. What waits has a while to be
                // taken.
                hung[i] = true;
                gone |= i == 0;
                until.get_or_insert(Instant::now() + LEFT);
            }
        }
    }
}

/// The next call of a connection, without its NUL. `rest` keeps what came
/// after it.
fn next_call(conn: &mut UnixStream, rest: &mut Vec<u8>) -> Option<Vec<u8>> {
    let began = Instant::now();
    let mut bytes = [0; 4096];
    loop {
        // Its length and its time first: the last read may have gone past them.
        let end = rest.iter().position(|&b| b == 0);
        if end.unwrap_or(rest.len()) > CALL || began.elapsed() > CALLER {
            return None;
        }
        if let Some(end) = end {
            let call = rest.drain(..=end).take(end).collect();
            return Some(call);
        }
        match conn.read(&mut bytes) {
            Ok(n) if n > 0 => rest.extend_from_slice(&bytes[..n]),
            Err(e) if e.kind() == ErrorKind::Interrupted => {}
            _ => return None,
        }
    }
}

/// Asks the holder to take this connection for a window, and gives its first
/// frame, a size, which says that it has. `kind`: `ATTACH` or `ATTACH_SIZED`.
fn let_in(holder: &mut UnixStream, kind: u8, rows: u16, columns: u16) -> Option<[u8; 9]> {
    let mut attach = Vec::new();
    frame::put(&mut attach, kind, &frame::size(rows, columns));
    let began = Instant::now();
    holder.write_all(&attach).ok()?;
    let mut first = [0; 9];
    let mut have = 0;
    // One time for all of it, however it comes.
    while have < first.len() {
        let left = HOLDER.saturating_sub(began.elapsed());
        if left.is_zero() {
            return None;
        }
        holder.set_read_timeout(Some(left)).ok()?;
        match holder.read(&mut first[have..]) {
            Ok(n) if n > 0 => have += n,
            _ => return None,
        }
    }
    (first[..5] == [frame::IN_FORCE, 4, 0, 0, 0] && frame::read_size(&first[5..]).is_some()).then_some(first)
}

/// The holder's connection that has let the window in, and its first frame. A
/// holder from before `ATTACH_SIZED` closes at it: it is asked anew as before,
/// and the window then hears the size in force alone.
fn let_in_as_asked(
    mut holder: UnixStream,
    again: impl FnOnce() -> Option<UnixStream>,
    is_sized: bool,
    (rows, columns): (u16, u16),
) -> Option<(UnixStream, [u8; 9])> {
    if is_sized {
        if let Some(first) = let_in(&mut holder, frame::ATTACH_SIZED, rows, columns) {
            return Some((holder, first));
        }
        holder = again()?;
    }
    let first = let_in(&mut holder, frame::ATTACH, rows, columns)?;
    Some((holder, first))
}

/// Says to the holder that no more comes of the window, and waits until it has
/// closed: then it counts the window no more. It is waited for `HOLDER` at
/// most, and the change is told then anyway.
fn let_go(mut holder: UnixStream) {
    let began = Instant::now();
    if holder.shutdown(std::net::Shutdown::Write).is_err() || holder.set_nonblocking(false).is_err() {
        return;
    }
    let mut bytes = [0; 4096];
    while let Some(left) = HOLDER.checked_sub(began.elapsed()).filter(|l| !l.is_zero()) {
        if holder.set_read_timeout(Some(left)).is_err() {
            return;
        }
        match holder.read(&mut bytes) {
            Ok(1..) => {}
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
            _ => return,
        }
    }
}

fn answer(conn: &mut UnixStream, reply: &Value) -> bool {
    rouge_peer::write_message(conn, reply.to_string().as_bytes(), CALLER).is_ok()
}

/// Gives the connection's place back and takes one among the watchers, where
/// there is one, then answers until the caller has gone. A refusal is written
/// with no place held, so not waited on for long.
fn watch_for(conn: &mut UnixStream, said: &Value, extra: &[u8], watching: &Arc<AtomicUsize>, place: Place) {
    drop(place);
    let refuse = |conn: &mut UnixStream, reply: Value| {
        let _ = rouge_peer::write_message(conn, reply.to_string().as_bytes(), REFUSAL);
    };
    // No second call is heard: one that is there already ends it.
    if said.get("more").and_then(Value::as_bool) != Some(true) || !extra.is_empty() {
        return refuse(conn, bad());
    }
    let Some(_watcher) = Place::take(watching, WATCHERS) else { return refuse(conn, refused("busy")) };
    match watch::listen() {
        Some(heard) => watch::answers(conn, &heard),
        None => refuse(conn, refused("failed")),
    }
}

/// `watching`: the `Watch`es of callers of this kind.
fn connection(person: &Person, who: Who, mut conn: UnixStream, watching: &Arc<AtomicUsize>, place: Place) {
    if conn.set_read_timeout(Some(CALLER)).is_err() {
        return;
    }
    let mut rest = Vec::new();
    while let Some(said) = next_call(&mut conn, &mut rest) {
        let Ok(said) = serde_json::from_slice::<Value>(&said) else {
            answer(&mut conn, &bad());
            return;
        };
        let parameters = said.get("parameters").cloned().unwrap_or_else(|| json!({}));
        let Some(method) = said.get("method").and_then(Value::as_str) else {
            answer(&mut conn, &bad());
            return;
        };
        if !who.may_call(method) {
            if !answer(&mut conn, &refused("not_allowed")) {
                return;
            }
            continue;
        }
        if method == format!("{INTERFACE}.Watch") {
            watch_for(&mut conn, &said, &rest, watching, place);
            return;
        }
        if method != format!("{INTERFACE}.Attach") {
            if !answer(&mut conn, &call(person, method, &parameters)) {
                return;
            }
            continue;
        }
        let is_sized = match parameters.get("sizes") {
            None | Some(Value::Null) => Some(false),
            Some(value) => value.as_bool(),
        };
        let (Some(true), Some((rows, columns)), Some(is_sized)) =
            (said.get("upgrade").and_then(Value::as_bool), size(&parameters), is_sized)
        else {
            answer(&mut conn, &bad());
            return;
        };
        let (id, holder) = match named(person, &parameters) {
            Ok(found) => found,
            Err(refusal) => {
                answer(&mut conn, &refusal);
                return;
            }
        };
        let again = || named(person, &parameters).ok().map(|(_, holder)| holder);
        match let_in_as_asked(holder, again, is_sized, (rows, columns)) {
            Some((holder, first)) => {
                if answer(&mut conn, &ok(json!({}))) && conn.write_all(&first).is_ok() {
                    // One window more, and one less below.
                    link::changed(person);
                    let why = || std::fs::read_to_string(person.why_of(&id)).ok().filter(|w| !w.is_empty());
                    let last = holder.try_clone();
                    relay(conn, holder, rest, why);
                    if let Ok(holder) = last {
                        let_go(holder);
                    }
                    link::changed(person);
                }
            }
            // One that still answers is there, and has no room.
            None => {
                let session = text(&parameters, "session").unwrap_or_default();
                let there = ask(&holders(person, &id), session, HOLDER).is_ok();
                answer(&mut conn, &refused(if there { "busy" } else { "no_session" }));
            }
        }
        return;
    }
}

/// The places taken, counted for the person's programs and for the Terminal
/// apart: neither can take the other's.
#[derive(Default)]
struct Held([Arc<AtomicUsize>; 2]);

impl Held {
    fn of(&self, who: Who) -> &Arc<AtomicUsize> {
        &self.0[usize::from(who == Who::Terminal)]
    }
}

/// One place among the connections or the watchers, given back when dropped.
struct Place(Arc<AtomicUsize>);

impl Place {
    /// `None`: `most` are taken already.
    fn take(held: &Arc<AtomicUsize>, most: usize) -> Option<Place> {
        if held.fetch_add(1, Ordering::Relaxed) >= most {
            held.fetch_sub(1, Ordering::Relaxed);
            return None;
        }
        Some(Place(Arc::clone(held)))
    }
}

impl Drop for Place {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::Relaxed);
    }
}

/// Who is answered: the person's programs outside a sandbox, Settings and the
/// desktop among them, and of the apps the image's Terminal alone (spec 43,
/// sections 4 and 5).
#[derive(Clone, Copy, PartialEq, Debug)]
enum Who {
    Person,
    Terminal,
}

impl Who {
    /// The Terminal has the calls of spec 43 section 5 and no other: whatever
    /// is added here is the person's alone until it is named below.
    fn may_call(self, method: &str) -> bool {
        let own = ["List", "Sessions", "NewSession", "EndSession", "Attach", "Watch"];
        self == Who::Person
            || method.starts_with("org.varlink.service.")
            || method.strip_prefix(INTERFACE).and_then(|m| m.strip_prefix('.')).is_some_and(|m| own.contains(&m))
    }
}

fn who(kind: &Kind, terminal: &Path, reserved: &Path, core: &Path, mounts: &dyn Fn() -> Option<(String, String)>) -> Option<Who> {
    if matches!(kind, Kind::User { sandbox: Sandbox::None }) {
        return Some(Who::Person);
    }
    rouge_peer::is_image_app(kind, terminal, TERMINAL_HEADER, reserved, core, mounts).then_some(Who::Terminal)
}

/// Serves the socket that the person's service manager listens on. A thread is
/// made for each connection and no more are kept waiting: `rouge_peer::serve`
/// makes all of its own at the start, which here were 60 MB.
pub fn serve(person: Person) -> Res<()> {
    let mut sockets =
        rouge_peer::listen_activated_named(&["sessions", "commands"]).map_err(|e| e.to_string())?.into_iter();
    let (Some(listener), Some(commands)) = (sockets.next(), sockets.next()) else {
        return Err("two sockets are needed".into());
    };
    // What a rebuild and a removal that were cut off left.
    crate::rebuild::clear(&person);
    crate::sweep_later(&person);
    let person = Arc::new(person);
    let for_commands = Arc::clone(&person);
    std::thread::Builder::new()
        .spawn(move || crate::commands::serve(for_commands, commands))
        .map_err(|e| format!("a thread: {e}"))?;
    // What was wanted and is not there: one try at each start of this.
    let for_images = Arc::clone(&person);
    std::thread::Builder::new()
        .spawn(move || image::by_itself(&for_images, true))
        .map_err(|e| format!("a thread: {e}"))?;
    let (held, watching) = (Held::default(), Held::default());
    // Without it everything but `Watch` is answered all the same.
    if let Err(e) = watch::start(Arc::clone(&person)) {
        rouge_peer::log!("rouge-env: watching for changes: {e}");
    }
    loop {
        let mut conn = match listener.accept() {
            Ok((conn, _)) => conn,
            Err(e) => {
                // Out of descriptors, say: waited out.
                rouge_peer::log!("rouge-env: accepting: {e}");
                std::thread::sleep(Duration::from_millis(100));
                continue;
            }
        };
        // Asked before anything is read, once, for all that the connection says.
        let terminal = |kind: &Kind| {
            let (reserved, core) = (Path::new(rouge_peer::RESERVED_IDS), Path::new(rouge_peer::IMAGE_APPS));
            who(kind, Path::new(TERMINAL), reserved, core, &|| rouge_peer::mounts_of(&conn))
        };
        let who = match rouge_peer::caller(conn.as_fd()).ok().filter(|c| c.uid() == person.uid).and_then(|c| terminal(c.kind())) {
            Some(who) => who,
            None => {
                let _ = rouge_peer::write_message(&mut conn, refused("not_allowed").to_string().as_bytes(), HOLDER);
                continue;
            }
        };
        let Some(place) = Place::take(held.of(who), CONNECTIONS) else { continue };
        let watching = Arc::clone(watching.of(who));
        let person = Arc::clone(&person);
        let made = std::thread::Builder::new().stack_size(512 << 10).spawn(move || {
            connection(&person, who, conn, &watching, place);
        });
        if let Err(e) = made {
            rouge_peer::log!("rouge-env: a thread: {e}");
        }
    }
}

#[cfg(test)]
mod tests;
