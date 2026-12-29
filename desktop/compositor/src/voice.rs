//! The words that the compositor itself has said aloud (T2603; kit/docs/proposals/speech-before-sign-in.md,
//! sections 2 and 5): at the locked screen, the sign-in screen and in setup, where no screen reader runs. The
//! voice is speech-dispatcher, spoken to in its own text protocol (SSIP) on its socket.
//!
//! - **Only there, and only with the reader on** (`Comp::voice_speaks_here`, reader_switch.rs). Elsewhere the
//!   socket is not opened.
//! - **Nothing waits for it.** One thread owns the socket. The compositor's side puts an order in a place for
//!   one and goes on: the newest wins.
//! - **Cancel** (`CANCEL self`) goes before each sentence, at Control alone, at a sleep, with another session
//!   in front, as the screen opens and as the reader is turned off.
//! - **An order has `LIMIT`** for all it does: the connection, and each thing written and answered. Then the
//!   connection is dropped. One that was there from before is tried once more, anew.
//! - **The other end is not trusted:** at the lock any program of the person's may have put it there. No more
//!   than `REPLY_MOST` bytes of an answer are read, only what the protocol's answers look like is taken, nothing
//!   that it says is kept or written to the log, and nothing is read between orders.
//! - **No words in the log**: one line, with no words, when it first fails.
//!
//! **Units.** In a person's session (the lock) the voice's socket unit is started before connecting, and nothing
//! else. Where nobody is signed in `TARGET` is started as the reader comes on and stopped as it goes off, after
//! the farewell was said (the voice's word for that, `END` or `CANCEL`), `FAREWELL` at most. The installer's
//! stick has no person's service manager: `STICK` in the environment of the setup's session, and of no other,
//! names the voice's socket, and `TARGET` is then the system's. One thread gives the orders, on one connection,
//! so a start that comes after a stop wins whenever their answers come. A unit that is not there: one line.

use std::{
    io::{self, ErrorKind, Read, Write},
    os::{
        fd::{AsRawFd, FromRawFd, OwnedFd},
        unix::{ffi::OsStrExt, net::UnixStream},
    },
    path::{Path, PathBuf},
    sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError},
    thread,
    time::{Duration, Instant},
};

use zbus::Connection;

use crate::state::Comp;

const LIMIT: Duration = Duration::from_secs(1);
/// Between two tries to connect to a unit that was just started.
const AGAIN: Duration = Duration::from_millis(20);
/// The longest answer that is read.
const REPLY_MOST: usize = 4096;
/// The longest sentence that is said.
const SAID_MOST: usize = 1000;
const UNIT: &str = "speech-dispatcher.socket";
const TARGET: &str = "rouge-voice.target";
/// Where the voice's socket is on the installer's stick. Read in the setup's session only: in a person's it
/// would let their environment choose whom the lock speaks to.
pub const STICK: &str = "ROUGE_VOICE_SOCKET";
/// How long the voice's units stay for the farewell.
const FAREWELL: Duration = Duration::from_secs(2);
/// Between two looks, in a farewell, at whether something newer is asked.
const LOOK: Duration = Duration::from_millis(50);
const SOCKET: &str = "speech-dispatcher/speechd.sock";

#[derive(Debug, PartialEq)]
enum Order {
    Say { text: String, lang: String },
    /// Stop what is said.
    Cancel,
    /// And leave.
    Close,
}

#[derive(Default)]
struct Next {
    order: Option<Order>,
    /// Whether `TARGET` is to run: where nobody is signed in, and the reader is on.
    runs: bool,
}

#[derive(Default)]
struct Slot {
    next: Mutex<Next>,
    more: Condvar,
}

impl Slot {
    fn lock(&self) -> MutexGuard<'_, Next> {
        self.next.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The newest wins; but to leave is more than to cancel. Both are put at once: a farewell is not taken
    /// without the word that the unit is to stop.
    fn put(&self, order: Option<Order>, runs: Option<bool>) {
        let mut next = self.lock();
        if let Some(order) = order
            && !(order == Order::Cancel && next.order == Some(Order::Close))
        {
            next.order = Some(order);
        }
        next.runs = runs.unwrap_or(next.runs);
        self.more.notify_one();
    }

    /// The next order, or none where only the unit is to move; and whether it is to run. `has_run`: as last
    /// ordered.
    fn take(&self, has_run: bool) -> (Option<Order>, bool) {
        let mut next = self.lock();
        while next.order.is_none() && next.runs == has_run {
            next = self.more.wait(next).unwrap_or_else(PoisonError::into_inner);
        }
        (next.order.take(), next.runs)
    }

    /// Something newer than a farewell is asked.
    fn has_more(&self) -> bool {
        let next = self.lock();
        next.order.is_some() || next.runs
    }
}

/// The compositor's side.
#[derive(Default)]
pub struct Voice {
    /// None until the first sentence or unit, and where there is no thread.
    slot: Option<Arc<Slot>>,
    /// The voice's socket on the installer's stick (`STICK`).
    stick: Option<PathBuf>,
}

impl Voice {
    /// The setup's session, and no other: the stick's socket, if its unit names one.
    pub fn is_setup(&mut self) {
        self.stick = std::env::var_os(STICK).filter(|path| !path.is_empty()).map(PathBuf::from);
    }

    /// `is_persons`: in a person's session, where the socket's unit is asked for.
    fn put(&mut self, order: Option<Order>, runs: Option<bool>, is_persons: bool) {
        if self.slot.is_none() && (matches!(order, Some(Order::Say { .. })) || runs == Some(true)) {
            self.slot = start(is_persons, self.stick.clone());
        }
        if let Some(slot) = &self.slot {
            slot.put(order, runs);
        }
    }
}

impl Comp {
    /// Whether this screen speaks for itself now: locked (the sign-in screen is), or nobody's (setup). Not
    /// behind another session.
    fn voice_speaks_here(&self) -> bool {
        let switch = &self.reader_switch;
        switch.is_enabled() && !self.is_behind() && (self.lock.is_shut() || switch.is_nobodys())
    }

    /// `text` in the language `lang`, if the reader is on and the screen is one that speaks. False: it is not.
    pub fn voice_say(&mut self, text: &str, lang: &str) -> bool {
        let is_said = self.reader_switch.is_on() && self.voice_speaks_here();
        if is_said && let Some(order) = say(text, lang) {
            self.voice.put(Some(order), None, !self.reader_switch.is_nobodys());
        }
        is_said
    }

    /// The reader was turned on or off. (English until the sentences of the screens come with their language.)
    pub fn voice_reader_moved(&mut self) {
        let (is_on, is_nobodys) = (self.reader_switch.is_on(), self.reader_switch.is_nobodys());
        let text = if is_on { "Screen reader on" } else { "Screen reader off" };
        let order = if self.voice_speaks_here() { say(text, "en") } else { None };
        self.voice.put(order, is_nobodys.then_some(is_on), !is_nobodys);
    }

    /// Stop what is said.
    pub fn voice_cancel(&mut self) {
        self.voice.put(Some(Order::Cancel), None, false);
    }

    /// The screen that spoke is left.
    pub fn voice_close(&mut self) {
        self.voice.put(Some(Order::Close), None, false);
    }
}

fn say(text: &str, lang: &str) -> Option<Order> {
    Some(Order::Say { text: clean(text)?, lang: language(lang).into() })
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

fn start(is_persons: bool, stick: Option<PathBuf>) -> Option<Arc<Slot>> {
    let is_systems = stick.is_some();
    let socket = stick.or_else(|| std::env::var_os("XDG_RUNTIME_DIR").map(|dir| PathBuf::from(dir).join(SOCKET)))?;
    let slot = Arc::new(Slot::default());
    let orders = slot.clone();
    let units = Units { is_systems, bus: None };
    let speaks = move || Speaker { socket, is_persons, units, link: None, is_started: false, is_told: false }.serve(&orders);
    match thread::Builder::new().name("voice".into()).spawn(speaks) {
        Ok(_) => Some(slot),
        Err(e) => {
            tracing::warn!("nothing is said aloud: no thread ({e})");
            None
        }
    }
}

/// The service manager: the person's, or on the stick the system's. One connection, so that its orders arrive
/// in the order they were given in.
struct Units {
    is_systems: bool,
    bus: Option<(tokio::runtime::Runtime, Connection)>,
}

impl Units {
    /// Err: the manager's name for what is wrong. Waited for `LIMIT` at most.
    fn order(&mut self, member: &str, unit: &str) -> Result<(), String> {
        let until = Instant::now() + LIMIT;
        let (runtime, bus) = match self.bus.take() {
            Some(there) => there,
            None => {
                let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build().map_err(|e| e.kind().to_string())?;
                let is_systems = self.is_systems;
                let connects = async move { if is_systems { Connection::system().await } else { Connection::session().await } };
                match runtime.block_on(async { tokio::time::timeout(LIMIT, connects).await }) {
                    Ok(Ok(bus)) => (runtime, bus),
                    _ => return Err("no bus".into()),
                }
            }
        };
        let order = async {
            let systemd = "org.freedesktop.systemd1";
            bus.call_method(Some(systemd), "/org/freedesktop/systemd1", Some("org.freedesktop.systemd1.Manager"), member, &(unit, "replace")).await
        };
        let done = runtime.block_on(async { tokio::time::timeout(until.saturating_duration_since(Instant::now()), order).await });
        let done = match done {
            Ok(Ok(_)) => Ok(()),
            Ok(Err(zbus::Error::MethodError(name, ..))) => Err(name.to_string()),
            Ok(Err(_)) => Err("no bus".into()),
            Err(_) => Err("no answer".into()),
        };
        // (One whose bus is gone is made anew.)
        if done.as_ref().err().is_none_or(|e| e != "no bus") {
            self.bus = Some((runtime, bus));
        }
        done
    }
}

/// The thread's side.
struct Speaker {
    socket: PathBuf,
    is_persons: bool,
    units: Units,
    link: Option<Link>,
    /// A unit was just started, and may not listen yet.
    is_started: bool,
    /// The log has the line for the failure that goes on.
    is_told: bool,
}

impl Speaker {
    fn serve(mut self, slot: &Slot) {
        let mut has_run = false;
        loop {
            let (order, runs) = slot.take(has_run);
            if runs && !has_run {
                has_run = true;
                match self.units.order("StartUnit", TARGET) {
                    Ok(()) => self.is_started = true,
                    Err(why) => self.tells(&format!("the voice's unit is not started: {why}")),
                }
            }
            let until = Instant::now() + LIMIT;
            match order {
                Some(Order::Say { text, lang }) => {
                    // The last thing said before the unit stops.
                    let farewell = (has_run && !runs).then(|| Instant::now() + FAREWELL);
                    let was_there = self.link.is_some();
                    let mut said = self.say(&text, &lang, farewell.is_some(), until);
                    // (The server may have ended since: its socket starts it again.)
                    if said.is_err() && was_there {
                        said = self.say(&text, &lang, farewell.is_some(), until);
                    }
                    match said {
                        Ok(after) => {
                            self.is_told = false;
                            if let Some(deadline) = farewell
                                && let Some(mut link) = self.link.take()
                            {
                                link.hears_the_end(after, deadline, slot);
                            }
                        }
                        Err(e) => self.tells(&format!("the voice does not say it: {}", e.kind())),
                    }
                }
                Some(Order::Cancel) => self.cancel(until),
                Some(Order::Close) => {
                    self.cancel(until);
                    self.link = None;
                }
                None if has_run && !runs => {
                    has_run = false;
                    self.is_started = false;
                    self.link = None;
                    // (One that is not there had its line as it was started.)
                    _ = self.units.order("StopUnit", TARGET);
                }
                None => {}
            }
        }
    }

    /// One line in the log for as long as it goes on failing.
    fn tells(&mut self, line: &str) {
        if !std::mem::replace(&mut self.is_told, true) {
            tracing::warn!("{line}");
        }
    }

    fn cancel(&mut self, until: Instant) {
        if let Some(link) = &mut self.link
            && link.ask(b"CANCEL self\r\n", until).is_err()
        {
            self.link = None;
        }
    }

    /// The connection is dropped at any failure. `is_farewell`: the voice is asked to say when it has ended;
    /// what came after its last answer is given back.
    fn say(&mut self, text: &str, lang: &str, is_farewell: bool, until: Instant) -> io::Result<Vec<u8>> {
        let mut link = match self.link.take() {
            Some(link) => link,
            None => self.connect(until)?,
        };
        link.ask(b"CANCEL self\r\n", until)?;
        // (A language that it does not have is no failure.)
        link.ask(format!("SET self LANGUAGE {lang}\r\n").as_bytes(), until)?;
        if is_farewell {
            link.ask(b"SET self NOTIFICATION END on\r\n", until)?;
            link.ask(b"SET self NOTIFICATION CANCEL on\r\n", until)?;
        }
        link.takes(b"SPEAK\r\n", until)?;
        let (is_yes, after) = link.answer(format!("{text}\r\n.\r\n").as_bytes(), until)?;
        if !is_yes || (!is_farewell && !after.is_empty()) {
            return Err(ErrorKind::InvalidData.into());
        }
        self.link = Some(link);
        Ok(after)
    }

    fn connect(&mut self, until: Instant) -> io::Result<Link> {
        let is_started = if self.is_persons { self.units.order("StartUnit", UNIT).is_ok() } else { self.is_started };
        let stream = loop {
            match connect(&self.socket, until) {
                Ok(stream) => break stream,
                // A unit that was just started may not listen yet.
                Err(e) if is_started && matches!(e.kind(), ErrorKind::NotFound | ErrorKind::ConnectionRefused) && Instant::now() + AGAIN < until => {
                    thread::sleep(AGAIN);
                }
                Err(e) => return Err(e),
            }
        };
        self.is_started = false;
        let mut link = Link { stream };
        link.takes(b"SET self CLIENT_NAME rouge:screen:main\r\n", until)?;
        Ok(link)
    }
}

/// How long is left, as a socket's limit takes it.
fn left(until: Instant) -> io::Result<Duration> {
    let left = until.saturating_duration_since(Instant::now());
    if left.is_zero() { Err(ErrorKind::TimedOut.into()) } else { Ok(left) }
}

/// A connection that is given up at `until`, also where nobody takes it: the standard library's has no limit,
/// and waits as long as the listener's line is full.
fn connect(path: &Path, until: Instant) -> io::Result<UnixStream> {
    let name = path.as_os_str().as_bytes();
    // SAFETY: all zeroes is an address of no family.
    let mut address: libc::sockaddr_un = unsafe { std::mem::zeroed() };
    address.sun_family = libc::AF_UNIX as libc::sa_family_t;
    if name.len() >= address.sun_path.len() {
        return Err(ErrorKind::InvalidInput.into());
    }
    for (to, from) in address.sun_path.iter_mut().zip(name) {
        *to = *from as libc::c_char;
    }
    // SAFETY: a plain libc call.
    let fd = unsafe { libc::socket(libc::AF_UNIX, libc::SOCK_STREAM | libc::SOCK_CLOEXEC, 0) };
    if fd < 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: a new descriptor, nobody else's.
    let stream = UnixStream::from(unsafe { OwnedFd::from_raw_fd(fd) });
    // (The limit of a write is the limit of a connect too.)
    stream.set_write_timeout(Some(left(until)?))?;
    // SAFETY: an address of the size given.
    let done = unsafe { libc::connect(stream.as_raw_fd(), (&raw const address).cast(), size_of::<libc::sockaddr_un>() as libc::socklen_t) };
    if done < 0 { Err(io::Error::last_os_error()) } else { Ok(stream) }
}

struct Link {
    stream: UnixStream,
}

impl Link {
    /// A request that has to be taken.
    fn takes(&mut self, request: &[u8], until: Instant) -> io::Result<()> {
        if self.ask(request, until)? { Ok(()) } else { Err(ErrorKind::InvalidData.into()) }
    }

    /// Writes it and reads the answer: whether it says yes. Nothing may follow it.
    fn ask(&mut self, request: &[u8], until: Instant) -> io::Result<bool> {
        match self.answer(request, until)? {
            (is_yes, after) if after.is_empty() => Ok(is_yes),
            _ => Err(ErrorKind::InvalidData.into()),
        }
    }

    /// The same, and what came after the answer.
    fn answer(&mut self, mut request: &[u8], until: Instant) -> io::Result<(bool, Vec<u8>)> {
        self.is_quiet()?;
        while !request.is_empty() {
            self.stream.set_write_timeout(Some(left(until)?))?;
            match self.stream.write(request)? {
                0 => return Err(ErrorKind::WriteZero.into()),
                n => request = &request[n..],
            }
        }
        let (mut answer, mut part) = (Vec::new(), [0; 512]);
        loop {
            self.stream.set_read_timeout(Some(left(until)?))?;
            let n = self.stream.read(&mut part)?;
            if n == 0 {
                return Err(ErrorKind::UnexpectedEof.into());
            }
            answer.extend_from_slice(&part[..n]);
            if answer.len() > REPLY_MOST {
                return Err(ErrorKind::InvalidData.into());
            }
            if let Some((is_yes, end)) = says_yes(&answer)? {
                return Ok((is_yes, answer.split_off(end)));
            }
        }
    }

    /// Reads until the voice says that the sentence ended or was cancelled (`702`, `703`), until `deadline`, until
    /// something newer is asked, or until the other end is gone or says too much.
    fn hears_the_end(&mut self, mut heard: Vec<u8>, deadline: Instant, slot: &Slot) {
        let is_end = |line: &[u8]| line.starts_with(b"702 ") || line.starts_with(b"703 ");
        let mut part = [0; 512];
        while !heard.split(|b| *b == b'\n').any(is_end) && heard.len() <= REPLY_MOST && !slot.has_more() {
            let Ok(left) = left(deadline) else { return };
            if self.stream.set_read_timeout(Some(left.min(LOOK))).is_err() {
                return;
            }
            match self.stream.read(&mut part) {
                Ok(0) => break,
                Ok(n) => heard.extend_from_slice(&part[..n]),
                Err(e) if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut | ErrorKind::Interrupted) => {}
                Err(_) => break,
            }
        }
    }

    /// Nothing is there that was not asked for.
    fn is_quiet(&self) -> io::Result<()> {
        let mut byte = 0u8;
        // SAFETY: one byte of room, and no wait.
        let n = unsafe { libc::recv(self.stream.as_raw_fd(), (&raw mut byte).cast(), 1, libc::MSG_PEEK | libc::MSG_DONTWAIT) };
        match n {
            0 => Err(ErrorKind::UnexpectedEof.into()),
            1.. => Err(ErrorKind::InvalidData.into()),
            _ => match io::Error::last_os_error() {
                e if e.kind() == ErrorKind::WouldBlock => Ok(()),
                e => Err(e),
            },
        }
    }
}

/// An answer is lines of three digits, `-` on each but the last, which has a space. Whether the first one says
/// yes, and where it ends. None: not whole yet.
fn says_yes(answer: &[u8]) -> io::Result<Option<(bool, usize)>> {
    let mut end = 0;
    for line in answer.split_inclusive(|b| *b == b'\n') {
        let Some(line) = line.strip_suffix(b"\n") else { break };
        end += line.len() + 1;
        let line = line.strip_suffix(b"\r").unwrap_or(line);
        let is_numbered = line.len() >= 4 && line[..3].iter().all(u8::is_ascii_digit);
        match line.get(3).filter(|_| is_numbered) {
            Some(b'-') => {}
            Some(b' ') => return Ok(Some((line[0] == b'2', end))),
            _ => return Err(ErrorKind::InvalidData.into()),
        }
    }
    Ok(None)
}

#[cfg(test)]
mod tests {
    use super::*;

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

    #[test]
    fn only_an_answer_of_the_protocol_is_taken() {
        let is = |a: &str| says_yes(a.as_bytes()).map_err(|e| e.kind());
        assert_eq!(is("230 OK RECEIVING DATA\r\n"), Ok(Some((true, 23))));
        assert_eq!(is("225-21\r\n225 OK\r\n"), Ok(Some((true, 16))));
        assert_eq!(is("514 ERR PARAMETER INVALID\r\n"), Ok(Some((false, 27))));
        // (What follows an answer is the caller's to refuse.)
        assert_eq!(is("230 OK\r\njunk\r\n"), Ok(Some((true, 8))));
        assert_eq!(is("230 OK"), Ok(None));
        assert_eq!(is("225-21\r\n"), Ok(None));
        for nonsense in ["\r\n", "hello\r\n", "20 OK\r\n", "junk\r\n230 OK\r\n", "2300 OK\r\n"] {
            assert_eq!(is(nonsense), Err(ErrorKind::InvalidData), "{nonsense:?}");
        }
    }

    #[test]
    fn the_newest_order_wins_and_to_leave_is_not_undone_by_a_cancel() {
        let slot = Slot::default();
        let say = |text: &str| Order::Say { text: text.into(), lang: "en".into() };
        let take = |slot: &Slot| slot.take(false).0;
        for order in [say("one"), say("two")] {
            slot.put(Some(order), None);
        }
        assert_eq!(take(&slot), Some(say("two")));
        slot.put(Some(say("three")), None);
        slot.put(Some(Order::Cancel), None);
        assert_eq!(take(&slot), Some(Order::Cancel));
        slot.put(Some(Order::Close), None);
        slot.put(Some(Order::Cancel), None);
        assert_eq!(take(&slot), Some(Order::Close));
        // The unit's wish is not lost to a newer order.
        slot.put(None, Some(true));
        slot.put(Some(say("four")), None);
        assert_eq!(slot.take(false), (Some(say("four")), true));
        assert!(slot.has_more());
        slot.put(None, Some(false));
        assert_eq!(slot.take(true), (None, false));
        assert!(!slot.has_more());
    }
}
