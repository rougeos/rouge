//! picture-helper: the pixels of a picture, or of one page of a PDF, that nobody vouches for. Its
//! caller starts it with the open file as standard input and reads the answer from its output
//! (os/docs/picture-helper.md).
//!
//! This program looks at the file's first bytes, starts one of its decoders in a sandbox made for
//! this one file, checks what comes back, and passes the pixels on. It holds no privilege.

use std::fs::File;
use std::io::{Error, ErrorKind};
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use std::os::unix::fs::{FileExt, OpenOptionsExt};
use std::time::{Duration, Instant};

use picture_helper::answer::{are_sizes, error_line, picture_line, sizes_line, Record, Status, MAX_SIZES};
use picture_helper::inside::arguments;
use picture_helper::kind::{Kind, HEAD};
use picture_helper::request::{Request, MAX_SECONDS};
use picture_helper::sandbox::{check_flatpak, may_have_a_name, Refusal, Sandbox};
use picture_helper::size::{Ask, MAX_PIXELS};

const OUTPUT: i32 = 1;
/// A decoder has the file in its memory, so a file takes at most half of what it may use.
const MAX_FILE: u64 = 512 << 20;
/// The priority of `--background`.
const BACKGROUND: i32 = 10;
/// How long after its time this program may still be passing pixels on.
const AFTER: Duration = Duration::from_millis(250);

fn main() {
    let start = Instant::now();
    let mut pages = 0;
    let (line, pixels, length) = prepare().and_then(|()| answer(start, &mut pages)).unwrap_or_else(|(status, why)| {
        let line = error_line(status, pages, &why);
        let _ = write(line.as_ptr(), line.len());
        std::process::exit(1);
    });
    if write(line.as_ptr(), line.len()).and_then(|()| write(pixels, length)).is_err() {
        std::process::exit(1);
    }
}

/// A caller can pass on more than it means to: signals it ignores, files it has open.
fn prepare() -> Result<(), Refusal> {
    unsafe {
        for signal in [libc::SIGPIPE, libc::SIGALRM, libc::SIGTERM, libc::SIGINT, libc::SIGHUP, libc::SIGCHLD] {
            libc::signal(signal, libc::SIG_DFL);
        }
        let mut none: libc::sigset_t = std::mem::zeroed();
        libc::sigemptyset(&mut none);
        libc::sigprocmask(libc::SIG_SETMASK, &none, std::ptr::null_mut());
        // The decoders' own numbers, 3 and 4, and the one bwrap mounts from, 5, taken so that nothing else gets them.
        let closed = libc::close_range(3, u32::MAX, 0) == 0;
        let taken = [3, 4, 5].map(|fd| libc::open(c"/dev/null".as_ptr(), libc::O_RDWR | libc::O_CLOEXEC) == fd);
        if !closed || taken != [true; 3] {
            return Err((Status::CannotConfine, format!("the open files: {}", Error::last_os_error())));
        }
        // More of the pixels at a time, if the output is a pipe.
        libc::fcntl(OUTPUT, libc::F_SETPIPE_SZ, 1 << 20);
    }
    Ok(())
}

/// The line, and where the pixels after it are.
fn answer(start: Instant, pages: &mut u32) -> Result<(String, *const u8, usize), Refusal> {
    end_at(start + Duration::from_secs(MAX_SECONDS as u64) + AFTER);
    let bad = |why: String| (Status::BadRequest, why);
    let args: Result<Vec<String>, _> = std::env::args_os().skip(1).map(|a| a.into_string()).collect();
    let request = Request::parse(&args.map_err(|a| bad(format!("{a:?} is not text")))?).map_err(bad)?;
    let limit = Duration::from_secs(request.seconds as u64);
    end_at(start + limit + AFTER);

    let (file, kind, named) = open(&request)?;
    if request.ask == Ask::Sizes && kind != Kind::Pdf {
        return Err((Status::Unsupported, format!("--sizes is for a PDF, not {}", kind.name())));
    }
    // Only Poppler reads less of a file that it can open by a name.
    let named = named && kind == Kind::Pdf;
    let cannot = |why: String| (Status::CannotConfine, why);
    if request.in_flatpak {
        check_flatpak().map_err(cannot)?;
        if kind == Kind::Pdf {
            return Err((Status::Unsupported, "a PDF in a Flatpak".into()));
        }
    }
    if request.background {
        unsafe {
            let now = libc::getpriority(libc::PRIO_PROCESS, 0);
            libc::setpriority(libc::PRIO_PROCESS, 0, now.max(BACKGROUND));
        }
    }
    // When memory runs out, what decodes goes first, before the app that asked.
    let _ = std::fs::write("/proc/self/oom_score_adj", "1000");

    let program = std::env::current_exe().map_err(|e| cannot(e.to_string()))?;
    let folder = program.with_file_name("picture-decoders").into_os_string().into_string();
    let folder = folder.map_err(|f| cannot(format!("{f:?} is not text")))?;
    let sandbox = Sandbox { folder, in_flatpak: request.in_flatpak, deadline: start + limit };
    let pixels = memory(request.ask).map_err(|e| (Status::TooLarge, format!("memory for the pixels: {e}")))?;
    let args = arguments(request.ask, request.page, request.max_source, kind, request.in_flatpak);
    let run = |decoder| sandbox.run(decoder, &args, &file, named, &pixels, OUTPUT);
    let mut record = run(match kind {
        Kind::Jpeg => "jpeg",
        Kind::Pdf => "page",
        _ => "library",
    })?;
    if record.status == Status::TryLibrary && kind == Kind::Jpeg {
        record = run("library")?;
    }
    *pages = record.pages;
    if request.ask == Ask::Sizes {
        return all_sizes(&record, &pixels);
    }
    // A picture has one page.
    let counted = kind == Kind::Pdf || *pages == 1;
    match record.status {
        Status::NoSuchPage if counted && *pages < request.page => return Err((Status::NoSuchPage, format!("page {} of {pages}", request.page))),
        Status::Ok if counted && makes_sense(&record, &request) => {}
        _ => return Err((Status::Failed, "the decoder's answer makes no sense".into())),
    }
    let length = record.width as usize * record.height as usize * 4;
    let at = map(&pixels, length).map_err(|e| (Status::Failed, format!("reading the pixels: {e}")))?;
    Ok((picture_line(kind, request.page, &record), at, length))
}

/// The line of `--sizes` and what follows it, from what the decoder wrote: a copy of it, checked,
/// which the decoder can no longer change.
fn all_sizes(record: &Record, room: &OwnedFd) -> Result<(String, *const u8, usize), Refusal> {
    let wrong = || (Status::Failed, "the decoder's answer makes no sense".to_string());
    let count = record.pages.min(MAX_SIZES);
    if record.status != Status::Ok || count == 0 || record.width != count || record.height != 0 {
        return Err(wrong());
    }
    let mut sizes = vec![0; count as usize * 8];
    let room = File::from(room.try_clone().map_err(|e| (Status::Failed, e.to_string()))?);
    room.read_exact_at(&mut sizes, 0).map_err(|_| wrong())?;
    if !are_sizes(&sizes) {
        return Err(wrong());
    }
    let sizes = sizes.leak();
    Ok((sizes_line(record.pages, count), sizes.as_ptr(), sizes.len()))
}

/// The decoder is not believed: the caller's buffer is as large as what was asked for.
fn makes_sense(r: &Record, request: &Request) -> bool {
    let size = match request.ask {
        Ask::Facts => r.width == 0 && r.height == 0,
        // Judged by `all_sizes`.
        Ask::Sizes => false,
        Ask::Fill(w, h) => (r.width, r.height) == (w, h),
        Ask::Fit(w, h) => {
            (1..=w).contains(&r.width) && (1..=h).contains(&r.height) && r.width as u64 * r.height as u64 <= MAX_PIXELS
        }
    };
    let side = |v: f64| (1.0..=1e9).contains(&v);
    size && side(r.original.0) && side(r.original.1) && request.page <= r.pages
}

/// Standard input, opened again for reading, so that neither the caller's place in it nor its
/// rights are shared with a decoder; what it is, and whether it can be given a name.
fn open(request: &Request) -> Result<(OwnedFd, Kind, bool), Refusal> {
    let bad = |why: &str| (Status::BadRequest, why.to_string());
    let (flags, seals) = unsafe { (libc::fcntl(0, libc::F_GETFL), libc::fcntl(0, libc::F_GET_SEALS)) };
    let mut about: libc::stat = unsafe { std::mem::zeroed() };
    if unsafe { libc::fstat(0, &mut about) } != 0 || about.st_mode & libc::S_IFMT != libc::S_IFREG {
        return Err(bad("standard input is not a file"));
    }
    let sealed = libc::F_SEAL_WRITE | libc::F_SEAL_GROW | libc::F_SEAL_SHRINK;
    if flags & libc::O_ACCMODE != libc::O_RDONLY && (seals < 0 || seals & sealed != sealed) {
        return Err(bad("the file is open for writing"));
    }
    if about.st_size as u64 > MAX_FILE {
        return Err((Status::TooLarge, format!("a file of {} bytes", about.st_size)));
    }
    let file = File::options().read(true).custom_flags(libc::O_NOCTTY).open("/proc/self/fd/0");
    let file = file.map_err(|e| bad(&format!("opening the file again: {e}")))?;
    let mut head = vec![0; HEAD.min(about.st_size as usize)];
    let known = file.read_exact_at(&mut head, 0).ok().and_then(|()| Kind::of(&head));
    let taken = known.filter(|k| request.kinds.as_ref().is_none_or(|kinds| kinds.contains(k)));
    match (taken, known) {
        (Some(kind), _) => Ok((file.into(), kind, may_have_a_name(seals, about.st_nlink as u64))),
        (None, Some(kind)) => Err((Status::Unsupported, format!("{} is not among --kinds", kind.name()))),
        (None, None) => Err((Status::Unsupported, "not a kind this program knows".into())),
    }
}

/// A file in memory with room for the pixels, which nobody can make longer or shorter.
fn memory(ask: Ask) -> std::io::Result<OwnedFd> {
    let pixels = match ask {
        Ask::Fit(w, h) | Ask::Fill(w, h) => (w as u64 * h as u64).min(MAX_PIXELS),
        Ask::Facts => 0,
        // In pixels of 4 bytes, two for a page.
        Ask::Sizes => MAX_SIZES as u64 * 2,
    };
    let check = |result: i32| if result < 0 { Err(Error::last_os_error()) } else { Ok(result) };
    unsafe {
        let fd = check(libc::memfd_create(c"picture".as_ptr(), libc::MFD_CLOEXEC | libc::MFD_ALLOW_SEALING))?;
        let fd = OwnedFd::from_raw_fd(fd);
        check(libc::ftruncate(fd.as_raw_fd(), pixels as i64 * 4))?;
        check(libc::fcntl(fd.as_raw_fd(), libc::F_ADD_SEALS, libc::F_SEAL_GROW | libc::F_SEAL_SHRINK | libc::F_SEAL_SEAL))?;
        Ok(fd)
    }
}

fn map(fd: &OwnedFd, length: usize) -> std::io::Result<*const u8> {
    if length == 0 {
        return Ok(std::ptr::null());
    }
    let at = unsafe { libc::mmap(std::ptr::null_mut(), length, libc::PROT_READ, libc::MAP_SHARED, fd.as_raw_fd(), 0) };
    if at == libc::MAP_FAILED { Err(Error::last_os_error()) } else { Ok(at.cast()) }
}

/// Whatever this process is doing then, it ends: also when its caller stops reading.
fn end_at(when: Instant) {
    let left = when.saturating_duration_since(Instant::now()).max(Duration::from_millis(1));
    let left = libc::timeval { tv_sec: left.as_secs() as i64, tv_usec: left.subsec_micros() as i64 };
    let once = libc::itimerval { it_interval: libc::timeval { tv_sec: 0, tv_usec: 0 }, it_value: left };
    unsafe { libc::setitimer(libc::ITIMER_REAL, &once, std::ptr::null_mut()) };
}

/// To the caller, from an address: a decoder that has answered may still be ending, and what it can
/// write to is no slice of this program's. The caller's end of the output may be one that does not
/// wait.
fn write(from: *const u8, length: usize) -> std::io::Result<()> {
    let mut done = 0;
    while done < length {
        let n = unsafe { libc::write(OUTPUT, from.add(done).cast(), length - done) };
        let e = Error::last_os_error();
        match e.kind() {
            _ if n >= 0 => done += n as usize,
            ErrorKind::Interrupted => {}
            ErrorKind::WouldBlock => {
                let mut wait = libc::pollfd { fd: OUTPUT, events: libc::POLLOUT, revents: 0 };
                unsafe { libc::poll(&mut wait, 1, -1) };
            }
            _ => return Err(e),
        }
    }
    Ok(())
}
