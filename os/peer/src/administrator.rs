//! Whether a caller's account is an administrator's, as the computer has it at
//! this moment. The groups of the caller's process (`SO_PEERGROUPS`) are those of
//! its sign-in, and say nothing of a right that was given or taken since.
//!
//! The C library is asked, so this works for a service that is not root and may
//! not read the accounts' files. On Rouge its answer comes from the account
//! service: nss-systemd asks `systemd-userdbd`, whose worker asks
//! `/run/systemd/userdb/com.rougeos.Accounts`; where the first is not running,
//! nss-systemd asks the second itself. The account service answers from its
//! memory, which it renews before a change of a right is answered.
//!
//! nss-systemd waits up to 45 s for an answer (sd-varlink's own limit, systemd
//! 261.5), and three things are asked. So each question has a thread and [`TIME`].

use crate::Caller;
use std::ffi::{CStr, CString};
use std::io;
use std::mem::MaybeUninit;
use std::sync::{mpsc, Condvar, Mutex, MutexGuard};
use std::time::{Duration, Instant};

/// The group that an administrator is in.
const GROUP: &CStr = c"wheel";
/// The longest that a caller waits for the answer. After it, it is no.
const TIME: Duration = Duration::from_secs(2);
/// The most questions at once in one process, each on a thread of its own: many
/// people's, where nobody answers. One more is no at once.
pub(crate) const MOST: usize = 16;
/// More groups than an account of ours is ever in.
const GROUPS_MAX: usize = 4096;

impl Caller {
    /// Whether the caller is a person's program outside a sandbox and that
    /// person is an administrator now: asked anew at each call, so ask it for
    /// each thing that only an administrator may, also on one connection.
    ///
    /// No for root and for a system unit, which a service names itself
    /// ([`Caller::kind`]), and wherever it cannot be known: no answer in 2 s, no
    /// such account, no such group, 16 other questions under way. It takes about
    /// a millisecond, on the thread that asks; only the same person's other
    /// questions wait for it.
    ///
    /// Not for the account service itself, whose answer this is.
    pub fn is_administrator(&self) -> bool {
        self.is_administrator_by(&QUESTIONS, TIME, |uid| is_member(uid, GROUP))
    }

    pub(crate) fn is_administrator_by(&self, questions: &'static Questions, time: Duration, is: impl FnOnce(u32) -> Result<bool, String> + Send + 'static) -> bool {
        let uid = self.uid();
        self.is_user_unsandboxed()
            && questions.ask(uid, time, move || is(uid)).unwrap_or_else(|why| {
                say(format_args!("whether user {uid} is an administrator is not known, so no: {why}"));
                false
            })
    }
}

/// Whose questions are under way. One at a time for each person: one that gets no
/// answer keeps nobody else waiting, and there is no more than one thread a
/// person that is left behind.
pub(crate) struct Questions {
    of: Mutex<Vec<u32>>,
    ended: Condvar,
}

static QUESTIONS: Questions = Questions::new();

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

impl Questions {
    pub(crate) const fn new() -> Questions {
        Questions { of: Mutex::new(Vec::new()), ended: Condvar::new() }
    }

    /// What `question` answers, or why there is no answer in `time`. The next
    /// one of the same person begins after it, so that it never has an answer
    /// from before it was asked.
    pub(crate) fn ask(&'static self, uid: u32, time: Duration, question: impl FnOnce() -> Result<bool, String> + Send + 'static) -> Result<bool, String> {
        let end = Instant::now() + time;
        let late = || format!("no answer in {} ms", time.as_millis());
        let (mut of, waited) = self.ended.wait_timeout_while(lock(&self.of), time, |of| of.contains(&uid)).unwrap_or_else(|e| e.into_inner());
        if waited.timed_out() {
            return Err(late());
        }
        if of.len() >= MOST {
            return Err(format!("{MOST} other questions are under way"));
        }
        of.push(uid);
        drop(of);
        let (tell, told) = mpsc::channel();
        let ended = move || {
            lock(&self.of).retain(|u| *u != uid);
            self.ended.notify_all();
        };
        let asked = std::thread::Builder::new().name("administrator".into()).spawn(move || {
            let answer = question();
            ended();
            // Nobody listens any more where it came too late.
            let _ = tell.send(answer);
        });
        if let Err(e) = asked {
            ended();
            return Err(format!("no thread to ask on: {e}"));
        }
        told.recv_timeout(end.saturating_duration_since(Instant::now())).unwrap_or_else(|_| Err(late()))
    }
}

/// Whether the account of `uid` is in `group`, its own group counted.
pub(crate) fn is_member(uid: u32, group: &CStr) -> Result<bool, String> {
    // SAFETY: `e`, `b` and `found` are `entry`'s, and `n` is the length of `b`. What
    // is found points into `b`.
    let person = entry(|e, b, n, found| unsafe { libc::getpwuid_r(uid, e, b, n, found) }, |p| unsafe { account_in(p, uid) });
    let (name, own) = person.map_err(|e| format!("its account: {e}"))?.ok_or("no such account")??;
    // SAFETY: as above.
    let wanted = entry(|e, b, n, found| unsafe { libc::getgrnam_r(group.as_ptr(), e, b, n, found) }, |g: &libc::group| g.gr_gid);
    let wanted = wanted.map_err(|e| format!("the group {group:?}: {e}"))?.ok_or_else(|| format!("no group {group:?}"))?;
    Ok(groups_of(&name, own)?.contains(&wanted))
}

/// The name and the own group of the account `p`, found for `uid`.
///
/// # Safety
/// Its name is null or the start of a text that ends in a zero byte.
pub(crate) unsafe fn account_in(p: &libc::passwd, uid: u32) -> Result<(CString, u32), String> {
    if p.pw_uid != uid {
        return Err(format!("the account that was found is user {}'s", p.pw_uid));
    }
    if p.pw_name.is_null() {
        return Err("its account has no name".into());
    }
    // SAFETY: as the caller says.
    Ok((unsafe { CStr::from_ptr(p.pw_name) }.to_owned(), p.pw_gid))
}

/// What `read` takes of the entry that `ask`, one of the C library's lookups,
/// finds. None where there is none.
fn entry<T, R>(ask: impl Fn(*mut T, *mut libc::c_char, usize, *mut *mut T) -> libc::c_int, read: impl Fn(&T) -> R) -> io::Result<Option<R>> {
    let mut texts = vec![0 as libc::c_char; 4096];
    loop {
        let (mut entry, mut found) = (MaybeUninit::<T>::zeroed(), std::ptr::null_mut());
        match ask(entry.as_mut_ptr(), texts.as_mut_ptr(), texts.len(), &mut found) {
            // SAFETY: the lookup found an entry, and `found` is where it is:
            // `entry`, whose texts are in `texts`. Both are still there.
            0 => return Ok(unsafe { found.as_ref() }.map(&read)),
            libc::ERANGE if texts.len() < 1 << 20 => texts.resize(texts.len() * 4, 0),
            libc::EINTR => {}
            e => return Err(io::Error::from_raw_os_error(e)),
        }
    }
}

/// The groups of the account `name`, whose own is `own`.
fn groups_of(name: &CStr, own: u32) -> Result<Vec<u32>, String> {
    let mut groups = vec![0; 64];
    loop {
        let mut n = groups.len() as libc::c_int;
        // SAFETY: `name` ends with a zero byte, and at most `n` groups are written.
        let all = unsafe { libc::getgrouplist(name.as_ptr(), own, groups.as_mut_ptr(), &mut n) } >= 0;
        if all {
            groups.truncate(n as usize);
            return Ok(groups);
        }
        if groups.len() >= GROUPS_MAX {
            return Err("in more groups than can be read".into());
        }
        groups.resize(groups.len() * 4, 0);
    }
}

/// `why` in the log, once a minute at most: a caller can make it happen as often
/// as they like.
fn say(why: std::fmt::Arguments) {
    static SAID: Mutex<Option<Instant>> = Mutex::new(None);
    let mut said = lock(&SAID);
    if said.is_none_or(|at| at.elapsed() >= Duration::from_secs(60)) {
        *said = Some(Instant::now());
        crate::log!("{why}");
    }
}
