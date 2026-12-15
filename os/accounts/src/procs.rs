//! Ending a user's programs before their folder is closed.
//!
//! Everything a user runs lives in their slice, user-<uid>.slice (logind puts
//! sessions and the user's service manager there). The slice and every
//! process with the user's ID are signalled, containers and sandboxes
//! included.

use crate::util;
use std::time::{Duration, Instant};

fn uids_of(pid: &str) -> Option<Vec<u32>> {
    let s = std::fs::read_to_string(format!("/proc/{pid}/status")).ok()?;
    let line = s.lines().find(|l| l.starts_with("Uid:"))?;
    Some(line.split_whitespace().skip(1).filter_map(|x| x.parse().ok()).collect())
}

pub fn pids_of(uid: u32) -> Vec<i32> {
    let me = std::process::id() as i32;
    std::fs::read_dir("/proc")
        .map(|rd| {
            rd.filter_map(|e| e.ok())
                .filter_map(|e| e.file_name().to_str().and_then(|n| n.parse::<i32>().ok()))
                .filter(|p| *p != me && *p != 1)
                .filter(|p| uids_of(&p.to_string()).map(|u| u.contains(&uid)).unwrap_or(false))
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
fn signal(uid: u32, pids: &[i32], sig: i32) {
    for p in pids {
        // SAFETY: pidfd_open with no flags.
        let fd = unsafe { libc::syscall(SYS_PIDFD_OPEN, *p, 0) };
        if fd < 0 {
            continue;
        }
        if uids_of(&p.to_string()).map(|u| u.contains(&uid)).unwrap_or(false) {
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

/// End every program of `uid`: SIGTERM to the user's slice and to every
/// process with the user's ID, up to 5 seconds' grace, then SIGKILL, then
/// the slice is stopped. Returns how many processes were running.
pub fn end_programs(uid: u32) -> Result<usize, String> {
    let slice = format!("user-{uid}.slice");
    let start = Instant::now();
    let first = pids_of(uid);
    systemctl(&["kill", "--kill-whom=all", "--signal=SIGTERM", &slice]);
    signal(uid, &first, libc::SIGTERM);
    let mut killed = false;
    loop {
        let pids = pids_of(uid);
        if pids.is_empty() {
            break;
        }
        if !killed && start.elapsed() > Duration::from_secs(5) {
            systemctl(&["kill", "--kill-whom=all", "--signal=SIGKILL", &slice]);
            signal(uid, &pids, libc::SIGKILL);
            killed = true;
        } else if killed {
            signal(uid, &pids, libc::SIGKILL);
        }
        if start.elapsed() > Duration::from_secs(15) {
            return Err(format!("processes of uid {uid} still running after 15 s: {pids:?}"));
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    // Nothing is left in it, so this returns at once.
    systemctl(&["stop", &format!("user@{uid}.service"), &slice]);
    Ok(first.len())
}
