//! A picture that the engine lends: what it says of itself, and what is checked before anything of
//! it is touched. The engine wrote both the numbers and the files, so neither is believed: the
//! numbers have limits and must agree with each other ([`Picture::check`]), and then with the files
//! that came ([`Picture::open`]).
//!
//! Whose a picture is: the engine's until it sends it, the framework's until it says
//! `picture-done`, then the engine's again. The engine may break that and write into a picture
//! while it is shown. Then a wrong picture is on the screen, and nothing else: nothing but colors is
//! ever read from it.

use kit_core::surface::Layer;
use serde::{Deserialize, Serialize};

use super::{End, HANDLES};

/// The longest side in pixels, and the most pixels: a screen of 7680x4320 and half as many again.
const SIDE: u32 = 16_384;
const PIXELS: u32 = 48 * 1024 * 1024;
/// The longest row in bytes: a picture's own, and room for how a graphics card lines rows up.
const STRIDE: u32 = SIDE * 4 * 2;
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
    /// One block of memory, BGRA, `stride` bytes a row (no graphics card).
    Memory { stride: u32 },
    /// The graphics card's own, a file for each plane (a dmabuf).
    Card { fourcc: u32, modifier: u64, planes: Vec<Plane> },
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(test, derive(Debug))]
pub struct Plane {
    pub offset: u32,
    pub stride: u32,
}

impl Picture {
    /// How many files come with it.
    pub(super) fn handles(&self) -> usize {
        match &self.pixels {
            Pixels::Memory { .. } => 1,
            Pixels::Card { planes, .. } => planes.len(),
        }
    }

    /// The numbers, by themselves.
    pub(super) fn check(&self) -> Result<(), End> {
        let side = |v: u32| (1..=SIDE).contains(&v);
        if !side(self.width) || !side(self.height) || self.width * self.height > PIXELS {
            return Err(End::Broken("a picture's size out of range"));
        }
        let row = |stride: u32| (self.width * 4..=STRIDE).contains(&stride) && stride.is_multiple_of(4);
        let good = match &self.pixels {
            // The app makes room for all of its rows, so a thin picture in long rows is a large one.
            Pixels::Memory { stride } => row(*stride) && stride / 4 * self.height <= PIXELS,
            Pixels::Card { fourcc, modifier, planes } => {
                let shape = match *modifier {
                    PLAIN => planes.len() == 1 && row(planes[0].stride),
                    UNSAID => false,
                    // How rows lie is the maker's own: the driver judges it at the import, which
                    // the renderer refuses for a file smaller than the driver asks for.
                    _ => (1..=HANDLES).contains(&planes.len()) && planes.iter().all(|p| (1..=STRIDE).contains(&p.stride)),
                };
                shape && FORMATS.contains(fourcc)
            }
        };
        if good { Ok(()) } else { Err(End::Broken("a picture whose rows do not fit it")) }
    }

    /// The bytes that the picture's plain rows need, from the start of the file.
    #[cfg(target_os = "linux")]
    fn bytes(&self, offset: u32, stride: u32) -> u64 {
        u64::from(offset) + u64::from(stride) * u64::from(self.height)
    }
}

#[cfg(target_os = "linux")]
pub use open::Opened;

#[cfg(target_os = "linux")]
mod open {
    use std::fs::File;
    use std::os::fd::{AsRawFd, OwnedFd};
    use std::os::unix::fs::FileExt;

    use super::*;

    /// DMA_BUF_MAGIC (linux/magic.h): the file system that only a graphics driver's buffers are on.
    const DMABUF: u64 = 0x444d_4142;

    /// A picture whose files are what it said.
    pub enum Opened<'a> {
        /// Its rows, read out of the engine's memory: nothing changes them any more.
        Memory(&'a [u8]),
        Card(Vec<OwnedFd>),
    }

    impl Picture {
        /// Holds the files against what the picture says, before one of them is read or imported.
        /// `check` has passed, as for every message that was read. Memory is read into `room`,
        /// which is kept from picture to picture.
        ///
        /// Read, and never mapped: a file that the engine cuts short then gives too few bytes, where a
        /// mapping would end the app with a signal.
        pub fn open<'a>(&self, files: Vec<OwnedFd>, room: &'a mut Vec<u8>) -> Result<Opened<'a>, End> {
            if files.len() != self.handles() {
                return Err(End::Broken("a picture without its files"));
            }
            match &self.pixels {
                Pixels::Memory { stride } => {
                    if !files.iter().all(is_memory) {
                        return Err(End::Broken("a picture that is not in memory"));
                    }
                    room.resize(self.bytes(0, *stride) as usize, 0);
                    let read = files.into_iter().try_for_each(|f| File::from(f).read_exact_at(room, 0));
                    read.map_err(|_| End::Broken("a picture larger than its file"))?;
                    Ok(Opened::Memory(room))
                }
                Pixels::Card { modifier, planes, .. } => {
                    for (file, plane) in files.iter().zip(planes) {
                        if !is_dmabuf(file) {
                            return Err(End::Broken("a picture that is no graphics card's"));
                        }
                        let needs = if *modifier == PLAIN { self.bytes(plane.offset, plane.stride) } else { u64::from(plane.offset) + 1 };
                        if length(file) < needs {
                            return Err(End::Broken("a picture larger than its file"));
                        }
                    }
                    Ok(Opened::Card(files))
                }
            }
        }
    }

    /// Whether it is memory. Only that has seals (a memfd, or a file in /dev/shm), and the kernel says so
    /// without a call to whatever stands behind another file: reading one of those could wait forever.
    fn is_memory(file: &OwnedFd) -> bool {
        // SAFETY: a question about an open descriptor.
        unsafe { libc::fcntl(file.as_raw_fd(), libc::F_GET_SEALS) >= 0 }
    }

    fn is_dmabuf(file: &OwnedFd) -> bool {
        let mut about = std::mem::MaybeUninit::<libc::statfs>::zeroed();
        // SAFETY: an open descriptor and room for the answer.
        let known = unsafe { libc::fstatfs(file.as_raw_fd(), about.as_mut_ptr()) } == 0;
        // SAFETY: all zeros is a value of this type, and the call filled it when it succeeded.
        known && unsafe { about.assume_init() }.f_type as u64 == DMABUF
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
