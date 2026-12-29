//! The waits after wrong passwords (task T1307): one count for each account,
//! for the sign-in screen (greet.rs) and the lock screen (check.rs) together,
//! and one of its own for what a person's programs ask with their password
//! (ask.rs), so that no program keeps the person out of either screen. No other
//! request adds to them or reads them; a new password and a wipe set both back.
//! A third is for the desktop's question (`question`).
//! Kept in the machine's area and written before "wrong" is answered.
//!
//! Text in the form of a recovery key is tried against the key's slot only,
//! all other text against the password's only (steps::authenticate), and no
//! password may have that form. A key is looked at during a wait too, and a
//! wrong one is not counted: it is 256 random bits.

use crate::store;
use std::collections::{HashMap, HashSet};
use std::os::unix::fs::DirBuilderExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard, OnceLock};
use std::time::{Duration, Instant};

/// How long a caller waits for another caller's check of the same account.
pub const WAIT: Duration = Duration::from_secs(10);
/// The wrong tries after which the wait no longer grows.
const LAST: u32 = 8;

/// The wait after the `n`-th wrong try in a row, in seconds: three free tries,
/// then 1, 5 and 15 minutes, 1, 3 and 8 hours.
fn wait_after(n: u32) -> u64 {
    match n {
        0..=2 => 0,
        3 => 60,
        4 => 5 * 60,
        5 => 15 * 60,
        6 => 3600,
        7 => 3 * 3600,
        _ => 8 * 3600,
    }
}

/// Whether `secret` has the written form of a recovery key
/// (steps::new_recovery_key): eight groups of eight "modhex" letters. Every
/// way of typing one is brought to it first (form::write).
pub fn is_recovery_key(secret: &[u8]) -> bool {
    secret.len() == 71 && secret.iter().enumerate().all(|(i, c)| if i % 9 == 8 { *c == b'-' } else { b"cbdefghijklnrtuv".contains(c) })
}

/// What a check found, as far as the count goes.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Said {
    Right,
    Wrong,
}

/// Why no check is made.
#[derive(Debug, PartialEq)]
pub enum Refused {
    /// Seconds left of the wait.
    Early(u64),
    Busy,
}

/// The boot's id and the milliseconds since it: a clock that nobody sets.
type Clock = Box<dyn Fn() -> (String, u64) + Send + Sync>;

#[derive(Clone)]
struct Count {
    /// Wrong tries in a row.
    wrong: u32,
    /// The boot of the last one and its moment.
    boot: String,
    at: u64,
}

impl Count {
    /// Milliseconds still to wait. After a restart the wait runs again, from
    /// the start of the computer.
    fn left(&self, (boot, now): &(String, u64)) -> u64 {
        let at = if same_boot(boot, &self.boot) { self.at } else { 0 };
        (wait_after(self.wrong) * 1000).saturating_sub(now.saturating_sub(at))
    }
}

/// An id that could not be read is no boot's.
fn same_boot(a: &str, b: &str) -> bool {
    !a.is_empty() && a == b
}

fn passes(e: &std::io::Error) -> bool {
    e.kind() == std::io::ErrorKind::Interrupted || matches!(e.raw_os_error(), Some(libc::EMFILE | libc::ENFILE | libc::ENOMEM))
}

pub struct Tries {
    dir: PathBuf,
    clock: Clock,
    /// The counts as they stand: the files follow them.
    counts: Mutex<HashMap<String, Count>>,
    /// Whose secrets are being checked: one at a time for an account, so that
    /// none is made while another's answer is still to be counted.
    checking: Mutex<HashSet<String>>,
    /// The count's folder was made or seen, and its parent synced.
    folder: AtomicBool,
}

/// The right to check one secret, held until the outcome is told or dropped.
pub struct Ticket<'a> {
    tries: &'a Tries,
    user: String,
    key: bool,
}

/// A read that failed for want of something that passes.
struct Passing;

impl Drop for Ticket<'_> {
    fn drop(&mut self) {
        locked(&self.tries.checking).remove(&self.user);
    }
}

fn locked<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// The counts of the two screens.
pub fn shared() -> &'static Tries {
    static T: OnceLock<Tries> = OnceLock::new();
    T.get_or_init(|| of_this_computer("tries"))
}

/// Those of what a person's programs ask.
pub fn asked() -> &'static Tries {
    static T: OnceLock<Tries> = OnceLock::new();
    T.get_or_init(|| of_this_computer("tries-asked"))
}

fn of_this_computer(dir: &str) -> Tries {
    Tries::new(&Path::new(crate::own::AREA).join(dir), Box::new(boot_clock))
}

/// Those at an administrator's password in the desktop's question (question.rs), by
/// the ID of the account that asks. No new password sets them back, else whoever is
/// at the screen could: they go with a right one, and with the account.
pub fn question() -> &'static Tries {
    static T: OnceLock<Tries> = OnceLock::new();
    T.get_or_init(|| of_this_computer("tries-question"))
}

/// Both set back: the tries were at a password that is gone.
pub fn forget(user: &str) {
    shared().forget(user);
    asked().forget(user);
}

fn boot_clock() -> (String, u64) {
    let boot = std::fs::read_to_string("/proc/sys/kernel/random/boot_id").unwrap_or_default().trim().to_string();
    // SAFETY: a zeroed timespec for the kernel to fill.
    let mut t: libc::timespec = unsafe { std::mem::zeroed() };
    unsafe { libc::clock_gettime(libc::CLOCK_BOOTTIME, &mut t) };
    (boot, t.tv_sec as u64 * 1000 + t.tv_nsec as u64 / 1_000_000)
}

impl Tries {
    pub(crate) fn new(dir: &Path, clock: Clock) -> Tries {
        Tries { dir: dir.into(), clock, counts: Mutex::default(), checking: Mutex::default(), folder: AtomicBool::new(false) }
    }

    fn file(&self, user: &str) -> PathBuf {
        self.dir.join(format!("{user}.json"))
    }

    /// The account's count, from memory or else from its file. A file that is
    /// there and cannot be read, or that tells of a moment of this boot still
    /// to come, counts as the last step's wait, from now, and is written anew.
    /// The map is not locked meanwhile: the account's place keeps one
    /// account's reads and writes in order.
    fn count(&self, user: &str) -> Result<Option<Count>, Passing> {
        if let Some(c) = locked(&self.counts).get(user) {
            return Ok(Some(c.clone()));
        }
        let read = match std::fs::read(self.file(user)) {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(e) if passes(&e) => {
                rouge_peer::log!("{user}: the count of wrong passwords could not be read just now: {e}");
                return Err(Passing);
            }
            read => read.ok().and_then(|b| {
                let v: serde_json::Value = serde_json::from_slice(&b).ok()?;
                Some(Count { wrong: u32::try_from(v["wrong"].as_u64()?).ok()?, boot: v["boot"].as_str()?.to_string(), at: v["at"].as_u64()? })
            }),
        };
        let (boot, now) = (self.clock)();
        let count = read.filter(|c| !same_boot(&boot, &c.boot) || c.at <= now).unwrap_or_else(|| {
            rouge_peer::log!("{user}: the count of wrong passwords cannot be read; taken as the longest wait");
            let c = Count { wrong: LAST, boot, at: now };
            self.write(user, &c);
            c
        });
        locked(&self.counts).insert(user.to_string(), count.clone());
        Ok(Some(count))
    }

    /// Durable when it returns. Where it cannot be written, the count in
    /// memory stands until the service ends.
    fn write(&self, user: &str, c: &Count) {
        let data = serde_json::json!({"wrong": c.wrong, "boot": c.boot, "at": c.at}).to_string();
        let made = || -> store::Res<()> {
            if !self.folder.load(Ordering::SeqCst) || !self.dir.is_dir() {
                match std::fs::DirBuilder::new().mode(0o700).create(&self.dir) {
                    Err(e) if e.kind() != std::io::ErrorKind::AlreadyExists => return Err(format!("mkdir {}: {e}", self.dir.display())),
                    _ => {}
                }
                // Also for one that a killed service made and did not sync.
                store::fsync_dir(self.dir.parent().ok_or("no parent")?)?;
                self.folder.store(true, Ordering::SeqCst);
            }
            store::write_atomic(&self.file(user), data.as_bytes(), 0o600)
        };
        if let Err(e) = made() {
            rouge_peer::log!("{user}: the count of wrong passwords is not on the disk: {e}");
        }
    }

    /// Set back to none: at a right password, a new one, and with the account.
    pub fn forget(&self, user: &str) {
        let removed = store::remove_durable(&self.file(user));
        let mut counts = locked(&self.counts);
        counts.remove(user);
        // A file that stays is not looked at again while the service runs.
        if let Err(e) = removed {
            if self.file(user).exists() {
                rouge_peer::log!("{user}: the count of wrong passwords stays on the disk: {e}");
                counts.insert(user.to_string(), Count { wrong: 0, boot: String::new(), at: 0 });
            }
        }
    }

    /// Before `secret` is checked for `user`: whether it may be. Another's check
    /// is waited for until `end`, and not once the caller has `gone`.
    pub fn enter(&self, user: &str, secret: &[u8], end: Instant, gone: &dyn Fn() -> bool) -> Result<Ticket<'_>, Refused> {
        let key = is_recovery_key(secret);
        while !locked(&self.checking).insert(user.to_string()) {
            if Instant::now() >= end || gone() {
                return Err(Refused::Busy);
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        // From here its drop gives the place back.
        let ticket = Ticket { tries: self, user: user.to_string(), key };
        // Read for a key too: a wrong one says how long a password waits.
        let count = self.count(user).map_err(|Passing| Refused::Busy)?;
        let left = self.left(count.as_ref());
        if !key && left > 0 {
            return Err(Refused::Early(left));
        }
        Ok(ticket)
    }

    /// Seconds still to wait, rounded up.
    fn left(&self, count: Option<&Count>) -> u64 {
        count.map_or(0, |c| c.left(&(self.clock)()).div_ceil(1000))
    }
}

impl Ticket<'_> {
    /// The check's outcome, counted before it is answered: the seconds until
    /// the next try. (A wipe or a new password that comes during a check can
    /// be followed by that check's one wrong try.)
    pub fn finish(self, said: Said) -> u64 {
        let t = self.tries;
        let seconds = match said {
            Said::Right => {
                t.forget(&self.user);
                0
            }
            Said::Wrong => {
                let held = locked(&t.counts).get(&self.user).cloned();
                if self.key {
                    t.left(held.as_ref())
                } else {
                    let wrong = held.map_or(0, |c| c.wrong).saturating_add(1);
                    let (boot, at) = (t.clock)();
                    let count = Count { wrong, boot, at };
                    t.write(&self.user, &count);
                    locked(&t.counts).insert(self.user.clone(), count);
                    wait_after(wrong)
                }
            }
        };
        // For the root test: killed here, the count is there already.
        let _ = crate::own::hook_at("tries", &self.user, 1);
        seconds
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::AtomicU64;
    use std::sync::Arc;

    /// A computer: its boot and its clock, which the test moves.
    #[derive(Clone, Default)]
    struct Computer {
        boot: Arc<AtomicU64>,
        ms: Arc<AtomicU64>,
    }

    impl Computer {
        /// The service, as it starts.
        fn service(&self, dir: &Path) -> Tries {
            let c = self.clone();
            Tries::new(dir, Box::new(move || (format!("boot{}", c.boot.load(Ordering::SeqCst)), c.ms.load(Ordering::SeqCst))))
        }
        fn after(&self, seconds: u64) {
            self.ms.fetch_add(seconds * 1000, Ordering::SeqCst);
        }
        fn restart(&self) {
            self.boot.fetch_add(1, Ordering::SeqCst);
            self.ms.store(0, Ordering::SeqCst);
        }
    }

    const KEY: &[u8] = b"cbdefghi-jklnrtuv-cbdefghi-jklnrtuv-cbdefghi-jklnrtuv-cbdefghi-jklnrtuv";
    const HERE: fn() -> bool = || false;

    fn tried(t: &Tries, user: &str, secret: &[u8], said: Said) -> Result<u64, Refused> {
        Ok(t.enter(user, secret, Instant::now() + WAIT, &HERE)?.finish(said))
    }

    fn wrong(t: &Tries) -> Result<u64, Refused> {
        tried(t, "u", b"pw", Said::Wrong)
    }

    fn setup() -> (Computer, PathBuf) {
        let d = store::temp_dir("tries");
        (Computer::default(), d.join("tries"))
    }

    #[test]
    fn the_waits_grow_and_stay_at_eight_hours() {
        let (pc, d) = setup();
        let t = pc.service(&d);
        for want in [0, 0, 60, 300, 900, 3600, 10800, 28800, 28800, 28800] {
            assert_eq!(wrong(&t), Ok(want));
            pc.after(want);
        }
    }

    #[test]
    fn too_early_is_refused_until_the_wait_is_over() {
        let (pc, d) = setup();
        let t = pc.service(&d);
        for _ in 0..3 {
            wrong(&t).unwrap();
        }
        assert_eq!(wrong(&t), Err(Refused::Early(60)));
        pc.after(59);
        assert_eq!(wrong(&t), Err(Refused::Early(1)));
        // Early tries are not counted: the next wrong one is the fourth.
        pc.after(1);
        assert_eq!(wrong(&t), Ok(300));
        // Another account has its own.
        assert_eq!(tried(&t, "v", b"pw", Said::Wrong), Ok(0));
    }

    #[test]
    fn a_restart_of_the_service_goes_on_and_one_of_the_computer_begins_again() {
        let (pc, d) = setup();
        pc.after(1000);
        for _ in 0..4 {
            let t = pc.service(&d);
            wrong(&t).unwrap();
            pc.after(100);
        }
        // 300 s from the fourth, of which 100 have passed.
        assert_eq!(wrong(&pc.service(&d)), Err(Refused::Early(200)));
        pc.restart();
        assert_eq!(wrong(&pc.service(&d)), Err(Refused::Early(300)));
        pc.after(120);
        assert_eq!(wrong(&pc.service(&d)), Err(Refused::Early(180)));
        pc.after(180);
        assert_eq!(wrong(&pc.service(&d)), Ok(900));
    }

    #[test]
    fn a_right_password_sets_the_count_back_and_other_answers_leave_it() {
        let (pc, d) = setup();
        let t = pc.service(&d);
        wrong(&t).unwrap();
        wrong(&t).unwrap();
        // Any other answer drops the ticket: nothing is learned, nothing counted.
        drop(t.enter("u", b"pw", Instant::now() + WAIT, &HERE));
        assert_eq!(wrong(&t), Ok(60), "the two before it still count");
        assert_eq!(tried(&t, "u", KEY, Said::Right), Ok(0));
        wrong(&t).unwrap();
        store::crash::ST.with(|s| s.borrow_mut().armed = true);
        assert_eq!(tried(&t, "u", b"pw", Said::Right), Ok(0));
        // Gone for good: a power cut does not bring it back.
        let pending = store::crash::ST.with(|s| std::mem::take(&mut *s.borrow_mut()).pending.len());
        assert_eq!(pending, 0);
        assert!(!d.join("u.json").exists());
        for want in [0, 0, 60] {
            assert_eq!(wrong(&pc.service(&d)), Ok(want));
        }
    }

    #[test]
    fn a_recovery_key_is_looked_at_during_a_wait_and_never_counted() {
        let (pc, d) = setup();
        let t = pc.service(&d);
        for _ in 0..3 {
            wrong(&t).unwrap();
        }
        for _ in 0..20 {
            assert_eq!(tried(&t, "u", KEY, Said::Wrong), Ok(60));
        }
        pc.after(60);
        assert_eq!(wrong(&t), Ok(300));
        assert_eq!(tried(&t, "u", KEY, Said::Right), Ok(0));
        assert_eq!(wrong(&t), Ok(0));
        // Before any count, a wrong key starts none.
        assert_eq!(tried(&t, "v", KEY, Said::Wrong), Ok(0));
        assert!(!d.join("v.json").exists());
    }

    #[test]
    fn only_a_key_has_a_keys_form() {
        assert!(is_recovery_key(KEY));
        assert!(is_recovery_key(crate::steps::new_recovery_key().unwrap().as_bytes()));
        let upper = KEY.to_ascii_uppercase();
        let spaced: Vec<u8> = KEY.iter().map(|c| if *c == b'-' { b' ' } else { *c }).collect();
        for other in [&KEY[..70], &upper, &spaced, b"pw", &[b'c'; 71]] {
            assert!(!is_recovery_key(other), "{other:?}");
        }
    }

    #[test]
    fn a_count_is_durable_when_the_answer_is_given() {
        let (pc, d) = setup();
        let t = pc.service(&d);
        store::crash::ST.with(|s| s.borrow_mut().armed = true);
        wrong(&t).unwrap();
        // Nothing left that a power cut could undo.
        let pending = store::crash::ST.with(|s| std::mem::take(&mut *s.borrow_mut()).pending.len());
        assert_eq!(pending, 0);
        assert!(std::fs::read_to_string(d.join("u.json")).unwrap().contains("\"wrong\":1"));
    }

    #[test]
    fn a_count_that_cannot_be_written_is_held_and_one_that_cannot_be_read_waits_longest() {
        let (pc, d) = setup();
        // No folder to make it in: nothing can be written.
        let t = pc.service(&d.join("no/tries"));
        for want in [0, 0, 60] {
            assert_eq!(wrong(&t), Ok(want));
        }
        assert_eq!(wrong(&t), Err(Refused::Early(60)));
        std::fs::create_dir(&d).unwrap();
        std::fs::write(d.join("v.json"), "{\"wrong\":").unwrap();
        let t = pc.service(&d);
        assert_eq!(tried(&t, "v", b"pw", Said::Wrong), Err(Refused::Early(28800)));
        // Written anew: the wait runs on from that moment.
        pc.after(100);
        assert_eq!(tried(&pc.service(&d), "v", b"pw", Said::Wrong), Err(Refused::Early(28700)));
        assert_eq!(tried(&t, "v", KEY, Said::Right), Ok(0));
        // A moment of this boot still to come: the same.
        std::fs::write(d.join("w.json"), "{\"wrong\":3,\"boot\":\"boot0\",\"at\":999999}").unwrap();
        assert_eq!(tried(&t, "w", b"pw", Said::Wrong), Err(Refused::Early(28800)));
        pc.after(100);
        assert_eq!(tried(&pc.service(&d), "w", b"pw", Said::Wrong), Err(Refused::Early(28700)));
    }

    #[test]
    fn a_wiped_account_leaves_no_count() {
        let (pc, d) = setup();
        let t = pc.service(&d);
        for _ in 0..3 {
            wrong(&t).unwrap();
        }
        t.forget("u");
        assert_eq!(wrong(&t), Ok(0));
    }

    #[test]
    fn one_check_of_an_account_at_a_time_a_keys_too() {
        let (pc, d) = setup();
        let t = pc.service(&d);
        let gone: fn() -> bool = || true;
        let later = Instant::now() + WAIT;
        for held in [b"pw", KEY] {
            let ticket = t.enter("u", held, later, &HERE).unwrap();
            assert!(matches!(t.enter("u", b"pw", later, &gone), Err(Refused::Busy)));
            assert!(matches!(t.enter("u", KEY, later, &gone), Err(Refused::Busy)));
            assert!(matches!(t.enter("u", b"pw", Instant::now(), &HERE), Err(Refused::Busy)), "until the end that was given");
            assert!(t.enter("v", b"pw", Instant::now(), &HERE).is_ok(), "a free one is not waited for");
            assert!(t.enter("v", b"pw", later, &gone).is_ok());
            assert!(t.enter("v", KEY, later, &gone).is_ok(), "one account's key holds up no other's");
            drop(ticket);
        }
    }

    #[test]
    fn a_read_that_may_pass_is_busy_and_notes_nothing() {
        for e in [libc::EMFILE, libc::ENFILE, libc::ENOMEM, libc::EINTR] {
            assert!(passes(&std::io::Error::from_raw_os_error(e)), "{e}");
        }
        for e in [libc::EIO, libc::EACCES, libc::EISDIR] {
            assert!(!passes(&std::io::Error::from_raw_os_error(e)), "{e}");
        }
    }

    #[test]
    fn an_empty_boot_id_is_no_boots() {
        let count = Count { wrong: 3, boot: String::new(), at: 50_000 };
        assert_eq!(count.left(&(String::new(), 100_000)), 0);
        assert_eq!(count.left(&(String::new(), 10_000)), 50_000);
    }

    #[test]
    fn the_folder_is_roots_alone() {
        let (pc, d) = setup();
        wrong(&pc.service(&d)).unwrap();
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(std::fs::metadata(&d).unwrap().permissions().mode() & 0o777, 0o700);
        assert_eq!(std::fs::metadata(d.join("u.json")).unwrap().permissions().mode() & 0o777, 0o600);
    }
}
