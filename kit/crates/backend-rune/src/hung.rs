//! A piece of the desktop that hangs ends itself, so that our compositor starts it again (T2211;
//! docs/proposals/desktop-program.md, "A program that does not answer"). The app asks for it
//! (`kit.endsWhenHung`), and it is done only in a process that the compositor handed its connection.
//!
//! One thread asks a question: a turn of the thread that draws, which then pings the app's thread.
//! An answered question is followed by the next in [`REST`] ticks. An unanswered one is counted
//! every [`TICK`] and asked again, and at the limit the process ends.
//!
//! - **Ticks are counted, no clock is read.** A computer that slept, a process that was stopped or
//!   got no processor adds one tick, however long it was.
//! - **The thread takes no lock of ours**, as a thread that hangs may hold any. What it reads are
//!   counters and files of /proc, and the question to the app goes by way of the drawing thread.
//!   The renderer's queue for that thread has a lock of its own, held only to put in and take out.

use std::io::{Read, Write};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::{Duration, Instant};

const TICK: Duration = Duration::from_millis(2500);
/// Ticks between an answer and the next question.
const REST: u32 = 4;
/// Ticks a question may stand before the process ends: 10 s.
const LIMIT: u32 = 4;
/// The same for a question first asked before the first frame: 60 s. The longest start measured,
/// with every processor busy and an empty shader cache, stood 11 s.
const START_LIMIT: u32 = 24;

/// The last question asked, and the last one that the drawing thread has reached.
static ASKED: AtomicU64 = AtomicU64::new(0);
static DRAWN: AtomicU64 = AtomicU64::new(0);
/// The app's answers to any ping.
static PONGS: AtomicU64 = AtomicU64::new(0);
/// The two threads that are asked, by the kernel's number; 0 until they are first heard.
static DRAWING_THREAD: AtomicU64 = AtomicU64::new(0);
static APP_THREAD: AtomicU64 = AtomicU64::new(0);
static IS_SHOWN: AtomicBool = AtomicBool::new(false);
static STARTED: OnceLock<Instant> = OnceLock::new();

#[derive(Debug, PartialEq)]
enum Next {
    Rest,
    Again,
    End,
}

/// One question's ticks.
struct Question {
    limit: u32,
    missed: u32,
}

impl Question {
    /// A tick has passed. A traced process is someone's to hold.
    fn tick(&mut self, is_answered: bool, is_traced: bool) -> Next {
        if is_answered {
            return Next::Rest;
        }
        self.missed = if is_traced { 0 } else { self.missed + 1 };
        if self.missed >= self.limit { Next::End } else { Next::Again }
    }
}

/// [`TICK`]; the behaviour checks' build may be given a shorter one (`hooks`). The limits are
/// counts of it, and so go with it.
fn tick() -> Duration {
    #[cfg(feature = "test-hooks")]
    return hooks::tick();
    #[cfg(not(feature = "test-hooks"))]
    TICK
}

fn thread_id() -> u64 {
    // SAFETY: takes nothing and cannot fail.
    unsafe { libc::syscall(libc::SYS_gettid) as u64 }
}

/// The app answered a ping (on its thread).
pub(crate) fn answered() {
    APP_THREAD.store(thread_id(), Ordering::Release);
    #[cfg(feature = "test-hooks")]
    hooks::before_an_answer();
    PONGS.fetch_add(1, Ordering::AcqRel);
}

/// A surface's first frame is on the screen.
pub(crate) fn shown() {
    if let Some(at) = STARTED.get()
        && !IS_SHOWN.swap(true, Ordering::AcqRel)
    {
        eprintln!("kit: the first frame came {} ms after the start", at.elapsed().as_millis());
    }
}

/// From the program's start on.
pub(crate) fn start() {
    if STARTED.set(Instant::now()).is_err() {
        return;
    }
    let _ = std::thread::Builder::new().name("kit-hung".into()).spawn(watch);
}

fn ask() -> u64 {
    let question = ASKED.fetch_add(1, Ordering::AcqRel) + 1;
    // None until the renderer is made: the question then stands.
    if let Some(h) = crate::HANDLE.get() {
        h.update_if(move |_, _| {
            DRAWING_THREAD.store(thread_id(), Ordering::Release);
            DRAWN.fetch_max(question, Ordering::AcqRel);
            // Not an event the app has to answer: no busy window, and nothing for `inspect` to wait for.
            crate::emit(kit_core::protocol::Event::Ping { seq: crate::busy::sent_so_far() });
            false
        });
    }
    question
}

/// How late the kernel may wake this thread, to lay its wake-up beside others; 0 is the usual.
fn set_slack(nanoseconds: libc::c_ulong) {
    // SAFETY: a plain setting of this thread's own.
    unsafe { libc::prctl(libc::PR_SET_TIMERSLACK, nanoseconds) };
}

fn watch() {
    loop {
        let mut question = Question { limit: if IS_SHOWN.load(Ordering::Acquire) { LIMIT } else { START_LIMIT }, missed: 0 };
        let pongs = PONGS.load(Ordering::Acquire);
        // A hold begins just before a question of its own, never one asked again.
        #[cfg(feature = "test-hooks")]
        hooks::before_a_question();
        let first = ask();
        loop {
            std::thread::sleep(tick());
            if crate::busy::is_closing() {
                return;
            }
            let is_drawn = DRAWN.load(Ordering::Acquire) >= first;
            // With the app's JavaScript on the drawing thread, the one answers for both.
            let is_app = crate::rows::js_here() || PONGS.load(Ordering::Acquire) != pongs;
            match question.tick(is_drawn && is_app, is_traced()) {
                Next::Rest => break,
                // Again: a ping sent before the app had connected is lost.
                Next::Again => {
                    // Counted on time: the slack is for the rest, not for a program that hangs.
                    set_slack(0);
                    ask();
                }
                Next::End => end(is_drawn, question.limit),
            }
        }
        // Two fifths of a tick: a second of the shipped one.
        set_slack((tick() * 2 / 5).as_nanos() as libc::c_ulong);
        std::thread::sleep(tick() * REST);
    }
}

/// The start of a file of /proc, on the stack: nothing here may wait for a lock.
fn read<'a>(path: std::fmt::Arguments<'_>, buffer: &'a mut [u8]) -> &'a str {
    let mut name = [0u8; 64];
    let mut rest = &mut name[..];
    if rest.write_fmt(path).is_err() {
        return "";
    }
    let length = 64 - rest.len();
    let Ok(name) = std::str::from_utf8(&name[..length]) else { return "" };
    let count = std::fs::File::open(name).and_then(|mut f| f.read(buffer)).unwrap_or(0);
    // A character cut at the end of the buffer is left out.
    let bytes = &buffer[..count];
    std::str::from_utf8(bytes).unwrap_or_else(|e| std::str::from_utf8(&bytes[..e.valid_up_to()]).unwrap_or(""))
}

fn is_traced() -> bool {
    let mut buffer = [0u8; 1024];
    let status = read(format_args!("/proc/self/status"), &mut buffer);
    status.lines().find_map(|l| l.strip_prefix("TracerPid:")).is_some_and(|v| v.trim() != "0")
}

/// A thread's state letter and the number of the system call it is in, or `running`: nothing of
/// what it works on.
fn write_thread(line: &mut &mut [u8], name: &str, thread: &AtomicU64) {
    let id = thread.load(Ordering::Acquire);
    if id == 0 {
        let _ = write!(line, "{name} thread never heard");
        return;
    }
    let (mut stat, mut call) = ([0u8; 256], [0u8; 32]);
    let state = read(format_args!("/proc/self/task/{id}/stat"), &mut stat).rsplit_once(") ").and_then(|(_, r)| r.chars().next()).unwrap_or('?');
    let call = read(format_args!("/proc/self/task/{id}/syscall"), &mut call).split_whitespace().next().unwrap_or("?");
    let _ = write!(line, "{name} thread in state {state}, system call {call}");
}

/// Ends the process as a crash does, with one line, which our compositor keeps: no lock of ours, no
/// exit handler, and no core, which would hold what was on the screen.
fn end(is_drawn: bool, ticks: u32) -> ! {
    let mut buffer = [0u8; 320];
    let mut line = &mut buffer[..];
    let who = if is_drawn { "the app's thread" } else { "the drawing thread" };
    let _ = write!(line, "kit: hung: {who} did not answer for {} s, so the program ends (", (tick() * ticks).as_secs());
    write_thread(&mut line, "drawing", &DRAWING_THREAD);
    let _ = write!(line, "; ");
    write_thread(&mut line, "app's", &APP_THREAD);
    let _ = writeln!(line, ")");
    let length = 320 - line.len();
    // SAFETY: plain calls on our own standard error and a buffer of this length. Never waiting: a
    // pipe nobody reads would hold the end. `_exit` takes any status and does not return.
    unsafe {
        libc::fcntl(2, libc::F_SETFL, libc::fcntl(2, libc::F_GETFL) | libc::O_NONBLOCK);
        libc::write(2, buffer.as_ptr().cast(), length);
        libc::_exit(1)
    }
}

/// In the behaviour checks' build only: with KIT_TEST_HANG=PATH, a line written to that file holds a
/// thread once, from the next question on: `drawing` or `app`, that thread, for good, or for the
/// milliseconds that follow; `lock`, a lock that both come to wait for.
#[cfg(feature = "test-hooks")]
mod hooks {
    use std::sync::OnceLock;
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::time::Duration;

    /// KIT_TEST_HANG_TICK_MS, a whole number from 200 to 2500; else the shipped tick, with a line.
    pub(super) fn tick() -> Duration {
        static TICK: OnceLock<Duration> = OnceLock::new();
        *TICK.get_or_init(|| {
            let Some(given) = std::env::var_os("KIT_TEST_HANG_TICK_MS") else { return super::TICK };
            match given.to_str().and_then(|v| v.parse().ok()).filter(|ms| (200..=2500).contains(ms)) {
                Some(ms) => Duration::from_millis(ms),
                None => {
                    eprintln!("kit: KIT_TEST_HANG_TICK_MS is no whole number from 200 to 2500, and is left aside");
                    super::TICK
                }
            }
        })
    }

    /// How long the app's thread is to stand as it next answers, in ms; 0 is not at all.
    static APP_STANDS: AtomicU64 = AtomicU64::new(0);

    pub(super) fn before_a_question() {
        let Some(path) = std::env::var_os("KIT_TEST_HANG") else { return };
        let Ok(line) = std::fs::read_to_string(&path) else { return };
        let Some(line) = line.strip_suffix('\n') else { return };
        let _ = std::fs::remove_file(&path);
        eprintln!("kit: test hold: {line}");
        let (what, ms) = line.split_once(' ').unwrap_or((line, ""));
        let ms = ms.parse().unwrap_or(u64::MAX);
        match what {
            "app" => APP_STANDS.store(ms, Ordering::Release),
            "drawing" => on_drawing(move || std::thread::sleep(Duration::from_millis(ms))),
            "lock" => {
                let (held, is_held) = std::sync::mpsc::channel();
                std::thread::spawn(move || crate::busy::hold_the_log(held));
                let _ = is_held.recv();
                on_drawing(crate::busy::wait_for_the_log);
            }
            _ => {}
        }
    }

    pub(super) fn before_an_answer() {
        let ms = APP_STANDS.swap(0, Ordering::AcqRel);
        std::thread::sleep(Duration::from_millis(ms));
    }

    fn on_drawing(run: impl FnOnce() + Send + 'static) {
        if let Some(h) = crate::HANDLE.get() {
            h.update_if(move |_, _| {
                run();
                false
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{LIMIT, Next, Question, REST, START_LIMIT, TICK};

    /// What a program ships with: the checks' shorter tick changes none of these.
    #[test]
    fn the_shipped_tick_and_limits() {
        assert_eq!(TICK, std::time::Duration::from_millis(2500));
        assert_eq!((REST, LIMIT, START_LIMIT), (4, 4, 24));
    }

    #[test]
    fn a_question_ends_the_process_at_its_limit_and_no_sooner() {
        let mut q = Question { limit: 4, missed: 0 };
        for _ in 0..3 {
            assert_eq!(q.tick(false, false), Next::Again);
        }
        assert_eq!(q.tick(false, false), Next::End);
        assert_eq!(Question { limit: 4, missed: 3 }.tick(true, false), Next::Rest);
    }

    #[test]
    fn a_traced_process_is_never_ended() {
        let mut q = Question { limit: 4, missed: 3 };
        assert_eq!(q.tick(false, true), Next::Again);
        assert_eq!(q.missed, 0);
    }
}
