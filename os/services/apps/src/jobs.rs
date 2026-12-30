//! The jobs: what changes an app, one after the other, and who is told of it.
//! A job goes on when its caller leaves. What is written down is enough to
//! say after a crash which jobs were cut, and to go on with a second half.

use crate::hold::{self, Clocks, Rule};
use crate::bus::{self, Errand};
use crate::halves::{is_of, Halves, Part, Task, Word};
use crate::languages;
use crate::open;
use crate::sources;
use crate::wire::{Ask, By, Call, Job, JobKind, JobStep, Or, Reason, Setting, Updates, WatchAnswer};
use crate::worker::{Said, Worker};
use rouge_peer::state;
use serde::{Deserialize, Serialize};
use std::cell::Cell;
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::net::Shutdown;
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

/// How many jobs of callers may wait.
const WAITING_MAX: usize = 20;
/// How many of Software's may not have ended: the rest of the line is for the
/// person's own programs, whatever it asks for.
const SOFTWARE_MAX: usize = 10;
/// The room that is left free on the account's disk when a job of Software's
/// begins: one taken over does not fill it.
const SOFTWARE_ROOM: u64 = 2 << 30;
/// Software puts an update of the service's own aside once in this time: a
/// person pressed the button, and one taken over does not hold it back for good.
const ASIDE: Duration = Duration::from_secs(600);
/// The files in the state folder.
const JOBS: &str = "jobs";
const UPDATES: &str = "updates";
const ROUND: &str = "round";
const HELD: &str = "held";
const LANGUAGES: &str = "languages";
const FILE_MAX: usize = 4 << 20;
/// Between two rounds of the service's own updates.
const DAY: Duration = Duration::from_secs(24 * 3600);
/// How often it looks whether a round is due, and how long after its start
/// the first time: that is at the sign-in, which has other things to do.
const LOOK: Duration = Duration::from_secs(600);
const FIRST_LOOK: Duration = Duration::from_secs(120);
/// How often it looks while an update waits for its app to be closed.
const HELD_LOOK: Duration = Duration::from_secs(60);
/// How often a hold's end and the charger are looked at.
const HOLD_LOOK: Duration = Duration::from_secs(30);
/// The name that what apps share is held under; no app has it.
const SHARED: &str = "";

/// How long an ended job stays in the list.
pub const KEPT: Duration = Duration::from_secs(600);

struct Entry {
    job: String,
    ask: Ask,
    source: Option<String>,
    by: By,
    step: JobStep,
    /// Another source that its first half asks now.
    waits_for: Option<String>,
    /// The `UpdateAll` that it is part of.
    parent: Option<String>,
    /// Software asked for it, or for the whole that it is part of.
    is_software: bool,
    /// Somebody cancelled it, and it has not ended yet.
    is_cancelled: bool,
    /// One of the service's own whose download ends for a job of the
    /// person's: it waits again.
    gives_way: bool,
    /// When it was last put aside for a job of Software's.
    aside: Option<Instant>,
    ended: Option<Instant>,
}

impl Entry {
    fn is_active(&self) -> bool {
        self.ended.is_none()
    }

    /// It has not begun to put anything in place, and can still be stopped.
    fn is_pulling(&self) -> bool {
        matches!(self.step, JobStep::Preparing | JobStep::Downloading { .. })
    }

    fn end(&mut self, step: JobStep) {
        (self.step, self.ended) = (step, Some(Instant::now()));
    }

    fn row(&self) -> Job {
        let (kind, id) = match &self.ask {
            Ask::Install { id, .. } => (JobKind::Install, Ok(id.clone())),
            Ask::Update { id, .. } => (JobKind::Update, Ok(id.clone())),
            Ask::Shared => (JobKind::Update, Err("shared")),
            Ask::All => (JobKind::UpdateAll, Err("many")),
            Ask::Remove { id, .. } => (JobKind::Remove, Ok(id.clone())),
        };
        let waits_for = self.waits_for.clone().filter(|_| self.step == JobStep::Preparing);
        Job { job: self.job.clone(), kind, id, source: self.source.clone(), by: self.by, step: self.step, waits_for }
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

/// The languages that the person's account had when they were last seen to, and
/// those of them that Flatpak fetches because of it.
#[derive(Default, Serialize, Deserialize)]
struct Spoken {
    chosen: Vec<String>,
    ours: Vec<String>,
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
    /// The updates of the service's own that wait, by the app's id or
    /// `SHARED`: what each must not find in use.
    held: Held,
    /// What each of the service's own updates uses, to hold one again.
    uses: Held,
    /// When a sleep or the network's absence last cut a round or an update of
    /// the service's own.
    cut: Option<Instant>,
}

impl Board {
    fn entry(&mut self, job: &str) -> Option<&mut Entry> {
        self.entries.iter_mut().find(|e| e.job == job)
    }

    /// Whether a job may begin to download: neither it nor the whole that it
    /// is part of was cancelled, and the service's own only while the person
    /// wants them.
    fn may_pull(&self, job: &str) -> bool {
        let find = |job: &str| self.entries.iter().find(|e| e.job == job);
        let Some(entry) = find(job) else { return false };
        let whole = entry.parent.as_deref().and_then(find);
        let is_stopped = entry.is_cancelled || whole.is_some_and(|w| w.is_cancelled && w.by == entry.by && w.is_software == entry.is_software);
        !is_stopped && (entry.by == By::Person || self.updates == Ok(Updates::On))
    }

    /// A job that a person waits for does not wait for a download of the
    /// service's own, which can take hours. One that is being put in place goes
    /// on. For Software's, the same update is put aside once in a while only.
    fn make_way(&mut self) {
        let waits = |of_software| self.entries.iter().any(|e| e.step == JobStep::Waiting && e.by == By::Person && e.is_software == of_software);
        let of_person = waits(false);
        if !of_person && !waits(true) {
            return;
        }
        let may = |e: &Entry| of_person || e.aside.is_none_or(|when| when.elapsed() >= ASIDE);
        let own = self.entries.iter_mut().find(|e| e.by == By::Itself && e.ask != Ask::All && e.is_pulling() && may(e));
        if let Some(own) = own {
            own.gives_way = true;
            if !of_person {
                own.aside = Some(Instant::now());
            }
            self.end_pull();
        }
    }

    /// Has the first half that runs end.
    fn end_pull(&self) {
        if let Some(s) = &self.pull {
            let _ = s.shutdown(Shutdown::Write);
        }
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
    /// Held while a round is made, or made due.
    rounds: Mutex<()>,
    changed: Condvar,
    worker: Arc<Worker>,
    halves: Halves,
    /// The socket of rouge-apps-bus.
    bus: PathBuf,
    state: PathBuf,
    /// Of this start of the service: with a number, a job's id, which never
    /// comes back.
    start: String,
    /// How long an ended job stays in the list.
    pub kept: Duration,
    /// The ids of what is in use now.
    pub in_use: InUse,
    /// Whether the computer's sleep is to wait for an update.
    rule: Mutex<Rule>,
    /// When the login service was last asked whether somebody is there.
    looked: Mutex<Option<Instant>>,
    /// The kernel's list of the computer's power supplies.
    pub supplies: PathBuf,
    /// Where rouge-network says how the computer's networks are.
    pub network: PathBuf,
    /// How long until a round or an update that was cut is tried again.
    pub pause: Duration,
    /// The bytes that Software's jobs leave free.
    pub room: u64,
}

type Held = BTreeMap<String, Vec<String>>;

pub type InUse = Box<dyn Fn() -> Or<BTreeSet<String>> + Send + Sync>;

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
        let cut = |j: SavedJob| Entry { job: j.job, ask: j.ask, source: j.source, by: j.by, step: failed(Reason::Interrupted), waits_for: None, parent: None, is_software: false, is_cancelled: false, gives_way: false, aside: None, ended: Some(Instant::now()) };
        let is_unclean = saved.is_unclean || !saved.jobs.is_empty();
        let entries = saved.jobs.into_iter().map(cut).collect();
        let since = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos();
        let held = match load(HELD) {
            Ok(None) => BTreeMap::new(),
            Ok(Some(b)) => serde_json::from_slice(&b).unwrap_or_else(|e| say_unread(HELD, &e)),
            Err(e) => say_unread(HELD, &e),
        };
        Jobs {
            board: Mutex::new(Board { entries, updates, pulled: saved.pulled, is_unclean, pull: None, round: None, given: 0, held, uses: Held::new(), cut: None }),
            rounds: Mutex::new(()),
            changed: Condvar::new(),
            worker,
            halves,
            bus,
            state,
            start: format!("{since:x}"),
            kept: KEPT,
            in_use: Box::new(open::in_use),
            rule: Mutex::new(Rule::new(Clocks::now())),
            looked: Mutex::new(None),
            supplies: "/sys/class/power_supply".into(),
            network: "/run/rouge/network/state.json".into(),
            pause: LOOK,
            room: SOFTWARE_ROOM,
        }
    }

    /// The thread that runs the jobs, and those that make the service's own.
    pub fn begin(self: &Arc<Self>, uid: u32) -> std::io::Result<()> {
        self.run()?;
        let jobs = self.clone();
        std::thread::Builder::new().name("languages".into()).spawn(move || {
            std::thread::sleep(FIRST_LOOK);
            let e = languages::follow(languages::ACCOUNTS.as_ref(), &format!("{uid}.json"), &|chosen| jobs.fetch_languages(chosen, now()));
            rouge_peer::log!("rouge-apps: a new language's files come with the daily updates only, the account is not watched: {e}");
        })?;
        Ok(())
    }

    /// The same without the account.
    pub fn run(self: &Arc<Self>) -> std::io::Result<()> {
        let (runner, clock) = (self.clone(), self.clone());
        std::thread::Builder::new().name("jobs".into()).spawn(move || runner.run_all())?;
        std::thread::Builder::new().name("clock".into()).spawn(move || clock.make_rounds())?;
        let holder = self.clone();
        std::thread::Builder::new().name("hold".into()).spawn(move || holder.keep_awake())?;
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
            rouge_peer::log!("rouge-apps: the jobs are not written down: {e}");
        }
    }

    fn save_held(&self, board: &Board) {
        let result = serde_json::to_vec(&board.held).map_err(|e| e.to_string()).and_then(|b| state::save(&self.state, HELD, &b, FILE_MAX).map_err(|e| e.to_string()));
        if let Err(e) = result {
            rouge_peer::log!("rouge-apps: the updates that wait are not written down: {e}");
        }
    }

    /// Something of the list is another now.
    fn tell(&self, board: MutexGuard<Board>) {
        drop(board);
        self.changed.notify_all();
    }

    // ---- the callers

    /// The job that does this already; or why there can be none now. One of
    /// the service's own, or of Software's, is the person's from the moment a
    /// program of theirs asks for it too; Software takes over no job.
    fn there(board: &mut Board, ask: &Ask, by: By, is_software: bool) -> Result<Option<String>, Reason> {
        // One of the service's own that has made its parts and left some out
        // is not all that the person asks for.
        let of_person = by == By::Person && !is_software;
        let leaves_out = of_person && !board.held.is_empty();
        let is_short = |e: &Entry| leaves_out && e.ask == Ask::All && e.by == By::Itself && matches!(e.step, JobStep::Downloading { .. });
        let same = board.entries.iter().find(|e| e.is_active() && e.ask == *ask && !e.is_cancelled && !is_short(e)).map(|e| e.job.clone());
        if let Some(same) = same {
            if of_person {
                let of_it = |e: &&mut Entry| e.job == same || e.parent.as_ref() == Some(&same);
                board.entries.iter_mut().filter(of_it).for_each(|e| (e.by, e.is_software) = (by, false));
            }
            return Ok(Some(same));
        }
        if ask.id().is_some() && board.entries.iter().any(|e| e.is_active() && e.ask.id() == ask.id()) {
            return Err(Reason::Busy);
        }
        let waiting = board.entries.iter().filter(|e| e.step == JobStep::Waiting && e.parent.is_none()).count();
        let of_software = board.entries.iter().filter(|e| e.is_active() && e.is_software && e.parent.is_none()).count();
        if waiting >= WAITING_MAX || (is_software && of_software >= SOFTWARE_MAX) {
            return Err(Reason::Busy);
        }
        Ok(None)
    }

    fn add(&self, board: &mut Board, ask: Ask, source: Option<String>, by: By, parent: Option<String>) -> String {
        board.given += 1;
        let job = format!("{}-{}", self.start, board.given);
        let is_software = board.entries.iter().any(|e| Some(&e.job) == parent.as_ref() && e.is_software);
        board.entries.push(Entry { job: job.clone(), ask, source, by, step: JobStep::Waiting, waits_for: None, parent, is_software, is_cancelled: false, gives_way: false, aside: None, ended: None });
        job
    }

    /// The job for a call: the one that is there, or a new one.
    pub fn ask(&self, ask: Ask, by: By) -> Result<String, Reason> {
        self.ask_of(ask, by, false)
    }

    /// The same, and whether it is Software that asks.
    pub fn ask_of(&self, ask: Ask, by: By, is_software: bool) -> Result<String, Reason> {
        let mut board = self.lock();
        if let Some(job) = Self::there(&mut board, &ask, by, is_software)? {
            board.make_way();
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
        if let Some(job) = Self::there(&mut board, &ask, by, is_software)? {
            board.make_way();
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
            Err(reason) => {
                let is_same = |e: &&Entry| reason == Reason::NotInstalled && e.ask == ask && matches!((&ask, e.step), (Ask::Remove { .. }, JobStep::Done { .. }));
                let made = board.entries.iter().find(is_same).ok_or(reason)?;
                (made.source.clone(), JobStep::Done { changed: false, restart: false })
            }
        };
        let line = said_of(&ask, source.as_deref());
        let job = self.add(&mut board, ask, source, by, None);
        if let Some(entry) = board.entry(&job) {
            entry.is_software = is_software;
            if step != JobStep::Waiting {
                entry.end(step);
            }
        }
        // For the person to find: what was asked for, and by whom.
        let who = match (by, is_software) {
            (By::Itself, _) => "the service itself",
            (_, true) => "Software",
            _ => "a program of the person's",
        };
        rouge_peer::log!("rouge-apps: job {job}: {line}, asked by {who}");
        board.make_way();
        self.save(&board);
        self.tell(board);
        Ok(job)
    }

    /// Software cancels what Software asked for and nothing else: one taken
    /// over does not hold back the service's own updates.
    pub fn cancel(&self, job: &str, is_software: bool) -> Result<(), Reason> {
        let mut board = self.lock();
        if is_software && board.entry(job).is_some_and(|e| !e.is_software) {
            return Err(Reason::NotAllowed);
        }
        // Not the parts that a program of the person's has asked for since.
        self.cut(&mut board, job, &|e| !is_software || e.is_software)?;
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
                entry.end(JobStep::Cancelled);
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
        if entry.step == JobStep::Waiting {
            entry.end(JobStep::Cancelled);
        } else if entry.is_pulling() {
            entry.is_cancelled = true;
            board.end_pull();
        }
    }

    /// The whole list and the setting, at this moment.
    pub fn list(&self) -> WatchAnswer {
        let mut board = self.lock();
        // What an `UpdateAll` ends with is said by its parts.
        let active: HashSet<String> = board.entries.iter().filter(|e| e.is_active()).map(|e| e.job.clone()).collect();
        board.entries.retain(|e| e.ended.is_none_or(|t| t.elapsed() < self.kept) || e.parent.as_ref().is_some_and(|p| active.contains(p)));
        // The mark is not the jobs' to say: the caller of a Watch fills it in.
        WatchAnswer { jobs: board.entries.iter().rev().map(Entry::row).collect(), updates: Setting(board.updates), open_mark: Err("not-known"), sources_mark: Err("not-known") }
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
        if board.updates != Ok(Updates::On) {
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
            rouge_peer::log!("rouge-apps: the setting is not saved: {e}");
            let is_full = matches!(&e, state::SaveError::NotSaved(e) if e.kind() == std::io::ErrorKind::StorageFull);
            if is_full { Reason::NoRoom } else { Reason::Failed }
        })
    }

    // ---- the work

    /// Waits for the next job, which begins with this. None: a download that
    /// nobody asked for again has to go.
    pub fn next(&self) -> Option<(String, Ask)> {
        let mut board = self.lock();
        let next = loop {
            // The person's own programs go first, then Software, then the
            // service's own updates.
            let rank = |e: &&mut Entry| (e.by == By::Itself, e.is_software);
            if let Some(entry) = board.entries.iter_mut().filter(|e| e.step == JobStep::Waiting).min_by_key(rank) {
                entry.step = if matches!(entry.ask, Ask::Remove { .. }) { JobStep::Removing } else { JobStep::Preparing };
                (entry.gives_way, entry.waits_for) = (false, None);
                break Some((entry.job.clone(), entry.ask.clone()));
            }
            if board.pulled.as_ref().is_some_and(Pulled::is_old) {
                break None;
            }
            board = self.changed.wait_timeout(board, LOOK).unwrap_or_else(PoisonError::into_inner).0;
        };
        self.tell(board);
        next
    }

    fn run_all(&self) {
        self.after_a_cut();
        self.keep_records();
        self.keep_answers();
        loop {
            let Some((job, ask)) = self.next() else {
                self.clean(false);
                continue;
            };
            let began = Clocks::now();
            let end = match &ask {
                Ask::All => self.update_all(&job),
                Ask::Remove { id, installations } => Some(self.remove(id, installations)),
                _ => Some(self.change(&job, &ask)),
            };
            if let Some(end) = end {
                // Failed for want of a network, or because the computer slept.
                let is_cut = match end {
                    JobStep::Failed { error, .. } => error == Reason::Offline || Clocks::now().slept_since(began),
                    _ => false,
                };
                let mut board = self.lock();
                rouge_peer::log!("rouge-apps: job {job} ended: {end:?}");
                let is_own = board.entry(&job).is_some_and(|e| e.by == By::Itself && !e.is_cancelled && !e.gives_way);
                let parent = board.entry(&job).filter(|e| e.is_active()).and_then(|entry| {
                    let is_cut_short = matches!(end, JobStep::Failed { .. }) && entry.is_pulling();
                    match end {
                        _ if is_cut_short && entry.is_cancelled => entry.end(JobStep::Cancelled),
                        _ if is_cut_short && entry.gives_way => {
                            entry.step = JobStep::Waiting;
                            return None;
                        }
                        end => entry.end(end),
                    }
                    entry.parent.clone()
                });
                let key = match &ask {
                    Ask::Update { id, .. } => Some(id.as_str()),
                    Ask::Shared => Some(SHARED),
                    _ => None,
                };
                if matches!(end, JobStep::Done { .. }) && key.is_some_and(|key| board.held.remove(key).is_some()) {
                    self.save_held(&board);
                }
                // One of the service's own that was cut waits again, and runs
                // once it is free and the pause is over.
                if let Some(key) = key.filter(|_| is_cut && is_own) {
                    let uses = board.uses.get(key).cloned().unwrap_or_else(|| vec![key.into()]);
                    board.held.insert(key.into(), uses);
                    board.cut = Some(Instant::now());
                    self.save_held(&board);
                }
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
        let (is_unclean, keeps_pulls, removed) = {
            let board = self.lock();
            let removed = |e: &Entry| if let (Ask::Remove { id, .. }, JobStep::Failed { error: Reason::Interrupted, .. }) = (&e.ask, e.step) { Some(id.clone()) } else { None };
            let removed: Vec<String> = board.entries.iter().filter_map(removed).collect();
            (board.is_unclean, board.pulled.as_ref().is_some_and(|p| !p.is_old()), removed)
        };
        if is_unclean {
            for id in removed {
                let word = self.halves.ask(&Task::Leftovers { id: id.clone() }, &|_| {}, &|_| {});
                self.forget(&id, &word);
            }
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
        let said = bus::ask(&self.bus, errand).inspect_err(|e| rouge_peer::log!("rouge-apps: {e}")).ok().flatten();
        if matches!(errand, Errand::IsIdle) {
            self.rule.lock().unwrap_or_else(PoisonError::into_inner).said(Clocks::now(), said);
            *self.looked.lock().unwrap_or_else(PoisonError::into_inner) = Some(Instant::now());
        }
        said
    }

    /// Whether the connection is paid for by what goes over it, in the words of
    /// os/services/network/com.rougeos.Network.varlink. Not known is no: else a
    /// network service that is not there would end all updates without a word.
    pub fn is_metered(&self) -> bool {
        #[derive(Deserialize)]
        struct State {
            version: u64,
            metered: Option<bool>,
        }
        let state = std::fs::read(&self.network).ok().and_then(|b| serde_json::from_slice::<State>(&b).ok());
        state.is_some_and(|s| s.version == 1 && s.metered == Some(true))
    }

    /// Holds off the idle sleep while an update of the service's own runs, as
    /// the rule says (src/hold.rs): for as long as the connection is open.
    fn keep_awake(&self) {
        let socket = self.bus.with_file_name("hold");
        let is_busy = |board: &Board| board.entries.iter().any(|e| e.is_active() && e.by == By::Itself);
        let mut held: Option<UnixStream> = None;
        loop {
            let busy = is_busy(&self.lock());
            // What cannot be told is no hold.
            let is_plugged = matches!(hold::on_battery(&self.supplies), Ok(false));
            let wanted = self.rule.lock().unwrap_or_else(PoisonError::into_inner).holds(Clocks::now(), busy, is_plugged);
            if !wanted {
                held = None;
            } else if held.is_none() {
                held = UnixStream::connect(&socket).inspect_err(|e| rouge_peer::log!("rouge-apps: sleep does not wait, {}: {e}", socket.display())).ok();
            }
            // Until a job of the service's own begins, without a limit: a sleep
            // meanwhile is noted late, which only makes the rule stricter.
            // While one runs, for the hold's end and the charger too.
            if busy {
                drop(self.changed.wait_timeout_while(self.lock(), HOLD_LOOK, |board| is_busy(board)));
            } else {
                drop(self.changed.wait_while(self.lock(), |board| !is_busy(board)));
            }
        }
    }

    /// As if the login service had said, well after the start, that somebody
    /// is there. Gives the socket that holds are asked for at.
    #[cfg(test)]
    pub fn see_somebody(&self) -> PathBuf {
        let mut now = Clocks::now();
        (now.awake, now.total) = (now.awake + 60_000_000, now.total + 60_000_000);
        self.rule.lock().unwrap_or_else(PoisonError::into_inner).said(now, Some(false));
        self.bus.with_file_name("hold")
    }

    /// Whether what was cut is left alone for now.
    fn is_paused(&self) -> bool {
        self.lock().cut.is_some_and(|cut| cut.elapsed() < self.pause)
    }

    /// The apps' records are made to say what is installed: those of apps that
    /// were there before there were records, and a removal that was cut.
    fn keep_records(&self) {
        // Why it failed is in the journal.
        if self.halves.ask(&Task::Records, &|_| {}, &|_| {}) == (Word::Recorded { is_removed: true }) {
            self.errand(&Errand::Reload);
        }
    }

    /// An app can go without this service, by the `flatpak` command. What the
    /// person answered to one that is not there any more goes at the start.
    fn keep_answers(&self) {
        match self.worker.answer(&Call::Installed, &|_| {}) {
            Said::Installed(ids) => drop(self.errand(&Errand::Keep(ids))),
            said => rouge_peer::log!("rouge-apps: no answers are forgotten, what is installed is not known: {said:?}"),
        }
    }

    /// The person's answers to an app go with it, once no copy of it is left:
    /// another install asks them again.
    fn forget(&self, id: &str, word: &Word) {
        if *word == (Word::Removed { is_gone: true }) {
            self.errand(&Errand::Forget(id.into()));
        }
    }

    /// An install or an update: both halves.
    pub fn change(&self, job: &str, ask: &Ask) -> JobStep {
        // The one that was cut after its first half. If that went in the
        // meantime, it is made again.
        let pulled = {
            let mut board = self.lock();
            board.is_unclean = true;
            self.save(&board);
            board.pulled.clone().filter(|p| p.ask == *ask)
        };
        // Whether there is not the room that Software's job has to leave, and
        // `needs` more. A job that the person has joined is theirs.
        let is_short = |needs: u64| {
            let is_software = self.lock().entry(job).is_some_and(|e| e.is_software);
            is_software && room_at(&self.worker.apps.account).is_none_or(|free| free < self.room.saturating_add(needs))
        };
        if is_short(0) {
            return failed(Reason::NoRoom);
        }
        if let Some(pulled) = pulled {
            let end = self.install(job, pulled);
            if !matches!(end, JobStep::Failed { .. }) {
                return end;
            }
        }
        let sources = sources::of_image(&self.worker.apps.folders);
        {
            // Asked again: a second half may have been at work until now.
            let mut board = self.lock();
            if !board.may_pull(job) {
                return JobStep::Cancelled;
            }
            if let Some(entry) = board.entry(job) {
                entry.step = JobStep::Preparing;
            }
            self.tell(board);
        }
        let is_full = Cell::new(false);
        let on_word = |word: &Word| {
            let needs = match word {
                Word::Needs(bytes) => Some(*bytes),
                Word::Came(_) => Some(0),
                _ => None,
            };
            if needs.is_some_and(is_short) {
                is_full.set(true);
                self.lock().end_pull();
            }
            let mut board = self.lock();
            match (word, board.entry(job)) {
                (Word::Came(percent), Some(entry)) => {
                    let before = if let JobStep::Downloading { percent } = entry.step { percent } else { 0 };
                    entry.step = JobStep::Downloading { percent: before.max(*percent) };
                }
                // Said to every caller, so only what is one, and another.
                (Word::Asks(name), Some(entry)) => entry.waits_for = name.clone().filter(|n| Some(n) != entry.source.as_ref() && sources.iter().any(|s| s.name == *n)),
                _ => {}
            }
            self.tell(board);
        };
        let on_open = |s: UnixStream| {
            let mut board = self.lock();
            board.pull = Some(s);
            if board.entry(job).is_some_and(|e| e.is_cancelled || e.gives_way) {
                board.end_pull();
            }
        };
        let word = self.halves.ask(&Task::Pull(ask.clone()), &on_word, &on_open);
        self.lock().pull = None;
        // Ended as a cancel ends it, and what was fetched is cleaned as then.
        if is_full.get() {
            return failed(Reason::NoRoom);
        }
        match word {
            Word::Pulled(parts) if parts.is_empty() => JobStep::Done { changed: false, restart: false },
            Word::Pulled(parts) if is_of(ask, &parts, &sources) => self.install(job, Pulled { ask: ask.clone(), parts, when: now() }),
            Word::Failed(error, too_old) => JobStep::Failed { error, too_old },
            word => {
                rouge_peer::log!("rouge-apps: the first half of {ask:?} gave something else: {word:?}");
                failed(Reason::Failed)
            }
        }
    }

    /// The second half, unless somebody cancelled the job. From then on it is
    /// too late for that, which is why both are under one lock.
    fn install(&self, job: &str, pulled: Pulled) -> JobStep {
        let mut board = self.lock();
        match board.entry(job) {
            Some(entry) if !entry.is_cancelled => entry.step = JobStep::Installing,
            _ => return JobStep::Cancelled,
        }
        let parts = pulled.parts.clone();
        board.pulled = Some(pulled);
        let ask = board.pulled.as_ref().map(|p| p.ask.clone());
        self.save(&board);
        self.tell(board);
        // An install is only made of an app that is not there. An answer that
        // came after its removal, or to another source's app of this name, is
        // not for this one. Before the app is in place, so that it can have no
        // answer of its own yet.
        if let Some(Ask::Install { id, .. }) = ask {
            self.errand(&Errand::Forget(id));
        }
        match self.halves.ask(&Task::Place(parts), &|_| {}, &|_| {}) {
            Word::Placed { changed, restart } => {
                self.errand(&Errand::Reload);
                JobStep::Done { changed, restart }
            }
            Word::Failed(error, too_old) => JobStep::Failed { error, too_old },
            _ => failed(Reason::Failed),
        }
    }

    fn remove(&self, id: &str, installations: &std::collections::BTreeSet<String>) -> JobStep {
        let word = self.halves.ask(&Task::Remove { id: id.into(), installations: installations.clone() }, &|_| {}, &|_| {});
        self.forget(id, &word);
        match word {
            Word::Removed { .. } => {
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
        let (apps, shared) = match self.worker.answer(&Call::Newer, &|_| {}) {
            Said::Newer { apps, shared } => (apps, shared),
            Said::Failed(reason) => return Some(failed(reason)),
            _ => return Some(failed(Reason::Failed)),
        };
        // Looked at without the lock: it can take a while.
        let mut news: BTreeMap<String, Vec<String>> = apps.iter().map(|(id, _)| (id.clone(), vec![id.clone()])).collect();
        if !shared.is_empty() {
            news.insert(SHARED.into(), shared.clone());
        }
        let busy = self.busy(&news);
        let mut board = self.lock();
        let by = board.entry(job).filter(|e| !e.is_cancelled).map(|e| e.by);
        let Some(by) = by else { return Some(JobStep::Cancelled) };
        let is_own = by == By::Itself;
        if is_own {
            board.uses.extend(news.clone());
            board.held = news.into_iter().filter(|(key, _)| busy.contains(key)).collect();
            self.save_held(&board);
        }
        let is_free = |key: &str| !is_own || !busy.contains(key);
        let mut asks: Vec<(Ask, Option<String>)> = apps.into_iter().filter(|(id, _)| is_free(id)).map(|(id, source)| (Ask::Update { id, installations: None }, Some(source))).collect();
        // One that somebody asked for already is not asked for again.
        asks.retain(|(ask, _)| !board.entries.iter().any(|e| e.is_active() && e.ask.id() == ask.id()));
        if !shared.is_empty() && is_free(SHARED) {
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

    /// Which of these have to wait: something of theirs is in use and the
    /// person is at the computer. There is no end to that wait but these two:
    /// an app that is never closed, on a computer that never says that nobody
    /// uses it, is updated when the person asks (D540).
    fn busy(&self, news: &Held) -> BTreeSet<String> {
        if news.is_empty() {
            return BTreeSet::new();
        }
        let in_use = (self.in_use)();
        // What cannot be told to be free is in use.
        let is_taken = |uses: &[String]| in_use.as_ref().map_or(true, |all| uses.iter().any(|u| all.contains(u)));
        let busy: BTreeSet<String> = news.iter().filter(|(_, uses)| is_taken(uses)).map(|(key, _)| key.clone()).collect();
        // Asked only when it matters.
        if !busy.is_empty() && self.errand(&Errand::IsIdle) == Some(true) {
            return BTreeSet::new();
        }
        busy
    }

    /// Makes the jobs of the updates that waited and need no longer to. True
    /// while some still do.
    pub fn release(&self) -> bool {
        let held = self.lock().held.clone();
        if held.is_empty() {
            return false;
        }
        if self.setting().0 != Ok(Updates::On) || self.is_paused() {
            return true;
        }
        let busy = self.busy(&held);
        if busy.len() == held.len() || self.is_metered() {
            return true;
        }
        for (key, uses) in held.iter().filter(|(key, _)| !busy.contains(*key)) {
            // Taken off the list first: a job that is cut at once puts it back.
            // Not while updates are off.
            {
                let mut board = self.lock();
                board.uses.insert(key.clone(), uses.clone());
                if board.updates == Ok(Updates::On) {
                    board.held.remove(key);
                    self.save_held(&board);
                }
            }
            if key == SHARED {
                let mut board = self.lock();
                if board.updates == Ok(Updates::On) && !board.entries.iter().any(|e| e.is_active() && e.ask == Ask::Shared) {
                    self.add(&mut board, Ask::Shared, None, By::Itself, None);
                    self.save(&board);
                }
                self.tell(board);
            } else if let Err(why) = self.ask(Ask::Update { id: key.clone(), installations: None }, By::Itself) {
                rouge_peer::log!("rouge-apps: the update of {key} that waited is not made: {why:?}");
            }
            // Asked once, whatever came of it but a cut: the next round says
            // what still has something newer.
        }
        !self.lock().held.is_empty()
    }

    /// A part of an `UpdateAll` ended: it is as far as its parts are, and ends
    /// with the last of them.
    fn end_of_part(&self, board: &mut Board, job: &str) {
        let parts: Vec<&Entry> = board.entries.iter().filter(|e| e.parent.as_deref() == Some(job)).collect();
        let ended = parts.iter().filter(|e| !e.is_active()).count();
        let done: Vec<bool> = parts.iter().filter_map(|e| if let JobStep::Done { changed, restart } = e.step { Some(changed && restart) } else { None }).collect();
        let changed = parts.iter().any(|e| matches!(e.step, JobStep::Done { changed: true, .. }));
        // Of several reasons the first, but for the one that says to try again.
        let failures: Vec<JobStep> = parts.iter().map(|e| e.step).filter(|s| matches!(s, JobStep::Failed { .. })).collect();
        let failure = failures.iter().find(|s| matches!(s, JobStep::Failed { error: Reason::Offline, .. })).or(failures.first()).copied();
        let (is_over, percent) = (ended == parts.len(), (ended * 100 / parts.len().max(1)) as u32);
        let Some(entry) = board.entry(job).filter(|e| e.is_active()) else { return };
        if !is_over {
            entry.step = JobStep::Downloading { percent };
            return;
        }
        entry.end(match failure {
            _ if entry.is_cancelled => JobStep::Cancelled,
            Some(failure) if done.is_empty() => failure,
            // One that failed is in its own row.
            _ => JobStep::Done { changed, restart: done.contains(&true) },
        });
    }

    // ---- the service's own updates

    /// Once a day, unless the person turned them off, and not over a
    /// connection that costs.
    fn make_rounds(&self) {
        std::thread::sleep(FIRST_LOOK);
        loop {
            // Whether somebody is there is asked now and then, held or not:
            // sleep waits only for one who has been (src/hold.rs).
            if self.looked.lock().unwrap_or_else(PoisonError::into_inner).is_none_or(|at| at.elapsed() >= LOOK) {
                self.errand(&Errand::IsIdle);
            }
            self.make_round(now());
            std::thread::sleep(if self.release() { HELD_LOOK } else { LOOK });
        }
    }

    /// The person's account has these languages; none: the computer's holds. If
    /// they are others than the last time, Flatpak is to fetch them. With one
    /// that was not there a round is due at once: it fetches what the installed
    /// apps lack, by its own rules. Where those say no it stays due, over a
    /// restart too.
    pub fn fetch_languages(&self, chosen: Vec<String>, now: u64) {
        // One that cannot be read is written anew.
        let spoken: Spoken = state::load(&self.state, LANGUAGES, FILE_MAX).ok().flatten().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
        if spoken.chosen == chosen {
            return;
        }
        let is_new = chosen.iter().any(|l| !spoken.chosen.contains(l));
        let ours = match self.worker.answer(&Call::Speak { before: spoken.ours, now: chosen.clone() }, &|_| {}) {
            Said::Speaks(ours) => ours,
            said => return rouge_peer::log!("rouge-apps: the languages {chosen:?} are not fetched: {said:?}"),
        };
        {
            let _rounds = self.rounds.lock().unwrap_or_else(PoisonError::into_inner);
            // One that the person asked for may have asked the sources before.
            let is_asking = |board: &mut Board| board.entries.iter().any(|e| e.is_active() && e.ask == Ask::All);
            let mut board = self.changed.wait_while(self.lock(), is_asking).unwrap_or_else(PoisonError::into_inner);
            // Written down last: a service that dies before begins again.
            let save = |name: &str, what: Vec<u8>| state::save(&self.state, name, &what, FILE_MAX);
            let noted = serde_json::to_vec(&Spoken { chosen, ours }).unwrap_or_default();
            let due = if is_new { save(ROUND, b"0".into()) } else { Ok(()) };
            if let Err(e) = due.and_then(|()| save(LANGUAGES, noted)) {
                return rouge_peer::log!("rouge-apps: the languages are not written down: {e}");
            }
            if is_new {
                board.round = None;
            }
        }
        if is_new {
            self.make_round(now);
        }
    }

    /// Whether a round was begun.
    pub fn make_round(&self, now: u64) -> bool {
        let _rounds = self.rounds.lock().unwrap_or_else(PoisonError::into_inner);
        // One that cannot be read may be the person's no.
        if self.setting().0 != Ok(Updates::On) || self.is_paused() {
            return false;
        }
        let written: Option<u64> = state::load(&self.state, ROUND, 64).ok().flatten().and_then(|b| serde_json::from_slice(&b).ok());
        // One in the future is from a clock that was wrong.
        let last = [written, self.lock().round].into_iter().flatten().filter(|last| *last <= now).max();
        if last.is_some_and(|last| now - last < DAY.as_secs()) {
            return false;
        }
        if self.is_metered() {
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
        if matches!(end, JobStep::Failed { error: Reason::Offline, .. }) {
            board.cut = Some(Instant::now());
        } else {
            board.round = Some(now);
            drop(board);
            if let Err(e) = state::save(&self.state, ROUND, now.to_string().as_bytes(), 64) {
                rouge_peer::log!("rouge-apps: the round is not written down: {e}");
            }
        }
        true
    }
}

/// A job in the journal's words: its ids and source names are checked ones.
fn said_of(ask: &Ask, source: Option<&str>) -> String {
    let from = source.map(|s| format!(" from {s}")).unwrap_or_default();
    match ask {
        Ask::Install { id, .. } => format!("install {id}{from}"),
        Ask::Update { id, .. } => format!("update {id}{from}"),
        Ask::Remove { id, .. } => format!("remove {id}{from}"),
        Ask::Shared => "update what apps share".into(),
        Ask::All => "update all".into(),
    }
}

/// The bytes free for the person on the disk of `folder`.
fn room_at(folder: &std::path::Path) -> Option<u64> {
    // Of the nearest folder above one that is not there yet.
    let there = folder.ancestors().find(|f| f.exists())?;
    let path = std::ffi::CString::new(there.as_os_str().as_encoded_bytes()).ok()?;
    // SAFETY: a structure of numbers, which statvfs fills for a path.
    let mut stat: libc::statvfs = unsafe { std::mem::zeroed() };
    // SAFETY: a path that ends in zero and a structure that lives through the call.
    let is_read = unsafe { libc::statvfs(path.as_ptr(), &mut stat) } == 0;
    #[allow(clippy::unnecessary_cast)]
    is_read.then(|| (stat.f_bavail as u64).saturating_mul(stat.f_frsize as u64))
}

fn say_unread<T: Default>(name: &str, e: &dyn std::fmt::Display) -> T {
    rouge_peer::log!("rouge-apps: the file {name} of the service's own cannot be read: {e}");
    T::default()
}
