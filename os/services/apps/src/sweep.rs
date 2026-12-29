//! At sign-in, before anything of the session starts: the account's own copy
//! of an app of the image, or of an extension of ours, that is not newer than
//! the image's is removed, so that the image's runs (T515, D403; os/docs/
//! apps.md, "The step at sign-in"). Its data, the person's overrides and
//! everything that the image does not have stay. What cannot be judged stays.
//!
//! `rouge-apps --sweep`, rouge-apps-sweep.service. Nothing but the account's
//! Flatpak folder is open to it for writing (Landlock).

use crate::apps::Apps;
use crate::flatpak::{Act, Build, Error, Half, Kind, Operation, Piece, Transaction, Watcher};
use crate::landlock::{shut_in, Access};
use crate::reserved;
use std::io::ErrorKind;
use std::os::linux::net::SocketAddrExt;
use std::os::unix::net::{SocketAddr, UnixDatagram};
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::time::Duration;

/// How long the sign-in waits for this. The work goes on after it.
const WAIT: Duration = Duration::from_secs(5);
/// Left in the account's folder while something is being removed: after a cut
/// the next sign-in runs the triggers (the unit's conditions name it too).
pub const MARK: &str = ".rouge-sweep";
/// The fixed time of a build that was given none, 2011-11-11T11:11:11Z: it
/// orders nothing. An app of the image has a time of its own (`app-date`,
/// os/include/delivery.yml).
const NO_DATE: u64 = 1_321_009_871;

/// Whether the account's build is not newer than the image's (D403). False
/// where it cannot be told.
pub fn is_not_newer(account: &Build, image: &Build) -> bool {
    let has_date = |b: &Build| b.date != 0 && b.date != NO_DATE;
    account.commit == image.commit || (has_date(account) && has_date(image) && account.date <= image.date)
}

fn folders(at: &Path) -> Vec<(String, PathBuf)> {
    let all = std::fs::read_dir(at).into_iter().flatten().flatten();
    // A link is no folder here: `current` is one.
    all.filter(|f| f.file_type().is_ok_and(|t| t.is_dir())).filter_map(|f| Some((f.file_name().into_string().ok()?, f.path()))).collect()
}

/// The account's pieces that go, by their folders alone. Only an id that is
/// kept for the system is looked at.
fn older(apps: &Apps, names: &[String]) -> Vec<Piece> {
    let mut all = Vec::new();
    let arch = crate::flatpak::arch();
    for (kind, of) in [(Kind::App, "app"), (Kind::Runtime, "runtime")] {
        for (id, of_id) in folders(&apps.account.join(of)).into_iter().filter(|(id, _)| reserved::is_under(id, names)) {
            let in_image = apps.image.join(of).join(&id);
            if !in_image.exists() {
                continue;
            }
            for (branch, folder) in folders(&of_id.join(&arch)) {
                let piece = Piece { kind, id: id.clone(), arch: arch.clone(), branch };
                let image = in_image.join(&piece.arch).join(&piece.branch);
                let stays = |why: &str| rouge_peer::log!("rouge-apps: {piece} of the account stays: {why}");
                match (Build::read(&folder.join("active")), Build::read(&image.join("active"))) {
                    (Some(account), Some(image)) if is_not_newer(&account, &image) => all.push(piece.clone()),
                    (Some(_), Some(_)) => stays("it is newer than the image's, or which is newer cannot be told"),
                    (Some(_), None) => stays("the image has no such branch that can be read"),
                    // Nothing in place under this name.
                    (None, _) if matches!(folder.join("active").try_exists(), Ok(false)) => {}
                    (None, _) => stays("its record cannot be read"),
                }
            }
        }
    }
    all
}

/// Takes what it was told, and nothing more.
struct Removing {
    chosen: Vec<String>,
}

impl Watcher for Removing {
    fn is_ready(&mut self, plan: &[Operation]) -> bool {
        let is_chosen = |o: &Operation| o.act == Act::Remove && self.chosen.contains(&o.piece.to_string());
        let is_so = plan.len() == self.chosen.len() && plan.iter().all(is_chosen);
        if !is_so {
            rouge_peer::log!("rouge-apps: Flatpak would not remove just what was chosen: nothing is removed");
        }
        is_so
    }
    /// The others go all the same.
    fn failed(&mut self, piece: &str, error: &Error) -> bool {
        rouge_peer::log!("rouge-apps: {piece} is not removed: {error}");
        true
    }
}

/// Removes them, with the room that they took, and none of their data:
/// Flatpak is not asked to.
fn remove(apps: &Apps, pieces: &[Piece]) -> Result<(), Error> {
    let installation = crate::flatpak::Installation::at(&apps.account)?;
    let transaction = Transaction::new(&installation, Half::Place, None)?;
    transaction.for_older_copies();
    for piece in pieces {
        transaction.remove(&piece.to_string())?;
    }
    let mut watcher = Removing { chosen: pieces.iter().map(Piece::to_string).collect() };
    crate::halves::keeping_the_lists(&apps.account.join("repo/tmp/cache"), || transaction.run(&mut watcher))
}

/// Flatpak's own triggers, which write what the menu, the icons and the file
/// types are looked up in: without them these go on naming a removed copy, and
/// the account's folder comes before the image's. Flatpak runs each in a
/// sandbox that cannot start in a closed process, so the unit tells it of
/// none, and they are run here, closed like the rest.
const TRIGGERS: &str = "/usr/share/flatpak/triggers";

fn run_triggers(apps: &Apps, triggers: &Path) {
    for trigger in std::fs::read_dir(triggers).into_iter().flatten().flatten().map(|f| f.path()) {
        if trigger.extension().is_some_and(|e| e == "trigger") {
            match std::process::Command::new(&trigger).arg(&apps.account).status() {
                Ok(status) if status.success() => {}
                Ok(status) => rouge_peer::log!("rouge-apps: {}: {status}", trigger.display()),
                Err(e) => rouge_peer::log!("rouge-apps: {}: {e}", trigger.display()),
            }
        }
    }
}

/// Makes the mark, or finds the one of a run that was cut. Nothing else of
/// that name is followed or written to.
fn is_marked(mark: &Path) -> bool {
    let is_file = || std::fs::symlink_metadata(mark).is_ok_and(|m| m.is_file());
    match std::fs::File::options().write(true).create_new(true).open(mark) {
        Ok(_) => true,
        Err(e) if e.kind() == ErrorKind::AlreadyExists && is_file() => true,
        Err(e) => {
            rouge_peer::log!("rouge-apps: {}: {e}: nothing is removed", mark.display());
            false
        }
    }
}

/// The whole step: what was removed. `triggers`: the folder of them.
pub fn sweep(apps: &Apps, triggers: &Path) -> Vec<Piece> {
    let mark = apps.account.join(MARK);
    let was_cut = std::fs::symlink_metadata(&mark).is_ok_and(|m| m.is_file());
    let Some(names) = reserved::names(&apps.reserved) else {
        rouge_peer::log!("rouge-apps: the list of the ids kept for the system cannot be read: nothing is removed");
        return Vec::new();
    };
    let pieces = older(apps, &names);
    if pieces.is_empty() && !was_cut || !pieces.is_empty() && !is_marked(&mark) {
        return Vec::new();
    }
    if !pieces.is_empty() {
        if let Err(e) = remove(apps, &pieces) {
            rouge_peer::log!("rouge-apps: the account's older copies are not removed: {e}");
        }
    }
    run_triggers(apps, triggers);
    let _ = std::fs::remove_file(&mark);
    // Removed is what is surely not there any more.
    let is_gone = |p: &Piece| {
        let of = if p.kind == Kind::App { "app" } else { "runtime" };
        matches!(apps.account.join(of).join(&p.id).join(&p.arch).join(&p.branch).join("active").try_exists(), Ok(false))
    };
    pieces.into_iter().filter(is_gone).collect()
}

/// Tells the service manager that the sign-in may go on.
fn say_ready() {
    let Some(to) = std::env::var_os("NOTIFY_SOCKET") else { return };
    let address = match to.as_encoded_bytes() {
        [b'@', name @ ..] => SocketAddr::from_abstract_name(name),
        _ => SocketAddr::from_pathname(&to),
    };
    let sent = address.and_then(|a| UnixDatagram::unbound()?.send_to_addr(b"READY=1", &a));
    if let Err(e) = sent {
        rouge_peer::log!("rouge-apps: the service manager is not told: {e}");
    }
}

/// The unit's one run. The sign-in goes on when this is done, or after `WAIT`.
pub fn work(account: PathBuf) -> Result<(), String> {
    let path = Path::new;
    // Before there is a second thread: the rule is the thread's and its children's.
    let closed = shut_in(
        &[
            (&account, Access::Write),
            // Flatpak's triggers, and what they run.
            (path("/usr"), Access::Start),
            (path("/etc"), Access::Look),
            (path("/proc"), Access::Look),
            (path("/dev/null"), Access::File),
            (path("/dev/urandom"), Access::File),
        ],
        false,
    );
    if let Err(e) = closed {
        say_ready();
        return Err(format!("the person's files cannot be closed: {e}"));
    }
    let apps = Apps::of_account(account, path("/nonexistent"));
    let (done, ended) = mpsc::channel();
    let work = std::thread::spawn(move || {
        for piece in sweep(&apps, path(TRIGGERS)) {
            rouge_peer::log!("rouge-apps: removed the account's {piece}: the image's is not older");
        }
        let _ = done.send(());
    });
    let _ = ended.recv_timeout(WAIT);
    say_ready();
    work.join().map_err(|_| "the step failed".into())
}
