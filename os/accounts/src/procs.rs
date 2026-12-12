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

fn signal(pids: &[i32], sig: i32) {
    for p in pids {
        // SAFETY: kill(2) with a pid read from /proc; a pid that has gone
        // away gives ESRCH, which is ignored.
        unsafe {
            libc::kill(*p, sig);
        }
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
    signal(&first, libc::SIGTERM);
    let mut killed = false;
    loop {
        let pids = pids_of(uid);
        if pids.is_empty() {
            break;
        }
        if !killed && start.elapsed() > Duration::from_secs(5) {
            systemctl(&["kill", "--kill-whom=all", "--signal=SIGKILL", &slice]);
            signal(&pids, libc::SIGKILL);
            killed = true;
        } else if killed {
            signal(&pids, libc::SIGKILL);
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
