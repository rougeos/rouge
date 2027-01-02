//! The control's own part, apart from any engine and any renderer: what the app writes and in what
//! order, the thread that parses it, the replay, and what goes back to the program.
//!
//! **Output.** [`Terminal::write`] queues bytes and returns at once. A thread of the terminal's
//! own parses them, a slice at a time, so neither the app's thread nor the window's waits for a
//! flood. About [`HELD`] bytes are queued; past that, `write` gives a number that is told back
//! ([`News::Taken`]) once there is room. A pending write always settles: [`Terminal::reset`] and
//! [`Terminal::close`] tell every one at once and drop what was not yet parsed.
//!
//! **Replay.** From `reset` to [`Terminal::go_live`] the bytes are history. The boundary is by
//! order, not by time: each write is marked as it is queued, so one made before `go_live` is
//! replay even when it is parsed long after. The replay lasts until the last of them is parsed:
//! only then does anything go to the program.
//!
//! **The view's size** is told to the app at each change ([`News::Measured`]), so that it can
//! attach to its session with it; that sends nothing to the program. When the replay ends the
//! program is told the view's size only if the session did not say that same size last.
//!
//! **A reset** is in force at once: whoever takes the engine first after it makes it new, so
//! nothing of the session before is read, drawn or encoded afterwards.
//!
//! **Back to the program.** Input, answers and sizes go out one call at a time ([`News::Call`]),
//! each answered with [`Terminal::answered`]. An answer to a call that a `reset` or a `close` has
//! taken back is ignored.
//!
//! **A paste of several lines** into a program that has not asked for marked pastes would run line
//! by line. It is held, and the app is asked ([`News::ConfirmPaste`]); nothing of it goes out until
//! [`Terminal::answer_paste`] says so.
//!
//! **Without a view** ([`Terminal::set_view`]) output is parsed as before, and what is the
//! terminal's own still goes out: its answers to the program, the title and the bell. What is a
//! view's does not: typed input, sizes and copies. One input (a paste, a key) goes whole or not
//! at all: one of which a piece was taken is finished first.

use std::collections::VecDeque;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use super::engine::{Button, Effects, Engine, KeyMods, KeyName, KeyPress, Modes, MouseEvent, Pointer, Select, Size, Source};

/// How much output is queued before a write waits.
pub const HELD: usize = 1 << 20;
/// How much is parsed before the window's thread gets its turn.
const SLICE: usize = 8 << 10;
/// The largest piece of input in one call.
pub const PIECE: usize = 64 << 10;
/// The most input that waits to be sent.
pub const INPUT_HELD: usize = 4 << 20;
/// The most answers to a program's questions that wait; the rest are dropped.
const REPLIES_HELD: usize = 64 << 10;
/// How long before a call that was not taken is made again.
const AGAIN: Duration = Duration::from_millis(10);
/// The most lines that one turn of the wheel says to a program.
const WHEEL_MOST: usize = 20;
/// The longest title.
const TITLE: usize = 256;
/// The longest address of a link that is handed to the app.
const LINK: usize = 2048;
/// The most that a program puts on the clipboard at once.
const COPY: usize = 1 << 20;
/// The shortest time between two bells.
const BELL_EVERY: Duration = Duration::from_millis(250);

/// What became of a call to the program.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Took {
    Written,
    /// None of it: the same is tried again shortly.
    Full,
    /// The way there is gone.
    Over,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Call {
    Input(Vec<u8>),
    Resize(Size),
}

/// What the control tells its host. Called on any thread, with nothing of the control's held, so
/// it may call back.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum News {
    /// The write with this number may go on.
    Taken(u64),
    Call {
        ticket: u64,
        call: Call,
    },
    Title(String),
    Copy(String),
    Bell,
    /// The view's size, told at its first layout and at each change, also during a replay. It is
    /// for the app alone: nothing of it goes to the program. A view of no columns or rows says
    /// nothing.
    Measured(Size),
    /// Input too large to hold: nothing of it is sent.
    Refused,
    /// The person asked to open a link that the program printed.
    Link(String),
    /// A paste that would run `lines` lines at once waits for [`Terminal::answer_paste`].
    ConfirmPaste {
        ticket: u64,
        lines: usize,
    },
    /// The paste of that question is dropped, by something that its host did not itself ask for:
    /// the way to the program is over, or the terminal gave up.
    PasteDropped(u64),
    /// Something is selected now, or nothing is. Told only when it changes; after a reset nothing is.
    Selection(bool),
}

/// Each piece of news comes with the number of the reset it was made after (0 before the first):
/// one made before the latest [`Terminal::reset`] may still be on its way when `reset` returns,
/// and whoever it is for drops it. So no old key, size or clipboard text reaches a new session.
pub type Tell = Arc<dyn Fn(u64, News) + Send + Sync>;
type Wake = Arc<dyn Fn() + Send + Sync>;

enum Command {
    Output {
        bytes: Vec<u8>,
        at: usize,
        source: Source,
        /// The terminal had the keyboard when these were written.
        may_copy: bool,
    },
    Live,
    Reset,
    Size(Size),
}

/// A piece of input, no larger than [`PIECE`].
struct Piece {
    bytes: Vec<u8>,
    /// It answers a question of the program.
    is_reply: bool,
    /// Its input begins with it.
    is_first: bool,
}

struct Queue {
    commands: VecDeque<Command>,
    bytes: usize,
    waiting: Vec<u64>,
    next: u64,
    /// Goes up at each reset: what was parsed for an earlier one is dropped.
    epoch: u64,
    /// What is written now is history: from a reset to `go_live`.
    is_history: bool,
    /// The history is parsed: what is typed and the size go to the program.
    is_live: bool,
    is_closed: bool,
    /// A view shows this terminal, so there is somebody to call.
    has_view: bool,
    /// This terminal has the keyboard, in the window that has it ([`Terminal::focus`]).
    has_keyboard: bool,

    /// The pieces that wait; those of one input are next to each other.
    input: VecDeque<Piece>,
    input_bytes: usize,
    /// How much of `input` is answers to questions.
    replies: usize,
    resize: Option<Size>,
    /// The size that the window holds.
    window: Option<Size>,
    /// The size that the session said last since the last reset.
    said: Option<Size>,
    /// The view's size changed during a replay of a session that says its sizes: it is taken
    /// when the replay ends, so that no line of the history is read at another width.
    is_window_moved: bool,
    out: Option<(u64, Call)>,
    /// The call that is out is the first piece of a typed input: nothing of it was taken yet.
    is_out_unbegun: bool,
    /// The view went while it was out: if it is not taken, its input is dropped whole.
    is_out_dropped_if_full: bool,
    again: Option<Instant>,
    is_over: bool,
    /// The paste that the app was asked about, with the question's number.
    held: Option<(u64, String)>,
}

impl Queue {
    /// The history is parsed: the program is heard, and learns what the view holds unless that is
    /// the size the session said.
    fn begin_live(&mut self) {
        self.is_live = true;
        let window = self.window.filter(|w| Some(*w) != self.said);
        if std::mem::take(&mut self.is_window_moved) {
            // Before what was written since `go_live`.
            if let Some(size) = window {
                self.commands.push_front(Command::Size(size));
            }
        }
        self.resize = window;
    }

    /// The next call to make, if none is out.
    fn next_call(&mut self) -> Option<News> {
        if self.out.is_some() || self.is_over || self.is_closed || !self.is_live {
            return None;
        }
        self.is_out_unbegun = false;
        self.is_out_dropped_if_full = false;
        // A size is a view's to say.
        let resize = if self.has_view { self.resize.take() } else { None };
        let call = match resize {
            Some(size) => Call::Resize(size),
            None => {
                let piece = self.input.pop_front()?;
                self.input_bytes -= piece.bytes.len();
                if piece.is_reply {
                    self.replies -= piece.bytes.len();
                }
                self.is_out_unbegun = piece.is_first && !piece.is_reply;
                Call::Input(piece.bytes)
            }
        };
        self.next += 1;
        self.out = Some((self.next, call.clone()));
        Some(News::Call {
            ticket: self.next,
            call,
        })
    }

    fn queue_input(&mut self, bytes: &[u8], is_reply: bool) -> bool {
        if self.input_bytes + bytes.len() > INPUT_HELD {
            return false;
        }
        self.input.extend(bytes.chunks(PIECE).enumerate().map(|(at, piece)| Piece { bytes: piece.to_vec(), is_reply, is_first: at == 0 }));
        self.input_bytes += bytes.len();
        if is_reply {
            self.replies += bytes.len();
        }
        true
    }

    /// Drops the typed input of which nothing has left yet. What stands before the first one that
    /// begins here is the rest of an input that has.
    fn drop_unbegun(&mut self) {
        let mut is_begun = true;
        self.input.retain(|piece| {
            is_begun &= piece.is_reply || !piece.is_first;
            piece.is_reply || is_begun
        });
        self.input_bytes = self.input.iter().map(|piece| piece.bytes.len()).sum();
    }

    /// The first piece of an input was not taken and will not be tried again: nor will the rest.
    fn drop_out(&mut self) {
        self.out = None;
        self.again = None;
        while let Some(piece) = self.input.pop_front_if(|piece| !piece.is_reply && !piece.is_first) {
            self.input_bytes -= piece.bytes.len();
        }
    }

    /// Takes back everything that waits, in either direction. Gives the writes to tell.
    fn drop_all(&mut self) -> Vec<u64> {
        self.commands.clear();
        self.bytes = 0;
        self.input.clear();
        self.input_bytes = 0;
        self.replies = 0;
        self.resize = None;
        self.out = None;
        self.again = None;
        self.is_over = false;
        self.held = None;
        std::mem::take(&mut self.waiting)
    }
}

struct Inner {
    queue: Mutex<Queue>,
    work: Condvar,
    engine: Mutex<Held>,
    /// The window's thread wants the engine: the parser lets it have the next turn.
    wanted: AtomicUsize,
    /// The window was told of a change and has not drawn since.
    is_changed: AtomicBool,
    /// Whether something was selected when it was last told ([`News::Selection`]).
    is_selected: AtomicBool,
    wake: Mutex<Option<Wake>>,
    tell: Tell,
    last_bell: Mutex<Option<Instant>>,
}

/// The engine, and the reset that it was last made new for.
struct Held {
    engine: Box<dyn Engine>,
    reset: u64,
}

impl std::ops::Deref for Held {
    type Target = Box<dyn Engine>;
    fn deref(&self) -> &Self::Target {
        &self.engine
    }
}

impl std::ops::DerefMut for Held {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.engine
    }
}

/// Ends a terminal whose parser gave up: no write may wait for one that is gone.
struct Parser<'a>(&'a Inner);

impl Drop for Parser<'_> {
    fn drop(&mut self) {
        if std::thread::panicking() {
            self.0.fail();
        }
    }
}

/// Whether an address is one that an app is asked to open: a web page's or a mail's, with nothing
/// in it that hides what it says.
fn is_openable(address: &str) -> bool {
    address.len() <= LINK
        && !address.chars().any(is_unseen)
        && address.split_once(':').is_some_and(|(scheme, _)| ["http", "https", "mailto"].iter().any(|s| scheme.eq_ignore_ascii_case(s)))
}

/// Controls, marks that turn the direction of text, and separators of lines: none of them belongs
/// in a title or an address.
fn is_unseen(c: char) -> bool {
    c.is_control() || matches!(c, '\u{61C}' | '\u{200E}' | '\u{200F}' | '\u{2028}'..='\u{202E}' | '\u{2066}'..='\u{2069}')
}

/// How many lines a paste runs or types where nothing marks it: none without a line break, and a
/// break at the very end starts no further line. A line break is what a terminal acts on as Return:
/// a carriage return, a line feed, or the two together.
fn lines_of(text: &str) -> usize {
    let text = text.replace("\r\n", "\n");
    let breaks = text.matches(['\r', '\n']).count();
    if breaks == 0 { 0 } else { breaks + usize::from(!text.ends_with(['\r', '\n'])) }
}

pub struct Terminal {
    inner: Arc<Inner>,
}

/// What typing does to the view.
fn typed(engine: &mut dyn Engine) {
    if engine.has_selection() {
        engine.select(Select::Clear);
    }
    let up = engine.scrolled();
    if up > 0 {
        engine.scroll(-(up as isize));
    }
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

impl Inner {
    fn say(&self, reset: u64, news: impl IntoIterator<Item = News>) {
        for n in news {
            (self.tell)(reset, n);
        }
    }

    /// Tells whether something is selected, if that is another answer than the last one. Under the
    /// engine's lock, so that two threads tell in the order they looked.
    fn tell_selection(&self) {
        let engine = self.engine();
        let is_selected = engine.has_selection();
        if self.is_selected.swap(is_selected, Ordering::AcqRel) != is_selected {
            self.say(engine.reset, [News::Selection(is_selected)]);
        }
    }

    /// Asks for one drawing, however many changes come before it.
    fn changed(&self) {
        self.tell_selection();
        if !self.is_changed.swap(true, Ordering::AcqRel) {
            let wake = lock(&self.wake).clone();
            match wake {
                Some(wake) => wake(),
                // Nobody draws yet: the next one to come is told.
                None => self.is_changed.store(false, Ordering::Release),
            }
        }
    }

    /// The engine, made new first if a reset came since it was last taken.
    fn engine(&self) -> MutexGuard<'_, Held> {
        self.wanted.fetch_add(1, Ordering::AcqRel);
        let mut held = lock(&self.engine);
        self.wanted.fetch_sub(1, Ordering::AcqRel);
        let (reset, window, is_closed) = {
            let queue = lock(&self.queue);
            (queue.epoch, queue.window, queue.is_closed)
        };
        if held.reset == reset || is_closed {
            return held;
        }
        held.reset = reset;
        let made = catch_unwind(AssertUnwindSafe(|| {
            held.engine.reset();
            // The new session starts at the view's size.
            if let Some(size) = window {
                held.engine.resize(size);
            }
        }));
        if made.is_err() {
            // Out of memory, or a fault: the terminal is over, and nothing waits on it.
            drop(held);
            self.fail();
            held = lock(&self.engine);
        }
        held
    }

    /// As a close, but from inside: every pending write is told.
    fn fail(&self) {
        let (reset, waiting, held) = {
            let mut queue = lock(&self.queue);
            if queue.is_closed {
                return;
            }
            queue.is_closed = true;
            queue.epoch += 1;
            let held = queue.held.take().map(|(ticket, _)| News::PasteDropped(ticket));
            let waiting = queue.drop_all();
            self.work.notify_one();
            (queue.epoch, waiting, held)
        };
        self.say(reset, waiting.into_iter().map(News::Taken).chain(held));
    }

    fn work(&self) {
        let _parser = Parser(self);
        let mut queue = lock(&self.queue);
        loop {
            if queue.is_closed {
                return;
            }
            if let Some(at) = queue.again {
                let now = Instant::now();
                if now >= at {
                    queue.again = None;
                    let news = queue
                        .out
                        .clone()
                        .map(|(ticket, call)| News::Call { ticket, call });
                    let reset = queue.epoch;
                    drop(queue);
                    self.say(reset, news);
                    queue = lock(&self.queue);
                    continue;
                }
            }
            let Some(command) = queue.commands.pop_front() else {
                queue = match queue.again {
                    Some(at) => {
                        self.work
                            .wait_timeout(queue, at.saturating_duration_since(Instant::now()))
                            .unwrap_or_else(|e| e.into_inner())
                            .0
                    }
                    None => self.work.wait(queue).unwrap_or_else(|e| e.into_inner()),
                };
                continue;
            };
            let epoch = queue.epoch;
            match command {
                Command::Output { bytes, at, source, may_copy } => {
                    let end = bytes.len().min(at + SLICE);
                    drop(queue);
                    let effects = self.parse(epoch, &bytes[at..end], source);
                    queue = lock(&self.queue);
                    if queue.epoch != epoch || queue.is_closed {
                        continue;
                    }
                    queue.bytes -= end - at;
                    if end < bytes.len() {
                        queue.commands.push_front(Command::Output {
                            bytes,
                            at: end,
                            source,
                            may_copy,
                        });
                    }
                    let mut news: Vec<News> = Vec::new();
                    if queue.bytes <= HELD {
                        news.extend(queue.waiting.drain(..).map(News::Taken));
                    }
                    self.heard(&mut queue, effects, source, may_copy, &mut news);
                    news.extend(queue.next_call());
                    drop(queue);
                    // Of the reset that these bytes were written after: a later one drops them.
                    self.say(epoch, news);
                    self.changed();
                    queue = lock(&self.queue);
                }
                // The history is parsed: the program is heard, and learns what the window holds.
                Command::Live => {
                    queue.begin_live();
                    let news = queue.next_call();
                    drop(queue);
                    self.say(epoch, news);
                    queue = lock(&self.queue);
                }
                Command::Reset => {
                    drop(queue);
                    drop(self.engine());
                    self.changed();
                    queue = lock(&self.queue);
                }
                Command::Size(size) => {
                    drop(queue);
                    let mut engine = self.engine();
                    // Not one of a session that a reset ended meanwhile.
                    if engine.reset == epoch {
                        engine.resize(size);
                    }
                    drop(engine);
                    self.changed();
                    queue = lock(&self.queue);
                }
            }
        }
    }

    fn parse(&self, epoch: u64, bytes: &[u8], source: Source) -> Effects {
        while self.wanted.load(Ordering::Acquire) > 0 {
            std::thread::yield_now();
        }
        let mut engine = self.engine();
        // A reset that came meanwhile is queued behind us, and nothing of these bytes may stay.
        if engine.reset != epoch {
            return Effects::default();
        }
        engine.feed(bytes, source)
    }

    fn heard(&self, queue: &mut Queue, effects: Effects, source: Source, may_copy: bool, news: &mut Vec<News>) {
        if let Some(title) = effects.title {
            news.push(News::Title(
                title
                    .chars()
                    .filter(|c| !is_unseen(*c))
                    .take(TITLE)
                    .collect(),
            ));
        }
        // An engine is told where its bytes come from; the control does not rely on it.
        if source == Source::Replay {
            return;
        }
        if !effects.replies.is_empty() && queue.replies + effects.replies.len() <= REPLIES_HELD {
            queue.queue_input(&effects.replies, true);
        }
        // From any other terminal, or a window behind, a program's copy is dropped.
        if let Some(copy) = effects.copy.filter(|c| may_copy && queue.has_view && queue.has_keyboard && c.len() <= COPY) {
            news.push(News::Copy(copy));
        }
        if effects.has_bell {
            let mut last = lock(&self.last_bell);
            if last.is_none_or(|at| at.elapsed() >= BELL_EVERY) {
                *last = Some(Instant::now());
                news.push(News::Bell);
            }
        }
    }
}

impl Terminal {
    /// A new one is as after [`Terminal::reset`]: what is written is history until
    /// [`Terminal::go_live`].
    pub fn new(engine: Box<dyn Engine>, tell: Tell) -> Terminal {
        let queue = Queue {
            commands: VecDeque::new(),
            bytes: 0,
            waiting: Vec::new(),
            next: 0,
            epoch: 0,
            is_history: true,
            is_live: false,
            has_view: true,
            has_keyboard: false,
            is_closed: false,
            input: VecDeque::new(),
            input_bytes: 0,
            replies: 0,
            resize: None,
            window: None,
            said: None,
            is_window_moved: false,
            out: None,
            is_out_unbegun: false,
            is_out_dropped_if_full: false,
            again: None,
            is_over: false,
            held: None,
        };
        let inner = Arc::new(Inner {
            queue: Mutex::new(queue),
            work: Condvar::new(),
            engine: Mutex::new(Held { engine, reset: 0 }),
            wanted: AtomicUsize::new(0),
            is_changed: AtomicBool::new(false),
            is_selected: AtomicBool::new(false),
            wake: Mutex::new(None),
            tell,
            last_bell: Mutex::new(None),
        });
        let worker = inner.clone();
        std::thread::Builder::new()
            .name("kit-terminal".into())
            .spawn(move || worker.work())
            .expect("a thread for a terminal");
        Terminal { inner }
    }

    /// Who draws it: `wake` is called, on any thread, when it has something new to draw, and not
    /// again until [`Terminal::draw`].
    pub fn set_wake(&self, wake: Arc<dyn Fn() + Send + Sync>) {
        *lock(&self.inner.wake) = Some(wake);
    }

    /// Whether a view shows the terminal; a new one counts as shown. When the view goes, typed
    /// input of which nothing was taken is dropped and a size call that is out is forgotten; the
    /// size is told to the next view if the latest one was not taken. Answers go on being sent. A
    /// call with input that is out stays out, and its answer counts; if it is the first piece of a
    /// typed input and is then not taken (`full`), that input is dropped whole. Gives the number of the latest call: a size call up to it is of the view that is gone.
    pub fn set_view(&self, has_view: bool) -> u64 {
        let (reset, news, latest) = {
            let mut queue = lock(&self.inner.queue);
            if queue.is_closed {
                return queue.next;
            }
            queue.has_view = has_view;
            if !has_view {
                // The question was asked of the view that goes.
                queue.held = None;
                let is_resize_out = matches!(queue.out, Some((_, Call::Resize(_))));
                if is_resize_out || queue.resize.is_some() {
                    queue.resize = queue.window;
                }
                queue.drop_unbegun();
                if is_resize_out {
                    queue.out = None;
                    queue.again = None;
                } else if queue.is_out_unbegun && queue.again.is_some() {
                    // It was not taken, and waits to be made again.
                    queue.drop_out();
                }
                queue.is_out_dropped_if_full = queue.is_out_unbegun;
            }
            let news = queue.next_call();
            (queue.epoch, news, queue.next)
        };
        self.inner.say(reset, news);
        latest
    }

    /// Queues output. `None`: more can be written at once. `Some(n)`: wait for `News::Taken(n)`.
    /// After [`Terminal::close`] it does nothing.
    pub fn write(&self, bytes: Vec<u8>) -> Option<u64> {
        let mut queue = lock(&self.inner.queue);
        if queue.is_closed || bytes.is_empty() {
            return None;
        }
        queue.bytes += bytes.len();
        let source = if queue.is_history {
            Source::Replay
        } else {
            Source::Live
        };
        let may_copy = queue.has_view && queue.has_keyboard;
        queue.commands.push_back(Command::Output {
            bytes,
            at: 0,
            source,
            may_copy,
        });
        self.inner.work.notify_one();
        if queue.bytes <= HELD {
            return None;
        }
        queue.next += 1;
        let ticket = queue.next;
        queue.waiting.push(ticket);
        Some(ticket)
    }

    /// Forgets everything; a replay begins. Gives the number of this reset: news with a lower one
    /// is of before it.
    pub fn reset(&self) -> u64 {
        let (reset, waiting) = {
            let mut queue = lock(&self.inner.queue);
            if queue.is_closed {
                return queue.epoch;
            }
            queue.epoch += 1;
            // The new session has nothing selected, and is not told so.
            self.inner.is_selected.store(false, Ordering::Release);
            queue.is_history = true;
            queue.is_live = false;
            queue.said = None;
            queue.is_window_moved = false;
            let waiting = queue.drop_all();
            queue.commands.push_back(Command::Reset);
            self.inner.work.notify_one();
            (queue.epoch, waiting)
        };
        self.inner.say(reset, waiting.into_iter().map(News::Taken));
        *lock(&self.inner.last_bell) = None;
        reset
    }

    /// The history ended: what is written from now on is the program's, live.
    pub fn go_live(&self) {
        let (reset, news) = {
            let mut queue = lock(&self.inner.queue);
            if queue.is_closed || !queue.is_history {
                return;
            }
            queue.is_history = false;
            // With some of the history still to parse, the replay ends once that is done.
            if queue.bytes == 0 {
                queue.begin_live();
                self.inner.work.notify_one();
            } else {
                queue.commands.push_back(Command::Live);
                self.inner.work.notify_one();
            }
            let news = queue.next_call();
            (queue.epoch, news)
        };
        self.inner.say(reset, news);
    }

    /// The control is gone: every pending write is told, and nothing more happens.
    pub fn close(&self) {
        let (reset, waiting) = {
            let mut queue = lock(&self.inner.queue);
            if queue.is_closed {
                return;
            }
            queue.is_closed = true;
            queue.epoch += 1;
            let waiting = queue.drop_all();
            self.inner.work.notify_one();
            (queue.epoch, waiting)
        };
        *lock(&self.inner.wake) = None;
        self.inner.say(reset, waiting.into_iter().map(News::Taken));
    }

    /// A size the session says, in order with the output.
    pub fn set_size(&self, size: Size) {
        let mut queue = lock(&self.inner.queue);
        if queue.is_closed {
            return;
        }
        queue.said = Some(size.at_least());
        queue.commands.push_back(Command::Size(size.at_least()));
        self.inner.work.notify_one();
    }

    /// The size that the window holds, told when it is first laid out and when it changes. The
    /// app is told it ([`News::Measured`]). The program is told the latest one only, and nothing
    /// during a replay. A size that the session said holds until this one changes: a first layout
    /// is no change.
    pub fn window_holds(&self, size: Size) {
        let is_measure = size.columns > 0 && size.rows > 0;
        let size = size.at_least();
        let (reset, measured, news) = {
            let mut queue = lock(&self.inner.queue);
            if queue.is_closed || queue.window == Some(size) {
                return;
            }
            let is_first = queue.window.replace(size).is_none();
            let is_said = queue.said.is_some();
            if is_said && !is_first && !queue.is_live {
                queue.is_window_moved = true;
            } else if !(is_first && is_said) {
                queue.commands.push_back(Command::Size(size));
                self.inner.work.notify_one();
            }
            if queue.is_live && !(is_first && queue.said == Some(size)) {
                queue.resize = Some(size);
            }
            let news = queue.next_call();
            (queue.epoch, is_measure.then_some(News::Measured(size)), news)
        };
        self.inner.say(reset, measured.into_iter().chain(news));
    }

    /// Bytes for the program, as they are: typed text, a paste. Nothing during a replay (they are
    /// not kept for later). More than [`INPUT_HELD`] waiting is refused whole.
    pub fn input(&self, bytes: &[u8]) {
        let reset = self.resets();
        self.input_of(reset, bytes);
    }

    /// What the engine says by itself after `reset` resets, as an answer: it needs no view.
    fn report(&self, reset: u64, bytes: &[u8]) {
        let news = {
            let mut queue = lock(&self.inner.queue);
            if queue.is_closed || queue.epoch != reset || !queue.is_live || queue.is_over || bytes.is_empty() {
                return;
            }
            if queue.replies + bytes.len() > REPLIES_HELD {
                return;
            }
            queue.queue_input(bytes, true);
            queue.next_call()
        };
        self.inner.say(reset, news);
    }

    /// As [`Terminal::input`], for bytes made after `reset` resets: after a later one they are
    /// dropped.
    fn input_of(&self, reset: u64, bytes: &[u8]) {
        let news = {
            let mut queue = lock(&self.inner.queue);
            if queue.is_closed || queue.epoch != reset || !queue.is_live || !queue.has_view || queue.is_over || bytes.is_empty() {
                return;
            }
            if queue.queue_input(bytes, false) {
                queue.next_call()
            } else {
                Some(News::Refused)
            }
        };
        self.inner.say(reset, news);
    }

    /// A key for the program, encoded as its modes ask. Typing goes back to the newest line and
    /// lets the selection go. Nothing during a replay.
    pub fn key(&self, press: KeyPress) {
        if self.is_replaying() {
            return;
        }
        let (reset, bytes) = {
            let mut engine = self.inner.engine();
            let bytes = engine.key(press);
            if !bytes.is_empty() {
                typed(&mut ***engine);
            }
            (engine.reset, bytes)
        };
        if !bytes.is_empty() {
            self.inner.changed();
            self.input_of(reset, &bytes);
        }
    }

    /// Typed text that is no single key's, as a typing method gives it.
    pub fn text(&self, text: &str) {
        if self.is_replaying() || text.is_empty() {
            return;
        }
        let reset = {
            let mut engine = self.inner.engine();
            typed(&mut ***engine);
            engine.reset
        };
        self.inner.changed();
        // A letter is text, never a control key.
        let text: String = text.chars().filter(|c| !c.is_control()).collect();
        self.input_of(reset, text.as_bytes());
    }

    /// A paste, marked and cleaned as the program's modes ask. One that has a line break, for a
    /// program that did not ask for marked pastes, is held and the app is asked
    /// ([`News::ConfirmPaste`]). While one is held, another is let go.
    pub fn paste(&self, text: &str) {
        if self.is_replaying() || text.is_empty() || lock(&self.inner.queue).held.is_some() {
            return;
        }
        // Before the engine makes a copy of it: the marks add a few bytes.
        if text.len() > INPUT_HELD - 16 {
            self.inner.say(self.resets(), [News::Refused]);
            return;
        }
        // The mode is read and the bytes are made under one hold of the engine.
        let (reset, bytes) = {
            let mut engine = self.inner.engine();
            let lines = if engine.modes().is_bracketed_paste { 0 } else { lines_of(text) };
            if lines > 0 {
                let reset = engine.reset;
                drop(engine);
                self.hold(reset, text, lines);
                return;
            }
            typed(&mut ***engine);
            (engine.reset, engine.paste(text))
        };
        self.inner.changed();
        self.input_of(reset, &bytes);
    }

    /// Keeps a paste, made after `reset` resets, and asks the app about it.
    fn hold(&self, reset: u64, text: &str, lines: usize) {
        let ticket = {
            let mut queue = lock(&self.inner.queue);
            if queue.is_closed || queue.epoch != reset || !queue.is_live || !queue.has_view || queue.is_over || queue.held.is_some() {
                return;
            }
            queue.next += 1;
            queue.held = Some((queue.next, text.to_owned()));
            queue.next
        };
        self.inner.say(reset, [News::ConfirmPaste { ticket, lines }]);
    }

    /// The app's word on the paste it was asked about: it goes, as the program's modes ask now, or
    /// it is forgotten. Of one that was dropped meanwhile, nothing comes.
    pub fn answer_paste(&self, ticket: u64, is_pasted: bool) {
        let (reset, text) = {
            let mut queue = lock(&self.inner.queue);
            let Some((_, text)) = queue.held.take_if(|(asked, _)| *asked == ticket) else { return };
            (queue.epoch, text)
        };
        if !is_pasted {
            return;
        }
        let bytes = {
            let mut engine = self.inner.engine();
            if engine.reset != reset {
                return;
            }
            typed(&mut ***engine);
            engine.paste(&text)
        };
        self.inner.changed();
        self.input_of(reset, &bytes);
    }

    /// The keyboard came or went: this terminal's, which it has only in the window that has it.
    /// Only while it has it does what a program copies reach the clipboard.
    pub fn focus(&self, has_keyboard: bool) {
        lock(&self.inner.queue).has_keyboard = has_keyboard;
        let (reset, bytes) = {
            let mut engine = self.inner.engine();
            (engine.reset, engine.focus(has_keyboard))
        };
        self.report(reset, &bytes);
    }

    /// A mouse button or movement over a cell, for a program that asked. False: it did not, and
    /// the pointer is the person's, to select with. Shift keeps it the person's.
    pub fn mouse(&self, event: MouseEvent) -> bool {
        if event.mods.shift || self.is_replaying() {
            return false;
        }
        let (reset, is_taken, bytes) = {
            let mut engine = self.inner.engine();
            let is_taken = engine.modes().is_mouse_reporting;
            (engine.reset, is_taken, if is_taken { engine.mouse(event) } else { Vec::new() })
        };
        self.input_of(reset, &bytes);
        is_taken
    }

    /// Whether what the person does here still reaches a program: it does not once the way to it is
    /// over, without a view, or when the terminal is gone.
    pub fn hears_input(&self) -> bool {
        let queue = lock(&self.inner.queue);
        !queue.is_closed && queue.is_live && queue.has_view && !queue.is_over
    }

    /// The wheel by rows (positive: towards older lines): the program's if it takes the mouse,
    /// arrows on a screen that keeps no history, else the view scrolls.
    pub fn wheel(&self, rows: isize, column: u16, row: u16, mods: KeyMods) {
        if rows == 0 {
            return;
        }
        let steps = rows.unsigned_abs().min(WHEEL_MOST);
        let mut bytes = Vec::new();
        let is_live = !self.is_replaying();
        let reset = {
            let mut engine = self.inner.engine();
            let modes = engine.modes();
            if modes.is_mouse_reporting && !mods.shift && is_live {
                let button = Some(if rows > 0 { Button::WheelUp } else { Button::WheelDown });
                for _ in 0..steps {
                    bytes.extend(engine.mouse(MouseEvent { action: Pointer::Press, button, column, row, mods }));
                }
            } else if modes.is_alternate_screen && modes.is_alternate_scroll && is_live {
                let key = if rows > 0 { KeyName::Up } else { KeyName::Down };
                for _ in 0..steps {
                    bytes.extend(engine.key(KeyPress { key, mods: KeyMods::default(), is_repeat: false }));
                }
            } else {
                engine.scroll(rows);
            }
            engine.reset
        };
        self.input_of(reset, &bytes);
        self.inner.changed();
    }

    pub fn select(&self, select: Select) {
        self.inner.engine().select(select);
        self.inner.changed();
    }

    pub fn has_selection(&self) -> bool {
        self.inner.engine().has_selection()
    }

    pub fn selected_text(&self) -> Option<String> {
        self.inner.engine().selected_text()
    }

    /// Asks the app to open the link at this cell, if there is one that it may be asked to open:
    /// `http`, `https` or `mailto`, no longer than [`LINK`].
    pub fn open_link(&self, column: u16, row: u16) -> bool {
        let (reset, address) = {
            let mut engine = self.inner.engine();
            (engine.reset, engine.link_at(column, row))
        };
        let Some(address) = address.filter(|a| is_openable(a)) else { return false };
        {
            let queue = lock(&self.inner.queue);
            if queue.is_closed || queue.epoch != reset {
                return false;
            }
        }
        self.inner.say(reset, [News::Link(address)]);
        true
    }

    /// The answer to the call with this number.
    pub fn answered(&self, ticket: u64, took: Took) {
        let (reset, news) = {
            let mut queue = lock(&self.inner.queue);
            if queue.out.as_ref().is_none_or(|(t, _)| *t != ticket) {
                return;
            }
            let news = match took {
                Took::Written => {
                    queue.out = None;
                    queue.next_call()
                }
                Took::Full if queue.is_out_dropped_if_full => {
                    queue.drop_out();
                    queue.next_call()
                }
                Took::Full => {
                    queue.again = Some(Instant::now() + AGAIN);
                    self.inner.work.notify_one();
                    None
                }
                Took::Over => {
                    queue.out = None;
                    queue.input.clear();
                    queue.input_bytes = 0;
                    queue.replies = 0;
                    queue.resize = None;
                    queue.is_over = true;
                    queue.held.take().map(|(asked, _)| News::PasteDropped(asked))
                }
            };
            (queue.epoch, news)
        };
        self.inner.say(reset, news);
    }

    /// How many resets there were: what was asked for before the latest one is let go.
    pub fn resets(&self) -> u64 {
        lock(&self.inner.queue).epoch
    }

    /// Columns and rows of the screen.
    pub fn size(&self) -> Size {
        self.inner.engine().size()
    }

    pub fn is_replaying(&self) -> bool {
        !lock(&self.inner.queue).is_live
    }

    pub fn modes(&self) -> Modes {
        self.inner.engine().modes()
    }

    pub fn set_history_limit(&self, rows: usize) {
        self.inner.engine().set_history_limit(rows);
    }

    /// The view up (positive) or down by rows, within the history.
    pub fn scroll(&self, rows: isize) {
        self.inner.engine().scroll(rows);
        self.inner.changed();
    }

    pub fn clear_history(&self) {
        self.inner.engine().clear_history();
        self.inner.changed();
    }

    /// Reads the engine for one drawing. Changes after this ask for another.
    pub(super) fn read<R>(&self, f: impl FnOnce(&mut dyn Engine) -> R) -> R {
        self.inner.is_changed.store(false, Ordering::Release);
        f(&mut ***self.inner.engine())
    }

    /// The text of the screen, a line a row, trailing blanks cut (tests).
    pub fn screen_text(&self) -> String {
        let engine = self.inner.engine();
        let from = engine.history_length();
        let lines: Vec<String> = (0..usize::from(engine.size().rows)).map(|r| engine.line(from + r).0).collect();
        lines.join("\n").trim_end().to_owned()
    }
}

impl Drop for Terminal {
    fn drop(&mut self) {
        self.close();
    }
}
