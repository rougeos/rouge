//! rouge-env: one person's dev environments, by command (spec 43; task T2353).
//!
//!     rouge-env create --name NAME [--image ID|IMAGE] (--folder DIR [--folder DIR...] | --no-folder)
//!     rouge-env images
//!     rouge-env run ID [--] COMMAND...
//!     rouge-env socket ID
//!     rouge-env stop ID
//!     rouge-env list
//!     rouge-env remove ID
//!     rouge-env rename ID NAME
//!     rouge-env folders ID (--folder DIR [--folder DIR...] | --no-folder)
//!     rouge-env first
//!
//! `first` makes the first environment where it is due (first.rs).
//!
//! `engine`, `wipe`, `empty` and `sweep` are its own, run through
//! `rouge-person-net podman`;
//! `ready` is the service's, before a linked app's command.

#[path = "../frame.rs"]
#[allow(dead_code)]
mod frame;
#[path = "../command.rs"]
#[allow(dead_code)]
mod command;
mod commands;
mod first;
mod image;
mod kept;
mod life;
#[path = "../link.rs"]
#[allow(dead_code)]
mod link;
mod rebuild;
mod record;
mod sessions;
mod view;
mod watch;

use record::{Person, Record, Res, by_fd, check_id, dev_mode_of, new_id, open_directory, root_home};
use std::io::{IsTerminal, Write};
use std::os::unix::process::CommandExt;
use std::path::{Component, Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};
use std::time::{Duration, Instant};

/// Puts a command into the person's network, and does not run it without.
const PERSON_NET: &str = "/usr/libexec/rouge-person-net/rouge-person-net";
/// The environment's one main container.
const MAIN: &str = "main";
/// How long an engine has to answer. The launcher waits 30 s for the network.
const START: Duration = Duration::from_secs(45);
/// The main container's label of the folders it was made with.
const FOLDERS: &str = "rouge.folders";
/// Its label where it has what sessions need in it.
const SESSIONS: &str = "rouge.sessions";
/// The program that holds a session, mounted into the main container. Static,
/// as it runs in whatever image the container is of.
const HOLDER: &str = "/usr/libexec/rouge-environments/rouge-session";
/// The main container as it was, where it is made anew with other folders.
const KEPT: &str = "localhost/rouge-env-main";

fn unit(id: &str, kind: &str) -> String {
    format!("rouge-environments-engine@{id}.{kind}")
}

fn systemctl(words: &[&str]) -> Res<String> {
    let done = Command::new("/usr/bin/systemctl")
        .arg("--user")
        .args(words)
        .stdin(Stdio::null())
        .output();
    let done = done.map_err(|e| format!("systemctl: {e}"))?;
    let said = String::from_utf8_lossy(&done.stdout).trim().to_owned();
    // `is-active` says what it found, also when it exits with an error.
    if done.status.success() || words[0] == "is-active" {
        Ok(said)
    } else {
        Err(format!(
            "systemctl {}: {}",
            words.join(" "),
            String::from_utf8_lossy(&done.stderr).trim()
        ))
    }
}

fn state(person: &Person, id: &str) -> Res<&'static str> {
    Ok(
        match systemctl(&["is-active", &unit(id, "service")])?.as_str() {
            // The unit stays when the engine ends for want of containers, and
            // is still there for a moment when it says why it ends.
            "active" if person.idle_of(id).exists() || said_why(person, id).is_some() => "stopped",
            "active" | "activating" | "reloading" => "running",
            "failed" => "failed",
            _ => "stopped",
        },
    )
}

/// Why the engine was ended or did not start, where it left that.
fn said_why(person: &Person, id: &str) -> Option<String> {
    std::fs::read_to_string(person.why_of(id))
        .ok()
        .filter(|why| !why.is_empty())
}

/// Dev mode has to be on for anything to begin (spec 43 section 1).
fn dev_mode_is_on(person: &Person) -> Res<()> {
    match dev_mode_of(person.uid) {
        Some(true) => Ok(()),
        Some(false) => Err("Developer Mode is off".into()),
        None => Err("it is not known whether Developer Mode is on".into()),
    }
}

/// A client of the engine of `id`.
fn client(person: &Person, id: &str) -> Command {
    let mut command = Command::new("/usr/bin/podman");
    command
        .arg("--url")
        .arg(format!("unix://{}", person.socket_of(id).display()));
    command
}

fn stop(id: &str) -> Res<()> {
    // Both at once: a socket left behind would start the engine again.
    systemctl(&["stop", &unit(id, "socket"), &unit(id, "service")])?;
    Ok(())
}

/// The launcher, asked alone: with no network of the person it says why.
fn network() -> Res<()> {
    let done = Command::new(PERSON_NET)
        .args(["podman", "/usr/bin/true"])
        .stdin(Stdio::null())
        .output()
        .map_err(|e| format!("{PERSON_NET}: {e}"))?;
    if !done.status.success() {
        return Err(format!(
            "the engine did not start: no network of yours ({})",
            String::from_utf8_lossy(&done.stderr).trim()
        ));
    }
    Ok(())
}

/// Whether the engine of `id` answers. A connection that waited while it
/// failed or ended is closed, so one that fails says only "not now".
fn answers(person: &Person, id: &str) -> Res<bool> {
    let began = Instant::now();
    let why = person.why_of(id);
    let failed = || {
        Ok::<_, String>(
            std::fs::metadata(&why).is_ok_and(|m| m.len() > 0) || state(person, id)? == "failed",
        )
    };
    loop {
        let mut ping = client(person, id)
            .args(["version", "--format", "{{.Server.Version}}"])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| format!("podman: {e}"))?;
        loop {
            if let Some(status) = ping.try_wait().map_err(|e| format!("podman: {e}"))? {
                if status.success() {
                    return Ok(true);
                }
                break;
            }
            if began.elapsed() > START || failed()? {
                let _ = ping.kill();
                let _ = ping.wait();
                return Ok(false);
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        if began.elapsed() > START || failed()? {
            return Ok(false);
        }
        std::thread::sleep(Duration::from_millis(200));
    }
}

/// How long a client of ours that is just leaving is given: a `List` asks a
/// running engine what runs in it.
const LEAVING: Duration = Duration::from_secs(2);

/// The same in the varlink `List`, which is asked often and for every
/// environment: a connection that stays must not hold each answer.
const LOOK: Duration = Duration::from_millis(200);

/// Whether a running engine is there for somebody: a program in a container, or
/// a client that stays connected. Our own download is nobody's. Not known is in
/// use.
fn is_in_use(person: &Person, record: &Record, leaving: Duration) -> bool {
    let id = &record.id;
    let group = systemctl(&["show", "--property=ControlGroup", "--value", &unit(id, "service")]);
    let Some(group) = group.ok().filter(|g| g.starts_with('/')) else {
        return true;
    };
    if life::programs_run(&Path::new("/sys/fs/cgroup").join(group.trim_start_matches('/'))) {
        return true;
    }
    if image::is_pulling(person, record) {
        return false;
    }
    let began = Instant::now();
    while life::connected_in("/proc/self/net/unix", &person.socket_of(id)) != Some(false) {
        if began.elapsed() > leaving {
            return true;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    false
}

/// Whether the engine was started with other folders than the record has now.
fn has_other_folders(person: &Person, record: &Record) -> bool {
    let view = std::fs::read(person.view_of(&record.id)).ok();
    let view = view.and_then(|v| serde_json::from_slice::<Vec<PathBuf>>(&v).ok());
    view.is_some_and(|folders| folders != record.folders)
}

/// `restart_needed` of `SetFolders` and `List`: the engine runs with other
/// folders than the record has and is there for somebody, so it keeps them
/// until it is stopped. Starts nothing.
fn keeps_other_folders(person: &Person, record: &Record, is_running: bool, leaving: Duration) -> bool {
    is_running && has_other_folders(person, record) && is_in_use(person, record, leaving)
}

/// Starts the engine, if it does not run, and waits until it answers. One that
/// runs for nobody with other folders than the record's is started anew. With
/// the environment's lock.
fn start(person: &Person, record: &Record) -> Res<()> {
    let ran = state(person, &record.id).is_ok_and(|s| s == "running");
    let started = start_engine(person, record);
    // Not for one that ran already, as one does at each command of a linked
    // app: nothing that `List` says is another for it.
    if !ran || started.is_err() {
        link::changed(person);
    }
    started
}

fn start_engine(person: &Person, record: &Record) -> Res<()> {
    dev_mode_is_on(person)?;
    for folder in &record.folders {
        person.open_folder(folder)?;
    }
    network()?;
    // One that already runs keeps running, whatever this command finds.
    let mut ran = state(person, &record.id)? == "running";
    // A download holds its engine: this one waits for its end.
    if ran && has_other_folders(person, record) && !image::is_pulling(person, record) && !rebuild::is_going(person, &record.id)
        && !is_in_use(person, record, LEAVING)
    {
        stop(&record.id)?;
        ran = false;
    }
    let why = person.why_of(&record.id);
    // What an earlier start left.
    if !ran {
        let _ = std::fs::remove_file(&why);
    }
    let (socket, service) = (unit(&record.id, "socket"), unit(&record.id, "service"));
    // What failed before may work now.
    let _ = systemctl(&["reset-failed", &socket, &service]);
    systemctl(&["start", &socket, &service])?;
    if !answers(person, &record.id)? {
        if ran {
            return Err("the engine runs and does not answer (rouge-env stop ends it)".into());
        }
        let said = std::fs::read_to_string(&why).unwrap_or_default();
        stop(&record.id)?;
        let said = if said.is_empty() {
            "and did not say why".into()
        } else {
            said
        };
        return Err(format!("the engine did not start: {said}"));
    }
    Ok(())
}

/// The names of the engine's containers.
fn containers(person: &Person, id: &str) -> Res<Vec<String>> {
    let mut command = client(person, id);
    command.args(["ps", "-a", "--format", "{{.Names}}"]);
    Ok(ask(command, "podman ps")?.lines().map(str::to_owned).collect())
}

/// What the engine says of the main container, `None` when there is none.
fn main_state(person: &Person, id: &str) -> Res<Option<String>> {
    let done = client(person, id)
        .args([
            "ps",
            "-a",
            "--filter",
            "name=^main$",
            "--format",
            "{{.State}}",
        ])
        .output()
        .map_err(|e| format!("podman: {e}"))?;
    if !done.status.success() {
        return Err(format!(
            "podman ps: {}",
            String::from_utf8_lossy(&done.stderr).trim()
        ));
    }
    Ok(String::from_utf8_lossy(&done.stdout)
        .lines()
        .next()
        .map(str::to_owned))
}

/// One answer of a client, or why there is none.
fn ask(mut command: Command, what: &str) -> Res<String> {
    let done = command.output().map_err(|e| format!("podman: {e}"))?;
    if !done.status.success() {
        return Err(format!(
            "{what}: {}",
            String::from_utf8_lossy(&done.stderr).trim()
        ));
    }
    Ok(String::from_utf8_lossy(&done.stdout).trim().to_owned())
}

/// What `podman image exists` says: 0 that it is, 1 that it is not, and all
/// else that it is not known, which is not "no".
fn is_there(mut exists: Command) -> Res<bool> {
    let done = exists.output().map_err(|e| format!("podman: {e}"))?;
    match done.status.code() {
        Some(0) => Ok(true),
        Some(1) => Ok(false),
        _ => Err(format!(
            "whether the environment was kept as an image is not known: {}",
            String::from_utf8_lossy(&done.stderr).trim()
        )),
    }
}

/// The folders that the main container was made with: none for one made with
/// none, and not known for one made before there was a note.
fn folders_of_main(person: &Person, id: &str) -> Res<Option<Vec<PathBuf>>> {
    let said = label(person, id, FOLDERS)?;
    // Not known, and so made anew at the next start.
    if said.is_empty() {
        return Ok(None);
    }
    serde_json::from_str(&said).map(Some).map_err(|e| format!("the main container's folders: {e}"))
}

/// A label of the main container, empty where it has none.
fn label(person: &Person, id: &str, name: &str) -> Res<String> {
    let mut command = client(person, id);
    let label = format!("{{{{index .Config.Labels \"{name}\"}}}}");
    command.args(["container", "inspect", MAIN, "--format", &label]);
    ask(command, "podman inspect")
}

/// Whether the main container was made with what sessions need.
fn holds_sessions(person: &Person, id: &str) -> Res<bool> {
    Ok(label(person, id, SESSIONS)? == "1")
}

/// Makes or starts the main container, and gives the folders it has. Folders
/// cannot be added to a container: one that does not run and has others than
/// the record is kept as an image and made anew from it.
fn main_container(person: &Person, record: &Record) -> Res<Vec<PathBuf>> {
    let folders = made_main(person, record)?;
    image::ready(person, record)?;
    Ok(folders)
}

/// Whether the main container could only be made by downloading its image.
fn needs_image(person: &Person, record: &Record) -> Res<bool> {
    if main_state(person, &record.id)?.is_some() {
        return Ok(false);
    }
    for name in [KEPT, &record.image] {
        let mut exists = client(person, &record.id);
        exists.args(["image", "exists", name]);
        if is_there(exists)? {
            return Ok(false);
        }
    }
    Ok(true)
}

fn made_main(person: &Person, record: &Record) -> Res<Vec<PathBuf>> {
    let mut image = record.image.as_str();
    let mut command = client(person, &record.id);
    // What a rebuild that was cut off left, before anything is decided.
    if containers(person, &record.id)?.iter().any(|n| rebuild::is_leftover(n)) {
        rebuild::leftovers(person, &record.id)?;
    }
    let mut made = main_state(person, &record.id)?;
    // One that runs is moved after its next Stop.
    if made.as_deref() == Some("running") {
        let had = folders_of_main(person, &record.id)?;
        return Ok(had.unwrap_or_else(|| record.folders.clone()));
    }
    // Its home and Homebrew are kept outside it (kept.rs), from now on where
    // they were not yet. Where that cannot be done now, all stays as it was.
    let mut keeps = kept::state(person, &record.id)?;
    let mut is_committed = false;
    if keeps == kept::Kept::NotYet {
        match move_out(person, record, made.is_some()) {
            Ok(()) => is_committed = made.is_some(),
            Err(e) => rouge_peer::log!("rouge-env: {}: {e}", record.id),
        }
        keeps = kept::state(person, &record.id)?;
    }
    if made.is_some() {
        let had = folders_of_main(person, &record.id)?;
        let is_without = keeps == kept::Kept::Yes && label(person, &record.id, kept::LABEL)? != "1";
        if had.as_ref() != Some(&record.folders) || !holds_sessions(person, &record.id)? || is_without {
            // It goes because `kept` is the truth: its name is on the disk first.
            if keeps == kept::Kept::Yes {
                kept::settle(person, &record.id)?;
            }
            if !(is_committed && keeps == kept::Kept::Yes) {
                commit_main(person, &record.id)?;
            }
            let mut gone = client(person, &record.id);
            gone.args(["rm", MAIN]);
            ask(gone, "podman rm")?;
            kept::cut("removed");
            made = None;
        }
    }
    // There from the moment it is kept until its container is made anew, so
    // that one that was cut off is taken up again.
    let mut exists = client(person, &record.id);
    exists.args(["image", "exists", KEPT]);
    let kept = made.is_none() && is_there(exists)?;
    if kept {
        image = KEPT;
    }
    if made.is_some() {
        command.args(["start", MAIN]);
    } else {
        command = main_run(person, record, MAIN, image, &record.folders, keeps == kept::Kept::Yes)?;
    }
    let done = command
        .stdout(Stdio::null())
        .output()
        .map_err(|e| format!("podman: {e}"))?;
    // Another command may have made it in the meantime.
    if !done.status.success() && main_state(person, &record.id)?.as_deref() != Some("running") {
        return Err(format!(
            "the main container did not start: {}",
            String::from_utf8_lossy(&done.stderr).trim()
        ));
    }
    kept::cut("created");
    if kept {
        let mut done_with = client(person, &record.id);
        done_with.args(["untag", KEPT]);
        ask(done_with, "podman untag")?;
    }
    name_person(person, &record.id);
    Ok(folders_of_main(person, &record.id)?.unwrap_or_default())
}

/// The command that makes a main container, called `name`, and starts it.
fn main_run(person: &Person, record: &Record, name: &str, image: &str, folders: &[PathBuf], keeps: bool) -> Res<Command> {
    let mut command = client(person, &record.id);
    // The network of the engine, which is the person's: what listens in the
    // container is on the localhost of their apps.
    command.args(["run", "-d", "--name", name, "--init", "--network=host", "--log-driver=k8s-file", "--pull=missing"]);
    let said = serde_json::to_string(folders).map_err(|e| e.to_string())?;
    command.arg("--label").arg(format!("{FOLDERS}={said}"));
    // The holder of sessions, and the folder where their sockets are, which
    // the engine's start has emptied.
    let holders = person.run_of(&record.id).join("sessions");
    command.arg("--label").arg(format!("{SESSIONS}=1"));
    command.arg("-v").arg(format!("{HOLDER}:{}:ro", sessions::PROGRAM));
    command
        .arg("-v")
        .arg(format!("{}:{}", holders.display(), sessions::FOLDER));
    for folder in folders {
        let folder = folder.display();
        command.arg("-v").arg(format!("{folder}:{folder}"));
    }
    if keeps {
        command.arg("--label").arg(format!("{}=1", kept::LABEL));
        let own = person.folder_of(&record.id);
        for ((name, _), at) in kept::FOLDERS.iter().zip([record.home.as_path(), Path::new(kept::BREW)]) {
            command.arg("-v").arg(format!("{}:{}", own.join(name).display(), at.display()));
        }
    }
    // Ours, whatever the image says it runs.
    command.args(["--entrypoint", "sh", image, "-c", life::KEEP]);
    Ok(command)
}

/// The main container as it is, as an image.
fn commit_main(person: &Person, id: &str) -> Res<()> {
    let mut keep = client(person, id);
    keep.args(["commit", "--quiet", MAIN, KEPT]);
    ask(keep, "the main container could not be kept")?;
    Ok(())
}

/// Fills the home and Homebrew folders from what the environment is now: its
/// stopped container, kept as an image, else what a main container would be
/// made from. Until `kept` is there, the container stays the truth.
fn move_out(person: &Person, record: &Record, has_main: bool) -> Res<()> {
    let mut exists = client(person, &record.id);
    exists.args(["image", "exists", KEPT]);
    // What an earlier try copied makes room for what is committed.
    kept::clear(person, &record.id)?;
    let image = if has_main {
        commit_main(person, &record.id)?;
        KEPT
    } else if is_there(exists)? {
        KEPT
    } else {
        &record.image
    };
    kept::cut("committed");
    let filled = kept::fill(person, record, image);
    // With nothing to mount, the container goes on as it is, and what was
    // committed is only room taken.
    if has_main && kept::state(person, &record.id)? != kept::Kept::Yes {
        let mut done_with = client(person, &record.id);
        done_with.args(["rmi", KEPT]);
        ask(done_with, "podman rmi")?;
    }
    kept::cut("marked");
    filled
}

/// The home of the user that commands run as in the main container, where a
/// shell starts in an environment with no folder. `/` where it has none.
fn home_in(person: &Person, id: &str) -> Res<PathBuf> {
    let mut command = client(person, id);
    command.args(["exec", MAIN, "sh", "-c", "cd 2>/dev/null && pwd || echo /"]);
    let said = ask(sessions::within(sessions::EXEC, &command), "podman exec")?;
    // What the container says of itself: one path, or nothing is made of it.
    Ok(Some(PathBuf::from(said)).filter(|p| p.is_absolute()).unwrap_or_else(|| "/".into()))
}

/// Gives the person's account name a user in the main container, which is its
/// root: an app that is a terminal asks for the shell of that name. At each
/// start, so containers made before have it too. One that cannot be given it
/// runs all the same.
fn name_person(person: &Person, id: &str) {
    let Some(name) = account_name(person.uid) else { return };
    let mut add = client(person, id);
    // As the container's root, whoever the image says its user is.
    add.args(["exec", "--user", "0:0", "-w", "/", MAIN, sessions::PROGRAM, "--account", &name]);
    if let Err(e) = ask(add, "the account's name was not added") {
        rouge_peer::log!("rouge-env: {id}: {e}");
    }
}

/// The name of the account `uid`, as this computer says it.
fn account_name(uid: u32) -> Option<String> {
    let mut buffer = vec![0 as libc::c_char; 16 << 10];
    // SAFETY: zeroed is an entry to be filled.
    let mut entry: libc::passwd = unsafe { std::mem::zeroed() };
    let mut found = std::ptr::null_mut();
    // SAFETY: room of the length said, and the name is read while it lives.
    unsafe {
        let failed = libc::getpwuid_r(uid, &mut entry, buffer.as_mut_ptr(), buffer.len(), &mut found);
        if failed != 0 || found.is_null() {
            return None;
        }
        std::ffi::CStr::from_ptr(entry.pw_name).to_str().ok().map(str::to_owned)
    }
}

/// A name, if it may be an environment's.
fn checked_name(name: String) -> Res<String> {
    if name.is_empty() || name.chars().count() > 64 || name.chars().any(char::is_control) {
        return Err("a name has 1 to 64 characters and no control characters".into());
    }
    Ok(name)
}

/// The folders, if an environment may have them.
fn checked_folders(person: &Person, mut folders: Vec<PathBuf>) -> Res<Vec<PathBuf>> {
    // Where the way to the person's folder has a link in it, theirs is resolved.
    // One way to write each: a link's reader takes no other.
    for folder in &mut folders {
        if folder.components().all(|c| matches!(c, Component::RootDir | Component::Normal(_))) {
            *folder = folder.components().collect();
        }
    }
    if let Some(home) = std::env::var_os("HOME") {
        for folder in &mut folders {
            // One under their folder by its own name is as it should be, whatever
            // HOME says.
            if !folder.starts_with(&person.home)
                && let Ok(rest) = folder.strip_prefix(&home)
            {
                *folder = person.home.join(rest);
            }
        }
    }
    for folder in &folders {
        // What a link's file and its reader can hold (patch 0021).
        if folder.to_str().is_none_or(|f| f.chars().any(char::is_control)) {
            return Err(format!(
                "{:?}: a folder's name must be text with no control character",
                folder.display()
            ));
        }
        person.open_folder(folder)?;
    }
    // Named twice, it would be mounted twice, which Podman refuses.
    let mut seen = std::collections::HashSet::new();
    folders.retain(|f| seen.insert(f.clone()));
    Ok(folders)
}

fn rename(person: &Person, id: &str, name: String) -> Res<()> {
    let _lock = person.lock(id)?;
    let mut record = person.load(id)?;
    record.name = checked_name(name)?;
    dev_mode_is_on(person)?;
    person.replace(&record)?;
    link::changed(person);
    Ok(())
}

/// Changes the record alone, as `rename` does.
fn set_color(person: &Person, id: &str, color: &str) -> Res<()> {
    let _lock = person.lock(id)?;
    let mut record = person.load(id)?;
    record.color = color.into();
    dev_mode_is_on(person)?;
    person.replace(&record)?;
    link::changed(person);
    Ok(())
}

/// What the command line says of folders: some, or in so many words none, so
/// that a forgotten `--folder` does not make an environment without.
fn said_folders(folders: Vec<PathBuf>, is_none: bool) -> Res<Vec<PathBuf>> {
    match (folders.is_empty(), is_none) {
        (true, false) => Err("an environment needs a --folder, or --no-folder for none".into()),
        (false, true) => Err("--folder and --no-folder do not go together".into()),
        _ => Ok(folders),
    }
}

fn folders_word(person: &Person, id: &str, mut words: impl Iterator<Item = String>) -> Res<()> {
    let (mut folders, mut is_none) = (Vec::new(), false);
    while let Some(word) = words.next() {
        if word == "--no-folder" {
            is_none = true;
            continue;
        }
        let value = words.next().ok_or(format!("{word} needs a value"))?;
        match word.as_str() {
            "--folder" => folders.push(PathBuf::from(value)),
            _ => return Err(format!("unknown option {word}")),
        }
    }
    let folders = said_folders(folders, is_none)?;
    if set_folders(person, id, folders)? {
        rouge_peer::log!(
            "rouge-env: the engine runs with the folders it had; the new ones take effect when it next starts (rouge-env stop {id})"
        );
    }
    Ok(())
}

/// Gives whether it keeps other folders until it is stopped
/// (`keeps_other_folders`). One that runs for nobody is started anew when it is
/// next asked for.
fn set_folders(person: &Person, id: &str, folders: Vec<PathBuf>) -> Res<bool> {
    let _lock = person.lock(id)?;
    let mut record = person.load(id)?;
    dev_mode_is_on(person)?;
    // The running engine could not mount them for the second container.
    if rebuild::is_going(person, id) {
        return Err("rebuilding".into());
    }
    record.folders = checked_folders(person, folders)?;
    person.replace(&record)?;
    link::follow(person, id)?;
    link::changed(person);
    let is_running = state(person, id)? == "running";
    Ok(keeps_other_folders(person, &record, is_running, LEAVING))
}

fn create(person: &Person, mut words: impl Iterator<Item = String>) -> Res<()> {
    let (mut name, mut image, mut folders, mut is_none) = (None, None, Vec::new(), false);
    while let Some(word) = words.next() {
        if word == "--no-folder" {
            is_none = true;
            continue;
        }
        let value = words.next().ok_or(format!("{word} needs a value"))?;
        match word.as_str() {
            "--name" => name = Some(value),
            "--image" => image = Some(value),
            "--folder" => folders.push(PathBuf::from(value)),
            _ => return Err(format!("unknown option {word}")),
        }
    }
    let name = checked_name(name.ok_or("create needs --name")?)?;
    // An id of the list, or the full name of any image; left out, the default.
    let image = match image {
        None => image::default_image()?,
        Some(word) => image::images().ok().and_then(|list| image::of_list(list, Some(&word))).unwrap_or(word),
    };
    if image.is_empty()
        || image.starts_with('-')
        || image.chars().any(|c| c.is_control() || c.is_whitespace())
    {
        return Err("not the name of an image".into());
    }
    say(&add(person, name, image, said_folders(folders, is_none)?)?);
    Ok(())
}

/// The record of a new environment, and its id.
fn add(person: &Person, name: String, image: String, folders: Vec<PathBuf>) -> Res<String> {
    dev_mode_is_on(person)?;
    let folders = checked_folders(person, folders)?;
    // Who made their own gets no first one afterwards, whatever they remove.
    let held = first::locked(person)?;
    let record = Record {
        id: new_id()?,
        name,
        image,
        folders,
        home: root_home(),
        color: person.new_color()?.into(),
    };
    person.save(&record)?;
    first::mark(&held)?;
    link::changed(person);
    Ok(record.id)
}

fn list(person: &Person) -> Res<()> {
    let folder = person.environments();
    let entries = match std::fs::read_dir(&folder) {
        Ok(entries) => entries
            .filter_map(|e| e.ok()?.file_name().into_string().ok())
            .filter(|n| check_id(n).is_ok())
            .collect(),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Vec::new(),
        Err(e) => return Err(format!("{}: {e}", folder.display())),
    };
    let mut rows = Vec::new();
    for id in entries {
        // A record that cannot be read is one that is being made or removed.
        let Ok(record) = person.load(&id) else {
            continue;
        };
        let engine = state(person, &id)?;
        let mut row = serde_json::json!({"id": record.id, "name": record.name, "color": record.color(), "image": record.image,
                                         "folders": record.folders, "engine": engine, "containers": []});
        // Why it was ended, or did not start.
        if engine != "running"
            && let Some(why) = said_why(person, &id)
        {
            row["why"] = why.into();
        }
        // Asking an engine that is stopped would start it.
        if engine == "running" {
            let done = client(person, &id)
                .args(["ps", "-a", "--format", "json"])
                .output()
                .map_err(|e| format!("podman: {e}"))?;
            let said: Vec<serde_json::Value> =
                serde_json::from_slice(&done.stdout).unwrap_or_default();
            row["containers"] = said
                .iter()
                .map(|c| serde_json::json!({"name": c["Names"][0], "image": c["Image"], "state": c["State"]}))
                .collect();
        }
        rows.push(row);
    }
    rows.sort_by_key(|r| {
        (
            r["name"].as_str().map(str::to_owned),
            r["id"].as_str().map(str::to_owned),
        )
    });
    say(&serde_json::Value::from(rows).to_string());
    Ok(())
}

/// Ends the engine, its containers and a download.
fn halt(person: &Person, id: &str) -> Res<()> {
    // One that fails may have changed something all the same.
    halt_engine(person, id).inspect_err(|_| link::changed(person))
}

fn halt_engine(person: &Person, id: &str) -> Res<()> {
    let _lock = person.lock(id)?;
    person.load(id)?;
    // Stopped by the person: not started again by itself.
    image::unwanted(person, id)?;
    image::forget(person, id)?;
    rebuild::forget(person, id);
    stop(id)?;
    link::changed(person);
    Ok(())
}

/// An environment has files of the person's subordinate IDs, and may have very
/// many: its folder is renamed aside, which removes it, and deleted after that
/// inside their user namespace (`sweep`).
fn remove(person: &Person, id: &str) -> Res<()> {
    remove_environment(person, id).inspect_err(|_| link::changed(person))
}

/// The start of the name of a removed environment's folder, which is no id.
const GONE: &str = "gone-";

fn remove_environment(person: &Person, id: &str) -> Res<()> {
    let lock = person.lock(id)?;
    person.load(id)?;
    // There was one: no first one is made once it is gone. The environment's
    // lock, then the folder's; who holds the folder's takes no other. On a full
    // disk it may fail, and the removal is what makes room.
    if let Err(e) = first::locked(person).and_then(|held| first::mark(&held)) {
        rouge_peer::log!("rouge-env: {e}");
    }
    // First: cut off from here on, it is not said to be ready.
    image::unready(person, id)?;
    image::unwanted(person, id)?;
    image::forget(person, id)?;
    rebuild::forget(person, id);
    stop(id)?;
    let _ = std::fs::remove_file(person.why_of(id));
    let _ = std::fs::remove_file(person.idle_of(id));
    let _ = std::fs::remove_file(person.view_of(id));
    let own = std::env::current_exe().map_err(|e| format!("our own path: {e}"))?;
    let status = Command::new(PERSON_NET)
        .arg("podman")
        .arg(own)
        .args(["wipe", id])
        .status();
    if !status.map_err(|e| format!("{PERSON_NET}: {e}"))?.success() {
        return Err("what ran it could not be deleted: the environment is kept".into());
    }
    let parent = open_directory(&person.environments()).map_err(|e| format!("{}: {e}", person.environments().display()))?;
    let (folder, gone) = (by_fd(&parent).join(id), by_fd(&parent).join(format!("{GONE}{id}")));
    std::fs::rename(&folder, &gone).map_err(|e| format!("{}: {e}", person.folder_of(id).display()))?;
    // It is gone: what fails from here on is no refusal.
    // Its links and what they gave go.
    if let Err(e) = link::follow(person, id) {
        rouge_peer::log!("rouge-env: the links of {id}: {e}");
    }
    link::changed(person);
    // The lock is on the very folder that the sweep takes.
    drop(lock);
    sweep_later(person);
    Ok(())
}

/// Starts `rouge-env sweep` where a removed environment's folder is there, and
/// does not wait for it. One that is cut off is taken up by the next.
fn sweep_later(person: &Person) {
    if removed(person).is_empty() {
        return;
    }
    let started = std::env::current_exe().and_then(|own| {
        // What it says goes to the journal, whoever asked for the removal.
        let mut sweep = Command::new("systemd-cat");
        sweep.args(["--identifier=rouge-env", PERSON_NET, "podman"]).arg(own).arg("sweep");
        sweep.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn()
    });
    match started {
        // Where this process stays, the child is not left as a dead one.
        Ok(mut child) => drop(std::thread::Builder::new().spawn(move || child.wait())),
        Err(e) => rouge_peer::log!("rouge-env: what was removed is not deleted yet: {e}"),
    }
}

/// The folders of removed environments.
fn removed(person: &Person) -> Vec<String> {
    let entries = std::fs::read_dir(person.environments()).into_iter().flatten();
    entries
        .filter_map(|e| e.ok()?.file_name().into_string().ok())
        .filter(|n| n.strip_prefix(GONE).is_some_and(|id| check_id(id).is_ok()))
        .collect()
}

/// Deletes the folders of removed environments, in the person's user
/// namespace. No link is followed.
fn sweep() -> Res<()> {
    let person = Person::of(0)?;
    let environments = person.environments();
    let parent = open_directory(&environments).map_err(|e| format!("{}: {e}", environments.display()))?;
    for name in removed(&person) {
        let path = by_fd(&parent).join(&name);
        // One at a time for each: another may be at it.
        let held = match kept::open_here(&environments.join(&name)) {
            Ok(held) => std::fs::File::from(held),
            Err(e) => {
                rouge_peer::log!("rouge-env: {}: {e}", environments.join(&name).display());
                continue;
            }
        };
        // SAFETY: a descriptor that is open.
        if unsafe { libc::flock(std::os::fd::AsRawFd::as_raw_fd(&held), libc::LOCK_EX | libc::LOCK_NB) } < 0 {
            continue;
        }
        if let Err(e) = kept::remove_tree(&path) {
            rouge_peer::log!("rouge-env: {}: {e}", environments.join(&name).display());
        }
    }
    Ok(())
}

/// `rouge-env ready ID`: the environment and its main container running, and
/// its folders said as JSON. `serve` asks it before it runs a linked app's
/// command, with no descriptor of the app's.
fn ready(person: &Person, id: &str) -> Res<()> {
    let _lock = person.lock(id)?;
    let record = person.load(id)?;
    start(person, &record)?;
    let folders = main_container(person, &record)?;
    // A command starts through the holder, which an older container has not.
    if !holds_sessions(person, id)? {
        return Err("the environment has to be stopped once before it can run an app's commands".into());
    }
    say(&serde_json::to_string(&folders).map_err(|e| e.to_string())?);
    Ok(())
}

/// Deletes the runtime folder. No symbolic link in it is followed.
fn wipe(id: &str) -> Res<()> {
    check_id(id)?;
    let run = Person::of(0)?.run_of(id);
    // Through the opened folder: no link in the way to it is followed.
    let parent = run.parent().ok_or("a path with no folder")?;
    let runtime = match open_directory(parent) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        other => other.map_err(|e| format!("{}: {e}", parent.display()))?,
    };
    kept::remove_tree(&by_fd(&runtime).join(run.file_name().ok_or("a path with no name")?))
        .map_err(|e| format!("{}: {e}", run.display()))
}

fn command() -> Res<i32> {
    let mut words = std::env::args().skip(1);
    let verb = words.next().unwrap_or_default();
    if verb == "create" {
        create(&Person::of(uid())?, words)?;
        return Ok(0);
    }
    if verb == "list" {
        list(&Person::of(uid())?)?;
        return Ok(0);
    }
    if verb == "images" {
        say(&serde_json::to_string(&image::images()?).map_err(|e| e.to_string())?);
        return Ok(0);
    }
    if verb == "first" {
        first::watch(&Person::of(uid())?)?;
        return Ok(0);
    }
    if verb == "serve" {
        sessions::serve(Person::of(uid())?)?;
        return Ok(0);
    }
    if verb == "sweep" {
        sweep()?;
        return Ok(0);
    }
    let id = words
        .next()
        .ok_or("usage: rouge-env create|images|run|socket|stop|list|remove|rename|folders")?;
    check_id(&id)?;
    match verb.as_str() {
        "engine" => return view::engine(&id),
        "wipe" => wipe(&id)?,
        "empty" => kept::empty(&Person::of(0)?, &id, &words.next().ok_or("empty needs its word")?)?,
        "stop" => halt(&Person::of(uid())?, &id)?,
        "remove" => remove(&Person::of(uid())?, &id)?,
        "rename" => match (words.next(), words.next()) {
            (Some(name), None) => rename(&Person::of(uid())?, &id, name)?,
            _ => return Err("usage: rouge-env rename ID NAME".into()),
        },
        "ready" => ready(&Person::of(uid())?, &id)?,
        "folders" => folders_word(&Person::of(uid())?, &id, words)?,
        "socket" => {
            let person = Person::of(uid())?;
            let _lock = person.lock(&id)?;
            start(&person, &person.load(&id)?)?;
            say(&format!("unix://{}", person.socket_of(&id).display()));
        }
        "run" => {
            let person = Person::of(uid())?;
            let mut words: Vec<String> = words.collect();
            if words.first().is_some_and(|w| w == "--") {
                words.remove(0);
            }
            if words.is_empty() {
                return Err("run needs a command".into());
            }
            let lock = person.lock(&id)?;
            let record = person.load(&id)?;
            start(&person, &record)?;
            let folders = main_container(&person, &record)?;
            // Not held while the command runs.
            drop(lock);
            let folder = match folders.first() {
                Some(folder) => folder.clone(),
                None => home_in(&person, &id)?,
            };
            let mut exec = client(&person, &id);
            exec.args(["exec", "-i"]);
            if std::io::stdin().is_terminal() && std::io::stdout().is_terminal() {
                exec.arg("-t");
            }
            exec.arg("-w").arg(folder);
            return Err(format!("podman: {}", exec.arg(MAIN).args(words).exec()));
        }
        _ => return Err(format!("unknown command {verb}")),
    }
    Ok(0)
}

/// What a command answers. A reader that has gone is no fault of ours.
fn say(line: &str) {
    let _ = writeln!(std::io::stdout(), "{line}");
}

fn uid() -> u32 {
    // SAFETY: no conditions.
    unsafe { libc::getuid() }
}

fn main() -> ExitCode {
    match command() {
        Ok(code) => ExitCode::from(code as u8),
        Err(e) => {
            rouge_peer::log!("rouge-env: {e}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_folder_whose_name_a_link_cannot_hold_is_refused() {
        let top = std::env::temp_dir().join(format!("rouge-env-names-{}", std::process::id()));
        let (fine, broken) = (top.join("files/work"), top.join("files/wo\nrk"));
        std::fs::create_dir_all(&fine).unwrap();
        std::fs::create_dir_all(&broken).unwrap();
        let home = top.canonicalize().unwrap();
        let person = Person { uid: 0, home: home.clone(), runtime: home.clone() };
        assert!(checked_folders(&person, vec![home.join("files/work")]).is_ok());
        // A slash at its end, which the link's reader would take for another.
        let ended = PathBuf::from(format!("{}/files/work/", home.display()));
        let taken = checked_folders(&person, vec![ended]).unwrap();
        assert_eq!(taken[0].as_os_str(), home.join("files/work").as_os_str());
        let said = checked_folders(&person, vec![home.join("files/wo\nrk")]).unwrap_err();
        assert!(said.contains("control character"), "{said}");
        std::fs::remove_dir_all(top).unwrap();
    }

    #[test]
    fn no_folder_is_said_and_not_forgotten() {
        let person = Person { uid: 0, home: "/nowhere".into(), runtime: "/nowhere".into() };
        assert_eq!(checked_folders(&person, Vec::new()).unwrap(), Vec::<PathBuf>::new());
        assert_eq!(said_folders(Vec::new(), true).unwrap(), Vec::<PathBuf>::new());
        let said = said_folders(Vec::new(), false).unwrap_err();
        assert!(said.contains("--no-folder"), "{said}");
        assert!(said_folders(vec!["/a".into()], true).is_err());
        assert_eq!(said_folders(vec!["/a".into()], false).unwrap(), [PathBuf::from("/a")]);
    }

    #[test]
    fn a_restart_is_needed_only_while_a_running_engine_has_other_folders() {
        let top = std::env::temp_dir().join(format!("rouge-env-view-{}", new_id().unwrap()));
        let person = Person { uid: 0, home: top.join("home"), runtime: top.join("run") };
        let record = Record {
            id: new_id().unwrap(),
            name: "n".into(),
            image: "a.io/b".into(),
            folders: vec!["/a".into()],
            home: root_home(),
            color: String::new(),
        };
        std::fs::create_dir_all(person.view_of(&record.id).parent().unwrap()).unwrap();
        // No unit is there to ask: not known is in use.
        let kept = |is_running| keeps_other_folders(&person, &record, is_running, Duration::ZERO);
        // No note of the engine's folders.
        assert!(!kept(true));
        std::fs::write(person.view_of(&record.id), r#"["/a"]"#).unwrap();
        assert!(!kept(true));
        std::fs::write(person.view_of(&record.id), r#"["/a","/b"]"#).unwrap();
        assert!(kept(true));
        assert!(!kept(false));
        std::fs::remove_dir_all(top).unwrap();
    }
}
