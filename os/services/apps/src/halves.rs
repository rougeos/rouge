//! An install and an update in two halves, each a process of its own in a unit
//! of its own (T516). The first downloads and checks: it has the network, and
//! can write in Flatpak's repository and nowhere else. The second puts in
//! place what is there: it has no network and no way to the session's bus,
//! and the person's files are open to it, because a process under Landlock
//! cannot start the sandbox that some apps need for it. It removes, too, and
//! cleans up.
//!
//! Neither can be inside the service's own unit. Flatpak reads files that have
//! to be root's at every install, and in a person's unit with mounts no file
//! is (rules.rs). One process for one job, and one at a time: the sockets let
//! no second one in. Both ends are this program.

use crate::apps::{has_more, languages, Apps};
use crate::failure::{is_offline, of_network, reason};
use crate::flatpak::{self, Act, Error, Half, Installation, Installed, KeyFile, Kind, Offered, Operation, Piece, Transaction, Watcher};
use crate::framework::{self, TooOld};
use crate::landlock::{shut_in, Access};
use crate::data::{self, Has};
use crate::lock;
use crate::open;
use crate::permissions;
use crate::records;
use crate::rules;
use crate::settings;
use crate::sources::Source;
use crate::wire::{Ask, Reason};
use crate::worker::{next, words, Limits};
use rouge_peer::{read_message, write_message};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::io::{ErrorKind, Write};
use std::net::Shutdown;
use std::os::fd::AsRawFd;
use std::os::unix::fs::OpenOptionsExt;
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::RecvTimeoutError;
use std::time::{Duration, Instant};

const TIME: Duration = Duration::from_secs(5);
/// A plan names each part, and an update may have some hundred.
const TASK_MAX: usize = 1 << 20;
/// How long the one before may take to be gone.
const TURN: Duration = Duration::from_secs(60);

/// A piece as the first half got it, for the second.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Part {
    pub source: String,
    pub piece: String,
    pub commit: String,
    /// The parts of it that came, for a translation; else all of it.
    pub paths: Vec<String>,
    /// It was in place with another build, or with less of it.
    pub is_update: bool,
    /// Without it the whole job has failed.
    pub is_vital: bool,
}

#[derive(Debug, Serialize, Deserialize)]
pub enum Task {
    Pull(Ask),
    Place(Vec<Part>),
    Remove { id: String, installations: BTreeSet<String> },
    /// What a removal that was cut may have left of its app.
    Leftovers { id: String },
    /// Brings the apps' records up to what is installed, and finishes the
    /// removals that were cut.
    Records,
    /// Which of these apps have data (data.rs).
    Data { ids: BTreeSet<String> },
    /// `keeps_pulls`: a second half is still to come.
    Clean { keeps_pulls: bool },
}

/// What a half says, a line each. The last one is its answer.
#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Word {
    /// It is there: one before it would have been closed at once.
    Begun,
    /// The bytes that are to be fetched, said once, before any of them.
    Needs(u64),
    /// Something came: this far, in percent.
    Came(u32),
    /// Another source than the app's own is asked for the runtime it needs, or
    /// none is any more.
    Asks(Option<String>),
    Pulled(Vec<Part>),
    /// `changed`: something in place is another build now. `restart`: an app
    /// of it is open with the one from before.
    Placed { changed: bool, restart: bool },
    /// `is_gone`: no installation has the app any more, the image's neither.
    Removed { is_gone: bool },
    Cleaned,
    /// `is_removed`: a removal that was cut is made now.
    Recorded { is_removed: bool },
    Data(BTreeMap<String, Has>),
    Failed(Reason, Option<TooOld>),
}

pub type Failure = (Reason, Option<TooOld>);

fn only(reason: Reason) -> Failure {
    (reason, None)
}

/// What the library's failure means for a job.
fn of_job(what: &str, e: &Error) -> Failure {
    let reason = match (e.domain.as_str(), e.code) {
        ("flatpak-error-quark", 0) => Reason::AlreadyInstalled,
        ("flatpak-error-quark", 1) => Reason::NotInstalled,
        ("flatpak-error-quark", 8) => Reason::NoRuntime,
        _ => reason(e, is_offline),
    };
    rouge_peer::log!("rouge-apps: {what}: {reason:?}: {}", crate::apps::plain(e));
    only(reason)
}

/// The first half's view of the plan, and what became of it.
struct Pulling<'a> {
    apps: &'a Apps,
    account: Vec<Installed>,
    image: Vec<Installed>,
    /// The app and the build that were asked for.
    wanted: Option<(&'a str, &'a str)>,
    say: &'a dyn Fn(&Word),
    /// With the size of each.
    parts: Vec<(Part, u64)>,
    /// Why it was stopped, or the first thing that failed.
    failure: Option<Failure>,
    is_stopped: bool,
}

impl Pulling<'_> {
    fn stop(&mut self, failure: Failure) -> bool {
        self.failure = Some(failure);
        self.is_stopped = true;
        false
    }

    /// The framework of an app that has one, and whether the two fit. The
    /// framework is the one that will be there: the plan's, else the one that
    /// is installed. Gives what must not fail beside the app: every extension
    /// that an app of the framework declares, the framework itself and, say,
    /// the web engine, without which the app comes half.
    fn check_framework(&self, plan: &[Operation]) -> Result<HashSet<String>, TooOld> {
        let arch = flatpak::arch();
        let of_plan = |p: &Piece| plan.iter().find(|o| o.piece == *p).map(|o| o.metadata.as_ref().and_then(framework::serves));
        let installed = |p: &Piece| self.account.iter().chain(&self.image).find(|i| i.piece == *p).and_then(|i| i.metadata().ok()).and_then(|m| framework::serves(&KeyFile::read(&m).ok()?));
        let mut vital = HashSet::new();
        for (needs, extensions) in plan.iter().filter_map(|o| framework::of_app(o.metadata.as_ref()?, &arch)) {
            vital.extend(extensions.iter().map(Piece::to_string));
            let found = extensions.iter().find_map(|p| of_plan(p).unwrap_or_else(|| installed(p)).map(|serves| (p, serves)));
            match found {
                Some((_, serves)) => {
                    framework::fits(&needs, &serves)?;
                }
                // Until the framework in our source says what it serves
                // (T1183), an app that needs it cannot be held to it.
                None => rouge_peer::log!("rouge-apps: no framework says that it serves {needs}: not checked"),
            }
        }
        // The apps that are here and stay as they are.
        for i in self.account.iter().filter(|i| i.piece.kind == Kind::App && !plan.iter().any(|o| o.piece == i.piece)) {
            let Some((needs, extensions)) = i.metadata().ok().and_then(|m| framework::of_app(&KeyFile::read(&m).ok()?, &arch)) else { continue };
            for piece in &extensions {
                let Some(serves) = of_plan(piece) else { continue };
                vital.insert(piece.to_string());
                if let Some(serves) = serves {
                    framework::fits(&needs, &serves).inspect_err(|_| rouge_peer::log!("rouge-apps: {} needs {needs} of {piece}, and would get {serves}", i.piece))?;
                }
            }
        }
        Ok(vital)
    }
}

impl Watcher for Pulling<'_> {
    fn choose(&mut self, sources: &[String]) -> Option<usize> {
        let preferred = crate::sources::of_image(&self.apps.folders);
        preferred.iter().filter_map(|p| sources.iter().position(|s| *s == p.name)).find(|&at| self.apps.source(&sources[at]).is_ok())
    }

    fn is_ready(&mut self, plan: &[Operation]) -> bool {
        for o in plan {
            if o.act == Act::Remove || o.piece.id.is_empty() || o.commit.is_empty() {
                rouge_peer::log!("rouge-apps: a step of the plan cannot be read: {}", o.piece);
                return self.stop(only(Reason::Failed));
            }
            // Of the account's sources Flatpak takes any; only the image's
            // are used.
            // And nothing comes under an id that is kept for the system's own.
            if let Err(reason) = self.apps.source(&o.source).and_then(|(source, _)| self.apps.may_come(&o.piece.id, &source)) {
                rouge_peer::log!("rouge-apps: {} would come from {}: {reason:?}", o.piece, o.source.escape_debug());
                return self.stop(only(reason));
            }
            if self.wanted.is_some_and(|(id, commit)| o.piece.kind == Kind::App && o.piece.id == id && o.commit != commit) {
                return self.stop(only(Reason::Changed));
            }
            // Flatpak copies what an app says of itself into the note of each
            // start, which is read all the while the app is open (open.rs).
            if o.piece.kind == Kind::App && o.metadata.as_ref().is_some_and(|m| m.size() > permissions::METADATA_MAX) {
                rouge_peer::log!("rouge-apps: {} is not installed or updated: it says more than 64 KiB about itself and what it asks for", o.piece);
                return self.stop(only(Reason::Failed));
            }
        }
        let vital = match self.check_framework(plan) {
            Ok(vital) => vital,
            Err(too_old) => return self.stop((Reason::NoFramework, Some(too_old))),
        };
        let runtimes: HashSet<String> =
            plan.iter().filter(|o| o.piece.kind == Kind::App).filter_map(|o| Some(format!("runtime/{}", o.metadata.as_ref()?.value("Application", "runtime").ok()?))).collect();
        self.parts = plan
            .iter()
            .map(|o| {
                let piece = o.piece.to_string();
                let is_vital = o.piece.kind == Kind::App || runtimes.contains(&piece) || vital.contains(&piece);
                (Part { source: o.source.clone(), commit: o.commit.clone(), paths: o.paths.clone(), is_update: o.act == Act::Update, piece, is_vital }, o.download)
            })
            .collect();
        (self.say)(&Word::Needs(self.parts.iter().fold(0, |all, (_, size)| all.saturating_add(*size))));
        true
    }

    fn came(&mut self, piece: &str, percent: u32) {
        let size = |parts: &[(Part, u64)]| parts.iter().map(|(_, size)| u128::from(*size)).sum::<u128>();
        let at = self.parts.iter().position(|(p, _)| p.piece == piece).unwrap_or(0);
        let here = self.parts.get(at).map_or(0, |(_, size)| u128::from(*size) * u128::from(percent) / 100);
        let all = size(&self.parts).max(1);
        (self.say)(&Word::Came(((size(&self.parts[..at]) + here) * 100 / all).min(100) as u32));
    }

    fn failed(&mut self, piece: &str, error: &Error) -> bool {
        let failure = of_job(piece, error);
        let is_vital = self.parts.iter().any(|(p, _)| p.piece == piece && p.is_vital);
        self.failure.get_or_insert(failure);
        if is_vital {
            self.failure = Some(failure);
            self.is_stopped = true;
        }
        self.parts.retain(|(p, _)| p.piece != piece);
        !is_vital
    }
}

/// The runtime that an app needs when it is not here, and its source: the first
/// in the image's order that has it, whatever the app's own is. Flatpak would
/// look for it itself, and ask every source of the account: one that is silent
/// would hold up what has nothing to do with it, or end it (T1309).
fn runtime_to_fetch(apps: &Apps, installation: &Installation, app: &Offered, source: &Source, offered: &[Offered], is_here: &dyn Fn(&Piece) -> bool, say: &dyn Fn(&Word)) -> Result<Option<(String, String)>, Failure> {
    let runtime = KeyFile::read(&app.metadata()).ok().and_then(|m| m.value("Application", "runtime").ok()).and_then(|r| Piece::runtime(&r));
    // One that cannot be read is Flatpak's to refuse.
    let Some(runtime) = runtime.filter(|r| !is_here(r)) else { return Ok(None) };
    let has_it = |all: &[Offered]| all.iter().any(|o| o.piece == runtime);
    let is_asked = std::cell::Cell::new(false);
    let on_ask = |other: &str| {
        is_asked.set(true);
        say(&Word::Asks(Some(other.into())));
    };
    let found = apps.find_runtime(installation, (&source.name, offered), &runtime, &on_ask, &mut |_, all| Ok(has_it(all)));
    // No word when the app's own source had it and no other was asked.
    if is_asked.get() || !matches!(&found, Ok(Some(from)) if *from == source.name) {
        say(&Word::Asks(None));
    }
    match found {
        Ok(Some(other)) => Ok(Some((other, runtime.to_string()))),
        Ok(None) => {
            rouge_peer::log!("rouge-apps: {} needs {runtime}, which no source has", app.piece);
            Err(only(Reason::NoRuntime))
        }
        Err(e) => Err(of_job(&runtime.to_string(), &e)),
    }
}

/// The first half: what it got, whole and checked. Nothing at all when there
/// is nothing newer. `say` gets a word for each step on the way.
pub fn pull(apps: &Apps, ask: &Ask, say: &dyn Fn(&Word)) -> Result<Vec<Part>, Failure> {
    let installation = apps.open().map_err(only)?;
    let account = apps.in_account().map_err(only)?;
    let image = if apps.has_image() { Some(Installation::at(&apps.image).map_err(|e| of_job("the image's apps", &e))?) } else { None };
    let of_image = image.as_ref().map(|i| i.installed()).transpose().map_err(|e| of_job("the image's apps", &e))?;
    let transaction = Transaction::new(&installation, Half::Pull, image.as_ref()).map_err(|e| of_job("a transaction", &e))?;
    let is_here = |p: &Piece| account.iter().chain(of_image.iter().flatten()).any(|i| i.piece == *p);
    // Before the app: what is fetched already is not looked for.
    let add_runtime = |app: &Offered, source: &Source, offered: &[Offered]| match runtime_to_fetch(apps, &installation, app, source, offered, &is_here, say)? {
        Some((from, runtime)) => {
            let add = |from: &str, what: &str| match transaction.install(from, what, &[]) {
                // Somebody else installed it in the meantime, from there or not.
                Err(e) if e.domain == "flatpak-error-quark" && matches!(e.code, 0 | 3) => Ok(()),
                result => result.map_err(|e| of_job(what, &e)),
            };
            add(&from, &runtime)?;
            // What comes with the runtime and the app declares too, as Blender
            // the graphics part: Flatpak would take it from the app's source.
            // Named before the app it comes with the runtime, as for the
            // `flatpak` command.
            if let Some(runtime) = Piece::read(&runtime).filter(|_| from != source.name) {
                let of = |from: &str, piece: &Piece| installation.related(from, piece).map_err(|e| of_job(&piece.to_string(), &e));
                let apps_own = of(&source.name, &app.piece)?;
                for part in of(&from, &runtime)? {
                    let is_both = apps_own.iter().any(|a| a.is_wanted && a.piece == part.piece);
                    if part.is_wanted && !part.is_partial && is_both && !is_here(&part.piece) {
                        add(&from, &part.piece.to_string())?;
                    }
                }
            }
            Ok(())
        }
        None => Ok(()),
    };
    // What went in the meantime needs no update, and stops no other.
    let of_part = |piece: &Piece, result: Result<(), Error>| {
        if let Err(e) = result {
            of_job(&piece.to_string(), &e);
        }
    };
    let mut wanted = None;
    match ask {
        Ask::Install { id, source, commit } => {
            let (from, remote) = apps.source(source).map_err(only)?;
            let offered = installation.offered(source, true).map_err(|e| of_job(source, &e))?;
            let app = crate::apps::pick(&offered, id, remote.default_branch.as_deref()).ok_or(only(Reason::UnknownApp))?;
            if app.commit != *commit {
                return Err(only(Reason::Changed));
            }
            wanted = Some((id.as_str(), commit.as_str()));
            add_runtime(app, &from, &offered)?;
            transaction.install(source, &app.piece.to_string(), &[]).map_err(|e| of_job(id, &e))?;
        }
        Ask::Update { id, installations } => {
            let branches = apps.branches(&account, id);
            if branches.is_empty() {
                return Err(only(Reason::NotInstalled));
            }
            if installations.as_ref().is_some_and(|read| *read != apps.installations(&branches)) {
                return Err(only(Reason::Changed));
            }
            let languages = languages(&installation);
            for app in branches {
                let (from, _) = apps.source(&app.source).map_err(only)?;
                let offered = installation.offered(&app.source, true).map_err(|e| of_job(&app.source, &e))?;
                // The newest build may need another one than this.
                if let Some(new) = offered.iter().find(|o| o.piece == app.piece) {
                    add_runtime(new, &from, &offered)?;
                }
                transaction.update(&app.piece.to_string(), None).map_err(|e| of_job(id, &e))?;
                // Flatpak goes from the app to its translation only as long as
                // the app declares one, and an older one can still be here.
                let is_offered = |i: &Installed| offered.iter().find(|o| o.piece == i.piece).map(|o| &o.commit);
                if let Some(its) = account.iter().find(|i| i.translates(app) && has_more(i, is_offered(i), languages.as_deref()) == Ok(true)) {
                    of_part(&its.piece, transaction.update(&its.piece.to_string(), None));
                }
            }
        }
        Ask::Shared => {
            for i in apps.newer(&installation, &account).shared {
                of_part(&i.piece, transaction.update(&i.piece.to_string(), None));
            }
        }
        Ask::All | Ask::Remove { .. } => return Err(only(Reason::Failed)),
    }
    let mut watcher = Pulling { apps, account, image: of_image.unwrap_or_default(), wanted, say, parts: Vec::new(), failure: None, is_stopped: false };
    let result = transaction.run(&mut watcher);
    match (result, watcher.failure) {
        (_, Some(failure)) if watcher.is_stopped || watcher.parts.is_empty() => Err(failure),
        (Err(e), _) => Err(of_job("the first half", &e)),
        (Ok(()), _) => Ok(watcher.parts.into_iter().map(|(part, _)| part).collect()),
    }
}

/// Whether what a first half got is what it was asked for. That process has
/// read everything a source sends, and is believed no further than this.
pub fn is_of(ask: &Ask, parts: &[Part], sources: &[Source]) -> bool {
    let mut apps = Vec::new();
    for part in parts {
        let Some(piece) = Piece::read(&part.piece) else { return false };
        if !sources.iter().any(|s| s.name == part.source) {
            return false;
        }
        if piece.kind == Kind::App {
            apps.push((piece.id, part));
        }
    }
    match ask {
        Ask::Install { id, source, commit } => matches!(&apps[..], [(its, part)] if its == id && part.commit == *commit && part.source == *source),
        // A branch that is not installed is none of its update.
        Ask::Update { id, .. } => apps.iter().all(|(its, part)| its == id && part.is_update),
        Ask::Shared => apps.is_empty(),
        Ask::All | Ask::Remove { .. } => false,
    }
}

/// The second half's view of the plan.
struct Placing<'a> {
    parts: HashMap<&'a str, &'a Part>,
    failure: Option<Failure>,
    is_stopped: bool,
    failed: usize,
}

impl Watcher for Placing<'_> {
    fn is_ready(&mut self, plan: &[Operation]) -> bool {
        let is_known = |o: &Operation| match o.act {
            // Flatpak takes some of what nothing needs any more by itself.
            Act::Remove => o.piece.kind == Kind::Runtime,
            _ => self.parts.get(o.piece.to_string().as_str()).is_some_and(|p| p.commit == o.commit && p.source == o.source),
        };
        if let Some(other) = plan.iter().find(|o| !is_known(o)) {
            rouge_peer::log!("rouge-apps: {} at {} from {} is not what the first half got", other.piece, other.commit, other.source.escape_debug());
            self.failure = Some(only(Reason::Changed));
            self.is_stopped = true;
        }
        !self.is_stopped
    }

    fn failed(&mut self, piece: &str, error: &Error) -> bool {
        let failure = of_job(piece, error);
        self.failure.get_or_insert(failure);
        let Some(part) = self.parts.get(piece) else { return true };
        self.failed += 1;
        if part.is_vital {
            self.failure = Some(failure);
            self.is_stopped = true;
        }
        !part.is_vital
    }
}

/// The second half of an install or an update. `home`: the person's folder.
/// The apps' records are written before the job is said to be done, also
/// after one that put only a part of it in place.
pub fn place(apps: &Apps, home: &Path, parts: &[Part]) -> Result<Word, Failure> {
    let word = put_in_place(apps, home, parts);
    if let Ok(account) = apps.in_account() {
        records::sync(apps, home, &account);
    }
    word
}

fn put_in_place(apps: &Apps, home: &Path, parts: &[Part]) -> Result<Word, Failure> {
    let installation = apps.open().map_err(only)?;
    let account = apps.in_account().map_err(only)?;
    let image = if apps.has_image() { Some(Installation::at(&apps.image).map_err(|e| of_job("the image's apps", &e))?) } else { None };
    let transaction = Transaction::new(&installation, Half::Place, image.as_ref()).map_err(|e| of_job("a transaction", &e))?;
    let mut added = 0;
    for part in parts {
        let there = account.iter().find(|i| i.piece.to_string() == part.piece);
        if there.is_some_and(|i| i.commit == part.commit && i.has(&part.paths)) {
            // In place already: a second half that was cut went as far. A
            // language more is the same build, with more of it.
            continue;
        }
        let result = match there {
            Some(_) => transaction.update(&part.piece, Some(&part.paths)),
            None if part.is_update && part.piece.starts_with("app/") => {
                rouge_peer::log!("rouge-apps: {} went before its update was put in place", part.piece);
                return Err(only(Reason::Changed));
            }
            None => transaction.install(&part.source, &part.piece, &part.paths),
        };
        result.map_err(|e| of_job(&part.piece, &e))?;
        added += 1;
    }
    // An app of which the account had no branch before: its first install.
    let is_first = |p: &&Part| !p.is_update && account.iter().all(|i| Piece::read(&p.piece).is_none_or(|new| i.piece.id != new.id) || i.piece.to_string() == p.piece);
    let firsts: Vec<String> = parts.iter().filter(is_first).filter_map(|p| Piece::read(&p.piece)).filter(|p| p.kind == Kind::App).map(|p| p.id).collect();
    let of_parts = |all: &[Installed]| -> Vec<_> { parts.iter().map(|p| all.iter().find(|i| i.piece.to_string() == p.piece).map(|i| (i.commit.clone(), i.paths.clone()))).collect() };
    let (before, mut now) = (of_parts(&account), None);
    if added > 0 {
        let mut watcher = Placing { parts: parts.iter().map(|p| (p.piece.as_str(), p)).collect(), failure: None, is_stopped: false, failed: 0 };
        let result = transaction.run(&mut watcher);
        match (result, watcher.failure) {
            (_, Some(failure)) if watcher.is_stopped || watcher.failed == added => return Err(failure),
            (Err(e), _) => return Err(of_job("the second half", &e)),
            (Ok(()), _) => {}
        }
        // It ends well too when it finds nothing to do, because what the first
        // half got is gone.
        let after = now.insert(of_parts(&apps.in_account().map_err(only)?));
        if let Some((part, _)) = parts.iter().zip(after).find(|(p, there)| p.is_vital && there.as_ref().is_none_or(|(commit, _)| *commit != p.commit)) {
            rouge_peer::log!("rouge-apps: {} is not in place after the second half", part.piece);
            return Err(only(Reason::Failed));
        }
    }
    for id in firsts {
        settings::write(&apps.settings, &apps.cards, home, &id);
    }
    let new: Vec<(Piece, &str)> = parts.iter().filter_map(|p| Some((Piece::read(&p.piece)?, p.commit.as_str()))).collect();
    let is_old = |r: &open::Running| {
        new.iter().any(|(p, commit)| match p.kind {
            Kind::App => p.id == r.id && p.branch == r.branch && r.commit != *commit,
            Kind::Runtime => r.took.iter().any(|t| p.id == t.id && p.branch == t.branch && t.commit != *commit),
        })
    };
    let restart = open::now().is_ok_and(|all| all.iter().any(is_old));
    Ok(Word::Placed { changed: now.is_some_and(|now| now != before), restart })
}

struct Removing(Option<Failure>);

impl Watcher for Removing {
    fn is_ready(&mut self, plan: &[Operation]) -> bool {
        plan.iter().all(|o| o.act == Act::Remove)
    }
    fn failed(&mut self, piece: &str, error: &Error) -> bool {
        self.0 = Some(of_job(piece, error));
        false
    }
}

/// Removes an app, every branch of it, and what no other app needs. `home`:
/// the person's folder.
pub fn remove(apps: &Apps, home: &Path, id: &str, installations: &BTreeSet<String>) -> Result<Word, Failure> {
    let installation = apps.open().map_err(only)?;
    let account = apps.in_account().map_err(only)?;
    let branches = apps.branches(&account, id);
    if branches.is_empty() {
        return Err(only(Reason::NotInstalled));
    }
    if apps.installations(&branches) != *installations {
        return Err(only(Reason::Changed));
    }
    take_away(apps, home, id, &installation, &account)
}

/// The removal itself, once it is clear which app goes.
fn take_away(apps: &Apps, home: &Path, id: &str, installation: &Installation, account: &[Installed]) -> Result<Word, Failure> {
    let branches = apps.branches(account, id);
    let exported = |i: &&Installed| std::fs::read_dir(apps.folder(&i.piece).join("active/export/share/applications")).into_iter().flatten().flatten().filter_map(|f| f.file_name().into_string().ok()).collect::<Vec<_>>();
    let entries: Vec<String> = branches.iter().flat_map(exported).collect();
    // Before the program goes: a power cut from here on is a removal that is
    // finished at the next start.
    let before = records::removing(apps, home, id, account);
    let transaction = Transaction::new(installation, Half::Place, None).map_err(|e| of_job("a transaction", &e))?;
    let run = || {
        for app in &branches {
            transaction.remove(&app.piece.to_string()).map_err(|e| of_job(id, &e))?;
        }
        let mut watcher = Removing(None);
        let result = transaction.run(&mut watcher);
        match (result, watcher.0) {
            (Err(e), failure) => Err(failure.unwrap_or_else(|| of_job(id, &e))),
            (Ok(()), _) => Ok(()),
        }
    };
    if let Err(failure) = run() {
        if let Some(before) = &before {
            records::put_back(home, before);
        }
        return Err(failure);
    }
    // The app is gone. What follows are leftovers: one that stays is said in
    // the journal, and does not make it a removal that failed.
    remove_unused(installation);
    let is_gone = |entry: &String| ![&apps.account, &apps.image].iter().any(|i| i.join("exports/share/applications").join(entry).exists());
    let gone: Vec<String> = entries.into_iter().filter(is_gone).collect();
    let folder = home.join("config/xdg");
    stays(&folder.join(DEFAULTS), forget_defaults(&folder, &gone));
    let word = leftovers(apps, home, id);
    records::sync(apps, home, &apps.in_account().map_err(only)?);
    word
}

/// What the service has done at each of its starts, before any job: the
/// removals that were cut are made, and the records say what is installed.
pub fn record(apps: &Apps, home: &Path) -> Result<Word, Failure> {
    let installation = apps.open().map_err(only)?;
    let mut is_removed = false;
    for id in records::cut_removals(apps, home, &apps.in_account().map_err(only)?) {
        match take_away(apps, home, &id, &installation, &apps.in_account().map_err(only)?) {
            Ok(_) => is_removed = true,
            Err(e) => rouge_peer::log!("rouge-apps: the removal of {id} that was cut is not finished: {e:?}"),
        }
    }
    records::sync(apps, home, &apps.in_account().map_err(only)?);
    Ok(Word::Recorded { is_removed })
}

fn stays(what: &Path, result: std::io::Result<()>) {
    match result {
        Err(e) if e.kind() != ErrorKind::NotFound => rouge_peer::log!("rouge-apps: {} stays: {e}", what.display()),
        _ => {}
    }
}

/// Takes away what was an app's alone, when no installation has it any more:
/// the image's copy uses the same, and one that cannot be read may be there.
pub fn leftovers(apps: &Apps, home: &Path, id: &str) -> Result<Word, Failure> {
    let has = |all: Vec<Installed>| all.iter().any(|i| i.piece.kind == Kind::App && i.piece.id == id);
    if has(apps.in_account().map_err(only)?) || apps.in_image().map_or(true, has) {
        return Ok(Word::Removed { is_gone: false });
    }
    let file = apps.account.join("overrides").join(id);
    stays(&file, std::fs::remove_file(&file));
    // An app that is open goes on until it is closed, and uses them. They stay
    // too when it cannot be told what is open.
    if open::now().is_ok_and(|all| !all.iter().any(|r| r.id == id)) {
        for folder in ["cache", "tmp"].map(|f| home.join("apps").join(id).join(f)) {
            stays(&folder, std::fs::remove_dir_all(&folder));
        }
    }
    Ok(Word::Removed { is_gone: true })
}

/// Removes the runtimes and extensions that no app needs any more. Of them
/// Flatpak takes by itself only those that are out of support.
fn remove_unused(installation: &Installation) {
    let remove = || {
        let unused = installation.unused()?;
        if unused.is_empty() {
            return Ok(());
        }
        let transaction = Transaction::new(installation, Half::Place, None)?;
        unused.iter().try_for_each(|piece| transaction.remove(&piece.to_string()))?;
        transaction.run(&mut Removing(None))
    };
    if let Err(e) = remove() {
        of_job("what no app needs any more", &e);
    }
}

/// The person's own choice of which app opens what.
const DEFAULTS: &str = "mimeapps.list";
const DEFAULTS_MAX: usize = 1 << 20;

/// Takes the entries of an app that is gone out of the person's choices.
fn forget_defaults(folder: &Path, gone: &[String]) -> std::io::Result<()> {
    if gone.is_empty() {
        return Ok(());
    }
    let Some(old) = rouge_peer::state::load(folder, DEFAULTS, DEFAULTS_MAX)? else { return Ok(()) };
    let Ok(old) = String::from_utf8(old) else { return Ok(()) };
    let line = |line: &str| -> Option<String> {
        let Some((key, value)) = line.split_once('=').filter(|_| !line.starts_with(['#', '['])) else { return Some(line.into()) };
        let all: Vec<&str> = value.split(';').map(str::trim).filter(|e| !e.is_empty()).collect();
        let kept: Vec<&str> = all.iter().copied().filter(|e| !gone.iter().any(|g| g == e)).collect();
        match kept.len() {
            n if n == all.len() => Some(line.into()),
            0 => None,
            _ => Some(format!("{key}={};", kept.join(";"))),
        }
    };
    let new: String = old.lines().filter_map(line).map(|l| l + "\n").collect();
    if new == old {
        return Ok(());
    }
    rouge_peer::state::save(folder, DEFAULTS, new.as_bytes(), DEFAULTS_MAX).map_err(|e| std::io::Error::other(e.to_string()))
}

/// Takes away what a cut or a job that did not end well left, a build that came
/// whole too, and what no app needs any more. Flatpak's own locks are taken,
/// so that nothing goes that a `flatpak` in a terminal is at work on; when one
/// of them cannot be had, that is a failure, for another time. What one has
/// ended goes: a build that `flatpak update --no-deploy` only downloaded.
pub fn clean(apps: &Apps, keeps_pulls: bool) -> Result<(), Failure> {
    let starts = |folder: &Path, start: &str| -> Vec<PathBuf> {
        std::fs::read_dir(folder).into_iter().flatten().flatten().filter(|f| f.file_name().to_string_lossy().starts_with(start)).map(|f| f.path()).collect()
    };
    let away = |path: PathBuf| {
        let gone = if path.is_dir() { std::fs::remove_dir_all(&path) } else { std::fs::remove_file(&path) };
        if let Err(e) = gone {
            rouge_peer::log!("rouge-apps: {} stays: {e}", path.display());
        }
    };
    // In this order, as Flatpak takes them. Its removal waits for the first
    // without an end: neither is held then.
    let alone = |file: &str| {
        lock::take(&apps.account.join(file), true, TIME).map_err(|e| {
            rouge_peer::log!("rouge-apps: not cleaned now, {file} is held: {e}");
            only(Reason::Failed)
        })
    };
    let installation = apps.open().map_err(only)?;
    if !keeps_pulls {
        drop((alone("lock")?, alone("repo-lock")?));
        remove_unused(&installation);
    }
    let _lock = alone("lock")?;
    // Builds that were being put in place: a hidden folder beside the others.
    let below = |folders: Vec<PathBuf>| folders.iter().flat_map(|f| starts(f, "")).collect::<Vec<_>>();
    let branches = below(below(below(vec![apps.account.join("app"), apps.account.join("runtime")])));
    branches.iter().flat_map(|b| starts(b, ".")).filter(|p| is_half_a_build(p)).for_each(away);
    if keeps_pulls {
        return Ok(());
    }
    // Half of a download, and a whole one that nobody put in place.
    let repo = apps.account.join("repo");
    {
        let _repo_lock = alone("repo-lock")?;
        starts(&repo.join("tmp"), "staging-").into_iter().for_each(away);
        installation.let_go(&repo).and_then(|()| installation.let_go_of_the_rest()).map_err(|e| of_job("what nobody put in place", &e))?;
    }
    keeping_the_lists(&repo.join("tmp/cache"), || installation.prune()).map_err(|e| of_job("cleaning", &e))
}

/// Does the cleaning, and puts back what each source said it has, as it was
/// last asked. Flatpak keeps that in a folder of ostree's, which takes away
/// every file there that has not the name of a source: `List` would not know
/// of any update until the next time.
pub fn keeping_the_lists<T>(cache: &Path, clean: impl FnOnce() -> T) -> T {
    let (lists, aside) = (cache.join("summaries"), cache.join("summaries.kept"));
    let names = |folder: &Path| std::fs::read_dir(folder).into_iter().flatten().flatten().map(|f| f.file_name()).collect::<Vec<_>>();
    let _ = std::fs::remove_dir_all(&aside);
    let _ = std::fs::create_dir(&aside);
    names(&lists).iter().for_each(|n| drop(std::fs::hard_link(lists.join(n), aside.join(n))));
    let cleaned = clean();
    // One that came in the meantime is newer: a link replaces nothing.
    names(&aside).iter().for_each(|n| drop(std::fs::hard_link(aside.join(n), lists.join(n))));
    let _ = std::fs::remove_dir_all(&aside);
    cleaned
}

/// `.<commit>-XXXXXX`, as Flatpak names it.
fn is_half_a_build(path: &Path) -> bool {
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    name.strip_prefix('.').and_then(|n| n.split_once('-')).is_some_and(|(commit, rest)| commit.len() == 64 && commit.bytes().all(|b| b.is_ascii_hexdigit()) && !rest.is_empty())
}

/// Closes everything to the first half but what it needs. The lock is held for
/// as long as what this gives lives: Flatpak takes the file away when nobody
/// holds it, and a rule is for the file it was made with.
fn shut_in_to_pull(account: &Path, own: &Path) -> std::io::Result<std::fs::File> {
    let (repo, held) = (account.join("repo"), account.join("repo-lock"));
    let lock = lock::take(&held, false, TURN)?;
    let path = Path::new;
    // Where a download goes, and not all of `repo`: `config` and the sources'
    // keys are there too, and with them the check of signatures.
    let [objects, refs, tmp, state] = ["objects", "refs", "tmp", "state"].map(|f| repo.join(f));
    // ostree makes this one at the first download, which would be too late.
    let its_lock = repo.join(".lock");
    std::fs::File::options().append(true).create(true).mode(0o600).open(&its_lock)?;
    shut_in(
        &[
            (account, Access::Look),
            (&objects, Access::Write),
            (&refs, Access::Write),
            (&tmp, Access::Write),
            (&state, Access::Write),
            (&its_lock, Access::File),
            (&held, Access::File),
            (own, Access::Write),
            // gpg among it.
            (path("/usr"), Access::Start),
            (path("/etc"), Access::Look),
            (path("/run/systemd/resolve"), Access::Look),
            (path("/run/NetworkManager"), Access::Look),
            (path("/proc"), Access::Look),
            (path("/dev/null"), Access::File),
            (path("/dev/urandom"), Access::File),
        ],
        true,
    )?;
    Ok(lock)
}

/// The other end of either half: one task, on the standard input.
pub fn work(uid: u32, apps: &Apps, home: &Path, half: Half) -> Result<(), String> {
    let mut s = rules::caller(uid)?;
    let _held = match half {
        Half::Pull => {
            let own = std::env::var_os("RUNTIME_DIRECTORY").map(PathBuf::from).ok_or("it has no folder of its own")?;
            let held = shut_in_to_pull(&apps.account, &own).map_err(|e| format!("the person's files cannot be closed: {e}"))?;
            let caller = s.try_clone().map_err(|e| e.to_string())?;
            std::thread::spawn(move || end_with(&caller));
            Some(held)
        }
        Half::Place => None,
    };
    answer(&mut s, apps, home, half)?;
    if half == Half::Pull {
        // SAFETY: ends the process here: the clean-up at exit must not run under a source's thread that find_runtime left in the library.
        unsafe { libc::_exit(0) }
    }
    Ok(())
}

/// The last word is on its way: from here on nothing is cut.
static IS_ANSWERED: AtomicBool = AtomicBool::new(false);

/// Ends this process when the service has closed its sending side: so it stops
/// a first half. The library cannot be stopped from inside while a source is
/// silent, and a cut is safe. After the last word the service closes too, and
/// that is a good end.
fn end_with(caller: &UnixStream) {
    let mut p = libc::pollfd { fd: caller.as_raw_fd(), events: libc::POLLRDHUP, revents: 0 };
    // SAFETY: one pollfd, for a descriptor that is open; it waits without an
    // end. The second call ends the process, and nothing after it runs.
    unsafe {
        while libc::poll(&mut p, 1, -1) < 0 && std::io::Error::last_os_error().kind() == ErrorKind::Interrupted {}
        libc::_exit(if IS_ANSWERED.load(Ordering::SeqCst) { 0 } else { 1 })
    }
}

/// Does one task, and says how far it is and how it ended.
pub fn answer(s: &mut UnixStream, apps: &Apps, home: &Path, half: Half) -> Result<(), String> {
    // One that cannot be said has nobody to hear it: a second half goes on to
    // its end all the same.
    let out = s.try_clone().map_err(|e| e.to_string())?;
    let say = |word: &Word| {
        let mut line = serde_json::to_vec(word).unwrap_or_default();
        line.push(b'\n');
        let _ = (&out).write_all(&line);
    };
    say(&Word::Begun);
    let task = read_message(s, TASK_MAX, TIME).map_err(|e| format!("no task ({e:?})"))?;
    let task: Task = serde_json::from_slice(&task).map_err(|_| "not a task")?;
    let failed = |(reason, too_old): Failure| Word::Failed(reason, too_old);
    let last = match (half, task) {
        (Half::Pull, Task::Pull(ask)) => pull(apps, &ask, &say).map_or_else(failed, Word::Pulled),
        (Half::Place, Task::Place(parts)) => place(apps, home, &parts).unwrap_or_else(failed),
        (Half::Place, Task::Records) => record(apps, home).unwrap_or_else(failed),
        (Half::Place, Task::Data { ids }) => Word::Data(data::of_all(home, &ids)),
        (Half::Place, Task::Remove { id, installations }) => remove(apps, home, &id, &installations).unwrap_or_else(failed),
        (Half::Place, Task::Leftovers { id }) => leftovers(apps, home, &id).unwrap_or_else(failed),
        (Half::Place, Task::Clean { keeps_pulls }) => clean(apps, keeps_pulls).map_or_else(failed, |()| Word::Cleaned),
        _ => return Err("not a task of this half".into()),
    };
    IS_ANSWERED.store(true, Ordering::SeqCst);
    say(&last);
    Ok(())
}

/// Where the halves are asked.
pub struct Halves {
    pub pull: PathBuf,
    pub place: PathBuf,
    /// Of a first half.
    pub limits: Limits,
    /// Of a second one, which may be silent: a maker's script takes its time.
    /// A little more than its unit gives it.
    pub place_time: Duration,
}

impl Halves {
    /// Has a task done: its last word. `on_word` gets those before it, and
    /// `on_open` the connection, whose sending side is closed to stop a first
    /// half.
    pub fn ask(&self, task: &Task, on_word: &dyn Fn(&Word), on_open: &dyn Fn(UnixStream)) -> Word {
        self.run(task, on_word, on_open).unwrap_or_else(|e| {
            rouge_peer::log!("rouge-apps: a half of a job: {e}");
            Word::Failed(Reason::Failed, None)
        })
    }

    fn run(&self, task: &Task, on_word: &dyn Fn(&Word), on_open: &dyn Fn(UnixStream)) -> Result<Word, String> {
        let is_pull = matches!(task, Task::Pull(_));
        let socket = if is_pull { &self.pull } else { &self.place };
        let message = serde_json::to_vec(task).map_err(|e| e.to_string())?;
        let turn = Instant::now() + TURN;
        let (mut s, heard) = loop {
            let s = UnixStream::connect(socket).map_err(|e| format!("{}: {e}", socket.display()))?;
            let heard = words::<Word>(s.try_clone().map_err(|e| e.to_string())?);
            match heard.recv_timeout(TURN) {
                Ok(Ok(Word::Begun)) => break (s, heard),
                // Closed at once: the one before is on its way out.
                Err(RecvTimeoutError::Disconnected) if Instant::now() < turn => std::thread::sleep(Duration::from_millis(200)),
                other => return Err(format!("it did not begin: {other:?}")),
            }
        };
        write_message(&mut s, &message, TIME).map_err(|e| e.to_string())?;
        on_open(s.try_clone().map_err(|e| e.to_string())?);
        let Limits { silence, total } = if is_pull { self.limits } else { Limits { silence: self.place_time, total: self.place_time } };
        let end = Instant::now() + total;
        let last = loop {
            match next(&heard, silence, end) {
                Ok(Ok(word @ (Word::Needs(_) | Word::Came(_) | Word::Asks(_)))) => on_word(&word),
                Ok(Ok(last)) => break Ok(last),
                Ok(Err(e)) => break Err(format!("its word is not one: {e}")),
                Err(RecvTimeoutError::Disconnected) => break Err("it ended without an answer".into()),
                Err(RecvTimeoutError::Timeout) => {
                    rouge_peer::log!("rouge-apps: a half of a job: stopped, too slow");
                    break Ok(Word::Failed(if is_pull { of_network(is_offline) } else { Reason::Failed }, None));
                }
            }
        };
        // Its process is gone when it has closed its end: only then may what
        // it left be cleaned.
        let _ = s.shutdown(Shutdown::Write);
        let end = Instant::now() + TIME;
        while !matches!(next(&heard, TIME, end), Err(RecvTimeoutError::Disconnected)) && Instant::now() < end {}
        last
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_choice_of_an_app_that_is_gone_goes() {
        let dir = std::env::temp_dir().join(format!("rouge-apps-defaults-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let gone = ["a.b.C.desktop".to_string()];
        forget_defaults(&dir, &gone).unwrap();
        assert!(!dir.join(DEFAULTS).exists(), "none is made");
        let old = "# a.b.C.desktop=x\n[Default Applications]\ntext/plain=a.b.C.desktop\nimage/png=d.desktop;a.b.C.desktop;\n\n[Added Associations]\ntext/plain=a.b.C.Beta.desktop;\n";
        std::fs::write(dir.join(DEFAULTS), old).unwrap();
        forget_defaults(&dir, &gone).unwrap();
        let new = "# a.b.C.desktop=x\n[Default Applications]\nimage/png=d.desktop;\n\n[Added Associations]\ntext/plain=a.b.C.Beta.desktop;\n";
        assert_eq!(std::fs::read_to_string(dir.join(DEFAULTS)).unwrap(), new);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    // A repository as ostree leaves it when it is made: without its lock.
    #[test]
    fn the_first_half_cannot_change_what_is_checked() {
        use std::fs;
        let account = std::env::temp_dir().join(format!("rouge-apps-first-half-{}", std::process::id()));
        let (repo, own) = (account.join("repo"), account.join("own"));
        for folder in ["repo/objects", "repo/refs/remotes", "repo/tmp/cache", "repo/state", "own"] {
            fs::create_dir_all(account.join(folder)).unwrap();
        }
        for file in ["config", "shop.trustedkeys.gpg"] {
            fs::write(repo.join(file), "x").unwrap();
        }
        // The rules are the thread's: this one ends with the test.
        std::thread::scope(|s| {
            s.spawn(|| {
                let _held = match shut_in_to_pull(&account, &own) {
                    Err(e) if e.to_string().starts_with("Landlock's version") => return,
                    held => held.unwrap(),
                };
                for file in ["tmp/new", "refs/remotes/new", "state/new", ".lock"] {
                    fs::write(repo.join(file), "y").unwrap_or_else(|e| panic!("{file}: {e}"));
                }
                fs::rename(repo.join("tmp/new"), repo.join("objects/new")).unwrap();
                for file in ["config", "shop.trustedkeys.gpg"].map(|f| repo.join(f)) {
                    let replaced = fs::rename(repo.join("state/new"), &file);
                    for (what, result) in [("written", fs::write(&file, "y")), ("replaced", replaced), ("removed", fs::remove_file(&file))] {
                        assert_eq!(result.map_err(|e| e.kind()), Err(std::io::ErrorKind::PermissionDenied), "{what}: {}", file.display());
                    }
                    assert_eq!(fs::read_to_string(&file).unwrap(), "x");
                }
                assert!(fs::write(repo.join("other.trustedkeys.gpg"), "y").is_err());
            });
        });
        fs::remove_dir_all(&account).unwrap();
    }

    #[test]
    fn half_a_build_is_known_by_its_name() {
        let commit = "0f".repeat(32);
        assert!(is_half_a_build(Path::new(&format!("/x/.{commit}-AbC123"))));
        for other in [format!("/x/{commit}"), format!("/x/.{commit}"), format!("/x/.{commit}-"), "/x/.changed".into(), "/x/.a-b".into()] {
            assert!(!is_half_a_build(Path::new(&other)), "{other}");
        }
    }
}
