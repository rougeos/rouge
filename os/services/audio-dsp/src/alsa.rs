// SPDX-License-Identifier: MIT
//! Zero-dependency Linux ALSA Control & TLV UAPI, pure integer `cdB` ceiling math,
//! and card discovery (Stage C1a). Zero floats, zero PCM capture, zero write cache.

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
pub mod linux;

// --- Linux asm-generic/ioctl.h encoding (x86_64 & aarch64) ---

const fn ioc(dir: u32, ty: u8, nr: u8, size: usize) -> u32 {
    (dir << 30) | ((size as u32) << 16) | ((ty as u32) << 8) | (nr as u32)
}
const fn ior<T>(ty: u8, nr: u8) -> u32 { ioc(2, ty, nr, size_of::<T>()) }
const fn iow<T>(ty: u8, nr: u8) -> u32 { ioc(1, ty, nr, size_of::<T>()) }
const fn iowr<T>(ty: u8, nr: u8) -> u32 { ioc(3, ty, nr, size_of::<T>()) }

pub const SNDRV_CTL_ELEM_TYPE_BOOLEAN: i32 = 1;
pub const SNDRV_CTL_ELEM_TYPE_INTEGER: i32 = 2;
pub const SNDRV_CTL_ELEM_TYPE_INTEGER64: i32 = 6;
pub const SNDRV_CTL_ELEM_ACCESS_TLV_READ: u32 = 1 << 4;
pub const SNDRV_CTL_TLVT_CONTAINER: u32 = 0;
pub const SNDRV_CTL_TLVT_DB_SCALE: u32 = 1;
pub const SNDRV_CTL_TLVD_DB_SCALE_MASK: u32 = 0xffff;
pub const SNDRV_CTL_TLVD_DB_SCALE_MUTE: u32 = 0x10000;
pub const SNDRV_CTL_EVENT_MASK_VALUE: u32 = 1 << 0;
pub const SNDRV_CTL_EVENT_MASK_INFO: u32 = 1 << 1;
pub const SNDRV_CTL_EVENT_MASK_TLV: u32 = 1 << 3;
pub const SNDRV_CTL_EVENT_MASK_REMOVE: u32 = !0u32;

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
pub struct SndCtlCardInfo {
    pub card: i32,
    pub pad: i32,
    pub id: [u8; 16],
    pub driver: [u8; 16],
    pub name: [u8; 32],
    pub longname: [u8; 80],
    pub reserved_: [u8; 16],
    pub mixername: [u8; 80],
    pub components: [u8; 128],
}
impl Default for SndCtlCardInfo {
    fn default() -> Self {
        // SAFETY: All fields are plain kernel UAPI POD types.
        let mut s: Self = unsafe { std::mem::zeroed() };
        s.card = -1;
        s
    }
}
impl SndCtlCardInfo { pub fn id_str(&self) -> &str { cstr_slice(&self.id) } }

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SndCtlElemId {
    pub numid: u32,
    pub iface: i32,
    pub device: u32,
    pub subdevice: u32,
    pub name: [u8; 44],
    pub index: u32,
}
impl SndCtlElemId { pub fn name_str(&self) -> &str { cstr_slice(&self.name) } }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SndCtlEventElem { pub mask: u32, pub id: SndCtlElemId }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SndCtlEvent { pub event_type: i32, pub elem: SndCtlEventElem }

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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SndCtlElemInfoInteger { pub min: i64, pub max: i64, pub step: i64 }

#[repr(C)]
#[derive(Clone, Copy)]
pub union SndCtlElemInfoValue { pub integer: SndCtlElemInfoInteger, pub raw: [u8; 128] }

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
impl SndCtlElemInfo {
    pub fn integer_range(&self) -> Option<(i64, i64, i64)> {
        if matches!(self.elem_type, SNDRV_CTL_ELEM_TYPE_INTEGER | SNDRV_CTL_ELEM_TYPE_INTEGER64) {
            // SAFETY: INTEGER (LP64 long) and INTEGER64 (i64) share `{ i64; 3 }` at offset 0.
            let r = unsafe { self.value.integer };
            Some((r.min, r.max, r.step))
        } else { None }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub union SndCtlElemValueUnion { pub integer: [i64; 128], pub integer64: [i64; 64], pub bytes: [u8; 512] }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SndCtlElemValue {
    pub id: SndCtlElemId,
    pub indirect: u32,
    pub value: SndCtlElemValueUnion,
    pub reserved: [u8; 128],
}
impl_zeroed_default!(SndCtlElemId, SndCtlElemList, SndCtlElemInfo, SndCtlElemValue);
impl SndCtlElemValue {
    pub fn set_int_slot(&mut self, elem_type: i32, idx: usize, v: i64) {
        // SAFETY: `value` is a plain-data C union initialized to zero bytes.
        if elem_type == SNDRV_CTL_ELEM_TYPE_INTEGER64 && idx < 64 {
            unsafe { self.value.integer64[idx] = v; }
        } else if elem_type != SNDRV_CTL_ELEM_TYPE_INTEGER64 && idx < 128 {
            unsafe { self.value.integer[idx] = v; }
        }
    }

    pub fn get_int_slot(&self, elem_type: i32, idx: usize) -> i64 {
        // SAFETY: `value` is a plain-data C union initialized to zero bytes.
        if elem_type == SNDRV_CTL_ELEM_TYPE_INTEGER64 && idx < 64 {
            unsafe { self.value.integer64[idx] }
        } else if elem_type != SNDRV_CTL_ELEM_TYPE_INTEGER64 && idx < 128 {
            unsafe { self.value.integer[idx] }
        } else {
            0
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct SndCtlTlvHeader {
    pub numid: u32,
    pub length: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SndCtlTlvBuf {
    pub numid: u32,
    pub length: u32,
    pub tlv: [u32; 16],
}
impl SndCtlTlvBuf {
    pub fn for_numid(numid: u32) -> Self {
        Self { numid, length: (16 * size_of::<u32>()) as u32, tlv: [0; 16] }
    }
}

pub const SNDRV_CTL_IOCTL_CARD_INFO: u32 = ior::<SndCtlCardInfo>(b'U', 0x01);
pub const SNDRV_CTL_IOCTL_ELEM_LIST: u32 = iowr::<SndCtlElemList>(b'U', 0x10);
pub const SNDRV_CTL_IOCTL_ELEM_INFO: u32 = iowr::<SndCtlElemInfo>(b'U', 0x11);
pub const SNDRV_CTL_IOCTL_ELEM_READ: u32 = iowr::<SndCtlElemValue>(b'U', 0x12);
pub const SNDRV_CTL_IOCTL_ELEM_WRITE: u32 = iowr::<SndCtlElemValue>(b'U', 0x13);
pub const SNDRV_CTL_IOCTL_ELEM_LOCK: u32 = iow::<SndCtlElemId>(b'U', 0x14);
pub const SNDRV_CTL_IOCTL_ELEM_UNLOCK: u32 = iow::<SndCtlElemId>(b'U', 0x15);
pub const SNDRV_CTL_IOCTL_SUBSCRIBE_EVENTS: u32 = iowr::<i32>(b'U', 0x16);
pub const SNDRV_CTL_IOCTL_TLV_READ: u32 = iowr::<SndCtlTlvHeader>(b'U', 0x1a);

#[cfg(target_pointer_width = "64")]
const _: () = {
    assert!(size_of::<SndCtlCardInfo>() == 376 && offset_of!(SndCtlCardInfo, id) == 8);
    assert!(size_of::<SndCtlElemId>() == 64 && offset_of!(SndCtlElemId, name) == 16 && offset_of!(SndCtlElemId, index) == 60);
    assert!(size_of::<SndCtlEvent>() == 72 && offset_of!(SndCtlEvent, elem) == 4);
    assert!(size_of::<SndCtlElemList>() == 80 && offset_of!(SndCtlElemList, pids) == 16 && offset_of!(SndCtlElemList, reserved) == 24);
    assert!(size_of::<SndCtlElemInfo>() == 272 && offset_of!(SndCtlElemInfo, elem_type) == 64 && offset_of!(SndCtlElemInfo, value) == 80 && offset_of!(SndCtlElemInfo, reserved) == 208);
    assert!(size_of::<SndCtlElemValue>() == 1224 && offset_of!(SndCtlElemValue, indirect) == 64 && offset_of!(SndCtlElemValue, value) == 72 && offset_of!(SndCtlElemValue, reserved) == 1096);
    assert!(size_of::<SndCtlTlvHeader>() == 8 && offset_of!(SndCtlTlvBuf, length) == 4 && offset_of!(SndCtlTlvBuf, tlv) == 8);
    assert!(SNDRV_CTL_IOCTL_CARD_INFO == 0x8178_5501);
    assert!(SNDRV_CTL_IOCTL_ELEM_LIST == 0xC050_5510);
    assert!(SNDRV_CTL_IOCTL_ELEM_INFO == 0xC110_5511);
    assert!(SNDRV_CTL_IOCTL_ELEM_READ == 0xC4C8_5512);
    assert!(SNDRV_CTL_IOCTL_ELEM_WRITE == 0xC4C8_5513);
    assert!(SNDRV_CTL_IOCTL_ELEM_LOCK == 0x4040_5514);
    assert!(SNDRV_CTL_IOCTL_ELEM_UNLOCK == 0x4040_5515);
    assert!(SNDRV_CTL_IOCTL_SUBSCRIBE_EVENTS == 0xC004_5516);
    assert!(SNDRV_CTL_IOCTL_TLV_READ == 0xC008_551A);
};

// --- Pure cross-platform TLV, integer cdB ceiling math, and discovery helpers ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TlvDbScale {
    pub min_cdb: i32,
    pub step_cdb: i32,
    pub min_is_mute: bool,
}

fn parse_db_scale_item(item: &[u32]) -> Result<TlvDbScale, String> {
    if item.len() < 4 || item[0] != SNDRV_CTL_TLVT_DB_SCALE || item[1] != 8 {
        return Err("invalid ALSA DB_SCALE TLV item".into());
    }
    let word = item[3];
    if (word & !(SNDRV_CTL_TLVD_DB_SCALE_MASK | SNDRV_CTL_TLVD_DB_SCALE_MUTE)) != 0 {
        return Err(format!("unknown DB_SCALE TLV flags 0x{word:08x}"));
    }
    let step_cdb = (word & SNDRV_CTL_TLVD_DB_SCALE_MASK) as i32;
    if step_cdb <= 0 {
        return Err(format!("DB_SCALE step_cdb must be > 0, got {step_cdb}"));
    }
    Ok(TlvDbScale { min_cdb: item[2] as i32, step_cdb, min_is_mute: (word & SNDRV_CTL_TLVD_DB_SCALE_MUTE) != 0 })
}

/// Parse ALSA `DB_SCALE` TLV or a single-item `CONTAINER` wrapping `DB_SCALE` (I1).
pub fn parse_tlv_db_scale(words: &[u32]) -> Result<TlvDbScale, String> {
    if words.len() < 2 { return Err("ALSA TLV too short".into()); }
    let byte_len = words[1] as usize;
    if byte_len % 4 != 0 || 2 + byte_len / 4 > words.len() {
        return Err(format!("invalid ALSA TLV byte length {byte_len}"));
    }
    let end = 2 + byte_len / 4;
    match words[0] {
        SNDRV_CTL_TLVT_DB_SCALE => parse_db_scale_item(&words[..end]),
        SNDRV_CTL_TLVT_CONTAINER => {
            let inner = &words[2..end];
            if inner.len() != 4 {
                return Err(format!("TLV container must wrap one DB_SCALE (got {} words)", inner.len()));
            }
            parse_db_scale_item(inner)
        }
        other => Err(format!("unsupported ALSA TLV type {other}")),
    }
}

/// Exact physical gain (`cdB`) of `raw` on a control with minimum `min` and `tlv` (I1).
pub fn gain_cdb_checked(raw: i64, min: i64, tlv: TlvDbScale) -> Result<i64, String> {
    if raw < min || tlv.step_cdb <= 0 {
        return Err(format!("invalid gain_cdb args raw={raw} min={min} step={}", tlv.step_cdb));
    }
    let gain = ((raw as i128) - (min as i128))
        .checked_mul(i128::from(tlv.step_cdb))
        .and_then(|v| v.checked_add(i128::from(tlv.min_cdb)))
        .ok_or_else(|| format!("overflow computing gain_cdb({raw})"))?;
    i64::try_from(gain).map_err(|_| format!("gain_cdb({raw}) out of i64 range"))
}

/// Validate control `[min, max, step]` and `tlv` before every use with ZERO tolerance (I1).
#[allow(clippy::too_many_arguments)]
pub fn validate_volume_mapping(
    min: i64, max: i64, step: i64, tlv: TlvDbScale,
    expected_step_cdb: i32, safe_gain_cdb: i32, max_gain_cdb: i32, require_zero_db_top: bool,
) -> Result<i64, String> {
    if min > max || step < 0 {
        return Err(format!("invalid range {min}..={max} step={step}"));
    }
    let raw_step = if step == 0 { 1 } else { step };
    if tlv.step_cdb <= 0 || tlv.step_cdb != expected_step_cdb {
        return Err(format!("TLV step_cdb {} != profile {expected_step_cdb}", tlv.step_cdb));
    }
    if safe_gain_cdb > max_gain_cdb || max_gain_cdb > 0 {
        return Err(format!("invalid gain bounds safe={safe_gain_cdb} max={max_gain_cdb}"));
    }
    if safe_gain_cdb < tlv.min_cdb && !tlv.min_is_mute {
        return Err(format!("min_cdb {} cannot represent safe {safe_gain_cdb}", tlv.min_cdb));
    }
    if require_zero_db_top {
        if ((max as i128) - (min as i128)) % i128::from(raw_step) != 0 {
            return Err(format!("unlocked max {max} not on min {min} + k*{raw_step} grid"));
        }
        let top = gain_cdb_checked(max, min, tlv)?;
        if top != 0 {
            return Err(format!("unlocked top gain_cdb({max}) = {top} cdB (expected 0)"));
        }
        if max_gain_cdb < tlv.min_cdb && !tlv.min_is_mute {
            return Err(format!("min_cdb {} cannot represent max {max_gain_cdb}", tlv.min_cdb));
        }
    }
    Ok(raw_step)
}

/// Single gain-write gate (I1): largest legal `raw = min + k * raw_step <= max` with
/// `gain_cdb(raw) <= target_cdb.min(max_gain_cdb).min(0)`. Pure integer, zero tolerance.
pub fn resolve_gain_write_raw_cdb(
    target_cdb: i32, safe_gain_cdb: i32, max_gain_cdb: i32,
    min: i64, max: i64, raw_step: i64, tlv: TlvDbScale,
) -> Result<i64, String> {
    if min > max || raw_step <= 0 || tlv.step_cdb <= 0 || safe_gain_cdb > max_gain_cdb || max_gain_cdb > 0 {
        return Err("invalid gain mapping parameters".into());
    }
    let eff = target_cdb.min(max_gain_cdb).min(0);
    if eff < tlv.min_cdb {
        return if tlv.min_is_mute { Ok(min) } else { Err(format!("target {eff} < min_cdb {} without mute", tlv.min_cdb)) };
    }
    let delta = i128::from(eff) - i128::from(tlv.min_cdb);
    let grid = i128::from(raw_step).checked_mul(i128::from(tlv.step_cdb)).ok_or("grid overflow")?;
    let k = (delta / grid).min(((max as i128) - (min as i128)) / i128::from(raw_step));
    let raw_128 = i128::from(min).checked_add(k.checked_mul(i128::from(raw_step)).ok_or("step overflow")?).ok_or("raw overflow")?;
    let raw = i64::try_from(raw_128).map_err(|_| "raw out of i64 range")?;
    let actual = gain_cdb_checked(raw, min, tlv)?;
    if raw < min || raw > max || ((raw as i128) - (min as i128)) % i128::from(raw_step) != 0
        || actual > i64::from(eff) || actual > i64::from(max_gain_cdb) || actual > 0
    {
        return Err(format!("resolved raw {raw} ({actual} cdB) violates ceiling {eff} cdB"));
    }
    Ok(raw)
}

pub fn validate_ctl_slot_count(elem_type: i32, count: u32, name: &str) -> Result<usize, String> {
    let cap = match elem_type {
        SNDRV_CTL_ELEM_TYPE_INTEGER | SNDRV_CTL_ELEM_TYPE_BOOLEAN => 128,
        SNDRV_CTL_ELEM_TYPE_INTEGER64 => 64,
        other => return Err(format!("control '{name}' unsupported type {other}")),
    };
    let c = count as usize;
    if c == 0 || c > cap { Err(format!("control '{name}' count {count} outside 1..={cap}")) } else { Ok(c) }
}

pub fn unlock_magic_for_range(unlock_magic: u32, min: i64, max: i64) -> Result<i64, String> {
    if min > max { return Err(format!("unlock inverted range {min}..={max}")); }
    let (u, s) = (i64::from(unlock_magic), i64::from(unlock_magic as i32));
    if (min..=max).contains(&u) { Ok(u) } else if (min..=max).contains(&s) { Ok(s) }
    else { Err(format!("unlock_magic {unlock_magic} outside {min}..={max}")) }
}

/// Accept ONLY `raw == 0` as idle; reject `raw < 0` and invalid values (I8).
pub fn decode_activity_rate(elem_type: i32, raw: i64) -> Result<u32, String> {
    if raw < 0 { return Err(format!("activity control negative value {raw}")); }
    if raw == 0 { return Ok(0); }
    match elem_type {
        SNDRV_CTL_ELEM_TYPE_BOOLEAN if raw == 1 => Ok(1),
        SNDRV_CTL_ELEM_TYPE_INTEGER | SNDRV_CTL_ELEM_TYPE_INTEGER64 if (8_000..=192_000).contains(&raw) => Ok(raw as u32),
        _ => Err(format!("activity control invalid value {raw} for type {elem_type}")),
    }
}

/// Discover the unique ALSA card whose `id` matches exactly; fails on unreadable IDs (I8).
pub fn find_alsa_card_in(sound_sysfs_root: &Path, card_id_match: &str) -> Result<u32, String> {
    if card_id_match.is_empty() { return Err("card_id_match must not be empty".into()); }
    let mut cards: Vec<(u32, PathBuf)> = Vec::new();
    for entry in fs::read_dir(sound_sysfs_root).map_err(|e| format!("list {}: {e}", sound_sysfs_root.display()))? {
        let entry = entry.map_err(|e| format!("read {}: {e}", sound_sysfs_root.display()))?;
        if let Some(idx) = entry.file_name().to_str().and_then(|s| s.strip_prefix("card")).and_then(|n| n.parse::<u32>().ok()) {
            cards.push((idx, entry.path().join("id")));
        }
    }
    cards.sort_by_key(|(idx, _)| *idx);
    let mut matched = Vec::new();
    for (idx, p) in cards {
        let raw = fs::read_to_string(&p).map_err(|e| format!("read {}: {e}", p.display()))?;
        if raw.trim() == card_id_match { matched.push(idx); }
    }
    match matched.as_slice() {
        [] => Err(format!("no ALSA card '{card_id_match}' in {}", sound_sysfs_root.display())),
        [idx] => Ok(*idx),
        many => Err(format!("ambiguous ALSA card '{card_id_match}': {many:?}")),
    }
}

/// Per-driver ALSA volume control descriptor with ZERO write cache (I2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VolumeControl {
    pub id: SndCtlElemId,
    pub elem_type: i32,
    pub count: usize,
    pub min: i64,
    pub max: i64,
    pub raw_step: i64,
    pub tlv: TlvDbScale,
}
impl VolumeControl {
    /// Placeholder carrying only `id` until `query_vol` populates verified metadata (F2).
    pub fn placeholder(id: SndCtlElemId) -> Self {
        Self {
            id, elem_type: 0, count: 0, min: 0, max: 0, raw_step: 1,
            tlv: TlvDbScale { min_cdb: 0, step_cdb: 1, min_is_mute: false },
        }
    }
}

pub fn build_ctl_elem_value(ctl: &VolumeControl, raw: i64) -> SndCtlElemValue {
    let mut val = SndCtlElemValue { id: ctl.id, ..SndCtlElemValue::default() };
    for slot in 0..ctl.count { val.set_int_slot(ctl.elem_type, slot, raw); }
    val
}

pub fn verify_ctl_readback(ctl: &VolumeControl, val: &SndCtlElemValue, expected: i64) -> Result<(), String> {
    if val.id.numid != ctl.id.numid {
        return Err(format!("readback numid mismatch on '{}'", ctl.id.name_str()));
    }
    for slot in 0..ctl.count {
        let got = val.get_int_slot(ctl.elem_type, slot);
        if got != expected {
            return Err(format!("readback mismatch '{}'[{slot}]: {got} != {expected}", ctl.id.name_str()));
        }
    }
    Ok(())
}

/// Raise controls to `max_gain_cdb` with ZERO cache and readback verification,
/// stopping IMMEDIATELY on first failure; readback mismatches are always `Fatal` (I4, F4).
pub fn raise_controls_to_ceiling_err<W, R>(
    controls: &[VolumeControl], safe_gain_cdb: i32, max_gain_cdb: i32,
    mut write_ctl: W, mut read_ctl: R,
) -> Result<(), crate::LeaseError>
where
    W: FnMut(&VolumeControl, &SndCtlElemValue) -> Result<(), crate::LeaseError>,
    R: FnMut(&VolumeControl) -> Result<SndCtlElemValue, crate::LeaseError>,
{
    for ctl in controls {
        let raw = resolve_gain_write_raw_cdb(max_gain_cdb, safe_gain_cdb, max_gain_cdb, ctl.min, ctl.max, ctl.raw_step, ctl.tlv)
            .map_err(crate::LeaseError::Fatal)?;
        write_ctl(ctl, &build_ctl_elem_value(ctl, raw))?;
        let val = read_ctl(ctl)?;
        verify_ctl_readback(ctl, &val, raw).map_err(crate::LeaseError::Fatal)?;
    }
    Ok(())
}

/// Raise controls to `max_gain_cdb` with ZERO cache and readback verification (string-error wrapper).
pub fn raise_controls_to_ceiling<W, R>(
    controls: &[VolumeControl], safe_gain_cdb: i32, max_gain_cdb: i32,
    mut write_ctl: W, mut read_ctl: R,
) -> Result<(), String>
where
    W: FnMut(&VolumeControl, &SndCtlElemValue) -> Result<(), String>,
    R: FnMut(&VolumeControl) -> Result<SndCtlElemValue, String>,
{
    raise_controls_to_ceiling_err(
        controls, safe_gain_cdb, max_gain_cdb,
        |c, v| write_ctl(c, v).map_err(crate::LeaseError::Fatal),
        |c| read_ctl(c).map_err(crate::LeaseError::Fatal),
    ).map_err(crate::LeaseError::into_message)
}

/// Clamp EVERY control to `safe_gain_cdb` with ZERO cache, attempting all controls.
/// Any readback mismatch or `Fatal` error makes the combined result `LeaseError::Fatal` (F4).
pub fn clamp_controls_to_safe_err<W, R>(
    controls: &mut [VolumeControl], safe_gain_cdb: i32, max_gain_cdb: i32,
    verify_readback: bool, mut write_safe_ctl: W, mut read_ctl: R,
) -> Result<(), crate::LeaseError>
where
    W: FnMut(&mut VolumeControl, i32, i32) -> Result<i64, crate::LeaseError>,
    R: FnMut(&VolumeControl) -> Result<SndCtlElemValue, crate::LeaseError>,
{
    let (mut errors, mut any_fatal) = (Vec::new(), false);
    let mut rec = |e: crate::LeaseError| {
        if matches!(e, crate::LeaseError::Fatal(_)) { any_fatal = true; }
        errors.push(e.into_message());
    };
    for ctl in controls.iter_mut() {
        match write_safe_ctl(ctl, safe_gain_cdb, max_gain_cdb) {
            Ok(exp) if verify_readback => match read_ctl(ctl) {
                Ok(v) => if let Err(e) = verify_ctl_readback(ctl, &v, exp) { rec(crate::LeaseError::Fatal(e)); },
                Err(e) => rec(e),
            },
            Ok(_) => {}
            Err(e) => rec(e),
        }
    }
    if errors.is_empty() { Ok(()) }
    else if any_fatal { Err(crate::LeaseError::Fatal(errors.join("; "))) }
    else { Err(crate::LeaseError::Transient(errors.join("; "))) }
}

/// Clamp EVERY control to `safe_gain_cdb` with ZERO cache (string-error wrapper).
pub fn clamp_controls_to_safe<W, R>(
    controls: &mut [VolumeControl], safe_gain_cdb: i32, max_gain_cdb: i32,
    verify_readback: bool, mut write_safe_ctl: W, mut read_ctl: R,
) -> Result<(), String>
where
    W: FnMut(&mut VolumeControl, i32, i32) -> Result<i64, String>,
    R: FnMut(&VolumeControl) -> Result<SndCtlElemValue, String>,
{
    clamp_controls_to_safe_err(
        controls, safe_gain_cdb, max_gain_cdb, verify_readback,
        |c, s, m| write_safe_ctl(c, s, m).map_err(crate::LeaseError::Fatal),
        |c| read_ctl(c).map_err(crate::LeaseError::Fatal),
    ).map_err(crate::LeaseError::into_message)
}
