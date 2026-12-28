//! What fcitx5 may do, put on it before its first line runs (T1922, piece 2;
//! docs/proposals/input-methods.md, section 10, "Its limits").
//!
//! - **bubblewrap puts the walls up** (`arguments`): no network, no other program's processes or sockets,
//!   the system's files to read, and to write one folder for the learned words and a little room in memory.
//!   There is no `/proc` and no `/dev`. Its settings are made here, at each start, and can't be changed.
//! - **The kernel holds the rest:** how much memory it has and how long a file can be (`limits`), and a
//!   short list of calls that it does not get (`filter`), which bubblewrap puts on last. It starts no other
//!   process, for each would have as much again.
//! - One that can't have all of this is not started (engine.rs).

use std::{ffi::OsString, os::fd::RawFd, path::Path};

use crate::calls::*;

pub const BWRAP: &str = "/usr/bin/bwrap";

/// Its add-ons, and no other of those that are there: who speaks to us, and the methods. Pinyin has its signs
/// from `punctuation`, and does not load without it.
const PROGRAM: [&str; 5] = ["/usr/bin/fcitx5", "--disable", "all", "--enable", "dbus,dbusfrontend,keyboard,hangul,pinyin,punctuation"];

const ENVIRONMENT: [(&str, &str); 10] = [
    ("LANG", "C.UTF-8"),
    ("PATH", "/usr/bin"),
    ("HOME", "/room"),
    ("XDG_RUNTIME_DIR", "/room"),
    ("XDG_CACHE_HOME", "/room"),
    ("XDG_CONFIG_HOME", "/settings"),
    ("XDG_DATA_HOME", "/words"),
    ("XDG_DATA_DIRS", "/usr/share"),
    ("DBUS_SESSION_BUS_ADDRESS", "unix:path=/line"),
    // Its threads share one heap. The C library would give each one 64 MiB of address space, and
    // `MEMORY` would be full of them.
    ("MALLOC_ARENA_MAX", "1"),
];

/// Its room in memory, in bytes.
const ROOM: &str = "4194304";

/// Its settings, by their files. The desktop has the shortcuts and shows which method is on, so all of its
/// own are off. The key for Chinese characters in Korean is too. In pinyin's list the arrows go from word to
/// word and two keys turn the page. It offers no emoji and no signs, for which there is the picker, and none of
/// the rare characters that a face for Chinese often lacks (Unicode's Extension B).
pub const SETTINGS: [(&str, &str); 5] = [
    (
        "/settings/fcitx5/profile",
        "[Groups/0]\nName=Default\nDefault Layout=us\nDefaultIM=keyboard-us\n\
         [Groups/0/Items/0]\nName=keyboard-us\nLayout=\n\
         [Groups/0/Items/1]\nName=hangul\nLayout=\n\
         [Groups/0/Items/2]\nName=pinyin\nLayout=\n\
         [GroupOrder]\n0=Default\n",
    ),
    (
        "/settings/fcitx5/config",
        "[Hotkey]\nTriggerKeys=\nAltTriggerKeys=\nActivateKeys=\nDeactivateKeys=\n\
         EnumerateForwardKeys=\nEnumerateBackwardKeys=\nEnumerateGroupForwardKeys=\nEnumerateGroupBackwardKeys=\n\
         PrevPage=\nNextPage=\nPrevCandidate=\nNextCandidate=\nTogglePreedit=\nEnumerateWithTriggerKeys=False\n\
         [Behavior]\nShowInputMethodInformation=False\n",
    ),
    ("/settings/fcitx5/conf/hangul.conf", "HanjaModeToggleKey=\n"),
    (
        "/settings/fcitx5/conf/pinyin.conf",
        "PageSize=9\nEmojiEnabled=False\nSymbolsEnabled=False\nExtBEnabled=False\nFirstRun=False\n\
         ForgetWord=\nFilterByStroke=\nQuickPhraseKey=\nVAsQuickphrase=False\n\
         ChooseCharFromPhrase=\nChooseLastCharFromPhrase=\n\
         [PrevPage]\n0=minus\n1=Page_Up\n[NextPage]\n0=equal\n1=Page_Down\n\
         [PrevCandidate]\n0=Up\n[NextCandidate]\n0=Down\n",
    ),
    ("/settings/fcitx5/conf/punctuation.conf", "Hotkey=\n"),
];

/// bubblewrap's arguments. `line` is the socket that fcitx5 connects to, `words` the folder of the learned
/// words, `settings` a descriptor for each of `SETTINGS`, to be read, and `filter` one for the calls.
pub fn arguments(line: &Path, words: &Path, settings: [RawFd; SETTINGS.len()], filter: RawFd) -> Vec<OsString> {
    let mut all: Vec<OsString> = Vec::new();
    let mut add = |some: &[&str]| all.extend(some.iter().map(OsString::from));
    add(&["--unshare-all", "--unshare-user", "--disable-userns", "--die-with-parent", "--new-session"]);
    // It is the child of the process that we start, and nobody is between them (engine.rs, `is_ours`).
    add(&["--as-pid-1", "--clearenv", "--chdir", "/"]);
    for (name, value) in ENVIRONMENT {
        add(&["--setenv", name, value]);
    }
    add(&["--ro-bind", "/usr", "/usr", "--ro-bind-try", "/etc/ld.so.cache", "/etc/ld.so.cache"]);
    for link in ["/bin", "/sbin", "/lib", "/lib64"] {
        if let Some(to) = std::fs::read_link(link).ok().and_then(|to| to.into_os_string().into_string().ok()) {
            add(&["--symlink", &to, link]);
        }
    }
    add(&["--size", ROOM, "--perms", "0700", "--tmpfs", "/room"]);
    for ((file, _), fd) in SETTINGS.iter().zip(settings) {
        add(&["--ro-bind-data", &fd.to_string(), file]);
    }
    all.extend(["--bind".into(), words.into(), "/words/fcitx5".into()]);
    all.extend(["--ro-bind".into(), line.into(), "/line".into()]);
    // (What it is all put into is memory too, and would be room without a bound.)
    all.extend(["--remount-ro", "/", "--seccomp", &filter.to_string(), "--"].map(OsString::from));
    all.extend(PROGRAM.map(OsString::from));
    all
}

/// Address space: more than twice what pinyin has at the most, 110 MiB. Korean has 17.
const MEMORY: u64 = 256 << 20;
/// The longest file that it writes.
const FILE: u64 = 64 << 20;

/// The longest core dump: none. With 0 a system that hands them to a program would still start that, with the
/// memory to read; with 1 the kernel does not begin.
const CORE: u64 = 1;

/// The limits, for the process that calls this and those that it starts. Between fork and exec: it makes
/// nothing but system calls.
pub fn limits() -> std::io::Result<()> {
    for (what, most) in [(libc::RLIMIT_AS, MEMORY), (libc::RLIMIT_FSIZE, FILE), (libc::RLIMIT_CORE, CORE), (libc::RLIMIT_NOFILE, 256)] {
        let limit = libc::rlimit { rlim_cur: most, rlim_max: most };
        // SAFETY: reads one rlimit of ours.
        if unsafe { libc::setrlimit(what, &limit) } != 0 {
            return Err(std::io::Error::last_os_error());
        }
    }
    Ok(())
}

/// The calls that it does not get: to look into another process or change it, the kernel's store of keys,
/// memory that `limits` does not count, and the large parts of the kernel that no method needs.
const REFUSED: [i64; 16] = [
    libc::SYS_ptrace, libc::SYS_process_vm_readv, libc::SYS_process_vm_writev,
    libc::SYS_add_key, libc::SYS_request_key, libc::SYS_keyctl,
    libc::SYS_memfd_create, libc::SYS_shmget, libc::SYS_msgget, libc::SYS_semget,
    libc::SYS_io_uring_setup, libc::SYS_bpf, libc::SYS_perf_event_open, libc::SYS_userfaultfd, libc::SYS_fanotify_init,
    // What it asks for is in memory, where a filter can't look. The C library then takes the older `clone`.
    libc::SYS_clone3,
];
#[cfg(target_arch = "x86_64")]
const REFUSED_HERE: &[i64] = &[libc::SYS_fork, libc::SYS_vfork];
#[cfg(not(target_arch = "x86_64"))]
const REFUSED_HERE: &[i64] = &[];
/// Whether a number is this or higher.
const AT_LEAST: u32 = libc::BPF_JMP | libc::BPF_JGE | libc::BPF_K;
/// On x86_64 the same calls can be made by other numbers, from here on.
const OTHER_NUMBERS: u32 = 0x4000_0000;

/// The filter, as bubblewrap reads it. One that is refused is told that there is no such call.
pub fn filter() -> Vec<u8> {
    let no = || step(RETURN, refuse(libc::ENOSYS), 0, 0);
    let mut p = begins();
    p.extend([step(AT_LEAST, OTHER_NUMBERS, 0, 1), no()]);
    for call in REFUSED.iter().chain(REFUSED_HERE) {
        p.extend([step(EQUAL, *call as u32, 0, 1), no()]);
    }
    // A thread of this process, never a new process.
    p.extend([
        step(EQUAL, libc::SYS_clone as u32, 0, 4),
        step(LOAD, ARGUMENT[0], 0, 0),
        step(ANY_BIT, libc::CLONE_THREAD as u32, 1, 0),
        step(RETURN, refuse(libc::EPERM), 0, 0),
        step(RETURN, libc::SECCOMP_RET_ALLOW, 0, 0),
    ]);
    // No socket but to a program on this computer. (It has no network either.)
    p.extend([
        step(EQUAL, libc::SYS_socket as u32, 0, 4),
        step(LOAD, ARGUMENT[0], 0, 0),
        step(EQUAL, libc::AF_UNIX as u32, 1, 0),
        step(RETURN, refuse(libc::EAFNOSUPPORT), 0, 0),
        step(RETURN, libc::SECCOMP_RET_ALLOW, 0, 0),
    ]);
    p.push(step(RETURN, libc::SECCOMP_RET_ALLOW, 0, 0));
    let bytes = |s: libc::sock_filter| {
        let [a, b] = s.code.to_ne_bytes();
        let [c, d, e, f] = s.k.to_ne_bytes();
        [a, b, s.jt, s.jf, c, d, e, f]
    };
    p.into_iter().flat_map(bytes).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn all() -> Vec<String> {
        let all = arguments(Path::new("/run/user/1/rouge-compositor/typing"), Path::new("/home/a/words"), [10, 11, 12, 14, 15], 13);
        all.into_iter().map(|a| a.into_string().unwrap()).collect()
    }

    fn has(all: &[String], some: &[&str]) -> bool {
        all.windows(some.len()).any(|w| w == some)
    }

    /// The whole of what it can write to, and of what is the person's in there.
    #[test]
    fn one_folder_can_be_written() {
        let all = all();
        let binds: Vec<_> = all.iter().enumerate().filter(|(_, a)| a.starts_with("--bind") || a.starts_with("--dev") || a.starts_with("--proc")).collect();
        assert_eq!(binds.len(), 1);
        assert!(has(&all, &["--bind", "/home/a/words", "/words/fcitx5"]));
        let read: Vec<_> = all.windows(2).filter(|w| w[0] == "--ro-bind" || w[0] == "--ro-bind-try").map(|w| w[1].as_str()).collect();
        assert_eq!(read, ["/usr", "/etc/ld.so.cache", "/run/user/1/rouge-compositor/typing"]);
        assert!(has(&all, &["--size", ROOM, "--perms", "0700", "--tmpfs", "/room"]));
        // Last, so that nothing is added after it.
        assert!(has(&all, &["--remount-ro", "/", "--seccomp", "13", "--", "/usr/bin/fcitx5"]));
    }

    #[test]
    fn it_shares_nothing_and_ends_with_us() {
        let all = all();
        for one in ["--unshare-all", "--unshare-user", "--disable-userns", "--die-with-parent", "--new-session", "--as-pid-1", "--clearenv"] {
            assert_eq!(all.iter().filter(|a| *a == one).count(), 1, "{one}");
        }
        assert!(!all.iter().any(|a| a.starts_with("--share") || a.starts_with("--cap-add")));
        assert_eq!(all[all.len() - 5..], PROGRAM);
    }

    #[test]
    fn each_setting_has_its_file() {
        let all = all();
        for (fd, (file, text)) in ["10", "11", "12", "14", "15"].into_iter().zip(SETTINGS) {
            assert!(has(&all, &["--ro-bind-data", fd, file]));
            // It goes through a pipe that nobody reads yet.
            assert!(text.len() < 4096 && text.ends_with('\n') && !text.contains("  "), "{file}");
        }
    }
}
