//! The decoder: a safe face over src/ffmpeg.c. With src/sys.rs and
//! src/shut.rs, the only unsafe code of this program.
#![allow(unsafe_code)]

use std::ffi::CStr;
use std::os::raw::{c_char, c_int};
use std::ptr::NonNull;

use rouge_media_protocol::{Format, Reason, SIDE_LONG, SIDE_SHORT};

#[repr(C)]
struct RawFrame {
    width: c_int,
    height: c_int,
    format: c_int,
    matrix: c_int,
    range: c_int,
    transfer: c_int,
    pts: i64,
    layout: u64,
    damaged: c_int,
    primaries: c_int,
    interlaced: c_int,
    data: [*const u8; 8],
    linesize: [c_int; 8],
    samples: c_int,
    channels: c_int,
    rate: c_int,
}

#[repr(C)]
struct Opaque {
    _private: [u8; 0],
}

extern "C" {
    fn media_open(name: *const c_char, config: *const u8, config_size: usize, threads: c_int, long_side: c_int, short_side: c_int) -> *mut Opaque;
    fn media_free(d: *mut Opaque);
    fn media_send(d: *mut Opaque, data: *const u8, size: usize, pts: i64, reason: *mut c_int) -> c_int;
    fn media_drain(d: *mut Opaque, reason: *mut c_int) -> c_int;
    fn media_receive(d: *mut Opaque, out: *mut RawFrame, reason: *mut c_int) -> c_int;
    fn media_flush(d: *mut Opaque);
}

/// What a call says, but for a picture or sound.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    Done,
    /// Take what is ready first, or give more.
    Again,
    /// All that was held back is out, after [`Decoder::drain`].
    End,
    Damaged,
    Unsupported(Reason),
    /// No memory, or an answer that cannot be.
    Fatal,
}

fn step(code: c_int, reason: c_int) -> Step {
    match code {
        0 => Step::Done,
        1 => Step::Again,
        2 => Step::End,
        3 => Step::Damaged,
        4 if reason == Reason::Size as c_int => Step::Unsupported(Reason::Size),
        4 => Step::Unsupported(Reason::Profile),
        _ => Step::Fatal,
    }
}

/// What the decoder gave.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Info {
    pub pts: i64,
    pub damaged: bool,
    pub kind: Kind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Picture { width: u32, height: u32, format: Format, matrix: u8, range: u8, transfer: u8, primaries: u8, interlaced: u8 },
    Sound { samples: u32, channels: u32, rate: u32, layout: u64 },
}

pub struct Decoder {
    raw: NonNull<Opaque>,
    /// The last frame, whose pointers are good until the next call that takes
    /// `&mut self`.
    frame: Option<(RawFrame, Info)>,
}

impl Drop for Decoder {
    fn drop(&mut self) {
        // SAFETY: made by media_open, freed once.
        unsafe { media_free(self.raw.as_ptr()) }
    }
}

impl Decoder {
    /// `name` is "h264", "hevc" or "aac". None: the library did not take it.
    pub fn open(name: &CStr, config: &[u8], threads: u32) -> Option<Decoder> {
        // SAFETY: a zero-terminated name and a slice with its length, both
        // alive through the call; media_open copies what it keeps.
        let raw = unsafe {
            media_open(name.as_ptr(), config.as_ptr(), config.len(), threads as c_int, SIDE_LONG as c_int, SIDE_SHORT as c_int)
        };
        Some(Decoder { raw: NonNull::new(raw)?, frame: None })
    }

    pub fn send(&mut self, packet: &[u8], pts: i64) -> Step {
        self.frame = None;
        let mut reason = 0;
        // SAFETY: the decoder is ours; the packet is copied in the call.
        let code = unsafe { media_send(self.raw.as_ptr(), packet.as_ptr(), packet.len(), pts, &mut reason) };
        step(code, reason)
    }

    pub fn drain(&mut self) -> Step {
        self.frame = None;
        let mut reason = 0;
        // SAFETY: the decoder is ours.
        let code = unsafe { media_drain(self.raw.as_ptr(), &mut reason) };
        step(code, reason)
    }

    /// The next picture or sound, which [`Decoder::plane`] and
    /// [`Decoder::channel`] then read.
    pub fn receive(&mut self) -> Result<Info, Step> {
        self.frame = None;
        let mut reason = 0;
        // SAFETY: all-zero is a valid RawFrame (integers and null pointers).
        let mut raw: RawFrame = unsafe { std::mem::zeroed() };
        // SAFETY: the decoder is ours, the frame a place to write to.
        let code = unsafe { media_receive(self.raw.as_ptr(), &mut raw, &mut reason) };
        if step(code, reason) != Step::Done {
            return Err(step(code, reason));
        }
        let kind = if raw.samples > 0 {
            Kind::Sound { samples: raw.samples as u32, channels: raw.channels as u32, rate: raw.rate as u32, layout: raw.layout }
        } else {
            let format = match raw.format {
                1 => Format::I420,
                2 => Format::I420x10,
                _ => return Err(Step::Fatal),
            };
            let byte = |v: c_int| u8::try_from(v).unwrap_or(2);
            Kind::Picture {
                width: raw.width as u32,
                height: raw.height as u32,
                format,
                matrix: byte(raw.matrix),
                range: u8::try_from(raw.range).unwrap_or(0),
                transfer: byte(raw.transfer),
                primaries: byte(raw.primaries),
                interlaced: u8::try_from(raw.interlaced).unwrap_or(0),
            }
        };
        let info = Info { pts: raw.pts, damaged: raw.damaged != 0, kind };
        self.frame = Some((raw, info));
        Ok(info)
    }

    /// The last picture, if there is one and nothing was sent since.
    pub fn current(&self) -> Option<Info> {
        self.frame.as_ref().map(|f| f.1)
    }

    /// Copies plane 0, 1 or 2 of the picture into `out`, rows of `row` bytes
    /// close together. False if there is no such plane or `out` is not its size.
    #[must_use]
    pub fn plane(&self, index: usize, row: usize, rows: usize, out: &mut [u8]) -> bool {
        let Some((raw, info)) = &self.frame else { return false };
        let Kind::Picture { width, height, format, .. } = info.kind else { return false };
        let sample = if format == Format::I420x10 { 2 } else { 1 };
        let (w, h) = if index == 0 { (width, height) } else { (width.div_ceil(2), height.div_ceil(2)) };
        if index > 2 || row != w as usize * sample || rows != h as usize || out.len() != row * rows {
            return false;
        }
        let stride = raw.linesize[index] as usize;
        if stride < row || raw.data[index].is_null() {
            return false;
        }
        for (y, target) in out.chunks_exact_mut(row).enumerate() {
            // SAFETY: the library's plane holds `rows` rows, `stride` apart, of
            // at least `row` bytes (checked above against its own linesize),
            // and lives until the next call that takes &mut self.
            let source = unsafe { std::slice::from_raw_parts(raw.data[index].add(y * stride), row) };
            target.copy_from_slice(source);
        }
        true
    }

    /// The samples of one channel of the sound, as little-endian `f32`.
    pub fn channel(&self, index: usize) -> Option<&[u8]> {
        let (raw, info) = self.frame.as_ref()?;
        let Kind::Sound { samples, channels, .. } = info.kind else { return None };
        if index >= channels as usize || raw.data[index].is_null() {
            return None;
        }
        // SAFETY: a planar float buffer of `samples` samples for this channel,
        // alive until the next call that takes &mut self.
        Some(unsafe { std::slice::from_raw_parts(raw.data[index], samples as usize * 4) })
    }

    pub fn flush(&mut self) {
        self.frame = None;
        // SAFETY: the decoder is ours.
        unsafe { media_flush(self.raw.as_ptr()) }
    }
}
