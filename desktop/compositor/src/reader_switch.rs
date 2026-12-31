//! Turning the screen reader on and off (T2603, D478): Command-F5 and Command-Option-S. reader.rs
//! says which keys the reader then gets.
//!
//! - **The keys are the compositor's**, before any app and before any grab of the reader's (state.rs,
//!   `key_does`). No protocol here lets an app hold the system's keys back, and no shortcut of an app
//!   or of the person's is looked at before them. While the screen is locked, and while a question
//!   for an administrator stands, they work too.
//! - **The compositor alone starts and stops** `rouge-screen-reader.service` at the person's service
//!   manager (mode `replace`), on a thread of its own, one order at a time, the newest wish last. On
//!   is RestartUnit, so that off and on again ends a reader that hangs, however quick the keys were (a
//!   StartUnit takes back a stop that waits). A stop that the manager did not take is given again.
//! - **Off** forgets at once all that the reader asked for, without the bus, takes nothing more from
//!   it, and then stops the unit.
//! - **Locked**, the unit is stopped, and started again once the screen is open if the reader is on.
//!   At the locked screen the keys change the wish alone.
//! - **Kept** as `~/config/desktop/screen-reader.json`, `{"isOn": true}`, written and followed by one
//!   thread. A write by another (the settings' helper) is a wish like a key.
//! - **A reader that ends by itself, or does not start,** is started again after `PAUSE`, `STARTS`
//!   times in `WITHIN` at most. Then it is off until the person asks again, with one line in the log.
//!   The kept choice stays, so that the next session tries again.
//! - **Told** to the piece of the shell with `keys = system` (feed.rs): `"reader": true` or `false` in
//!   its state line, and it says `{"reader":"on"}` or `{"reader":"off"}`.
//! - **In a session that is nobody's** the wish is off at the start, but at the sign-in screen where the
//!   computer's kept word says on (reader_kept.rs); it is in the compositor's memory and no folder is
//!   written. It is told on the lock's line.
//!   - **At the sign-in screen** the reader never starts: the keys change the wish alone.
//!   - **In the setup of a new computer** the unit is started and stopped as in a person's session, at
//!     the setup's own service manager. One that runs from before our start is stopped as we start.
//!     Nothing of sound runs there unasked: before every start of the reader this thread orders
//!     `rouge-voice.target`, on the same connection, and waits for no job. The voice's socket is ordered
//!     after that target's first unit and reads its condition as its own job runs; asked for the other way
//!     round it is skipped, and the reader has no voice. An order of the target that fails does not hold
//!     the reader back: it is given again while the reader is wished, and the reader is restarted once it is
//!     taken. voice.rs orders the target too, for its own sentences. In the setup nothing stops it once it
//!     was started; the base's units do when the compositor ends.
//!   - **On the installer's stick** there is no such manager. A connection to the socket that
//!     `ROUGE_READER_SOCKET` names is the reader: connected, it and the accessibility bus run; closed
//!     by us, they end; closed by the other end, the reader died and is connected to again, with the
//!     same bound on the starts.
//! - **What the compositor says of it in setup** (voice.rs), where the reader cannot: that it is
//!   turned on or off, and, where it has not asked for its keys after `LATE` or its starts are used
//!   up, one sentence that it does not work.
//!
//! **What the unit has to hold** (the base writes it): the reader as its main process (`Type=exec`),
//! `Restart=no` (the compositor restarts it), `StartLimitIntervalSec=0` (the compositor bounds the
//! starts, and a person may press the keys many times), `KillMode=control-group`, `TimeoutStopSec=1`
//! and `SendSIGKILL=yes` (a reader that hangs is gone within a second or two), and
//! `PartOf=graphical-session.target` (it ends with the session).

use std::{
    collections::VecDeque,
    fs::File,
    future::{Future, poll_fn},
    io::{self, Read, Write},
    os::{
        fd::{AsRawFd, FromRawFd, OwnedFd},
        unix::net::UnixStream,
    },
    path::{Path, PathBuf},
    sync::mpsc,
    task::Poll,
    thread,
    time::Duration,
};

use smithay::{
    input::keyboard::{ModifiersState, keysyms},
    reexports::calloop::{
        LoopHandle,
        channel::{Event, Sender, channel},
        timer::{TimeoutAction, Timer},
    },
};
use tokio::{
    sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel},
    time::Instant,
};
use zbus::{
    Connection, MatchRule, MessageStream,
    message::Type,
    zvariant::{OwnedObjectPath, OwnedValue},
};

use crate::{
    login::{in_time, next_of},
    shortcut_key::{FileId, object_and_id},
    state::Comp,
    test_hooks::{self, Hook},
};

const NAME: &str = "screen-reader.json";
const IS_ON: &str = "isOn";
const UNIT: &str = "rouge-screen-reader.service";
const UNIT_PATH: &str = "/org/freedesktop/systemd1/unit/rouge_2dscreen_2dreader_2eservice";
const BUS: &str = "org.freedesktop.DBus";
const PROPERTIES: &str = "org.freedesktop.DBus.Properties";
const SYSTEMD: &str = "org.freedesktop.systemd1";
const PATH: &str = "/org/freedesktop/systemd1";
const MANAGER: &str = "org.freedesktop.systemd1.Manager";
const UNIT_IFACE: &str = "org.freedesktop.systemd1.Unit";
const NO_SUCH_UNIT: &str = "org.freedesktop.systemd1.NoSuchUnit";

/// Where the reader's socket is on the installer's stick. Read in the stick's session alone.
const STICK: &str = "ROUGE_READER_SOCKET";
/// How long the setup waits for a reader that was asked for, before it says that it does not work. (A
/// slow stick has it too.)
const LATE: Duration = Duration::from_secs(30);
/// So many starts in `WITHIN`, and no more.
const STARTS: usize = 5;
const WITHIN: Duration = Duration::from_secs(60);
/// The pause before the next start.
const PAUSE: Duration = Duration::from_secs(1);
/// The voice's target, where nobody is signed in (voice.rs).
const TARGET: &str = "rouge-voice.target";
/// The pause before a failed order of the target is given again: the manager takes no more than five
/// starts of it in ten seconds. After `STARTS` of them the longer one, for as long as the reader is wished.
const TARGET_PAUSE: Duration = Duration::from_millis(2500);
const TARGET_PAUSE_LONG: Duration = Duration::from_secs(30);
/// When a unit that is down with an order pending is looked at again.
const AGAIN: Duration = Duration::from_millis(500);
/// The shortest time between two reads of the file, and the wait when nothing can be watched.
const BETWEEN: Duration = Duration::from_millis(100);
const UNWATCHED: i32 = 30_000;

/// Whether the key is one that turns the reader on or off: Command-F5, or Command-Option-S.
/// `first` is the key's first-level symbol.
pub fn is_key(first: Option<u32>, letter: impl FnOnce() -> Option<char>, held: &ModifiersState) -> bool {
    if !held.logo || held.ctrl || held.shift {
        return false;
    }
    if held.alt { letter() == Some('s') } else { first == Some(keysyms::KEY_F5) }
}

/// The wish for the unit: whether it is to run, and which wish this is.
type Wish = (bool, u64);

/// What starts and stops the reader.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum Reach {
    /// The unit at the service manager of this session, a person's.
    #[default]
    Unit,
    /// The unit at the service manager of the setup of a new computer, with the voice's target before it.
    Setup,
    /// The socket of the installer's stick.
    Socket(PathBuf),
    /// A stick that names no socket: nothing starts a reader, and it is told as one that does not come.
    Nowhere,
    /// Nothing: the sign-in screen.
    Wish,
}

/// What starts the reader where nobody is signed in. `socket`: what `STICK` says.
fn reach_of(is_setup: bool, is_stick: bool, socket: Option<std::ffi::OsString>) -> Reach {
    match (is_setup, is_stick) {
        (false, _) => Reach::Wish,
        (true, false) => Reach::Setup,
        (true, true) => socket.filter(|path| !path.is_empty()).map_or(Reach::Nowhere, |path| Reach::Socket(path.into())),
    }
}

/// The compositor's side.
#[derive(Default)]
pub struct Switch {
    /// The keys are the compositor's.
    is_enabled: bool,
    /// Nobody is signed in: no file.
    is_nobodys: bool,
    reach: Reach,
    /// That the reader does not work has been said since the person's last word.
    is_told_failed: bool,
    /// The person's wish, as kept.
    is_wanted: bool,
    /// How often the person said it: what the file said before the last of these comes too late.
    said: u64,
    /// The unit did not stay up, and it is off until asked again.
    is_given_up: bool,
    /// Whether the unit was last wished to run, and the number of that wish.
    runs: bool,
    wish: u64,
    file: Option<(mpsc::Sender<(bool, u64)>, UnixStream)>,
    service: Option<UnboundedSender<Wish>>,
}

impl Switch {
    pub fn is_enabled(&self) -> bool {
        self.is_enabled
    }

    pub fn is_nobodys(&self) -> bool {
        self.is_nobodys
    }

    pub fn is_on(&self) -> bool {
        self.is_wanted && !self.is_given_up
    }

    /// On from the start, as the computer's kept word says (reader_kept.rs): the sign-in screen's.
    pub fn remembers(&mut self) {
        self.is_wanted = true;
    }

    pub fn is_given_up(&self) -> bool {
        self.is_given_up
    }

    /// The person's last word, which is what is kept: also where the reader did not stay up.
    pub fn wish(&self) -> bool {
        self.is_wanted
    }

    /// The setup of a new computer or the installer's stick: a reader runs there, and nobody is signed in.
    pub fn is_setup(&self) -> bool {
        self.is_nobodys && self.reach != Reach::Wish
    }

    /// Whether the sentence that the reader does not work is still to be said; from now on it is not.
    pub fn takes_failed(&mut self) -> bool {
        self.is_setup() && !std::mem::replace(&mut self.is_told_failed, true)
    }

    /// The keys from now on, in a session that is nobody's, with what starts the reader there.
    pub fn keeps_keys_for_nobody(&mut self, reach: Reach) {
        // (A unit that runs from before our start is told to stop by the first look, `moves`.)
        self.runs = reach == Reach::Setup;
        (self.is_enabled, self.is_nobodys, self.reach) = (true, true, reach);
    }

    /// The file said `is_on` after the person's word number `after`. False: there is a newer one.
    fn takes_file(&mut self, is_on: bool, after: u64) -> bool {
        if after != self.said {
            return false;
        }
        (self.is_wanted, self.is_given_up) = (is_on, false);
        true
    }

    fn says(&mut self, is_on: bool) {
        (self.is_wanted, self.is_given_up, self.is_told_failed) = (is_on, false, false);
        self.said += 1;
    }

    /// The service thread gave up on the wish `wish`. False: there is a newer one.
    fn takes_given_up(&mut self, wish: u64) -> bool {
        let is_newest = wish == self.wish && self.runs;
        self.is_given_up |= is_newest;
        is_newest
    }

    /// The wish for the unit, where it is another than before.
    fn moves(&mut self, is_locked: bool) -> Option<Wish> {
        if matches!(self.reach, Reach::Wish | Reach::Nowhere) {
            return None;
        }
        let run = self.is_enabled && self.is_on() && !is_locked;
        // (With the reader on, the thread is told at the start even behind the lock: the unit may
        // still run from before.)
        if run == self.runs && (self.wish > 0 || !self.is_on()) {
            return None;
        }
        self.runs = run;
        self.wish += 1;
        Some((run, self.wish))
    }
}

impl Comp {
    /// The keys, or our own shell: the reader on or off from now on.
    pub fn reader_switch_set(&mut self, is_on: bool) {
        if !self.reader_switch.is_enabled {
            return;
        }
        let was = self.reader_switch.is_on();
        self.reader_switch.says(is_on);
        if let Some((writes, wake)) = &mut self.reader_switch.file {
            // (A full pipe has its wake in it already.)
            _ = writes.send((is_on, self.reader_switch.said));
            _ = wake.write(&[0]);
        }
        self.reader_switch_moved(was);
        if is_on && !was && self.reader_switch.is_setup() {
            self.reader_switch_waits();
        }
    }

    /// The setup waits `LATE` for the reader that was asked for, then says that it does not work.
    fn reader_switch_waits(&mut self) {
        let said = self.reader_switch.said;
        let late = test_hooks::parsed(Hook::ReaderLateMs).map_or(LATE, Duration::from_millis);
        let timer = self.handle.insert_source(Timer::from_duration(late), move |_, _, state: &mut Comp| {
            let switch = &state.reader_switch;
            if switch.said == said && switch.is_on() && !state.reader.is_up() && state.reader_switch.takes_failed() {
                tracing::warn!("the screen reader has not asked for its keys yet");
                state.voice_reader_failed();
            }
            TimeoutAction::Drop
        });
        if let Err(e) = timer {
            tracing::warn!("a reader that does not come is not said: {e}");
        }
    }

    pub fn reader_switch_toggle(&mut self) {
        self.reader_switch_set(!self.reader_switch.is_on());
    }

    /// The wish, or the lock, may have moved.
    pub fn reader_switch_settle(&mut self) {
        let is_locked = self.lock.is_shut();
        let Some(wish) = self.reader_switch.moves(is_locked) else { return };
        // At once, whatever the unit does.
        self.reader.shuts(!wish.0);
        // (A thread that ended by a fault leaves its end of this closed.)
        if self.reader_switch.service.as_ref().is_some_and(|service| service.send(wish).is_ok()) {
            return;
        }
        match serve(&self.handle, self.reader_switch.reach.clone()) {
            Ok(service) => {
                _ = service.send(wish);
                self.reader_switch.service = Some(service);
            }
            Err(e) => self.reader_switch_given_up(wish.1, &e),
        }
    }

    /// `was`: whether it was on before what changed now.
    fn reader_switch_moved(&mut self, was: bool) {
        let is_on = self.reader_switch.is_on();
        if was != is_on {
            tracing::info!("the screen reader is {}", if is_on { "on" } else { "off" });
            self.feed_update();
            self.voice_reader_moved();
        }
        self.reader_switch_settle();
    }

    fn reader_switch_given_up(&mut self, wish: u64, why: &str) {
        let was = self.reader_switch.is_on();
        if self.reader_switch.takes_given_up(wish) {
            tracing::warn!("the screen reader is off: its unit does not stay up ({why})");
            self.reader_switch_moved(was);
        }
    }
}

/// The keys in a session that is nobody's: the sign-in screen, or, with `is_setup`, one of the two
/// setups.
pub fn start_for_nobody(state: &mut Comp, is_setup: bool, is_stick: bool) {
    state.reader_switch.keeps_keys_for_nobody(reach_of(is_setup, is_stick, std::env::var_os(STICK)));
    if is_setup {
        state.reader.shuts(true);
        state.reader_switch_settle();
    }
}

/// Follows the kept choice in `folder` (None: the person's), and starts and stops the unit by it.
pub fn start(state: &mut Comp, folder: Option<std::ffi::OsString>) -> io::Result<()> {
    let folder = match folder {
        Some(folder) => PathBuf::from(folder),
        None => PathBuf::from(std::env::var_os("HOME").ok_or(io::ErrorKind::NotFound)?).join("config/desktop"),
    };
    // The keys work also where the choice cannot be kept.
    state.reader_switch.is_enabled = true;
    // Off until it is said to be on, also for a reader that runs from before. (The check of the reader's
    // keys has a reader and no unit.)
    if test_hooks::var_os(Hook::ReaderPid).is_none() {
        state.reader.shuts(true);
    }
    let (tell, told) = channel();
    state
        .handle
        .insert_source(told, |event, _, state: &mut Comp| {
            let Event::Msg((is_on, after)) = event else { return };
            let was = state.reader_switch.is_on();
            if state.reader_switch.takes_file(is_on, after) {
                state.reader_switch_moved(was);
            }
        })
        .map_err(|e| io::Error::other(e.to_string()))?;
    let (writes, written) = mpsc::channel();
    let (wake, woken) = UnixStream::pair()?;
    wake.set_nonblocking(true)?;
    woken.set_nonblocking(true)?;
    state.reader_switch.file = Some((writes, wake));
    thread::Builder::new().name("reader-choice".into()).spawn(move || follows(&folder, &tell, &written, woken))?;
    Ok(())
}

/// What the file says, and which file it was. None: nothing that can be taken.
fn read(file: &Path) -> Option<(bool, FileId)> {
    let (said, id) = object_and_id(file).ok()??;
    Some((said.get(IS_ON)?.as_bool()?, id))
}

/// Writes the choice: whole, under the folder's lock as the settings' helper takes it, what else
/// the file says kept. The file that was made.
fn keep(folder: &Path, is_on: bool) -> io::Result<Option<FileId>> {
    std::fs::create_dir_all(folder)?;
    let held = File::open(folder)?;
    held.lock()?;
    let file = folder.join(NAME);
    let mut said = object_and_id(&file).ok().flatten().map(|(said, _)| said).unwrap_or_default();
    said.insert(IS_ON.into(), is_on.into());
    let new = folder.join(format!(".{NAME}.new"));
    _ = std::fs::remove_file(&new);
    let written = File::create_new(&new).and_then(|mut to| {
        writeln!(to, "{}", serde_json::Value::Object(said))?;
        to.sync_all()
    });
    written.and_then(|()| std::fs::rename(&new, &file)).inspect_err(|_| _ = std::fs::remove_file(&new))?;
    held.sync_all()?;
    Ok(read(&file).map(|(_, id)| id))
}

/// The one thread that reads and writes the file, so that it never takes its own write for another's.
fn follows(folder: &Path, tell: &Sender<(bool, u64)>, writes: &mpsc::Receiver<(bool, u64)>, mut woken: UnixStream) {
    // SAFETY: a plain libc call, and a new descriptor of our own.
    let inotify = match unsafe { libc::inotify_init1(libc::IN_CLOEXEC | libc::IN_NONBLOCK) } {
        ..0 => None,
        // SAFETY: it is open, and nobody else's.
        fd => Some(unsafe { OwnedFd::from_raw_fd(fd) }),
    };
    let file = folder.join(NAME);
    let (mut above, mut seen, mut last) = (Vec::new(), None, 0);
    loop {
        // Watched first and read second: a change between the two is an event already waiting.
        let is_watched = inotify.as_ref().is_some_and(|i| crate::layout::watch(i, folder, &mut above).is_ok());
        // What the person has just asked goes before what the file says.
        let mut wish = None;
        while let Ok(newer) = writes.try_recv() {
            wish = Some(newer);
        }
        if let Some((is_on, number)) = wish {
            last = number;
            match keep(folder, is_on) {
                Ok(id) => seen = id,
                Err(e) => {
                    tracing::warn!("{NAME} is not written: {e}");
                    // What it still says is no word of another's.
                    seen = read(&file).map(|(_, id)| id);
                }
            }
        } else if let Some((is_on, id)) = read(&file)
            && seen != Some(id)
        {
            seen = Some(id);
            if tell.send((is_on, last)).is_err() {
                return;
            }
        }
        let watch = inotify.as_ref().map_or(-1, AsRawFd::as_raw_fd);
        let mut polls = [libc::pollfd { fd: woken.as_raw_fd(), events: libc::POLLIN, revents: 0 }, libc::pollfd { fd: watch, events: libc::POLLIN, revents: 0 }];
        // SAFETY: two entries of a local array; a descriptor below 0 is passed over.
        unsafe { libc::poll(polls.as_mut_ptr(), 2, if is_watched { -1 } else { UNWATCHED }) };
        let mut buf = [0u8; 4096];
        // The compositor is gone.
        if matches!(woken.read(&mut buf), Ok(0)) {
            return;
        }
        if polls[1].revents != 0 {
            // SAFETY: reading into a local buffer of its size; the events are not parsed.
            unsafe { libc::read(watch, buf.as_mut_ptr().cast(), buf.len()) };
            // (Unless the person asked: that waits for nothing.)
            if polls[0].revents == 0 {
                thread::sleep(BETWEEN);
            }
        }
    }
}

/// What the service thread knows, whichever connection it is on.
#[derive(Default)]
struct Known {
    wish: Wish,
    /// An off has not been given to the manager yet.
    must_stop: bool,
    /// We stopped the unit, and have not started it since.
    is_stopped: bool,
    /// We started the unit, and no off came since: one that runs may stay.
    is_ours: bool,
    starts: VecDeque<Instant>,
    /// Since our last start the unit has not been seen down.
    is_started: bool,
    not_before: Option<Instant>,
    why: String,
    /// The setup of a new computer: the voice's target is ordered before the reader.
    is_setup: bool,
    /// How often that order has failed since the last wish, and when it is given again.
    target_failed: usize,
    target_due: Option<Instant>,
    /// The reader was started without its voice's target: it is owed a restart once the target is taken.
    is_voiceless: bool,
}

impl Known {
    fn takes(&mut self, wish: Wish) {
        if wish.0 {
            // A wish of the person's, or of the lock's end: all the starts again.
            self.starts.clear();
            self.not_before = None;
        } else {
            (self.is_ours, self.is_started, self.is_voiceless) = (false, false, false);
        }
        self.must_stop = !wish.0;
        (self.target_failed, self.target_due) = (0, None);
        self.wish = wish;
    }

    /// How the reader's start is ordered: a running one does not hear a StartUnit.
    fn start_member(&self) -> &'static str {
        if self.is_ours && !self.is_voiceless { "StartUnit" } else { "RestartUnit" }
    }

    /// The manager took an order of the reader's start, `member`.
    fn reader_taken(&mut self, member: &str) {
        self.is_voiceless &= !(member == "RestartUnit" && self.target_failed == 0);
    }

    fn target_taken(&mut self) {
        (self.target_failed, self.target_due) = (0, None);
    }

    fn target_refused(&mut self, now: Instant) {
        self.target_failed += 1;
        self.target_due = Some(now + if self.target_failed < STARTS { TARGET_PAUSE } else { TARGET_PAUSE_LONG });
        self.is_voiceless = true;
    }

    /// Whether another start may be tried now; false: that was the last, and the wish is over.
    fn may_start(&mut self, now: Instant) -> bool {
        while self.starts.front().is_some_and(|at| now.duration_since(*at) >= WITHIN) {
            self.starts.pop_front();
        }
        if self.starts.len() >= STARTS {
            self.wish.0 = false;
            self.must_stop = true;
            return false;
        }
        self.starts.push_back(now);
        true
    }

    /// The unit is down, or could not be asked for.
    fn is_down(&mut self, why: impl Into<String>) {
        self.is_started = false;
        self.not_before = Some(Instant::now() + PAUSE);
        self.why = why.into();
    }
}

/// What is sent to it is the wish for the unit.
fn serve(handle: &LoopHandle<'static, Comp>, reach: Reach) -> Result<UnboundedSender<Wish>, String> {
    let (tell, told) = channel::<(u64, String)>();
    let heard = |event: Event<(u64, String)>, _: &mut (), state: &mut Comp| {
        if let Event::Msg((wish, why)) = event {
            state.reader_switch_given_up(wish, &why);
        }
    };
    handle.insert_source(told, heard).map_err(|e| e.to_string())?;
    let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build().map_err(|e| e.to_string())?;
    let (wish, mut wishes) = unbounded_channel();
    let serves = move || {
        let mut known = Known { is_setup: reach == Reach::Setup, ..Known::default() };
        runtime.block_on(async {
            if let Reach::Socket(path) = &reach {
                return holds(path, &tell, &mut wishes, &mut known).await;
            }
            while let Err(e) = follow(&tell, &mut wishes, &mut known).await {
                tracing::debug!("the service manager is not there for the screen reader: {e}");
                known.is_down(e.to_string());
                // With nothing to run and nothing to stop, nothing is tried until the next wish.
                if !known.wish.0 && !known.must_stop {
                    let Some(newer) = wishes.recv().await else { return };
                    known.takes(newer);
                } else {
                    // (No start of the reader's: it is tried as long as it is wished.)
                    tokio::time::sleep(PAUSE).await;
                    while let Ok(newer) = wishes.try_recv() {
                        known.takes(newer);
                    }
                }
            }
        });
    };
    thread::Builder::new().name("reader-unit".into()).spawn(serves).map(|_| wish).map_err(|e| e.to_string())
}

enum Line {
    /// None: the compositor is gone.
    Wish(Option<Wish>),
    /// The other end closed it.
    Lost,
    Due,
}

/// The stick's way: the connection is the reader. Returns as the compositor is gone.
async fn holds(path: &Path, tell: &Sender<(u64, String)>, wishes: &mut UnboundedReceiver<Wish>, known: &mut Known) {
    let mut line: Option<tokio::net::UnixStream> = None;
    loop {
        while let Ok(newer) = wishes.try_recv() {
            known.takes(newer);
        }
        // Off, also one that a newer on has followed: the reader of before ends.
        if !known.is_ours {
            line = None;
            known.must_stop = false;
        }
        if known.wish.0 && line.is_none() && known.not_before.is_none_or(|at| at <= Instant::now()) {
            if !known.may_start(Instant::now()) {
                line = None;
                _ = tell.send((known.wish.1, known.why.clone()));
                continue;
            }
            match in_time(tokio::net::UnixStream::connect(path)).await {
                Ok(Ok(stream)) => {
                    (line, known.is_ours, known.not_before) = (Some(stream), true, None);
                }
                Ok(Err(e)) => known.is_down(e.to_string()),
                Err(e) => known.is_down(e.to_string()),
            }
            continue;
        }
        let start_at = known.not_before.filter(|_| known.wish.0 && line.is_none());
        let mut sleep = std::pin::pin!(start_at.map(tokio::time::sleep_until));
        let next = poll_fn(|cx| {
            if let Poll::Ready(wish) = wishes.poll_recv(cx) {
                return Poll::Ready(Line::Wish(wish));
            }
            // (What the other end writes says nothing; only its end counts.)
            while let Some(Poll::Ready(ready)) = line.as_ref().map(|line| line.poll_read_ready(cx)) {
                let mut part = [0; 64];
                match ready.and_then(|()| line.as_ref().map_or(Ok(0), |line| line.try_read(&mut part))) {
                    Ok(0) => return Poll::Ready(Line::Lost),
                    Ok(_) => {}
                    Err(e) if e.kind() == io::ErrorKind::WouldBlock => {}
                    Err(_) => return Poll::Ready(Line::Lost),
                }
            }
            match sleep.as_mut().as_pin_mut().map(|sleep| sleep.poll(cx)) {
                Some(Poll::Ready(())) => Poll::Ready(Line::Due),
                _ => Poll::Pending,
            }
        });
        match next.await {
            Line::Wish(None) => return,
            Line::Wish(Some(newer)) => known.takes(newer),
            Line::Lost => {
                line = None;
                known.is_down("it closed the connection");
            }
            Line::Due => {}
        }
    }
}

enum Next {
    /// None: the compositor is gone.
    Wish(Option<Wish>),
    Changed,
    /// Another service manager has the name, or none.
    Another,
    Due,
}

/// On one connection. Ok: the compositor is gone.
async fn follow(tell: &Sender<(u64, String)>, wishes: &mut UnboundedReceiver<Wish>, known: &mut Known) -> zbus::Result<()> {
    let (bus, mut owners, mut changes) = in_time(async {
        let bus = Connection::session().await?;
        let rule = MatchRule::builder().msg_type(Type::Signal).sender(BUS)?.interface(BUS)?.member("NameOwnerChanged")?;
        let owners = MessageStream::for_match_rule(rule.arg(0, SYSTEMD)?.build(), &bus, None).await?;
        let rule = MatchRule::builder().msg_type(Type::Signal).sender(SYSTEMD)?.path(UNIT_PATH)?.interface(PROPERTIES)?.member("PropertiesChanged")?;
        let changes = MessageStream::for_match_rule(rule.arg(0, UNIT_IFACE)?.build(), &bus, None).await?;
        // Without it no change of a unit is told.
        bus.call_method(Some(SYSTEMD), PATH, Some(MANAGER), "Subscribe", &()).await?;
        zbus::Result::Ok((bus, owners, changes))
    })
    .await??;
    // When the unit is to be looked at.
    let mut look: Option<Instant> = None;
    loop {
        while let Ok(newer) = wishes.try_recv() {
            known.takes(newer);
        }
        if known.must_stop {
            if !known.is_stopped
                && let Err(why) = order(&bus, "StopUnit", UNIT).await?
                && why != NO_SUCH_UNIT
            {
                return Err(zbus::Error::Failure(why));
            }
            (known.must_stop, known.is_stopped, look) = (false, true, None);
            continue;
        }
        let is_due = known.not_before.is_none_or(|at| at <= Instant::now());
        if known.wish.0 && !known.is_started && is_due {
            if !known.may_start(Instant::now()) {
                _ = tell.send((known.wish.1, known.why.clone()));
                continue;
            }
            known.is_stopped = false;
            // First, on this connection (the module's top).
            if known.is_setup {
                order_target(&bus, known).await;
            }
            let member = known.start_member();
            match order(&bus, member, UNIT).await? {
                Ok(()) => {
                    known.reader_taken(member);
                    (known.is_started, known.is_ours, known.not_before) = (true, true, None);
                    look = Some(Instant::now());
                }
                Err(why) => known.is_down(why),
            }
            continue;
        }
        // A reader that was started without its voice's target: it again, and then the reader anew.
        let target_at = known.target_due.filter(|_| known.wish.0 && known.is_started);
        if target_at.is_some_and(|at| at <= Instant::now()) {
            if order_target(&bus, known).await {
                match order(&bus, "RestartUnit", UNIT).await? {
                    Ok(()) => {
                        known.reader_taken("RestartUnit");
                        look = Some(Instant::now());
                    }
                    Err(why) => known.is_down(why),
                }
            }
            continue;
        }
        if look.is_some_and(|at| at <= Instant::now()) {
            look = None;
            if known.is_started {
                match in_time(state_of(&bus)).await?? {
                    (true, false) => known.is_down("it ended, or failed as it started"),
                    (true, true) => look = Some(Instant::now() + AGAIN),
                    (false, _) => {}
                }
            }
            continue;
        }
        let start_at = known.not_before.filter(|_| known.wish.0 && !known.is_started);
        let due = look.into_iter().chain(start_at).chain(target_at).min();
        let mut sleep = std::pin::pin!(due.map(tokio::time::sleep_until));
        let next = poll_fn(|cx| {
            if let Poll::Ready(wish) = wishes.poll_recv(cx) {
                return Poll::Ready(Ok(Next::Wish(wish)));
            }
            if let Poll::Ready(change) = next_of(&mut changes, cx) {
                return Poll::Ready(change.map(|_| Next::Changed));
            }
            if let Poll::Ready(owner) = next_of(&mut owners, cx) {
                return Poll::Ready(owner.map(|_| Next::Another));
            }
            match sleep.as_mut().as_pin_mut().map(|sleep| sleep.poll(cx)) {
                Some(Poll::Ready(())) => Poll::Ready(Ok(Next::Due)),
                _ => Poll::Pending,
            }
        });
        match next.await? {
            Next::Wish(None) => return Ok(()),
            Next::Wish(Some(newer)) => known.takes(newer),
            Next::Changed => look = Some(Instant::now()),
            Next::Due => {}
            Next::Another => return Err(zbus::Error::Failure("the service manager started again".into())),
        }
    }
}

/// Orders the voice's target, and keeps when it is to be ordered again. Its job is not waited for; its
/// answer says whether the manager took the order.
async fn order_target(bus: &Connection, known: &mut Known) -> bool {
    // (No answer is a failure too: a connection that is gone, the reader's own order finds.)
    let Err(why) = order(bus, "StartUnit", TARGET).await.unwrap_or_else(|e| Err(e.to_string())) else {
        known.target_taken();
        return true;
    };
    if known.target_failed == 0 {
        tracing::warn!("the voice's target is not ordered before the reader: {why}");
    }
    known.target_refused(Instant::now());
    false
}

/// The inner error: the manager says no, and the name of why.
async fn order(bus: &Connection, member: &str, unit: &str) -> zbus::Result<Result<(), String>> {
    match in_time(bus.call_method(Some(SYSTEMD), PATH, Some(MANAGER), member, &(unit, "replace"))).await? {
        Ok(_) => Ok(Ok(())),
        Err(zbus::Error::MethodError(why, ..)) => Ok(Err(why.to_string())),
        Err(e) => Err(e),
    }
}

/// Whether the unit is down, and whether an order for it is pending.
async fn state_of(bus: &Connection) -> zbus::Result<(bool, bool)> {
    let get = async |property: &str| -> zbus::Result<Option<OwnedValue>> {
        match bus.call_method(Some(SYSTEMD), UNIT_PATH, Some(PROPERTIES), "Get", &(UNIT_IFACE, property)).await {
            Ok(said) => Ok(Some(said.body().deserialize()?)),
            // (Forgotten already.)
            Err(zbus::Error::MethodError(..)) => Ok(None),
            Err(e) => Err(e),
        }
    };
    // The job first: once none is left, the state that is read after it is how the last one ended.
    let job = match get("Job").await? {
        Some(job) => <(u32, OwnedObjectPath)>::try_from(job).map_or(0, |job| job.0),
        None => 0,
    };
    let Some(state) = get("ActiveState").await? else { return Ok((true, false)) };
    let is_down = matches!(<&str>::try_from(&*state), Ok("inactive" | "failed"));
    Ok((is_down, job != 0))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn switch() -> Switch {
        Switch { is_enabled: true, ..Switch::default() }
    }

    #[test]
    fn the_two_keys_and_no_other() {
        let held = |logo, alt, ctrl, shift| ModifiersState { logo, alt, ctrl, shift, ..ModifiersState::default() };
        let is = |first, letter, held: ModifiersState| is_key(Some(first), || letter, &held);
        assert!(is(keysyms::KEY_F5, None, held(true, false, false, false)));
        assert!(is(keysyms::KEY_s, Some('s'), held(true, true, false, false)));
        for (first, letter, held) in [
            (keysyms::KEY_F5, None, held(false, false, false, false)),
            (keysyms::KEY_F5, None, held(true, true, false, false)),
            (keysyms::KEY_F5, None, held(true, false, true, false)),
            (keysyms::KEY_s, Some('s'), held(true, false, false, false)),
            (keysyms::KEY_s, Some('s'), held(true, true, false, true)),
            (keysyms::KEY_s, Some('s'), held(false, true, false, false)),
            (keysyms::KEY_a, Some('a'), held(true, true, false, false)),
        ] {
            assert!(!is(first, letter, held), "{first:x} {held:?}");
        }
    }

    #[test]
    fn quick_presses_settle_on_the_last() {
        let mut switch = switch();
        // (One that we started, and that runs.)
        let mut known = Known { is_ours: true, is_started: true, ..Known::default() };
        for is_on in [true, false, true, false, true] {
            switch.says(is_on);
            known.takes(switch.moves(false).unwrap());
        }
        assert_eq!(known.wish, (true, 5));
        assert!(!known.must_stop && !known.is_ours, "an off between two orders is forgotten: a reader that hangs stays");
    }

    #[test]
    fn where_nobody_is_signed_in_it_is_a_wish_alone() {
        let mut switch = Switch::default();
        switch.keeps_keys_for_nobody(Reach::Wish);
        assert!(switch.is_enabled() && !switch.is_on(), "not off at the start");
        assert!(!switch.is_setup() && !switch.takes_failed());
        for (is_on, is_locked) in [(true, true), (false, true), (true, false), (false, false), (true, false)] {
            switch.says(is_on);
            assert_eq!((switch.is_on(), switch.moves(is_locked)), (is_on, None), "a unit is asked for");
        }
    }

    #[test]
    fn in_setup_it_runs_as_wished_and_one_from_before_is_stopped() {
        let mut switch = Switch::default();
        switch.keeps_keys_for_nobody(Reach::Setup);
        assert_eq!(switch.moves(false), Some((false, 1)), "a reader from before stays");
        switch.says(true);
        assert_eq!(switch.moves(false), Some((true, 2)));
        assert!(switch.takes_failed() && !switch.takes_failed(), "said twice for one wish");
        switch.says(false);
        assert_eq!(switch.moves(false), Some((false, 3)));
        assert!(switch.takes_failed(), "not said for a new wish");
        let mut stick = Switch::default();
        stick.keeps_keys_for_nobody(Reach::Socket("/nowhere".into()));
        assert_eq!(stick.moves(false), None);
        stick.says(true);
        assert_eq!(stick.moves(false), Some((true, 1)));
    }

    #[test]
    fn locked_it_does_not_run_and_the_wish_holds() {
        let mut switch = switch();
        switch.says(true);
        assert_eq!(switch.moves(false), Some((true, 1)));
        // Locked while it starts.
        assert_eq!(switch.moves(true), Some((false, 2)));
        assert_eq!(switch.moves(true), None);
        // Off and on at the locked screen start nothing.
        for is_on in [false, true] {
            switch.says(is_on);
            assert_eq!(switch.moves(true), None);
        }
        // Unlocked while it stops.
        assert_eq!(switch.moves(false), Some((true, 3)));
        // Off at the locked screen holds after it.
        switch.moves(true);
        switch.says(false);
        assert_eq!((switch.moves(true), switch.moves(false)), (None, None));
    }

    #[test]
    fn the_kept_choice_starts_it_and_a_key_before_it_holds() {
        let mut kept = switch();
        assert!(kept.takes_file(true, 0));
        assert_eq!(kept.moves(false), Some((true, 1)));
        // Behind the lock the thread hears of it too: the unit may run from before.
        let mut locked = switch();
        locked.takes_file(true, 0);
        assert_eq!(locked.moves(true), Some((false, 1)));
        let mut pressed = switch();
        pressed.says(true);
        assert!(!pressed.takes_file(false, 0) && pressed.is_on(), "what the file said before a key undoes it");
        assert!(pressed.takes_file(false, 1) && !pressed.is_on(), "another's later word is not taken");
        let mut nobody = Switch::default();
        nobody.keeps_keys_for_nobody(Reach::Wish);
        assert!(nobody.takes_file(true, 0) && nobody.is_on());
        assert_eq!(nobody.moves(false), None, "it runs at the sign-in screen");
    }

    #[test]
    fn a_reader_that_keeps_ending_is_off_after_a_few_starts() {
        let mut switch = switch();
        switch.says(true);
        let mut known = Known::default();
        known.takes(switch.moves(false).unwrap());
        let began = Instant::now();
        assert!((0..STARTS as u64).all(|i| known.may_start(began + Duration::from_secs(i))));
        assert!(!known.may_start(began + Duration::from_secs(10)) && !known.wish.0 && known.must_stop);
        // A word on an older wish says nothing.
        assert!(!switch.takes_given_up(0) && switch.is_on());
        assert!(switch.takes_given_up(1) && !switch.is_on());
        assert!(switch.is_wanted, "the kept choice stays");
        assert_eq!(switch.moves(false), Some((false, 2)));
        // Asked again, all the starts are there again.
        switch.says(true);
        known.takes(switch.moves(false).unwrap());
        assert!(known.may_start(began + Duration::from_secs(11)));
        // Ends that are far apart are not counted together.
        let mut known = Known::default();
        assert!((0..20).all(|i| known.may_start(began + WITHIN / 4 * i)));
    }

    #[test]
    fn a_restart_stays_owed_until_one_is_taken() {
        let mut known = Known { is_setup: true, ..Known::default() };
        known.takes((true, 1));
        let now = Instant::now();
        // The target refused, the reader started all the same.
        known.target_refused(now);
        let member = known.start_member();
        known.reader_taken(member);
        known.is_ours = true;
        assert_eq!(known.start_member(), "RestartUnit", "a reader with no voice is only started");
        // The target taken, and the restart is not (refused, or the connection went): it is still owed.
        known.target_taken();
        known.is_down("refused");
        assert_eq!(known.start_member(), "RestartUnit");
        known.reader_taken("RestartUnit");
        assert_eq!(known.start_member(), "StartUnit");
    }

    #[test]
    fn a_refused_target_is_tried_for_as_long_as_the_reader_is_wished() {
        let mut known = Known::default();
        let now = Instant::now();
        for n in 1..=3 * STARTS {
            known.target_refused(now);
            let pause = if n < STARTS { TARGET_PAUSE } else { TARGET_PAUSE_LONG };
            assert_eq!(known.target_due, Some(now + pause), "after {n}");
        }
    }

    #[test]
    fn what_is_kept_is_the_wish_also_of_a_reader_that_did_not_stay_up() {
        let mut switch = switch();
        switch.says(true);
        let (_, wish) = switch.moves(false).unwrap();
        assert!(switch.takes_given_up(wish) && !switch.is_on());
        assert!(switch.wish());
    }

    #[test]
    fn a_stick_with_no_socket_is_a_setup_whose_reader_does_not_come() {
        for socket in [None, Some("".into())] {
            let mut switch = Switch::default();
            switch.keeps_keys_for_nobody(reach_of(true, true, socket));
            switch.says(true);
            assert!(switch.is_setup() && switch.moves(false).is_none() && switch.takes_failed());
        }
        assert_eq!(reach_of(false, false, None), Reach::Wish);
        assert_eq!(reach_of(true, true, Some("/s".into())), Reach::Socket("/s".into()));
    }

    #[test]
    fn the_file_is_kept_whole_with_what_else_it_says() {
        let folder = std::env::temp_dir().join(format!("rouge-reader-kept-{}", std::process::id()));
        std::fs::create_dir(&folder).unwrap();
        let file = folder.join(NAME);
        std::fs::write(&file, r#"{"later":1}"#).unwrap();
        assert_eq!(read(&file), None);
        let id = keep(&folder, true).unwrap().unwrap();
        assert_eq!(read(&file), Some((true, id)));
        assert_eq!(std::fs::read_to_string(&file).unwrap(), "{\"isOn\":true,\"later\":1}\n");
        keep(&folder, false).unwrap();
        assert_eq!(read(&file).map(|r| r.0), Some(false));
        assert_eq!(std::fs::read_dir(&folder).unwrap().count(), 1);
        std::fs::remove_dir_all(&folder).unwrap();
    }
}
