//! The words that the compositor itself has said aloud (T2603; kit/docs/proposals/speech-before-sign-in.md,
//! sections 2 and 5): at the locked screen, the sign-in screen and in setup, where no screen reader runs. The
//! voice is speech-dispatcher, spoken to in its own text protocol (SSIP) on its socket. What the thread does is
//! voice_machine.rs; here are the compositor's side, the socket and the service manager.
//!
//! - **Only there, and only with the reader on** (`Comp::voice_speaks_here`, reader_switch.rs), but for the
//!   farewell, whose connection stays `GRACE` at most, for it to be cancelled over.
//! - **Nothing waits for it.** The compositor leaves an order and goes on. Its thread never blocks on the
//!   socket, so a newer order is taken at once, whatever the voice does.
//! - **A sentence's text leaves only while its order is the newest**: it carries the order's number, which is
//!   looked at as it is written, under the lock that the orders are given under. A connection that is dropped
//!   takes its requests and no text: of a sentence a part of which has left, the rest and its closing dot stay.
//! - **What a person hears at worst:** the voice has taken a sentence within a second of the key, or within five
//!   where it had to be started first, or the sentence is given up (`LIMIT`, `COLD`); when it is heard is the
//!   voice's. A newer order sends `CANCEL`, and so does giving up a text that has left; a voice that keeps
//!   talking after it cannot be stopped from here.
//! - **The other end is not trusted:** at the lock any program of the person's may have put it there. No more
//!   than `REPLY_MOST` bytes of a reply are read, each request takes its one code and only once it has wholly
//!   left, and nothing that is said there is kept or written to the log.
//! - **No words in the log**: one line, with no words, when it first fails.
//!
//! **Units**, ordered by a second thread on one connection. In a person's session (the lock) the voice's socket
//! unit is asked for before connecting, and nothing else. Where nobody is signed in `TARGET` is wanted while the
//! reader is on and `GRACE` after; in the setup of a computer it stays once it was started, as the reader's own
//! thread orders it there too (reader_switch.rs). An order that fails or is not answered within a second is given again, `TRIES`
//! times in all and `PAUSE` apart, and anew at each change of the reader, never sooner than that: the manager
//! takes no more than five starts in ten seconds. It is given once more where the voice is gone
//! (voice_machine.rs), `PAUSE` after the one before at the soonest. If the compositor ends, the base's units stop the target.
//! On the installer's stick nothing is ordered of any service manager: `STICK` in the environment of the setup's
//! session, and of no other, names the voice's socket. Connecting there starts the sound server and the voice,
//! and they end a few seconds after the connection does.

use std::{
    collections::VecDeque,
    ffi::OsString,
    io::{self, ErrorKind, Read, Write},
    os::{
        fd::{AsRawFd, FromRawFd, OwnedFd},
        unix::{ffi::OsStrExt, net::UnixStream},
    },
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex, MutexGuard, PoisonError,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::{Duration, Instant},
};

use tokio::sync::watch;
use zbus::Connection;

use crate::{
    reader_words,
    test_hooks::{self, Hook},
    state::Comp,
    voice_machine::{Act, Input, LIMIT, Machine, Order, Place, REPLY_MOST, Said, reply},
};

/// The longest sentence that is said.
pub const SAID_MOST: usize = 1000;
const UNIT: &str = "speech-dispatcher.socket";
const TARGET: &str = "rouge-voice.target";
/// Where the voice's socket is on the installer's stick. Read in the setup's session only: in a person's it
/// would let their environment choose whom the lock speaks to.
const STICK: &str = "ROUGE_VOICE_SOCKET";
const SOCKET: &str = "speech-dispatcher/speechd.sock";
/// The target's orders: how often one is given until the manager takes it, and how long between.
const TRIES: u32 = 5;
const PAUSE: Duration = Duration::from_millis(2500);

/// The newest order that the thread has not taken, and how many were given.
#[derive(Default)]
struct Mail {
    given: u64,
    order: Option<Order>,
}

struct Post {
    mail: Mutex<Mail>,
    wake: UnixStream,
}

impl Post {
    fn mail(&self) -> MutexGuard<'_, Mail> {
        self.mail.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn give(&self, order: Order) {
        let mut mail = self.mail();
        mail.given += 1;
        let order = Order { number: mail.given, ..order };
        mail.order = Some(match mail.order.take() {
            Some(older) => order.after(older),
            None => order,
        });
        drop(mail);
        // (A full pipe has its wake in it already.)
        _ = (&self.wake).write(&[0]);
    }
}

/// The compositor's side.
#[derive(Default)]
pub struct Voice {
    /// None until something is to be said or started, and where there is no thread.
    post: Option<Arc<Post>>,
    /// The voice's socket on the installer's stick (`STICK`).
    stick: Option<PathBuf>,
    /// The setup of a computer: the voice's target stays once it was started.
    keeps_target: bool,
    /// The language of the last sentence of a screen's.
    lang: Option<String>,
}

impl Voice {
    /// What the sound's tool needs in its environment to find its server: on the stick the voice's own
    /// runtime folder, two above its socket (`STICK`), under both names (there the tool does not look
    /// under `XDG_RUNTIME_DIR` alone), and this session's everywhere else.
    pub fn sound_environment(&self) -> Vec<(&'static str, OsString)> {
        match &self.stick {
            Some(socket) => {
                let Some(folder) = socket.parent().and_then(Path::parent) else { return Vec::new() };
                ["XDG_RUNTIME_DIR", "PIPEWIRE_RUNTIME_DIR"].map(|name| (name, folder.into())).into()
            }
            None => std::env::var_os("XDG_RUNTIME_DIR").map(|folder| ("XDG_RUNTIME_DIR", folder)).into_iter().collect(),
        }
    }

    /// The setup's session, and no other: the stick's socket, if its unit names one.
    pub fn is_setup(&mut self) {
        self.keeps_target = true;
        self.stick = std::env::var_os(STICK).filter(|path| !path.is_empty()).map(PathBuf::from);
    }

    fn give(&mut self, order: Order, is_nobodys: bool) {
        if self.post.is_none() && (order.said.is_some() || (is_nobodys && order.is_on)) {
            self.post = start(is_nobodys, self.stick.clone(), self.keeps_target);
        }
        if let Some(post) = &self.post {
            post.give(order);
        }
    }
}

impl Comp {
    /// Whether this screen speaks for itself now: locked (the sign-in screen is), or nobody's (setup). Not
    /// behind another session.
    pub fn voice_speaks_here(&self) -> bool {
        let switch = &self.reader_switch;
        switch.is_enabled() && !self.is_behind() && (self.lock.is_shut() || switch.is_nobodys())
    }

    fn voice_order(&mut self, said: Option<Said>, leaves: bool, changed: bool) {
        let is_on = self.reader_switch.is_on();
        // (Its number is given as it is left for the thread.)
        let order = Order { number: 0, said, leaves, is_on, changed, was_on: is_on != changed, at: Instant::now() };
        self.voice.give(order, self.reader_switch.is_nobodys());
    }

    /// `text` in the language `lang`, if the reader is on and the screen is one that speaks. False: it is not.
    pub fn voice_say(&mut self, text: &str, lang: &str) -> bool {
        let is_said = self.reader_switch.is_on() && self.voice_speaks_here();
        if is_said && let Some(said) = said(text, lang) {
            self.voice.lang = Some(said.lang.clone());
            self.voice_order(Some(said), false, false);
        }
        is_said
    }

    /// The language of what has no sentence of a screen's: that of the last one, or else the computer's.
    pub fn voice_own_language(&self) -> String {
        self.voice.lang.clone().unwrap_or_else(|| reader_words::language(|name| std::env::var(name).ok()).into())
    }

    /// The reader was turned on or off, or, in a setup, given up.
    pub fn voice_reader_moved(&mut self) {
        // (What the drawing program says is of the screen from here on, which it is told to draw.)
        self.spoken_reader_moved();
        // A reader given up after it was said not to work: an order now would cut that sentence off.
        if self.reader_switch.is_given_up() && self.reader_switch.is_setup() && !self.reader_switch.takes_failed() {
            return;
        }
        let lang = self.voice_own_language();
        let words = reader_words::of(&lang);
        let text = match () {
            // (Not "on": there it takes many seconds, and the reader says so itself.)
            _ if self.reader_switch.is_on() && self.reader_switch.is_setup() => Some(words.starting),
            _ if self.reader_switch.is_on() => Some(words.on),
            _ if self.reader_switch.is_given_up() && self.reader_switch.is_setup() => Some(words.failed),
            _ => Some(words.off),
        };
        let said = text.filter(|_| self.voice_speaks_here()).and_then(|text| said(text, &lang));
        self.voice_order(said, false, true);
    }

    /// The reader is on from the start, as it was last left (reader_kept.rs): its voice is to be there, and
    /// nothing is said of it.
    pub fn voice_reader_remembered(&mut self) {
        self.voice_order(None, false, true);
    }

    /// The setup's reader was asked for and has not come.
    pub fn voice_reader_failed(&mut self) {
        let lang = self.voice_own_language();
        self.voice_say(reader_words::of(&lang).failed, &lang);
    }

    /// A figure of the volume keys. Where the reader is there, it is said only if nothing else is
    /// being said: it never cuts the reader off.
    pub fn voice_figure(&mut self, figure: u32, lang: &str) {
        let is_low = self.reader.is_up();
        if self.reader_switch.is_on()
            && self.voice_speaks_here()
            && let Some(said) = said(&figure.to_string(), lang)
        {
            self.voice_order(Some(Said { is_low, ..said }), false, false);
        }
    }

    /// Control alone: the thread is woken only where this screen speaks.
    pub fn voice_hush(&mut self) {
        if self.voice_speaks_here() {
            self.voice_cancel();
        }
    }

    /// Stop what is said.
    pub fn voice_cancel(&mut self) {
        self.voice_order(None, false, false);
    }

    /// The screen that spoke is left.
    pub fn voice_close(&mut self) {
        self.voice_order(None, true, false);
    }
}

fn said(text: &str, lang: &str) -> Option<Said> {
    Some(Said { text: clean(text)?, lang: language(lang).into(), is_low: false })
}

/// What may go into a request: one line, of `SAID_MOST` bytes at most, that does not end the text by itself.
fn clean(text: &str) -> Option<String> {
    let mut clean = String::new();
    for c in text.chars().map(|c| if c.is_control() { ' ' } else { c }) {
        if clean.len() + c.len_utf8() > SAID_MOST {
            break;
        }
        clean.push(c);
    }
    let clean = clean.trim();
    // (A line that is a dot alone ends the text; one that begins with a dot has it doubled.)
    let dot = if clean.starts_with('.') { "." } else { "" };
    (!clean.is_empty()).then(|| format!("{dot}{clean}"))
}

/// A language as the protocol takes it, or English.
fn language(lang: &str) -> &str {
    let is_one = (2..=16).contains(&lang.len()) && lang.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_');
    if is_one { lang } else { "en" }
}

fn start(is_nobodys: bool, stick: Option<PathBuf>, keeps_target: bool) -> Option<Arc<Post>> {
    let place = match (&stick, is_nobodys) {
        (Some(_), _) => Place::Stick,
        (None, true) => Place::Screen,
        (None, false) => Place::Person,
    };
    let socket = stick.or_else(|| std::env::var_os("XDG_RUNTIME_DIR").map(|dir| PathBuf::from(dir).join(SOCKET)))?;
    let started = || -> io::Result<Arc<Post>> {
        let (wake, woken) = UnixStream::pair()?;
        wake.set_nonblocking(true)?;
        woken.set_nonblocking(true)?;
        let post = Arc::new(Post { mail: Mutex::default(), wake });
        // Whether the target's orders fail: that has its line, and the voice that is then missing needs no other.
        let is_unit_failing = Arc::new(AtomicBool::new(false));
        let (units, wanted) = watch::channel(Wanted::default());
        // (On the stick there is nothing to order, and no thread that would.)
        if place != Place::Stick {
            let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build()?;
            let failing = is_unit_failing.clone();
            let units_run = move || {
                runtime.block_on(orders_units(wanted, &failing));
                // (Not waiting for what a bus that hangs still has under way.)
                runtime.shutdown_background();
            };
            thread::Builder::new().name("voice-unit".into()).spawn(units_run)?;
        }
        let now = Instant::now();
        let speaker = Speaker {
            post: post.clone(),
            woken,
            socket,
            units,
            is_unit_failing,
            is_told: false,
            machine: Machine::new(place, now).keeping_target(keeps_target),
            stream: None,
            read: Vec::new(),
            unsent: VecDeque::new(),
        };
        thread::Builder::new().name("voice".into()).spawn(move || speaker.serve())?;
        Ok(post)
    };
    started().inspect_err(|e| tracing::warn!("nothing is said aloud: no thread ({e})")).ok()
}

/// What the units' thread is asked. It is a state and no queue: however much is asked while an order waits for
/// its answer, there is one of each to give after it.
#[derive(Clone, Copy, Default)]
struct Wanted {
    /// Whether `TARGET` is to run, and how often that was said.
    target: bool,
    said: u64,
    /// How often it was asked for once more, its voice gone.
    again: u64,
    /// How often the voice's socket was asked for, in a person's session.
    sockets: u64,
}

async fn order(bus: &mut Option<Connection>, member: &str, unit: &str) -> Result<(), String> {
    let asks = async {
        if bus.is_none() {
            *bus = Some(Connection::session().await.map_err(|_| "no bus".to_owned())?);
        }
        let Some(bus) = bus else { return Err("no bus".into()) };
        let systemd = "org.freedesktop.systemd1";
        match bus.call_method(Some(systemd), "/org/freedesktop/systemd1", Some("org.freedesktop.systemd1.Manager"), member, &(unit, "replace")).await {
            Ok(_) => Ok(()),
            Err(zbus::Error::MethodError(name, ..)) => Err(name.to_string()),
            Err(_) => Err("no bus".into()),
        }
    };
    let done = tokio::time::timeout(LIMIT, asks).await.unwrap_or_else(|_| Err("no answer".into()));
    // (One whose bus is gone is made anew.)
    if done.as_ref().is_err_and(|e| e == "no bus") {
        *bus = None;
    }
    done
}

/// The one thread that gives the manager orders: what is wanted and what it took are two things.
async fn orders_units(mut wanted: watch::Receiver<Wanted>, is_failing: &AtomicBool) {
    let mut bus = None;
    // None: an order failed, and nothing is known.
    let (mut target, mut took, mut tries) = (false, Some(false), 0);
    let mut not_before = tokio::time::Instant::now();
    let mut ordered = None;
    let (mut said, mut again, mut sockets) = (0, 0, 0);
    loop {
        let pause = (took != Some(target) && tries < TRIES).then(|| not_before.saturating_duration_since(tokio::time::Instant::now()));
        let asked = match pause {
            None => Ok(wanted.changed().await),
            Some(pause) => tokio::time::timeout(pause, wanted.changed()).await,
        };
        match asked {
            Ok(Ok(())) => {
                let now = *wanted.borrow_and_update();
                if std::mem::replace(&mut said, now.said) != now.said {
                    (target, tries) = (now.target, 0);
                }
                // (Ordered though the manager took it before, and no sooner than after one that failed.)
                if std::mem::replace(&mut again, now.again) != now.again && target {
                    (took, tries) = (None, 0);
                    not_before = ordered.map_or(not_before, |at: tokio::time::Instant| not_before.max(at + PAUSE));
                }
                // (Its failure says nothing: the voice may run already, and if not, that has its line.)
                if std::mem::replace(&mut sockets, now.sockets) != now.sockets {
                    _ = order(&mut bus, "StartUnit", UNIT).await;
                }
            }
            Ok(Err(_)) => return,
            Err(_) => {
                let member = if target { "StartUnit" } else { "StopUnit" };
                // (The checks hold this thread back: the reader's own order of the target must do without it.)
                if let Some(late) = test_hooks::parsed(Hook::VoiceUnitDelayMs) {
                    tokio::time::sleep(Duration::from_millis(late)).await;
                }
                ordered = Some(tokio::time::Instant::now());
                match order(&mut bus, member, TARGET).await {
                    Ok(()) => {
                        (took, tries) = (Some(target), 0);
                        is_failing.store(false, Ordering::Relaxed);
                    }
                    // (There is nothing to stop.)
                    Err(why) if !target && why == "org.freedesktop.systemd1.NoSuchUnit" => {
                        (took, tries) = (Some(false), 0);
                        is_failing.store(false, Ordering::Relaxed);
                    }
                    Err(why) => {
                        (took, tries, not_before) = (None, tries + 1, tokio::time::Instant::now() + PAUSE);
                        if !is_failing.swap(true, Ordering::Relaxed) {
                            tracing::warn!("the voice's unit is not ordered: {why}");
                        }
                    }
                }
            }
        }
    }
}

/// The thread's side of the socket.
struct Speaker {
    post: Arc<Post>,
    woken: UnixStream,
    socket: PathBuf,
    units: watch::Sender<Wanted>,
    is_unit_failing: Arc<AtomicBool>,
    /// The log has the line for the failure that goes on.
    is_told: bool,
    machine: Machine,
    stream: Option<UnixStream>,
    /// Of a reply that is not whole yet.
    read: Vec<u8>,
    /// What has not left, and of a sentence's text the number of its order.
    unsent: VecDeque<(Vec<u8>, Option<u64>)>,
}

impl Speaker {
    fn serve(mut self) {
        loop {
            let wait = self.machine.wake().map_or(-1, |at| at.saturating_duration_since(Instant::now()).as_micros().div_ceil(1000) as i32);
            let writes = if self.unsent.is_empty() { 0 } else { libc::POLLOUT };
            let stream = self.stream.as_ref().map_or(-1, AsRawFd::as_raw_fd);
            let mut polls = [libc::pollfd { fd: self.woken.as_raw_fd(), events: libc::POLLIN, revents: 0 }, libc::pollfd { fd: stream, events: libc::POLLIN | writes, revents: 0 }];
            // SAFETY: two entries of a local array; a descriptor below 0 is passed over.
            unsafe { libc::poll(polls.as_mut_ptr(), 2, wait) };
            self.turn(polls[1].revents & (libc::POLLIN | libc::POLLHUP | libc::POLLERR) != 0);
        }
    }

    /// Once it has woken. `has_read`: the voice has something.
    fn turn(&mut self, has_read: bool) {
        // What the voice has said goes before what is asked next.
        if has_read {
            self.reads();
        }
        let mut wakes = [0; 64];
        _ = (&self.woken).read(&mut wakes);
        let order = self.post.mail().order.take();
        if let Some(order) = order {
            let unsent = !self.unsent.is_empty();
            self.run(Input::Order { order, unsent });
        }
        self.run(Input::Tick);
        self.writes(false);
    }

    /// The connection goes: what was still to be asked of it leaves, a `CANCEL` above all, and no sentence.
    fn drops(&mut self) {
        self.writes(true);
        self.stream = None;
        self.read.clear();
        self.unsent.clear();
    }

    fn run(&mut self, input: Input) {
        let mut inputs = VecDeque::from([input]);
        while let Some(input) = inputs.pop_front() {
            for act in self.machine.step(input, Instant::now()) {
                match act {
                    Act::Socket => self.units.send_modify(|wanted| wanted.sockets += 1),
                    Act::Connect => match connect(&self.socket) {
                        Ok(stream) => {
                            self.stream = Some(stream);
                            inputs.push_back(Input::Connected);
                        }
                        Err(e) => inputs.push_back(Input::NotConnected(e.kind())),
                    },
                    Act::Send { bytes, text_of } => self.unsent.push_back((bytes, text_of)),
                    Act::Drop => self.drops(),
                    Act::Target(is_wanted) => self.units.send_modify(|wanted| (wanted.target, wanted.said) = (is_wanted, wanted.said + 1)),
                    Act::Again => self.units.send_modify(|wanted| wanted.again += 1),
                    Act::Heard => self.is_told = false,
                    Act::Failed(kind) => {
                        if !self.is_unit_failing.load(Ordering::Relaxed) && !std::mem::replace(&mut self.is_told, true) {
                            tracing::warn!("the voice does not say it: {kind}");
                        }
                    }
                }
            }
        }
    }

    /// Writes what it can without waiting, in order. A sentence's text only while its order is the last given,
    /// and not at all where the connection goes (`is_leaving`); nothing after a text that stays.
    fn writes(&mut self, is_leaving: bool) {
        while let (Some(stream), Some((bytes, text_of))) = (&mut self.stream, self.unsent.front_mut()) {
            let mail = self.post.mail();
            if text_of.is_some_and(|number| is_leaving || number != mail.given) {
                return;
            }
            let written = stream.write(bytes);
            drop(mail);
            match written {
                Ok(n) if n == bytes.len() => _ = self.unsent.pop_front(),
                Ok(n) if n > 0 => _ = bytes.drain(..n),
                Err(e) if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::Interrupted) => return,
                // (The read tells that the other end is gone.)
                _ => return self.unsent.clear(),
            }
        }
    }

    fn reads(&mut self) {
        let Some(stream) = &mut self.stream else { return };
        let mut part = [0; 512];
        let room = part.len().min(REPLY_MOST - self.read.len());
        match stream.read(&mut part[..room]) {
            Ok(0) => return self.run(Input::Broken(ErrorKind::UnexpectedEof)),
            Ok(n) => self.read.extend_from_slice(&part[..n]),
            Err(e) if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::Interrupted) => return,
            Err(e) => return self.run(Input::Broken(e.kind())),
        }
        // (A connection that is dropped on the way takes what was read with it.)
        loop {
            match reply(&self.read) {
                Ok(Some((code, length))) => {
                    self.read.drain(..length);
                    self.run(Input::Reply { code, unsent: self.unsent.len() });
                }
                Ok(None) if self.read.len() < REPLY_MOST => return,
                _ => return self.run(Input::Broken(ErrorKind::InvalidData)),
            }
        }
    }
}

/// A connection that nothing waits for: where the listener's line is full it says so at once, where the standard
/// library's waits.
pub fn connect(path: &Path) -> io::Result<UnixStream> {
    let name = path.as_os_str().as_bytes();
    // SAFETY: all zeroes is an address of no family.
    let mut address: libc::sockaddr_un = unsafe { std::mem::zeroed() };
    address.sun_family = libc::AF_UNIX as libc::sa_family_t;
    // (An empty name, or one that begins with a zero, would be an abstract socket's.)
    if name.is_empty() || name.contains(&0) || name.len() >= address.sun_path.len() {
        return Err(ErrorKind::InvalidInput.into());
    }
    for (to, from) in address.sun_path.iter_mut().zip(name) {
        *to = *from as libc::c_char;
    }
    // SAFETY: a plain libc call.
    let fd = unsafe { libc::socket(libc::AF_UNIX, libc::SOCK_STREAM | libc::SOCK_CLOEXEC | libc::SOCK_NONBLOCK, 0) };
    if fd < 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: a new descriptor, nobody else's.
    let stream = UnixStream::from(unsafe { OwnedFd::from_raw_fd(fd) });
    // SAFETY: an address of the size given.
    let done = unsafe { libc::connect(stream.as_raw_fd(), (&raw const address).cast(), size_of::<libc::sockaddr_un>() as libc::socklen_t) };
    if done < 0 { Err(io::Error::last_os_error()) } else { Ok(stream) }
}

#[cfg(test)]
mod tests {
    use std::os::unix::net::UnixListener;

    use super::*;

    /// The thread's side with a voice at the other end of a real socket, turned by the test.
    struct Desk {
        speaker: Speaker,
        voice: UnixStream,
        heard: Vec<u8>,
        folder: PathBuf,
        _wanted: watch::Receiver<Wanted>,
    }

    impl Drop for Desk {
        fn drop(&mut self) {
            _ = std::fs::remove_dir_all(&self.folder);
        }
    }

    impl Desk {
        /// A sentence "old" asked for `ago`, and the requests answered up to `SPEAK`, whose answer is not given.
        fn at_speak(name: &str, ago: Duration) -> Desk {
            let folder = std::env::temp_dir().join(format!("voice-{name}-{}", std::process::id()));
            std::fs::create_dir(&folder).unwrap();
            let socket = folder.join("voice.sock");
            let listener = UnixListener::bind(&socket).unwrap();
            let (wake, woken) = UnixStream::pair().unwrap();
            wake.set_nonblocking(true).unwrap();
            woken.set_nonblocking(true).unwrap();
            let post = Arc::new(Post { mail: Mutex::default(), wake });
            let (units, wanted) = watch::channel(Wanted::default());
            let mut speaker = Speaker {
                post,
                woken,
                socket,
                units,
                is_unit_failing: Arc::default(),
                is_told: false,
                machine: Machine::new(Place::Person, Instant::now()),
                stream: None,
                read: Vec::new(),
                unsent: VecDeque::new(),
            };
            speaker.post.give(order(Some("old"), false, Instant::now() - ago));
            speaker.turn(false);
            let voice = listener.accept().unwrap().0;
            voice.set_nonblocking(true).unwrap();
            let mut desk = Desk { speaker, voice, heard: Vec::new(), folder, _wanted: wanted };
            for code in ["208", "213", "201"] {
                desk.answer(code);
                desk.speaker.turn(true);
            }
            desk.hears();
            assert!(desk.heard.ends_with(b"SPEAK\r\n"));
            desk
        }

        fn answer(&mut self, code: &str) {
            (&self.voice).write_all(format!("{code} OK\r\n").as_bytes()).unwrap();
        }

        fn hears(&mut self) {
            let mut part = [0; 512];
            while let Ok(n @ 1..) = (&self.voice).read(&mut part) {
                self.heard.extend_from_slice(&part[..n]);
            }
        }

        fn has_heard(&mut self, word: &str) -> bool {
            self.hears();
            self.heard.windows(word.len()).any(|w| w == word.as_bytes())
        }
    }

    fn order(text: Option<&str>, leaves: bool, at: Instant) -> Order {
        let said = text.map(|text| Said { text: text.into(), lang: "en".into(), is_low: false });
        Order { number: 0, said, leaves, is_on: true, changed: false, was_on: true, at }
    }

    /// The answer to `SPEAK` and a newer order in one turn: the old sentence does not leave.
    #[test]
    fn a_sentence_replaced_in_the_turn_that_queued_it_does_not_leave() {
        for (name, said, leaves) in [("cancel", None, false), ("newer", Some("newer"), false), ("leave", None, true)] {
            let mut desk = Desk::at_speak(name, Duration::ZERO);
            desk.answer("230");
            desk.speaker.post.give(order(said, leaves, Instant::now()));
            desk.speaker.turn(true);
            assert!(!desk.has_heard("old"), "{name}: {:?}", String::from_utf8_lossy(&desk.heard));
        }
        // (Without the newer order it does.)
        let mut desk = Desk::at_speak("kept", Duration::ZERO);
        desk.answer("230");
        desk.speaker.turn(true);
        assert!(desk.has_heard("old\r\n.\r\n"));
    }

    /// Two answers at once, the second to a text that is only queued: the connection ends.
    #[test]
    fn an_answer_to_a_text_that_has_not_left_ends_the_connection() {
        let mut desk = Desk::at_speak("early", Duration::ZERO);
        (&desk.voice).write_all(b"230 OK\r\n225 OK\r\n").unwrap();
        desk.speaker.turn(true);
        assert!(desk.speaker.stream.is_none() && !desk.has_heard("old"));
    }

    /// A connection that is dropped, a sentence given up with it among what it takes, lets no text go.
    #[test]
    fn a_connection_that_goes_takes_requests_and_no_text() {
        let mut desk = Desk::at_speak("given-up", Duration::ZERO);
        let number = Some(desk.speaker.post.mail().given);
        desk.hears();
        desk.heard.clear();
        desk.speaker.unsent.extend([(b"CANCEL self\r\n".to_vec(), None), (b"old\r\n.\r\n".to_vec(), number), (b"after\r\n".to_vec(), None)]);
        desk.speaker.drops();
        desk.hears();
        assert_eq!(String::from_utf8_lossy(&desk.heard), "CANCEL self\r\n");
        assert!(desk.speaker.stream.is_none() && desk.speaker.unsent.is_empty());
    }

    #[test]
    fn a_name_that_is_no_file_is_refused() {
        for name in [&b""[..], b"\0rouge", b"a\0b", &[b'a'; 200]] {
            let path = Path::new(std::ffi::OsStr::from_bytes(name));
            assert_eq!(connect(path).err().map(|e| e.kind()), Some(ErrorKind::InvalidInput), "{name:?}");
        }
    }

    #[test]
    fn a_sentence_cannot_end_the_text_or_add_a_request() {
        assert_eq!(clean("Password for Ann").as_deref(), Some("Password for Ann"));
        assert_eq!(clean("a\r\n.\r\nQUIT\r\n").as_deref(), Some("a  .  QUIT"));
        assert_eq!(clean(".").as_deref(), Some(".."));
        assert_eq!(clean(" \n "), None);
        assert!(clean(&"é".repeat(2000)).unwrap().len() <= SAID_MOST);
        for (lang, is) in [("de", "de"), ("pt-BR", "pt-BR"), ("zh_CN", "zh_CN"), ("e", "en"), ("de\r\nQUIT", "en"), ("", "en"), (&"a".repeat(17), "en")] {
            assert_eq!(language(lang), is, "{lang:?}");
        }
    }
}
