//! Ending a user's programs before their folder is closed.
//!
//! Everything a user runs lives in their slice, user-<uid>.slice (logind puts
//! sessions and the user's service manager there). The slice and every
//! process with the user's ID, or one of the user's subordinate IDs (a
//! rootless container's processes, task T215), are signalled, containers
//! and sandboxes included, and waited for.

use crate::util;
use std::time::{Duration, Instant};

fn uids_of(pid: &str) -> Option<Vec<u32>> {
    uids_in(std::path::Path::new("/proc"), pid)
}

/// A process's four user IDs; none for a zombie or a dead process (State Z
/// or X), which holds no file and is not waited for.
fn uids_in(root: &std::path::Path, pid: &str) -> Option<Vec<u32>> {
    let s = std::fs::read_to_string(root.join(pid).join("status")).ok()?;
    let state = s.lines().find_map(|l| l.strip_prefix("State:")).map(str::trim_start).unwrap_or("");
    if state.starts_with('Z') || state.starts_with('X') {
        return None;
    }
    let line = s.lines().find(|l| l.starts_with("Uid:"))?;
    Some(line.split_whitespace().skip(1).filter_map(|x| x.parse().ok()).collect())
}

/// The user's own ID, and the user's subordinate IDs if any (first, last).
#[derive(Clone, Copy)]
pub struct Ids {
    pub uid: u32,
    pub sub: Option<(u32, u32)>,
}

impl Ids {
    /// Whether a process with these user IDs (real, effective, saved,
    /// file system) is the user's: any of them is the user's.
    fn holds(&self, uids: &[u32]) -> bool {
        uids.iter().any(|u| *u == self.uid || self.sub.is_some_and(|(a, b)| (a..=b).contains(u)))
    }
}

fn is_users(ids: Ids, pid: i32) -> bool {
    uids_of(&pid.to_string()).map(|u| ids.holds(&u)).unwrap_or(false)
}

/// The user's processes. An error if /proc cannot be listed: never "none".
/// The service itself is never listed (its own process is left out, and
/// the thread that takes a user's file identity, session.rs, is a thread
/// of it: /proc lists processes, and shows the main thread's IDs).
pub fn pids_of(ids: Ids) -> Result<Vec<i32>, String> {
    pids_in(std::path::Path::new("/proc"), ids)
}

fn pids_in(root: &std::path::Path, ids: Ids) -> Result<Vec<i32>, String> {
    let me = std::process::id() as i32;
    let rd = std::fs::read_dir(root).map_err(|e| format!("{}: {e}", root.display()))?;
    let mut out = Vec::new();
    for e in rd {
        let e = e.map_err(|e| format!("{}: {e}", root.display()))?;
        let Some(p) = e.file_name().to_str().and_then(|n| n.parse::<i32>().ok()) else { continue };
        // A process that ended meanwhile is not the user's any more.
        if p != me && p != 1 && uids_in(root, &p.to_string()).map(|u| ids.holds(&u)).unwrap_or(false) {
            out.push(p);
        }
    }
    Ok(out)
}

// pidfd_open and pidfd_send_signal: the same number on every architecture.
const SYS_PIDFD_SEND_SIGNAL: libc::c_long = 424;
const SYS_PIDFD_OPEN: libc::c_long = 434;

/// Signal each process of `uid` through a pidfd: the pidfd is taken first,
/// then the process is checked to still be the user's, then signalled
/// through the pidfd. A pid that was reused in between belongs to another
/// process, which the check skips; if the pidfd's own process has gone, the
/// signal goes nowhere (ESRCH).
fn signal(ids: Ids, pids: &[i32], sig: i32) {
    for p in pids {
        // SAFETY: pidfd_open with no flags.
        let fd = unsafe { libc::syscall(SYS_PIDFD_OPEN, *p, 0) };
        if fd < 0 {
            continue;
        }
        if is_users(ids, *p) {
            // SAFETY: a pidfd we own, no siginfo.
            unsafe { libc::syscall(SYS_PIDFD_SEND_SIGNAL, fd as libc::c_int, sig, std::ptr::null::<libc::siginfo_t>(), 0) };
        }
        // SAFETY: closing the descriptor opened above.
        unsafe { libc::close(fd as libc::c_int) };
    }
}

fn systemctl(args: &[&str]) {
    // A unit that is not loaded is not an error here.
    let _ = util::run("systemctl", args, &[], Duration::from_secs(10));
}

/// End every program of the user: SIGTERM to the user's slice and to every
/// process with the user's ID or a subordinate ID of the user's, up to 5
/// seconds' grace, then SIGKILL, then the slice is stopped. Returns how many
/// processes were running.
pub fn end_programs(ids: Ids) -> Result<usize, String> {
    let uid = ids.uid;
    let slice = format!("user-{uid}.slice");
    let first = pids_of(ids)?;
    systemctl(&["kill", "--kill-whom=all", "--signal=SIGTERM", &slice]);
    signal(ids, &first, libc::SIGTERM);
    // The grace and the limit are counted from here, after the first
    // systemctl call (which may take up to 10 s); the limit is only met
    // after a listing that followed the SIGKILL.
    let start = Instant::now();
    let mut killed = false;
    loop {
        let pids = pids_of(ids)?;
        if pids.is_empty() {
            break;
        }
        if killed && start.elapsed() > Duration::from_secs(15) {
            return Err(format!("processes of uid {uid} or its subordinate IDs still running after 15 s: {pids:?}"));
        }
        if !killed && start.elapsed() > Duration::from_secs(5) {
            systemctl(&["kill", "--kill-whom=all", "--signal=SIGKILL", &slice]);
            killed = true;
        }
        if killed {
            signal(ids, &pids, libc::SIGKILL);
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    // Nothing is left in it, so this returns at once.
    systemctl(&["stop", &format!("user@{uid}.service"), &slice]);
    // Anything started meanwhile (a socket's or a timer's activation).
    let left = pids_of(ids)?;
    if !left.is_empty() {
        return Err(format!("processes of uid {uid} or its subordinate IDs started during the sign-out: {left:?}"));
    }
    Ok(first.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_process_is_the_users_by_any_of_its_ids() {
        let ids = Ids { uid: 1000, sub: Some((0x7000_0000, 0x7000_FFFF)) };
        assert!(ids.holds(&[1000, 1000, 1000, 1000]));
        assert!(ids.holds(&[0x7000_0000 + 999; 4]));
        assert!(ids.holds(&[0, 0, 0x7000_FFFF, 0]));
        assert!(!ids.holds(&[0x7001_0000; 4]));
        assert!(!ids.holds(&[1001, 0, 0x6FFF_FFFF, 65534]));
        let none = Ids { uid: 1000, sub: None };
        assert!(!none.holds(&[0x7000_0000; 4]));
        assert!(none.holds(&[0, 1000, 0, 0]));
    }

    fn fake_proc(entries: &[(&str, &str, u32)]) -> std::path::PathBuf {
        let root = std::env::temp_dir().join(format!("procs-test-{}-{}", std::process::id(), entries.len()));
        let _ = std::fs::remove_dir_all(&root);
        for (pid, state, uid) in entries {
            std::fs::create_dir_all(root.join(pid)).unwrap();
            std::fs::write(root.join(pid).join("status"),
                           format!("Name:\tx\nState:\t{state}\nUid:\t{uid}\t{uid}\t{uid}\t{uid}\n")).unwrap();
        }
        root
    }

    #[test]
    fn a_zombie_is_not_waited_for() {
        let ids = Ids { uid: 1000, sub: Some((0x7000_0000, 0x7000_FFFF)) };
        let root = fake_proc(&[("10", "S (sleeping)", 1000), ("11", "Z (zombie)", 1000), ("12", "X (dead)", 0x7000_0001),
                               ("13", "R (running)", 0x7000_0001), ("14", "S (sleeping)", 1001)]);
        let mut got = pids_in(&root, ids).unwrap();
        got.sort();
        assert_eq!(got, vec![10, 13]);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn a_proc_that_cannot_be_read_is_an_error() {
        let ids = Ids { uid: 1000, sub: None };
        assert!(pids_in(std::path::Path::new("/nonexistent-proc-for-test"), ids).is_err());
    }
}
