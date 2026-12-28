//! A picture that the engine lends: what it says of itself, and what is checked before anything of
//! it is touched. The engine wrote both the numbers and the files, so neither is believed: the
//! numbers have limits and must agree with each other ([`Picture::check`]), and then with the files
//! that came ([`Picture::open`]).
//!
//! Whose a picture is: the engine's until it sends it, the framework's until it says
//! `picture-done`, then the engine's again. The engine may break that and write into a picture
//! while it is shown. Then a wrong picture is on the screen, and nothing else: nothing but colors is
//! ever read from it.

use kit_core::surface::{Layer, SurfaceSize};
use serde::{Deserialize, Serialize};

#[cfg(target_os = "macos")]
use super::Surface;
use super::{End, HANDLES};

/// How many pictures in a row need far less room before the rest of it is given back: a second of them, or
/// more.
#[cfg(target_os = "linux")]
const SMALLER: u32 = 120;
/// The longest side in pixels, and the most pixels: a screen of 7680x4320 and half as many again.
const SIDE: u32 = 16_384;
const PIXELS: u32 = 48 * 1024 * 1024;
/// A view that was never laid out: a page in the background loads all the same.
pub const UNSEEN: SurfaceSize = SurfaceSize { width: 800.0, height: 600.0, scale: 1.0 };
/// The longest row of a graphics card's in bytes: a picture's own, and room for how it lines rows up.
pub(super) const STRIDE: u32 = SIDE * 4 * 2;
/// `AR24` and `AB24`: four bytes a pixel, BGRA and RGBA in memory (DRM_FORMAT_ARGB8888, ABGR8888).
const FORMATS: [u32; 2] = [0x3432_5241, 0x3432_4241];
/// DRM_FORMAT_MOD_LINEAR: plain rows.
const PLAIN: u64 = 0;
/// DRM_FORMAT_MOD_INVALID: "ask the driver", which cannot be asked across processes.
const UNSAID: u64 = 0x00ff_ffff_ffff_ffff;

#[derive(Serialize, Deserialize, Clone, PartialEq)]
#[cfg_attr(test, derive(Debug))]
pub struct Picture {
    pub page: u32,
    pub layer: Layer,
    /// Rises with each picture of a page. `picture-done` names it.
    pub picture: u64,
    pub width: u32,
    pub height: u32,
    pub pixels: Pixels,
}

#[derive(Serialize, Deserialize, Clone, PartialEq)]
#[cfg_attr(test, derive(Debug))]
#[serde(tag = "in", rename_all = "kebab-case")]
pub enum Pixels {
    /// One block of memory, BGRA (no graphics card). Our own program writes it, one row after the other
    /// without a gap, and `stride` says no more than that.
    Memory { stride: u32 },
    /// The graphics card's own, a file for each plane (a dmabuf).
    Card { fourcc: u32, modifier: u64, planes: Vec<Plane> },
    /// A surface of the system's (macOS), BGRA. It knows its own rows.
    Surface,
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(test, derive(Debug))]
pub struct Plane {
    pub offset: u32,
    pub stride: u32,
}

/// The size that a page is drawn at, for whatever a layout gives: the app and the engine have this one rule, as a
/// picture larger than its view ends the engine. One without a side is as one that was never given. There is a
/// pixel to the point at least, but for a view that would then have more pixels than a picture may: it gets fewer.
pub fn within(size: SurfaceSize) -> SurfaceSize {
    let side = |v: f32| if v.is_finite() { v.clamp(0.0, 32_768.0) } else { 0.0 };
    let (width, height) = (side(size.width), side(size.height));
    if width == 0.0 || height == 0.0 {
        return UNSEEN;
    }
    let fits = |scale: f32| {
        // An engine rounds a side up.
        let (across, down) = ((width * scale).ceil(), (height * scale).ceil());
        across.max(down) <= SIDE as f32 && across as u64 * down as u64 <= PIXELS.into()
    };
    let mut scale = if size.scale.is_finite() { size.scale.clamp(1.0, 16.0) } else { 1.0 };
    if !fits(scale) {
        // For the same reason a little less than the most.
        let most = (SIDE as f32 / width.max(height)).min((PIXELS as f32 / (width * height)).sqrt()) * 0.999;
        scale = if fits(1.0) { most.max(1.0) } else { most };
    }
    SurfaceSize { width, height, scale }
}

impl Picture {
    /// How many files come with it.
    pub(super) fn handles(&self) -> usize {
        match &self.pixels {
            Pixels::Memory { .. } | Pixels::Surface => 1,
            Pixels::Card { planes, .. } => planes.len(),
        }
    }

    /// The numbers, by themselves.
    pub(super) fn check(&self) -> Result<(), End> {
        let side = |v: u32| (1..=SIDE).contains(&v);
        if !side(self.width) || !side(self.height) || self.width * self.height > PIXELS {
            return Err(End::Broken("a picture's size out of range"));
        }
        let good = match &self.pixels {
            Pixels::Memory { stride } => *stride == self.width * 4,
            Pixels::Card { fourcc, modifier, planes } => {
                let row = |stride: u32| (self.width * 4..=STRIDE).contains(&stride) && stride.is_multiple_of(4);
                let shape = match *modifier {
                    PLAIN => planes.len() == 1 && row(planes[0].stride),
                    UNSAID => false,
                    // How rows lie is the maker's own: the driver judges it at the import, which
                    // the renderer refuses for a file smaller than the driver asks for.
                    _ => (1..=HANDLES).contains(&planes.len()) && planes.iter().all(|p| (1..=STRIDE).contains(&p.stride)),
                };
                shape && FORMATS.contains(fourcc)
            }
            Pixels::Surface => true,
        };
        if good { Ok(()) } else { Err(End::Broken("a picture whose rows do not fit it")) }
    }

    /// The bytes that the picture's plain rows need, from the start of the file.
    #[cfg(target_os = "linux")]
    fn bytes(&self, offset: u32, stride: u32) -> u64 {
        u64::from(offset) + u64::from(stride) * u64::from(self.height)
    }
}

const OTHER_SYSTEM: End = End::Broken("a picture of another system");

/// Nothing is read here: a surface goes on as it is.
#[cfg(target_os = "macos")]
#[derive(Default)]
pub struct Room;

#[cfg(target_os = "macos")]
impl Picture {
    /// The surface that came, when it is what the picture says. `check` has passed, as for every message
    /// that was read.
    pub fn open(&self, files: Vec<Surface>, _: &mut Room) -> Result<Surface, End> {
        match (&self.pixels, <[Surface; 1]>::try_from(files)) {
            (Pixels::Surface, Ok([surface])) if surface.is(self.width, self.height) => Ok(surface),
            (Pixels::Surface, _) => Err(End::Broken("a picture that is not as it says")),
            _ => Err(OTHER_SYSTEM),
        }
    }
}

#[cfg(target_os = "linux")]
pub(super) use open::is_a_pictures;
#[cfg(target_os = "linux")]
pub use open::{Opened, Room};

#[cfg(target_os = "linux")]
mod open {
    use std::fs::File;
    use std::io::Read;
    use std::os::fd::{AsRawFd, OwnedFd};
    use std::os::unix::ffi::OsStrExt;
    use std::os::unix::fs::FileExt;

    use super::*;

    /// A picture whose files are what it said.
    pub enum Opened<'a> {
        /// Its rows, read out of the engine's memory: nothing changes them any more.
        Memory(&'a [u8]),
        Card(Vec<OwnedFd>),
    }

    /// The memory that pictures are read into, kept from one to the next.
    #[derive(Default)]
    pub struct Room {
        bytes: Vec<u8>,
        /// How many in a row needed less than a quarter of it.
        smaller: u32,
    }

    impl Room {
        /// It goes back to what is needed once that has been far less for a while: small pictures come between
        /// large ones too, as a page's list does.
        fn of(&mut self, length: usize) -> &mut [u8] {
            self.smaller = if length < self.bytes.capacity() / 4 { self.smaller + 1 } else { 0 };
            if self.smaller == SMALLER || length > self.bytes.capacity() {
                self.bytes = vec![0; length];
                self.smaller = 0;
            }
            self.bytes.resize(length, 0);
            &mut self.bytes
        }

        #[cfg(test)]
        pub(super) fn capacity(&self) -> usize {
            self.bytes.capacity()
        }
    }

    impl Picture {
        /// Holds the files against what the picture says, before one of them is read or imported. The line
        /// has let both pass: the numbers ([`Picture::check`]), and files that are memory or a graphics
        /// card's ([`is_a_pictures`]). Memory is read into `room`.
        ///
        /// Read, and never mapped: a file that the engine cuts short then gives too few bytes, where a
        /// mapping would end the app with a signal.
        pub fn open<'a>(&self, files: Vec<OwnedFd>, room: &'a mut Room) -> Result<Opened<'a>, End> {
            if files.len() != self.handles() {
                return Err(End::Broken("a picture without its files"));
            }
            match &self.pixels {
                Pixels::Memory { stride } => {
                    if !files.iter().all(is_memory) {
                        return Err(End::Broken("a picture that is not in memory"));
                    }
                    let room = room.of(self.bytes(0, *stride) as usize);
                    let read = files.into_iter().try_for_each(|f| File::from(f).read_exact_at(room, 0));
                    read.map_err(|_| End::Broken("a picture larger than its file"))?;
                    Ok(Opened::Memory(room))
                }
                Pixels::Card { modifier, planes, .. } => {
                    for (file, plane) in files.iter().zip(planes) {
                        if is_memory(file) {
                            return Err(End::Broken("a picture that is no graphics card's"));
                        }
                        let needs = if *modifier == PLAIN { self.bytes(plane.offset, plane.stride) } else { u64::from(plane.offset) + 1 };
                        if length(file) < needs {
                            return Err(End::Broken("a picture larger than its file"));
                        }
                    }
                    Ok(Opened::Card(files))
                }
                Pixels::Surface => Err(OTHER_SYSTEM),
            }
        }
    }

    /// Whether it is memory. Only that has seals (a memfd, or a file in /dev/shm), and the kernel says so
    /// without a call to whatever stands behind another file: reading one of those could wait forever.
    fn is_memory(file: &OwnedFd) -> bool {
        // SAFETY: a question about an open descriptor.
        unsafe { libc::fcntl(file.as_raw_fd(), libc::F_GET_SEALS) >= 0 }
    }

    /// Whether it is a graphics driver's buffer. The kernel says so of the descriptor, in the one line that
    /// only such a file has. A question to the file itself (its file system, its length) goes to whoever is
    /// behind it.
    ///
    /// Its name comes first, which the kernel knows by itself: what it says of a descriptor may come from the
    /// file, and one that waits for others (an epoll) waits for theirs. A name alone could be any file's path.
    fn is_dmabuf(file: &OwnedFd) -> bool {
        let of_it = |what: &str| format!("/proc/self/{what}/{}", file.as_raw_fd());
        if !std::fs::read_link(of_it("fd")).is_ok_and(|name| name.as_os_str().as_bytes().starts_with(b"/dmabuf:")) {
            return false;
        }
        let mut about = [0; 1024];
        let read = File::open(of_it("fdinfo")).and_then(|mut f| f.read(&mut about));
        read.is_ok_and(|n| about[..n].split(|b| *b == b'\n').any(|line| line.starts_with(b"exp_name:")))
    }

    /// Whether a file may be a picture's at all. It is asked of each one that comes over the line, before
    /// anything else is done with it, closing it included: a file system in a program of the engine's may
    /// never answer.
    pub(in crate::line) fn is_a_pictures(file: &OwnedFd) -> bool {
        is_memory(file) || is_dmabuf(file)
    }

    /// The file's length, 0 when it has none.
    fn length(file: &OwnedFd) -> u64 {
        // SAFETY: moves the position in an open file, which nothing of ours reads by.
        u64::try_from(unsafe { libc::lseek(file.as_raw_fd(), 0, libc::SEEK_END) }).unwrap_or(0)
    }
}

#[cfg(test)]
#[path = "picture_tests.rs"]
mod tests;
