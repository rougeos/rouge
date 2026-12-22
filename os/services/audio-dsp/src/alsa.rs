// SPDX-License-Identifier: MIT
//! Zero-dependency Linux ALSA Control & PCM Capture Ioctl Backend.
//!
//! Talks directly to `/dev/snd/controlC<N>` and `/dev/snd/pcmC<N>D<M>c` using
//! Linux 64-bit `uapi/sound/asound.h` ioctls (zero subprocesses, zero C headers).
//! All kernel-driver control names, magic words, and watchdog timings come from
//! the matched `SpeakerProfile`'s `kernel_guard` block; none are compiled in.
//! All ABI struct sizes, field offsets, and ioctl request codes are verified at
//! compile time for LP64 (`x86_64` and `aarch64`).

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
    pub dimen: [u16; 4],
    pub reserved: [u8; 56],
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
            dimen: [0; 4],
            reserved: [0; 56],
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
    pub tstamp_sec: i64,
    pub tstamp_nsec: i64,
    pub reserved: [u8; 112],
}

impl Default for SndCtlElemValue {
    fn default() -> Self {
        Self {
            id: SndCtlElemId::default(),
            indirect: 0,
            value: SndCtlElemValueUnion { integer: [0; 128] },
            tstamp_sec: 0,
            tstamp_nsec: 0,
            reserved: [0; 112],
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
    pub reserved: [u8; 64],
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
            reserved: [0; 64],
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
    assert!(offset_of!(SndCtlElemInfo, dimen) == 208);
    assert!(offset_of!(SndCtlElemInfo, reserved) == 216);

    assert!(size_of::<SndCtlElemValue>() == 1224);
    assert!(offset_of!(SndCtlElemValue, indirect) == 64);
    assert!(offset_of!(SndCtlElemValue, value) == 72);
    assert!(offset_of!(SndCtlElemValue, tstamp_sec) == 1096);
    assert!(offset_of!(SndCtlElemValue, reserved) == 1112);

    assert!(size_of::<SndMask>() == 32);
    assert!(size_of::<SndInterval>() == 12);

    assert!(size_of::<SndPcmHwParams>() == 608);
    assert!(offset_of!(SndPcmHwParams, masks) == 4);
    assert!(offset_of!(SndPcmHwParams, intervals) == 260);
    assert!(offset_of!(SndPcmHwParams, rmask) == 512);
    assert!(offset_of!(SndPcmHwParams, fifo_size) == 536);
    assert!(offset_of!(SndPcmHwParams, reserved) == 544);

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
    assert!(SNDRV_PCM_IOCTL_READI_FRAMES == 0x8018_4151);
};

// --- Pure cross-platform mapping & discovery helpers ---

/// Map an attenuation `db <= 0.0` onto a dynamically queried ALSA control `[min, max]`
/// using `amp_step_db`.
///
/// Positive `db` values are clamped to `0.0 dB` (`max`); non-finite `db` or invalid
/// `amp_step_db` fail closed to `min` (maximum attenuation).
pub fn db_to_ctl_raw(db: f64, min: i64, max: i64, amp_step_db: f64) -> i64 {
    if min >= max || !db.is_finite() || !amp_step_db.is_finite() || amp_step_db <= 0.0 {
        return min;
    }
    let clamped_db = db.min(0.0);
    let steps_down = ((-clamped_db) / amp_step_db).round();
    if !steps_down.is_finite() || steps_down >= (max - min) as f64 {
        return min;
    }
    max.saturating_sub(steps_down as i64).clamp(min, max)
}

/// Select the integer representation of `unlock_magic` matching the control's reported `[min, max]`.
pub fn unlock_magic_for_range(unlock_magic: u32, min: i64, max: i64) -> i64 {
    let unsigned_val = i64::from(unlock_magic);
    if unsigned_val >= min && unsigned_val <= max {
        unsigned_val
    } else {
        i64::from(unlock_magic as i32)
    }
}

/// Interpret a raw `activity_control` integer value into `0` (idle) or an active sample rate.
pub fn decode_activity_rate(raw: i64, default_sample_rate: u32) -> u32 {
    if raw <= 0 {
        0
    } else if (8_000..=192_000).contains(&raw) {
        raw as u32
    } else {
        default_sample_rate
    }
}

/// Parse a Linux `hwmon` `temp1_input` millidegree Celsius string into deg C.
pub fn parse_hwmon_millicelsius(text: &str) -> Option<f64> {
    let mc: f64 = text.trim().parse().ok()?;
    if !mc.is_finite() {
        return None;
    }
    let c = mc / 1000.0;
    // Filter out amplifier shutdown sentinels (e.g. -93 C) and impossible values.
    if (-40.0..150.0).contains(&c) {
        Some(c)
    } else {
        None
    }
}

/// Discover the lowest-numbered ALSA card whose `id` matches `card_id_match`.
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
    for (idx, id_path) in cards {
        if let Ok(id_raw) = fs::read_to_string(&id_path) {
            let id = id_raw.trim();
            if id == card_id_match || id.contains(card_id_match) {
                return Ok(idx);
            }
        }
    }
    Err(format!(
        "no ALSA card matching '{card_id_match}' found in {}",
        sound_sysfs_root.display()
    ))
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

// --- Real Linux ALSA Control & PCM Capture Implementation ---

#[cfg(target_os = "linux")]
pub mod linux {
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

    use super::{
        db_to_ctl_raw, decode_activity_rate, discover_hwmon_temp_paths, find_alsa_card_in,
        read_hwmon_max_temp_c, unlock_magic_for_range, SndCtlElemId, SndCtlElemInfo,
        SndCtlElemList, SndCtlElemValue, SndCtlEvent, SndInterval, SndPcmHwParams, SndPcmSwParams,
        SndXferi, HW_PARAM_INTERVAL_BUFFER_SIZE, HW_PARAM_INTERVAL_PERIODS,
        HW_PARAM_INTERVAL_PERIOD_SIZE, SNDRV_CTL_ELEM_TYPE_BOOLEAN, SNDRV_CTL_ELEM_TYPE_INTEGER,
        SNDRV_CTL_ELEM_TYPE_INTEGER64, SNDRV_CTL_IOCTL_ELEM_INFO, SNDRV_CTL_IOCTL_ELEM_LIST,
        SNDRV_CTL_IOCTL_ELEM_LOCK, SNDRV_CTL_IOCTL_ELEM_READ, SNDRV_CTL_IOCTL_ELEM_UNLOCK,
        SNDRV_CTL_IOCTL_ELEM_WRITE, SNDRV_CTL_IOCTL_SUBSCRIBE_EVENTS, SNDRV_PCM_FORMAT_S16_LE,
        SNDRV_PCM_FORMAT_S32_LE, SNDRV_PCM_IOCTL_DROP, SNDRV_PCM_IOCTL_HW_PARAMS,
        SNDRV_PCM_IOCTL_HW_REFINE, SNDRV_PCM_IOCTL_PREPARE, SNDRV_PCM_IOCTL_READI_FRAMES,
        SNDRV_PCM_IOCTL_START, SNDRV_PCM_IOCTL_SW_PARAMS,
    };

    const MAX_CTL_ELEMENTS: u32 = 4096;
    const MAX_CONSECUTIVE_XRUNS: u32 = 3;
    const IDLE_POLL_MS: c_int = 1000;
    const SIGINT: c_int = 2;
    const SIGTERM: c_int = 15;
    const EINTR: i32 = 4;
    const EPIPE: i32 = 32;
    const POLLIN: c_short = 0x0001;
    const POLLERR: c_short = 0x0008;
    const POLLHUP: c_short = 0x0010;
    const POLLNVAL: c_short = 0x0020;
    const O_NONBLOCK_LINUX: i32 = 0o4000;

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

    fn install_signal_handlers() {
        STOP_REQUESTED.store(false, Ordering::SeqCst);
        let act = SigAction {
            sa_handler: handle_stop_signal as *const () as usize,
            sa_mask: SigSet { val: [0; 16] },
            sa_flags: 0, // No SA_RESTART: blocking poll/ioctl returns EINTR immediately.
            _pad: 0,
            sa_restorer: 0,
        };
        // SAFETY: `act` matches glibc LP64 `struct sigaction` (verified by const assertions
        // above) and `handle_stop_signal` performs only an async-signal-safe atomic store.
        unsafe {
            let _ = sigaction(SIGINT, &act, std::ptr::null_mut());
            let _ = sigaction(SIGTERM, &act, std::ptr::null_mut());
        }
    }

    fn ioctl_ptr<T>(fd: c_int, req: u32, arg: *mut T) -> io::Result<()> {
        // SAFETY: `fd` is an open ALSA device descriptor and `arg` points to a valid
        // `#[repr(C)]` kernel UAPI struct matching the ioctl request code `req`.
        let rc = unsafe { ioctl(fd, c_ulong::from(req), arg) };
        if rc < 0 {
            Err(io::Error::last_os_error())
        } else {
            Ok(())
        }
    }

    fn ioctl_none(fd: c_int, req: u32) -> io::Result<()> {
        // SAFETY: `fd` is an open ALSA PCM descriptor and `req` is an `_IO` command taking no arg.
        let rc = unsafe { ioctl(fd, c_ulong::from(req)) };
        if rc < 0 {
            Err(io::Error::last_os_error())
        } else {
            Ok(())
        }
    }

    #[derive(Clone, Copy)]
    struct VolumeControl {
        id: SndCtlElemId,
        elem_type: i32,
        count: usize,
        min: i64,
        max: i64,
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
        activity_ctl: Option<ActivityControl>,
        volume_controls: Vec<VolumeControl>,
        locked_ids: Vec<SndCtlElemId>,
        safe_gain_db: f64,
        amp_step_db: f64,
        last_applied_db: Option<f64>,
    }

    impl AlsaControlGuard {
        fn open(card_index: u32, profile: &SpeakerProfile) -> Result<Self, String> {
            let dev_path = format!("/dev/snd/controlC{card_index}");
            let file = OpenOptions::new()
                .read(true)
                .write(true)
                .custom_flags(O_NOFOLLOW_LINUX | O_NONBLOCK_LINUX)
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

            // Verify configured unlock control exists (refuse to proceed if missing).
            let unlock_id = elems
                .iter()
                .copied()
                .find(|id| id.name_str() == guard_cfg.unlock_control)
                .ok_or_else(|| {
                    format!(
                        "required unlock control '{}' missing on card {card_index}",
                        guard_cfg.unlock_control
                    )
                })?;

            // Resolve optional activity control (read-only status, never locked).
            let activity_ctl = match guard_cfg.activity_control.as_deref() {
                Some(name) => {
                    let id = elems
                        .iter()
                        .copied()
                        .find(|e| e.name_str() == name)
                        .ok_or_else(|| {
                            format!("configured activity control '{name}' missing on card {card_index}")
                        })?;
                    let info = Self::query_info(fd, id)?;
                    if info.elem_type != SNDRV_CTL_ELEM_TYPE_BOOLEAN
                        && info.elem_type != SNDRV_CTL_ELEM_TYPE_INTEGER
                        && info.elem_type != SNDRV_CTL_ELEM_TYPE_INTEGER64
                    {
                        return Err(format!(
                            "activity control '{name}' has unsupported type {}",
                            info.elem_type
                        ));
                    }
                    Some(ActivityControl {
                        id,
                        elem_type: info.elem_type,
                    })
                }
                None => None,
            };

            // Resolve every driver's mixer volume control before locking anything.
            let mut driver_ids: Vec<SndCtlElemId> = Vec::with_capacity(profile.drivers.len());
            for drv in &profile.drivers {
                let id = elems
                    .iter()
                    .copied()
                    .find(|e| e.name_str() == drv.mixer_volume_control)
                    .ok_or_else(|| {
                        format!(
                            "mixer volume control '{}' for driver '{}' not found on card {card_index}",
                            drv.mixer_volume_control, drv.name
                        )
                    })?;
                driver_ids.push(id);
            }

            // Query unlock control metadata.
            let unlock_info = Self::query_info(fd, unlock_id)?;
            let (u_min, u_max, _) = unlock_info.integer_range().ok_or_else(|| {
                format!(
                    "unlock control '{}' has unsupported type {}",
                    guard_cfg.unlock_control, unlock_info.elem_type
                )
            })?;
            let unlock_magic = unlock_magic_for_range(guard_cfg.unlock_magic, u_min, u_max);

            let mut guard = Self {
                file,
                unlock_name: guard_cfg.unlock_control.clone(),
                unlock_id,
                unlock_type: unlock_info.elem_type,
                unlock_magic,
                activity_ctl,
                volume_controls: Vec::with_capacity(driver_ids.len()),
                locked_ids: Vec::new(),
                safe_gain_db: profile.safe_gain_db.min(0.0),
                amp_step_db: profile.amp_step_db,
                last_applied_db: None,
            };

            // Lock unlock_control and every driver volume control.
            guard.lock_id(unlock_id)?;
            for &id in &driver_ids {
                if !guard.locked_ids.iter().any(|l| l.numid == id.numid) {
                    guard.lock_id(id)?;
                }
            }

            // Populate initial volume control descriptors (ranges are refreshed again after unlock).
            for id in driver_ids {
                let info = Self::query_info(guard.file.as_raw_fd(), id)?;
                let (min, max, _) = info.integer_range().ok_or_else(|| {
                    format!(
                        "volume control '{}' has unsupported type {}",
                        id.name_str(),
                        info.elem_type
                    )
                })?;
                let count = (info.count as usize).clamp(1, 64);
                guard.volume_controls.push(VolumeControl {
                    id,
                    elem_type: info.elem_type,
                    count,
                    min,
                    max,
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

        /// Drain all queued `struct snd_ctl_event` records from the non-blocking control fd.
        fn drain_events(&self) {
            let mut buf = [0u8; std::mem::size_of::<SndCtlEvent>() * 8];
            let fd = self.file.as_raw_fd();
            loop {
                // SAFETY: `fd` is open with `O_NONBLOCK` and `buf` is sized for whole events.
                let rc = unsafe { read(fd, buf.as_mut_ptr() as *mut c_void, buf.len()) };
                if rc <= 0 {
                    break;
                }
            }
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
            Ok(Some(decode_activity_rate(raw, default_sample_rate)))
        }

        /// Re-query `[min, max]` for every driver volume control after unlocking the guard.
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
                if min >= max {
                    return Err(format!(
                        "volume control '{}' reported invalid range {min}..{max}",
                        ctl.id.name_str()
                    ));
                }
                ctl.elem_type = info.elem_type;
                ctl.count = (info.count as usize).clamp(1, 64);
                ctl.min = min;
                ctl.max = max;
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
            let mut val = SndCtlElemValue {
                id: self.unlock_id,
                ..SndCtlElemValue::default()
            };
            val.set_int_slot(self.unlock_type, 0, self.unlock_magic);
            ioctl_ptr(self.file.as_raw_fd(), SNDRV_CTL_IOCTL_ELEM_WRITE, &mut val)
                .map_err(|e| format!("failed to ping '{}': {e}", self.unlock_name))
        }

        fn clear_cached_gain(&mut self) {
            self.last_applied_db = None;
        }

        fn force_apply_gain_db(&mut self, gain_db: f64) -> Result<(), String> {
            self.last_applied_db = None;
            self.apply_gain_db(gain_db)
        }

        fn apply_gain_db(&mut self, gain_db: f64) -> Result<(), String> {
            let clamped = if gain_db.is_finite() {
                gain_db.min(0.0)
            } else {
                self.safe_gain_db
            };
            if let Some(prev) = self.last_applied_db {
                if (prev - clamped).abs() < 0.05 {
                    return Ok(());
                }
            }
            let fd = self.file.as_raw_fd();
            for ctl in &self.volume_controls {
                let raw = db_to_ctl_raw(clamped, ctl.min, ctl.max, self.amp_step_db);
                let mut val = SndCtlElemValue {
                    id: ctl.id,
                    ..SndCtlElemValue::default()
                };
                // Read existing values first so any extra channels keep a valid state.
                let _ = ioctl_ptr(fd, SNDRV_CTL_IOCTL_ELEM_READ, &mut val);
                for slot in 0..ctl.count {
                    val.set_int_slot(ctl.elem_type, slot, raw);
                }
                ioctl_ptr(fd, SNDRV_CTL_IOCTL_ELEM_WRITE, &mut val).map_err(|e| {
                    format!(
                        "SNDRV_CTL_IOCTL_ELEM_WRITE '{}' failed: {e}",
                        ctl.id.name_str()
                    )
                })?;
            }
            self.last_applied_db = Some(clamped);
            Ok(())
        }

        fn safe_shutdown(&mut self) {
            self.last_applied_db = None;
            let _ = self.apply_gain_db(self.safe_gain_db);
            let fd = self.file.as_raw_fd();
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
        XrunRecovered,
        Stopped,
    }

    struct AlsaSenseCapture {
        file: File,
        buffer: SenseBuffer,
        channels: usize,
        period_frames: usize,
        consecutive_xruns: u32,
    }

    impl AlsaSenseCapture {
        fn open(
            card_index: u32,
            pcm_device: u32,
            sample_rate: u32,
            channels: usize,
        ) -> Result<Self, String> {
            let dev_path = format!("/dev/snd/pcmC{card_index}D{pcm_device}c");
            let file = OpenOptions::new()
                .read(true)
                .write(true)
                .custom_flags(O_NOFOLLOW_LINUX)
                .open(&dev_path)
                .map_err(|e| format!("failed to open sense PCM {dev_path}: {e}"))?;
            let fd = file.as_raw_fd();

            // Prefer S32_LE, falling back to S16_LE if hardware requires 16-bit sense capture.
            let (is_s32, hw) = match Self::configure_hw(
                fd,
                SNDRV_PCM_FORMAT_S32_LE,
                sample_rate,
                channels as u32,
            ) {
                Ok(hw) => (true, hw),
                Err(_) => {
                    let hw = Self::configure_hw(
                        fd,
                        SNDRV_PCM_FORMAT_S16_LE,
                        sample_rate,
                        channels as u32,
                    )?;
                    (false, hw)
                }
            };

            let period_frames =
                (hw.intervals[HW_PARAM_INTERVAL_PERIOD_SIZE].min as usize).clamp(32, 4096);
            let buffer_frames =
                (hw.intervals[HW_PARAM_INTERVAL_BUFFER_SIZE].min as usize).max(period_frames * 2);

            let mut sw = SndPcmSwParams::for_capture(period_frames, buffer_frames);
            ioctl_ptr(fd, SNDRV_PCM_IOCTL_SW_PARAMS, &mut sw)
                .map_err(|e| format!("SNDRV_PCM_IOCTL_SW_PARAMS failed: {e}"))?;
            ioctl_none(fd, SNDRV_PCM_IOCTL_PREPARE)
                .map_err(|e| format!("SNDRV_PCM_IOCTL_PREPARE failed: {e}"))?;
            ioctl_none(fd, SNDRV_PCM_IOCTL_START)
                .map_err(|e| format!("SNDRV_PCM_IOCTL_START failed: {e}"))?;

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
                consecutive_xruns: 0,
            })
        }

        fn raw_fd(&self) -> c_int {
            self.file.as_raw_fd()
        }

        fn configure_hw(
            fd: c_int,
            pcm_format: usize,
            sample_rate: u32,
            channels: u32,
        ) -> Result<SndPcmHwParams, String> {
            let mut hw = SndPcmHwParams::for_capture_refine(pcm_format, sample_rate, channels);
            ioctl_ptr(fd, SNDRV_PCM_IOCTL_HW_REFINE, &mut hw)
                .map_err(|e| format!("SNDRV_PCM_IOCTL_HW_REFINE failed: {e}"))?;

            let target_period = 256u32.clamp(
                hw.intervals[HW_PARAM_INTERVAL_PERIOD_SIZE].min,
                hw.intervals[HW_PARAM_INTERVAL_PERIOD_SIZE].max,
            );
            let target_periods = 4u32.clamp(
                hw.intervals[HW_PARAM_INTERVAL_PERIODS].min,
                hw.intervals[HW_PARAM_INTERVAL_PERIODS].max,
            );
            hw.intervals[HW_PARAM_INTERVAL_PERIOD_SIZE] =
                SndInterval::range(target_period, target_period);
            hw.intervals[HW_PARAM_INTERVAL_PERIODS] =
                SndInterval::range(target_periods, target_periods);
            hw.rmask = u32::MAX;

            ioctl_ptr(fd, SNDRV_PCM_IOCTL_HW_PARAMS, &mut hw)
                .map_err(|e| format!("SNDRV_PCM_IOCTL_HW_PARAMS failed: {e}"))?;
            Ok(hw)
        }

        fn recover_xrun(&self) -> Result<(), String> {
            let fd = self.file.as_raw_fd();
            ioctl_none(fd, SNDRV_PCM_IOCTL_PREPARE)
                .map_err(|e| format!("sense PCM xrun PREPARE failed: {e}"))?;
            ioctl_none(fd, SNDRV_PCM_IOCTL_START)
                .map_err(|e| format!("sense PCM xrun START failed: {e}"))
        }

        /// Read one already-ready period (after `poll()` reported `POLLIN`) into `safety`.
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
            if let Err(err) = ioctl_ptr(fd, SNDRV_PCM_IOCTL_READI_FRAMES, &mut xfer) {
                if err.raw_os_error() == Some(EINTR) && STOP_REQUESTED.load(Ordering::SeqCst) {
                    return Ok(ReadOutcome::Stopped);
                }
                if err.raw_os_error() == Some(EPIPE) {
                    self.consecutive_xruns += 1;
                    if self.consecutive_xruns > MAX_CONSECUTIVE_XRUNS {
                        return Err("sense PCM repeated overrun (EPIPE)".to_string());
                    }
                    self.recover_xrun()?;
                    return Ok(ReadOutcome::XrunRecovered);
                }
                return Err(format!("SNDRV_PCM_IOCTL_READI_FRAMES failed: {err}"));
            }
            let got = (xfer.result.max(0) as usize).min(self.period_frames);
            if got == 0 {
                return Err("sense PCM returned 0 frames".to_string());
            }
            self.consecutive_xruns = 0;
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

    enum ActiveExit {
        ReturnToIdle,
        ChangeRate(u32),
        Stop,
    }

    fn run_active_session(
        card_index: u32,
        active_rate: u32,
        profile: &SpeakerProfile,
        ctl: &mut AlsaControlGuard,
        safety: &mut SafetyEngine,
        hwmon_paths: &[PathBuf],
        last_hwmon: &mut Instant,
    ) -> Result<ActiveExit, String> {
        safety.set_sample_rate(active_rate);
        let mut capture = AlsaSenseCapture::open(
            card_index,
            profile.sense_pcm_device,
            active_rate,
            profile.sense_channels,
        )?;

        // Unlock once, refresh volume ranges now that hardware ceiling is lifted,
        // and start clamped at safe_gain_db until live IV-sense frames are verified.
        ctl.ping_unlock()?;
        ctl.refresh_volume_ranges()?;
        ctl.force_apply_gain_db(profile.safe_gain_db)?;

        let ping_interval = Duration::from_millis(profile.kernel_guard.ping_interval_ms);
        let poll_timeout_ms = profile.kernel_guard.poll_timeout_ms.min(i32::MAX as u64) as c_int;
        let hwmon_interval = Duration::from_millis(500);

        let mut last_ping: Option<Instant> = Some(Instant::now());
        let mut last_tick = Instant::now();
        let mut in_idle_silence = false;

        loop {
            if STOP_REQUESTED.load(Ordering::SeqCst) {
                let _ = ctl.force_apply_gain_db(profile.safe_gain_db);
                return Ok(ActiveExit::Stop);
            }

            let mut pfds = [
                PollFd {
                    fd: capture.raw_fd(),
                    events: POLLIN,
                    revents: 0,
                },
                PollFd {
                    fd: ctl.raw_fd(),
                    events: POLLIN,
                    revents: 0,
                },
            ];
            // SAFETY: `pfds` is a valid 2-element array of `PollFd`.
            let prc = unsafe { poll(pfds.as_mut_ptr(), 2, poll_timeout_ms) };
            if STOP_REQUESTED.load(Ordering::SeqCst) {
                let _ = ctl.force_apply_gain_db(profile.safe_gain_db);
                return Ok(ActiveExit::Stop);
            }
            if prc < 0 {
                let err = io::Error::last_os_error();
                if err.raw_os_error() == Some(EINTR) {
                    continue;
                }
                let _ = ctl.force_apply_gain_db(profile.safe_gain_db);
                return Err(format!("ALSA poll failed: {err}"));
            }

            // Control events: check whether playback stopped or changed sample rate.
            if (pfds[1].revents & (POLLERR | POLLHUP | POLLNVAL)) != 0 {
                let _ = ctl.force_apply_gain_db(profile.safe_gain_db);
                return Err(format!(
                    "ALSA control device error (revents=0x{:x})",
                    pfds[1].revents
                ));
            }
            if (pfds[1].revents & POLLIN) != 0 {
                ctl.drain_events();
                if let Some(rate) = ctl.read_activity_rate(profile.sample_rate)? {
                    if rate == 0 {
                        let _ = ctl.force_apply_gain_db(profile.safe_gain_db);
                        return Ok(ActiveExit::ReturnToIdle);
                    }
                    if rate != active_rate {
                        let _ = ctl.force_apply_gain_db(profile.safe_gain_db);
                        return Ok(ActiveExit::ChangeRate(rate));
                    }
                }
            }

            // Poll timeout (no sense frames arrived within poll_timeout_ms).
            if prc == 0 {
                let now = Instant::now();
                let dt_s = now.duration_since(last_tick).as_secs_f64();
                last_tick = now;

                if ctl.has_activity_control() {
                    if ctl.read_activity_rate(profile.sample_rate)? == Some(0) {
                        let _ = ctl.force_apply_gain_db(profile.safe_gain_db);
                        safety.cool_idle(dt_s);
                        return Ok(ActiveExit::ReturnToIdle);
                    }
                    let _ = ctl.force_apply_gain_db(profile.safe_gain_db);
                    return Err("sense PCM stalled during active playback".to_string());
                }

                // No activity_control configured: treat timeout as idle silence, clamp to
                // safe_gain_db, stop renewing unlock lease, and cool passively without exiting.
                if !in_idle_silence {
                    ctl.force_apply_gain_db(profile.safe_gain_db)?;
                    in_idle_silence = true;
                }
                last_ping = None;
                safety.cool_idle(dt_s);
                maybe_update_hwmon(hwmon_paths, safety, last_hwmon, hwmon_interval);
                continue;
            }

            // Sense PCM events.
            if (pfds[0].revents & (POLLERR | POLLHUP | POLLNVAL)) != 0 {
                let _ = ctl.force_apply_gain_db(profile.safe_gain_db);
                return Err(format!(
                    "sense PCM device error (revents=0x{:x})",
                    pfds[0].revents
                ));
            }
            if (pfds[0].revents & POLLIN) != 0 {
                match capture.read_ready_period(safety) {
                    Ok(ReadOutcome::Stopped) => {
                        let _ = ctl.force_apply_gain_db(profile.safe_gain_db);
                        return Ok(ActiveExit::Stop);
                    }
                    Ok(ReadOutcome::XrunRecovered) => {
                        if ctl.has_activity_control()
                            && ctl.read_activity_rate(profile.sample_rate)? == Some(0)
                        {
                            let _ = ctl.force_apply_gain_db(profile.safe_gain_db);
                            return Ok(ActiveExit::ReturnToIdle);
                        }
                        continue;
                    }
                    Ok(ReadOutcome::Frames) => {}
                    Err(e) => {
                        let _ = ctl.force_apply_gain_db(profile.safe_gain_db);
                        return Err(e);
                    }
                }

                let now = Instant::now();
                last_tick = now;

                if in_idle_silence {
                    in_idle_silence = false;
                    ctl.ping_unlock()?;
                    ctl.refresh_volume_ranges()?;
                    ctl.clear_cached_gain();
                    last_ping = Some(now);
                } else if last_ping.map_or(true, |prev| now.duration_since(prev) >= ping_interval) {
                    ctl.ping_unlock()?;
                    last_ping = Some(now);
                }

                let target_db = safety.targets().hw_gain_target_db;
                ctl.apply_gain_db(target_db)?;
                maybe_update_hwmon(hwmon_paths, safety, last_hwmon, hwmon_interval);
            }
        }
    }

    /// Run the real Linux ALSA IDLE <-> ACTIVE protection state machine.
    pub fn run_alsa_volume_lock_service(profile: &SpeakerProfile) -> Result<(), String> {
        profile.validate()?;
        install_signal_handlers();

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

            // Determine active sample rate (either via activity_control IDLE wait or nominal rate).
            let active_rate = if let Some(rate) = pending_rate.take() {
                rate
            } else if ctl.has_activity_control() {
                let mut last_idle_tick = Instant::now();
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
                        Ok(_) => {}
                        Err(e) => break Err(e),
                    }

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
                            ctl.drain_events();
                        }
                    }

                    let now = Instant::now();
                    let dt_s = now.duration_since(last_idle_tick).as_secs_f64();
                    last_idle_tick = now;
                    safety.cool_idle(dt_s);
                    maybe_update_hwmon(&hwmon_paths, &mut safety, &mut last_hwmon, hwmon_interval);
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

            match run_active_session(
                card_index,
                active_rate,
                profile,
                &mut ctl,
                &mut safety,
                &hwmon_paths,
                &mut last_hwmon,
            ) {
                Ok(ActiveExit::Stop) => break Ok(()),
                Ok(ActiveExit::ReturnToIdle) => continue,
                Ok(ActiveExit::ChangeRate(next_rate)) => {
                    pending_rate = Some(next_rate);
                    continue;
                }
                Err(e) => break Err(e),
            }
        };

        // Always clamp to safe_gain_db and unlock all controls before exiting.
        ctl.safe_shutdown();
        run_result
    }
}
