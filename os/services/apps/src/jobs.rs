//! The jobs: what changes an app, one after the other, and who is told of it.
//! A job goes on when its caller leaves. What is written down is enough to
//! say after a crash which jobs were cut, and to go on with a second half.

use crate::bus::{self, Errand};
use crate::halves::{Halves, Part, Task, Word};
use crate::wire::{Ask, By, Call, Job, JobKind, JobStep, Or, Reason, Setting, Updates, WatchAnswer};
use crate::worker::{Said, Worker};
use rouge_peer::state;
use serde::{Deserialize, Serialize};
use std::net::Shutdown;
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

/// How many jobs of callers may wait.
const WAITING_MAX: usize = 20;
/// The files in the state folder.
const JOBS: &str = "jobs";
const UPDATES: &str = "updates";
const ROUND: &str = "round";
const FILE_MAX: usize = 4 << 20;
/// Between two rounds of the service's own updates.
const DAY: Duration = Duration::from_secs(24 * 3600);
/// How often it looks whether a round is due, and how long after its start
/// the first time: that is at the sign-in, which has other things to do.
const LOOK: Duration = Duration::from_secs(600);
const FIRST_LOOK: Duration = Duration::from_secs(120);

/// How long an ended job stays in the list.
pub const KEPT: Duration = Duration::from_secs(600);

struct Entry {
    job: String,
    ask: Ask,
    source: Option<String>,
    by: By,
    step: JobStep,
    /// The `UpdateAll` that it is part of.
    parent: Option<String>,
    /// Somebody cancelled it, and it has not ended yet.
    is_cancelled: bool,
    ended: Option<Instant>,
}

impl Entry {
    fn is_active(&self) -> bool {
        self.ended.is_none()
    }

    fn row(&self) -> Job {
        let (kind, id) = match &self.ask {
            Ask::Install { id, .. } => (JobKind::Install, Ok(id.clone())),
            Ask::Update { id, .. } => (JobKind::Update, Ok(id.clone())),
            Ask::Shared => (JobKind::Update, Err("shared")),
            Ask::All => (JobKind::UpdateAll, Err("many")),
            Ask::Remove { id, .. } => (JobKind::Remove, Ok(id.clone())),
        };
        Job { job: self.job.clone(), kind, id, source: self.source.clone(), by: self.by, step: self.step }
    }
}

/// What is written down: the jobs that have not ended, what a first half got
/// for a second one that has not ended well, and whether something may lie
/// there that has to be cleaned up.
#[derive(Default, Serialize, Deserialize)]
struct Saved {
    jobs: Vec<SavedJob>,
    pulled: Option<Pulled>,
    is_unclean: bool,
}

#[derive(Clone, Serialize, Deserialize)]
struct Pulled {
    ask: Ask,
    parts: Vec<Part>,
    when: u64,
}

impl Pulled {
    /// Nobody asked for the second half in all that time: it is let go.
    fn is_old(&self) -> bool {
        now().saturating_sub(self.when) >= DAY.as_secs()
    }
}

#[derive(Serialize, Deserialize)]
struct SavedJob {
    job: String,
    ask: Ask,
    source: Option<String>,
    by: By,
}

struct Board {
    /// In the order they were made, the newest last.
    entries: Vec<Entry>,
    updates: Or<Updates>,
    pulled: Option<Pulled>,
    is_unclean: bool,
    /// The first half that runs, to be stopped.
    pull: Option<UnixStream>,
    /// When the last round of the service's own updates began, also where it
    /// could not be written down.
    round: Option<u64>,
    given: u64,
}

impl Board {
    fn entry(&mut self, job: &str) -> Option<&mut Entry> {
        self.entries.iter_mut().find(|e| e.job == job)
    }
}

/// How a job ended. None: it goes on in other jobs.
type End = Option<JobStep>;

fn failed(error: Reason) -> JobStep {
    JobStep::Failed { error, too_old: None }
}

fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs()
}

pub struct Jobs {
    board: Mutex<Board>,
    changed: Condvar,
    worker: Arc<Worker>,
    halves: Halves,
    /// The socket of rouge-apps-bus.
    bus: PathBuf,
    state: PathBuf,
    /// Of this start of the service: with a number, a job's id, which never
    /// comes back.
    start: String,
}

impl Jobs {
    pub fn new(worker: Arc<Worker>, halves: Halves, bus: PathBuf, state: PathBuf) -> Jobs {
        let load = |name: &str| state::load(&state, name, FILE_MAX);
        let saved: Saved = match load(JOBS).map(|b| b.map(|b| serde_json::from_slice(&b))) {
            Ok(None) => Saved::default(),
            Ok(Some(Ok(saved))) => saved,
            Ok(Some(Err(e))) => say_unread(JOBS, &e),
            Err(e) => say_unread(JOBS, &e),
        };
        let updates = match load(UPDATES) {
            Ok(None) => Ok(Updates::On),
            Ok(Some(b)) => serde_json::from_slice(&b).map_err(|e| say_unread::<()>(UPDATES, &e)).map_err(|()| "not-readable"),
            Err(e) => {
                say_unread::<()>(UPDATES, &e);
                Err("not-readable")
            }
        };
        let cut = |j: SavedJob| Entry { job: j.job, ask: j.ask, source: j.source, by: j.by, step: failed(Reason::Interrupted), parent: None, is_cancelled: false, ended: Some(Instant::now()) };
        let is_unclean = saved.is_unclean || !saved.jobs.is_empty();
        let entries = saved.jobs.into_iter().map(cut).collect();
        let since = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos();
        Jobs {
            board: Mutex::new(Board { entries, updates, pulled: saved.pulled, is_unclean, pull: None, round: None, given: 0 }),
            changed: Condvar::new(),
            worker,
            halves,
            bus,
            state,
            start: format!("{since:x}"),
        }
    }

    /// The thread that runs the jobs, and the one that makes the service's own.
    pub fn begin(self: &Arc<Self>) -> std::io::Result<()> {
        let (runner, clock) = (self.clone(), self.clone());
        std::thread::Builder::new().name("jobs".into()).spawn(move || runner.run_all())?;
        std::thread::Builder::new().name("clock".into()).spawn(move || clock.make_rounds())?;
        Ok(())
    }

    /// A lock whose holder panicked ends the service (`panic = "abort"`); in
    /// the tests what it holds is whole.
    fn lock(&self) -> MutexGuard<'_, Board> {
        self.board.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn save(&self, board: &Board) {
        let jobs = board.entries.iter().filter(|e| e.is_active()).map(|e| SavedJob { job: e.job.clone(), ask: e.ask.clone(), source: e.source.clone(), by: e.by });
        let saved = Saved { jobs: jobs.collect(), pulled: board.pulled.clone(), is_unclean: board.is_unclean };
        let result = serde_json::to_vec(&saved).map_err(|e| e.to_string()).and_then(|b| state::save(&self.state, JOBS, &b, FILE_MAX).map_err(|e| e.to_string()));
        if let Err(e) = result {
            eprintln!("rouge-apps: the jobs are not written down: {e}");
        }
    }

    /// Something of the list is another now.
    fn tell(&self, board: MutexGuard<Board>) {
        drop(board);
        self.changed.notify_all();
    }

    fn set(&self, job: &str, step: JobStep) {
        let mut board = self.lock();
        if let Some(entry) = board.entry(job) {
            entry.step = step;
        }
        self.tell(board);
    }

    // ---- the callers

    /// The job that does this already; or why there can be none now. One of
    /// the service's own is the person's from the moment they ask for it too.
    fn there(board: &mut Board, ask: &Ask, by: By) -> Result<Option<String>, Reason> {
        let same = board.entries.iter().find(|e| e.is_active() && e.ask == *ask && !e.is_cancelled).map(|e| e.job.clone());
        if let Some(same) = same {
            if by == By::Person {
                let of_it = |e: &&mut Entry| e.job == same || e.parent.as_ref() == Some(&same);
                board.entries.iter_mut().filter(of_it).for_each(|e| e.by = by);
            }
            return Ok(Some(same));
        }
        if ask.id().is_some() && board.entries.iter().any(|e| e.is_active() && e.ask.id() == ask.id()) {
            return Err(Reason::Busy);
        }
        let waiting = board.entries.iter().filter(|e| e.step == JobStep::Waiting && e.parent.is_none()).count();
        if waiting >= WAITING_MAX {
            return Err(Reason::Busy);
        }
        Ok(None)
    }

    fn add(&self, board: &mut Board, ask: Ask, source: Option<String>, by: By, parent: Option<String>) -> String {
        board.given += 1;
        let job = format!("{}-{}", self.start, board.given);
        board.entries.push(Entry { job: job.clone(), ask, source, by, step: JobStep::Waiting, parent, is_cancelled: false, ended: None });
        job
    }

    /// The job for a call: the one that is there, or a new one.
    pub fn ask(&self, ask: Ask, by: By) -> Result<String, Reason> {
        let mut board = self.lock();
        if let Some(job) = Self::there(&mut board, &ask, by)? {
            self.save(&board);
            self.tell(board);
            return Ok(job);
        }
        drop(board);
        let may = match &ask {
            Ask::All => Ok(None),
            _ => match self.worker.answer(&Call::Change(ask.clone()), &|_| {}) {
                Said::May(source) => Ok(Some(source)),
                Said::Failed(reason) => Err(reason),
                _ => Err(Reason::Failed),
            },
        };
        let mut board = self.lock();
        // Another caller may have been faster.
        if let Some(job) = Self::there(&mut board, &ask, by)? {
            self.save(&board);
            self.tell(board);
            return Ok(job);
        }
        // Or the person, who said no in the meantime.
        if by == By::Itself && board.updates != Ok(Updates::On) {
            return Err(Reason::TooLate);
        }
        let (source, step) = match may {
            Ok(source) => (source, JobStep::Waiting),
            // The answer to a removal that was made may have been lost: the
            // same call again is safe.
            Err(Reason::NotInstalled) if board.entries.iter().any(|e| e.ask == ask && matches!(e.step, JobStep::Done { .. }) && matches!(ask, Ask::Remove { .. })) => {
                (None, JobStep::Done { changed: false, restart: false })
            }
            Err(reason) => return Err(reason),
        };
        let job = self.add(&mut board, ask, source, by, None);
        if let Some(entry) = board.entry(&job).filter(|_| step != JobStep::Waiting) {
            (entry.step, entry.ended) = (step, Some(Instant::now()));
        }
        self.save(&board);
        self.tell(board);
        Ok(job)
    }

    pub fn cancel(&self, job: &str) -> Result<(), Reason> {
        let mut board = self.lock();
        self.cut(&mut board, job, &|_| true)?;
        self.save(&board);
        self.tell(board);
        Ok(())
    }

    /// Cancels a job; of an `UpdateAll`, the parts that `is` says.
    fn cut(&self, board: &mut Board, job: &str, is: &dyn Fn(&Entry) -> bool) -> Result<(), Reason> {
        let entry = board.entry(job).ok_or(Reason::UnknownJob)?;
        if !entry.is_active() || matches!(entry.step, JobStep::Installing | JobStep::Removing) {
            return Err(Reason::TooLate);
        }
        if entry.ask == Ask::All {
            entry.is_cancelled = true;
            let parts: Vec<String> = board.entries.iter().filter(|e| e.parent.as_deref() == Some(job) && e.is_active() && is(e)).map(|e| e.job.clone()).collect();
            parts.iter().for_each(|part| self.stop(board, part));
            if !parts.is_empty() {
                self.end_of_part(board, job);
            } else if let Some(entry) = board.entry(job) {
                // It waits, or still asks the sources: no part is made of
                // what they answer.
                (entry.step, entry.ended) = (JobStep::Cancelled, Some(Instant::now()));
            }
        } else {
            let parent = entry.parent.clone();
            self.stop(board, job);
            if let Some(parent) = parent {
                self.end_of_part(board, &parent);
            }
        }
        Ok(())
    }

    /// Ends a job that waits, and has the one that downloads end. One that
    /// puts in place is left to its end.
    fn stop(&self, board: &mut Board, job: &str) {
        let Some(entry) = board.entry(job) else { return };
        match entry.step {
            JobStep::Waiting => (entry.step, entry.ended) = (JobStep::Cancelled, Some(Instant::now())),
            JobStep::Preparing | JobStep::Downloading { .. } => {
                entry.is_cancelled = true;
                if let Some(s) = &board.pull {
                    let _ = s.shutdown(Shutdown::Write);
                }
            }
            _ => {}
        }
    }

    /// The whole list and the setting, at this moment.
    pub fn list(&self) -> WatchAnswer {
        let mut board = self.lock();
        board.entries.retain(|e| e.ended.is_none_or(|t| t.elapsed() < KEPT));
        WatchAnswer { jobs: board.entries.iter().rev().map(Entry::row).collect(), updates: Setting(board.updates) }
    }

    /// Waits for a change, or as long as `time`.
    pub fn wait(&self, time: Duration) {
        drop(self.changed.wait_timeout(self.lock(), time));
    }

    pub fn setting(&self) -> Setting {
        Setting(self.lock().updates)
    }

    /// Saves the setting, and gives what was saved, read back. Under the lock
    /// of the list, so that nobody sees the one without the other. `is_there`:
    /// the caller. No write is begun for one that has left.
    pub fn set_updates(&self, updates: Updates, is_there: &dyn Fn() -> bool) -> Result<Setting, Reason> {
        let mut board = self.lock();
        if !is_there() {
            return Err(Reason::Failed);
        }
        let saved = state::save(&self.state, UPDATES, &serde_json::to_vec(&updates).unwrap_or_default(), 64);
        // What is there now holds, also after a failure.
        let read = state::load(&self.state, UPDATES, 64);
        if saved.is_ok() || !matches!(read, Ok(None)) {
            board.updates = read.ok().flatten().and_then(|b| serde_json::from_slice(&b).ok()).ok_or("not-readable");
        }
        if board.updates == Ok(Updates::Off) {
            // What the service began by itself ends with it, but for what is
            // being put in place.
            let own: Vec<String> = board.entries.iter().filter(|e| e.is_active() && e.by == By::Itself).map(|e| e.job.clone()).collect();
            for job in own {
                let _ = self.cut(&mut board, &job, &|e| e.by == By::Itself);
            }
            self.save(&board);
        }
        let setting = Setting(board.updates);
        self.tell(board);
        saved.map(|()| setting).map_err(|e| {
            eprintln!("rouge-apps: the setting is not saved: {e}");
            let is_full = matches!(&e, state::SaveError::NotSaved(e) if e.kind() == std::io::ErrorKind::StorageFull);
            if is_full { Reason::NoRoom } else { Reason::Failed }
        })
    }

    // ---- the work

    fn run_all(&self) {
        self.after_a_cut();
        loop {
            let mut board = self.lock();
            let next = loop {
                // The service's own updates let the person's jobs go first.
                if let Some(entry) = board.entries.iter_mut().filter(|e| e.step == JobStep::Waiting).min_by_key(|e| e.by == By::Itself) {
                    entry.step = if matches!(entry.ask, Ask::Remove { .. }) { JobStep::Removing } else { JobStep::Preparing };
                    break Some((entry.job.clone(), entry.ask.clone()));
                }
                if board.pulled.as_ref().is_some_and(Pulled::is_old) {
                    break None;
                }
                board = self.changed.wait_timeout(board, LOOK).unwrap_or_else(PoisonError::into_inner).0;
            };
            self.tell(board);
            let Some((job, ask)) = next else {
                self.clean(false);
                continue;
            };
            let end = match &ask {
                Ask::All => self.update_all(&job),
                Ask::Remove { id, installations } => Some(self.remove(id, installations)),
                _ => Some(self.change(&job, &ask)),
            };
            if let Some(end) = end {
                let mut board = self.lock();
                let parent = board.entry(&job).filter(|e| e.is_active()).and_then(|entry| {
                    let is_cut_short = entry.is_cancelled && !matches!(end, JobStep::Done { .. });
                    (entry.step, entry.ended) = (if is_cut_short { JobStep::Cancelled } else { end }, Some(Instant::now()));
                    entry.parent.clone()
                });
                if let Some(parent) = parent {
                    self.end_of_part(&mut board, &parent);
                }
                self.save(&board);
                self.tell(board);
            }
            if !matches!(ask, Ask::All) {
                self.clean(false);
            }
        }
    }

    /// Jobs were cut by a crash or by the power: what they left goes, but for
    /// what the second half of the same install goes on with.
    fn after_a_cut(&self) {
        let (is_unclean, keeps_pulls) = {
            let board = self.lock();
            (board.is_unclean, board.pulled.as_ref().is_some_and(|p| !p.is_old()))
        };
        if is_unclean {
            self.clean(keeps_pulls);
            self.errand(&Errand::Reload);
            self.save(&self.lock());
        }
    }

    fn clean(&self, keeps_pulls: bool) {
        if !keeps_pulls {
            let mut board = self.lock();
            if board.pulled.take().is_some() {
                self.save(&board);
            }
        }
        // Why it failed is in the journal of the half.
        if self.halves.ask(&Task::Clean { keeps_pulls }, &|_| {}, &|_| {}) == Word::Cleaned && !keeps_pulls {
            let mut board = self.lock();
            board.is_unclean = false;
            self.save(&board);
        }
    }

    fn errand(&self, errand: &Errand) -> Option<bool> {
        bus::ask(&self.bus, errand).inspect_err(|e| eprintln!("rouge-apps: {e}")).ok().flatten()
    }

    /// An install or an update: both halves.
    fn change(&self, job: &str, ask: &Ask) -> JobStep {
        // The one that was cut after its first half. If that went in the
        // meantime, it is made again.
        let pulled = {
            let mut board = self.lock();
            board.is_unclean = true;
            self.save(&board);
            board.pulled.clone().filter(|p| p.ask == *ask)
        };
        if let Some(Pulled { parts, .. }) = pulled {
            self.set(job, JobStep::Installing);
            if let done @ JobStep::Done { .. } = self.place(parts) {
                return done;
            }
            self.set(job, JobStep::Preparing);
        }
        let on_percent = |percent: u32| {
            let mut board = self.lock();
            if let Some(entry) = board.entry(job) {
                let before = if let JobStep::Downloading { percent } = entry.step { percent } else { 0 };
                entry.step = JobStep::Downloading { percent: percent.max(before) };
            }
            self.tell(board);
        };
        let on_open = |s: UnixStream| {
            let mut board = self.lock();
            if board.entry(job).is_some_and(|e| e.is_cancelled) {
                let _ = s.shutdown(Shutdown::Write);
            }
            board.pull = Some(s);
        };
        let word = self.halves.ask(&Task::Pull(ask.clone()), &on_percent, &on_open);
        let mut board = self.lock();
        board.pull = None;
        let parts = match word {
            Word::Pulled(parts) if parts.is_empty() => return JobStep::Done { changed: false, restart: false },
            Word::Pulled(parts) => parts,
            Word::Failed(error, too_old) => return JobStep::Failed { error, too_old },
            _ => return failed(Reason::Failed),
        };
        // From here on it is too late to cancel; under the same lock as that.
        match board.entry(job) {
            Some(entry) if !entry.is_cancelled => entry.step = JobStep::Installing,
            _ => return JobStep::Cancelled,
        }
        board.pulled = Some(Pulled { ask: ask.clone(), parts: parts.clone(), when: now() });
        self.save(&board);
        self.tell(board);
        self.place(parts)
    }

    fn place(&self, parts: Vec<Part>) -> JobStep {
        match self.halves.ask(&Task::Place(parts), &|_| {}, &|_| {}) {
            Word::Placed { restart } => {
                self.errand(&Errand::Reload);
                JobStep::Done { changed: true, restart }
            }
            Word::Failed(error, too_old) => JobStep::Failed { error, too_old },
            _ => failed(Reason::Failed),
        }
    }

    fn remove(&self, id: &str, installations: &std::collections::BTreeSet<String>) -> JobStep {
        match self.halves.ask(&Task::Remove { id: id.into(), installations: installations.clone() }, &|_| {}, &|_| {}) {
            Word::Removed => {
                self.errand(&Errand::Forget(id.into()));
                self.errand(&Errand::Reload);
                JobStep::Done { changed: true, restart: false }
            }
            Word::Failed(error, too_old) => JobStep::Failed { error, too_old },
            _ => failed(Reason::Failed),
        }
    }

    /// Asks the sources, and makes a job for each app that has something
    /// newer, and one for what they share.
    fn update_all(&self, job: &str) -> End {
        let (apps, is_shared) = match self.worker.answer(&Call::Newer, &|_| {}) {
            Said::Newer { apps, is_shared } => (apps, is_shared),
            Said::Failed(reason) => return Some(failed(reason)),
            _ => return Some(failed(Reason::Failed)),
        };
        let mut board = self.lock();
        let by = board.entry(job).filter(|e| !e.is_cancelled).map(|e| e.by);
        let Some(by) = by else { return Some(JobStep::Cancelled) };
        let mut asks: Vec<(Ask, Option<String>)> = apps.into_iter().map(|(id, source)| (Ask::Update { id, installations: None }, Some(source))).collect();
        // One that somebody asked for already is not asked for again.
        asks.retain(|(ask, _)| !board.entries.iter().any(|e| e.is_active() && e.ask.id() == ask.id()));
        if is_shared {
            asks.push((Ask::Shared, None));
        }
        if asks.is_empty() {
            return Some(JobStep::Done { changed: false, restart: false });
        }
        for (ask, source) in asks {
            self.add(&mut board, ask, source, by, Some(job.into()));
        }
        if let Some(entry) = board.entry(job) {
            entry.step = JobStep::Downloading { percent: 0 };
        }
        self.save(&board);
        self.tell(board);
        None
    }

    /// A part of an `UpdateAll` ended: it is as far as its parts are, and ends
    /// with the last of them.
    fn end_of_part(&self, board: &mut Board, job: &str) {
        let parts: Vec<&Entry> = board.entries.iter().filter(|e| e.parent.as_deref() == Some(job)).collect();
        let ended = parts.iter().filter(|e| !e.is_active()).count();
        let done: Vec<bool> = parts.iter().filter_map(|e| if let JobStep::Done { changed, restart } = e.step { Some(changed && restart) } else { None }).collect();
        let changed = parts.iter().any(|e| matches!(e.step, JobStep::Done { changed: true, .. }));
        let (is_over, percent) = (ended == parts.len(), (ended * 100 / parts.len().max(1)) as u32);
        let Some(entry) = board.entry(job).filter(|e| e.is_active()) else { return };
        if !is_over {
            entry.step = JobStep::Downloading { percent };
            return;
        }
        // One that failed is in its own row.
        let end = JobStep::Done { changed, restart: done.contains(&true) };
        (entry.step, entry.ended) = (if entry.is_cancelled { JobStep::Cancelled } else { end }, Some(Instant::now()));
    }

    // ---- the service's own updates

    /// Once a day, unless the person turned them off, and not over a
    /// connection that costs.
    fn make_rounds(&self) {
        std::thread::sleep(FIRST_LOOK);
        loop {
            self.make_round(now());
            std::thread::sleep(LOOK);
        }
    }

    /// Whether a round was begun.
    pub fn make_round(&self, now: u64) -> bool {
        // One that cannot be read may be the person's no.
        if self.setting().0 != Ok(Updates::On) {
            return false;
        }
        let written: Option<u64> = state::load(&self.state, ROUND, 64).ok().flatten().and_then(|b| serde_json::from_slice(&b).ok());
        // One in the future is from a clock that was wrong.
        let last = [written, self.lock().round].into_iter().flatten().filter(|last| *last <= now).max();
        if last.is_some_and(|last| now - last < DAY.as_secs()) {
            return false;
        }
        // Not known is no: else a network manager that does not say would end
        // all updates without a word.
        if self.errand(&Errand::IsMetered) == Some(true) {
            return false;
        }
        let Ok(job) = self.ask(Ask::All, By::Itself) else { return false };
        let mut board = self.lock();
        let end = loop {
            match board.entry(&job) {
                Some(entry) if entry.is_active() => {}
                Some(entry) => break entry.step,
                None => break JobStep::Cancelled,
            }
            board = self.changed.wait(board).unwrap_or_else(PoisonError::into_inner);
        };
        // Without a network it was no round: the next look tries again. So
        // does the next day after one that somebody cancelled.
        if !matches!(end, JobStep::Failed { error: Reason::Offline, .. }) {
            board.round = Some(now);
            drop(board);
            if let Err(e) = state::save(&self.state, ROUND, now.to_string().as_bytes(), 64) {
                eprintln!("rouge-apps: the round is not written down: {e}");
            }
        }
        true
    }
}

fn say_unread<T: Default>(name: &str, e: &dyn std::fmt::Display) -> T {
    eprintln!("rouge-apps: the file {name} of the service's own cannot be read: {e}");
    T::default()
}
