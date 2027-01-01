//! Opening an entry of an open directory only if it is a regular file (packages/fs/README.md),
//! for an app that hands files it did not make to a decoder: between listing a folder and opening
//! an entry, the entry can become a link, a pipe or a device.
//!
//! What is opened is what had the name at one moment, whatever becomes of the name afterwards, and
//! a link is never followed.
//!
//! - Linux: the entry is pinned with `O_PATH`, which runs no file's, pipe's or device's own open.
//!   Its type is read from the pin, and only a regular file is then opened for reading, through the
//!   pin (`/proc/self/fd`) and not by its name again. So a pipe or a device is never opened.
//!   Without `/proc` the answer is `ENOSYS`, never a weaker open.
//! - macOS and others: their public interfaces have no such pin. The type is read by name, then the
//!   entry is opened without following a link and without waiting, then the type is read again from
//!   what was opened. A pipe or a device put in the entry's place between the first two calls is
//!   opened and closed, never read.
//!
//! It blocks, as `std::fs` does.

use std::ffi::{CStr, OsStr};
use std::fmt;
use std::fs::File;
use std::io;
use std::os::fd::{AsRawFd, BorrowedFd, FromRawFd};

/// Why an entry was not opened. Nothing is left open in each case.
#[derive(Debug)]
pub enum OpenError {
    /// The entry is something else: a link (even to a file), a folder, a pipe, a socket, a device.
    NotRegular,
    /// There is no entry of that name in the directory (or the directory itself was removed), or a
    /// file system that is another program withdrew the file before it was open.
    Missing,
    /// The name is not a single entry's: refused before any call.
    InvalidName,
    /// The system refused for another reason (no permission, ...): its own error, which names no
    /// path.
    Other(io::Error),
}

impl fmt::Display for OpenError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            OpenError::NotRegular => f.write_str("the item is not a regular file"),
            OpenError::Missing => f.write_str("the item to open is not there"),
            OpenError::InvalidName => f.write_str("the name is not a single entry's name"),
            OpenError::Other(e) => write!(f, "the open failed: {e}"),
        }
    }
}

impl std::error::Error for OpenError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            OpenError::Other(e) => Some(e),
            _ => None,
        }
    }
}

/// Opens the entry `name` of `directory` for reading, at its start, only if it is a regular file.
pub fn open_regular_file(directory: BorrowedFd<'_>, name: &OsStr) -> Result<File, OpenError> {
    let name = super::entry_name(name).ok_or(OpenError::InvalidName)?;
    open(directory, &name, || ())
}

/// An inode's or a device's number as Node's `fstat` gives it with `bigint`: libuv keeps all 64
/// bits and Node reads them as signed, so a number from 2^63 up is negative (a document portal's
/// inode numbers use that bit half the time).
pub fn node_number(number: u64) -> i128 {
    i128::from(number)
}

/// `meanwhile` runs between reading the entry's type and opening it: where the checks put
/// something else in its place.
#[cfg(target_os = "linux")]
fn open(directory: BorrowedFd<'_>, name: &CStr, meanwhile: impl FnOnce()) -> Result<File, OpenError> {
    let pin = open_at(directory, name, libc::O_PATH | libc::O_NOFOLLOW)?;
    check_regular(&pin)?;
    meanwhile();
    open_pinned("/proc/self/fd", &pin)
}

/// Opens for reading what `pin` holds; `descriptors` is where the system shows this process's own.
#[cfg(target_os = "linux")]
fn open_pinned(descriptors: &str, pin: &File) -> Result<File, OpenError> {
    let path = format!("{descriptors}/{}", pin.as_raw_fd());
    File::open(&path).map_err(|e| {
        if e.raw_os_error() != Some(libc::ENOENT) {
            return OpenError::Other(e);
        }
        // The pin holds a file whose name is gone, so on a local file system what is not there is
        // `/proc`. Where another program is the file system, that program can have withdrawn the
        // file: the descriptor's own link is then still there.
        let is_shown = std::fs::symlink_metadata(&path).is_ok();
        if is_shown { OpenError::Missing } else { OpenError::Other(io::Error::from_raw_os_error(libc::ENOSYS)) }
    })
}

#[cfg(not(target_os = "linux"))]
fn open(directory: BorrowedFd<'_>, name: &CStr, meanwhile: impl FnOnce()) -> Result<File, OpenError> {
    let stat = super::stat_at(directory.as_raw_fd(), name).map_err(classify)?;
    if stat.st_mode & libc::S_IFMT != libc::S_IFREG {
        return Err(OpenError::NotRegular);
    }
    meanwhile();
    let file = open_at(directory, name, libc::O_RDONLY | libc::O_NOFOLLOW | libc::O_NONBLOCK | libc::O_NOCTTY)?;
    check_regular(&file)?;
    Ok(file)
}

fn open_at(directory: BorrowedFd<'_>, name: &CStr, flags: libc::c_int) -> Result<File, OpenError> {
    // SAFETY: the name is NUL-terminated and lives through the call, and `directory` is borrowed
    // for it.
    let fd = unsafe { libc::openat(directory.as_raw_fd(), name.as_ptr(), flags | libc::O_CLOEXEC) };
    if fd < 0 {
        return Err(classify(io::Error::last_os_error()));
    }
    // SAFETY: `fd` was just returned by openat and nothing else holds it.
    Ok(unsafe { File::from_raw_fd(fd) })
}

fn check_regular(file: &File) -> Result<(), OpenError> {
    if file.metadata().map_err(OpenError::Other)?.is_file() { Ok(()) } else { Err(OpenError::NotRegular) }
}

/// What a system error from looking the entry up means.
fn classify(e: io::Error) -> OpenError {
    match e.raw_os_error() {
        Some(libc::ENOENT) => OpenError::Missing,
        // `O_NOFOLLOW` on a link.
        Some(libc::ELOOP) => OpenError::NotRegular,
        _ => OpenError::Other(e),
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::Scratch;
    use super::*;
    use std::fs;
    use std::io::Read;
    use std::os::fd::AsFd;
    use std::os::unix::ffi::OsStrExt;
    use std::os::unix::fs::{OpenOptionsExt, PermissionsExt, symlink};
    use std::os::unix::net::UnixListener;
    use std::path::Path;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{Arc, mpsc};
    use std::time::{Duration, Instant};

    fn open_in(s: &Scratch, name: &[u8]) -> Result<File, OpenError> {
        open_regular_file(s.dir().as_fd(), OsStr::from_bytes(name))
    }

    fn content(mut file: File) -> String {
        let mut text = String::new();
        file.read_to_string(&mut text).unwrap();
        text
    }

    fn make_pipe(path: &Path) {
        let path = std::ffi::CString::new(path.as_os_str().as_bytes()).unwrap();
        // SAFETY: the path is NUL-terminated and lives through the call.
        assert_eq!(unsafe { libc::mkfifo(path.as_ptr(), 0o600) }, 0, "{}", io::Error::last_os_error());
    }

    #[test]
    fn opens_a_regular_file_for_reading() {
        let s = Scratch::new("open");
        s.write(b"a", "text");
        s.write(b"empty", "");
        let file = open_in(&s, b"a").unwrap();
        // Reading only, at the start, and not passed on to a program the app starts.
        // SAFETY: plain calls on an open descriptor.
        let (flags, own) = unsafe { (libc::fcntl(file.as_raw_fd(), libc::F_GETFL), libc::fcntl(file.as_raw_fd(), libc::F_GETFD)) };
        assert_eq!(flags & libc::O_ACCMODE, libc::O_RDONLY);
        assert_eq!(own & libc::FD_CLOEXEC, libc::FD_CLOEXEC);
        assert_eq!(content(file), "text");
        assert_eq!(content(open_in(&s, b"empty").unwrap()), "");
    }

    /// Linux only: the Mac's file systems refuse a name that is not UTF-8.
    #[cfg(target_os = "linux")]
    #[test]
    fn opens_a_name_that_is_not_text() {
        let s = Scratch::new("open-bytes");
        s.write(b"caf\xe9 \xff", "bytes");
        assert_eq!(content(open_in(&s, b"caf\xe9 \xff").unwrap()), "bytes");
        assert!(matches!(open_in(&s, b"caf\xe9"), Err(OpenError::Missing)));
    }

    #[test]
    fn a_number_with_the_high_bit_set_is_negative_as_node_gives_it() {
        assert_eq!(node_number(0), 0);
        assert_eq!(node_number(i64::MAX as u64), i128::from(i64::MAX));
        assert_eq!(node_number(1 << 63), i128::from(i64::MIN));
        assert_eq!(node_number(0x8000_0000_0000_0005), -0x7fff_ffff_ffff_fffb);
        assert_eq!(node_number(u64::MAX), -1);
    }

    #[test]
    fn what_is_not_a_regular_file_is_refused() {
        let s = Scratch::new("open-kinds");
        s.write(b"file", "text");
        symlink("file", s.path(b"link")).unwrap();
        symlink("nowhere", s.path(b"broken")).unwrap();
        fs::create_dir(s.path(b"folder")).unwrap();
        make_pipe(&s.path(b"pipe"));
        let _listener = UnixListener::bind(s.path(b"socket")).unwrap();
        for name in ["link", "broken", "folder", "pipe", "socket"] {
            let result = open_in(&s, name.as_bytes());
            assert!(matches!(result, Err(OpenError::NotRegular)), "{name}: {result:?}");
        }
        let devices = File::open("/dev").unwrap();
        assert!(matches!(open_regular_file(devices.as_fd(), OsStr::new("null")), Err(OpenError::NotRegular)));
    }

    /// A program that waits to write to a pipe goes on when the pipe is opened for reading: it
    /// still waits after the refusals, so the pipe was not opened.
    #[test]
    fn a_pipe_is_not_opened() {
        let s = Scratch::new("open-pipe");
        let path = s.path(b"pipe");
        make_pipe(&path);
        let is_opened = AtomicBool::new(false);
        std::thread::scope(|scope| {
            scope.spawn(|| {
                let _writer = fs::OpenOptions::new().write(true).open(&path);
                is_opened.store(true, Ordering::Release);
            });
            let end = Instant::now() + Duration::from_millis(200);
            let mut are_refused = true;
            while Instant::now() < end {
                are_refused &= matches!(open_in(&s, b"pipe"), Err(OpenError::NotRegular));
                std::thread::sleep(Duration::from_millis(1));
            }
            let was_opened = is_opened.load(Ordering::Acquire);
            // Lets the writer go, whatever was found; again if it had not come to its open yet.
            while !is_opened.load(Ordering::Acquire) {
                let _reader = fs::OpenOptions::new().read(true).custom_flags(libc::O_NONBLOCK).open(&path).unwrap();
                std::thread::sleep(Duration::from_millis(1));
            }
            assert!(are_refused && !was_opened, "refused: {are_refused}, opened: {was_opened}");
        });
    }

    #[test]
    fn missing_refused_and_denied() {
        let s = Scratch::new("open-errors");
        assert!(matches!(open_in(&s, b"a"), Err(OpenError::Missing)));
        fs::create_dir(s.path(b"sub")).unwrap();
        fs::write(s.path(b"sub").join("a"), "a").unwrap();
        for name in [b"".as_slice(), b".", b"..", b"sub/a", b"/etc/passwd", b"sub/", b"sub\0"] {
            assert!(matches!(open_in(&s, name), Err(OpenError::InvalidName)), "{:?}", OsStr::from_bytes(name));
        }
        s.write(b"file", "text");
        let file = File::open(s.path(b"file")).unwrap();
        match open_regular_file(file.as_fd(), OsStr::new("a")) {
            Err(OpenError::Other(e)) => assert_eq!(e.raw_os_error(), Some(libc::ENOTDIR)),
            other => panic!("{other:?}"),
        }
        fs::set_permissions(s.path(b"file"), fs::Permissions::from_mode(0o000)).unwrap();
        // SAFETY: a plain call. The superuser may read any file.
        if unsafe { libc::geteuid() } != 0 {
            match open_in(&s, b"file") {
                Err(OpenError::Other(e)) => assert_eq!(e.raw_os_error(), Some(libc::EACCES)),
                other => panic!("{other:?}"),
            }
        }
    }

    /// Between reading the type and opening the file, something else takes the entry's name: the
    /// file whose type was read is the one opened.
    #[cfg(target_os = "linux")]
    #[test]
    fn what_takes_the_name_in_between_is_not_opened() {
        for other in ["link", "pipe", "folder", "file", "nothing"] {
            let s = Scratch::new("open-between");
            s.write(b"entry", "right");
            s.write(b"secret", "wrong");
            let result = open(s.dir().as_fd(), c"entry", || {
                fs::remove_file(s.path(b"entry")).unwrap();
                match other {
                    "link" => symlink("secret", s.path(b"entry")).unwrap(),
                    "pipe" => make_pipe(&s.path(b"entry")),
                    "folder" => fs::create_dir(s.path(b"entry")).unwrap(),
                    "file" => s.write(b"entry", "wrong"),
                    _ => {}
                }
            });
            assert_eq!(content(result.unwrap()), "right", "{other}");
        }
    }

    /// The entry changes all the while: each open gives the right file or a refusal, and ends.
    #[test]
    fn an_entry_that_keeps_changing() {
        const OPENS: usize = 4000;
        let s = Arc::new(Scratch::new("open-race"));
        s.write(b"file", "right");
        s.write(b"secret", "wrong");
        symlink("secret", s.path(b"link")).unwrap();
        fs::create_dir(s.path(b"folder")).unwrap();
        make_pipe(&s.path(b"pipe"));
        let (tell, told) = mpsc::channel();
        let theirs = s.clone();
        std::thread::spawn(move || {
            let dir = theirs.dir();
            let (mut opened, mut refused, mut missing, mut wrong) = (0, 0, 0, None);
            // On until both were seen, on a slow machine too: the other side has the time limit.
            while opened + refused + missing < OPENS || opened == 0 || refused == 0 {
                match open_regular_file(dir.as_fd(), OsStr::new("entry")) {
                    Ok(file) => {
                        opened += 1;
                        let text = content(file);
                        if text != "right" {
                            wrong = Some(text);
                        }
                    }
                    Err(OpenError::NotRegular) => refused += 1,
                    Err(OpenError::Missing) => missing += 1,
                    Err(e) => wrong = Some(e.to_string()),
                }
                if wrong.is_some() {
                    break;
                }
                std::thread::yield_now();
            }
            let _ = tell.send((opened, refused, missing, wrong));
        });
        let end = Instant::now() + Duration::from_secs(60);
        let (opened, refused, missing, wrong) = loop {
            for item in [b"file".as_slice(), b"link", b"file", b"pipe", b"file", b"folder"] {
                fs::rename(s.path(item), s.path(b"entry")).unwrap();
                std::thread::yield_now();
                fs::rename(s.path(b"entry"), s.path(item)).unwrap();
            }
            if let Ok(seen) = told.try_recv() {
                break seen;
            }
            assert!(Instant::now() < end, "an open that does not end");
        };
        assert_eq!(wrong, None);
        println!("opened {opened}, refused {refused}, missing {missing}");
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn without_proc_there_is_no_weaker_open() {
        let s = Scratch::new("open-proc");
        s.write(b"a", "a");
        match open_pinned("/no-proc-here", &File::open(s.path(b"a")).unwrap()) {
            Err(OpenError::Other(e)) => assert_eq!(e.raw_os_error(), Some(libc::ENOSYS)),
            other => panic!("{other:?}"),
        }
    }

    /// No check can mount a file system that is another program. What the system would answer there
    /// is made with a folder in the place of `/proc/self/fd`, whose link leads nowhere.
    #[cfg(target_os = "linux")]
    #[test]
    fn a_file_withdrawn_before_the_open_is_missing() {
        let s = Scratch::new("open-withdrawn");
        s.write(b"a", "a");
        let pin = File::open(s.path(b"a")).unwrap();
        fs::create_dir(s.path(b"fd")).unwrap();
        let descriptors = s.path(b"fd");
        symlink("withdrawn", descriptors.join(pin.as_raw_fd().to_string())).unwrap();
        let result = open_pinned(descriptors.to_str().unwrap(), &pin);
        assert!(matches!(result, Err(OpenError::Missing)), "{result:?}");
    }

    #[test]
    fn open_errors_name_no_path() {
        for e in [
            OpenError::NotRegular,
            OpenError::Missing,
            OpenError::InvalidName,
            OpenError::Other(io::Error::from_raw_os_error(libc::EACCES)),
        ] {
            assert!(!e.to_string().contains('/'), "{e}");
        }
    }
}
