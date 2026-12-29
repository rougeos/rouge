//! rouge-permissions: puts the questions about what an app may do to the
//! person, and tells the starts that wait for them (os/services/permissions/
//! README.md). A user unit, started by its socket. Varlink, one call a
//! connection.
//!
//! The accept path is rouge_peer::serve: the caller is checked and takes a
//! slot before anything of it is read. Only the person's own programs outside
//! a sandbox get further than that.

mod messages;
mod others;
mod questions;

use messages::{Call, Error, Kind, Maker, NameFrom, Now, Permission, Question, Said, Start};
use others::{About, Kept, Others};
use questions::{End, Questions, Times};
use rouge_peer::{read_message, write_message, ReadError, Slots};
use std::os::fd::AsRawFd;
use std::os::unix::fs::MetadataExt;
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::{Condvar, Mutex, MutexGuard};
use std::time::{Duration, Instant};

const READ_TIME: Duration = Duration::from_secs(10);
const WRITE_TIME: Duration = Duration::from_secs(5);
/// Only one person calls: as many connections for them as in all. Twice as
/// many threads serve them, made at the start; with the accepting one, 49,
/// which is TasksMax= in the unit.
const CONNECTIONS: usize = 24;
/// How many of them may be starts, which stay for as long as a question: what
/// is left is the dialog's.
const STARTS: usize = 16;
const TIMES: Times = Times { to_be_shown: Duration::from_secs(10), in_line: Duration::from_secs(120) };
/// A start hears something at least every ten seconds: this, the second in
/// which it is looked at and the write are less.
const REPEAT: Duration = Duration::from_secs(7);

struct Service {
    questions: Mutex<Questions>,
    changed: Condvar,
    others: Others,
    starts: AtomicUsize,
    repeat: Duration,
    /// Whose service this is.
    uid: u32,
}

/// One of the places for starts, given back when it is dropped.
struct Place<'a>(&'a AtomicUsize);

impl Place<'_> {
    fn take(starts: &AtomicUsize) -> Option<Place<'_>> {
        let place = Place(starts);
        (starts.fetch_add(1, Ordering::SeqCst) < STARTS).then_some(place)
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
    let is_open = |w: &&&str| start.words.iter().any(|s| s == *w) && (is_first || !kept.answered.iter().any(|a| a == *w));
    Need { is_first, words: messages::WORDS.iter().filter(is_open).map(|w| w.to_string()).collect() }
}

/// The question for a start, from who the app is from. Not known: nobody
/// confirmed it.
fn question(start: &Start, need: &Need, about: Option<About>) -> Question {
    let about = about.unwrap_or(About { name: None, name_from: None, title: None, maker: Maker::NotConfirmed, publisher: None, running: false });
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
        kind: if need.is_first { Kind::First } else { Kind::Update },
        id: start.app.clone(),
        name_from: about.name_from.filter(|_| about.name.is_some()).unwrap_or(NameFrom::App),
        name: about.name.unwrap_or_else(|| start.app.clone()),
        source: about.title.unwrap_or_default(),
        maker: about.maker,
        publisher: about.publisher.filter(|_| about.maker == Maker::Confirmed),
        risks,
        running: about.running,
        token: start.token.clone(),
        permissions: need.words.iter().map(|word| Permission { word: word.clone(), on: is_confirmed }).collect(),
    }
}

impl Service {
    fn questions(&self) -> MutexGuard<'_, Questions> {
        self.questions.lock().unwrap_or_else(|e| e.into_inner())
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
        let call = match read_message(s, messages::CALL_MAX, READ_TIME) {
            Ok(message) => messages::parse(&message),
            Err(ReadError::TooLong) => Err(Error::BadRequest),
            Err(_) => return,
        };
        let done = match call {
            Ok(Call::Watch { more: true }) => return self.watch(s),
            Ok(Call::Watch { more: false }) => {
                let reply = messages::watch_reply(self.questions().current(Instant::now()), false);
                return drop(write_message(s, &reply, WRITE_TIME));
            }
            Ok(Call::Start { start, more }) => return self.start(s, start, more),
            Ok(Call::Shown { number }) => self.questions().shown(&number, Instant::now()).then_some(()).ok_or(Error::Gone),
            Ok(Call::Close { number }) => self.questions().closed(&number, Instant::now()).then_some(()).ok_or(Error::Gone),
            Ok(Call::Answer { number, answers }) => self.keep(&number, &answers),
            Err(e) => Err(e),
        };
        self.changed.notify_all();
        let _ = write_message(s, &done.map_or_else(Error::reply, |()| messages::done()), WRITE_TIME);
    }

    /// The dialog: hears of the question to show, at once and at each change,
    /// until it leaves or another one takes its place.
    fn watch(&self, s: &mut UnixStream) {
        let mine = self.questions().watch(Instant::now());
        self.changed.notify_all();
        let mut told: Option<Option<String>> = None;
        loop {
            let (is_mine, question) = {
                let mut questions = self.questions();
                (questions.is_watching(mine), questions.current(Instant::now()).cloned())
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
            }
            self.wait(|q| !q.is_watching(mine) || told != Some(q.current(Instant::now()).map(|q| q.number.clone())));
        }
        self.questions().unwatch(mine, Instant::now());
        self.changed.notify_all();
    }

    /// Until something is so, a second at the most.
    fn wait(&self, mut is_so: impl FnMut(&mut Questions) -> bool) {
        drop(self.changed.wait_timeout_while(self.questions(), Duration::from_secs(1), |q| !is_so(q)));
    }

    /// Keeps the answer to the question that stands. A word that it does not
    /// name is a no.
    fn keep(&self, number: &str, answers: &[Said]) -> Result<(), Error> {
        let (start, question) = self.questions().answered(number, Instant::now()).ok_or(Error::Gone)?;
        let has = |word: &str| question.permissions.iter().any(|p| p.word == word);
        let result = if answers.iter().all(|a| has(&a.word)) {
            let said: Vec<Said> = question.permissions.iter().map(|p| Said { word: p.word.clone(), yes: answers.iter().any(|a| a.word == p.word && a.yes) }).collect();
            for word in said.iter().map(|s| &s.word).filter(|w| !answers.iter().any(|a| a.word == **w)) {
                rouge_peer::log!("rouge-permissions: {}: the dialog said nothing of {word}, which is a no", start.app);
            }
            self.others.save(&start.app, &said, &start.asked, &mut || true).map_err(|e| {
                rouge_peer::log!("rouge-permissions: {}: the answer is not kept: {e}", start.app);
                Error::Failed
            })
        } else {
            Err(Error::BadRequest)
        };
        self.questions().saved(number, result.is_ok(), Instant::now());
        result
    }

    fn start(&self, s: &mut UnixStream, start: Start, more: bool) {
        // Closed without a word: Flatpak tries again for ten seconds.
        let Some(_place) = Place::take(&self.starts) else { return };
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
                    let known = self.others.about(app, &mut || waiter.is_there());
                    about = Some(known.map_err(|e| rouge_peer::log!("rouge-permissions: {app}: who it is from is not known: {e}")).ok());
                    if !waiter.is_there() {
                        return None;
                    }
                    // That took its time.
                    continue;
                };
                // A risk is told once, at the first start.
                asked = Some(question(start, &needed, about.clone())).filter(|q| !q.permissions.is_empty() || (needed.is_first && !q.risks.is_empty()));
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
            return Some(match self.ask(start, question, answered, waiter)? {
                End::Overtaken => continue,
                End::Answered => Now::Go,
                End::Closed if needed.is_first => Now::Closed,
                End::Closed => Now::Go,
                End::TakenBack => nobody(&needed),
            });
        }
    }

    /// Puts a question to the person and waits for its end. `answered` is from
    /// before what is kept was read.
    fn ask(&self, start: &Start, question: Question, answered: u64, waiter: &mut Waiter) -> Option<End> {
        let Some(number) = self.questions().join(start, question, answered, Instant::now()) else { return Some(End::Overtaken) };
        self.changed.notify_all();
        let end = loop {
            if let Some(end) = self.questions().end(&number, Instant::now()) {
                break Some(end);
            }
            if !waiter.is_there() {
                break None;
            }
            self.wait(|q| q.end(&number, Instant::now()).is_some());
        };
        self.questions().leave(&number, Instant::now());
        self.changed.notify_all();
        rouge_peer::log!("rouge-permissions: {}: question {number}: {}", start.app, end.map_or("nobody waits any more".into(), |e| format!("{e:?}")));
        end
    }
}

/// Whether the other end is closed. One that only said it will send no more
/// is still there.
fn has_left(s: &UnixStream) -> bool {
    let mut p = libc::pollfd { fd: s.as_raw_fd(), events: 0, revents: 0 };
    // SAFETY: one pollfd, for a descriptor that is open; it does not wait.
    unsafe { libc::poll(&mut p, 1, 0) > 0 && p.revents & (libc::POLLHUP | libc::POLLERR) != 0 }
}

fn begin() -> Result<std::io::Error, String> {
    let text = |e: std::io::Error| e.to_string();
    let listener = rouge_peer::listen_activated().map_err(text)?;
    let folder = std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from).filter(|p| p.is_absolute()).ok_or("XDG_RUNTIME_DIR does not name a folder")?;
    let since = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_err(|e| e.to_string())?;
    let service = Service {
        questions: Mutex::new(Questions::new(TIMES, format!("{:x}", since.as_nanos()), Instant::now())),
        changed: Condvar::new(),
        others: Others { answers: "/run/rouge-answers/answers".into(), apps: folder.join("rouge-apps/apps") },
        starts: AtomicUsize::new(0),
        repeat: REPEAT,
        uid: std::fs::metadata("/proc/self").map_err(text)?.uid(),
    };
    Ok(rouge_peer::serve(&listener, &Slots::new(CONNECTIONS, CONNECTIONS), Error::NotAllowed.reply(), move |s, c| service.handle(s, c)))
}

fn main() {
    let e = begin().map_or_else(|e| e, |e| e.to_string());
    rouge_peer::log!("rouge-permissions: {e}");
    std::process::exit(1);
}

#[cfg(test)]
mod tests;
