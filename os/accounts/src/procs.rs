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
    let s = std::fs::read_to_string(format!("/proc/{pid}/status")).ok()?;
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

pub fn pids_of(ids: Ids) -> Vec<i32> {
    let me = std::process::id() as i32;
    std::fs::read_dir("/proc")
        .map(|rd| {
            rd.filter_map(|e| e.ok())
                .filter_map(|e| e.file_name().to_str().and_then(|n| n.parse::<i32>().ok()))
                .filter(|p| *p != me && *p != 1)
                .filter(|p| is_users(ids, *p))
                .collect()
        })
        .unwrap_or_default()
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
    let start = Instant::now();
    let first = pids_of(ids);
    systemctl(&["kill", "--kill-whom=all", "--signal=SIGTERM", &slice]);
    signal(ids, &first, libc::SIGTERM);
    let mut killed = false;
    loop {
        let pids = pids_of(ids);
        if pids.is_empty() {
            break;
        }
        if !killed && start.elapsed() > Duration::from_secs(5) {
            systemctl(&["kill", "--kill-whom=all", "--signal=SIGKILL", &slice]);
            signal(ids, &pids, libc::SIGKILL);
            killed = true;
        } else if killed {
            signal(ids, &pids, libc::SIGKILL);
        }
        if start.elapsed() > Duration::from_secs(15) {
            return Err(format!("processes of uid {uid} or its subordinate IDs still running after 15 s: {pids:?}"));
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    // Nothing is left in it, so this returns at once.
    systemctl(&["stop", &format!("user@{uid}.service"), &slice]);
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
}
