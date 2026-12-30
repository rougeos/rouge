//! Bookkeeping room kept on the images' partition (task T2629, spec 26
//! section 10).
//!
//! A write into room that is set aside in an image but was never written
//! still needs bookkeeping on the partition (the extent is split). On a disk
//! filled to its last byte, which only the system's own programs can do,
//! there is none: the write fails and the folder's file system turns
//! read-only. So the service keeps some: a directory of small files with
//! large attributes on that partition. Once the partition can take no new
//! file (`space::books_full`) it deletes them, and it makes them again when
//! the room is back. Nothing else is recorded: what is there is read from the
//! directory, so a cut in the middle of either is finished by a later look.
//!
//! The files are root's, in the images' directory: a factory reset takes them
//! with it, they hold nothing of anyone, and `statfs` counts their room as
//! used, so that it is the system's in every figure.

use crate::space::{self, Books};
use std::fs::File;
use std::io;
use std::os::fd::AsRawFd;
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// The directory, in the images' directory.
const DIR: &str = ".bookkeeping-room";
/// What one file of `ATTRIBUTES` takes of the bookkeeping: a 16 KiB node
/// (measured: 16,384 files took 260 MiB).
const FILE: u64 = 16 << 10;
const ATTRIBUTES: [&std::ffi::CStr; 4] = [c"user.room0", c"user.room1", c"user.room2", c"user.room3"];
const VALUE: [u8; 3800] = [b'x'; 3800];
/// The most that is kept, counted once (it is on the disk twice). On a
/// 600 GB disk a tenth of it was taken by 100,000 writes, each into its own
/// piece of never-written room.
const MOST: u64 = 256 << 20;
/// A share of the disk smaller than this is not kept.
const LEAST: u64 = 4 << 20;
/// The files made between two looks, so that the looks go on.
const BATCH: u64 = 256;
/// Between looks near the end of the disk; otherwise the space manager's tick.
const SOON: Duration = Duration::from_secs(1);
/// Near the end: less room than this left, with nothing unallocated. The
/// fastest filler of the trial took 85 MiB of bookkeeping a second, so this
/// is more than it takes in one tick of 5 s.
const NEAR: u64 = 2 * MOST;
/// Between two batches.
const NEXT: Duration = Duration::from_millis(100);
/// Nothing is made this long after the service's start.
pub(crate) const HOLD: Duration = Duration::from_secs(60);

/// What is kept on a partition of `size` bytes: 1/256 of it, `MOST` at
/// most; 0 on one too small.
pub fn want(size: u64) -> u64 {
    let want = (size / 256).min(MOST) / FILE * FILE;
    if want < LEAST { 0 } else { want }
}

/// The bookkeeping the partition could still take, beyond btrfs's own
/// reserve: in its chunks, and in chunks not yet made, every copy counted.
fn room(b: &Books) -> u64 {
    let still = b.unallocated.saturating_sub(1 << 20) / b.copies;
    b.total.saturating_sub(b.used).saturating_add(still).saturating_sub(b.reserve)
}

#[derive(Debug, PartialEq)]
enum Step {
    Wait,
    Make,
    LetGo,
}

/// What a look does. `there`: the directory exists; `missing`: the bytes of
/// it not made yet, of `want`. It is made only where as much again as all of
/// it stays free, so that letting go does not start the making at once.
fn step(b: &Books, there: bool, missing: u64, want: u64) -> Step {
    if space::books_full(b) {
        return if there { Step::LetGo } else { Step::Wait };
    }
    if missing > 0 && room(b) >= missing.saturating_add(want) { Step::Make } else { Step::Wait }
}

/// How long to the next look: a second while no chunk can be made and
/// little room is left, else the space manager's tick. A disk whose room is
/// given out to folders has nothing unallocated for months.
fn pause(b: &Books, tick: Duration) -> Duration {
    if b.unallocated < space::STEP && room(b) < NEAR { SOON.min(tick) } else { tick }
}

pub struct Spare {
    images: PathBuf,
    /// Nothing is made this long from `started`.
    hold: Duration,
    started: Instant,
    /// Which files are there; none until the directory's names are read.
    there: Option<Vec<bool>>,
    /// The files below this number are there.
    next: u64,
    said_small: bool,
}

impl Spare {
    pub fn new(images: &Path, hold: Duration) -> Spare {
        Spare { images: images.to_path_buf(), hold, started: Instant::now(), there: None, next: 0, said_small: false }
    }

    /// One look, and one batch of work at most; the time to the next.
    /// `busy`: a request waits, so nothing is made now.
    pub fn look(&mut self, busy: bool) -> Duration {
        let tick = space::settings().tick;
        let Ok(dir) = File::open(&self.images) else { return tick };
        // Not btrfs, or mixed chunks: nothing to keep.
        let (Some(b), Ok((size, _))) = (space::books(&dir), space::dev_info(&dir)) else { return tick };
        let want = want(size);
        if want == 0 && !std::mem::replace(&mut self.said_small, true) {
            rouge_peer::log!("space: the disk is too small to keep bookkeeping room on it");
        }
        let files = want / FILE;
        let at = self.images.join(DIR);
        if !at.exists() {
            (self.there, self.next) = (None, 0);
        }
        // Not asked while nothing may be made: letting go needs no count.
        let missing = if may_make(self.started.elapsed(), self.hold, busy) {
            let there = self.there.get_or_insert_with(|| present(&at, files));
            there.resize(files as usize, false);
            there.iter().filter(|t| !**t).count() as u64 * FILE
        } else {
            0
        };
        match step(&b, at.exists(), missing, want) {
            Step::Wait => {}
            Step::LetGo => {
                (self.there, self.next) = (None, 0);
                match std::fs::remove_dir_all(&at).map_err(|e| e.to_string()).and_then(|()| space::commit(&dir)) {
                    Ok(()) => rouge_peer::log!("space: the disk's bookkeeping is full: the room kept for it is let go"),
                    Err(e) => rouge_peer::log!("space: the bookkeeping room could not all be let go: {e}"),
                }
                return SOON.min(tick);
            }
            Step::Make => match self.make(&at) {
                Ok(()) if self.next < files => return NEXT,
                Ok(()) => rouge_peer::log!("space: {} MiB of bookkeeping room are kept", want >> 20),
                Err(e) => rouge_peer::log!("space: making the bookkeeping room: {e}"),
            },
        }
        pause(&b, tick)
    }

    fn make(&mut self, at: &Path) -> io::Result<()> {
        std::fs::DirBuilder::new().recursive(true).mode(0o700).create(at)?;
        let Some(there) = self.there.as_mut() else { return Ok(()) };
        let mut made = 0;
        while let Some(t) = there.get_mut(self.next as usize).filter(|_| made < BATCH) {
            if !*t {
                let f = std::fs::OpenOptions::new().write(true).create(true).truncate(true).mode(0o600).open(at.join(self.next.to_string()))?;
                for name in ATTRIBUTES {
                    // SAFETY: a valid name, and as many bytes as are said.
                    if unsafe { libc::fsetxattr(f.as_raw_fd(), name.as_ptr(), VALUE.as_ptr().cast(), VALUE.len(), 0) } != 0 {
                        return Err(io::Error::last_os_error());
                    }
                }
                *t = true;
                made += 1;
            }
            self.next += 1;
        }
        Ok(())
    }
}

/// Which of the first `files` are there, by the directory's names. They are
/// made in order, so only the highest can be unfinished, and that one alone
/// is opened: each file is a node of its own, and opening all of them read
/// 260 MiB. (A cut while the holes of a cut letting go are filled can leave
/// one lower file short, which keeps that much less.)
fn present(at: &Path, files: u64) -> Vec<bool> {
    let mut there = vec![false; files as usize];
    let mut highest = None;
    for e in std::fs::read_dir(at).into_iter().flatten().flatten() {
        let Some(n) = e.file_name().to_str().and_then(|n| n.parse::<u64>().ok()) else { continue };
        highest = highest.max(Some(n));
        if let Some(t) = there.get_mut(n as usize) {
            *t = true;
        }
    }
    let unfinished = highest.filter(|n| !complete(&at.join(n.to_string())));
    if let Some(t) = unfinished.and_then(|n| there.get_mut(n as usize)) {
        *t = false;
    }
    there
}

/// Whether files may be made now: not while a request waits, and not until
/// the service has run for `hold`, so that it is in nobody's way at a start
/// or a first sign-in.
fn may_make(age: Duration, hold: Duration, busy: bool) -> bool {
    !busy && age >= hold
}

/// Whether the file at `path` has its last attribute.
fn complete(path: &Path) -> bool {
    let Ok(f) = File::open(path) else { return false };
    // SAFETY: a valid name; with no room given, only the size is asked.
    unsafe { libc::fgetxattr(f.as_raw_fd(), ATTRIBUTES[3].as_ptr(), std::ptr::null_mut(), 0) >= 0 }
}

/// The service's looks, on a thread of their own: the space manager's pass
/// may wait for a folder for many seconds.
pub fn start() {
    let made = std::thread::Builder::new().name("spare".into()).spawn(|| {
        let mut spare = Spare::new(Path::new(crate::folder::IMAGES), HOLD);
        loop {
            std::thread::sleep(spare.look(space::somebody_waits()));
        }
    });
    if let Err(e) = made {
        rouge_peer::log!("space: no thread for the bookkeeping room: {e}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const M: u64 = 1 << 20;
    const G: u64 = 1 << 30;

    fn books(unallocated: u64, total: u64, used: u64) -> Books {
        Books { unallocated, total, used, reserve: 228 * M, copies: 2 }
    }

    #[test]
    fn the_size_goes_by_the_disk() {
        assert_eq!(want(600 * G), 256 * M);
        assert_eq!(want(16 * G), 64 * M);
        assert_eq!(want(G), 4 * M);
        assert_eq!(want(G - 16 * 1024 * 256), 0);
        assert_eq!(want(256 * M), 0);
    }

    #[test]
    fn let_go_only_when_no_new_file_could_be_made_and_made_only_with_room_to_spare() {
        let full = books(M, 1024 * M, 793 * M);
        assert_eq!(step(&full, true, 0, 256 * M), Step::LetGo);
        assert_eq!(step(&full, false, 256 * M, 256 * M), Step::Wait);
        // Just let go: room for it, not for it twice.
        let after = books(M, 1024 * M, 540 * M);
        assert_eq!(step(&after, false, 256 * M, 256 * M), Step::Wait);
        assert_eq!(step(&books(2 * G, 1024 * M, 540 * M), false, 256 * M, 256 * M), Step::Make);
        // In chunks already made, with nothing unallocated.
        assert_eq!(step(&books(M, 1024 * M, 200 * M), true, 16 * M, 256 * M), Step::Make);
        // Nothing missing.
        assert_eq!(step(&books(2 * G, 1024 * M, 540 * M), true, 0, 256 * M), Step::Wait);
    }

    #[test]
    fn looked_at_every_second_only_near_the_end() {
        let tick = Duration::from_secs(5);
        let soon = Duration::from_secs(1);
        // Nothing unallocated, little room left.
        assert_eq!(pause(&books(M, 1024 * M, 700 * M), tick), soon);
        // Nothing unallocated, as a disk given out to folders is for months:
        // its chunks have room.
        assert_eq!(pause(&books(M, 19 * G, G), tick), tick);
        // Chunks can still be made.
        assert_eq!(pause(&books(2 * G, 1024 * M, 700 * M), tick), tick);
    }

    // The files are made in order: the names are read once and only the
    // highest is opened. (Empty files stand for complete ones here, so one
    // that was opened would be taken as unfinished.)
    #[test]
    fn at_a_start_only_the_highest_file_is_checked() {
        let dir = crate::store::temp_dir("spare-names");
        for n in [0, 1, 3, 4] {
            std::fs::write(dir.join(n.to_string()), b"").unwrap();
        }
        assert_eq!(present(&dir, 6), [true, true, false, true, false, false]);
        // More files than are wanted: the highest is not one of ours to make.
        assert_eq!(present(&dir, 2), [true, true]);
        assert_eq!(present(&dir.join("none"), 2), [false, false]);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn nothing_is_made_in_the_first_minute() {
        assert!(!may_make(Duration::ZERO, HOLD, false));
        assert!(!may_make(Duration::from_secs(59), HOLD, false));
        assert!(may_make(HOLD, HOLD, false));
        assert!(!may_make(HOLD, HOLD, true));
    }
}
