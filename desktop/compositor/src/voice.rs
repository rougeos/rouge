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
//! In a person's session the voice's socket unit is started first, as nothing else may have. Where nobody is
//! signed in no unit is asked for: the base has to give that way.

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

use crate::{state::Comp, test_hooks::{self, Hook}};

const LIMIT: Duration = Duration::from_secs(1);
/// Between two tries to connect to a unit that was just started.
const AGAIN: Duration = Duration::from_millis(20);
/// The longest answer that is read.
const REPLY_MOST: usize = 4096;
/// The longest sentence that is said.
const SAID_MOST: usize = 1000;
const UNIT: &str = "speech-dispatcher.socket";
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
struct Slot {
    next: Mutex<Option<Order>>,
    more: Condvar,
}

impl Slot {
    fn lock(&self) -> MutexGuard<'_, Option<Order>> {
        self.next.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The newest wins; but to leave is more than to cancel.
    fn put(&self, order: Order) {
        let mut next = self.lock();
        if !(order == Order::Cancel && *next == Some(Order::Close)) {
            *next = Some(order);
        }
        self.more.notify_one();
    }

    fn take(&self) -> Order {
        let mut next = self.lock();
        loop {
            if let Some(order) = next.take() {
                return order;
            }
            next = self.more.wait(next).unwrap_or_else(PoisonError::into_inner);
        }
    }
}

/// The compositor's side.
#[derive(Default)]
pub struct Voice {
    /// None until the first sentence, and where there is no thread.
    slot: Option<Arc<Slot>>,
}

impl Voice {
    /// `is_persons`: in a person's session, where the socket's unit may be asked for.
    fn say(&mut self, text: &str, lang: &str, is_persons: bool) {
        let Some(text) = clean(text) else { return };
        if self.slot.is_none() {
            self.slot = start(is_persons);
        }
        if let Some(slot) = &self.slot {
            slot.put(Order::Say { text, lang: language(lang).into() });
        }
    }

    fn order(&self, order: Order) {
        if let Some(slot) = &self.slot {
            slot.put(order);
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
        if is_said {
            self.voice.say(text, lang, !self.reader_switch.is_nobodys());
        }
        is_said
    }

    /// The reader was turned on or off. (English until the sentences of the screens come with their language.)
    pub fn voice_says_reader(&mut self) {
        if self.voice_speaks_here() {
            let text = if self.reader_switch.is_on() { "Screen reader on" } else { "Screen reader off" };
            self.voice.say(text, "en", !self.reader_switch.is_nobodys());
        }
    }

    /// Stop what is said.
    pub fn voice_cancel(&self) {
        self.voice.order(Order::Cancel);
    }

    /// The screen that spoke is left.
    pub fn voice_close(&self) {
        self.voice.order(Order::Close);
    }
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

fn start(is_persons: bool) -> Option<Arc<Slot>> {
    let socket = test_hooks::var_os(Hook::Voice)
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("XDG_RUNTIME_DIR").map(|dir| PathBuf::from(dir).join(SOCKET)))?;
    let slot = Arc::new(Slot::default());
    let orders = slot.clone();
    let speaks = move || Speaker { socket, is_persons, link: None, is_told: false }.serve(&orders);
    match thread::Builder::new().name("voice".into()).spawn(speaks) {
        Ok(_) => Some(slot),
        Err(e) => {
            tracing::warn!("nothing is said aloud: no thread ({e})");
            None
        }
    }
}

/// The thread's side.
struct Speaker {
    socket: PathBuf,
    is_persons: bool,
    link: Option<Link>,
    /// The log has the line for the failure that goes on.
    is_told: bool,
}

impl Speaker {
    fn serve(mut self, slot: &Slot) {
        loop {
            let order = slot.take();
            let until = Instant::now() + LIMIT;
            match order {
                Order::Say { text, lang } => {
                    let was_there = self.link.is_some();
                    let mut said = self.say(&text, &lang, until);
                    // (The server may have ended since: its socket starts it again.)
                    if said.is_err() && was_there {
                        said = self.say(&text, &lang, until);
                    }
                    match said {
                        Ok(()) => self.is_told = false,
                        Err(e) if !std::mem::replace(&mut self.is_told, true) => {
                            tracing::warn!("the voice does not say it: {}", e.kind());
                        }
                        Err(_) => {}
                    }
                }
                Order::Cancel => self.cancel(until),
                Order::Close => {
                    self.cancel(until);
                    self.link = None;
                }
            }
        }
    }

    fn cancel(&mut self, until: Instant) {
        if let Some(link) = &mut self.link
            && link.ask(b"CANCEL self\r\n", until).is_err()
        {
            self.link = None;
        }
    }

    /// The connection is dropped at any failure.
    fn say(&mut self, text: &str, lang: &str, until: Instant) -> io::Result<()> {
        let mut link = match self.link.take() {
            Some(link) => link,
            None => self.connect(until)?,
        };
        link.ask(b"CANCEL self\r\n", until)?;
        // (A language that it does not have is no failure.)
        link.ask(format!("SET self LANGUAGE {lang}\r\n").as_bytes(), until)?;
        link.takes(b"SPEAK\r\n", until)?;
        link.takes(format!("{text}\r\n.\r\n").as_bytes(), until)?;
        self.link = Some(link);
        Ok(())
    }

    fn connect(&self, until: Instant) -> io::Result<Link> {
        let is_started = self.is_persons && starts_the_unit(until);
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
        let mut link = Link { stream };
        link.takes(b"SET self CLIENT_NAME rouge:screen:main\r\n", until)?;
        Ok(link)
    }
}

/// Asks the person's service manager for the socket's unit. Whether it took the order.
fn starts_the_unit(until: Instant) -> bool {
    let Ok(runtime) = tokio::runtime::Builder::new_current_thread().enable_all().build() else { return false };
    let order = async {
        let bus = Connection::session().await?;
        let systemd = "org.freedesktop.systemd1";
        bus.call_method(Some(systemd), "/org/freedesktop/systemd1", Some("org.freedesktop.systemd1.Manager"), "StartUnit", &(UNIT, "replace")).await?;
        zbus::Result::Ok(())
    };
    let left = until.saturating_duration_since(Instant::now());
    runtime.block_on(async { matches!(tokio::time::timeout(left, order).await, Ok(Ok(()))) })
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

    /// Writes it and reads the answer: whether it says yes.
    fn ask(&mut self, mut request: &[u8], until: Instant) -> io::Result<bool> {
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
            if let Some(is_yes) = says_yes(&answer)? {
                return Ok(is_yes);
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

/// An answer is lines of three digits, `-` on each but the last, which has a space. None: not whole yet.
fn says_yes(answer: &[u8]) -> io::Result<Option<bool>> {
    let Some(whole) = answer.strip_suffix(b"\r\n") else { return Ok(None) };
    let mut lines = whole.split(|b| *b == b'\n').map(|l| l.strip_suffix(b"\r").unwrap_or(l)).peekable();
    while let Some(line) = lines.next() {
        let is_numbered = line.len() >= 4 && line[..3].iter().all(u8::is_ascii_digit);
        match line.get(3).filter(|_| is_numbered) {
            Some(b'-') => {}
            Some(b' ') if lines.peek().is_none() => return Ok(Some(line[0] == b'2')),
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
        assert_eq!(is("230 OK RECEIVING DATA\r\n"), Ok(Some(true)));
        assert_eq!(is("225-21\r\n225 OK\r\n"), Ok(Some(true)));
        assert_eq!(is("514 ERR PARAMETER INVALID\r\n"), Ok(Some(false)));
        assert_eq!(is("230 OK"), Ok(None));
        assert_eq!(is("225-21\r\n"), Ok(None));
        for nonsense in ["\r\n", "hello\r\n", "20 OK\r\n", "230 OK\r\n230 OK\r\n", "junk\r\n230 OK\r\n", "2300 OK\r\n"] {
            assert_eq!(is(nonsense), Err(ErrorKind::InvalidData), "{nonsense:?}");
        }
    }

    #[test]
    fn the_newest_order_wins_and_to_leave_is_not_undone_by_a_cancel() {
        let slot = Slot::default();
        let say = |text: &str| Order::Say { text: text.into(), lang: "en".into() };
        for order in [say("one"), say("two")] {
            slot.put(order);
        }
        assert_eq!(slot.take(), say("two"));
        slot.put(say("three"));
        slot.put(Order::Cancel);
        assert_eq!(slot.take(), Order::Cancel);
        slot.put(Order::Close);
        slot.put(Order::Cancel);
        assert_eq!(slot.take(), Order::Close);
    }
}
