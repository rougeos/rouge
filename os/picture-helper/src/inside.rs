//! What every decoder does the same way: read what it is asked, confine itself, find the file and
//! the room for the pixels, and answer.
//!
//! The file is standard input. The pixels go into a memory file the helper made (3), and the
//! record to a pipe (4). Standard error is for one line that says what went wrong.

use std::io::Write;
use std::os::fd::{AsRawFd, FromRawFd};

use crate::answer::{Record, Status};
use crate::confine::{self, Allow};
use crate::kind::Kind;
use crate::size::{plan, Ask, Plan, MAX_PIXELS};

pub const PIXELS: i32 = 3;
pub const RECORD: i32 = 4;

/// No picture made of pixels has more of them.
const MAX_SOURCE_PIXELS: u64 = 200_000_000;
/// What Landlock's rules let a decoder read in a Flatpak, beside its own folder: the runtime.
const RUNTIME: [&str; 2] = ["/usr", "/etc/ld.so.cache"];
/// And for a picture that can hold text, the system's fonts, which Flatpak puts under `/run/host`.
const FONTS: [&str; 4] = ["/etc/fonts", "/run/host/fonts", "/run/host/fonts-cache", "/run/host/font-dirs.xml"];

pub struct Job {
    pub ask: Ask,
    pub page: u32,
    pub max_source: u32,
    pub kind: Kind,
    /// Without a sandbox around it (`--in-flatpak`), so with Landlock's rules.
    pub landlock: bool,
    /// The folder of the decoders.
    pub folder: String,
}

/// The arguments the helper gives a decoder; `Job::begin` reads them back.
pub fn arguments(ask: Ask, page: u32, max_source: u32, kind: Kind, landlock: bool) -> [String; 7] {
    let (word, w, h) = match ask {
        Ask::Fit(w, h) => ("fit", w, h),
        Ask::Fill(w, h) => ("fill", w, h),
        Ask::Facts => ("facts", 0, 0),
        Ask::Sizes => ("sizes", 0, 0),
    };
    [word.into(), w.to_string(), h.to_string(), page.to_string(), max_source.to_string(), kind.name().into(), landlock.to_string()]
}

impl Job {
    fn read(args: &[String]) -> Option<Job> {
        let [program, word, w, h, page, max_source, kind, landlock] = args else { return None };
        let (w, h) = (w.parse().ok()?, h.parse().ok()?);
        let ask = match word.as_str() {
            "fit" => Ask::Fit(w, h),
            "fill" => Ask::Fill(w, h),
            "facts" => Ask::Facts,
            "sizes" => Ask::Sizes,
            _ => return None,
        };
        Some(Job {
            ask,
            page: page.parse().ok()?,
            max_source: max_source.parse().ok()?,
            kind: Kind::from_name(kind)?,
            landlock: landlock.parse().ok()?,
            folder: program.rsplit_once('/')?.0.into(),
        })
    }

    /// Reads the request and puts the walls up. A decoder's first act.
    pub fn begin(allow: Allow) -> Job {
        let args: Vec<String> = std::env::args().collect();
        let Some(job) = Job::read(&args) else {
            eprintln!("this program is started by picture-helper only");
            std::process::exit(2);
        };
        let walls = || {
            for fd in [PIXELS, RECORD] {
                // Not for a program this one starts.
                unsafe { libc::fcntl(fd, libc::F_SETFD, libc::FD_CLOEXEC) };
            }
            confine::limit()?;
            if job.landlock {
                let fonts = if job.kind.is_vector() { &FONTS[..] } else { &[] };
                let readable = [&RUNTIME[..], fonts, &[&job.folder]].concat();
                confine::landlock(&readable, allow == Allow::Processes)?;
            }
            confine::filter(allow)
        };
        if let Err(e) = walls() {
            // With nothing on the pipe: the helper takes that as "not confined".
            eprintln!("the decoder's own walls: {e}");
            std::process::exit(1);
        }
        send(&[Record::CONFINED]);
        job
    }

    /// The plan for a picture whose size is now known, or the end when it has no such page, is too
    /// large or only its facts are wanted. `w` and `h` are upright.
    pub fn plan(&self, w: f64, h: f64, pages: u32) -> Plan {
        if self.page > pages {
            eprintln!("page {} of {pages}", self.page);
            end(Record { pages, ..Record::error(Status::NoSuchPage) });
        }
        if !(w >= 1.0 && h >= 1.0 && w <= 1e9 && h <= 1e9) {
            fail(Status::Damaged, &format!("its size is {w} by {h}"));
        }
        let long = self.kind != Kind::Pdf && w.max(h) > self.max_source as f64;
        if long || !self.kind.is_vector() && w * h > MAX_SOURCE_PIXELS as f64 {
            fail(Status::TooLarge, &format!("it is {w} by {h} pixels"));
        }
        let facts = Record { status: Status::Ok, width: 0, height: 0, pages, original: (w, h) };
        plan(self.ask, w, h, self.kind.is_vector()).unwrap_or_else(|| end(facts))
    }
}

/// The picture is in place.
pub fn done(plan: Plan, original: (f64, f64), pages: u32) -> ! {
    end(Record { status: Status::Ok, width: plan.out.0, height: plan.out.1, pages, original })
}

pub fn fail(status: Status, why: &str) -> ! {
    eprintln!("{why}");
    end(Record::error(status))
}

/// The record is written and the program ends, with nothing left to run in it.
pub fn end(record: Record) -> ! {
    send(&record.to_bytes());
    unsafe { libc::_exit(0) }
}

fn send(bytes: &[u8]) {
    let mut pipe = std::mem::ManuallyDrop::new(unsafe { std::fs::File::from_raw_fd(RECORD) });
    if pipe.write_all(bytes).is_err() {
        unsafe { libc::_exit(1) }
    }
}

fn map(fd: i32, length: usize, protection: i32, flags: i32) -> *mut u8 {
    let at = unsafe { libc::mmap(std::ptr::null_mut(), length, protection, flags, fd, 0) };
    if at == libc::MAP_FAILED {
        fail(Status::TooLarge, &format!("no room to map {length} bytes: {}", std::io::Error::last_os_error()));
    }
    at.cast()
}

/// The file. It may change while it is read, if someone else writes to it: a decoder reads it as
/// it would read any hostile file, and one that is cut short ends the decoder.
pub fn file() -> &'static [u8] {
    let mut about: libc::stat = unsafe { std::mem::zeroed() };
    let known = unsafe { libc::fstat(std::io::stdin().as_raw_fd(), &mut about) } == 0;
    if !known || about.st_size <= 0 {
        fail(Status::Damaged, "the file is empty");
    }
    let length = about.st_size as usize;
    unsafe { std::slice::from_raw_parts(map(0, length, libc::PROT_READ, libc::MAP_PRIVATE | libc::MAP_POPULATE), length) }
}

/// The room for the answer's pixels, which the helper reads when this process is gone.
pub fn pixels((w, h): (u32, u32)) -> &'static mut [u8] {
    assert!(w as u64 * h as u64 <= MAX_PIXELS);
    let length = w as usize * h as usize * 4;
    let at = map(PIXELS, length, libc::PROT_READ | libc::PROT_WRITE, libc::MAP_SHARED);
    unsafe { std::slice::from_raw_parts_mut(at, length) }
}

/// Room for a picture while it is decoded.
pub fn room(bytes: usize) -> Vec<u8> {
    let mut room = Vec::new();
    if room.try_reserve_exact(bytes).is_err() {
        fail(Status::TooLarge, &format!("no memory for {bytes} bytes"));
    }
    room.resize(bytes, 0);
    room
}
