//! rouge-permissions: puts the questions about what an app may do to the
//! person, tells the starts that wait for them, and knows who records now
//! (os/services/permissions/README.md). A user unit, started by its socket.
//! Varlink, one call a connection but for Tell.
//!
//! The accept path is rouge_peer::serve: the caller is checked and takes a
//! slot before anything of it is read. Only the person's own programs outside
//! a sandbox get further than that.

mod bell;
mod calls;
mod messages;
mod others;
mod questions;
mod uses;

use bell::Bell;
use calls::Calls;
use messages::{Call, Error, Folder, Kind, Level, Maker, NameFrom, Now, Permission, Question, Recording, Said, Start};
use others::{About, Kept, Others, While};
use questions::{End, For, Questions, Times};
use rouge_peer::{folder, has_left, write_message, ReadError, Slots};
use std::collections::BTreeMap;
use std::net::Shutdown;
#[cfg(test)]
use std::os::fd::AsRawFd;
use std::os::unix::fs::MetadataExt;
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};
use uses::{Program, Uses};

const READ_TIME: Duration = Duration::from_secs(10);
const WRITE_TIME: Duration = Duration::from_secs(5);
/// Only one person calls: as many connections for them as in all. Twice as
/// many threads serve them, made at the start; with the accepting one and the
/// one that asks about a word alone, 50, which is TasksMax= in the unit.
const CONNECTIONS: usize = 24;
/// How many of them may be starts, which stay for as long as a question, and
/// callers of Uses, which stay for ever: what is left is the dialog's and the
/// one caller's of Tell.
const STARTS: usize = 16;
const WATCHERS: usize = 3;
const TIMES: Times = Times { to_be_shown: Duration::from_secs(10), in_line: Duration::from_secs(120) };
/// A start hears something at least every ten seconds: this, the second in
/// which it is looked at and the write are less.
const REPEAT: Duration = Duration::from_secs(7);
/// An app that could not be asked about is looked at again after this.
const PUT_OFF: Duration = Duration::from_secs(30);

/// When an app was asked about alone, and from when on it may be again. Known
/// for as long as PUT_OFF.
struct Tried {
    at: Instant,
    again: Instant,
}

struct Service {
    questions: Mutex<Questions>,
    changed: Bell,
    others: Others,
    starts: AtomicUsize,
    uses: Mutex<Uses>,
    /// Of `uses`.
    told: Bell,
    /// The caller of Tell, by its number.
    teller: Mutex<Option<(u64, UnixStream)>>,
    watchers: AtomicUsize,
    repeat: Duration,
    put_off: Duration,
    /// Whose service this is.
    uid: u32,
}

/// One of so many places, given back when it is dropped.
struct Place<'a>(&'a AtomicUsize);

impl Place<'_> {
    fn take(taken: &AtomicUsize, most: usize) -> Option<Place<'_>> {
        let place = Place(taken);
        (taken.fetch_add(1, Ordering::SeqCst) < most).then_some(place)
    }
}

impl Drop for Place<'_> {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::SeqCst);
    }
}

/// The caller of Start: hears `waiting` for as long as it waits.
struct Waiter<'a> {
    s: &'a mut UnixStream,
    more: bool,
    repeat: Duration,
    told: Instant,
}

impl Waiter<'_> {
    /// False: it is gone.
    fn is_there(&mut self) -> bool {
        if has_left(self.s) {
            return false;
        }
        self.told.elapsed() < self.repeat || self.tell()
    }

    fn tell(&mut self) -> bool {
        self.told = Instant::now();
        !self.more || write_message(self.s, &messages::start_reply(Now::Waiting), WRITE_TIME).is_ok()
    }
}

/// What a start needs to be asked.
#[derive(Debug, PartialEq, Eq)]
struct Need {
    /// The person was never asked about this install of the app.
    is_first: bool,
    words: Vec<String>,
}

fn need(start: &Start, kept: &Kept) -> Need {
    // Only what was said about this install says something of it.
    let is_first = kept.installation.as_ref() != Some(&start.asked.installation);
    let (answered, yes): (&[String], &[String]) = if is_first { (&[], &[]) } else { (&kept.answered, &kept.yes) };
    let has = |all: &[String], w: &str| all.iter().any(|a| a == w);
    // A no to all the folders, from before they had words, stays one for each
    // of them. Once a folder has an answer of its own, a new one is asked.
    let is_no_to_all = has(answered, messages::FILES) && !answered.iter().any(|a| folder::parse(a).is_some());
    let are_all_given = has(yes, messages::FILES);
    let is_open_folder = |w: &str| {
        folder::parse(w).is_some_and(|(name, is_write)| {
            // Not one that another yes holds already.
            let is_held = yes.iter().filter_map(|y| folder::parse(y)).any(|(outer, may_write)| folder::holds(outer, name) && (may_write || !is_write));
            !is_no_to_all && !are_all_given && !is_held && !has(answered, w)
        })
    };
    // The folders in the place of `files`, in Flatpak's order.
    let folders = start.words.iter().filter(|w| is_open_folder(w)).cloned();
    let others = messages::WORDS.iter().filter(|w| has(&start.words, w) && !has(answered, w)).map(|w| w.to_string());
    Need { is_first, words: folders.chain(others).collect() }
}

/// The dialog's rows for these words: one row, `files`, for all the folders.
fn rows(words: &[String]) -> Vec<(String, Option<Vec<Folder>>)> {
    let folders: Vec<Folder> = words.iter().filter_map(|w| folder::parse(w)).map(|(name, is_write)| Folder { name: name.into(), level: if is_write { Level::Write } else { Level::Read } }).collect();
    let row = (!folders.is_empty()).then(|| (messages::FILES.to_string(), Some(folders)));
    row.into_iter().chain(words.iter().filter(|w| folder::parse(w).is_none()).map(|w| (w.clone(), None))).collect()
}

/// What is kept for one row's yes or no: its word, or one for each folder.
fn said_of(row: &Permission, yes: bool) -> Vec<Said> {
    match &row.folders {
        Some(folders) => folders.iter().map(|f| Said { word: format!("folder:{}:{}", if f.level == Level::Write { "rw" } else { "ro" }, f.name), yes }).collect(),
        None => vec![Said { word: row.word.clone(), yes }],
    }
}

/// The question about an app and these words, from who it is from. Not known:
/// nobody confirmed it.
fn question(kind: Kind, app: &str, words: &[String], token: Option<String>, about: Option<About>) -> Question {
    let nobody = About { name: None, name_from: None, title: None, maker: Maker::NotConfirmed, publisher: None, is_packaged_by_source: None, running: false, reasons: Vec::new() };
    let about = about.unwrap_or(nobody);
    let is_confirmed = about.maker != Maker::NotConfirmed;
    let mut risks = Vec::new();
    if !is_confirmed {
        risks.push("maker-not-confirmed");
    }
    // An app that comes with the image is ours and from no source.
    if about.title.is_none() && about.maker != Maker::Ours {
        risks.push("unknown-source");
    }
    Question {
        number: String::new(),
        kind,
        id: app.into(),
        name_from: about.name_from.filter(|_| about.name.is_some()).unwrap_or(NameFrom::App),
        name: about.name.unwrap_or_else(|| app.into()),
        source: about.title.unwrap_or_default(),
        maker: about.maker,
        publisher: about.publisher.filter(|_| about.maker == Maker::Confirmed),
        is_packaged_by_source: about.is_packaged_by_source,
        risks,
        running: about.running,
        token,
        permissions: rows(words)
            .into_iter()
            .map(|(word, folders)| Permission {
                on: kind != Kind::Alone && (word == messages::REAUTHENTICATION || (is_confirmed && word != messages::MICROPHONE)),
                reason: about.reasons.iter().find(|r| r.word == word).map(|r| r.text.clone()),
                word,
                folders,
            })
            .collect(),
    }
}

impl Service {
    fn questions(&self) -> MutexGuard<'_, Questions> {
        self.questions.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn uses(&self) -> MutexGuard<'_, Uses> {
        self.uses.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// One checked caller holding a slot, on its own thread.
    fn handle(&self, mut s: UnixStream, c: rouge_peer::Caller) {
        if !(c.is_user_unsandboxed() && c.uid() == self.uid) {
            static REFUSED: AtomicU64 = AtomicU64::new(0);
            let n = REFUSED.fetch_add(1, Ordering::Relaxed);
            if n.is_multiple_of(100) {
                rouge_peer::log!("rouge-permissions: uid {} ({}) refused ({} so far)", c.uid(), c.class(), n + 1);
            }
            let _ = write_message(&mut s, &Error::NotAllowed.reply(), WRITE_TIME);
            return;
        }
        self.answer(&mut s);
    }

    /// Reads a call and answers it. A caller that has gone, or reads too
    /// slowly, has no answer.
    fn answer(&self, s: &mut UnixStream) {
        let mut calls = Calls::new(s, READ_TIME);
        let call = match calls.first() {
            Ok(message) => messages::parse(&message),
            Err(ReadError::TooLong) => Err(Error::BadRequest),
            Err(_) => return,
        };
        if let Ok(Call::Tell(first)) = call {
            return self.tell(&mut calls, first);
        }
        let s = calls.s;
        let done = match call {
            Ok(Call::Watch { more: true }) => return self.watch(s),
            Ok(Call::Watch { more: false }) => {
                let reply = messages::watch_reply(self.questions().current(Instant::now()), false);
                return drop(write_message(s, &reply, WRITE_TIME));
            }
            Ok(Call::Start { start, more }) => return self.start(s, start, more),
            Ok(Call::Uses { more }) => return self.watch_uses(s, more),
            Ok(Call::Shown { number }) => self.questions().shown(&number, Instant::now()).then_some(()).ok_or(Error::Gone),
            Ok(Call::Close { number }) => {
                let alone = self.questions().alone(&number);
                match alone {
                    Some(word) => self.keep(&number, &[Said { word, yes: false }]),
                    None => self.questions().closed(&number, Instant::now()).then_some(()).ok_or(Error::Gone),
                }
            }
            Ok(Call::Answer { number, answers }) => self.keep(&number, &answers),
            Ok(Call::Tell(_)) => unreachable!("above"),
            Err(e) => Err(e),
        };
        self.changed.notify_all();
        let _ = write_message(s, &done.map_or_else(Error::reply, |()| messages::done()), WRITE_TIME);
    }

    /// The dialog: hears of the question to show, at once and at each change,
    /// until it leaves or another one takes its place.
    fn watch(&self, s: &mut UnixStream) {
        // Closed without a word: the dialog calls again.
        let Ok(mut ear) = self.changed.listen() else { return };
        let mine = self.questions().watch(Instant::now());
        self.changed.notify_all();
        let mut told: Option<Option<String>> = None;
        loop {
            let (is_mine, question, is_idle) = {
                let mut questions = self.questions();
                (questions.is_watching(mine), questions.current(Instant::now()).cloned(), questions.is_empty())
            };
            if !is_mine || has_left(s) {
                break;
            }
            let number = question.as_ref().map(|q| q.number.clone());
            if told.as_ref() != Some(&number) {
                if write_message(s, &messages::watch_reply(question.as_ref(), true), WRITE_TIME).is_err() {
                    break;
                }
                told = Some(number);
                // Its time may have ended while it was written.
                continue;
            }
            // A question has its times, which are looked at each second.
            // With none in line only a change or the caller can matter.
            ear.wait(s, (!is_idle).then(|| Instant::now() + Duration::from_secs(1)));
        }
        self.questions().unwatch(mine, Instant::now());
        self.changed.notify_all();
    }

    /// Until something is so, a second at the most.
    fn wait(&self, mut is_so: impl FnMut(&mut Questions) -> bool) {
        drop(self.changed.condvar.wait_timeout_while(self.questions(), Duration::from_secs(1), |q| !is_so(q)));
    }

    /// Keeps the answer to the question that stands. A word that it does not
    /// name is a no.
    fn keep(&self, number: &str, answers: &[Said]) -> Result<(), Error> {
        let (what, question) = self.questions().answered(number, Instant::now()).ok_or(Error::Gone)?;
        let app = what.app();
        let has = |word: &str| question.permissions.iter().any(|p| p.word == word);
        let result = if answers.iter().all(|a| has(&a.word)) {
            let said: Vec<Said> = question.permissions.iter().flat_map(|p| said_of(p, answers.iter().any(|a| a.word == p.word && a.yes))).collect();
            for word in question.permissions.iter().map(|p| &p.word).filter(|w| !answers.iter().any(|a| a.word == **w)) {
                rouge_peer::log!("rouge-permissions: {app}: the dialog said nothing of {word}, which is a no");
            }
            let is_kept = match &what {
                For::Start(start) => self.others.save(app, &said, &start.asked, &mut || true),
                For::Alone { .. } => said.iter().try_for_each(|said| self.others.save_alone(app, said)),
            };
            is_kept.map_err(|e| {
                rouge_peer::log!("rouge-permissions: {app}: the answer is not kept: {e}");
                Error::Failed
            })
        } else {
            Err(Error::BadRequest)
        };
        let end = match (&result, &what) {
            (Ok(()), _) => Some(End::Answered),
            // Nobody waits at the screen for this one: it comes again later.
            (Err(Error::Failed), For::Alone { .. }) => Some(End::Failed),
            _ => None,
        };
        self.questions().saved(number, end, Instant::now());
        result
    }

    fn start(&self, s: &mut UnixStream, start: Start, more: bool) {
        // Closed without a word: Flatpak tries again for ten seconds.
        let Some(_place) = Place::take(&self.starts, STARTS) else { return };
        let mut waiter = Waiter { s, more, repeat: self.repeat, told: Instant::now() };
        if waiter.tell() {
            if let Some(now) = self.may_start(&start, &mut waiter) {
                let _ = write_message(s, &messages::start_reply(now), WRITE_TIME);
            }
        }
    }

    /// Whether an app may start, once the person was asked what there is to
    /// ask. None: nobody waits for it any more.
    fn may_start(&self, start: &Start, waiter: &mut Waiter) -> Option<Now> {
        let app = &start.app;
        // One that was never asked about does not start without its answer: it
        // would run without what the person is about to allow.
        let nobody = |need: &Need| if need.is_first { Now::NobodyToAsk } else { Now::Go };
        let mut about = None;

        // Once more after each answer that came meanwhile: it may have been
        // about this app.
        loop {
            let answered = self.questions().answered_so_far();
            let needed = match self.others.kept(app, &mut || waiter.is_there()) {
                // An answer came while it was read: then again.
                Ok(_) if self.questions().answered_so_far() != answered => continue,
                Ok(kept) => need(start, &kept),
                Err(e) => {
                    // Flatpak asks rouge-answers itself after this: without an
                    // answer it gives nothing.
                    rouge_peer::log!("rouge-permissions: {app}: {e}");
                    return waiter.is_there().then_some(Now::Go);
                }
            };
            let mut asked = None;
            if needed.is_first || !needed.words.is_empty() {
                if !start.may_ask && !needed.words.is_empty() {
                    return Some(nobody(&needed));
                }
                let Some(about) = &about else {
                    about = Some(self.about(app, &mut || waiter.is_there()));
                    if !waiter.is_there() {
                        return None;
                    }
                    // That took its time.
                    continue;
                };
                // A risk is told once, at the first start.
                let kind = if needed.is_first { Kind::First } else { Kind::Update };
                asked = Some(question(kind, app, &needed.words, start.token.clone(), about.clone())).filter(|q| !q.permissions.is_empty() || (needed.is_first && !q.risks.is_empty()));
            }
            if !waiter.is_there() {
                return None;
            }
            let Some(question) = asked else {
                // The start hears that it waits. It is kept, whoever leaves.
                let mut tell = || {
                    waiter.is_there();
                    true
                };
                if let Err(e) = self.others.save(app, &[], &start.asked, &mut tell) {
                    rouge_peer::log!("rouge-permissions: {app}: that there was nothing to ask is not kept: {e}");
                }
                return Some(Now::Go);
            };
            if !start.may_ask {
                return Some(nobody(&needed));
            }
            return Some(match self.ask(&For::Start(start.clone()), question, answered, &mut || waiter.is_there())? {
                End::Overtaken => continue,
                End::Answered => Now::Go,
                End::Closed if needed.is_first => Now::Closed,
                End::Closed => Now::Go,
                End::TakenBack | End::Failed => nobody(&needed),
            });
        }
    }

    /// Who an app is from. None: that is not known.
    fn about(&self, app: &str, is_there: While) -> Option<About> {
        self.others.about(app, is_there).map_err(|e| rouge_peer::log!("rouge-permissions: {app}: who it is from is not known: {e}")).ok()
    }

    /// Puts a question to the person and waits for its end, for as long as
    /// somebody is there who wants it. `answered` is from before what is kept
    /// was read.
    fn ask(&self, what: &For, question: Question, answered: u64, is_there: While) -> Option<End> {
        let Some(number) = self.questions().join(what, question, answered, Instant::now()) else { return Some(End::Overtaken) };
        self.changed.notify_all();
        let end = loop {
            if let Some(end) = self.questions().end(&number, Instant::now()) {
                break Some(end);
            }
            if !is_there() {
                break None;
            }
            self.wait(|q| q.end(&number, Instant::now()).is_some());
        };
        self.questions().leave(&number, Instant::now());
        self.changed.notify_all();
        rouge_peer::log!("rouge-permissions: {}: question {number}: {}", what.app(), end.map_or("nobody waits any more".into(), |e| format!("{e:?}")));
        end
    }

    /// The rule beside the sound server: says what records, for as long as it
    /// runs, or until another one takes its place.
    fn tell(&self, calls: &mut Calls, first: Option<Recording>) {
        let Ok(end) = calls.s.try_clone() else { return };
        let mine = {
            let mut teller = self.teller.lock().unwrap_or_else(|e| e.into_inner());
            let mine = self.uses().begin(Instant::now());
            if let Some((_, old)) = teller.replace((mine, end)) {
                let _ = old.shutdown(Shutdown::Both);
            }
            mine
        };
        let mut said = Ok(Call::Tell(first));
        loop {
            let Ok(Call::Tell(recording)) = said else {
                rouge_peer::log!("rouge-permissions: who records is not known: the rule beside the sound server said what is no call");
                break;
            };
            if !self.uses().tell(mine, recording, Instant::now(), running_time()) {
                break;
            }
            self.told.notify_all();
            let Ok(call) = calls.next() else { break };
            said = messages::parse(&call);
        }
        self.uses().end(mine, Instant::now());
        self.told.notify_all();
        // The other half of its connection, with which it would seem open.
        self.teller.lock().unwrap_or_else(|e| e.into_inner()).take_if(|t| t.0 == mine);
    }

    /// The sign: hears who records, each change in its turn, for as long as
    /// that is known.
    fn watch_uses(&self, s: &mut UnixStream, more: bool) {
        let Some(_place) = Place::take(&self.watchers, WATCHERS) else { return };
        let mut ear = None;
        let mut uses = self.uses();
        let Some(teller) = uses.known() else { return };
        let mut last = None;
        while uses.known() == Some(teller) {
            let now = Instant::now();
            if let Some((number, list)) = uses.after(last, now) {
                drop(uses);
                if write_message(s, &messages::uses_reply(&list, more), WRITE_TIME).is_err() || !more {
                    return;
                }
                last = Some(number);
                uses = self.uses();
                continue;
            }
            if has_left(s) {
                return;
            }
            // The list changes by a tell, which rings, or at this time.
            let until = uses.next_change();
            // Made here: one that asks once never waits. Under the lock, so
            // that no ring is missed.
            let ear = match &mut ear {
                Some(ear) => ear,
                none => {
                    let Ok(ear) = self.told.listen() else { return };
                    none.insert(ear)
                }
            };
            drop(uses);
            ear.wait(s, until);
            uses = self.uses();
        }
    }

    /// Asks about a word alone, for one app after the other that waits for it.
    /// Does not end.
    fn ask_alone(&self) {
        let mut tried = BTreeMap::new();
        loop {
            let program = self.next_alone(&mut tried);
            let is_done = self.alone(&program);
            let at = Instant::now();
            tried.insert(program, Tried { at, again: if is_done { at } else { at + self.put_off } });
        }
    }

    /// Waits until it is time to ask for an app.
    fn next_alone(&self, tried: &mut BTreeMap<Program, Tried>) -> Program {
        let mut uses = self.uses();
        loop {
            let now = Instant::now();
            tried.retain(|_, t| now < t.at + self.put_off);
            uses = match first_due(&uses.waiting(), tried, now) {
                Ok(program) => return program,
                Err(Some(at)) => self.told.condvar.wait_timeout(uses, at - now).unwrap_or_else(|e| e.into_inner()).0,
                Err(None) => self.told.condvar.wait(uses).unwrap_or_else(|e| e.into_inner()),
            };
        }
    }

    /// Asks the person about this word for this app. False: there is nothing to
    /// ask now, or it is not known; not to be tried again at once.
    fn alone(&self, program: &Program) -> bool {
        let Some(app) = &program.app else { return false };
        let mut is_there = || self.uses().is_waiting(program, Instant::now());
        let about = self.about(app, &mut is_there);
        loop {
            let answered = self.questions().answered_so_far();
            match self.others.kept(app, &mut is_there) {
                Ok(kept) if kept.open.contains(&program.word) => {}
                Ok(_) => return false,
                Err(e) => {
                    rouge_peer::log!("rouge-permissions: {app}: {e}");
                    return !is_there();
                }
            }
            let question = question(Kind::Alone, app, std::slice::from_ref(&program.word), None, about.clone());
            let what = For::Alone { app: app.clone(), word: program.word.clone() };
            match self.ask(&what, question, answered, &mut is_there) {
                Some(End::Overtaken) => continue,
                // The rule hears of an answer in a moment.
                Some(_) => return false,
                None => return true,
            }
        }
    }
}

/// Which of the apps that wait is asked about now. Of several, one that was not
/// asked about yet comes first, then the one where that is longest ago. Err:
/// none is yet, and when the next one will be.
fn first_due(waiting: &[(Program, Instant)], tried: &BTreeMap<Program, Tried>, now: Instant) -> Result<Program, Option<Instant>> {
    // Each with when it was asked about last, and when it may be now.
    let due = waiting.iter().map(|(p, came)| match tried.get(p) {
        Some(t) => (Some(t.at), t.again.max(*came), p),
        None => (None, *came, p),
    });
    match due.clone().filter(|(_, at, _)| *at <= now).min() {
        Some((.., program)) => Ok(program.clone()),
        None => Err(due.map(|(_, at, _)| at).min()),
    }
}

/// Whole seconds of the clock that runs through sleep.
fn running_time() -> i64 {
    let mut t = libc::timespec { tv_sec: 0, tv_nsec: 0 };
    // SAFETY: a timespec of ours; this clock is always there.
    unsafe { libc::clock_gettime(libc::CLOCK_BOOTTIME, &mut t) };
    t.tv_sec
}

fn begin() -> Result<std::io::Error, String> {
    let text = |e: std::io::Error| e.to_string();
    let listener = rouge_peer::listen_activated().map_err(text)?;
    let folder = std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from).filter(|p| p.is_absolute()).ok_or("XDG_RUNTIME_DIR does not name a folder")?;
    let since = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_err(|e| e.to_string())?;
    let service = Service {
        questions: Mutex::new(Questions::new(TIMES, format!("{:x}", since.as_nanos()), Instant::now())),
        changed: Bell::default(),
        others: Others { answers: "/run/rouge-answers/answers".into(), apps: folder.join("rouge-apps/apps") },
        starts: AtomicUsize::new(0),
        uses: Mutex::default(),
        told: Bell::default(),
        teller: Mutex::default(),
        watchers: AtomicUsize::new(0),
        repeat: REPEAT,
        put_off: PUT_OFF,
        uid: std::fs::metadata("/proc/self").map_err(text)?.uid(),
    };
    let service = Arc::new(service);
    let asks = service.clone();
    std::thread::Builder::new().name("alone".into()).spawn(move || asks.ask_alone()).map_err(text)?;
    Ok(rouge_peer::serve(&listener, &Slots::new(CONNECTIONS, CONNECTIONS), Error::NotAllowed.reply(), move |s, c| service.handle(s, c)))
}

fn main() {
    let e = begin().map_or_else(|e| e, |e| e.to_string());
    rouge_peer::log!("rouge-permissions: {e}");
    std::process::exit(1);
}

#[cfg(test)]
mod tests;
