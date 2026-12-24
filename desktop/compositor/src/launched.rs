//! Whether the person's last press asked for a client: its program was started
//! after that press by the app the press went to, a command typed in a
//! terminal above all (T511, D225 point 4). The rule and its reasons are in
//! docs/activation.md, "Started by another app".
//!
//! - It is judged once, when the client connects: a program can only connect
//!   after it was started, and a press that comes later ends the rule for it.
//! - `asked_for` is the whole rule, over any way to read a process.
//! - Processes are read on a thread of their own. From Linux 7.2 on
//!   `/proc/<pid>/stat` waits while a program that replaces itself gives back
//!   its old memory, so whoever holds a lot of it could make us wait. The main
//!   loop never does: a token used before the answer is there is judged when
//!   it comes (activation.rs, `Unanswered`).

use std::{
    sync::{
        Arc, OnceLock,
        atomic::{AtomicBool, Ordering},
        mpsc::{SyncSender, sync_channel},
    },
    time::Duration,
};

/// The processes looked at in one chain of parents.
const STEPS: usize = 32;
/// The clients that wait to be judged; past it, one is taken as not asked for.
pub const WAITING: usize = 64;

/// Now, in the kernel's steps since the start of the machine.
pub fn step_now() -> u64 {
    steps(since_boot())
}

/// Who connected, and when, in the kernel's steps since the start of the
/// machine. A process with that number that started later is another one.
#[derive(Clone, Copy, Debug)]
pub struct Process {
    pid: libc::pid_t,
    connected: u64,
}

impl Process {
    pub fn connected_now(pid: libc::pid_t) -> Self {
        Self { pid, connected: step_now() }
    }

    /// Its number, if it has one here. It may have ended, and the number be
    /// another's: for what does no harm if it is wrong (toolkit.rs).
    pub fn pid(self) -> Option<libc::pid_t> {
        (self.pid > 0).then_some(self.pid)
    }

    /// Whether it connected no longer ago than that.
    pub fn connected_within(self, time: Duration) -> bool {
        step_now().saturating_sub(self.connected) < steps(time)
    }
}

/// The machine's time, suspended or not: what a process's start is told in.
fn since_boot() -> Duration {
    let mut t = libc::timespec { tv_sec: 0, tv_nsec: 0 };
    // SAFETY: writes one timespec into a value of its size. The clock exists
    // on every Linux we run on.
    unsafe { libc::clock_gettime(libc::CLOCK_BOOTTIME, &mut t) };
    Duration::new(t.tv_sec as u64, t.tv_nsec as u32)
}

/// In the kernel's steps, of 10 ms: the one it falls in.
fn steps(t: Duration) -> u64 {
    // SAFETY: reads a constant of the system.
    let a_second = unsafe { libc::sysconf(libc::_SC_CLK_TCK) }.max(1) as u128;
    (t.as_nanos() * a_second / 1_000_000_000) as u64
}

/// What `/proc/<pid>/stat` says of a process.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Stat {
    parent: libc::pid_t,
    /// Its session's leader: of a program a terminal's shell started, the
    /// shell, also when what started it in between has ended.
    leader: libc::pid_t,
    started: u64,
}

impl Stat {
    fn read(pid: libc::pid_t) -> Option<Self> {
        Self::parse(&std::fs::read(format!("/proc/{pid}/stat")).ok()?)
    }

    /// The name, in brackets, is the program's to choose: it may hold
    /// brackets, spaces and bytes that are no text.
    fn parse(line: &[u8]) -> Option<Self> {
        let after = &line[line.iter().rposition(|b| *b == b')')? + 1..];
        let mut fields = std::str::from_utf8(after).ok()?.split_ascii_whitespace();
        // The state is the third field of the line, and the first here.
        let parent = fields.nth(1)?.parse().ok()?;
        let leader = fields.nth(1)?.parse().ok()?;
        Some(Self { parent, leader, started: fields.nth(15)?.parse().ok()? })
    }
}

/// Whether `client`'s process was started since `press`, by `app`'s: that one
/// is among its parents, or among its session's leader and that one's parents.
/// A parent is never younger than its child, nor a process than its
/// connection: such a number was used again, and says nothing.
fn asked_for(read: impl Fn(libc::pid_t) -> Option<Stat>, client: Process, app: Process, press: u64) -> bool {
    let Some(own) = read(client.pid).filter(|s| (press..=client.connected).contains(&s.started)) else { return false };
    let is_from = |first: libc::pid_t| {
        let (mut pid, mut child) = (first, own.started);
        for _ in 0..STEPS {
            // 0 is nobody's number, and process 1 no app.
            let Some(s) = (pid > 1).then(|| read(pid)).flatten().filter(|s| s.started <= child) else { return false };
            if pid == app.pid {
                return s.started <= app.connected;
            }
            (pid, child) = (s.parent, s.started);
        }
        false
    };
    is_from(own.parent) || is_from(own.leader)
}

/// The answer on one client, once it is there.
#[derive(Debug, Default)]
pub struct Answer(OnceLock<bool>);

impl Answer {
    /// Once: a second one changes nothing.
    pub fn give(&self, yes: bool) {
        let _ = self.0.set(yes);
    }

    pub fn get(&self) -> Option<bool> {
        self.0.get().copied()
    }
}

/// What a client keeps: the press it may have been started for.
#[derive(Clone, Debug)]
pub struct Asked {
    pub press: u64,
    pub answer: Arc<Answer>,
}

struct Question {
    client: Process,
    app: Process,
    press: u64,
    answer: Arc<Answer>,
}

/// For the check: the thread holds its answers while this is set.
pub static HOLD: AtomicBool = AtomicBool::new(false);

/// The thread that reads the processes.
pub struct Judge {
    /// None: there is no thread, and nothing counts as asked for.
    to: Option<SyncSender<Question>>,
}

impl Judge {
    /// `wake` is called after each answer.
    pub fn new(wake: impl Fn() + Send + 'static) -> Self {
        let (to, questions) = sync_channel::<Question>(WAITING);
        let thread = std::thread::Builder::new().name("launched".into()).spawn(move || {
            for q in questions {
                let yes = asked_for(Stat::read, q.client, q.app, q.press);
                while HOLD.load(Ordering::Relaxed) {
                    std::thread::sleep(Duration::from_millis(5));
                }
                q.answer.give(yes);
                wake();
            }
        });
        if let Err(e) = &thread {
            tracing::warn!("no thread to read who starts a program ({e}): none counts as asked for by a press in another app");
        }
        Self { to: thread.is_ok().then_some(to) }
    }

    /// Asks whether `client` was started since the press `number`, made in the
    /// step `press` and sent to `app`. Never waits.
    pub fn ask(&self, client: Process, app: Process, number: u64, press: u64) -> Option<Asked> {
        let answer = Arc::new(Answer::default());
        self.to.as_ref()?.try_send(Question { client, app, press, answer: answer.clone() }).ok()?;
        Some(Asked { press: number, answer })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TERMINAL: libc::pid_t = 100;
    const SHELL: libc::pid_t = 200;
    const PROGRAM: libc::pid_t = 300;
    /// The terminal started at 1,000 and connected at 1,010; its shell started
    /// at 1,100; the press was at 5,000.
    const APP: Process = Process { pid: TERMINAL, connected: 1_010 };
    const PRESS: u64 = 5_000;

    fn stat(parent: libc::pid_t, leader: libc::pid_t, started: u64) -> Stat {
        Stat { parent, leader, started }
    }

    /// The terminal, its shell, and what else there is.
    fn judge(more: &[(libc::pid_t, Stat)], client: libc::pid_t) -> bool {
        let read = |pid| {
            let known = [(1, stat(0, 1, 0)), (TERMINAL, stat(1, TERMINAL, 1_000)), (SHELL, stat(TERMINAL, SHELL, 1_100))];
            more.iter().chain(&known).find(|(p, _)| *p == pid).map(|(_, s)| *s)
        };
        asked_for(read, Process { pid: client, connected: 5_020 }, APP, PRESS)
    }

    #[test]
    fn a_program_the_terminal_started_since_the_press_counts() {
        assert!(judge(&[(PROGRAM, stat(SHELL, SHELL, 5_001))], PROGRAM));
        assert!(judge(&[(PROGRAM, stat(SHELL, SHELL, PRESS))], PROGRAM), "within the press's own 10 ms");
        assert!(judge(&[(PROGRAM, stat(TERMINAL, TERMINAL, 5_001))], PROGRAM), "with no shell between");
        // Through a script, which started later than the press too.
        assert!(judge(&[(250, stat(SHELL, SHELL, 5_001)), (PROGRAM, stat(250, SHELL, 5_002))], PROGRAM));
    }

    #[test]
    fn one_started_before_the_press_does_not() {
        assert!(!judge(&[(PROGRAM, stat(SHELL, SHELL, PRESS - 1))], PROGRAM));
    }

    #[test]
    fn one_left_behind_by_what_started_it_counts_through_its_session() {
        assert!(judge(&[(PROGRAM, stat(1, SHELL, 5_001))], PROGRAM));
        assert!(!judge(&[(PROGRAM, stat(1, PROGRAM, 5_001))], PROGRAM), "in a session of its own");
        assert!(!judge(&[(PROGRAM, stat(1, 299, 5_001))], PROGRAM), "its session's leader is gone");
    }

    #[test]
    fn one_that_another_app_started_does_not() {
        assert!(!judge(&[(400, stat(1, 400, 900)), (PROGRAM, stat(400, 400, 5_001))], PROGRAM));
        assert!(!judge(&[], PROGRAM), "a process that cannot be read");
        // Everything descends from process 1: were it an app, all would count.
        let read = |pid| Some(if pid == PROGRAM { stat(1, PROGRAM, 5_001) } else { stat(0, 1, 0) });
        assert!(!asked_for(read, Process { pid: PROGRAM, connected: 5_020 }, Process { pid: 1, connected: 10 }, PRESS));
    }

    #[test]
    fn a_number_used_again_says_nothing() {
        // The client's: its process started after the connection was made.
        assert!(!judge(&[(PROGRAM, stat(SHELL, SHELL, 5_021))], PROGRAM));
        // The terminal's: that number is now a process younger than its
        // connection.
        assert!(!judge(&[(TERMINAL, stat(1, TERMINAL, 1_011)), (PROGRAM, stat(TERMINAL, PROGRAM, 5_001))], PROGRAM));
        // A parent's: it is younger than its child.
        assert!(!judge(&[(250, stat(TERMINAL, 250, 5_002)), (PROGRAM, stat(250, PROGRAM, 5_001))], PROGRAM));
    }

    #[test]
    fn a_chain_is_followed_for_thirty_two_steps() {
        // `n` scripts between the shell and the program.
        let deep = |n: libc::pid_t| {
            let mut all: Vec<_> = (0..n).map(|i| (1_000 + i, stat(if i == 0 { SHELL } else { 999 + i }, 1_000, 5_001))).collect();
            all.push((PROGRAM, stat(999 + n, PROGRAM, 5_001)));
            judge(&all, PROGRAM)
        };
        // The shell and the terminal are two of them.
        assert!(deep(30) && !deep(31));
        // Two that are each other's parent.
        assert!(!judge(&[(250, stat(251, 250, 5_001)), (251, stat(250, 250, 5_001)), (PROGRAM, stat(250, PROGRAM, 5_001))], PROGRAM));
    }

    #[test]
    fn a_line_is_read_whatever_the_program_calls_itself() {
        let line = |name: &[u8]| [b"300 (", name, b") S 200 300 201 34816 300 4194304 1 2 3 4 5 6 7 8 20 0 1 0 5001 9 10 11"].concat();
        for name in [&b"probe"[..], b"a) S 1 1 1 (b", b"\xff \n)"] {
            assert_eq!(Stat::parse(&line(name)), Some(stat(200, 201, 5_001)));
        }
        assert_eq!(Stat::parse(b"300 (probe) S 200"), None);
        assert_eq!(Stat::parse(b""), None);
    }

    #[test]
    fn this_very_process_is_read_as_the_kernel_tells_it() {
        let me = std::process::id() as libc::pid_t;
        let s = Stat::read(me).unwrap();
        // SAFETY: both only read numbers.
        assert_eq!((s.parent, s.leader), unsafe { (libc::getppid(), libc::getsid(0)) });
        assert!(s.started <= Process::connected_now(me).connected);
    }

    #[test]
    fn an_answer_comes_by_itself_and_wakes_who_waits() {
        let (woken, wakes) = std::sync::mpsc::channel();
        let judge = Judge::new(move || woken.send(()).unwrap());
        let me = Process::connected_now(std::process::id() as libc::pid_t);
        // Itself: it was not started since a press of just now.
        let asked = judge.ask(me, me, 7, step_now()).unwrap();
        assert_eq!(asked.press, 7);
        wakes.recv_timeout(Duration::from_secs(20)).unwrap();
        assert_eq!(asked.answer.get(), Some(false));
    }

    #[test]
    fn a_loop_held_up_before_it_asks_judges_by_the_time_of_the_press() {
        let (woken, wakes) = std::sync::mpsc::channel();
        let judge = Judge::new(move || woken.send(()).unwrap());
        // This process is the app, and starts a program right after a press.
        let me = Process::connected_now(std::process::id() as libc::pid_t);
        let (mut presses, now) = (crate::activation::Presses::default(), std::time::Instant::now());
        presses.pressed(now, step_now(), crate::activation::Stroke::Command);
        presses.sent((), 1);
        let mut program = std::process::Command::new("sleep").arg("60").spawn().unwrap();
        let client = Process::connected_now(program.id() as libc::pid_t);
        // Ten steps go by between the time it takes and what it does with it.
        std::thread::sleep(Duration::from_millis(100));
        let (number, _, press) = presses.launching(now, Duration::from_secs(10)).unwrap();
        let asked = judge.ask(client, me, number, press).unwrap();
        let told = wakes.recv_timeout(Duration::from_secs(20));
        let _ = program.kill();
        let _ = program.wait();
        told.unwrap();
        assert_eq!(asked.answer.get(), Some(true));
    }
}
