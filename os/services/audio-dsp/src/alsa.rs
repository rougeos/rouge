// SPDX-License-Identifier: MIT
//! Zero-dependency Linux ALSA Control & PCM Capture Ioctl Backend.
//!
//! Talks directly to `/dev/snd/controlC<N>` and `/dev/snd/pcmC<N>D<M>c` using
//! Linux 64-bit `uapi/sound/asound.h` ioctls (zero subprocesses, zero C headers).
//! All kernel-driver control names, magic words, and watchdog timings come from
//! the matched `SpeakerProfile`'s `kernel_guard` block; none are compiled in.
//! All ABI struct sizes, field offsets, and ioctl request codes are verified at
//! compile time for LP64 (`x86_64` and `aarch64`).

#[cfg(all(target_os = "linux", not(target_env = "gnu")))]
compile_error!("SigAction layout assumes glibc");

#[cfg(not(target_endian = "little"))]
compile_error!("PCM conversion assumes little-endian");

use std::fs;
use std::mem::{offset_of, size_of};
use std::path::{Path, PathBuf};

// --- Linux asm-generic/ioctl.h encoding (identical on x86_64 and aarch64) ---

const IOC_NONE: u32 = 0;
const IOC_WRITE: u32 = 1;
const IOC_READ: u32 = 2;

const fn ioc(dir: u32, ty: u8, nr: u8, size: usize) -> u32 {
    (dir << 30) | ((size as u32) << 16) | ((ty as u32) << 8) | (nr as u32)
}

const fn io(ty: u8, nr: u8) -> u32 {
    ioc(IOC_NONE, ty, nr, 0)
}

const fn ior<T>(ty: u8, nr: u8) -> u32 {
    ioc(IOC_READ, ty, nr, size_of::<T>())
}

const fn iow<T>(ty: u8, nr: u8) -> u32 {
    ioc(IOC_WRITE, ty, nr, size_of::<T>())
}

const fn iowr<T>(ty: u8, nr: u8) -> u32 {
    ioc(IOC_READ | IOC_WRITE, ty, nr, size_of::<T>())
}

// --- Linux 64-bit uapi/sound/asound.h ABI structures ---

pub const SNDRV_CTL_ELEM_TYPE_BOOLEAN: i32 = 1;
pub const SNDRV_CTL_ELEM_TYPE_INTEGER: i32 = 2;
pub const SNDRV_CTL_ELEM_TYPE_INTEGER64: i32 = 6;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SndCtlElemId {
    pub numid: u32,
    pub iface: i32,
    pub device: u32,
    pub subdevice: u32,
    pub name: [u8; 44],
    pub index: u32,
}

impl Default for SndCtlElemId {
    fn default() -> Self {
        Self {
            numid: 0,
            iface: 0,
            device: 0,
            subdevice: 0,
            name: [0; 44],
            index: 0,
        }
    }
}

impl SndCtlElemId {
    pub fn name_str(&self) -> &str {
        let len = self
            .name
            .iter()
            .position(|&b| b == 0)
            .unwrap_or(self.name.len());
        std::str::from_utf8(&self.name[..len]).unwrap_or("")
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SndCtlEventElem {
    pub mask: u32,
    pub id: SndCtlElemId,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SndCtlEvent {
    pub event_type: i32,
    pub elem: SndCtlEventElem,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SndCtlElemList {
    pub offset: u32,
    pub space: u32,
    pub used: u32,
    pub count: u32,
    pub pids: *mut SndCtlElemId,
    pub reserved: [u8; 50],
}

impl Default for SndCtlElemList {
    fn default() -> Self {
        Self {
            offset: 0,
            space: 0,
            used: 0,
            count: 0,
            pids: std::ptr::null_mut(),
            reserved: [0; 50],
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SndCtlElemInfoInteger {
    pub min: i64,
    pub max: i64,
    pub step: i64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub union SndCtlElemInfoValue {
    pub integer: SndCtlElemInfoInteger,
    pub raw: [u8; 128],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SndCtlElemInfo {
    pub id: SndCtlElemId,
    pub elem_type: i32,
    pub access: u32,
    pub count: u32,
    pub owner: i32,
    pub value: SndCtlElemInfoValue,
    pub reserved: [u8; 64],
}

impl Default for SndCtlElemInfo {
    fn default() -> Self {
        Self {
            id: SndCtlElemId::default(),
            elem_type: 0,
            access: 0,
            count: 0,
            owner: 0,
            value: SndCtlElemInfoValue { raw: [0; 128] },
            reserved: [0; 64],
        }
    }
}

impl SndCtlElemInfo {
    /// Return `(min, max, step)` if this control is `INTEGER` or `INTEGER64`.
    pub fn integer_range(&self) -> Option<(i64, i64, i64)> {
        if self.elem_type == SNDRV_CTL_ELEM_TYPE_INTEGER
            || self.elem_type == SNDRV_CTL_ELEM_TYPE_INTEGER64
        {
            // SAFETY: Both INTEGER (LP64 `long`) and INTEGER64 (`i64`) share the exact
            // `{ min: i64, max: i64, step: i64 }` layout at offset 0 of `value`.
            let r = unsafe { self.value.integer };
            Some((r.min, r.max, r.step))
        } else {
            None
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub union SndCtlElemValueUnion {
    pub integer: [i64; 128],
    pub integer64: [i64; 64],
    pub bytes: [u8; 512],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SndCtlElemValue {
    pub id: SndCtlElemId,
    pub indirect: u32,
    pub value: SndCtlElemValueUnion,
    pub reserved: [u8; 128],
}

impl Default for SndCtlElemValue {
    fn default() -> Self {
        Self {
            id: SndCtlElemId::default(),
            indirect: 0,
            value: SndCtlElemValueUnion { integer: [0; 128] },
            reserved: [0; 128],
        }
    }
}

impl SndCtlElemValue {
    /// Set slot `idx` in `BOOLEAN`, `INTEGER`, or `INTEGER64` payload.
    pub fn set_int_slot(&mut self, elem_type: i32, idx: usize, v: i64) {
        if elem_type == SNDRV_CTL_ELEM_TYPE_INTEGER64 {
            if idx < 64 {
                // SAFETY: `value` is a plain-data C union initialized to zero bytes.
                unsafe {
                    self.value.integer64[idx] = v;
                }
            }
        } else if idx < 128 {
            // SAFETY: `value` is a plain-data C union initialized to zero bytes.
            unsafe {
                self.value.integer[idx] = v;
            }
        }
    }

    /// Read slot `idx` from `BOOLEAN`, `INTEGER`, or `INTEGER64` payload.
    pub fn get_int_slot(&self, elem_type: i32, idx: usize) -> i64 {
        if elem_type == SNDRV_CTL_ELEM_TYPE_INTEGER64 {
            if idx < 64 {
                // SAFETY: `value` is a plain-data C union initialized to zero bytes.
                unsafe { self.value.integer64[idx] }
            } else {
                0
            }
        } else if idx < 128 {
            // SAFETY: `value` is a plain-data C union initialized to zero bytes.
            unsafe { self.value.integer[idx] }
        } else {
            0
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct SndMask {
    pub bits: [u32; 8],
}

impl SndMask {
    pub fn any() -> Self {
        Self {
            bits: [u32::MAX; 8],
        }
    }

    pub fn single(bit: usize) -> Self {
        let mut m = Self::default();
        if bit < 256 {
            m.bits[bit / 32] = 1u32 << (bit % 32);
        }
        m
    }
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct SndInterval {
    pub min: u32,
    pub max: u32,
    pub flags: u32,
}

impl SndInterval {
    pub fn any() -> Self {
        Self {
            min: 0,
            max: u32::MAX,
            flags: 0,
        }
    }

    pub fn range(min: u32, max: u32) -> Self {
        // bit 2 = integer flag in struct snd_interval
        Self { min, max, flags: 4 }
    }
}

pub const SNDRV_PCM_ACCESS_RW_INTERLEAVED: usize = 3;
pub const SNDRV_PCM_FORMAT_S16_LE: usize = 2;
pub const SNDRV_PCM_FORMAT_S32_LE: usize = 10;
pub const SNDRV_PCM_SUBFORMAT_STD: usize = 0;

pub const HW_PARAM_MASK_ACCESS: usize = 0;
pub const HW_PARAM_MASK_FORMAT: usize = 1;
pub const HW_PARAM_MASK_SUBFORMAT: usize = 2;

// Interval indices are (SNDRV_PCM_HW_PARAM_* - SNDRV_PCM_HW_PARAM_FIRST_INTERVAL=8).
pub const HW_PARAM_INTERVAL_CHANNELS: usize = 2; // 10 - 8
pub const HW_PARAM_INTERVAL_RATE: usize = 3; // 11 - 8
pub const HW_PARAM_INTERVAL_PERIOD_SIZE: usize = 5; // 13 - 8
pub const HW_PARAM_INTERVAL_PERIODS: usize = 7; // 15 - 8
pub const HW_PARAM_INTERVAL_BUFFER_SIZE: usize = 9; // 17 - 8

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SndPcmHwParams {
    pub flags: u32,
    pub masks: [SndMask; 3],
    pub mres: [SndMask; 5],
    pub intervals: [SndInterval; 12],
    pub ires: [SndInterval; 9],
    pub rmask: u32,
    pub cmask: u32,
    pub info: u32,
    pub msbits: u32,
    pub rate_num: u32,
    pub rate_den: u32,
    pub fifo_size: u64,
    pub sync: [u8; 16],
    pub reserved: [u8; 48],
}

impl SndPcmHwParams {
    pub fn any() -> Self {
        Self {
            flags: 0,
            masks: [SndMask::any(); 3],
            mres: [SndMask::default(); 5],
            intervals: [SndInterval::any(); 12],
            ires: [SndInterval::default(); 9],
            rmask: u32::MAX,
            cmask: 0,
            info: 0,
            msbits: 0,
            rate_num: 0,
            rate_den: 0,
            fifo_size: 0,
            sync: [0; 16],
            reserved: [0; 48],
        }
    }

    pub fn for_capture_refine(pcm_format: usize, sample_rate: u32, channels: u32) -> Self {
        let mut hw = Self::any();
        hw.masks[HW_PARAM_MASK_ACCESS] = SndMask::single(SNDRV_PCM_ACCESS_RW_INTERLEAVED);
        hw.masks[HW_PARAM_MASK_FORMAT] = SndMask::single(pcm_format);
        hw.masks[HW_PARAM_MASK_SUBFORMAT] = SndMask::single(SNDRV_PCM_SUBFORMAT_STD);
        hw.intervals[HW_PARAM_INTERVAL_CHANNELS] = SndInterval::range(channels, channels);
        hw.intervals[HW_PARAM_INTERVAL_RATE] = SndInterval::range(sample_rate, sample_rate);
        hw.intervals[HW_PARAM_INTERVAL_PERIOD_SIZE] = SndInterval::range(64, 1024);
        hw.intervals[HW_PARAM_INTERVAL_PERIODS] = SndInterval::range(2, 8);
        hw
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SndPcmSwParams {
    pub tstamp_mode: i32,
    pub period_step: u32,
    pub sleep_min: u32,
    pub avail_min: u64,
    pub xfer_align: u64,
    pub start_threshold: u64,
    pub stop_threshold: u64,
    pub silence_threshold: u64,
    pub silence_size: u64,
    pub boundary: u64,
    pub proto: u32,
    pub tstamp_type: u32,
    pub reserved: [u8; 56],
}

impl SndPcmSwParams {
    pub fn for_capture(period_frames: usize, buffer_frames: usize) -> Self {
        let mut boundary = buffer_frames.max(1) as u64;
        while boundary <= (i64::MAX as u64) / 2 {
            boundary *= 2;
        }
        Self {
            tstamp_mode: 0,
            period_step: 1,
            sleep_min: 0,
            avail_min: period_frames.max(1) as u64,
            xfer_align: 1,
            start_threshold: 1,
            stop_threshold: buffer_frames.max(1) as u64,
            silence_threshold: 0,
            silence_size: 0,
            boundary,
            proto: 0,
            tstamp_type: 0,
            reserved: [0; 56],
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SndXferi {
    pub result: i64,
    pub buf: *mut std::ffi::c_void,
    pub frames: u64,
}

// ALSA Control ioctls ('U' = 0x55)
pub const SNDRV_CTL_IOCTL_ELEM_LIST: u32 = iowr::<SndCtlElemList>(b'U', 0x10);
pub const SNDRV_CTL_IOCTL_ELEM_INFO: u32 = iowr::<SndCtlElemInfo>(b'U', 0x11);
pub const SNDRV_CTL_IOCTL_ELEM_READ: u32 = iowr::<SndCtlElemValue>(b'U', 0x12);
pub const SNDRV_CTL_IOCTL_ELEM_WRITE: u32 = iowr::<SndCtlElemValue>(b'U', 0x13);
pub const SNDRV_CTL_IOCTL_ELEM_LOCK: u32 = iow::<SndCtlElemId>(b'U', 0x14);
pub const SNDRV_CTL_IOCTL_ELEM_UNLOCK: u32 = iow::<SndCtlElemId>(b'U', 0x15);
pub const SNDRV_CTL_IOCTL_SUBSCRIBE_EVENTS: u32 = iowr::<i32>(b'U', 0x16);

// ALSA PCM ioctls ('A' = 0x41)
pub const SNDRV_PCM_IOCTL_HW_REFINE: u32 = iowr::<SndPcmHwParams>(b'A', 0x10);
pub const SNDRV_PCM_IOCTL_HW_PARAMS: u32 = iowr::<SndPcmHwParams>(b'A', 0x11);
pub const SNDRV_PCM_IOCTL_SW_PARAMS: u32 = iowr::<SndPcmSwParams>(b'A', 0x13);
pub const SNDRV_PCM_IOCTL_PREPARE: u32 = io(b'A', 0x40);
pub const SNDRV_PCM_IOCTL_START: u32 = io(b'A', 0x42);
pub const SNDRV_PCM_IOCTL_DROP: u32 = io(b'A', 0x43);
pub const SNDRV_PCM_IOCTL_RESUME: u32 = io(b'A', 0x47);
pub const SNDRV_PCM_IOCTL_READI_FRAMES: u32 = ior::<SndXferi>(b'A', 0x51);

// Compile-time ABI layout verification for Linux LP64 (x86_64 & aarch64).
#[cfg(target_pointer_width = "64")]
const _: () = {
    assert!(size_of::<SndCtlElemId>() == 64);
    assert!(offset_of!(SndCtlElemId, name) == 16);
    assert!(offset_of!(SndCtlElemId, index) == 60);

    assert!(size_of::<SndCtlEvent>() == 72);
    assert!(offset_of!(SndCtlEvent, elem) == 4);

    assert!(size_of::<SndCtlElemList>() == 80);
    assert!(offset_of!(SndCtlElemList, pids) == 16);
    assert!(offset_of!(SndCtlElemList, reserved) == 24);

    assert!(size_of::<SndCtlElemInfo>() == 272);
    assert!(offset_of!(SndCtlElemInfo, elem_type) == 64);
    assert!(offset_of!(SndCtlElemInfo, value) == 80);
    assert!(offset_of!(SndCtlElemInfo, reserved) == 208);

    assert!(size_of::<SndCtlElemValue>() == 1224);
    assert!(offset_of!(SndCtlElemValue, indirect) == 64);
    assert!(offset_of!(SndCtlElemValue, value) == 72);
    assert!(offset_of!(SndCtlElemValue, reserved) == 1096);

    assert!(size_of::<SndMask>() == 32);
    assert!(size_of::<SndInterval>() == 12);

    assert!(size_of::<SndPcmHwParams>() == 608);
    assert!(offset_of!(SndPcmHwParams, masks) == 4);
    assert!(offset_of!(SndPcmHwParams, intervals) == 260);
    assert!(offset_of!(SndPcmHwParams, rmask) == 512);
    assert!(offset_of!(SndPcmHwParams, fifo_size) == 536);
    assert!(offset_of!(SndPcmHwParams, sync) == 544);
    assert!(offset_of!(SndPcmHwParams, reserved) == 560);

    assert!(size_of::<SndPcmSwParams>() == 136);
    assert!(offset_of!(SndPcmSwParams, avail_min) == 16);
    assert!(offset_of!(SndPcmSwParams, boundary) == 64);
    assert!(offset_of!(SndPcmSwParams, proto) == 72);
    assert!(offset_of!(SndPcmSwParams, tstamp_type) == 76);
    assert!(offset_of!(SndPcmSwParams, reserved) == 80);

    assert!(size_of::<SndXferi>() == 24);
    assert!(offset_of!(SndXferi, result) == 0);
    assert!(offset_of!(SndXferi, buf) == 8);
    assert!(offset_of!(SndXferi, frames) == 16);

    assert!(SNDRV_CTL_IOCTL_ELEM_LIST == 0xC050_5510);
    assert!(SNDRV_CTL_IOCTL_ELEM_INFO == 0xC110_5511);
    assert!(SNDRV_CTL_IOCTL_ELEM_READ == 0xC4C8_5512);
    assert!(SNDRV_CTL_IOCTL_ELEM_WRITE == 0xC4C8_5513);
    assert!(SNDRV_CTL_IOCTL_ELEM_LOCK == 0x4040_5514);
    assert!(SNDRV_CTL_IOCTL_ELEM_UNLOCK == 0x4040_5515);
    assert!(SNDRV_CTL_IOCTL_SUBSCRIBE_EVENTS == 0xC004_5516);

    assert!(SNDRV_PCM_IOCTL_HW_REFINE == 0xC260_4110);
    assert!(SNDRV_PCM_IOCTL_HW_PARAMS == 0xC260_4111);
    assert!(SNDRV_PCM_IOCTL_SW_PARAMS == 0xC088_4113);
    assert!(SNDRV_PCM_IOCTL_PREPARE == 0x0000_4140);
    assert!(SNDRV_PCM_IOCTL_START == 0x0000_4142);
    assert!(SNDRV_PCM_IOCTL_DROP == 0x0000_4143);
    assert!(SNDRV_PCM_IOCTL_RESUME == 0x0000_4147);
    assert!(SNDRV_PCM_IOCTL_READI_FRAMES == 0x8018_4151);
};

// --- Pure cross-platform mapping & discovery helpers ---

/// Map an attenuation `db <= 0.0` onto a dynamically queried ALSA control `[min, max]`
/// using `amp_step_db`, rounding attenuation steps UP (`.ceil()`) so non-integral dB
/// targets always round toward MORE attenuation (never louder than requested).
///
/// Uses `i128`/`u128` span arithmetic to avoid `i64` overflow on wide `INTEGER64` ranges.
/// Positive `db` values are clamped to `0.0 dB` (`max`); non-finite `db` or invalid
/// `amp_step_db` fail closed to `min`.
pub fn db_to_ctl_raw(db: f64, min: i64, max: i64, amp_step_db: f64) -> i64 {
    if min >= max || !db.is_finite() || !amp_step_db.is_finite() || amp_step_db <= 0.0 {
        return min;
    }
    let clamped_db = db.min(0.0);
    let attenuation_db = -clamped_db;
    let steps_f = (attenuation_db / amp_step_db).ceil();
    if !steps_f.is_finite() || steps_f < 0.0 {
        return min;
    }
    let span: u128 = ((max as i128) - (min as i128)) as u128;
    if steps_f >= span as f64 {
        return min;
    }
    let steps = steps_f as u128;
    let raw = (max as i128) - (steps as i128);
    raw.clamp(min as i128, max as i128) as i64
}

/// Single gain-write ceiling calculation enforcing `max_gain_db` unconditionally.
///
/// Whatever target is supplied to the gain-write point:
/// - Any non-finite target (`NaN`, `+inf`, `-inf`) clamps to `safe_gain_db`.
/// - Any finite target above `max_gain_db` clamps to `max_gain_db`.
/// - Attenuation steps always round up (toward more attenuation).
/// - The returned raw register value NEVER exceeds `db_to_ctl_raw(max_gain_db, ...)`.
pub fn resolve_gain_write_raw(
    target_db: f64,
    safe_gain_db: f64,
    max_gain_db: f64,
    min: i64,
    max: i64,
    amp_step_db: f64,
) -> i64 {
    if min >= max
        || !safe_gain_db.is_finite()
        || !max_gain_db.is_finite()
        || !amp_step_db.is_finite()
        || amp_step_db <= 0.0
        || max_gain_db > 0.0
        || safe_gain_db >= max_gain_db
    {
        return min;
    }
    let ceiling_db = max_gain_db.min(0.0);
    let safe_db = safe_gain_db.min(ceiling_db);
    let effective_db = if target_db.is_finite() {
        target_db.min(ceiling_db)
    } else {
        safe_db
    };
    let ceiling_raw = db_to_ctl_raw(ceiling_db, min, max, amp_step_db);
    let raw = db_to_ctl_raw(effective_db, min, max, amp_step_db);
    raw.min(ceiling_raw).clamp(min, max)
}

/// Verify that a control's `[min, max]` range can represent at least `safe_gain_db` of attenuation.
pub fn verify_safe_gain_representable(
    min: i64,
    max: i64,
    safe_gain_db: f64,
    amp_step_db: f64,
) -> Result<(), String> {
    if min >= max {
        return Err(format!("control range {min}..={max} is empty or inverted"));
    }
    if !safe_gain_db.is_finite() || safe_gain_db > -6.0 {
        return Err(format!("safe_gain_db {safe_gain_db} is invalid"));
    }
    if !amp_step_db.is_finite() || amp_step_db <= 0.0 {
        return Err(format!("amp_step_db {amp_step_db} is invalid"));
    }
    let span = ((max as i128) - (min as i128)) as f64;
    let span_db = span * amp_step_db;
    if !span_db.is_finite() || span_db + 1e-9 < safe_gain_db.abs() {
        return Err(format!(
            "control range {min}..={max} ({span_db:.2} dB span) cannot represent safe_gain_db ({safe_gain_db:.2} dB)"
        ));
    }
    Ok(())
}

/// Validate exact ALSA control slot count without silent clamping.
pub fn validate_ctl_slot_count(elem_type: i32, count: u32, name: &str) -> Result<usize, String> {
    let max_slots = match elem_type {
        SNDRV_CTL_ELEM_TYPE_INTEGER | SNDRV_CTL_ELEM_TYPE_BOOLEAN => 128,
        SNDRV_CTL_ELEM_TYPE_INTEGER64 => 64,
        other => {
            return Err(format!("control '{name}' has unsupported type {other}"));
        }
    };
    let c = count as usize;
    if c == 0 || c > max_slots {
        return Err(format!(
            "control '{name}' reported unsupported slot count {count} (expected 1..={max_slots})"
        ));
    }
    Ok(c)
}

/// Select the integer representation of `unlock_magic` matching the control's `[min, max]`,
/// rejecting out-of-range values cleanly.
pub fn unlock_magic_for_range(unlock_magic: u32, min: i64, max: i64) -> Result<i64, String> {
    if min > max {
        return Err(format!("unlock control has inverted range {min}..={max}"));
    }
    let unsigned_val = i64::from(unlock_magic);
    if unsigned_val >= min && unsigned_val <= max {
        return Ok(unsigned_val);
    }
    let signed_val = i64::from(unlock_magic as i32);
    if signed_val >= min && signed_val <= max {
        return Ok(signed_val);
    }
    Err(format!(
        "unlock_magic {unlock_magic} does not fit control range {min}..={max}"
    ))
}

/// Interpret a raw `activity_control` value into `0` (idle) or an active sample rate.
///
/// Boolean controls treat any `raw > 0` as active at `default_sample_rate`.
/// Integer controls require `raw == 0` (idle) or a valid sample rate in `8000..=192000`.
pub fn decode_activity_rate(
    elem_type: i32,
    raw: i64,
    default_sample_rate: u32,
) -> Result<u32, String> {
    if raw <= 0 {
        return Ok(0);
    }
    if elem_type == SNDRV_CTL_ELEM_TYPE_BOOLEAN {
        return Ok(default_sample_rate);
    }
    if (8_000..=192_000).contains(&raw) {
        Ok(raw as u32)
    } else {
        Err(format!(
            "activity control reported unsupported integer rate {raw}"
        ))
    }
}

/// Parse a Linux `hwmon` `temp1_input` millidegree Celsius string into deg C.
pub fn parse_hwmon_millicelsius(text: &str) -> Option<f64> {
    let mc: f64 = text.trim().parse().ok()?;
    if !mc.is_finite() {
        return None;
    }
    let c = mc / 1000.0;
    // Filter out amplifier shutdown sentinels and impossible values.
    if (-40.0..150.0).contains(&c) {
        Some(c)
    } else {
        None
    }
}

/// Discover the unique ALSA card whose `id` matches `card_id_match` exactly.
///
/// Refuses substring matches and refuses ambiguous duplicate card IDs.
pub fn find_alsa_card_in(sound_sysfs_root: &Path, card_id_match: &str) -> Result<u32, String> {
    if card_id_match.is_empty() {
        return Err("card_id_match must not be empty".to_string());
    }
    let entries = fs::read_dir(sound_sysfs_root)
        .map_err(|e| format!("failed to list {}: {e}", sound_sysfs_root.display()))?;
    let mut cards: Vec<(u32, PathBuf)> = Vec::new();
    for entry in entries.flatten() {
        let name = entry.file_name();
        let Some(name_str) = name.to_str() else {
            continue;
        };
        if let Some(num_str) = name_str.strip_prefix("card") {
            if let Ok(idx) = num_str.parse::<u32>() {
                cards.push((idx, entry.path().join("id")));
            }
        }
    }
    cards.sort_by_key(|(idx, _)| *idx);

    let mut matched: Vec<u32> = Vec::new();
    for (idx, id_path) in cards {
        if let Ok(id_raw) = fs::read_to_string(&id_path) {
            if id_raw.trim() == card_id_match {
                matched.push(idx);
            }
        }
    }
    match matched.as_slice() {
        [] => Err(format!(
            "no ALSA card with exact id '{card_id_match}' found in {}",
            sound_sysfs_root.display()
        )),
        [idx] => Ok(*idx),
        many => Err(format!(
            "ambiguous ALSA card match for '{card_id_match}': cards {many:?}"
        )),
    }
}

/// Discover read-only `/sys/class/hwmon/hwmon*/temp1_input` files matching `hwmon_name`.
pub fn discover_hwmon_temp_paths(hwmon_root: &Path, hwmon_name: &str) -> Vec<PathBuf> {
    let mut paths = Vec::new();
    let Ok(entries) = fs::read_dir(hwmon_root) else {
        return paths;
    };
    for entry in entries.flatten() {
        let dir = entry.path();
        let Ok(name) = fs::read_to_string(dir.join("name")) else {
            continue;
        };
        if name.trim() == hwmon_name {
            let temp_path = dir.join("temp1_input");
            if temp_path.is_file() {
                paths.push(temp_path);
            }
        }
    }
    paths.sort();
    paths
}

/// Read the highest valid ambient/die temperature (deg C) across discovered hwmon paths.
pub fn read_hwmon_max_temp_c(paths: &[PathBuf]) -> Option<f64> {
    let mut max_c: Option<f64> = None;
    for path in paths {
        if let Ok(text) = fs::read_to_string(path) {
            if let Some(c) = parse_hwmon_millicelsius(&text) {
                max_c = Some(max_c.map_or(c, |m| m.max(c)));
            }
        }
    }
    max_c
}

/// Per-driver ALSA volume control descriptor with exact raw write cache.
#[derive(Clone, Copy)]
pub struct VolumeControl {
    pub id: SndCtlElemId,
    pub elem_type: i32,
    pub count: usize,
    pub min: i64,
    pub max: i64,
    pub last_written_raw: Option<i64>,
}

/// Single gain-write point across all volume controls.
///
/// - Enforces `max_gain_db` ceiling and non-finite -> `safe_gain_db` via `resolve_gain_write_raw`.
/// - Populates ALL `0..ctl.count` slots explicitly with zero preceding `ELEM_READ`.
/// - Attempts EVERY control even if an earlier control fails, collecting all errors.
/// - Caches the exact raw `i64` written per control and invalidates any failed control's cache.
pub fn apply_gain_to_controls<F>(
    controls: &mut [VolumeControl],
    target_db: f64,
    safe_gain_db: f64,
    max_gain_db: f64,
    amp_step_db: f64,
    force: bool,
    mut write_ctl: F,
) -> Result<(), String>
where
    F: FnMut(&VolumeControl, &SndCtlElemValue) -> Result<(), String>,
{
    let mut errors: Vec<String> = Vec::new();
    for ctl in controls.iter_mut() {
        let raw = resolve_gain_write_raw(
            target_db,
            safe_gain_db,
            max_gain_db,
            ctl.min,
            ctl.max,
            amp_step_db,
        );
        if !force && ctl.last_written_raw == Some(raw) {
            continue;
        }
        let mut val = SndCtlElemValue {
            id: ctl.id,
            ..SndCtlElemValue::default()
        };
        for slot in 0..ctl.count {
            val.set_int_slot(ctl.elem_type, slot, raw);
        }
        match write_ctl(ctl, &val) {
            Ok(()) => {
                ctl.last_written_raw = Some(raw);
            }
            Err(err) => {
                ctl.last_written_raw = None;
                errors.push(err);
            }
        }
    }
    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors.join("; "))
    }
}

// --- Real Linux ALSA Control & PCM Capture Implementation ---

#[cfg(target_os = "linux")]
pub mod linux {
    use std::collections::HashSet;
    use std::ffi::{c_int, c_short, c_ulong, c_void};
    use std::fs::{File, OpenOptions};
    use std::io;
    use std::os::fd::AsRawFd;
    use std::os::unix::fs::OpenOptionsExt;
    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::time::{Duration, Instant};

    use crate::profiles::SpeakerProfile;
    use crate::safety::SafetyEngine;
    use crate::{
        run_active_session_loop, CaptureOpenError, SessionEvent, SessionExit, SessionOps,
    };

    use super::{
        apply_gain_to_controls, decode_activity_rate, discover_hwmon_temp_paths, find_alsa_card_in,
        read_hwmon_max_temp_c, unlock_magic_for_range, validate_ctl_slot_count,
        verify_safe_gain_representable, SndCtlElemId, SndCtlElemInfo, SndCtlElemList,
        SndCtlElemValue, SndCtlEvent, SndInterval, SndPcmHwParams, SndPcmSwParams, SndXferi,
        VolumeControl, HW_PARAM_INTERVAL_BUFFER_SIZE, HW_PARAM_INTERVAL_PERIODS,
        HW_PARAM_INTERVAL_PERIOD_SIZE, SNDRV_CTL_IOCTL_ELEM_INFO, SNDRV_CTL_IOCTL_ELEM_LIST,
        SNDRV_CTL_IOCTL_ELEM_LOCK, SNDRV_CTL_IOCTL_ELEM_READ, SNDRV_CTL_IOCTL_ELEM_UNLOCK,
        SNDRV_CTL_IOCTL_ELEM_WRITE, SNDRV_CTL_IOCTL_SUBSCRIBE_EVENTS, SNDRV_PCM_FORMAT_S16_LE,
        SNDRV_PCM_FORMAT_S32_LE, SNDRV_PCM_IOCTL_DROP, SNDRV_PCM_IOCTL_HW_PARAMS,
        SNDRV_PCM_IOCTL_HW_REFINE, SNDRV_PCM_IOCTL_PREPARE, SNDRV_PCM_IOCTL_READI_FRAMES,
        SNDRV_PCM_IOCTL_RESUME, SNDRV_PCM_IOCTL_START, SNDRV_PCM_IOCTL_SW_PARAMS,
    };

    const MAX_CTL_ELEMENTS: u32 = 4096;
    const MAX_EVENTS_PER_DRAIN: usize = 64;
    const IDLE_POLL_MS: c_int = 1000;
    const SIGINT: c_int = 2;
    const SIGTERM: c_int = 15;
    const EINTR: i32 = 4;
    const EAGAIN: i32 = 11;
    const EPIPE: i32 = 32;
    const ENOSYS: i32 = 38;
    const ESTRPIPE: i32 = 86;
    const POLLIN: c_short = 0x0001;
    const POLLERR: c_short = 0x0008;
    const POLLHUP: c_short = 0x0010;
    const POLLNVAL: c_short = 0x0020;
    const O_NONBLOCK_LINUX: i32 = 0o4000;
    const O_CLOEXEC_LINUX: i32 = 0o2_000_000;

    #[cfg(target_arch = "x86_64")]
    const O_NOFOLLOW_LINUX: i32 = 0o400_000;
    #[cfg(target_arch = "aarch64")]
    const O_NOFOLLOW_LINUX: i32 = 0o100_000;
    #[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
    const O_NOFOLLOW_LINUX: i32 = 0o400_000;

    #[repr(C)]
    struct PollFd {
        fd: c_int,
        events: c_short,
        revents: c_short,
    }

    #[repr(C)]
    struct SigSet {
        val: [c_ulong; 16],
    }

    // Matches glibc `struct sigaction` on Linux LP64 (x86_64 and aarch64).
    #[repr(C)]
    struct SigAction {
        sa_handler: usize,
        sa_mask: SigSet,
        sa_flags: c_int,
        _pad: c_int,
        sa_restorer: usize,
    }

    #[cfg(target_pointer_width = "64")]
    const _: () = {
        assert!(std::mem::size_of::<SigAction>() == 152);
        assert!(std::mem::offset_of!(SigAction, sa_handler) == 0);
        assert!(std::mem::offset_of!(SigAction, sa_mask) == 8);
        assert!(std::mem::offset_of!(SigAction, sa_flags) == 136);
        assert!(std::mem::offset_of!(SigAction, sa_restorer) == 144);
    };

    extern "C" {
        fn ioctl(fd: c_int, request: c_ulong, ...) -> c_int;
        fn poll(fds: *mut PollFd, nfds: c_ulong, timeout: c_int) -> c_int;
        fn read(fd: c_int, buf: *mut c_void, count: usize) -> isize;
        fn sigaction(sig: c_int, act: *const SigAction, oldact: *mut SigAction) -> c_int;
    }

    static STOP_REQUESTED: AtomicBool = AtomicBool::new(false);

    extern "C" fn handle_stop_signal(_sig: c_int) {
        STOP_REQUESTED.store(true, Ordering::SeqCst);
    }

    fn install_signal_handlers() -> Result<(), String> {
        STOP_REQUESTED.store(false, Ordering::SeqCst);
        let act = SigAction {
            sa_handler: handle_stop_signal as *const () as usize,
            sa_mask: SigSet { val: [0; 16] },
            sa_flags: 0, // No SA_RESTART: blocking poll returns EINTR immediately.
            _pad: 0,
            sa_restorer: 0,
        };
        // SAFETY: `act` matches glibc LP64 `struct sigaction` (verified by const assertions
        // above) and `handle_stop_signal` performs only an async-signal-safe atomic store.
        unsafe {
            if sigaction(SIGINT, &act, std::ptr::null_mut()) < 0 {
                return Err(format!(
                    "failed to register SIGINT handler: {}",
                    io::Error::last_os_error()
                ));
            }
            if sigaction(SIGTERM, &act, std::ptr::null_mut()) < 0 {
                return Err(format!(
                    "failed to register SIGTERM handler: {}",
                    io::Error::last_os_error()
                ));
            }
        }
        Ok(())
    }

    fn ioctl_ptr_once<T>(fd: c_int, req: u32, arg: *mut T) -> io::Result<()> {
        // SAFETY: `fd` is an open ALSA device descriptor and `arg` points to a valid
        // `#[repr(C)]` kernel UAPI struct matching the ioctl request code `req`.
        let rc = unsafe { ioctl(fd, c_ulong::from(req), arg as *mut c_void) };
        if rc < 0 {
            Err(io::Error::last_os_error())
        } else {
            Ok(())
        }
    }

    /// Invoke a pointer ioctl, retrying `EINTR` so signals never abort protective control writes.
    fn ioctl_ptr<T>(fd: c_int, req: u32, arg: *mut T) -> io::Result<()> {
        loop {
            match ioctl_ptr_once(fd, req, arg) {
                Err(e) if e.raw_os_error() == Some(EINTR) => continue,
                other => return other,
            }
        }
    }

    /// Invoke an `_IO` ioctl with explicit null pointer argument (matching glibc `va_arg`),
    /// retrying `EINTR`.
    fn ioctl_none(fd: c_int, req: u32) -> io::Result<()> {
        loop {
            // SAFETY: `fd` is an open ALSA PCM descriptor and `req` is an `_IO` command;
            // passing `null_mut::<c_void>()` satisfies glibc's variadic `va_arg(ap, void *)`.
            let rc = unsafe { ioctl(fd, c_ulong::from(req), std::ptr::null_mut::<c_void>()) };
            if rc < 0 {
                let err = io::Error::last_os_error();
                if err.raw_os_error() == Some(EINTR) {
                    continue;
                }
                return Err(err);
            }
            return Ok(());
        }
    }

    fn find_unique_elem(
        elems: &[SndCtlElemId],
        name: &str,
        card_index: u32,
        role: &str,
    ) -> Result<SndCtlElemId, String> {
        let mut matches = elems.iter().copied().filter(|id| id.name_str() == name);
        let Some(first) = matches.next() else {
            return Err(format!(
                "required {role} control '{name}' missing on card {card_index}"
            ));
        };
        if matches.next().is_some() {
            return Err(format!(
                "ambiguous {role} control '{name}' on card {card_index}: multiple matching elements"
            ));
        }
        Ok(first)
    }

    #[derive(Clone, Copy)]
    struct ActivityControl {
        id: SndCtlElemId,
        elem_type: i32,
    }

    struct AlsaControlGuard {
        file: File,
        unlock_name: String,
        unlock_id: SndCtlElemId,
        unlock_type: i32,
        unlock_magic: i64,
        unlock_accepts_zero: bool,
        activity_ctl: Option<ActivityControl>,
        volume_controls: Vec<VolumeControl>,
        locked_ids: Vec<SndCtlElemId>,
        safe_gain_db: f64,
        max_gain_db: f64,
        amp_step_db: f64,
        shutdown_done: bool,
    }

    impl AlsaControlGuard {
        fn open(card_index: u32, profile: &SpeakerProfile) -> Result<Self, String> {
            let dev_path = format!("/dev/snd/controlC{card_index}");
            let file = OpenOptions::new()
                .read(true)
                .write(true)
                .custom_flags(O_NOFOLLOW_LINUX | O_NONBLOCK_LINUX | O_CLOEXEC_LINUX)
                .open(&dev_path)
                .map_err(|e| format!("failed to open {dev_path}: {e}"))?;
            let fd = file.as_raw_fd();

            // Enumerate all control elements on this card.
            let mut list = SndCtlElemList::default();
            ioctl_ptr(fd, SNDRV_CTL_IOCTL_ELEM_LIST, &mut list)
                .map_err(|e| format!("SNDRV_CTL_IOCTL_ELEM_LIST count failed: {e}"))?;
            if list.count == 0 || list.count > MAX_CTL_ELEMENTS {
                return Err(format!("unexpected ALSA control count {}", list.count));
            }
            let mut elems = vec![SndCtlElemId::default(); list.count as usize];
            list.offset = 0;
            list.space = list.count;
            list.pids = elems.as_mut_ptr();
            ioctl_ptr(fd, SNDRV_CTL_IOCTL_ELEM_LIST, &mut list)
                .map_err(|e| format!("SNDRV_CTL_IOCTL_ELEM_LIST fetch failed: {e}"))?;
            let used = (list.used as usize).min(elems.len());
            elems.truncate(used);

            let guard_cfg = &profile.kernel_guard;
            let mut used_numids: HashSet<u32> = HashSet::new();

            // Verify configured unlock control resolves uniquely.
            let unlock_id =
                find_unique_elem(&elems, &guard_cfg.unlock_control, card_index, "unlock")?;
            used_numids.insert(unlock_id.numid);

            // Resolve optional activity control uniquely (read-only status, never locked).
            let activity_ctl = match guard_cfg.activity_control.as_deref() {
                Some(name) => {
                    let id = find_unique_elem(&elems, name, card_index, "activity")?;
                    if !used_numids.insert(id.numid) {
                        return Err(format!(
                            "activity control '{name}' shares numid {} with another role",
                            id.numid
                        ));
                    }
                    let info = Self::query_info(fd, id)?;
                    let slots = validate_ctl_slot_count(info.elem_type, info.count, name)?;
                    if slots != 1 {
                        return Err(format!(
                            "activity control '{name}' must be scalar (count=1, got {slots})"
                        ));
                    }
                    Some(ActivityControl {
                        id,
                        elem_type: info.elem_type,
                    })
                }
                None => None,
            };

            // Resolve every driver's mixer volume control uniquely before locking anything.
            let mut driver_ids: Vec<SndCtlElemId> = Vec::with_capacity(profile.drivers.len());
            for drv in &profile.drivers {
                let id = find_unique_elem(
                    &elems,
                    &drv.mixer_volume_control,
                    card_index,
                    &format!("driver '{}' mixer volume", drv.name),
                )?;
                if !used_numids.insert(id.numid) {
                    return Err(format!(
                        "mixer volume control '{}' for driver '{}' shares numid {} with another role",
                        drv.mixer_volume_control, drv.name, id.numid
                    ));
                }
                driver_ids.push(id);
            }

            // Query unlock control metadata and verify scalar count + magic range.
            let unlock_info = Self::query_info(fd, unlock_id)?;
            let unlock_slots = validate_ctl_slot_count(
                unlock_info.elem_type,
                unlock_info.count,
                &guard_cfg.unlock_control,
            )?;
            if unlock_slots != 1 {
                return Err(format!(
                    "unlock control '{}' must be scalar (count=1, got {unlock_slots})",
                    guard_cfg.unlock_control
                ));
            }
            let (u_min, u_max, _) = unlock_info.integer_range().ok_or_else(|| {
                format!(
                    "unlock control '{}' has unsupported type {}",
                    guard_cfg.unlock_control, unlock_info.elem_type
                )
            })?;
            let unlock_magic = unlock_magic_for_range(guard_cfg.unlock_magic, u_min, u_max)?;
            let unlock_accepts_zero = u_min <= 0 && 0 <= u_max;

            let mut guard = Self {
                file,
                unlock_name: guard_cfg.unlock_control.clone(),
                unlock_id,
                unlock_type: unlock_info.elem_type,
                unlock_magic,
                unlock_accepts_zero,
                activity_ctl,
                volume_controls: Vec::with_capacity(driver_ids.len()),
                locked_ids: Vec::new(),
                safe_gain_db: profile.safe_gain_db.min(profile.max_gain_db),
                max_gain_db: profile.max_gain_db.min(0.0),
                amp_step_db: profile.amp_step_db,
                shutdown_done: false,
            };

            // Lock unlock_control and every driver volume control.
            guard.lock_id(unlock_id)?;
            for &id in &driver_ids {
                guard.lock_id(id)?;
            }

            // Populate initial volume control descriptors (ranges are refreshed and verified
            // for full representability after unlock).
            for id in driver_ids {
                let info = Self::query_info(guard.file.as_raw_fd(), id)?;
                let (min, max, _) = info.integer_range().ok_or_else(|| {
                    format!(
                        "volume control '{}' has unsupported type {}",
                        id.name_str(),
                        info.elem_type
                    )
                })?;
                if min > max {
                    return Err(format!(
                        "volume control '{}' reported inverted range {min}..={max}",
                        id.name_str()
                    ));
                }
                let count = validate_ctl_slot_count(info.elem_type, info.count, id.name_str())?;
                guard.volume_controls.push(VolumeControl {
                    id,
                    elem_type: info.elem_type,
                    count,
                    min,
                    max,
                    last_written_raw: None,
                });
            }

            // Subscribe to ALSA control events so IDLE/ACTIVE transitions wake poll() immediately.
            let mut subscribe: c_int = 1;
            ioctl_ptr(
                guard.file.as_raw_fd(),
                SNDRV_CTL_IOCTL_SUBSCRIBE_EVENTS,
                &mut subscribe,
            )
            .map_err(|e| format!("SNDRV_CTL_IOCTL_SUBSCRIBE_EVENTS failed: {e}"))?;

            Ok(guard)
        }

        fn raw_fd(&self) -> c_int {
            self.file.as_raw_fd()
        }

        fn has_activity_control(&self) -> bool {
            self.activity_ctl.is_some()
        }

        /// Drain up to `MAX_EVENTS_PER_DRAIN` queued `SndCtlEvent` records from the non-blocking
        /// control fd, checking `STOP_REQUESTED` and distinguishing `EAGAIN`/`EINTR` from fatal errors.
        fn drain_events(&self) -> Result<(), String> {
            let mut ev = SndCtlEvent {
                event_type: 0,
                elem: super::SndCtlEventElem {
                    mask: 0,
                    id: SndCtlElemId::default(),
                },
            };
            let fd = self.file.as_raw_fd();
            for _ in 0..MAX_EVENTS_PER_DRAIN {
                if STOP_REQUESTED.load(Ordering::SeqCst) {
                    return Ok(());
                }
                // SAFETY: `fd` is open with `O_NONBLOCK` and `ev` is sized for one `SndCtlEvent`.
                let rc = unsafe {
                    read(
                        fd,
                        (&mut ev as *mut SndCtlEvent) as *mut c_void,
                        std::mem::size_of::<SndCtlEvent>(),
                    )
                };
                if rc > 0 {
                    continue;
                }
                if rc == 0 {
                    return Err("ALSA control event stream closed (EOF)".to_string());
                }
                let err = io::Error::last_os_error();
                match err.raw_os_error() {
                    Some(EAGAIN) => return Ok(()),
                    Some(EINTR) => {
                        if STOP_REQUESTED.load(Ordering::SeqCst) {
                            return Ok(());
                        }
                        continue;
                    }
                    _ => {
                        return Err(format!("ALSA control event read failed: {err}"));
                    }
                }
            }
            Ok(())
        }

        /// Read `activity_control` if configured. Returns `Ok(None)` when no activity control
        /// is configured, `Ok(Some(0))` when idle, or `Ok(Some(rate_hz))` when active.
        fn read_activity_rate(&self, default_sample_rate: u32) -> Result<Option<u32>, String> {
            let Some(act) = self.activity_ctl else {
                return Ok(None);
            };
            let mut val = SndCtlElemValue {
                id: act.id,
                ..SndCtlElemValue::default()
            };
            ioctl_ptr(self.file.as_raw_fd(), SNDRV_CTL_IOCTL_ELEM_READ, &mut val).map_err(|e| {
                format!(
                    "SNDRV_CTL_IOCTL_ELEM_READ '{}' failed: {e}",
                    act.id.name_str()
                )
            })?;
            let raw = val.get_int_slot(act.elem_type, 0);
            let rate = decode_activity_rate(act.elem_type, raw, default_sample_rate)?;
            Ok(Some(rate))
        }

        /// Re-query `[min, max]` for every driver volume control after unlocking and verify
        /// that every control's range can represent `safe_gain_db`.
        fn refresh_volume_ranges(&mut self) -> Result<(), String> {
            let fd = self.file.as_raw_fd();
            for ctl in &mut self.volume_controls {
                let info = Self::query_info(fd, ctl.id)?;
                let (min, max, _) = info.integer_range().ok_or_else(|| {
                    format!(
                        "volume control '{}' has unsupported type {}",
                        ctl.id.name_str(),
                        info.elem_type
                    )
                })?;
                verify_safe_gain_representable(min, max, self.safe_gain_db, self.amp_step_db)
                    .map_err(|e| format!("volume control '{}': {e}", ctl.id.name_str()))?;
                let count = validate_ctl_slot_count(info.elem_type, info.count, ctl.id.name_str())?;
                ctl.elem_type = info.elem_type;
                ctl.count = count;
                ctl.min = min;
                ctl.max = max;
                ctl.last_written_raw = None;
            }
            Ok(())
        }

        fn query_info(fd: c_int, id: SndCtlElemId) -> Result<SndCtlElemInfo, String> {
            let mut info = SndCtlElemInfo {
                id,
                ..SndCtlElemInfo::default()
            };
            ioctl_ptr(fd, SNDRV_CTL_IOCTL_ELEM_INFO, &mut info).map_err(|e| {
                format!("SNDRV_CTL_IOCTL_ELEM_INFO '{}' failed: {e}", id.name_str())
            })?;
            Ok(info)
        }

        fn lock_id(&mut self, mut id: SndCtlElemId) -> Result<(), String> {
            ioctl_ptr(self.file.as_raw_fd(), SNDRV_CTL_IOCTL_ELEM_LOCK, &mut id).map_err(|e| {
                format!("SNDRV_CTL_IOCTL_ELEM_LOCK '{}' failed: {e}", id.name_str())
            })?;
            self.locked_ids.push(id);
            Ok(())
        }

        fn ping_unlock(&self) -> Result<(), String> {
            if STOP_REQUESTED.load(Ordering::SeqCst) {
                return Err("refusing unlock renewal after stop request".to_string());
            }
            let mut val = SndCtlElemValue {
                id: self.unlock_id,
                ..SndCtlElemValue::default()
            };
            val.set_int_slot(self.unlock_type, 0, self.unlock_magic);
            ioctl_ptr(self.file.as_raw_fd(), SNDRV_CTL_IOCTL_ELEM_WRITE, &mut val)
                .map_err(|e| format!("failed to ping '{}': {e}", self.unlock_name))
        }

        fn clear_cached_gain(&mut self) {
            for ctl in &mut self.volume_controls {
                ctl.last_written_raw = None;
            }
        }

        /// Write safe attenuation to all volume controls while the kernel lock is still engaged.
        fn apply_locked_safe_ceiling(&mut self) -> Result<(), String> {
            self.clear_cached_gain();
            self.apply_gain_db(self.safe_gain_db, true)
        }

        /// Single gain-write point enforcing `max_gain_db`, non-finite -> `safe_gain_db`,
        /// full slot population, complete iteration across all controls, and raw `i64` caching.
        fn apply_gain_db(&mut self, gain_db: f64, force: bool) -> Result<(), String> {
            let fd = self.file.as_raw_fd();
            apply_gain_to_controls(
                &mut self.volume_controls,
                gain_db,
                self.safe_gain_db,
                self.max_gain_db,
                self.amp_step_db,
                force,
                |ctl, val| {
                    let mut payload = *val;
                    ioctl_ptr(fd, SNDRV_CTL_IOCTL_ELEM_WRITE, &mut payload).map_err(|e| {
                        format!(
                            "SNDRV_CTL_IOCTL_ELEM_WRITE '{}' failed: {e}",
                            ctl.id.name_str()
                        )
                    })
                },
            )
        }

        /// Strictly idempotent shutdown: clamp all controls once, best-effort revoke lease
        /// if `unlock_control` accepts `0`, and release element locks once.
        fn safe_shutdown(&mut self) {
            if self.shutdown_done {
                return;
            }
            self.shutdown_done = true;
            self.clear_cached_gain();
            if let Err(err) = self.apply_gain_db(self.safe_gain_db, true) {
                eprintln!("rouge-audio-dsp: shutdown clamp warning: {err}");
            }
            let fd = self.file.as_raw_fd();
            if self.unlock_accepts_zero {
                let mut revoke = SndCtlElemValue {
                    id: self.unlock_id,
                    ..SndCtlElemValue::default()
                };
                revoke.set_int_slot(self.unlock_type, 0, 0);
                let _ = ioctl_ptr(fd, SNDRV_CTL_IOCTL_ELEM_WRITE, &mut revoke);
            }
            for id in self.locked_ids.drain(..).rev() {
                let mut unlock_id = id;
                let _ = ioctl_ptr(fd, SNDRV_CTL_IOCTL_ELEM_UNLOCK, &mut unlock_id);
            }
        }
    }

    impl Drop for AlsaControlGuard {
        fn drop(&mut self) {
            self.safe_shutdown();
        }
    }

    enum SenseBuffer {
        S32(Vec<i32>),
        S16(Vec<i16>),
    }

    enum ReadOutcome {
        Frames,
        WouldBlock,
        Xrun,
        Suspended,
        Stopped,
    }

    struct AlsaSenseCapture {
        file: File,
        buffer: SenseBuffer,
        channels: usize,
        period_frames: usize,
    }

    impl AlsaSenseCapture {
        fn open(
            card_index: u32,
            pcm_device: u32,
            active_rate: u32,
            fallback_rate: u32,
            channels: usize,
            safety: &mut SafetyEngine,
        ) -> Result<Self, CaptureOpenError> {
            let dev_path = format!("/dev/snd/pcmC{card_index}D{pcm_device}c");
            let file = OpenOptions::new()
                .read(true)
                .write(true)
                .custom_flags(O_NOFOLLOW_LINUX | O_NONBLOCK_LINUX | O_CLOEXEC_LINUX)
                .open(&dev_path)
                .map_err(|e| {
                    CaptureOpenError::Transient(format!("failed to open sense PCM {dev_path}: {e}"))
                })?;
            let fd = file.as_raw_fd();

            let (chosen_rate, is_s32, hw) = match Self::negotiate_format(fd, active_rate, channels)
            {
                Ok((is_s32, hw)) => (active_rate, is_s32, hw),
                Err(first_err) if active_rate != fallback_rate => {
                    let (is_s32, hw) = Self::negotiate_format(fd, fallback_rate, channels)
                        .map_err(|fb_err| {
                            CaptureOpenError::Transient(format!(
                                "sense PCM rate {active_rate} failed ({first_err}); \
                                 fallback rate {fallback_rate} failed ({fb_err})"
                            ))
                        })?;
                    (fallback_rate, is_s32, hw)
                }
                Err(err) => return Err(CaptureOpenError::Transient(err)),
            };
            safety.set_sample_rate(chosen_rate);

            let period_frames =
                (hw.intervals[HW_PARAM_INTERVAL_PERIOD_SIZE].min as usize).clamp(32, 4096);
            let buffer_frames =
                (hw.intervals[HW_PARAM_INTERVAL_BUFFER_SIZE].min as usize).max(period_frames * 2);

            let mut sw = SndPcmSwParams::for_capture(period_frames, buffer_frames);
            ioctl_ptr(fd, SNDRV_PCM_IOCTL_SW_PARAMS, &mut sw)
                .map_err(|e| CaptureOpenError::Fatal(format!("SNDRV_PCM_IOCTL_SW_PARAMS failed: {e}")))?;
            ioctl_none(fd, SNDRV_PCM_IOCTL_PREPARE)
                .map_err(|e| CaptureOpenError::Fatal(format!("SNDRV_PCM_IOCTL_PREPARE failed: {e}")))?;
            ioctl_none(fd, SNDRV_PCM_IOCTL_START)
                .map_err(|e| CaptureOpenError::Fatal(format!("SNDRV_PCM_IOCTL_START failed: {e}")))?;

            let samples = period_frames * channels;
            let buffer = if is_s32 {
                SenseBuffer::S32(vec![0; samples])
            } else {
                SenseBuffer::S16(vec![0; samples])
            };
            Ok(Self {
                file,
                buffer,
                channels,
                period_frames,
            })
        }

        fn negotiate_format(
            fd: c_int,
            sample_rate: u32,
            channels: usize,
        ) -> Result<(bool, SndPcmHwParams), String> {
            match Self::configure_hw(fd, SNDRV_PCM_FORMAT_S32_LE, sample_rate, channels as u32) {
                Ok(hw) => Ok((true, hw)),
                Err(s32_err) => {
                    let hw = Self::configure_hw(
                        fd,
                        SNDRV_PCM_FORMAT_S16_LE,
                        sample_rate,
                        channels as u32,
                    )
                    .map_err(|s16_err| format!("S32_LE: {s32_err}; S16_LE: {s16_err}"))?;
                    Ok((false, hw))
                }
            }
        }

        fn raw_fd(&self) -> c_int {
            self.file.as_raw_fd()
        }

        /// Two-stage `HW_REFINE` (pin `PERIOD_SIZE`, refine again, then pin `PERIODS`),
        /// checking `min <= max` before every clamp.
        fn configure_hw(
            fd: c_int,
            pcm_format: usize,
            sample_rate: u32,
            channels: u32,
        ) -> Result<SndPcmHwParams, String> {
            let mut hw = SndPcmHwParams::for_capture_refine(pcm_format, sample_rate, channels);
            ioctl_ptr(fd, SNDRV_PCM_IOCTL_HW_REFINE, &mut hw)
                .map_err(|e| format!("SNDRV_PCM_IOCTL_HW_REFINE stage 1 failed: {e}"))?;

            let p_min = hw.intervals[HW_PARAM_INTERVAL_PERIOD_SIZE].min;
            let p_max = hw.intervals[HW_PARAM_INTERVAL_PERIOD_SIZE].max;
            if p_min > p_max {
                return Err(format!("invalid PERIOD_SIZE interval {p_min}..={p_max}"));
            }
            let target_period = 256u32.clamp(p_min, p_max);
            hw.intervals[HW_PARAM_INTERVAL_PERIOD_SIZE] =
                SndInterval::range(target_period, target_period);
            hw.rmask = u32::MAX;

            ioctl_ptr(fd, SNDRV_PCM_IOCTL_HW_REFINE, &mut hw)
                .map_err(|e| format!("SNDRV_PCM_IOCTL_HW_REFINE stage 2 failed: {e}"))?;

            let n_min = hw.intervals[HW_PARAM_INTERVAL_PERIODS].min;
            let n_max = hw.intervals[HW_PARAM_INTERVAL_PERIODS].max;
            if n_min > n_max {
                return Err(format!("invalid PERIODS interval {n_min}..={n_max}"));
            }
            let target_periods = 4u32.clamp(n_min, n_max);
            hw.intervals[HW_PARAM_INTERVAL_PERIODS] =
                SndInterval::range(target_periods, target_periods);
            hw.rmask = u32::MAX;

            ioctl_ptr(fd, SNDRV_PCM_IOCTL_HW_PARAMS, &mut hw)
                .map_err(|e| format!("SNDRV_PCM_IOCTL_HW_PARAMS failed: {e}"))?;
            Ok(hw)
        }

        fn recover_xrun(&self, attempt: u32) -> Result<(), String> {
            let backoff_ms = u64::from(attempt.clamp(1, 5)) * 10;
            if sleep_interruptible(Duration::from_millis(backoff_ms)) {
                return Err("stop requested during xrun recovery".to_string());
            }
            let fd = self.file.as_raw_fd();
            ioctl_none(fd, SNDRV_PCM_IOCTL_PREPARE)
                .map_err(|e| format!("sense PCM xrun PREPARE failed: {e}"))?;
            ioctl_none(fd, SNDRV_PCM_IOCTL_START)
                .map_err(|e| format!("sense PCM xrun START failed: {e}"))
        }

        /// Recover from `ESTRPIPE` suspend via `SNDRV_PCM_IOCTL_RESUME`, retrying `EAGAIN`
        /// briefly and falling back to `PREPARE` + `START` on `ENOSYS`.
        fn recover_suspend(&self) -> Result<bool, String> {
            let fd = self.file.as_raw_fd();
            for _ in 0..10 {
                if STOP_REQUESTED.load(Ordering::SeqCst) {
                    return Ok(false);
                }
                match ioctl_none(fd, SNDRV_PCM_IOCTL_RESUME) {
                    Ok(()) => return Ok(true),
                    Err(err) if err.raw_os_error() == Some(EAGAIN) => {
                        if sleep_interruptible(Duration::from_millis(50)) {
                            return Ok(false);
                        }
                        continue;
                    }
                    Err(err) if err.raw_os_error() == Some(ENOSYS) => {
                        ioctl_none(fd, SNDRV_PCM_IOCTL_PREPARE)
                            .map_err(|e| format!("sense PCM suspend PREPARE failed: {e}"))?;
                        ioctl_none(fd, SNDRV_PCM_IOCTL_START)
                            .map_err(|e| format!("sense PCM suspend START failed: {e}"))?;
                        return Ok(true);
                    }
                    Err(_) => return Ok(false),
                }
            }
            Ok(false)
        }

        /// Read one non-blocking period into `safety`, distinguishing `EAGAIN`, `EPIPE`, and `ESTRPIPE`.
        fn read_ready_period(&mut self, safety: &mut SafetyEngine) -> Result<ReadOutcome, String> {
            let fd = self.file.as_raw_fd();
            let frames = self.period_frames as u64;
            let buf_ptr = match &mut self.buffer {
                SenseBuffer::S32(v) => v.as_mut_ptr() as *mut c_void,
                SenseBuffer::S16(v) => v.as_mut_ptr() as *mut c_void,
            };
            let mut xfer = SndXferi {
                result: 0,
                buf: buf_ptr,
                frames,
            };
            loop {
                match ioctl_ptr_once(fd, SNDRV_PCM_IOCTL_READI_FRAMES, &mut xfer) {
                    Ok(()) => break,
                    Err(err) if err.raw_os_error() == Some(EINTR) => {
                        if STOP_REQUESTED.load(Ordering::SeqCst) {
                            return Ok(ReadOutcome::Stopped);
                        }
                        continue;
                    }
                    Err(err) if err.raw_os_error() == Some(EAGAIN) => {
                        return Ok(ReadOutcome::WouldBlock);
                    }
                    Err(err) if err.raw_os_error() == Some(EPIPE) => {
                        return Ok(ReadOutcome::Xrun);
                    }
                    Err(err) if err.raw_os_error() == Some(ESTRPIPE) => {
                        return Ok(ReadOutcome::Suspended);
                    }
                    Err(err) => {
                        return Err(format!("SNDRV_PCM_IOCTL_READI_FRAMES failed: {err}"));
                    }
                }
            }
            let got = (xfer.result.max(0) as usize).min(self.period_frames);
            if got == 0 {
                return Ok(ReadOutcome::WouldBlock);
            }
            let sample_count = got * self.channels;
            match &self.buffer {
                SenseBuffer::S32(v) => {
                    safety.process_sense_i32(&v[..sample_count]);
                }
                SenseBuffer::S16(v) => {
                    safety.process_sense_i16(&v[..sample_count]);
                }
            }
            Ok(ReadOutcome::Frames)
        }
    }

    impl Drop for AlsaSenseCapture {
        fn drop(&mut self) {
            let _ = ioctl_none(self.file.as_raw_fd(), SNDRV_PCM_IOCTL_DROP);
        }
    }

    fn sleep_interruptible(duration: Duration) -> bool {
        let start = Instant::now();
        while start.elapsed() < duration {
            if STOP_REQUESTED.load(Ordering::SeqCst) {
                return true;
            }
            let rem = duration.saturating_sub(start.elapsed());
            std::thread::sleep(rem.min(Duration::from_millis(10)));
        }
        STOP_REQUESTED.load(Ordering::SeqCst)
    }

    fn maybe_update_hwmon(
        hwmon_paths: &[PathBuf],
        safety: &mut SafetyEngine,
        last_hwmon: &mut Instant,
        hwmon_interval: Duration,
    ) {
        if hwmon_paths.is_empty() {
            return;
        }
        let now = Instant::now();
        if now.duration_since(*last_hwmon) >= hwmon_interval {
            let dt_s = now.duration_since(*last_hwmon).as_secs_f64();
            if let Some(die_c) = read_hwmon_max_temp_c(hwmon_paths) {
                safety.update_hwmon_die_temp(die_c, dt_s);
            }
            *last_hwmon = now;
        }
    }

    struct AlsaSessionAdapter<'a> {
        card_index: u32,
        active_rate: u32,
        profile: &'a SpeakerProfile,
        ctl: &'a mut AlsaControlGuard,
        capture: Option<AlsaSenseCapture>,
        hwmon_paths: &'a [PathBuf],
        last_hwmon: &'a mut Instant,
        capture_err_active: &'a mut bool,
        epoch: Instant,
    }

    impl<'a> SessionOps for AlsaSessionAdapter<'a> {
        fn stop_requested(&self) -> bool {
            STOP_REQUESTED.load(Ordering::SeqCst)
        }

        fn has_activity_control(&self) -> bool {
            self.ctl.has_activity_control()
        }

        fn apply_locked_safe_ceiling(&mut self) -> Result<(), String> {
            self.ctl.apply_locked_safe_ceiling()
        }

        fn start_capture(
            &mut self,
            active_rate: u32,
            safety: &mut SafetyEngine,
        ) -> Result<(), CaptureOpenError> {
            let cap = AlsaSenseCapture::open(
                self.card_index,
                self.profile.sense_pcm_device,
                active_rate,
                self.profile.sample_rate,
                self.profile.sense_channels,
                safety,
            )?;
            if *self.capture_err_active {
                eprintln!("rouge-audio-dsp: sense capture recovered");
                *self.capture_err_active = false;
            }
            self.capture = Some(cap);
            Ok(())
        }

        fn poll_once(
            &mut self,
            timeout_ms: u64,
            safety: &mut SafetyEngine,
        ) -> Result<SessionEvent, String> {
            let capture = self
                .capture
                .as_mut()
                .ok_or_else(|| "sense capture not started".to_string())?;
            let timeout = timeout_ms.min(i32::MAX as u64) as c_int;
            let mut pfds = [
                PollFd {
                    fd: capture.raw_fd(),
                    events: POLLIN,
                    revents: 0,
                },
                PollFd {
                    fd: self.ctl.raw_fd(),
                    events: POLLIN,
                    revents: 0,
                },
            ];
            // SAFETY: `pfds` is a valid 2-element array of `PollFd`.
            let prc = unsafe { poll(pfds.as_mut_ptr(), 2, timeout) };
            if STOP_REQUESTED.load(Ordering::SeqCst) {
                return Ok(SessionEvent::StopRequested);
            }
            if prc < 0 {
                let err = io::Error::last_os_error();
                if err.raw_os_error() == Some(EINTR) {
                    return Ok(SessionEvent::WouldBlock);
                }
                return Err(format!("ALSA poll failed: {err}"));
            }
            if prc == 0 {
                return Ok(SessionEvent::PollTimeout);
            }

            // Control events.
            if (pfds[1].revents & (POLLERR | POLLHUP | POLLNVAL)) != 0 {
                return Err(format!(
                    "ALSA control device error (revents=0x{:x})",
                    pfds[1].revents
                ));
            }
            if (pfds[1].revents & POLLIN) != 0 {
                self.ctl.drain_events()?;
                if let Some(rate) = self.ctl.read_activity_rate(self.profile.sample_rate)? {
                    if rate == 0 {
                        return Ok(SessionEvent::ConfirmedIdle);
                    }
                    if rate != self.active_rate {
                        return Ok(SessionEvent::RateChanged(rate));
                    }
                }
                // If capture also became ready in the same poll, proceed to read it below.
                if (pfds[0].revents & (POLLIN | POLLERR | POLLHUP | POLLNVAL)) == 0 {
                    return Ok(SessionEvent::ControlWakeup);
                }
            }

            // Sense PCM events: only treat POLLHUP | POLLNVAL as immediate fatal poll errors.
            // POLLERR accompanies XRUN (EPIPE) and SUSPEND (ESTRPIPE) and must reach read_ready_period().
            if (pfds[0].revents & (POLLHUP | POLLNVAL)) != 0 {
                return Err(format!(
                    "sense PCM device hangup/invalid (revents=0x{:x})",
                    pfds[0].revents
                ));
            }
            if (pfds[0].revents & (POLLIN | POLLERR)) != 0 {
                return match capture.read_ready_period(safety)? {
                    ReadOutcome::Frames => Ok(SessionEvent::Frames),
                    ReadOutcome::WouldBlock => Ok(SessionEvent::WouldBlock),
                    ReadOutcome::Xrun => Ok(SessionEvent::Xrun),
                    ReadOutcome::Suspended => Ok(SessionEvent::Suspended),
                    ReadOutcome::Stopped => Ok(SessionEvent::StopRequested),
                };
            }
            Ok(SessionEvent::WouldBlock)
        }

        fn apply_gain_db(&mut self, target_db: f64, force: bool) -> Result<(), String> {
            self.ctl.apply_gain_db(target_db, force)
        }

        fn invalidate_gain_cache(&mut self) {
            self.ctl.clear_cached_gain();
        }

        fn refresh_volume_ranges(&mut self) -> Result<(), String> {
            self.ctl.refresh_volume_ranges()
        }

        fn ping_unlock(&mut self) -> Result<(), String> {
            self.ctl.ping_unlock()
        }

        fn recover_xrun(&mut self, attempt: u32) -> Result<(), String> {
            let capture = self
                .capture
                .as_ref()
                .ok_or_else(|| "sense capture not started".to_string())?;
            capture.recover_xrun(attempt)
        }

        fn recover_suspend(&mut self) -> Result<bool, String> {
            let capture = self
                .capture
                .as_ref()
                .ok_or_else(|| "sense capture not started".to_string())?;
            capture.recover_suspend()
        }

        fn read_activity_rate(&mut self) -> Result<Option<u32>, String> {
            self.ctl.read_activity_rate(self.profile.sample_rate)
        }

        fn maybe_update_hwmon(&mut self, safety: &mut SafetyEngine) {
            maybe_update_hwmon(
                self.hwmon_paths,
                safety,
                self.last_hwmon,
                Duration::from_millis(500),
            );
        }

        fn now_ms(&self) -> u64 {
            self.epoch.elapsed().as_millis().min(u64::MAX as u128) as u64
        }
    }

    /// Run the real Linux ALSA IDLE <-> ACTIVE protection state machine.
    pub fn run_alsa_volume_lock_service(profile: &SpeakerProfile) -> Result<(), String> {
        profile.validate()?;
        install_signal_handlers()?;

        let card_index = find_alsa_card_in(Path::new("/sys/class/sound"), &profile.card_id_match)?;
        let hwmon_paths: Vec<PathBuf> = profile
            .amp_hwmon_name
            .as_deref()
            .map(|name| discover_hwmon_temp_paths(Path::new("/sys/class/hwmon"), name))
            .unwrap_or_default();

        let mut ctl = AlsaControlGuard::open(card_index, profile)?;
        let mut safety = SafetyEngine::new(profile);
        let hwmon_interval = Duration::from_millis(500);
        let mut last_hwmon = Instant::now();
        let mut pending_rate: Option<u32> = None;
        let mut capture_err_active = false;

        eprintln!(
            "rouge-audio-dsp: active profile={} guard={} card={} sense_pcm={}",
            profile.id,
            profile.kernel_guard.kind_str(),
            card_index,
            profile.sense_pcm_device
        );

        let run_result: Result<(), String> = loop {
            if STOP_REQUESTED.load(Ordering::SeqCst) {
                break Ok(());
            }

            // Determine active sample rate (via confirmed IDLE wait or nominal rate).
            let active_rate = if let Some(rate) = pending_rate.take() {
                rate
            } else if ctl.has_activity_control() {
                let mut last_confirmed_idle: Option<Instant> = None;
                let mut chosen_rate = 0u32;
                let idle_res: Result<(), String> = loop {
                    if STOP_REQUESTED.load(Ordering::SeqCst) {
                        break Ok(());
                    }
                    match ctl.read_activity_rate(profile.sample_rate) {
                        Ok(Some(rate)) if rate > 0 => {
                            chosen_rate = rate;
                            break Ok(());
                        }
                        Ok(Some(0)) => {
                            // Idle confirmed: credit passive cooling ONLY for elapsed time
                            // since the previous confirmed-idle observation.
                            let now = Instant::now();
                            if let Some(prev) = last_confirmed_idle {
                                let dt_s = now.duration_since(prev).as_secs_f64();
                                safety.cool_idle(dt_s);
                            }
                            last_confirmed_idle = Some(now);
                        }
                        Ok(_) => {
                            last_confirmed_idle = None;
                        }
                        Err(e) => break Err(e),
                    }

                    maybe_update_hwmon(&hwmon_paths, &mut safety, &mut last_hwmon, hwmon_interval);

                    // Keep sense PCM closed and do NOT ping unlock while idle.
                    let mut pfd = PollFd {
                        fd: ctl.raw_fd(),
                        events: POLLIN,
                        revents: 0,
                    };
                    // SAFETY: `pfd` points to a valid single `PollFd`.
                    let prc = unsafe { poll(&mut pfd, 1, IDLE_POLL_MS) };
                    if STOP_REQUESTED.load(Ordering::SeqCst) {
                        break Ok(());
                    }
                    if prc < 0 {
                        let err = io::Error::last_os_error();
                        if err.raw_os_error() != Some(EINTR) {
                            break Err(format!("ALSA control idle poll failed: {err}"));
                        }
                    } else if prc > 0 {
                        if (pfd.revents & (POLLERR | POLLHUP | POLLNVAL)) != 0 {
                            break Err(format!(
                                "ALSA control device error during idle (revents=0x{:x})",
                                pfd.revents
                            ));
                        }
                        if (pfd.revents & POLLIN) != 0 {
                            if let Err(e) = ctl.drain_events() {
                                break Err(e);
                            }
                        }
                    }
                };
                if let Err(e) = idle_res {
                    break Err(e);
                }
                if chosen_rate == 0 {
                    break Ok(());
                }
                chosen_rate
            } else {
                profile.sample_rate
            };

            if STOP_REQUESTED.load(Ordering::SeqCst) {
                break Ok(());
            }

            let mut adapter = AlsaSessionAdapter {
                card_index,
                active_rate,
                profile,
                ctl: &mut ctl,
                capture: None,
                hwmon_paths: &hwmon_paths,
                last_hwmon: &mut last_hwmon,
                capture_err_active: &mut capture_err_active,
                epoch: Instant::now(),
            };

            match run_active_session_loop(active_rate, profile, &mut adapter, &mut safety) {
                Ok(SessionExit::Stop) => break Ok(()),
                Ok(SessionExit::ReturnToIdle) => continue,
                Ok(SessionExit::ChangeRate(next_rate)) => {
                    pending_rate = Some(next_rate);
                    continue;
                }
                Ok(SessionExit::TransientBackoff) => {
                    drop(adapter);
                    let _ = ctl.apply_locked_safe_ceiling();
                    if sleep_interruptible(Duration::from_millis(150)) {
                        break Ok(());
                    }
                    continue;
                }
                Ok(SessionExit::TransientCaptureError(err)) => {
                    drop(adapter);
                    let _ = ctl.apply_locked_safe_ceiling();
                    if STOP_REQUESTED.load(Ordering::SeqCst) {
                        break Ok(());
                    }
                    // Log only on transition into failing state (not per 250 ms retry).
                    if !capture_err_active {
                        eprintln!("rouge-audio-dsp: transient capture error (clamped): {err}");
                        capture_err_active = true;
                    }
                    if sleep_interruptible(Duration::from_millis(250)) {
                        break Ok(());
                    }
                    continue;
                }
                Err(err) => {
                    drop(adapter);
                    let _ = ctl.apply_locked_safe_ceiling();
                    if STOP_REQUESTED.load(Ordering::SeqCst) {
                        break Ok(());
                    }
                    break Err(err);
                }
            }
        };

        // Always clamp to safe_gain_db, best-effort revoke lease, and unlock controls once.
        ctl.safe_shutdown();
        run_result
    }

    #[cfg(test)]
    mod tests {
        use super::super::SNDRV_CTL_ELEM_TYPE_INTEGER;
        use super::*;
        use std::io::Write;
        use std::os::fd::FromRawFd;

        extern "C" {
            fn pipe2(fds: *mut c_int, flags: c_int) -> c_int;
        }

        #[test]
        fn test_finding7_drain_events_is_bounded() {
            let mut fds = [-1 as c_int; 2];
            // SAFETY: `fds` is a valid 2-element array for Linux `pipe2`.
            let rc = unsafe { pipe2(fds.as_mut_ptr(), O_NONBLOCK_LINUX) };
            assert_eq!(rc, 0, "pipe2 failed");
            // SAFETY: `fds[0]` and `fds[1]` are freshly created valid pipe descriptors.
            let read_file = unsafe { File::from_raw_fd(fds[0]) };
            let mut write_file = unsafe { File::from_raw_fd(fds[1]) };

            // Write 80 whole SndCtlEvent records (80 * 72 = 5760 bytes < 64 KiB pipe buffer).
            let payload = vec![0u8; std::mem::size_of::<SndCtlEvent>() * 80];
            write_file.write_all(&payload).expect("write events");

            let guard = AlsaControlGuard {
                file: read_file,
                unlock_name: "test".to_string(),
                unlock_id: SndCtlElemId::default(),
                unlock_type: SNDRV_CTL_ELEM_TYPE_INTEGER,
                unlock_magic: 2,
                unlock_accepts_zero: false,
                activity_ctl: None,
                volume_controls: Vec::new(),
                locked_ids: Vec::new(),
                safe_gain_db: -24.0,
                max_gain_db: 0.0,
                amp_step_db: 0.5,
                shutdown_done: true,
            };

            guard.drain_events().expect("drain_events ok");

            // A bounded drain (max 64 events) must leave 16 events unread in the pipe.
            let mut probe = [0u8; std::mem::size_of::<SndCtlEvent>()];
            // SAFETY: `guard.file` is a valid non-blocking pipe read descriptor.
            let rem = unsafe {
                read(
                    guard.file.as_raw_fd(),
                    probe.as_mut_ptr() as *mut c_void,
                    probe.len(),
                )
            };
            assert!(
                rem > 0,
                "drain_events() must be bounded per call (left {rem} bytes after 80 events)"
            );
        }

        #[test]
        fn test_finding9_safe_shutdown_is_idempotent() {
            let mut fds = [-1 as c_int; 2];
            // SAFETY: `fds` is a valid 2-element array for Linux `pipe2`.
            let rc = unsafe { pipe2(fds.as_mut_ptr(), O_NONBLOCK_LINUX) };
            assert_eq!(rc, 0);
            // SAFETY: freshly created valid pipe descriptors.
            let read_file = unsafe { File::from_raw_fd(fds[0]) };
            let _write_file = unsafe { File::from_raw_fd(fds[1]) };

            let mut guard = AlsaControlGuard {
                file: read_file,
                unlock_name: "test".to_string(),
                unlock_id: SndCtlElemId::default(),
                unlock_type: SNDRV_CTL_ELEM_TYPE_INTEGER,
                unlock_magic: 2,
                unlock_accepts_zero: false,
                activity_ctl: None,
                volume_controls: Vec::new(),
                locked_ids: vec![SndCtlElemId::default()],
                safe_gain_db: -24.0,
                max_gain_db: 0.0,
                amp_step_db: 0.5,
                shutdown_done: false,
            };

            guard.safe_shutdown();
            assert!(guard.shutdown_done);
            assert!(guard.locked_ids.is_empty());
            // Re-adding a dummy id proves a second call is a complete no-op.
            guard.locked_ids.push(SndCtlElemId::default());
            guard.safe_shutdown();
            assert_eq!(guard.locked_ids.len(), 1);
            guard.locked_ids.clear();
        }
    }
}
