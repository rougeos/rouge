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
//! replay even when it is parsed long after.
//!
//! **Back to the program.** Input, answers and sizes go out one call at a time ([`News::Call`]),
//! each answered with [`Terminal::answered`]. An answer to a call that a `reset` or a `close` has
//! taken back is ignored.

use std::collections::VecDeque;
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
    /// Input too large to hold: nothing of it is sent.
    Refused,
    /// The person asked to open a link that the program printed.
    Link(String),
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
    },
    Live,
    Reset,
    Size(Size),
}

struct Queue {
    commands: VecDeque<Command>,
    bytes: usize,
    waiting: Vec<u64>,
    next: u64,
    /// Goes up at each reset: what was parsed for an earlier one is dropped.
    epoch: u64,
    is_replaying: bool,
    is_closed: bool,
    /// This terminal has the keyboard, in the window that has it ([`Terminal::focus`]).
    has_keyboard: bool,

    input: VecDeque<Vec<u8>>,
    input_bytes: usize,
    /// How much of `input` at the front is answers to questions.
    replies: usize,
    resize: Option<Size>,
    /// The size that the window holds.
    window: Option<Size>,
    out: Option<(u64, Call)>,
    again: Option<Instant>,
    is_over: bool,
}

impl Queue {
    /// The next call to make, if none is out.
    fn next_call(&mut self) -> Option<News> {
        if self.out.is_some() || self.is_over || self.is_closed || self.is_replaying {
            return None;
        }
        let call = match self.resize.take() {
            Some(size) => Call::Resize(size),
            None => {
                let piece = self.input.pop_front()?;
                self.input_bytes -= piece.len();
                self.replies = self.replies.min(self.input_bytes);
                Call::Input(piece)
            }
        };
        self.next += 1;
        self.out = Some((self.next, call.clone()));
        Some(News::Call {
            ticket: self.next,
            call,
        })
    }

    fn queue_input(&mut self, bytes: &[u8]) -> bool {
        if self.input_bytes + bytes.len() > INPUT_HELD {
            return false;
        }
        self.input.extend(bytes.chunks(PIECE).map(<[u8]>::to_vec));
        self.input_bytes += bytes.len();
        true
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
        std::mem::take(&mut self.waiting)
    }
}

struct Inner {
    queue: Mutex<Queue>,
    work: Condvar,
    engine: Mutex<Box<dyn Engine>>,
    /// The window's thread wants the engine: the parser lets it have the next turn.
    wanted: AtomicUsize,
    /// The window was told of a change and has not drawn since.
    is_changed: AtomicBool,
    wake: Mutex<Option<Wake>>,
    tell: Tell,
    last_bell: Mutex<Option<Instant>>,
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

    /// Asks for one drawing, however many changes come before it.
    fn changed(&self) {
        if !self.is_changed.swap(true, Ordering::AcqRel) {
            let wake = lock(&self.wake).clone();
            match wake {
                Some(wake) => wake(),
                // Nobody draws yet: the next one to come is told.
                None => self.is_changed.store(false, Ordering::Release),
            }
        }
    }

    fn engine(&self) -> MutexGuard<'_, Box<dyn Engine>> {
        self.wanted.fetch_add(1, Ordering::AcqRel);
        let engine = lock(&self.engine);
        self.wanted.fetch_sub(1, Ordering::AcqRel);
        engine
    }

    fn work(&self) {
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
                Command::Output { bytes, at, source } => {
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
                        });
                    }
                    let mut news: Vec<News> = Vec::new();
                    if queue.bytes <= HELD {
                        news.extend(queue.waiting.drain(..).map(News::Taken));
                    }
                    self.heard(&mut queue, effects, source, &mut news);
                    news.extend(queue.next_call());
                    drop(queue);
                    // Of the reset that these bytes were written after: a later one drops them.
                    self.say(epoch, news);
                    self.changed();
                    queue = lock(&self.queue);
                }
                // The history is parsed: the screen takes the window's size again.
                Command::Live => {
                    if let Some(size) = queue.window {
                        drop(queue);
                        self.engine().resize(size);
                        self.changed();
                        queue = lock(&self.queue);
                    }
                }
                Command::Reset => {
                    drop(queue);
                    self.engine().reset();
                    self.changed();
                    queue = lock(&self.queue);
                }
                Command::Size(size) => {
                    drop(queue);
                    self.engine().resize(size);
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
        let mut engine = lock(&self.engine);
        // A reset that came meanwhile is queued behind us, and nothing of these bytes may stay.
        if lock(&self.queue).epoch != epoch {
            return Effects::default();
        }
        engine.feed(bytes, source)
    }

    fn heard(&self, queue: &mut Queue, effects: Effects, source: Source, news: &mut Vec<News>) {
        if let Some(title) = effects.title {
            news.push(News::Title(
                title
                    .chars()
                    .filter(|c| !c.is_control())
                    .take(TITLE)
                    .collect(),
            ));
        }
        // An engine is told where its bytes come from; the control does not rely on it.
        if source == Source::Replay {
            return;
        }
        if !effects.replies.is_empty()
            && queue.replies + effects.replies.len() <= REPLIES_HELD
            && queue.queue_input(&effects.replies)
        {
            queue.replies += effects.replies.len();
        }
        // From any other terminal, or a window behind, a program's copy is dropped.
        if let Some(copy) = effects.copy.filter(|c| queue.has_keyboard && c.len() <= COPY) {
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
            is_replaying: true,
            has_keyboard: false,
            is_closed: false,
            input: VecDeque::new(),
            input_bytes: 0,
            replies: 0,
            resize: None,
            window: None,
            out: None,
            again: None,
            is_over: false,
        };
        let inner = Arc::new(Inner {
            queue: Mutex::new(queue),
            work: Condvar::new(),
            engine: Mutex::new(engine),
            wanted: AtomicUsize::new(0),
            is_changed: AtomicBool::new(false),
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

    /// Queues output. `None`: more can be written at once. `Some(n)`: wait for `News::Taken(n)`.
    /// After [`Terminal::close`] it does nothing.
    pub fn write(&self, bytes: Vec<u8>) -> Option<u64> {
        let mut queue = lock(&self.inner.queue);
        if queue.is_closed || bytes.is_empty() {
            return None;
        }
        queue.bytes += bytes.len();
        let source = if queue.is_replaying {
            Source::Replay
        } else {
            Source::Live
        };
        queue.commands.push_back(Command::Output {
            bytes,
            at: 0,
            source,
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
            queue.is_replaying = true;
            let waiting = queue.drop_all();
            queue.commands.push_back(Command::Reset);
            self.inner.work.notify_one();
            (queue.epoch, waiting)
        };
        self.inner.say(reset, waiting.into_iter().map(News::Taken));
        reset
    }

    /// The history ended: what is written from now on is the program's, live.
    pub fn go_live(&self) {
        let (reset, news) = {
            let mut queue = lock(&self.inner.queue);
            if queue.is_closed || !queue.is_replaying {
                return;
            }
            queue.is_replaying = false;
            // The history is in: the program learns what the window holds.
            queue.resize = queue.window;
            queue.commands.push_back(Command::Live);
            self.inner.work.notify_one();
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
        queue.commands.push_back(Command::Size(size.at_least()));
        self.inner.work.notify_one();
    }

    /// The size that the window holds, told when it is first laid out and when it changes. The
    /// program is told the latest one only, and nothing during a replay.
    pub fn window_holds(&self, size: Size) {
        let size = size.at_least();
        let (reset, news) = {
            let mut queue = lock(&self.inner.queue);
            if queue.is_closed || queue.window == Some(size) {
                return;
            }
            queue.window = Some(size);
            queue.commands.push_back(Command::Size(size));
            self.inner.work.notify_one();
            if !queue.is_replaying {
                queue.resize = Some(size);
            }
            let news = queue.next_call();
            (queue.epoch, news)
        };
        self.inner.say(reset, news);
    }

    /// Bytes for the program, as they are: typed text, a paste. Nothing during a replay (they are
    /// not kept for later). More than [`INPUT_HELD`] waiting is refused whole.
    pub fn input(&self, bytes: &[u8]) {
        let (reset, news) = {
            let mut queue = lock(&self.inner.queue);
            if queue.is_closed || queue.is_replaying || queue.is_over || bytes.is_empty() {
                return;
            }
            let news = if queue.queue_input(bytes) {
                queue.next_call()
            } else {
                Some(News::Refused)
            };
            (queue.epoch, news)
        };
        self.inner.say(reset, news);
    }

    /// A key for the program, encoded as its modes ask. Typing goes back to the newest line and
    /// lets the selection go. Nothing during a replay.
    pub fn key(&self, press: KeyPress) {
        if self.is_replaying() {
            return;
        }
        let bytes = {
            let mut engine = self.inner.engine();
            let bytes = engine.key(press);
            if !bytes.is_empty() {
                typed(&mut **engine);
            }
            bytes
        };
        if !bytes.is_empty() {
            self.inner.changed();
            self.input(&bytes);
        }
    }

    /// Typed text that is no single key's, as a typing method gives it.
    pub fn text(&self, text: &str) {
        if self.is_replaying() || text.is_empty() {
            return;
        }
        typed(&mut **self.inner.engine());
        self.inner.changed();
        // A letter is text, never a control key.
        let text: String = text.chars().filter(|c| !c.is_control()).collect();
        self.input(text.as_bytes());
    }

    /// A paste, marked and cleaned as the program's modes ask.
    pub fn paste(&self, text: &str) {
        if self.is_replaying() || text.is_empty() {
            return;
        }
        // Before the engine makes a copy of it: the marks add a few bytes.
        if text.len() > INPUT_HELD - 16 {
            let reset = lock(&self.inner.queue).epoch;
            self.inner.say(reset, [News::Refused]);
            return;
        }
        let bytes = {
            let mut engine = self.inner.engine();
            typed(&mut **engine);
            engine.paste(text)
        };
        self.inner.changed();
        self.input(&bytes);
    }

    /// The keyboard came or went: this terminal's, which it has only in the window that has it.
    /// Only while it has it does what a program copies reach the clipboard.
    pub fn focus(&self, has_keyboard: bool) {
        lock(&self.inner.queue).has_keyboard = has_keyboard;
        let bytes = self.inner.engine().focus(has_keyboard);
        self.input(&bytes);
    }

    /// A mouse button or movement over a cell, for a program that asked. False: it did not, and
    /// the pointer is the person's, to select with. Shift keeps it the person's.
    pub fn mouse(&self, event: MouseEvent) -> bool {
        if event.mods.shift || self.is_replaying() {
            return false;
        }
        let (is_taken, bytes) = {
            let mut engine = self.inner.engine();
            let is_taken = engine.modes().is_mouse_reporting;
            (is_taken, if is_taken { engine.mouse(event) } else { Vec::new() })
        };
        self.input(&bytes);
        is_taken
    }

    /// The wheel by rows (positive: towards older lines): the program's if it takes the mouse,
    /// arrows on a screen that keeps no history, else the view scrolls.
    pub fn wheel(&self, rows: isize, column: u16, row: u16, mods: KeyMods) {
        if rows == 0 {
            return;
        }
        let steps = rows.unsigned_abs().min(WHEEL_MOST);
        let mut bytes = Vec::new();
        {
            let mut engine = self.inner.engine();
            let modes = engine.modes();
            if modes.is_mouse_reporting && !mods.shift && !self.is_replaying() {
                let button = Some(if rows > 0 { Button::WheelUp } else { Button::WheelDown });
                for _ in 0..steps {
                    bytes.extend(engine.mouse(MouseEvent { action: Pointer::Press, button, column, row, mods }));
                }
            } else if modes.is_alternate_screen && modes.is_alternate_scroll && !self.is_replaying() {
                let key = if rows > 0 { KeyName::Up } else { KeyName::Down };
                for _ in 0..steps {
                    bytes.extend(engine.key(KeyPress { key, mods: KeyMods::default(), is_repeat: false }));
                }
            } else {
                engine.scroll(rows);
            }
        }
        self.input(&bytes);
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

    /// Asks the app to open the link at this cell, if there is one.
    pub fn open_link(&self, column: u16, row: u16) -> bool {
        let Some(address) = self.inner.engine().link_at(column, row) else { return false };
        let reset = lock(&self.inner.queue).epoch;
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
                    None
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
        lock(&self.inner.queue).is_replaying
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
        f(&mut **self.inner.engine())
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
