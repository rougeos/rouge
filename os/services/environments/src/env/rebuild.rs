//! `Rebuild` (T3153): the main container made anew from the newest build of the
//! environment's image. The home and Homebrew are outside it (kept.rs), and
//! the containers that the person started are left alone.
//!
//! A thread of `serve` does it: the download, without the environment's lock,
//! and then in one hold of it a second container, started, which shows that it
//! runs, and the exchange. So whoever holds the lock knows that a container of
//! either of the two names below is a leftover, of a rebuild that failed or was
//! cut off, and puts it right (`leftovers`). The file `rebuild-<id>` of the
//! runtime folder says how far it is, and that it is wanted: whoever removes it
//! (`CancelRebuild`, `Stop`, `Remove`) ends it at its next look.

use crate::record::{Person, Record, Res, dev_mode_of, new_id};
use crate::{MAIN, image, kept, link, sessions};
use serde_json::{Value, json};
use std::path::PathBuf;
use std::time::{Duration, Instant};

// Names that no container of the person's own has.
const NEXT: &str = "rouge-main-next";
const OLD: &str = "rouge-main-old";
const FAILED: &str = "failed";
/// How often how far it is, is written down.
const EVERY: Duration = Duration::from_secs(1);

#[derive(serde::Serialize, serde::Deserialize)]
struct State {
    token: String,
    pid: u32,
    /// "fetching", "making", "exchanging" or "failed".
    phase: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    reason: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    received: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    total: Option<u64>,
}

impl State {
    /// A thread of a process that is there is at it.
    fn is_going(&self) -> bool {
        let is_serving = |words: Vec<u8>| words.split(|&b| b == 0).any(|w| w == b"serve");
        self.phase != FAILED && std::fs::read(format!("/proc/{}/cmdline", self.pid)).is_ok_and(is_serving)
    }
}

fn state_of(person: &Person, id: &str) -> PathBuf {
    person.run_of(id).with_file_name(format!("rebuild-{id}"))
}

fn ended_of(person: &Person, id: &str) -> PathBuf {
    person.run_of(id).with_file_name(format!("ended-{id}"))
}

fn read(person: &Person, id: &str) -> Option<State> {
    serde_json::from_slice(&std::fs::read(state_of(person, id)).ok()?).ok()
}

/// Replaces `path` whole, and says that `List` answers something else.
fn put(person: &Person, path: PathBuf, said: &impl serde::Serialize) -> Res<()> {
    let new = path.with_extension("new");
    let text = serde_json::to_vec(said).map_err(|e| e.to_string())?;
    std::fs::write(&new, text)
        .and_then(|()| std::fs::rename(&new, &path))
        .map_err(|e| format!("{}: {e}", path.display()))?;
    link::changed(person);
    Ok(())
}

fn write(person: &Person, id: &str, state: &State) -> Res<()> {
    put(person, state_of(person, id), state)
}

/// Ends one that goes on, and takes away what is said of it and of the last.
/// With the environment's lock.
pub fn forget(person: &Person, id: &str) {
    let had = [state_of(person, id), ended_of(person, id)].map(|p| std::fs::remove_file(p).is_ok());
    if had.contains(&true) {
        link::changed(person);
    }
}

/// Whether the environment is being rebuilt now.
pub fn is_going(person: &Person, id: &str) -> bool {
    read(person, id).is_some_and(|s| s.is_going())
}

/// `rebuild` of `List`.
pub fn of_list(person: &Person, id: &str) -> Option<Value> {
    let state = read(person, id).filter(|s| s.phase == FAILED || s.is_going())?;
    let mut said = json!(state);
    let fields = said.as_object_mut()?;
    fields.remove("token");
    fields.remove("pid");
    Some(said)
}

/// `ended` of `List`: the sessions that the last rebuild ended.
pub fn ended(person: &Person, id: &str) -> Value {
    let said = std::fs::read(ended_of(person, id)).ok();
    said.and_then(|s| serde_json::from_slice(&s).ok()).unwrap_or_else(|| json!([]))
}

/// `can_rebuild` of `List`: by the record and `kept` alone.
pub fn can(person: &Person, record: &Record) -> bool {
    kept::state(person, &record.id) == Ok(kept::Kept::Yes) && image::has_registry(&record.image) && !record.image.contains('@')
}

/// Starts one, where none goes on. With the environment's lock; `Err`: the word
/// of the refusal.
pub fn start(person: &Person, record: &Record) -> Result<(), &'static str> {
    let id = &record.id;
    if !can(person, record) {
        return Err("cannot_rebuild");
    }
    if is_going(person, id) {
        return Ok(());
    }
    let failed = |e: String| {
        rouge_peer::log!("rouge-env: {id} is not rebuilt: {e}");
        "failed"
    };
    forget(person, id);
    let token = new_id().map_err(failed)?;
    let state = State { token: token.clone(), pid: std::process::id(), phase: "fetching".into(), reason: None, received: None, total: None };
    write(person, id, &state).map_err(failed)?;
    let own = Person { uid: person.uid, home: person.home.clone(), runtime: person.runtime.clone() };
    let record = record.clone();
    let spawned = std::thread::Builder::new().spawn(move || Rebuild { person: own, record, token }.run());
    spawned.map(drop).map_err(|e| {
        forget(person, id);
        failed(format!("a thread: {e}"))
    })
}

/// Cancels one that downloads. Looked at first without the lock, which the
/// rest of a rebuild holds: what is past the download, or ends by itself while
/// the lock is waited for, is too late.
pub fn cancel(person: &Person, id: &str) -> Result<(), &'static str> {
    let going = || read(person, id).filter(State::is_going).map(|s| s.phase);
    let seen = going();
    if seen.as_deref().is_some_and(|phase| phase != "fetching") {
        return Err("too_late");
    }
    let _lock = person.lock(id).map_err(|_| "failed")?;
    match going().as_deref() {
        Some("fetching") => forget(person, id),
        None if seen.is_none() => {}
        _ => return Err("too_late"),
    }
    Ok(())
}

/// What a `serve` before this one left: only `serve` rebuilds. At its start.
pub fn clear(person: &Person) {
    let runtime = state_of(person, "x");
    let entries = runtime.parent().and_then(|folder| std::fs::read_dir(folder).ok());
    for entry in entries.into_iter().flatten().flatten() {
        if entry.file_name().as_encoded_bytes().starts_with(b"rebuild-") {
            let _ = std::fs::remove_file(entry.path());
        }
    }
}

/// A client's word to the engine, its answer.
fn podman(person: &Person, id: &str, words: &[&str]) -> Res<String> {
    let mut command = crate::client(person, id);
    command.args(words);
    crate::ask(command, &format!("podman {}", words[0]))
}

/// What an end in the middle of an exchange, or before it, left: the old one
/// has its name back where the new one has not taken it, and the other goes.
pub fn leftovers(person: &Person, id: &str) -> Res<()> {
    let said = podman(person, id, &["ps", "-a", "--format", "{{.Names}}"])?;
    let is_there = |name: &str| said.lines().any(|l| l == name);
    if is_there(OLD) {
        if is_there(MAIN) {
            podman(person, id, &["rm", "--force", "--time=0", OLD])?;
        } else {
            podman(person, id, &["rename", OLD, MAIN])?;
        }
    }
    if is_there(NEXT) {
        podman(person, id, &["rm", "--force", "--time=0", NEXT])?;
    }
    Ok(())
}

/// Whether `name` is a container that `leftovers` is for.
pub fn is_leftover(name: &str) -> bool {
    name == NEXT || name == OLD
}

/// Removes an image that has no name left and that nothing is made of: one of
/// the person's own stays.
fn drop_unused(person: &Person, id: &str, image: &str) {
    if podman(person, id, &["image", "inspect", "--format", "{{len .RepoTags}}", image]).is_ok_and(|n| n == "0") {
        // Refused where a container or another image is made of it.
        let _ = podman(person, id, &["rmi", image]);
    }
}

/// The one rebuild of a thread.
struct Rebuild {
    person: Person,
    record: Record,
    token: String,
}

/// However the thread ends, its state does not stay "going": `serve` lives on,
/// so it would count as that.
impl Drop for Rebuild {
    fn drop(&mut self) {
        let (person, id) = (&self.person, &self.record.id);
        if read(person, id).is_some_and(|s| s.token == self.token && s.phase != FAILED) {
            let _ = std::fs::remove_file(state_of(person, id));
            link::changed(person);
        }
    }
}

impl Rebuild {
    fn is_wanted(&self) -> bool {
        dev_mode_of(self.person.uid) != Some(false)
            && read(&self.person, &self.record.id).is_some_and(|s| s.token == self.token)
    }

    /// Writes how it stands, if it is still wanted. With the lock.
    fn say(&self, phase: &str, reason: Option<&str>, bytes: (Option<u64>, Option<u64>)) -> Res<()> {
        if !self.is_wanted() {
            return Err("cancelled".into());
        }
        let state = State {
            token: self.token.clone(),
            pid: std::process::id(),
            phase: phase.into(),
            reason: reason.map(str::to_owned),
            received: bytes.0,
            total: bytes.1,
        };
        write(&self.person, &self.record.id, &state)
    }

    fn run(self) {
        let (person, id) = (&self.person, &self.record.id);
        let fetched = self.fetch();
        // Removed since: nothing is left to say or to tidy.
        let Ok(_lock) = person.lock(id) else { return };
        let Err(error) = fetched.and_then(|before| self.replace(before)) else { return };
        // An engine that does not run is not started to tidy.
        if crate::state(person, id).is_ok_and(|s| s == "running")
            && let Err(e) = leftovers(person, id)
        {
            rouge_peer::log!("rouge-env: {id}: {e}");
        }
        if self.is_wanted() {
            rouge_peer::log!("rouge-env: {id} is not rebuilt: {}", image::short(&error));
            if let Err(e) = self.say(FAILED, Some(image::reason(&error)), (None, None)) {
                rouge_peer::log!("rouge-env: {e}");
                // Nothing rather than "going on".
                let _ = std::fs::remove_file(state_of(person, id));
                link::changed(person);
            }
        } else if dev_mode_of(person.uid) == Some(false) {
            forget(person, id);
        }
    }

    /// The download, with the old one usable. Gives the image that the name
    /// had before.
    fn fetch(&self) -> Res<String> {
        let (person, record) = (&self.person, &self.record);
        let id = &record.id;
        {
            let _lock = person.lock(id)?;
            if !self.is_wanted() {
                return Err("cancelled".into());
            }
            crate::start(person, record)?;
        }
        let of_name = || podman(person, id, &["image", "inspect", "--format", "{{.Id}}", &record.image]);
        // None where the name has no image here.
        let before = of_name().unwrap_or_default();
        let mut said = None::<(Instant, Option<u64>, Option<u64>, bool)>;
        image::newest(person, record, |received, total, is_quiet| {
            let now = (received, total, is_quiet);
            let is_due = said.is_none_or(|(at, r, t, q)| q != is_quiet || (at.elapsed() >= EVERY && (r, t, q) != now));
            if is_due && let Ok(_lock) = person.lock(id) {
                said = Some((Instant::now(), received, total, is_quiet));
                // Not wanted any more: seen below.
                let _ = self.say("fetching", is_quiet.then_some("no_network"), (received, total));
            }
            kept::cut("fetching");
            self.is_wanted()
        })?;
        Ok(before)
    }

    /// The new container made beside the old one, and then the exchange: a few
    /// seconds, with the environment's lock.
    fn replace(&self, before: String) -> Res<()> {
        let (person, record) = (&self.person, &self.record);
        let id = &record.id;
        self.say("making", None, (None, None))?;
        // The engine may have ended meanwhile, and what it was started with is
        // what it can mount.
        crate::start(person, record)?;
        let view = std::fs::read(person.view_of(id)).ok();
        let folders = view.and_then(|v| serde_json::from_slice::<Vec<PathBuf>>(&v).ok()).unwrap_or_else(|| record.folders.clone());
        leftovers(person, id)?;
        let mut next = crate::main_run(person, record, NEXT, &record.image, &folders, true)?;
        let done = next.output().map_err(|e| format!("podman: {e}"))?;
        if !done.status.success() {
            return Err(format!("the new container did not start: {}", String::from_utf8_lossy(&done.stderr).trim()));
        }
        kept::cut("making");
        self.say("exchanging", None, (None, None))?;
        kept::cut("exchanging");
        if podman(person, id, &["container", "inspect", "--format", "{{.State.Status}}", NEXT])? != "running" {
            return Err("the new container did not go on running".into());
        }
        self.exchange(before)
    }

    fn exchange(&self, before: String) -> Res<()> {
        let (person, id) = (&self.person, &self.record.id);
        let state = crate::main_state(person, id)?;
        let has_main = state.is_some();
        // Its image: a commit of before, perhaps, with no name.
        let of_main = if has_main { podman(person, id, &["container", "inspect", "--format", "{{.Image}}", MAIN])? } else { String::new() };
        // The old one goes because `kept` is the truth: its name is on the disk first.
        kept::settle(person, id)?;
        let ended = sessions::end_all(person, id, "rebuilt");
        put(person, ended_of(person, id), &ended)?;
        let renamed = || -> Res<()> {
            if has_main {
                podman(person, id, &["stop", "--time=0", MAIN])?;
                kept::cut("stopped");
                podman(person, id, &["rename", MAIN, OLD])?;
                kept::cut("renamed-old");
            }
            podman(person, id, &["rename", NEXT, MAIN])?;
            kept::cut("renamed-new");
            Ok(())
        };
        if let Err(e) = renamed() {
            // The old one back, as it was; its sessions are gone. Started
            // where it ran, whatever became of the tidying.
            if let Err(e) = leftovers(person, id) {
                rouge_peer::log!("rouge-env: {id}: {e}");
            }
            if state.as_deref() == Some("running") {
                podman(person, id, &["start", MAIN])?;
            }
            return Err(e);
        }
        // Done: what fails from here on is only room not given back.
        if let Err(e) = leftovers(person, id) {
            rouge_peer::log!("rouge-env: {id}: {e}");
        }
        let _ = podman(person, id, &["untag", crate::KEPT]);
        let now = podman(person, id, &["image", "inspect", "--format", "{{.Id}}", &self.record.image]).ok();
        for old in [of_main, before] {
            if !old.is_empty() && now.as_ref() != Some(&old) {
                drop_unused(person, id, &old);
            }
        }
        crate::name_person(person, id);
        let _ = std::fs::remove_file(state_of(person, id));
        link::changed(person);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_thread_that_ends_leaves_nothing_said_to_go_on() {
        let top = std::env::temp_dir().join(format!("rouge-env-rebuild-{}", new_id().unwrap()));
        std::fs::create_dir_all(top.join("rouge-environments")).unwrap();
        let (uid, id) = (1000, new_id().unwrap());
        let person = || Person { uid, home: top.clone(), runtime: top.clone() };
        let record = Record { id: id.clone(), name: "one".into(), image: "x".into(), folders: vec![], home: crate::record::root_home(), color: String::new() };
        std::fs::create_dir_all(state_of(&person(), &id).parent().unwrap()).unwrap();
        for (token, phase, stays) in [("mine", "fetching", false), ("mine", "exchanging", false), ("mine", FAILED, true), ("another", "fetching", true)] {
            let state = State { token: token.into(), pid: 0, phase: phase.into(), reason: None, received: None, total: None };
            write(&person(), &id, &state).unwrap();
            drop(Rebuild { person: person(), record: record.clone(), token: "mine".into() });
            assert_eq!(state_of(&person(), &id).exists(), stays, "{token} {phase}");
        }
        std::fs::remove_dir_all(top).unwrap();
    }
}
