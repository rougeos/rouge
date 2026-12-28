//! Telling people's service managers, over each person's own bus: a manager
//! short of memory can take seconds, and the service must not wait for it.
//! Each person with something to hear has a thread of their own, so that a
//! bus that does not answer holds up its own person only; of each unit only
//! the last state wanted is kept, so that nothing piles up and no freeze is
//! told after the thaw that replaced it. The thread does not read the bus:
//! what is at its other end is the person's, so a process of theirs does
//! that (helper.rs), and is ended when it takes too long.

use crate::guard::{Answer, Heard, Manager, Verb};
use std::collections::{BTreeMap, BTreeSet};
use std::io::{self, Read, Write};
use std::os::fd::{AsRawFd, OwnedFd};
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::time::{Duration, Instant};

/// How long one person's batch may take, every call of it together.
const BATCH: Duration = Duration::from_secs(20);
/// How long one answer is waited for. The helper gives a call less.
const ANSWER: Duration = Duration::from_secs(5);
/// The most units held for one person: they can make names without end.
const HELD: usize = 4096;
/// The most answers of one person's kept until the loop takes them.
const HEARD: usize = 1024;

/// A way to one person's manager, for one batch. An error ends the way.
pub trait Line {
    /// The answer within `time`.
    fn say(&mut self, unit: &str, verb: Verb, time: Duration) -> io::Result<Answer>;
}

type Open = dyn Fn(u32) -> io::Result<Box<dyn Line>> + Send + Sync;

#[derive(Default)]
struct Waiting {
    /// Per person and unit: when it was said, and what.
    pending: BTreeMap<u32, BTreeMap<String, (u64, Verb)>>,
    /// Who has a thread.
    busy: BTreeSet<u32>,
    heard: BTreeMap<u32, Vec<Heard>>,
}

#[derive(Default)]
struct Shared {
    waiting: Mutex<Waiting>,
    done: Condvar,
}

impl Shared {
    fn lock(&self) -> MutexGuard<'_, Waiting> {
        self.waiting.lock().unwrap_or_else(|e| e.into_inner())
    }
}

#[derive(Clone)]
pub struct Teller {
    shared: Arc<Shared>,
    open: Arc<Open>,
    /// Woken at each answer, and when a person has nothing under way.
    pub wake: Arc<OwnedFd>,
}

/// The process that speaks to one person's bus.
struct Helper {
    child: Child,
    read: Vec<u8>,
}

impl Helper {
    fn start(uid: u32) -> io::Result<Helper> {
        let child = Command::new("/proc/self/exe").arg("tell").arg(uid.to_string()).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn()?;
        Ok(Helper { child, read: Vec::new() })
    }

    /// The next line it writes, within `time`.
    fn line(&mut self, time: Duration) -> io::Result<String> {
        let until = Instant::now() + time;
        loop {
            if let Some(end) = self.read.iter().position(|b| *b == b'\n') {
                let line: Vec<u8> = self.read.drain(..=end).take(end).collect();
                return Ok(String::from_utf8_lossy(&line).into_owned());
            }
            let out = self.child.stdout.as_mut().ok_or_else(|| io::Error::from(io::ErrorKind::BrokenPipe))?;
            let mut fds = [crate::sys::pollfd(&out.as_raw_fd(), libc::POLLIN)];
            crate::sys::poll(&mut fds, until.saturating_duration_since(Instant::now()));
            if fds[0].revents == 0 {
                if Instant::now() >= until {
                    return Err(io::ErrorKind::TimedOut.into());
                }
                continue;
            }
            let mut buf = [0; 128];
            match out.read(&mut buf)? {
                0 => return Err(io::ErrorKind::UnexpectedEof.into()),
                n => self.read.extend_from_slice(&buf[..n]),
            }
            if self.read.len() > 4096 {
                return Err(io::ErrorKind::InvalidData.into());
            }
        }
    }
}

impl Line for Helper {
    fn say(&mut self, unit: &str, verb: Verb, time: Duration) -> io::Result<Answer> {
        let word = if verb == Verb::Freeze { 'F' } else { 'T' };
        let line = format!("{word} {unit}\n");
        self.child.stdin.as_mut().ok_or_else(|| io::Error::from(io::ErrorKind::BrokenPipe))?.write_all(line.as_bytes())?;
        match self.line(time)?.as_str() {
            "ok" => Ok(Answer::Done),
            "gone" => Ok(Answer::Gone),
            "no" => Ok(Answer::Lost),
            _ => Err(io::ErrorKind::InvalidData.into()),
        }
    }
}

impl Drop for Helper {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

impl Teller {
    pub fn start() -> io::Result<Teller> {
        Teller::with(|uid| Ok(Box::new(Helper::start(uid)?) as Box<dyn Line>))
    }

    fn with(open: impl Fn(u32) -> io::Result<Box<dyn Line>> + Send + Sync + 'static) -> io::Result<Teller> {
        Ok(Teller { shared: Arc::default(), open: Arc::new(open), wake: Arc::new(crate::sys::event()?) })
    }

    /// One person's thread: batches until nothing waits for them.
    fn run(&self, uid: u32) {
        loop {
            let mut batch: Vec<(u64, String, Verb)> = {
                let mut w = self.shared.lock();
                let Some(units) = w.pending.remove(&uid) else {
                    w.busy.remove(&uid);
                    self.shared.done.notify_all();
                    crate::sys::wake(&self.wake);
                    return;
                };
                units.into_iter().map(|(unit, (said, verb))| (said, unit, verb)).collect()
            };
            // In the order they were said: the largest unit first.
            batch.sort_by_key(|b| b.0);
            self.batch(uid, batch);
        }
    }

    fn batch(&self, uid: u32, batch: Vec<(u64, String, Verb)>) {
        let began = Instant::now();
        let mut line = (self.open)(uid);
        for (word, unit, verb) in batch {
            // A newer word for it is waiting: this one is not said.
            if self.shared.lock().pending.get(&uid).is_some_and(|p| p.contains_key(&unit)) {
                continue;
            }
            let left = BATCH.saturating_sub(began.elapsed()).min(ANSWER);
            let answer = match &mut line {
                Ok(l) if !left.is_zero() => match l.say(&unit, verb, left) {
                    Ok(a) => a,
                    Err(e) => {
                        line = Err(e);
                        Answer::Lost
                    }
                },
                _ => Answer::Lost,
            };
            let mut w = self.shared.lock();
            let heard = w.heard.entry(uid).or_default();
            if heard.len() < HEARD {
                heard.push(Heard { uid, word, answer });
            }
            drop(w);
            crate::sys::wake(&self.wake);
        }
        if let Err(e) = line {
            rouge_peer::log!("uid {uid}: the service manager was not told: {e}");
        }
    }

    /// Whether nothing is under way for this person.
    pub fn idle(&self, uid: u32) -> bool {
        !self.shared.lock().busy.contains(&uid)
    }

    /// Wait, at most `time`, until nothing waits for anybody. False if
    /// something still does.
    pub fn wait(&self, time: Duration) -> bool {
        let busy = |w: &mut Waiting| !w.busy.is_empty();
        let waited = self.shared.done.wait_timeout_while(self.shared.lock(), time, busy).unwrap_or_else(|e| e.into_inner());
        !waited.1.timed_out()
    }
}

impl Manager for Teller {
    fn tell(&mut self, uid: u32, verb: Verb, units: Vec<(u64, String)>) {
        let mut w = self.shared.lock();
        for (said, unit) in units {
            let pending = w.pending.entry(uid).or_default();
            if pending.len() < HELD || pending.contains_key(&unit) {
                pending.insert(unit, (said, verb));
            }
        }
        if !w.pending.contains_key(&uid) || !w.busy.insert(uid) {
            return;
        }
        let this = self.clone();
        // It takes the lock first thing, so it starts when this returns.
        if let Err(e) = std::thread::Builder::new().name("managers".into()).stack_size(256 * 1024).spawn(move || this.run(uid)) {
            rouge_peer::log!("uid {uid}: no thread to tell the service manager with: {e}");
            w.busy.remove(&uid);
        }
    }

    fn heard(&mut self) -> Vec<Heard> {
        std::mem::take(&mut self.shared.lock().heard).into_values().flatten().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;

    fn s(n: u64) -> Duration {
        Duration::from_secs(n)
    }

    struct Fake(Box<dyn FnMut(&str, Verb) -> io::Result<Answer>>);

    impl Line for Fake {
        fn say(&mut self, unit: &str, verb: Verb, _: Duration) -> io::Result<Answer> {
            (self.0)(unit, verb)
        }
    }

    fn heard_of(t: &Teller, uid: u32) -> bool {
        let until = Instant::now() + s(2);
        while !t.idle(uid) && Instant::now() < until {
            std::thread::sleep(Duration::from_millis(5));
        }
        t.idle(uid)
    }

    #[test]
    fn a_bus_that_does_not_answer_holds_up_its_own_person_only() {
        let (told, heard) = mpsc::channel();
        let (answer, held) = mpsc::channel::<()>();
        let (told, held) = (Mutex::new(told), Arc::new(Mutex::new(held)));
        let mut t = Teller::with(move |uid| {
            let (told, held) = (told.lock().unwrap().clone(), held.clone());
            Ok(Box::new(Fake(Box::new(move |unit, verb| {
                told.send((uid, unit.to_string(), verb)).unwrap();
                if uid == 1000 {
                    held.lock().unwrap().recv_timeout(s(5)).ok();
                }
                Ok(Answer::Done)
            }))))
        })
        .unwrap();
        let words = std::cell::Cell::new(0);
        let names = |n: &[&str]| n.iter().map(|x| (words.replace(words.get() + 1), x.to_string())).collect::<Vec<_>>();
        t.tell(1000, Verb::Freeze, names(&["a"]));
        assert_eq!(heard.recv_timeout(s(2)).unwrap().1, "a");
        // While 1000 hangs: what is said of a unit of theirs replaces what
        // was not yet told.
        t.tell(1000, Verb::Freeze, names(&["c", "b"]));
        t.tell(1000, Verb::Freeze, names(&["b"]));
        t.tell(1000, Verb::Thaw, names(&["b"]));
        t.tell(1001, Verb::Thaw, names(&["x"]));
        assert_eq!(heard.recv_timeout(s(2)).unwrap(), (1001, "x".into(), Verb::Thaw));
        assert!(heard_of(&t, 1001), "another person is not waited for");
        assert!(!t.idle(1000));
        for _ in 0..3 {
            answer.send(()).unwrap();
        }
        assert_eq!(heard.recv_timeout(s(2)).unwrap(), (1000, "c".into(), Verb::Freeze));
        assert_eq!(heard.recv_timeout(s(2)).unwrap(), (1000, "b".into(), Verb::Thaw));
        assert!(t.wait(s(2)));
    }

    /// What a person's helper is: says when it starts, hears, and ends.
    struct Slow(mpsc::Sender<&'static str>);

    impl Line for Slow {
        fn say(&mut self, _: &str, verb: Verb, _: Duration) -> io::Result<Answer> {
            self.0.send(if verb == Verb::Freeze { "freeze" } else { "thaw" }).unwrap();
            std::thread::sleep(Duration::from_millis(50));
            Ok(Answer::Done)
        }
    }

    impl Drop for Slow {
        fn drop(&mut self) {
            self.0.send("ended").unwrap();
        }
    }

    #[test]
    fn the_thaws_helper_starts_after_the_freezes_has_ended() {
        let (told, heard) = mpsc::channel();
        let told = Mutex::new(told);
        let mut t = Teller::with(move |_| {
            let told = told.lock().unwrap().clone();
            told.send("started").unwrap();
            Ok(Box::new(Slow(told)) as Box<dyn Line>)
        })
        .unwrap();
        t.tell(1000, Verb::Freeze, vec![(1, "a".into())]);
        let mut got = vec![heard.recv_timeout(s(2)).unwrap(), heard.recv_timeout(s(2)).unwrap()];
        t.tell(1000, Verb::Thaw, vec![(2, "a".into())]);
        got.extend((0..4).map(|_| heard.recv_timeout(s(2)).unwrap()));
        assert_eq!(got, ["started", "freeze", "ended", "started", "thaw", "ended"]);
    }

    #[test]
    fn what_did_not_arrive_is_said_to_be_lost() {
        let mut t = Teller::with(|_| {
            Ok(Box::new(Fake(Box::new(|unit, _| match unit {
                "a" => Ok(Answer::Done),
                _ => Err(io::ErrorKind::TimedOut.into()),
            }))))
        })
        .unwrap();
        t.tell(1000, Verb::Thaw, vec![(1, "a".into()), (2, "b".into()), (3, "c".into())]);
        assert!(t.wait(s(2)));
        let got: Vec<(u64, Answer)> = t.heard().into_iter().map(|h| (h.word, h.answer)).collect();
        assert_eq!(got, [(1, Answer::Done), (2, Answer::Lost), (3, Answer::Lost)]);
    }
}
