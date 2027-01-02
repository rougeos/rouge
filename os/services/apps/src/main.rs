//! rouge-apps: what the App Store knows about apps, and how it installs,
//! updates and removes them (os/docs/apps-service.md). A user unit, started by
//! its socket.
//!
//! It serves the person's own unsandboxed programs and Software in its
//! sandbox (callers.rs); nobody else.
//! Varlink, one call per connection. The accept path is rouge_peer::serve:
//! the caller is checked and takes a slot before anything of it is read. This
//! process reads the call and sends the answer; what is between them is done
//! by a process of its own for each call (worker.rs), but for the files of a
//! catalogue, which it hands out itself (catalogue.rs). What changes an app is a
//! job (jobs.rs), done in units beside this one (halves.rs), as is the
//! question of what an app gets on this computer (rules.rs) and what is asked
//! of the buses (bus.rs).

mod apps;
mod bus;
mod callers;
mod catalogue;
mod changed;
mod data;
mod description;
mod failure;
mod flatpak;
mod framework;
mod halves;
mod hold;
mod jobs;
mod kinds;
mod landlock;
mod languages;
mod links;
mod lock;
mod names;
mod open;
mod page;
mod permissions;
mod reasons;
mod records;
mod refresh;
mod reserved;
mod rules;
mod settings;
mod sources;
mod sweep;
#[cfg(test)]
mod tests;
mod wire;
mod worker;

use apps::Apps;
use callers::{Callers, Who};
use failure::is_offline;
use catalogue::Times;
use flatpak::Half;
use halves::Halves;
use jobs::Jobs;
use open::Marks;
use refresh::{Fetches, Refreshes, OLD};
use rouge_peer::{has_left, read_message, write_message, Caller, Slots};
use std::os::unix::fs::MetadataExt;
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};
use wire::{BadCall, By, Call, Empty, Reason, Started, Step, Updates};
use worker::{Limits, Said, Worker};

const READ_TIME: Duration = Duration::from_secs(10);
const WRITE_TIME: Duration = Duration::from_secs(5);
/// Only one person calls: as many connections for them as in all.
const CONNECTIONS: usize = 16;
/// A caller of `Refresh` or `Watch` with `more` hears something at least every ten
/// seconds: this, the second below and the write are less.
const REPEAT: Duration = Duration::from_secs(7);
/// How often the service looks by itself whether a catalogue is old.
const FETCH_LOOK: Duration = Duration::from_secs(600);

struct Service {
    worker: Arc<Worker>,
    refreshes: Arc<Refreshes>,
    /// How the last fetch of each source went.
    fetches: Arc<Fetches>,
    /// Whether the service fetches catalogues by itself: the tests that are
    /// not about that turn it off.
    is_fetching: bool,
    is_offline: fn() -> bool,
    jobs: Arc<Jobs>,
    callers: Callers,
    /// How many there are of `Watch`, which stays for as long as its caller.
    watches: AtomicUsize,
    /// The kinds of file that the installed apps bring, as far as read.
    kinds: kinds::Kinds,
    /// Of the apps that are open, for `Watch`.
    marks: Marks,
    /// Of the sources and their catalogues, for `Watch`.
    sources: Marks,
    /// Whose service this is.
    uid: u32,
    repeat: Duration,
    times: Times,
}

/// A line for the first of a kind and one in a hundred after it: what a
/// caller can cause for nothing does not fill the journal.
fn sparingly(count: &AtomicU64, what: &str) {
    let n = count.fetch_add(1, Ordering::Relaxed);
    if n.is_multiple_of(100) {
        rouge_peer::log!("rouge-apps: {what} ({} so far)", n + 1);
    }
}

impl Service {
    /// One checked caller holding a slot, on its own thread.
    fn handle(&self, mut s: UnixStream, c: Caller) {
        static REFUSED: AtomicU64 = AtomicU64::new(0);
        match self.who(&s, &c) {
            Some(who) => self.admit(&mut s, who),
            None => {
                sparingly(&REFUSED, &format!("uid {} ({}) refused", c.uid(), c.class()));
                let _ = write_message(&mut s, &wire::error(wire::INTERFACE, Reason::NotAllowed), WRITE_TIME);
            }
        }
    }

    /// Who of those that may call this is: a caller of the person whose
    /// service this is, and of no other account.
    fn who(&self, s: &UnixStream, c: &Caller) -> Option<Who> {
        (c.uid() == self.uid).then(|| self.callers.who(c.kind(), &|| rouge_peer::mounts_of(s))).flatten()
    }

    /// One that may call. Its place is taken before anything of it is read: one
    /// that says nothing holds it all the same.
    fn admit(&self, s: &mut UnixStream, who: Who) {
        static OVER: AtomicU64 = AtomicU64::new(0);
        match self.callers.room(who).calls.take() {
            Some(_seat) => self.answer(s, who),
            None => {
                sparingly(&OVER, "too many calls at once");
                let _ = write_message(s, &wire::error(wire::INTERFACE, Reason::Busy), WRITE_TIME);
            }
        }
    }

    /// Reads a call and answers it.
    fn answer(&self, s: &mut UnixStream, who: Who) {
        static UNREAD: AtomicU64 = AtomicU64::new(0);
        static BAD: AtomicU64 = AtomicU64::new(0);
        let message = match read_message(s, wire::CALL_MAX, READ_TIME) {
            Ok(m) => m,
            Err(e) => return sparingly(&UNREAD, &format!("no call ({e:?})")),
        };
        let (name, call) = wire::parse(&message);
        let result = match call {
            Ok(call) if !who.may(&call) => Err(Reason::NotAllowed),
            Ok(Call::Text(of)) => return self.text(s, name, who, &of),
            Ok(Call::Art { size, of }) => return self.art(s, name, who, size, &of),
            Ok(Call::Refresh { source, more }) => return self.refresh(s, name, who, source, more),
            Ok(Call::List) => {
                self.fetch_old();
                self.asked(&Call::List)
            }
            Ok(Call::Watch { more }) => return self.watch(s, name, who, more),
            Ok(Call::Change(ask)) => self.jobs.ask_of(ask, By::Person, who == Who::Software).and_then(|job| wire::answer(&Started { job }, false)),
            // Software is not told what the person allowed their other apps.
            Ok(Call::Access { id, .. }) if who == Who::Software => self.asked(&Call::Access { id, is_bare: true }),
            Ok(Call::Cancel { job }) => self.jobs.cancel(&job, who == Who::Software).and_then(|()| wire::answer(&Empty {}, false)),
            Ok(Call::Settings) => wire::answer(&self.jobs.setting(), false),
            Ok(Call::SetUpdates { on }) => {
                let updates = if on { Updates::On } else { Updates::Off };
                self.jobs.set_updates(updates, &|| !has_left(s)).and_then(|setting| wire::answer(&setting, false))
            }
            Ok(Call::FileKinds { languages }) => self.file_kinds(languages),
            Ok(call) => self.asked(&call),
            Err(BadCall::Malformed) => {
                sparingly(&BAD, "not a call");
                Err(Reason::BadRequest)
            }
            Err(BadCall::NoSuchInterface(interface)) => {
                sparingly(&BAD, "no such interface");
                Ok(wire::no_such_interface(&interface))
            }
            Err(BadCall::NoSuchMethod) => {
                sparingly(&BAD, "no such method");
                Ok(wire::no_such_method())
            }
        };
        let _ = write_message(s, &result.unwrap_or_else(|reason| wire::error(name, reason)), WRITE_TIME);
    }

    /// A call that a process of its own answers.
    fn asked(&self, call: &Call) -> Result<Vec<u8>, Reason> {
        match self.worker.answer(call, &|_| {}) {
            Said::Answer(answer) => Ok(answer.into_bytes()),
            Said::Failed(reason) => Err(reason),
            _ => Err(Reason::Failed),
        }
    }

    /// A process of its own lists what is installed; what the apps bring is
    /// read here, and kept.
    fn file_kinds(&self, languages: Vec<String>) -> Result<Vec<u8>, Reason> {
        match self.worker.answer(&Call::FileKinds { languages: languages.clone() }, &|_| {}) {
            Said::Builds(builds) => wire::answer(&self.kinds.answer(&self.worker.apps.helper, &builds, &languages)?, false),
            Said::Failed(reason) => Err(reason),
            _ => Err(Reason::Failed),
        }
    }

    /// The whole list of jobs and the marks of the open apps and of the
    /// sources, once, or with `more` each time that any is another one.
    fn watch(&self, s: &mut UnixStream, name: &str, who: Who, more: bool) {
        let Some(_seat) = self.callers.room(who).watches.take() else {
            return drop(write_message(s, &wire::error(name, Reason::Busy), WRITE_TIME));
        };
        // Nobody was looking: what was seen then may be long past.
        if self.watches.fetch_add(1, Ordering::SeqCst) == 0 {
            self.marks.forget();
            self.sources.forget();
        }
        let (mut seen, mut sent) = (None, Instant::now());
        loop {
            let mut now = self.jobs.list();
            (now.open_mark, now.sources_mark) = (self.marks.get(), self.sources.get());
            if seen.as_ref() != Some(&now) || sent.elapsed() >= self.repeat {
                let message = wire::answer(&now, more);
                let is_last = !more || message.is_err();
                (seen, sent) = (Some(now), Instant::now());
                if write_message(s, &message.unwrap_or_else(|reason| wire::error(name, reason)), WRITE_TIME).is_err() || is_last {
                    break;
                }
            }
            // Until a job says something, or a last look is old.
            let due = self.marks.due().min(self.sources.due());
            self.jobs.wait(due.max(Duration::from_millis(10)).min(Duration::from_secs(1)).min(self.repeat));
            if has_left(s) {
                break;
            }
        }
        self.watches.fetch_sub(1, Ordering::SeqCst);
    }

    /// The source's refresh: the one that runs, or a new one.
    fn start(&self, source: &str) -> Result<Arc<refresh::Job>, Reason> {
        let (worker, fetches, asked) = (self.worker.clone(), self.fetches.clone(), source.to_string());
        let (jobs, is_offline) = (self.jobs.clone(), self.is_offline);
        let work = move |on_percent: &dyn Fn(u32)| {
            // One of the service's own may have waited for its turn, and the
            // network be another one by now.
            if !fetches.is_asked(&asked) {
                if let Some(word) = jobs.is_metered().then_some("metered").or_else(|| is_offline().then_some("offline")) {
                    fetches.say(&asked, Some(word));
                    return Err(Reason::Offline);
                }
            }
            let end = match worker.answer(&Call::Refresh { source: asked.clone(), more: false }, on_percent) {
                Said::Done(changed) => Ok(changed),
                Said::Failed(reason) => Err(reason),
                _ => Err(Reason::Failed),
            };
            fetches.ended(&asked, &end);
            end
        };
        let told = || self.fetches.say(source, Some("fetching"));
        self.refreshes.join_telling(source, told, work).map_err(|e| {
            rouge_peer::log!("rouge-apps: Refresh {source}: {e}");
            self.fetches.ended(source, &Err(Reason::Failed));
            Reason::Failed
        })
    }

    /// Fetches in the background each catalogue that is missing or older than a
    /// day, of the sources that are on: nobody has to ask for it. Not offline,
    /// not over a connection that costs, and not right after it failed. `List`
    /// says which of these holds.
    fn fetch_old(&self) {
        if !self.is_fetching {
            return;
        }
        let apps = &self.worker.apps;
        let known = sources::of_image(&apps.folders);
        let look = changed::look(&apps.account, &apps.state, &known);
        for (known, seen) in known.iter().zip(look.sources) {
            let name = &known.name;
            if !seen.is_on {
                self.fetches.say(name, None);
                continue;
            }
            // What is said of one that is under way stays.
            if self.refreshes.is_under_way(name) {
                continue;
            }
            let word = match refresh::age(&apps.account, name, changed::is_its(&seen)) {
                Some(age) if age < OLD => None,
                _ => match self.fetches.lately(name) {
                    Some(Some(Reason::Offline)) => Some("offline"),
                    Some(Some(_)) => Some("failed"),
                    // It worked, and still tells no age: not again for now.
                    Some(None) => None,
                    None if self.jobs.is_metered() => Some("metered"),
                    None if (self.is_offline)() => Some("offline"),
                    None => {
                        // A failure is in the journal.
                        let _ = self.start(name);
                        continue;
                    }
                },
            };
            self.fetches.say(name, word);
        }
    }

    /// Starts or joins the refresh of a source, and follows it to its end or
    /// until the caller leaves. The refresh goes on without them.
    fn refresh(&self, s: &mut UnixStream, name: &str, who: Who, source: String, more: bool) {
        // Known at once, whatever is being refreshed now.
        let is_known = sources::of_image(&self.worker.apps.folders).iter().any(|k| k.name == source);
        // On Software's word a source is asked once in a while at most.
        if let (Who::Software, Some(last)) = (who, self.fetches.lately(&source)) {
            let done = last.map_or_else(|| wire::answer(&Step::Done { changed: false }, false), Err);
            return drop(write_message(s, &done.unwrap_or_else(|reason| wire::error(name, reason)), WRITE_TIME));
        }
        let started = if is_known {
            self.fetches.ask(&source);
            self.start(&source)
        } else {
            Err(Reason::UnknownSource)
        };
        let job = match started {
            Ok(job) => job,
            Err(reason) => return drop(write_message(s, &wire::error(name, reason), WRITE_TIME)),
        };
        let (mut seen, mut sent) = (None, Instant::now());
        loop {
            let now = job.wait(seen, Duration::from_secs(1).min(self.repeat));
            if has_left(s) {
                return;
            }
            let is_due = seen != Some(now) || sent.elapsed() >= self.repeat;
            seen = Some(now);
            let (message, is_last) = match now {
                Err(reason) => (Err(reason), true),
                Ok(step @ Step::Done { .. }) => (wire::answer(&step, false), true),
                Ok(step) if more && is_due => (wire::answer(&step, true), false),
                Ok(_) => continue,
            };
            sent = Instant::now();
            let message = message.unwrap_or_else(|reason| wire::error(name, reason));
            if write_message(s, &message, WRITE_TIME).is_err() || is_last {
                return;
            }
        }
    }
}

fn die(what: &str, e: impl std::fmt::Display) -> ! {
    rouge_peer::log!("rouge-apps: {what}: {e}");
    std::process::exit(1)
}

fn main() -> std::process::ExitCode {
    let mut words = std::env::args_os();
    // The same program under the name that Settings starts (page.rs).
    if words.next().is_some_and(|this| std::path::Path::new(&this).file_name() == Some("settings-page".as_ref())) {
        return page::work(&words.collect::<Vec<_>>()).into();
    }
    // The build of the image's check of its apps' descriptions.
    if std::env::args_os().nth(1).is_some_and(|w| w == "--check-settings") {
        let wrong = description::check(&std::env::args_os().skip(2).map(PathBuf::from).collect::<Vec<_>>());
        wrong.iter().for_each(|sentence| rouge_peer::log!("{sentence}"));
        return u8::from(!wrong.is_empty()).into();
    }
    serve();
    std::process::ExitCode::SUCCESS
}

fn serve() {
    let folder = |variable: &str| {
        let folder = std::env::var_os(variable).map(PathBuf::from).filter(|p| p.is_absolute());
        folder.unwrap_or_else(|| die(variable, "it does not name a folder"))
    };
    let of_account = || Apps::of_account(folder("FLATPAK_USER_DIR"), &folder("XDG_RUNTIME_DIR").join("rouge-apps"));
    let uid = std::fs::metadata("/proc/self").unwrap_or_else(|e| die("/proc/self", e)).uid();
    match std::env::args().nth(1).as_deref() {
        // Before anything of the session (rouge-apps-sweep.service).
        Some("--sweep") => return sweep::work(folder("FLATPAK_USER_DIR")).unwrap_or_else(|e| die("the step at sign-in", e)),
        Some("--answer") => return worker::work().unwrap_or_else(|e| die("a worker", e)),
        Some("--rules") => return rules::work(uid, &folder("FLATPAK_USER_DIR")).unwrap_or_else(|e| die("rules", e)),
        Some("--pull") => return halves::work(uid, &of_account(), &folder("HOME"), Half::Pull).unwrap_or_else(|e| die("the first half", e)),
        Some("--place") => return halves::work(uid, &of_account(), &folder("HOME"), Half::Place).unwrap_or_else(|e| die("the second half", e)),
        Some("--bus") => return bus::work(uid).unwrap_or_else(|e| die("an errand", e)),
        _ => {}
    }
    let listener = rouge_peer::listen_activated().unwrap_or_else(|e| die("the socket", e));
    let sockets = folder("XDG_RUNTIME_DIR").join("rouge-apps");
    let state = rouge_peer::state::state_dir().unwrap_or_else(|e| die("the state folder", e));
    let program = std::env::current_exe().unwrap_or_else(|e| die("this program", e));
    let s = Duration::from_secs;
    let with_state = || Apps { state: state.clone(), ..of_account() };
    let sources = Marks::of_sources(with_state());
    let worker = Worker {
        program,
        apps: with_state(),
        // The page promises an answer to Look within 30 seconds, and the end
        // of a refresh two minutes after the source's last word.
        one: Limits { silence: s(28), total: s(28) },
        refresh: Limits { silence: s(120), total: s(3600) },
    };
    let worker = Arc::new(worker);
    // A first half may download some gigabytes over a slow line.
    let halves = Halves { pull: sockets.join("pull"), place: sockets.join("place"), limits: Limits { silence: s(300), total: s(12 * 3600) }, place_time: s(3700) };
    let own = state.clone();
    let jobs = Arc::new(Jobs::new(worker.clone(), halves, sockets.join("bus"), state));
    jobs.begin(uid).unwrap_or_else(|e| die("its threads", e));
    let callers = Callers::of_image();
    let fetches = Arc::new(Fetches::new(own));
    let service = Service { worker, refreshes: Arc::default(), fetches, is_fetching: true, is_offline, jobs, callers, kinds: kinds::Kinds::of_image(), watches: AtomicUsize::new(0), marks: Marks::of_session(), sources, uid, repeat: REPEAT, times: catalogue::TIMES };
    // The same once a day with nobody reading, where the updates are on.
    let service = Arc::new(service);
    let daily = service.clone();
    std::thread::Builder::new()
        .name("catalogues".into())
        .spawn(move || loop {
            std::thread::sleep(FETCH_LOOK);
            if daily.jobs.setting().0 == Ok(Updates::On) {
                daily.fetch_old();
            }
        })
        .unwrap_or_else(|e| die("its threads", e));
    let e = rouge_peer::serve(&listener, &Slots::new(CONNECTIONS, CONNECTIONS), wire::error(wire::INTERFACE, Reason::NotAllowed), move |s, c| service.handle(s, c));
    die("accepting; stopping", e)
}
