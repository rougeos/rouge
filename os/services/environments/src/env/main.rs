//! rouge-env: one person's dev environments, by command (spec 43; task T2353).
//!
//!     rouge-env create --name NAME --image IMAGE --folder DIR [--folder DIR...]
//!     rouge-env run ID [--] COMMAND...
//!     rouge-env socket ID
//!     rouge-env stop ID
//!     rouge-env list
//!     rouge-env remove ID
//!
//! `engine` and `wipe` are its own, run through `rouge-person-net podman`.

mod record;
mod view;

use record::{Person, Record, Res, check_id, new_id};
use std::io::{IsTerminal, Write};
use std::os::unix::process::CommandExt;
use std::path::PathBuf;
use std::process::{Command, ExitCode, Stdio};
use std::time::{Duration, Instant};

/// Puts a command into the person's network, and does not run it without.
const PERSON_NET: &str = "/usr/libexec/rouge-person-net/rouge-person-net";
/// The environment's one main container.
const MAIN: &str = "main";
/// How long an engine has to answer. The launcher waits 30 s for the network.
const START: Duration = Duration::from_secs(45);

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

fn state(id: &str) -> Res<&'static str> {
    Ok(
        match systemctl(&["is-active", &unit(id, "service")])?.as_str() {
            "active" | "activating" | "reloading" => "running",
            "failed" => "failed",
            _ => "stopped",
        },
    )
}

/// Dev mode has to be on for anything to begin (spec 43 section 1).
fn dev_mode_is_on(person: &Person) -> Res<()> {
    let file = std::fs::read(format!("/run/rouge/accounts-list/{}.json", person.uid)).ok();
    match file.as_deref().and_then(record::dev_mode) {
        Some(true) => Ok(()),
        Some(false) => Err("dev mode is off for this account".into()),
        None => Err("whether dev mode is on for this account is not known".into()),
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
            std::fs::metadata(&why).is_ok_and(|m| m.len() > 0) || state(id)? == "failed",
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

/// Starts the engine, if it does not run, and waits until it answers.
fn start(person: &Person, record: &Record) -> Res<()> {
    dev_mode_is_on(person)?;
    for folder in &record.folders {
        person.open_folder(folder)?;
    }
    network()?;
    // One that already runs keeps running, whatever this command finds.
    let ran = state(&record.id)? == "running";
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

/// Makes or starts the main container.
fn main_container(person: &Person, record: &Record) -> Res<()> {
    let mut command = client(person, &record.id);
    match main_state(person, &record.id)?.as_deref() {
        Some("running") => return Ok(()),
        Some(_) => {
            command.args(["start", MAIN]);
        }
        None => {
            // The network of the engine, which is the person's: what listens
            // in the container is on the localhost of their apps.
            command.args([
                "run",
                "-d",
                "--name",
                MAIN,
                "--init",
                "--network=host",
                "--log-driver=k8s-file",
                "--pull=missing",
            ]);
            for folder in &record.folders {
                let folder = folder.display();
                command.arg("-v").arg(format!("{folder}:{folder}"));
            }
            command.args([record.image.as_str(), "sleep", "infinity"]);
        }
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
    Ok(())
}

fn create(person: &Person, mut words: impl Iterator<Item = String>) -> Res<()> {
    let (mut name, mut image, mut folders) = (None, None, Vec::new());
    while let Some(word) = words.next() {
        let value = words.next().ok_or(format!("{word} needs a value"))?;
        match word.as_str() {
            "--name" => name = Some(value),
            "--image" => image = Some(value),
            "--folder" => folders.push(PathBuf::from(value)),
            _ => return Err(format!("unknown option {word}")),
        }
    }
    let name = name.ok_or("create needs --name")?;
    let image = image.ok_or("create needs --image")?;
    if name.is_empty() || name.chars().count() > 64 || name.chars().any(char::is_control) {
        return Err("a name has 1 to 64 characters and no control characters".into());
    }
    if image.is_empty()
        || image.starts_with('-')
        || image.chars().any(|c| c.is_control() || c.is_whitespace())
    {
        return Err("not the name of an image".into());
    }
    if folders.is_empty() {
        return Err("create needs --folder".into());
    }
    dev_mode_is_on(person)?;
    // Where the way to the person's folder has a link in it, theirs is resolved.
    if let Some(home) = std::env::var_os("HOME") {
        for folder in &mut folders {
            if let Ok(rest) = folder.strip_prefix(&home) {
                *folder = person.home.join(rest);
            }
        }
    }
    for folder in &folders {
        person.open_folder(folder)?;
    }
    // Named twice, it would be mounted twice, which Podman refuses.
    let mut seen = std::collections::HashSet::new();
    folders.retain(|f| seen.insert(f.clone()));
    let record = Record {
        id: new_id()?,
        name,
        image,
        folders,
    };
    person.save(&record)?;
    say(&record.id);
    Ok(())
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
        let engine = state(&id)?;
        let mut row = serde_json::json!({"id": record.id, "name": record.name, "image": record.image,
                                         "folders": record.folders, "engine": engine, "containers": []});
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

/// The store has files of the person's subordinate IDs, so it is deleted
/// inside their user namespace.
fn remove(person: &Person, id: &str) -> Res<()> {
    let _lock = person.lock(id)?;
    person.load(id)?;
    stop(id)?;
    let _ = std::fs::remove_file(person.why_of(id));
    let own = std::env::current_exe().map_err(|e| format!("our own path: {e}"))?;
    let status = Command::new(PERSON_NET)
        .arg("podman")
        .arg(own)
        .args(["wipe", id])
        .status();
    if !status.map_err(|e| format!("{PERSON_NET}: {e}"))?.success() {
        return Err("the store could not be deleted: the environment is kept".into());
    }
    let folder = person.folder_of(id);
    std::fs::remove_dir_all(&folder).map_err(|e| format!("{}: {e}", folder.display()))?;
    Ok(())
}

/// Deletes the store and the runtime folder. No symbolic link in it is followed.
fn wipe(id: &str) -> Res<()> {
    check_id(id)?;
    let person = Person::of(0)?;
    for folder in [person.folder_of(id).join("store"), person.run_of(id)] {
        match std::fs::remove_dir_all(&folder) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
                return Err(format!("{}: {e}", folder.display()));
            }
            _ => {}
        }
    }
    Ok(())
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
    let id = words
        .next()
        .ok_or("usage: rouge-env create|run|socket|stop|list|remove")?;
    check_id(&id)?;
    match verb.as_str() {
        "engine" => return view::engine(&id),
        "wipe" => wipe(&id)?,
        "stop" => {
            Person::of(uid())?.load(&id)?;
            stop(&id)?;
        }
        "remove" => remove(&Person::of(uid())?, &id)?,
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
            main_container(&person, &record)?;
            // Not held while the command runs.
            drop(lock);
            let mut exec = client(&person, &id);
            exec.args(["exec", "-i"]);
            if std::io::stdin().is_terminal() && std::io::stdout().is_terminal() {
                exec.arg("-t");
            }
            if let Some(folder) = record.folders.first() {
                exec.arg("-w").arg(folder);
            }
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
