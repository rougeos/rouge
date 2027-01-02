//! The engine's side, as far as it is the same for every engine: its end of the line, what has come
//! and is not done yet, what each page has open, and the count of the pictures it has lent.
//!
//! One thread reads, whatever the engine's own thread is busy with. So the program ends when its app
//! is gone, also while a page keeps the engine's thread for itself.
//!
//! **No page gets to a limit that ends the line**, or it would take every other page along. So an engine
//! says all it says through [`Served::say`], which makes it fit and stops each page by itself.

use std::collections::{HashMap, HashSet, VecDeque};
use std::io;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread::{Builder, sleep};

use kit_core::surface::Layer;

use crate::engine::{GRACE, POPUP};
use crate::folder::Folder;
use crate::line::message::{ADDRESS, CLIPPED, Message, NAME, Profile, TYPED, ToApp, ToEngine, WORDS, breaks, fitting, is_unseen, lets_go, written};
use crate::line::{End, Handle, LENT, Line, NUMBER, PAGES, PROFILES, Picture, Pixels, WAITING, WAITING_BYTES, Way};
use crate::program::at_most;

/// What a page may have open at once, of questions and of offers. The app takes twice as many.
pub const OPEN: usize = 8;
/// Offers and transfers together, across all profiles.
pub const DOWNLOADS: usize = 32;
/// How many events of a page may be on their way before the app has heard them, and how long those of all
/// pages may be together. It takes twice as many, and as much.
pub const UNHEARD: usize = 32;
pub const UNHEARD_BYTES: usize = WAITING_BYTES / 2;

/// What an engine puts in its hello when its pages run with no walls around them.
pub const OPEN_PAGES: &str = "open-pages";
/// With this in its hello, an engine takes where the system's momentum begins and ends
/// ([`kit_core::surface::WheelPhase`]). To one that does not say it, all of it goes as momentum that moves.
pub const MOMENTUM_ENDS: &str = "momentum-ends";
/// Said in the hello of an engine that takes [`ToEngine::Press`] and answers it.
pub const PRESSES: &str = "presses";

/// The engine's end of the line.
pub struct Served {
    /// Past every limit of a page's: for an engine that is to break one (the stand-in).
    pub line: Line<ToApp, ToEngine>,
    heard: Mutex<VecDeque<ToEngine>>,
    pages: Mutex<Pages>,
    software: AtomicBool,
    again: AtomicBool,
    takes_downloads: AtomicBool,
}

#[derive(Default)]
struct Pages {
    known: HashMap<u32, Unheard>,
    /// Open questions, and the page that asks.
    questions: HashMap<u64, u32>,
    /// Pages on offer, and the page that opened them.
    offers: HashMap<u32, u32>,
    /// Outstanding downloads outlive their pages, including ones the app has not heard yet.
    downloads: HashSet<u64>,
}

#[derive(Default)]
struct Unheard {
    /// Its profile, until the app closed it.
    profile: Option<Profile>,
    /// How long each event on its way is.
    sizes: VecDeque<usize>,
    /// The newest visit and the newest failure since the app fell behind.
    later: Vec<ToApp>,
}

/// Takes the line that the app gave this program, and reads from then on. Gives back the folder for the engine's
/// files too, which it removes at its end ([`Folder::remove`]). `wake` is called when something has come;
/// [`Served::hear`] gives it. The engine is to say its hello once it has started ([`Served::hello`]).
/// The last message is always [`ToEngine::End`]: the app asked for it, or is gone, or broke a rule. A
/// program that is still there [`GRACE`] after its app went is killed, with all that it started, or after twice
/// as long when its folder is not gone by then.
pub fn serve(wake: impl Fn() + Send + 'static) -> io::Result<(Arc<Served>, Folder)> {
    let served = Arc::new(Served::new(Line::new(Way::greet()?)));
    // The app says its own hello before anything else, and before this program was started.
    let Ok((ToEngine::Hello { number: NUMBER, folder, is_new, software, again, can }, _)) = served.line.next(&mut Vec::new()) else {
        // An app of another number is told which one this is.
        served.hello(vec![]);
        return Err(io::Error::other("no app of this number at the other end"));
    };
    served.takes_downloads.store(can.iter().any(|c| c == crate::line::message::DOWNLOADS), Ordering::Relaxed);
    served.software.store(software, Ordering::Relaxed);
    served.again.store(again, Ordering::Relaxed);
    let folder = Folder { path: folder, is_new };
    let (me, again) = (served.clone(), Folder { path: folder.path.clone(), is_new });
    Builder::new().name("line".into()).spawn(move || {
        me.read(&wake);
        me.keep(ToEngine::End);
        wake();
        sleep(GRACE);
        // A file in it may be held up. The program ends all the same.
        at_most(GRACE, "folder", move || again.remove());
        // SAFETY: a signal to the group that this program leads; without one there is no such group. Then the
        // program ends as it is: an abort may leave a file with all that a person's pages held.
        unsafe {
            libc::kill(-(std::process::id() as libc::pid_t), libc::SIGKILL);
            libc::_exit(1);
        }
    })?;
    Ok((served, folder))
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Served {
    pub(crate) fn new(line: Line<ToApp, ToEngine>) -> Served {
        Served { line, heard: Mutex::default(), pages: Mutex::default(), software: AtomicBool::new(false), again: AtomicBool::new(false), takes_downloads: AtomicBool::new(false) }
    }

    /// An engine can be newer than the app. Only send it downloads and nested offers it can take.
    pub fn takes_downloads(&self) -> bool {
        self.takes_downloads.load(Ordering::Relaxed)
    }

    /// The computer draws in software, as the app said in its hello.
    pub fn is_software(&self) -> bool {
        self.software.load(Ordering::Relaxed)
    }

    /// The engine before this one ended by itself soon after its start.
    pub fn is_again(&self) -> bool {
        self.again.load(Ordering::Relaxed)
    }

    /// Says that the engine has started, and what it can. Until then it has the time that a start may take, and
    /// from then on far less for each answer.
    pub fn hello(&self, can: Vec<String>) {
        self.line.send(ToApp::Hello { number: NUMBER, can }, vec![]).ok();
    }

    /// What has come since the last call.
    pub fn hear(&self) -> VecDeque<ToEngine> {
        let mut heard = std::mem::take(&mut *lock(&self.heard));
        let mut pages = lock(&self.pages);
        heard.retain(|message| pages.hear(message, &self.line));
        heard
    }

    /// Says it for a page, as far as the page may. False when it was not said: the engine then does what it
    /// does when the app refuses. No window opens, no download begins, and the answer to the question is no.
    pub fn say(&self, message: ToApp, files: Vec<Handle>) -> bool {
        let Some(message) = fit(message) else { return false };
        lock(&self.pages).say(message, files, &self.line)
    }

    /// The answer to a copy or a cut ([`ToEngine::Edit`]): what the page had selected, in parts. Of more than the
    /// app takes it is told so, and none of it.
    pub fn copied(&self, page: u32, ticket: u64, text: &str) {
        let say = |text: &str, more, too_long| self.say(ToApp::Copied { page, ticket, text: text.into(), more, too_long }, vec![]);
        if written(text) > CLIPPED {
            say("", false, true);
            return;
        }
        let mut rest = text;
        loop {
            let (part, after) = rest.split_at(fitting(rest, TYPED).len());
            rest = after;
            if !say(part, !rest.is_empty(), false) || rest.is_empty() {
                return;
            }
        }
    }

    fn read(&self, wake: &impl Fn()) {
        let mut buffer = Vec::new();
        while let Ok((message, _)) = self.line.next(&mut buffer) {
            // The app's own limit, for an engine whose thread is busy: no more than this is done late.
            if !self.keep(message) {
                self.line.end(End::Broken("too many messages wait"));
                return;
            }
            wake();
        }
    }

    /// Whether there was room for it.
    pub(crate) fn keep(&self, message: ToEngine) -> bool {
        let mut heard = lock(&self.heard);
        if heard.back_mut().is_some_and(|last| last.merge(&message)) {
            return true;
        }
        let older = heard.iter().position(|older| message.replaces(older));
        if let Some(at) = older {
            heard.remove(at);
        }
        // A person goes on while a page holds the engine's thread. What they do so far ahead is lost, and
        // the line is not ended for it.
        if heard.len() >= WAITING / 2 && matches!(&message, ToEngine::Input { input, .. } | ToEngine::Press { input, .. } if !lets_go(input)) {
            return true;
        }
        let has_room = heard.len() < WAITING || message == ToEngine::End;
        if has_room {
            let at = older.filter(|_| ToEngine::KEEPS_PLACE).unwrap_or(heard.len());
            heard.insert(at, message);
        }
        has_room
    }
}

impl Pages {
    fn say(&mut self, message: ToApp, files: Vec<Handle>, line: &Line<ToApp, ToEngine>) -> bool {
        if let ToApp::Downloaded { download, .. } = message {
            self.downloads.remove(&download);
        }
        let Some(page) = message.page() else { return line.send(message, files).is_ok() };
        let open = self.known.len();
        let bytes = message.event_bytes();
        let is_full = bytes > 0 && self.known.values().flat_map(|k| &k.sizes).sum::<usize>() + bytes > UNHEARD_BYTES;
        // After its last word nothing more is said of a page.
        let Some(known) = self.known.get_mut(&page) else { return false };
        if let ToApp::Closed { .. } = message {
            known.later.drain(..).for_each(|m| _ = line.send(m, vec![]));
            self.known.remove(&page);
            self.questions.retain(|_, p| *p != page);
            self.offers.remove(&page);
            let is_said = line.send(message, files).is_ok();
            self.say_later(line);
            return is_said;
        } else if message.is_event() {
            if is_full || known.sizes.len() >= UNHEARD {
                // Where it is now, and why it is not elsewhere, is worth telling later.
                let is_kept = matches!(message, ToApp::Visit { .. } | ToApp::LoadFailed { .. });
                if is_kept {
                    known.later.retain(|m| std::mem::discriminant(m) != std::mem::discriminant(&message));
                    known.later.push(message);
                }
                return is_kept;
            }
            match message {
                ToApp::Download { download, .. } => {
                    if self.downloads.len() >= DOWNLOADS {
                        return false;
                    }
                    self.downloads.insert(download);
                }
                ToApp::Question { question, .. } => {
                    if self.questions.values().filter(|p| **p == page).count() >= OPEN {
                        return false;
                    }
                    self.questions.insert(question, page);
                }
                ToApp::Offered { page: new, .. } => {
                    if open >= PAGES || self.offers.values().filter(|p| **p == page).count() >= OPEN {
                        return false;
                    }
                    self.offers.insert(new, page);
                }
                _ => {}
            }
            known.sizes.push_back(bytes);
            if let ToApp::Offered { page: new, opener, .. } = message {
                // The new page has its opener's.
                let profile = self.known.get(&opener).and_then(|o| o.profile.clone());
                self.known.insert(new, Unheard { profile, ..Unheard::default() });
            }
        }
        line.send(message, files).is_ok()
    }

    /// There is more room. Of every page, as another's long addresses may have been in its way.
    fn say_later(&mut self, line: &Line<ToApp, ToEngine>) {
        let later: Vec<ToApp> = self.known.values_mut().flat_map(|k| std::mem::take(&mut k.later)).collect();
        later.into_iter().for_each(|m| _ = self.say(m, vec![], line));
    }

    /// Whether the engine has something to do for it.
    fn hear(&mut self, message: &ToEngine, line: &Line<ToApp, ToEngine>) -> bool {
        match message {
            ToEngine::NewPage { page, profile, .. } => {
                self.known.insert(*page, Unheard { profile: Some(profile.clone()), ..Unheard::default() });
                // Twice what the app opens, as for its pages: one in order never gets here.
                if self.known.values().filter_map(|k| k.profile.as_ref()).collect::<HashSet<_>>().len() > 2 * PROFILES {
                    line.end(End::Broken("too many profiles"));
                    return false;
                }
            }
            ToEngine::Adopt { page, .. } => _ = self.offers.remove(page),
            ToEngine::Close { page } => {
                self.offers.remove(page);
                if let Some(known) = self.known.get_mut(page) {
                    known.profile = None;
                }
            }
            ToEngine::Answer { question, .. } => _ = self.questions.remove(question),
            ToEngine::Cancel { download } => _ = self.downloads.remove(download),
            ToEngine::Heard { page, count } => {
                if let Some(known) = self.known.get_mut(page) {
                    known.sizes.drain(..known.sizes.len().min(*count as usize));
                }
                self.say_later(line);
                return false;
            }
            _ => {}
        }
        true
    }
}

// ---------------------------------------------------------------------------------------------
// A page may write more than the line carries

/// What the line takes of it. `None` when nothing is left that is true: a part of who asks would be
/// somebody else.
fn fit(mut message: ToApp) -> Option<ToApp> {
    match &mut message {
        ToApp::State { address, title, .. } => {
            address.as_mut().map(shorten);
            cut(title);
        }
        ToApp::LoadFailed { address, reason, .. } => {
            shorten(address);
            cut(reason);
        }
        ToApp::Offered { address, .. } | ToApp::Visit { address, .. } => shorten(address),
        ToApp::Download { address, name, .. } => {
            shorten(address);
            *name = named(name);
        }
        _ => {}
    }
    message.check().is_ok().then_some(message)
}

fn cut(text: &mut String) {
    text.truncate(fitting(text, WORDS).len());
}

/// A name for a file out of what a page asked for. What cannot be seen is left out, so that the ending is the
/// one that is read, and of a name that is too long the ending stays.
fn named(asked: &str) -> String {
    let mut name: String = asked.chars().filter(|c| !is_unseen(*c)).map(|c| if breaks(c) { '_' } else { c }).collect();
    if name.len() > NAME {
        let ending = name.rfind('.').filter(|at| name.len() - at <= NAME / 4).map_or(String::new(), |at| name.split_off(at));
        name.truncate(name.floor_char_boundary(NAME - ending.len()));
        name += &ending;
    }
    if matches!(name.as_str(), "" | "." | "..") { "_".into() } else { name }
}

/// An address that is too long is told as far as it says whose it is: `https://a.example/`, or `data:`. A
/// part of it would look like one too, and lead elsewhere. Of one that says nothing of that it is empty.
pub fn shorten(address: &mut String) {
    if written(address) <= ADDRESS {
        return;
    }
    // What a page made itself, and whose it is stands inside.
    let (made, address_of) = address.strip_prefix("blob:").map_or(("", address.as_str()), |of| ("blob:", of));
    let (scheme, rest) = address_of.split_once(':').filter(|(scheme, _)| scheme.len() <= 32).unwrap_or_default();
    let host = rest.strip_prefix("//").and_then(|r| r.split(['/', '\\', '?', '#']).next());
    // Without the name and password that may stand before it, as those can look like a host.
    let host = host.and_then(|h| h.rsplit('@').next()).filter(|h| !h.is_empty() && h.len() <= WORDS);
    *address = match host {
        Some(host) => format!("{made}{scheme}://{host}/"),
        None if scheme.is_empty() => made.into(),
        None => format!("{made}{scheme}:"),
    };
}

/// The pictures of one page that are the app's now. An engine sends each one through it, so it never lends
/// more than the app takes.
#[derive(Default)]
pub struct Lender {
    lent: Vec<(Layer, u64)>,
    newest: u64,
    /// The layers that changed while all their pictures were lent.
    behind: Vec<Layer>,
}

impl Lender {
    /// Numbers a picture and sends it, `picture` giving what it is made of. In one go: the app takes them in
    /// their order only, and an engine may draw on more than one thread. False when it is not sent.
    pub fn send(&mut self, served: &Served, page: u32, layer: Layer, (width, height): (u32, u32), picture: impl FnOnce(u64) -> Option<(Pixels, Vec<Handle>)>) -> bool {
        let Some(number) = self.lend(layer, (width, height)) else { return false };
        let is_said = picture(number).is_some_and(|(pixels, files)| served.say(ToApp::Picture(Picture { page, layer, picture: number, width, height, pixels }), files));
        if !is_said {
            // Not on its way, so nobody will give it back.
            self.lent.retain(|(_, p)| *p != number);
        }
        is_said
    }

    /// The number for a picture that is about to be sent. `None` while the app has as many of this
    /// layer as it takes: then [`Lender::done`] says when to draw again. `None` also for a list of the
    /// page's that is larger than the app takes, which is then not shown.
    fn lend(&mut self, layer: Layer, (width, height): (u32, u32)) -> Option<u64> {
        if layer == Layer::Popup && width.max(height) > POPUP {
            return None;
        }
        if self.lent.iter().filter(|(l, _)| *l == layer).count() >= LENT {
            if !self.behind.contains(&layer) {
                self.behind.push(layer);
            }
            return None;
        }
        self.newest += 1;
        self.lent.push((layer, self.newest));
        Some(self.newest)
    }

    /// The app gave a picture back. The layer to draw again, when it changed meanwhile.
    pub fn done(&mut self, picture: u64) -> Option<Layer> {
        let at = self.lent.iter().position(|(_, p)| *p == picture)?;
        let (layer, _) = self.lent.remove(at);
        let behind = self.behind.iter().position(|l| *l == layer)?;
        Some(self.behind.remove(behind))
    }
}

#[cfg(test)]
#[path = "serve_tests.rs"]
mod tests;
