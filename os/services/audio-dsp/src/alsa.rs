// SPDX-License-Identifier: GPL-3.0-only
//! Zero-dependency Linux ALSA Control & PCM UAPI and card discovery (`T600`).

#[cfg(all(
    target_os = "linux",
    not(all(
        target_env = "gnu",
        target_endian = "little",
        target_pointer_width = "64",
        any(target_arch = "x86_64", target_arch = "aarch64")
    ))
))]
compile_error!("rouge-audio-dsp Linux backend requires LP64 little-endian glibc on x86_64 or aarch64");

use std::fs;
use std::mem::{offset_of, size_of};
use std::path::{Path, PathBuf};

#[cfg(all(
    target_os = "linux",
    target_env = "gnu",
    target_endian = "little",
    target_pointer_width = "64",
    any(target_arch = "x86_64", target_arch = "aarch64")
))]
#[path = "alsa_linux.rs"]
pub(crate) mod linux;

// --- Linux asm-generic/ioctl.h encoding (x86_64 & aarch64) ---

const fn ioc(dir: u32, ty: u8, nr: u8, size: usize) -> u32 {
    (dir << 30) | ((size as u32) << 16) | ((ty as u32) << 8) | (nr as u32)
}
const fn io_none(ty: u8, nr: u8) -> u32 {
    ioc(0, ty, nr, 0)
}
const fn ior<T>(ty: u8, nr: u8) -> u32 {
    ioc(2, ty, nr, size_of::<T>())
}
const fn iow<T>(ty: u8, nr: u8) -> u32 {
    ioc(1, ty, nr, size_of::<T>())
}
const fn iowr<T>(ty: u8, nr: u8) -> u32 {
    ioc(3, ty, nr, size_of::<T>())
}

pub(crate) const SNDRV_CTL_ELEM_TYPE_BOOLEAN: i32 = 1;
pub(crate) const SNDRV_CTL_ELEM_TYPE_INTEGER: i32 = 2;
pub(crate) const SNDRV_CTL_ELEM_TYPE_ENUMERATED: i32 = 3;
pub(crate) const SNDRV_CTL_ELEM_TYPE_INTEGER64: i32 = 6;
pub(crate) const SNDRV_CTL_ELEM_IFACE_MIXER: i32 = 2;
pub(crate) const SNDRV_CTL_ELEM_IFACE_PCM: i32 = 3;
pub(crate) const SNDRV_CTL_ELEM_ACCESS_TLV_READ: u32 = 1 << 4;

fn cstr_slice(buf: &[u8]) -> &str {
    let len = buf.iter().position(|&b| b == 0).unwrap_or(buf.len());
    std::str::from_utf8(&buf[..len]).unwrap_or("")
}

macro_rules! impl_zeroed_default {
    ($($t:ty),+ $(,)?) => {
        $(impl Default for $t {
            fn default() -> Self {
                // SAFETY: All fields are plain integer/byte/pointer kernel UAPI POD types.
                unsafe { std::mem::zeroed() }
            }
        })+
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct SndCtlCardInfo {
    pub(crate) card: i32,
    pub(crate) pad: i32,
    pub(crate) id: [u8; 16],
    pub(crate) driver: [u8; 16],
    pub(crate) name: [u8; 32],
    pub(crate) longname: [u8; 80],
    pub(crate) reserved_: [u8; 16],
    pub(crate) mixername: [u8; 80],
    pub(crate) components: [u8; 128],
}
impl Default for SndCtlCardInfo {
    fn default() -> Self {
        // SAFETY: All fields are plain kernel UAPI POD types.
        let mut s: Self = unsafe { std::mem::zeroed() };
        s.card = -1;
        s
    }
}
impl SndCtlCardInfo {
    pub(crate) fn id_str(&self) -> &str {
        cstr_slice(&self.id)
    }

    pub(crate) fn driver_str(&self) -> &str {
        cstr_slice(&self.driver)
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct SndCtlElemId {
    pub(crate) numid: u32,
    pub(crate) iface: i32,
    pub(crate) device: u32,
    pub(crate) subdevice: u32,
    pub(crate) name: [u8; 44],
    pub(crate) index: u32,
}
impl SndCtlElemId {
    pub(crate) fn name_str(&self) -> &str {
        cstr_slice(&self.name)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct SndCtlEventElem {
    pub(crate) mask: u32,
    pub(crate) id: SndCtlElemId,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct SndCtlEvent {
    pub(crate) event_type: i32,
    pub(crate) elem: SndCtlEventElem,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct SndCtlElemList {
    pub(crate) offset: u32,
    pub(crate) space: u32,
    pub(crate) used: u32,
    pub(crate) count: u32,
    pub(crate) pids: *mut SndCtlElemId,
    pub(crate) reserved: [u8; 50],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct SndCtlElemInfoInteger {
    pub(crate) min: i64,
    pub(crate) max: i64,
    pub(crate) step: i64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct SndCtlElemInfoEnumerated {
    pub(crate) items: u32,
    pub(crate) item: u32,
    pub(crate) name: [u8; 64],
    pub(crate) names_ptr: u64,
    pub(crate) names_length: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) union SndCtlElemInfoValue {
    pub(crate) integer: SndCtlElemInfoInteger,
    pub(crate) enumerated: SndCtlElemInfoEnumerated,
    pub(crate) raw: [u8; 128],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct SndCtlElemInfo {
    pub(crate) id: SndCtlElemId,
    pub(crate) elem_type: i32,
    pub(crate) access: u32,
    pub(crate) count: u32,
    pub(crate) owner: i32,
    pub(crate) value: SndCtlElemInfoValue,
    pub(crate) reserved: [u8; 64],
}
impl SndCtlElemInfo {
    pub(crate) fn integer_range(&self) -> Option<(i64, i64, i64)> {
        if matches!(
            self.elem_type,
            SNDRV_CTL_ELEM_TYPE_INTEGER | SNDRV_CTL_ELEM_TYPE_INTEGER64
        ) {
            // SAFETY: INTEGER (LP64 long) and INTEGER64 (i64) share `{ i64; 3 }` at offset 0.
            let r = unsafe { self.value.integer };
            Some((r.min, r.max, r.step))
        } else {
            None
        }
    }

    pub(crate) fn enum_items(&self) -> Option<u32> {
        if self.elem_type == SNDRV_CTL_ELEM_TYPE_ENUMERATED {
            // SAFETY: `value.enumerated` is active for `SNDRV_CTL_ELEM_TYPE_ENUMERATED`.
            Some(unsafe { self.value.enumerated.items })
        } else {
            None
        }
    }

    pub(crate) fn enum_item_name(&self) -> Option<&str> {
        if self.elem_type == SNDRV_CTL_ELEM_TYPE_ENUMERATED {
            // SAFETY: `value.enumerated` is active for `SNDRV_CTL_ELEM_TYPE_ENUMERATED`.
            Some(cstr_slice(unsafe { &self.value.enumerated.name }))
        } else {
            None
        }
    }

    pub(crate) fn set_enum_item(&mut self, item: u32) {
        self.value.enumerated.item = item;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) union SndCtlElemValueUnion {
    pub(crate) integer: [i64; 128],
    pub(crate) integer64: [i64; 64],
    pub(crate) enumerated: [u32; 128],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct SndCtlElemValue {
    pub(crate) id: SndCtlElemId,
    pub(crate) indirect: u32,
    pub(crate) value: SndCtlElemValueUnion,
    pub(crate) reserved: [u8; 128],
}
impl_zeroed_default!(
    SndCtlElemId,
    SndCtlElemList,
    SndCtlElemInfo,
    SndCtlElemValue
);
impl SndCtlElemValue {
    pub(crate) fn set_int_slot(&mut self, elem_type: i32, idx: usize, v: i64) {
        // SAFETY: `value` is a plain-data C union initialized to zero bytes.
        if elem_type == SNDRV_CTL_ELEM_TYPE_INTEGER64 && idx < 64 {
            unsafe {
                self.value.integer64[idx] = v;
            }
        } else if elem_type != SNDRV_CTL_ELEM_TYPE_INTEGER64 && idx < 128 {
            unsafe {
                self.value.integer[idx] = v;
            }
        }
    }

    pub(crate) fn get_int_slot(&self, elem_type: i32, idx: usize) -> i64 {
        // SAFETY: `value` is a plain-data C union initialized to zero bytes.
        if elem_type == SNDRV_CTL_ELEM_TYPE_INTEGER64 && idx < 64 {
            unsafe { self.value.integer64[idx] }
        } else if elem_type != SNDRV_CTL_ELEM_TYPE_INTEGER64 && idx < 128 {
            unsafe { self.value.integer[idx] }
        } else {
            0
        }
    }

    pub(crate) fn set_enum_slot(&mut self, idx: usize, item: u32) {
        if idx < 128 {
            // SAFETY: `value` is a plain-data C union initialized to zero bytes.
            unsafe {
                self.value.enumerated[idx] = item;
            }
        }
    }

    pub(crate) fn get_enum_slot(&self, idx: usize) -> u32 {
        if idx < 128 {
            // SAFETY: `value` is a plain-data C union initialized to zero bytes.
            unsafe { self.value.enumerated[idx] }
        } else {
            0
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub(crate) struct SndCtlTlvHeader {
    pub(crate) numid: u32,
    pub(crate) length: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct SndCtlTlvBuf {
    pub(crate) numid: u32,
    pub(crate) length: u32,
    pub(crate) tlv: [u32; 16],
}
impl SndCtlTlvBuf {
    pub(crate) fn for_numid(numid: u32) -> Self {
        Self {
            numid,
            length: (16 * size_of::<u32>()) as u32,
            tlv: [0; 16],
        }
    }
}

pub(crate) const SNDRV_CTL_IOCTL_CARD_INFO: u32 = ior::<SndCtlCardInfo>(b'U', 0x01);
pub(crate) const SNDRV_CTL_IOCTL_ELEM_LIST: u32 = iowr::<SndCtlElemList>(b'U', 0x10);
pub(crate) const SNDRV_CTL_IOCTL_ELEM_INFO: u32 = iowr::<SndCtlElemInfo>(b'U', 0x11);
pub(crate) const SNDRV_CTL_IOCTL_ELEM_READ: u32 = iowr::<SndCtlElemValue>(b'U', 0x12);
pub(crate) const SNDRV_CTL_IOCTL_ELEM_WRITE: u32 = iowr::<SndCtlElemValue>(b'U', 0x13);
pub(crate) const SNDRV_CTL_IOCTL_ELEM_LOCK: u32 = iow::<SndCtlElemId>(b'U', 0x14);
pub(crate) const SNDRV_CTL_IOCTL_ELEM_UNLOCK: u32 = iow::<SndCtlElemId>(b'U', 0x15);
pub(crate) const SNDRV_CTL_IOCTL_SUBSCRIBE_EVENTS: u32 = iowr::<i32>(b'U', 0x16);
pub(crate) const SNDRV_CTL_IOCTL_TLV_READ: u32 = iowr::<SndCtlTlvHeader>(b'U', 0x1a);

// --- Linux ALSA PCM UAPI structs & ioctls (LP64 x86_64 & aarch64) ---

pub(crate) const SNDRV_PCM_STREAM_PLAYBACK: i32 = 0;
pub(crate) const SNDRV_PCM_STREAM_CAPTURE: i32 = 1;
pub(crate) const SNDRV_PCM_STATE_RUNNING: i32 = 3;

pub(crate) const SNDRV_PCM_ACCESS_RW_INTERLEAVED: u32 = 3;
pub(crate) const SNDRV_PCM_FORMAT_S16_LE: u32 = 2;
pub(crate) const SNDRV_PCM_FORMAT_S32_LE: u32 = 10;
pub(crate) const SNDRV_PCM_SUBFORMAT_STD: u32 = 0;

pub(crate) const SNDRV_PCM_HW_PARAM_ACCESS: usize = 0;
pub(crate) const SNDRV_PCM_HW_PARAM_FORMAT: usize = 1;
pub(crate) const SNDRV_PCM_HW_PARAM_SUBFORMAT: usize = 2;
pub(crate) const SNDRV_PCM_HW_PARAM_FIRST_INTERVAL: usize = 8;
pub(crate) const SNDRV_PCM_HW_PARAM_CHANNELS: usize = 10;
pub(crate) const SNDRV_PCM_HW_PARAM_RATE: usize = 11;
pub(crate) const SNDRV_PCM_HW_PARAM_PERIOD_SIZE: usize = 13;
pub(crate) const SNDRV_PCM_HW_PARAM_BUFFER_SIZE: usize = 17;
pub(crate) const SNDRV_INTERVAL_FLAG_INTEGER: u32 = 1 << 2;

#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct SndPcmInfo {
    pub(crate) device: u32,
    pub(crate) subdevice: u32,
    pub(crate) stream: i32,
    pub(crate) card: i32,
    pub(crate) id: [u8; 64],
    pub(crate) name: [u8; 80],
    pub(crate) subname: [u8; 32],
    pub(crate) dev_class: i32,
    pub(crate) dev_subclass: i32,
    pub(crate) subdevices_count: u32,
    pub(crate) subdevices_avail: u32,
    pub(crate) sync: [u8; 16],
    pub(crate) reserved: [u8; 64],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct SndPcmStatus {
    pub(crate) state: i32,
    pub(crate) _pad0: i32,
    pub(crate) trigger_tstamp: [i64; 2],
    pub(crate) tstamp: [i64; 2],
    pub(crate) appl_ptr: u64,
    pub(crate) hw_ptr: u64,
    pub(crate) delay: i64,
    pub(crate) avail: u64,
    pub(crate) avail_max: u64,
    pub(crate) overrange: u64,
    pub(crate) suspended_state: i32,
    pub(crate) audio_tstamp_data: u32,
    pub(crate) audio_tstamp: [i64; 2],
    pub(crate) driver_tstamp: [i64; 2],
    pub(crate) audio_tstamp_accuracy: u32,
    pub(crate) reserved: [u8; 20],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct SndMask {
    pub(crate) bits: [u32; 8],
}

impl SndMask {
    pub(crate) const fn any() -> Self {
        Self { bits: [!0u32; 8] }
    }

    pub(crate) const fn single(bit: u32) -> Self {
        let mut bits = [0u32; 8];
        let idx = (bit / 32) as usize;
        if idx < 8 {
            bits[idx] = 1u32 << (bit % 32);
        }
        Self { bits }
    }

    /// True iff this mask has strictly one bit set and that bit equals `bit` (`R5`).
    pub(crate) const fn is_single(&self, bit: u32) -> bool {
        if bit >= 256 {
            return false;
        }
        let want = Self::single(bit);
        let mut i = 0;
        while i < 8 {
            if self.bits[i] != want.bits[i] {
                return false;
            }
            i += 1;
        }
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct SndInterval {
    pub(crate) min: u32,
    pub(crate) max: u32,
    pub(crate) flags: u32,
}

impl SndInterval {
    pub(crate) const fn any() -> Self {
        Self {
            min: 0,
            max: u32::MAX,
            flags: 0,
        }
    }

    pub(crate) const fn exact(val: u32) -> Self {
        Self {
            min: val,
            max: val,
            flags: SNDRV_INTERVAL_FLAG_INTEGER,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct SndPcmHwParams {
    pub(crate) flags: u32,
    pub(crate) masks: [SndMask; 3],
    pub(crate) mres: [SndMask; 5],
    pub(crate) intervals: [SndInterval; 12],
    pub(crate) ires: [SndInterval; 9],
    pub(crate) rmask: u32,
    pub(crate) cmask: u32,
    pub(crate) info: u32,
    pub(crate) msbits: u32,
    pub(crate) rate_num: u32,
    pub(crate) rate_den: u32,
    pub(crate) fifo_size: u64,
    pub(crate) sync: [u8; 16],
    pub(crate) reserved: [u8; 48],
}

impl SndPcmHwParams {
    pub(crate) fn any() -> Self {
        // SAFETY: Plain kernel UAPI POD type.
        let mut p: Self = unsafe { std::mem::zeroed() };
        p.masks = [SndMask::any(); 3];
        p.intervals = [SndInterval::any(); 12];
        p.rmask = !0u32;
        p
    }

    pub(crate) fn set_interval_exact(&mut self, param: usize, val: u32) {
        self.intervals[param - SNDRV_PCM_HW_PARAM_FIRST_INTERVAL] = SndInterval::exact(val);
    }

    pub(crate) fn interval(&self, param: usize) -> SndInterval {
        self.intervals[param - SNDRV_PCM_HW_PARAM_FIRST_INTERVAL]
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct SndPcmSwParams {
    pub(crate) tstamp_mode: i32,
    pub(crate) period_step: u32,
    pub(crate) sleep_min: u32,
    pub(crate) avail_min: u64,
    pub(crate) xfer_align: u64,
    pub(crate) start_threshold: u64,
    pub(crate) stop_threshold: u64,
    pub(crate) silence_threshold: u64,
    pub(crate) silence_size: u64,
    pub(crate) boundary: u64,
    pub(crate) proto: u32,
    pub(crate) tstamp_type: u32,
    pub(crate) reserved: [u8; 56],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct SndXferi {
    pub(crate) result: i64,
    pub(crate) buf: *mut std::ffi::c_void,
    pub(crate) frames: u64,
}

impl_zeroed_default!(SndPcmInfo, SndPcmStatus, SndPcmSwParams, SndXferi);

pub(crate) const SNDRV_PCM_IOCTL_INFO: u32 = ior::<SndPcmInfo>(b'A', 0x01);
pub(crate) const SNDRV_PCM_IOCTL_HW_PARAMS: u32 = iowr::<SndPcmHwParams>(b'A', 0x11);
pub(crate) const SNDRV_PCM_IOCTL_SW_PARAMS: u32 = iowr::<SndPcmSwParams>(b'A', 0x13);
pub(crate) const SNDRV_PCM_IOCTL_STATUS: u32 = ior::<SndPcmStatus>(b'A', 0x20);
pub(crate) const SNDRV_PCM_IOCTL_PREPARE: u32 = io_none(b'A', 0x40);
pub(crate) const SNDRV_PCM_IOCTL_START: u32 = io_none(b'A', 0x42);
pub(crate) const SNDRV_PCM_IOCTL_DROP: u32 = io_none(b'A', 0x43);
pub(crate) const SNDRV_PCM_IOCTL_WRITEI_FRAMES: u32 = iow::<SndXferi>(b'A', 0x50);
pub(crate) const SNDRV_PCM_IOCTL_READI_FRAMES: u32 = ior::<SndXferi>(b'A', 0x51);

#[cfg(target_pointer_width = "64")]
const _: () = {
    assert!(size_of::<SndCtlCardInfo>() == 376 && offset_of!(SndCtlCardInfo, id) == 8);
    assert!(
        size_of::<SndCtlElemId>() == 64
            && offset_of!(SndCtlElemId, name) == 16
            && offset_of!(SndCtlElemId, index) == 60
    );
    assert!(size_of::<SndCtlEvent>() == 72 && offset_of!(SndCtlEvent, elem) == 4);
    assert!(
        size_of::<SndCtlElemList>() == 80
            && offset_of!(SndCtlElemList, pids) == 16
            && offset_of!(SndCtlElemList, reserved) == 24
    );
    assert!(
        size_of::<SndCtlElemInfo>() == 272
            && offset_of!(SndCtlElemInfo, elem_type) == 64
            && offset_of!(SndCtlElemInfo, value) == 80
            && offset_of!(SndCtlElemInfo, reserved) == 208
    );
    assert!(
        offset_of!(SndCtlElemInfoEnumerated, items) == 0
            && offset_of!(SndCtlElemInfoEnumerated, item) == 4
            && offset_of!(SndCtlElemInfoEnumerated, name) == 8
            && offset_of!(SndCtlElemInfoEnumerated, names_ptr) == 72
            && offset_of!(SndCtlElemInfoEnumerated, names_length) == 80
    );
    assert!(
        size_of::<SndCtlElemValue>() == 1224
            && offset_of!(SndCtlElemValue, indirect) == 64
            && offset_of!(SndCtlElemValue, value) == 72
            && offset_of!(SndCtlElemValue, reserved) == 1096
    );
    assert!(
        size_of::<SndCtlTlvHeader>() == 8
            && offset_of!(SndCtlTlvBuf, length) == 4
            && offset_of!(SndCtlTlvBuf, tlv) == 8
    );
    assert!(SNDRV_CTL_IOCTL_CARD_INFO == 0x8178_5501);
    assert!(SNDRV_CTL_IOCTL_ELEM_LIST == 0xC050_5510);
    assert!(SNDRV_CTL_IOCTL_ELEM_INFO == 0xC110_5511);
    assert!(SNDRV_CTL_IOCTL_ELEM_READ == 0xC4C8_5512);
    assert!(SNDRV_CTL_IOCTL_ELEM_WRITE == 0xC4C8_5513);
    assert!(SNDRV_CTL_IOCTL_ELEM_LOCK == 0x4040_5514);
    assert!(SNDRV_CTL_IOCTL_ELEM_UNLOCK == 0x4040_5515);
    assert!(SNDRV_CTL_IOCTL_SUBSCRIBE_EVENTS == 0xC004_5516);
    assert!(SNDRV_CTL_IOCTL_TLV_READ == 0xC008_551A);

    assert!(
        size_of::<SndPcmInfo>() == 288
            && offset_of!(SndPcmInfo, device) == 0
            && offset_of!(SndPcmInfo, subdevice) == 4
            && offset_of!(SndPcmInfo, stream) == 8
            && offset_of!(SndPcmInfo, card) == 12
            && offset_of!(SndPcmInfo, id) == 16
            && offset_of!(SndPcmInfo, name) == 80
    );
    assert!(
        size_of::<SndPcmStatus>() == 152
            && offset_of!(SndPcmStatus, state) == 0
            && offset_of!(SndPcmStatus, delay) == 56
            && offset_of!(SndPcmStatus, avail) == 64
    );
    assert!(size_of::<SndMask>() == 32);
    assert!(size_of::<SndInterval>() == 12);
    assert!(size_of::<SndPcmHwParams>() == 608);
    assert!(offset_of!(SndPcmHwParams, masks) == 4);
    assert!(offset_of!(SndPcmHwParams, intervals) == 260);
    assert!(offset_of!(SndPcmHwParams, rmask) == 512);
    assert!(offset_of!(SndPcmHwParams, rate_num) == 528);
    assert!(offset_of!(SndPcmHwParams, rate_den) == 532);
    assert!(offset_of!(SndPcmHwParams, fifo_size) == 536);
    assert!(size_of::<SndPcmSwParams>() == 136);
    assert!(offset_of!(SndPcmSwParams, avail_min) == 16);
    assert!(offset_of!(SndPcmSwParams, start_threshold) == 32);
    assert!(offset_of!(SndPcmSwParams, stop_threshold) == 40);
    assert!(offset_of!(SndPcmSwParams, silence_threshold) == 48);
    assert!(offset_of!(SndPcmSwParams, silence_size) == 56);
    assert!(offset_of!(SndPcmSwParams, boundary) == 64);
    assert!(size_of::<SndXferi>() == 24);
    assert!(
        offset_of!(SndXferi, result) == 0
            && offset_of!(SndXferi, buf) == 8
            && offset_of!(SndXferi, frames) == 16
    );
    assert!(SNDRV_PCM_IOCTL_INFO == 0x8120_4101);
    assert!(SNDRV_PCM_IOCTL_HW_PARAMS == 0xC260_4111);
    assert!(SNDRV_PCM_IOCTL_SW_PARAMS == 0xC088_4113);
    assert!(SNDRV_PCM_IOCTL_STATUS == 0x8098_4120);
    assert!(SNDRV_PCM_IOCTL_PREPARE == 0x0000_4140);
    assert!(SNDRV_PCM_IOCTL_START == 0x0000_4142);
    assert!(SNDRV_PCM_IOCTL_DROP == 0x0000_4143);
    assert!(SNDRV_PCM_IOCTL_WRITEI_FRAMES == 0x4018_4150);
    assert!(SNDRV_PCM_IOCTL_READI_FRAMES == 0x8018_4151);
};

// --- Pure cross-platform slot validation and card discovery ---

pub(crate) fn validate_ctl_slot_count(
    elem_type: i32,
    count: u32,
    name: &str,
) -> Result<usize, String> {
    let cap = match elem_type {
        SNDRV_CTL_ELEM_TYPE_INTEGER | SNDRV_CTL_ELEM_TYPE_BOOLEAN => 128,
        SNDRV_CTL_ELEM_TYPE_INTEGER64 => 64,
        other => return Err(format!("control '{name}' unsupported type {other}")),
    };
    let c = count as usize;
    if c == 0 || c > cap {
        Err(format!("control '{name}' count {count} outside 1..={cap}"))
    } else {
        Ok(c)
    }
}

/// Discover the unique ALSA card whose `id` matches exactly; fails on unreadable IDs.
pub fn find_alsa_card_in(sound_sysfs_root: &Path, card_id_match: &str) -> Result<u32, String> {
    if card_id_match.is_empty() {
        return Err("card_id_match must not be empty".into());
    }
    let mut cards: Vec<(u32, PathBuf)> = Vec::new();
    for entry in fs::read_dir(sound_sysfs_root)
        .map_err(|e| format!("list {}: {e}", sound_sysfs_root.display()))?
    {
        let entry = entry.map_err(|e| format!("read {}: {e}", sound_sysfs_root.display()))?;
        if let Some(idx) = entry
            .file_name()
            .to_str()
            .and_then(|s| s.strip_prefix("card"))
            .and_then(|n| n.parse::<u32>().ok())
        {
            cards.push((idx, entry.path().join("id")));
        }
    }
    cards.sort_by_key(|(idx, _)| *idx);
    let mut matched = Vec::new();
    for (idx, p) in cards {
        let raw = fs::read_to_string(&p).map_err(|e| format!("read {}: {e}", p.display()))?;
        if raw.trim() == card_id_match {
            matched.push(idx);
        }
    }
    match matched.as_slice() {
        [] => Err(format!(
            "no ALSA card '{card_id_match}' in {}",
            sound_sysfs_root.display()
        )),
        [idx] => Ok(*idx),
        many => Err(format!("ambiguous ALSA card '{card_id_match}': {many:?}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_snd_mask_is_single_and_slot_counts() {
        let m = SndMask::single(SNDRV_PCM_FORMAT_S32_LE);
        assert!(m.is_single(SNDRV_PCM_FORMAT_S32_LE));
        assert!(!m.is_single(0));
        let mut wide = m;
        wide.bits[0] |= 1 << 2; // S16_LE alongside S32_LE must be rejected!
        assert!(!wide.is_single(SNDRV_PCM_FORMAT_S32_LE));
        assert!(!SndMask::any().is_single(SNDRV_PCM_ACCESS_RW_INTERLEAVED));

        assert_eq!(validate_ctl_slot_count(SNDRV_CTL_ELEM_TYPE_INTEGER, 1, "x").unwrap(), 1);
        assert_eq!(validate_ctl_slot_count(SNDRV_CTL_ELEM_TYPE_INTEGER, 128, "x").unwrap(), 128);
        assert!(validate_ctl_slot_count(SNDRV_CTL_ELEM_TYPE_INTEGER, 0, "x").is_err());
        assert!(validate_ctl_slot_count(SNDRV_CTL_ELEM_TYPE_INTEGER, 129, "x").is_err());
        assert_eq!(validate_ctl_slot_count(SNDRV_CTL_ELEM_TYPE_INTEGER64, 64, "x").unwrap(), 64);
        assert!(validate_ctl_slot_count(SNDRV_CTL_ELEM_TYPE_INTEGER64, 65, "x").is_err());
        assert_eq!(validate_ctl_slot_count(SNDRV_CTL_ELEM_TYPE_BOOLEAN, 2, "x").unwrap(), 2);
    }
}
