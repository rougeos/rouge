//! Whether a program is GPUI's (T2908): by two of GPUI's own source paths,
//! which its panics carry into the program's file. GPUI is linked into the
//! program whole and maps no file that tells it.
//!
//! Asked only for a client that no mapped file classes (toolkit.rs). The file
//! is the process's own program (`/proc/<pid>/exe`), read on one thread of its
//! own, one program at a time, `BOUND` of it at most. Nothing waits for the
//! answer. It is remembered by the file (device, inode, size and both times),
//! `REMEMBERED` of them, so a second start is not read again.
//!
//! What a wrong answer costs: that program's finger scroll goes a third as far.

use std::{
    collections::VecDeque,
    fs::File,
    io::Read,
    os::unix::fs::MetadataExt,
    sync::mpsc::{Receiver, SyncSender, sync_channel},
    time::{Duration, Instant},
};

use memchr::memmem::Finder;

/// GPUI's own crate, and its Linux one, by the name it has had before and has
/// now. A program holds the first and one of the others. Whole paths, not a
/// crate's name, which a program that only speaks of GPUI could hold.
const CORE: &[u8] = b"crates/gpui/src";
const LINUX: [&[u8]; 2] = [b"crates/gpui_platform_linux/src", b"crates/gpui_linux/src"];

/// No more of a program than this is read (Sonora's is 117 MB).
const BOUND: u64 = 256 << 20;
const CHUNK: usize = 1 << 20;
const REMEMBERED: usize = 64;
/// Programs waiting to be read at most; one more is left unknown.
const WAITING: usize = 16;

/// Whether what `file` holds, up to `bound`, has the marks.
fn holds(mut file: impl Read, bound: u64) -> bool {
    let core = Finder::new(CORE);
    let linux = LINUX.map(Finder::new);
    // Kept from one piece to the next, so that a mark across two is found.
    let keep = LINUX.iter().map(|m| m.len()).max().unwrap_or(0) - 1;
    let mut buf = vec![0; keep + CHUNK];
    let (mut held, mut read, mut has_core, mut has_linux) = (0, 0u64, false, false);
    while read < bound {
        let room = (buf.len() - held).min(usize::try_from(bound - read).unwrap_or(usize::MAX));
        let n = match file.read(&mut buf[held..held + room]) {
            Ok(0) => break,
            Ok(n) => n,
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(_) => break,
        };
        read += n as u64;
        let all = &buf[..held + n];
        has_core = has_core || core.find(all).is_some();
        has_linux = has_linux || linux.iter().any(|f| f.find(all).is_some());
        if has_core && has_linux {
            return true;
        }
        let kept = all.len().min(keep);
        buf.copy_within(held + n - kept..held + n, 0);
        held = kept;
    }
    false
}

/// Which file, in which state.
type Key = (u64, u64, u64, i64, i64, i64, i64);

/// The answers, the oldest forgotten first.
#[derive(Default)]
struct Seen(VecDeque<(Key, bool)>);

impl Seen {
    /// Whether the program at `path` has the marks, and whether it had to be read to know. A file that
    /// can't be read, or is none, has none and is not remembered.
    fn ask(&mut self, path: &str, slow: Duration) -> bool {
        let Ok(file) = File::open(path) else { return false };
        let Ok(m) = file.metadata() else { return false };
        if !m.is_file() {
            return false;
        }
        let key = (m.dev(), m.ino(), m.len(), m.mtime(), m.mtime_nsec(), m.ctime(), m.ctime_nsec());
        if let Some((_, is)) = self.0.iter().find(|(k, _)| *k == key) {
            return *is;
        }
        std::thread::sleep(slow);
        let is = holds(file, BOUND);
        if self.0.len() == REMEMBERED {
            self.0.pop_front();
        }
        self.0.push_back((key, is));
        is
    }
}

/// The thread that reads programs.
pub struct Scanner(SyncSender<(u64, libc::pid_t)>);

impl Scanner {
    /// Starts it. `answer` gets each question's number, the answer and how long it took. None if no
    /// thread can be had.
    pub fn start(slow: Duration, answer: impl Fn(u64, bool, Duration) + Send + 'static) -> Option<Scanner> {
        let (ask, asked): (_, Receiver<(u64, libc::pid_t)>) = sync_channel(WAITING);
        let thread = std::thread::Builder::new().name("gpui".into()).stack_size(128 << 10).spawn(move || {
            let mut seen = Seen::default();
            for (n, pid) in asked {
                let t = Instant::now();
                let is = seen.ask(&format!("/proc/{pid}/exe"), slow);
                answer(n, is, t.elapsed());
            }
        });
        match thread {
            Ok(_) => Some(Scanner(ask)),
            Err(e) => {
                tracing::warn!("toolkits: no program is read: {e}");
                None
            }
        }
    }

    /// Asks about a process, without ever waiting. False: it is not asked.
    pub fn ask(&self, n: u64, pid: libc::pid_t) -> bool {
        self.0.try_send((n, pid)).is_ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HAS: &[u8] = b"/a/crates/gpui/src/window.rs\0/a/crates/gpui_platform_linux/src/linux.rs";

    fn at(before: usize, what: &[u8]) -> Vec<u8> {
        let mut file = vec![0; before];
        file.extend_from_slice(what);
        file
    }

    #[test]
    fn gpui_is_told_by_two_of_its_own_paths() {
        assert!(holds(HAS, BOUND));
        assert!(holds(&b"crates/gpui_linux/src crates/gpui/src"[..], BOUND), "the older name, in the other order");
        for not in [
            &b"crates/gpui/src"[..],
            b"crates/gpui_platform_linux/src",
            b"gpui gpui_platform_linux gpui_linux a list of crates, crates/gpui",
            b"",
        ] {
            assert!(!holds(not, BOUND), "{:?}", String::from_utf8_lossy(not));
        }
    }

    #[test]
    fn a_mark_across_two_pieces_is_found_and_nothing_past_the_bound() {
        for before in [CHUNK - 5, CHUNK + 28, 2 * CHUNK - HAS.len() / 2] {
            assert!(holds(&at(before, HAS)[..], BOUND), "{before}");
        }
        assert!(!holds(&at(3 * CHUNK, HAS)[..], 3 * CHUNK as u64));
    }

    #[test]
    fn a_program_is_read_once_until_it_changes() {
        let path = std::env::temp_dir().join(format!("gpui-seen-{}", std::process::id()));
        let path = path.to_str().expect("a path of text");
        std::fs::write(path, HAS).expect("written");
        let mut seen = Seen::default();
        assert!(seen.ask(path, Duration::ZERO));
        let t = Instant::now();
        assert!(seen.ask(path, Duration::from_secs(5)));
        assert!(t.elapsed() < Duration::from_secs(1), "it was read again");
        std::fs::write(path, b"another program").expect("written");
        assert!(!seen.ask(path, Duration::ZERO));
        let _ = std::fs::remove_file(path);
        assert!(!seen.ask(path, Duration::ZERO));
    }

    /// Not a check: what the marks say of the files named in `ROUGE_GPUI_FILES` (a colon between two),
    /// and how long each takes to read, cold (its pages dropped first) and warm.
    #[test]
    #[ignore = "reads what is named"]
    fn the_marks_in_the_files_named() {
        use std::os::fd::AsRawFd;
        for path in std::env::var("ROUGE_GPUI_FILES").expect("ROUGE_GPUI_FILES").split(':').filter(|p| !p.is_empty()) {
            let file = File::open(path).expect(path);
            let len = file.metadata().expect(path).len();
            let time = || {
                let t = Instant::now();
                let is = holds(File::open(path).expect(path), BOUND);
                (is, t.elapsed().as_secs_f64() * 1000.0)
            };
            // SAFETY: a file that is open; the call only drops its cached pages.
            unsafe {
                libc::fdatasync(file.as_raw_fd());
                libc::posix_fadvise(file.as_raw_fd(), 0, 0, libc::POSIX_FADV_DONTNEED);
            }
            let (is, cold) = time();
            let (_, warm) = time();
            println!("marks {is} size {} cold {cold:.0} ms warm {warm:.0} ms {path}", len);
        }
    }
}
