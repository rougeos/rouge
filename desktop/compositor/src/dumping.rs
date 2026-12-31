//! A program that writes its memory to be read (a core) is silent until it is done, which takes
//! seconds for a large one, and a SIGKILL cuts what it writes short (T2615). The kernel says which
//! it is. Such a one is not killed for `bound()`.

use std::time::Duration;

use crate::test_hooks::{self, Hook};

/// How long it is left to finish.
const BOUND: Duration = Duration::from_secs(30);

pub fn bound() -> Duration {
    test_hooks::parsed(Hook::DumpMs).map_or(BOUND, Duration::from_millis)
}

/// One that cannot be read is not. (The kernel makes this file from what it holds: no wait for the
/// program, which may be stuck.)
pub fn is_dumping(pid: u32) -> bool {
    status(pid).is_some_and(|s| field(&s, "CoreDumping:") == Some("1"))
}

/// Ends the programs that `parent` started and feeds: they end as it does, which closes their input,
/// but one that writes its core holds it open, and they would keep the names they have on the bus from
/// the next one's.
pub fn end_fed(parent: u32) {
    let parent = parent.to_string();
    let Ok(all) = std::fs::read_dir("/proc") else { return };
    for pid in all.flatten().filter_map(|e| e.file_name().to_str()?.parse::<u32>().ok()) {
        if !status(pid).is_some_and(|s| field(&s, "PPid:") == Some(parent.as_str())) {
            continue;
        }
        // (A pipe, or the socket that some runtimes use as one. One started to run by itself has neither.)
        let input = std::fs::read_link(format!("/proc/{pid}/fd/0"));
        let is_fed = input.is_ok_and(|to| to.to_str().is_some_and(|to| to.starts_with("pipe:") || to.starts_with("socket:")));
        if is_fed && !is_dumping(pid) {
            // SAFETY: a signal. Its number is its own: its parent, which writes its core, takes no end of it.
            unsafe { libc::kill(pid as libc::pid_t, libc::SIGTERM) };
        }
    }
}

fn status(pid: u32) -> Option<String> {
    // (The checks can say what one's status is: no runner of theirs can hold a program in its core.)
    let said = test_hooks::var_os(Hook::Status).and_then(|folder| std::fs::read(std::path::Path::new(&folder).join(pid.to_string())).ok());
    let status = match said {
        Some(said) => said,
        None => std::fs::read(format!("/proc/{pid}/status")).ok()?,
    };
    // (A program's name may be any bytes.)
    Some(String::from_utf8_lossy(&status).into_owned())
}

fn field<'a>(status: &'a str, name: &str) -> Option<&'a str> {
    status.lines().find_map(|line| line.strip_prefix(name)).map(str::trim)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_status_says_whether_its_core_is_written() {
        let of = |status: &str| field(status, "CoreDumping:") == Some("1");
        assert!(of("Name:\tshell\nCoreDumping:\t1\nTHP_enabled:\t1\n"));
        assert!(!of("Name:\tshell\nCoreDumping:\t0\nTHP_enabled:\t1\n"));
        // An older kernel, a program that has ended, a name that says it.
        assert!(!of("Name:\tshell\nState:\tZ (zombie)\n"));
        assert!(!of("Name:\tCoreDumping: 1\n"));
        assert!(!of(""));
    }

    #[test]
    fn a_running_program_and_none_are_not_dumping() {
        let me = std::process::id();
        assert_eq!(status(me).as_deref().and_then(|s| field(s, "CoreDumping:")), Some("0"));
        assert!(!is_dumping(me));
        assert!(!is_dumping(u32::MAX));
    }
}
