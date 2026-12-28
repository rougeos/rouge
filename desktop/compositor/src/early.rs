//! The early start's picture, kept until there is something finished to show (T1631;
//! specs/35-early-picture.md, section 3).
//!
//! From before the kernel the screen shows a picture that the boot stub drew. The first thing we
//! put on the screen, in a session that is nobody's (the sign-in screen, the setup of a new
//! computer), is that picture again: the pixels of the same file, where the stub puts them, on
//! black. So the screen changes its owner and not its look.
//!
//! - **The file** is `FILE`, the very one in the start file (os/files/splash). It is read as the
//!   stub reads it: no compression; 8 bits with a palette, 24 or 32. Every size is checked against
//!   the file's length before a pixel is read. Anything else, or a picture larger than the screen,
//!   is no picture.
//! - **Nothing waits for it.** A thread reads it. If it is not there when the card is ready, the
//!   first commit has the cover's plain color.
//! - **It goes** for good with the first pass that has something finished (`Comp::early_look`): at the
//!   sign-in screen that is the first pass, or, where a program draws that screen
//!   (lock_program.rs), its first picture, or that it is late with it. In the setup it is the first
//!   picture of the setup's program.
//! - **It never stays for good.** A setup whose program has drawn nothing in `SETUP_DRAWS` ends us,
//!   with a line that says so; the unit starts us again a few times and then gives up. At the
//!   sign-in screen READY=1 waits for the first frame (shell.rs), and the unit's limit ends us.

use std::{
    io::Read,
    path::PathBuf,
    sync::mpsc::{Receiver, sync_channel},
    time::{Duration, Instant},
};

use smithay::{
    backend::{allocator::Fourcc, renderer::element::{Id, memory::MemoryRenderBuffer}},
    reexports::calloop::timer::{TimeoutAction, Timer},
    utils::{Physical, Rectangle, Size, Transform},
};

use crate::state::Comp;

pub const FILE: &str = "/usr/share/rouge/splash.bmp";
/// The most that is read: a picture of 1024 by 1024 at 32 bits.
const FILE_MAX: usize = 4 << 20;
/// How long the setup's program has for its first picture. (It runs from a slow stick too.)
pub const SETUP_DRAWS: Duration = Duration::from_secs(60);

/// The file's pixels, from the top, four bytes each: blue, green, red and 255.
#[derive(Debug, PartialEq)]
struct Pixels {
    w: usize,
    h: usize,
    px: Vec<u8>,
}

/// The number of `N` bytes at `at`, the lowest first.
fn number<const N: usize>(file: &[u8], at: usize) -> Option<usize> {
    let bytes = file.get(at..at.checked_add(N)?)?;
    bytes.iter().rev().try_fold(0usize, |n, b| n.checked_mul(256)?.checked_add(usize::from(*b)))
}

/// A BMP file's picture, no larger than `most`.
fn pixels(file: &[u8], most: (usize, usize)) -> Result<Pixels, &'static str> {
    const SHORT: &str = "it is cut short";
    if file.get(..2) != Some(b"BM") {
        return Err("it is no BMP file");
    }
    let from = number::<4>(file, 10).ok_or(SHORT)?;
    let head = number::<4>(file, 14).ok_or(SHORT)?;
    // (One with the height below zero has its rows from the top: too high here, and to the stub.)
    let (w, h) = (number::<4>(file, 18).ok_or(SHORT)?, number::<4>(file, 22).ok_or(SHORT)?);
    let bits = number::<2>(file, 28).ok_or(SHORT)?;
    let packed = number::<4>(file, 30).ok_or(SHORT)?;
    let colors = number::<4>(file, 46).ok_or(SHORT)?;
    if !(40..=124).contains(&head) {
        return Err("its header is of no kind known here");
    }
    if packed != 0 {
        return Err("it is compressed");
    }
    if w == 0 || h == 0 || w > most.0 || h > most.1 {
        return Err("it is empty, or larger than the screen");
    }
    let palette = match bits {
        8 => {
            let n = if colors == 0 { 256 } else { colors.min(256) };
            file.get(14 + head..14 + head + n * 4).ok_or(SHORT)?
        }
        24 | 32 => &[],
        _ => return Err("it has neither 8, 24 nor 32 bits"),
    };
    // (Both sides are the screen's at most: nothing here can overflow.)
    let row = (w * bits).div_ceil(32) * 4;
    let rows = from.checked_add(row * h).and_then(|to| file.get(from..to)).ok_or(SHORT)?;
    let mut px = Vec::with_capacity(w * h * 4);
    // The last row is the first in the file.
    for line in rows.chunks_exact(row).rev() {
        for x in 0..w {
            let color = match bits {
                // A color past the palette's end is black.
                8 => palette.get(usize::from(line[x]) * 4..).and_then(|c| c.first_chunk::<3>()).copied().unwrap_or_default(),
                _ => {
                    let at = x * bits / 8;
                    [line[at], line[at + 1], line[at + 2]]
                }
            };
            px.extend_from_slice(&color);
            px.push(255);
        }
    }
    Ok(Pixels { w, h, px })
}

/// The file at `path`, `FILE_MAX` at most. A pipe or a device is no file, and is not waited for.
fn bytes(path: &PathBuf) -> Result<Vec<u8>, String> {
    use std::os::unix::fs::OpenOptionsExt;
    let file = std::fs::OpenOptions::new().read(true).custom_flags(libc::O_NONBLOCK).open(path).map_err(|e| e.to_string())?;
    if !file.metadata().is_ok_and(|m| m.is_file()) {
        return Err("it is no file".into());
    }
    let mut bytes = Vec::new();
    file.take(FILE_MAX as u64 + 1).read_to_end(&mut bytes).map_err(|e| e.to_string())?;
    if bytes.len() > FILE_MAX {
        return Err(format!("it is larger than {FILE_MAX} bytes"));
    }
    Ok(bytes)
}

/// A read of the file under way.
pub struct Reading(Receiver<Result<Vec<u8>, String>>);

/// Begin to read the file.
pub fn read(path: PathBuf) -> Reading {
    let (says, said) = sync_channel(1);
    let made = std::thread::Builder::new().name("early-picture".into()).spawn(move || {
        let _ = says.send(bytes(&path));
    });
    if let Err(e) = made {
        tracing::warn!("the early start's picture: no thread to read it: {e}");
    }
    Reading(said)
}

impl Reading {
    /// The picture for a screen of this size, if it has been read by now.
    pub fn picture(self, screen: Size<i32, Physical>) -> Option<Early> {
        let most = (usize::try_from(screen.w).ok()?, usize::try_from(screen.h).ok()?);
        let read = self.0.try_recv().unwrap_or_else(|_| Err("it is not read yet".into()));
        match read.and_then(|file| pixels(&file, most).map_err(String::from)) {
            Ok(picture) => Some(Early::new(picture)),
            Err(e) => {
                tracing::warn!("the early start's picture is not shown: {e}");
                None
            }
        }
    }
}

/// The picture on black. Its two elements keep their ids: once they are on the screen, a pass that
/// has them again draws nothing.
pub struct Early {
    pub buf: MemoryRenderBuffer,
    size: Size<i32, Physical>,
    pub black: Id,
}

impl Early {
    fn new(p: Pixels) -> Self {
        // (No side is longer than a screen's.)
        let (w, h) = (p.w as i32, p.h as i32);
        let opaque = vec![Rectangle::from_size((w, h).into())];
        Early {
            buf: MemoryRenderBuffer::from_slice(&p.px, Fourcc::Argb8888, (w, h), 1, Transform::Normal, Some(opaque)),
            size: (w, h).into(),
            black: Id::new(),
        }
    }

    /// Its place on a screen, in the screen's pixels: the middle, as the stub finds it. None where it
    /// is larger than that screen.
    pub fn place(&self, screen: Size<i32, Physical>) -> Option<Rectangle<i32, Physical>> {
        let (x, y) = (screen.w - self.size.w, screen.h - self.size.h);
        (x >= 0 && y >= 0).then(|| Rectangle::new((x / 2, y / 2).into(), self.size))
    }
}

/// The setup's program and its first picture.
#[derive(Default)]
pub struct Setup {
    has_drawn: bool,
}

impl Comp {
    /// Whether the setup's program has ever shown anything.
    fn setup_has_drawn(&mut self) -> bool {
        self.setup.has_drawn |= self.has_window() || self.shell.iter().any(|p| p.drew.is_some());
        self.setup.has_drawn
    }

    /// Why the picture may go: there is something finished to show. None: there is not, or it has gone.
    fn early_is_over(&mut self) -> Option<&'static str> {
        self.early.as_ref()?;
        if self.lock.is_greeter {
            return (!self.lock_program.is_awaited()).then_some("the sign-in screen is drawn");
        }
        self.setup_has_drawn().then_some("the setup's program has drawn")
    }

    /// Before a pass: the picture goes if it may.
    pub fn early_look(&mut self) {
        let Some(why) = self.early_is_over() else { return };
        self.early = None;
        // The setup's first window is there at once: faded in, it would be seen over a bare desktop.
        self.windows_stand(self.main_screen());
        tracing::info!("the early start's picture goes {:.0} ms after start: {why}", self.ms_since_start());
    }

    /// At the end of a turn: that pass is asked for. (A program that is late draws nothing that would
    /// ask for one.)
    pub fn early_turn(&mut self) {
        if self.early_is_over().is_some() {
            self.schedule_redraw();
        }
    }

    /// A setup that shows nothing ends, and is started again, `draws` from `start`.
    pub fn setup_starts(&mut self, start: Instant, draws: Duration) {
        let timer = self.handle.insert_source(Timer::from_deadline(start + draws), move |_, _, state| {
            if !state.setup_has_drawn() {
                state.failure = Some(format!("no frame in {} s: the setup's program has drawn nothing", draws.as_secs_f64()));
                state.loop_signal.stop();
            }
            TimeoutAction::Drop
        });
        if let Err(e) = timer {
            tracing::warn!("a setup that shows nothing is not ended: {e}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A file as the stub takes it: `rows` from the bottom, each filled up to four bytes.
    fn file(w: u32, h: u32, bits: u16, palette: &[[u8; 4]], rows: &[&[u8]]) -> Vec<u8> {
        let from = 54 + palette.len() as u32 * 4;
        let mut f = b"BM".to_vec();
        f.extend([0u8; 8]);
        f.extend(from.to_le_bytes());
        f.extend(40u32.to_le_bytes());
        f.extend(w.to_le_bytes());
        f.extend(h.to_le_bytes());
        f.extend(1u16.to_le_bytes());
        f.extend(bits.to_le_bytes());
        f.extend([0u8; 16]);
        f.extend((palette.len() as u32).to_le_bytes());
        f.extend([0u8; 4]);
        f.extend(palette.as_flattened());
        for row in rows {
            f.extend(*row);
            f.resize(from as usize + (f.len() - from as usize).next_multiple_of(4), 0);
        }
        f
    }

    const MOST: (usize, usize) = (640, 480);

    #[test]
    fn the_three_kinds_are_read() {
        let grey = [[0, 0, 0, 0], [9, 9, 9, 0]];
        let small = file(2, 2, 8, &grey, &[&[1, 0], &[0, 1]]);
        let px = vec![0, 0, 0, 255, 9, 9, 9, 255, 9, 9, 9, 255, 0, 0, 0, 255];
        assert_eq!(pixels(&small, MOST), Ok(Pixels { w: 2, h: 2, px }), "the last row of the file is the first");
        let past = file(1, 1, 8, &grey, &[&[2]]);
        assert_eq!(pixels(&past, MOST).unwrap().px, [0, 0, 0, 255], "a color past the palette is black");
        let color = [1, 2, 3, 255];
        assert_eq!(pixels(&file(1, 1, 24, &[], &[&[1, 2, 3]]), MOST).unwrap().px, color);
        assert_eq!(pixels(&file(1, 1, 32, &[], &[&[1, 2, 3, 0]]), MOST).unwrap().px, color, "the fourth byte says nothing");
    }

    #[test]
    fn what_is_no_picture_is_refused() {
        let good = file(3, 2, 24, &[], &[&[7; 9], &[7; 9]]);
        assert!(pixels(&good, MOST).is_ok());
        // Cut short anywhere, it is refused, and nothing is read past its end.
        for n in 0..good.len() {
            assert!(pixels(&good[..n], MOST).is_err(), "{n} bytes");
        }
        assert!(pixels(&good, (2, 2)).is_err() && pixels(&good, (3, 1)).is_err(), "larger than the screen");
        let with = |at: usize, bytes: &[u8]| {
            let mut f = good.clone();
            f[at..at + bytes.len()].copy_from_slice(bytes);
            pixels(&f, MOST)
        };
        for (at, bytes) in [
            (0, &b"PK"[..]),
            (10, &u32::MAX.to_le_bytes()),
            (14, &12u32.to_le_bytes()),
            (14, &u32::MAX.to_le_bytes()),
            (18, &0u32.to_le_bytes()),
            (18, &u32::MAX.to_le_bytes()),
            (22, &(-2i32).to_le_bytes()),
            (28, &4u16.to_le_bytes()),
            (28, &16u16.to_le_bytes()),
            (30, &1u32.to_le_bytes()),
        ] {
            assert!(with(at, bytes).is_err(), "{bytes:?} at {at}");
        }
        // A palette that says it is longer than the file.
        let mut short = file(1, 1, 8, &[[0; 4]], &[&[0]]);
        short[46..50].copy_from_slice(&200u32.to_le_bytes());
        assert!(pixels(&short, MOST).is_err());
    }

    #[test]
    fn it_is_in_the_middle() {
        let early = Early::new(Pixels { w: 3, h: 2, px: vec![0; 24] });
        assert_eq!(early.place((10, 7).into()), Some(Rectangle::new((3, 2).into(), (3, 2).into())), "rounded down, as the stub does");
        assert_eq!(early.place((3, 2).into()).map(|r| r.loc), Some((0, 0).into()));
        assert_eq!(early.place((2, 7).into()), None);
    }
}
