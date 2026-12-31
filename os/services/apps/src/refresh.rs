//! A source's catalogue being fetched. One at a time, whoever asks; a call
//! for a source that is being refreshed joins it. It goes on when the
//! callers leave.

use crate::wire::{Reason, Step};
use rouge_peer::state;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant, SystemTime};

/// A catalogue that is older than this is fetched by the service itself.
pub const OLD: Duration = Duration::from_secs(24 * 3600);
/// How long a source is left alone after it was tried, however that ended.
pub const PAUSE: Duration = Duration::from_secs(5 * 60);
/// In the state folder: why each source's catalogue is not there yet, for
/// `List`'s `catalogue_fetch` and the mark of the sources. The service writes
/// it, the processes that answer read it.
const NOTE: &str = "fetches";
const NOTE_MAX: usize = 4096;

/// The words by the source's name.
pub fn words(state: &Path) -> BTreeMap<String, String> {
    if state.as_os_str().is_empty() {
        return BTreeMap::new();
    }
    let note = state::load(state, NOTE, NOTE_MAX).ok().flatten();
    note.and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
}

/// How the last fetch of each source went, for as long as the service runs.
pub struct Fetches {
    state: PathBuf,
    /// The words, and of each source when it was last tried and why that did
    /// not work, if it did not.
    all: Mutex<(BTreeMap<String, String>, HashMap<String, (Instant, Option<Reason>)>)>,
    /// The sources that a call has asked for and that have not ended.
    asked: Mutex<HashSet<String>>,
}

impl Fetches {
    pub fn new(state: PathBuf) -> Fetches {
        let fetches = Fetches { state, all: Mutex::default(), asked: Mutex::default() };
        fetches.write(&BTreeMap::new());
        fetches
    }

    fn write(&self, words: &BTreeMap<String, String>) {
        let saved = serde_json::to_vec(words).map_err(|e| e.to_string()).and_then(|b| state::save(&self.state, NOTE, &b, NOTE_MAX).map_err(|e| e.to_string()));
        if let Err(e) = saved {
            rouge_peer::log!("rouge-apps: how the fetches went is not written down: {e}");
        }
    }

    /// Says of a source `fetching`, `offline`, `failed` or `metered`; None:
    /// nothing is to be said.
    pub fn say(&self, source: &str, word: Option<&str>) {
        self.put(&mut lock(&self.all).0, source, word);
    }

    fn put(&self, words: &mut BTreeMap<String, String>, source: &str, word: Option<&str>) {
        let changed = match word {
            Some(word) => words.insert(source.into(), word.into()).as_deref() != Some(word),
            None => words.remove(source).is_some(),
        };
        if changed {
            self.write(words);
        }
    }

    /// A call asks for the source: it is fetched also where nothing is
    /// fetched unasked.
    pub fn ask(&self, source: &str) {
        lock(&self.asked).insert(source.into());
    }

    pub fn is_asked(&self, source: &str) -> bool {
        lock(&self.asked).contains(source)
    }

    /// The one place that notes an attempt, whatever its end.
    pub fn ended(&self, source: &str, end: &Result<bool, Reason>) {
        lock(&self.asked).remove(source);
        let why = end.as_ref().err().copied();
        let mut all = lock(&self.all);
        all.1.insert(source.into(), (Instant::now(), why));
        self.put(&mut all.0, source, why.map(|why| if why == Reason::Offline { "offline" } else { "failed" }));
    }

    /// Why the last attempt of a source failed, or None for one that worked,
    /// while the source is left alone after it.
    pub fn lately(&self, source: &str) -> Option<Option<Reason>> {
        lock(&self.all).1.get(source).filter(|(when, _)| when.elapsed() < PAUSE).map(|(_, why)| *why)
    }

    /// As if the pause were over.
    #[cfg(test)]
    pub fn forget(&self) {
        lock(&self.all).1.clear();
    }
}

/// How long ago the source's catalogue was last fetched; None: the one here is
/// not this source's, or there is none.
pub fn age(account: &Path, source: &str, is_its: bool) -> Option<Duration> {
    let asked = account.join("appstream").join(source).join(crate::flatpak::arch()).join(".timestamp");
    let asked = std::fs::metadata(asked).ok()?.modified().ok()?;
    // One from the future is from a clock that was wrong.
    SystemTime::now().duration_since(asked).ok().filter(|_| is_its)
}

/// Where a refresh is: at a step (the last is Done), or failed.
pub type Now = Result<Step, Reason>;

pub struct Job {
    now: Mutex<Now>,
    changed: Condvar,
}

/// A lock whose holder panicked: what it holds is whole, each is set in one
/// go.
fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Job {
    fn set(&self, now: Now) {
        *lock(&self.now) = now;
        self.changed.notify_all();
    }

    /// The percent only goes up: the library counts each part anew.
    fn fetched(&self, percent: u32) {
        let before = match *lock(&self.now) {
            Ok(Step::Fetching { percent }) => percent,
            _ => 0,
        };
        self.set(Ok(Step::Fetching { percent: percent.min(100).max(before) }));
    }

    /// Where it is, as soon as that is not `seen`, or after `time`.
    pub fn wait(&self, seen: Option<Now>, time: Duration) -> Now {
        let now = lock(&self.now);
        *self.changed.wait_timeout_while(now, time, |now| Some(*now) == seen).unwrap_or_else(PoisonError::into_inner).0
    }
}

#[derive(Default)]
pub struct Refreshes {
    queue: Mutex<Queue>,
    next: Condvar,
}

/// In the order they were asked for.
#[derive(Default)]
struct Queue {
    jobs: HashMap<String, Arc<Job>>,
    /// The number the next one gets, and the one whose turn it is.
    given: u64,
    serving: u64,
}

impl Refreshes {
    /// The refresh of a source that is under way, or a new one. `work` gets
    /// what to call with each percent, and says whether the catalogue is
    /// another one.
    #[cfg(test)]
    pub fn join<W>(self: &Arc<Self>, source: &str, work: W) -> Result<Arc<Job>, std::io::Error>
    where
        W: FnOnce(&dyn Fn(u32)) -> Result<bool, Reason> + Send + 'static,
    {
        self.join_telling(source, || {}, work)
    }

    /// Whether a source's refresh runs or waits for its turn.
    pub fn is_under_way(&self, source: &str) -> bool {
        lock(&self.queue).jobs.contains_key(source)
    }

    /// `on_new` is run for a job that is made here, before its work begins: what
    /// it says is never of a job that has ended.
    pub fn join_telling<W>(self: &Arc<Self>, source: &str, on_new: impl FnOnce(), work: W) -> Result<Arc<Job>, std::io::Error>
    where
        W: FnOnce(&dyn Fn(u32)) -> Result<bool, Reason> + Send + 'static,
    {
        let mut queue = lock(&self.queue);
        if let Some(job) = queue.jobs.get(source) {
            return Ok(job.clone());
        }
        on_new();
        let number = queue.given;
        let first = if number == queue.serving { Step::Asking } else { Step::Waiting };
        let job = Arc::new(Job { now: Mutex::new(Ok(first)), changed: Condvar::new() });
        let (all, mine, name) = (self.clone(), job.clone(), source.to_string());
        std::thread::Builder::new().name("refresh".into()).spawn(move || {
            drop(all.next.wait_while(lock(&all.queue), |q| q.serving != number).unwrap_or_else(PoisonError::into_inner));
            mine.set(Ok(Step::Asking));
            let end = work(&|percent| mine.fetched(percent)).map(|changed| Step::Done { changed });
            let mut queue = lock(&all.queue);
            queue.jobs.remove(&name);
            queue.serving += 1;
            all.next.notify_all();
            drop(queue);
            mine.set(end);
        })?;
        queue.given += 1;
        queue.jobs.insert(source.to_string(), job.clone());
        Ok(job)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::mpsc;

    const LONG: Duration = Duration::from_secs(10);

    fn end(job: &Job) -> Now {
        let mut now = job.wait(None, LONG);
        while !matches!(now, Ok(Step::Done { .. }) | Err(_)) {
            now = job.wait(Some(now), LONG);
        }
        now
    }

    #[test]
    fn callers_share_one_refresh_and_the_next_waits() {
        let (all, runs) = (Arc::new(Refreshes::default()), Arc::new(AtomicUsize::new(0)));
        let (go, wait) = mpsc::channel::<u32>();
        let work = |runs: &Arc<AtomicUsize>| {
            let runs = runs.clone();
            move |on: &dyn Fn(u32)| {
                runs.fetch_add(1, Ordering::SeqCst);
                while let Ok(percent) = wait.recv() {
                    on(percent);
                }
                Ok(true)
            }
        };
        let a = all.join("a", work(&runs)).unwrap();
        assert_eq!(a.wait(None, LONG), Ok(Step::Asking));
        let again = all.join("a", |_| panic!("a second one")).unwrap();
        assert!(Arc::ptr_eq(&a, &again));
        let b = all.join("b", |_| Err(Reason::SourceDown)).unwrap();
        assert_eq!(b.wait(None, LONG), Ok(Step::Waiting));

        // The percent never goes down, and is never over 100.
        let mut seen = a.wait(None, LONG);
        for (sent, is) in [(30, 30), (50, 50), (120, 100)] {
            go.send(sent).unwrap();
            seen = a.wait(Some(seen), LONG);
            assert_eq!(seen, Ok(Step::Fetching { percent: is }));
        }
        go.send(2).unwrap();
        assert_eq!(a.wait(Some(seen), Duration::from_millis(200)), seen);
        assert_eq!(b.wait(None, LONG), Ok(Step::Waiting));

        drop(go);
        assert_eq!(end(&a), Ok(Step::Done { changed: true }));
        assert_eq!(end(&b), Err(Reason::SourceDown));
        assert_eq!(runs.load(Ordering::SeqCst), 1);
        // Over: the next call is a new one.
        assert_eq!(end(&all.join("a", |_| Ok(false)).unwrap()), Ok(Step::Done { changed: false }));
    }

    #[test]
    fn a_wait_ends_without_a_change() {
        let job = Job { now: Mutex::new(Ok(Step::Asking)), changed: Condvar::new() };
        assert_eq!(job.wait(Some(Ok(Step::Asking)), Duration::from_millis(20)), Ok(Step::Asking));
    }
}
