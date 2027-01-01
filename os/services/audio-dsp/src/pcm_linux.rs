// SPDX-License-Identifier: GPL-3.0-only
//! Linux LP64 ALSA PCM & v2 `"Speaker Protection"` lease backend (`T600`).
//!
//! Zero external crates: talks directly to `/dev/snd/controlC*` and `/dev/snd/pcmC*`
//! via Linux UAPI ioctls (`O_NONBLOCK | O_NOFOLLOW | O_CLOEXEC`).

use std::collections::HashSet;
use std::ffi::{c_int, c_ulong, c_void};
use std::fs::{File, OpenOptions};
use std::io;
use std::os::fd::AsRawFd;
use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use crate::alsa::linux::{
    boottime_ns, drain_stop_event_fd, ensure_stop_event_fd, install_signal_handlers,
    ioctl_noarg_retry_stoppable, ioctl_noarg_retry_teardown, ioctl_once, ioctl_retry_stoppable,
    ioctl_retry_teardown, poll, read, retry_unlock_ioctl, sleep_stoppable_ms, PollFd, EAGAIN,
    EBUSY, EINTR, ENODEV, EPIPE, ESTRPIPE, ETIMEDOUT, MAX_CTL_ELEMENTS, MAX_ENUM_RETRIES,
    O_CLOEXEC_LINUX, O_NOFOLLOW_LINUX, O_NONBLOCK_LINUX, POLLERR, POLLHUP, POLLIN, POLLNVAL,
    POLLOUT, STOP_REQUESTED,
};
use crate::alsa::{
    find_alsa_card_in, validate_ctl_slot_count, SndCtlCardInfo, SndCtlElemId, SndCtlElemInfo,
    SndCtlElemList, SndCtlElemValue, SndCtlEvent, SndCtlEventElem, SndCtlTlvBuf, SndMask,
    SndPcmHwParams, SndPcmInfo, SndPcmStatus, SndPcmSwParams, SndXferi,
    SNDRV_CTL_ELEM_ACCESS_TLV_READ, SNDRV_CTL_ELEM_IFACE_MIXER, SNDRV_CTL_ELEM_IFACE_PCM,
    SNDRV_CTL_ELEM_TYPE_BOOLEAN, SNDRV_CTL_ELEM_TYPE_ENUMERATED, SNDRV_CTL_ELEM_TYPE_INTEGER,
    SNDRV_CTL_ELEM_TYPE_INTEGER64, SNDRV_CTL_IOCTL_CARD_INFO, SNDRV_CTL_IOCTL_ELEM_INFO,
    SNDRV_CTL_IOCTL_ELEM_LIST, SNDRV_CTL_IOCTL_ELEM_LOCK, SNDRV_CTL_IOCTL_ELEM_READ,
    SNDRV_CTL_IOCTL_ELEM_UNLOCK, SNDRV_CTL_IOCTL_ELEM_WRITE, SNDRV_CTL_IOCTL_SUBSCRIBE_EVENTS,
    SNDRV_CTL_IOCTL_TLV_READ, SNDRV_PCM_ACCESS_RW_INTERLEAVED, SNDRV_PCM_FORMAT_S16_LE,
    SNDRV_PCM_FORMAT_S32_LE,
    SNDRV_PCM_HW_PARAM_ACCESS, SNDRV_PCM_HW_PARAM_BUFFER_SIZE, SNDRV_PCM_HW_PARAM_CHANNELS,
    SNDRV_PCM_HW_PARAM_FORMAT, SNDRV_PCM_HW_PARAM_PERIOD_SIZE, SNDRV_PCM_HW_PARAM_RATE,
    SNDRV_PCM_HW_PARAM_SUBFORMAT, SNDRV_PCM_IOCTL_DROP, SNDRV_PCM_IOCTL_HW_PARAMS,
    SNDRV_PCM_IOCTL_INFO, SNDRV_PCM_IOCTL_PREPARE, SNDRV_PCM_IOCTL_READI_FRAMES,
    SNDRV_PCM_IOCTL_START, SNDRV_PCM_IOCTL_STATUS, SNDRV_PCM_IOCTL_SW_PARAMS,
    SNDRV_PCM_IOCTL_WRITEI_FRAMES, SNDRV_PCM_STATE_RUNNING, SNDRV_PCM_STREAM_CAPTURE,
    SNDRV_PCM_STREAM_PLAYBACK, SNDRV_PCM_SUBFORMAT_STD,
};
use crate::engine::{
    ppm_to_rate_shift_raw, run_signal_path_service_status, HwPlaybackStatus, LeaseWriteError,
    PcmReadError, PcmWriteError, SenseReadError, SenseReadStatus, ServiceError, SignalPathBackend,
    WaitOutcome, MAX_RATE_SHIFT_PPM, RATE_SHIFT_BASE,
};
use crate::limiter::ProcessedBlock;
use crate::profiles::{known_model_bounds, SignalPathProfile};
use crate::thermal_sense::{
    check_electrical_fault_latch_in, write_electrical_fault_latch_in, ZeroizeI16Buf,
    DEFAULT_STATE_DIR,
};

const MAX_ENUM_ITEMS: u32 = 256;
const MAX_EVENTS_PER_DRAIN: usize = 64;
/// `snd_ctl_notify_one` allocates without sleeping and can drop a control event under memory
/// pressure; a 60 s backstop avoids staying silent until the next start/stop (<= 1 wake/min).
const IDLE_POLL_BACKSTOP_MS: c_int = 60_000;
/// R11: Shorter than the hardware ring reserve (~21–27 ms) so a dead source releases promptly.
const ACTIVE_READ_POLL_NS: u64 = 20_000_000;
const HW_WRITE_POLL_NS: u64 = 25_000_000;
/// Bounded settle window only for non-synchronous mock control transitions (0 ms on real macaudio.c).
const MOCK_SETTLE_MAX_MS: u32 = 15;

#[derive(Clone, Copy)]
struct ScalarCtl {
    id: SndCtlElemId,
    elem_type: i32,
    count: usize,
}

#[derive(Clone, Copy)]
struct EnumCtl {
    id: SndCtlElemId,
    expected_item: u32,
}

fn open_ctl_device(card: u32, expected_id: &str) -> Result<(File, SndCtlCardInfo), String> {
    let dev = format!("/dev/snd/controlC{card}");
    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .custom_flags(O_NOFOLLOW_LINUX | O_NONBLOCK_LINUX | O_CLOEXEC_LINUX)
        .open(&dev)
        .map_err(|e| format!("open {dev}: {e}"))?;
    let mut ci = SndCtlCardInfo::default();
    ioctl_retry_stoppable(file.as_raw_fd(), SNDRV_CTL_IOCTL_CARD_INFO, &mut ci)
        .map_err(|e| format!("{dev} CARD_INFO: {e}"))?;
    if ci.card != card as i32 || ci.id_str() != expected_id {
        return Err(format!(
            "{dev} card={} id='{}' does not match expected card={card} id='{expected_id}'",
            ci.card,
            ci.id_str()
        ));
    }
    Ok((file, ci))
}

/// F8, F9b, R6: Open PCM strictly non-blocking and verify `SNDRV_PCM_IOCTL_INFO` including `subdevice == 0`.
fn open_and_verify_pcm_device(
    path: &str,
    expected_card: u32,
    expected_device: u32,
    expected_stream: i32,
) -> Result<File, String> {
    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .custom_flags(O_NOFOLLOW_LINUX | O_NONBLOCK_LINUX | O_CLOEXEC_LINUX)
        .open(path)
        .map_err(|e| format!("open {path}: {e}"))?;
    let mut info = SndPcmInfo::default();
    ioctl_retry_stoppable(file.as_raw_fd(), SNDRV_PCM_IOCTL_INFO, &mut info)
        .map_err(|e| format!("{path} PCM_INFO: {e}"))?;
    if info.card != expected_card as i32
        || info.device != expected_device
        || info.subdevice != 0
        || info.stream != expected_stream
    {
        return Err(format!(
            "{path} PCM_INFO mismatch: got card={} dev={} subdev={} stream={}, expected card={expected_card} dev={expected_device} subdev=0 stream={expected_stream}",
            info.card, info.device, info.subdevice, info.stream
        ));
    }
    Ok(file)
}

fn enum_ctl_elems(fd: c_int) -> Result<Vec<SndCtlElemId>, String> {
    for _ in 0..MAX_ENUM_RETRIES {
        let mut list = SndCtlElemList::default();
        ioctl_retry_stoppable(fd, SNDRV_CTL_IOCTL_ELEM_LIST, &mut list)
            .map_err(|e| format!("ELEM_LIST: {e}"))?;
        let exp = list.count;
        if exp == 0 || exp > MAX_CTL_ELEMENTS {
            return Err(format!("invalid ALSA control count {exp}"));
        }
        let mut elems = vec![SndCtlElemId::default(); exp as usize];
        list.space = exp;
        list.pids = elems.as_mut_ptr();
        ioctl_retry_stoppable(fd, SNDRV_CTL_IOCTL_ELEM_LIST, &mut list)
            .map_err(|e| format!("ELEM_LIST fetch: {e}"))?;
        if list.count == exp && list.used == exp {
            return Ok(elems);
        }
    }
    Err("ALSA control list changed during enumeration".into())
}

/// R6: Match controls by exact `(iface, device, subdevice, index, name)` and unique `numid`.
#[allow(clippy::too_many_arguments)]
fn find_unique_ctl(
    elems: &[SndCtlElemId],
    seen: &mut HashSet<u32>,
    iface: i32,
    device: u32,
    subdevice: u32,
    index: u32,
    name: &str,
    card: u32,
    role: &str,
) -> Result<SndCtlElemId, String> {
    let mut it = elems.iter().copied().filter(|id| {
        id.iface == iface
            && id.device == device
            && id.subdevice == subdevice
            && id.index == index
            && id.name_str() == name
    });
    let first = it.next().ok_or_else(|| {
        format!(
            "missing {role} control '{name}' (iface={iface} dev={device} subdev={subdevice} idx={index}) on card {card}"
        )
    })?;
    if it.next().is_some() {
        return Err(format!("ambiguous {role} control '{name}' on card {card}"));
    }
    if !seen.insert(first.numid) {
        return Err(format!(
            "{role} control '{}' aliases already-claimed numid {}",
            first.name_str(),
            first.numid
        ));
    }
    Ok(first)
}

fn lock_ctl(fd: c_int, locked: &mut Vec<SndCtlElemId>, mut id: SndCtlElemId) -> Result<(), String> {
    ioctl_retry_stoppable(fd, SNDRV_CTL_IOCTL_ELEM_LOCK, &mut id)
        .map_err(|e| format!("ELEM_LOCK '{}': {e}", id.name_str()))?;
    locked.push(id);
    Ok(())
}

/// Order hardware locks for teardown: ALWAYS unlock the lease control (`lease_numid`) FIRST
/// so `macaudio_spk_unlock` immediately revokes any remaining lease before route/crossover/sense
/// locks are released, then unlock the remaining controls in reverse acquisition order.
fn hw_unlock_order(hw_locked: &[SndCtlElemId], lease_numid: u32) -> Vec<SndCtlElemId> {
    let mut order = Vec::with_capacity(hw_locked.len());
    if let Some(&lease) = hw_locked.iter().find(|id| id.numid == lease_numid) {
        order.push(lease);
    }
    for &id in hw_locked.iter().rev() {
        if id.numid != lease_numid {
            order.push(id);
        }
    }
    order
}

fn find_mixer_ctl(
    elems: &[SndCtlElemId],
    seen: &mut HashSet<u32>,
    name: &str,
    card: u32,
    role: &str,
) -> Result<SndCtlElemId, String> {
    find_unique_ctl(elems, seen, SNDRV_CTL_ELEM_IFACE_MIXER, 0, 0, 0, name, card, role)
}

fn query_elem_info(fd: c_int, id: SndCtlElemId) -> Result<SndCtlElemInfo, String> {
    let mut info = SndCtlElemInfo {
        id,
        ..SndCtlElemInfo::default()
    };
    ioctl_retry_stoppable(fd, SNDRV_CTL_IOCTL_ELEM_INFO, &mut info)
        .map_err(|e| format!("ELEM_INFO '{}': {e}", id.name_str()))?;
    if info.id != id {
        return Err(format!("control identity changed for '{}'", id.name_str()));
    }
    Ok(info)
}

/// Pure check comparing a gain control's range, optional 4-word TLV, and slot values against
/// compiled bounds, collecting EVERY mismatch (never stopping at the first).
#[allow(clippy::too_many_arguments)]
fn collect_gain_control_diffs(
    name: &str,
    role: &str,
    actual_range: (i64, i64),
    expected_range: (i64, i64),
    actual_tlv: Option<(u32, &[u32])>,
    expected_tlv: [u32; 4],
    actual_values: &[i64],
    expected_value: i64,
) -> Vec<String> {
    let mut diffs = Vec::new();
    if actual_range != expected_range {
        diffs.push(format!(
            "{role} '{name}' range {}..={} != expected {}..={}",
            actual_range.0, actual_range.1, expected_range.0, expected_range.1
        ));
    }
    if let Some((actual_tlv_len, actual_tlv_words)) = actual_tlv {
        if actual_tlv_len < 16
            || actual_tlv_words.len() < 4
            || actual_tlv_words[..4] != expected_tlv
            || actual_tlv_words[4..].iter().any(|&w| w != 0)
        {
            diffs.push(format!(
                "{role} '{name}' TLV mismatch (len={actual_tlv_len} words={:?} expected={expected_tlv:?})",
                &actual_tlv_words[..actual_tlv_words.len().min(4)]
            ));
        }
    }
    for (slot, &got) in actual_values.iter().enumerate() {
        if got != expected_value {
            diffs.push(format!(
                "{role} '{name}'[{slot}] value {got} != expected {expected_value}"
            ));
        }
    }
    diffs
}

/// Stack capacity for reading multi-slot ALSA integer controls without heap allocation
/// (true zero-allocation active audio loop including first-grant volume verification).
const MAX_INT_SLOTS_STACK: usize = 16;

fn read_all_int_slots(
    fd: c_int,
    ctl: ScalarCtl,
) -> Result<([i64; MAX_INT_SLOTS_STACK], usize), String> {
    if ctl.count > MAX_INT_SLOTS_STACK {
        return Err(format!(
            "control '{}' slot count {} exceeds stack cap {MAX_INT_SLOTS_STACK}",
            ctl.id.name_str(),
            ctl.count
        ));
    }
    let mut rd = SndCtlElemValue {
        id: ctl.id,
        ..SndCtlElemValue::default()
    };
    ioctl_retry_stoppable(fd, SNDRV_CTL_IOCTL_ELEM_READ, &mut rd)
        .map_err(|e| format!("ELEM_READ '{}': {e}", ctl.id.name_str()))?;
    if rd.id.numid != ctl.id.numid {
        return Err(format!("read numid mismatch on '{}'", ctl.id.name_str()));
    }
    let mut out = [0i64; MAX_INT_SLOTS_STACK];
    for (slot, dst) in out.iter_mut().take(ctl.count).enumerate() {
        *dst = rd.get_int_slot(ctl.elem_type, slot);
    }
    Ok((out, ctl.count))
}

/// R7: Verify volume / amp-gain controls match exact compiled `(min, max)`, 4-word TLV,
/// and expected value (`volume_floor = 0` or `amp_gain_fixed = 10`). Collects all diffs.
fn inspect_gain_control(
    fd: c_int,
    id: SndCtlElemId,
    role: &str,
    expected_range: (i64, i64),
    expected_tlv: [u32; 4],
    expected_value: i64,
) -> (Option<ScalarCtl>, Vec<String>) {
    let info = match query_elem_info(fd, id) {
        Ok(i) => i,
        Err(e) => return (None, vec![format!("{role} '{}': {e}", id.name_str())]),
    };
    let count = match validate_ctl_slot_count(info.elem_type, info.count, id.name_str()) {
        Ok(c) => c,
        Err(e) => return (None, vec![format!("{role} {e}")]),
    };
    let Some((min, max, _)) = info.integer_range() else {
        return (
            None,
            vec![format!("{role} '{}' is not an integer control", id.name_str())],
        );
    };
    let ctl = ScalarCtl {
        id,
        elem_type: info.elem_type,
        count,
    };
    let mut diffs = Vec::new();
    let tlv_buf = if (info.access & SNDRV_CTL_ELEM_ACCESS_TLV_READ) == 0 {
        diffs.push(format!("{role} '{}' lacks TLV_READ access", id.name_str()));
        None
    } else {
        let mut buf = SndCtlTlvBuf::for_numid(info.id.numid);
        match ioctl_retry_stoppable(fd, SNDRV_CTL_IOCTL_TLV_READ, &mut buf) {
            Ok(()) => Some(buf),
            Err(e) => {
                diffs.push(format!("{role} '{}' TLV_READ: {e}", id.name_str()));
                None
            }
        }
    };
    let (val_buf, val_len) = match read_all_int_slots(fd, ctl) {
        Ok((v, n)) => (v, n),
        Err(e) => {
            diffs.push(format!("{role} '{}': {e}", id.name_str()));
            ([0i64; MAX_INT_SLOTS_STACK], 0)
        }
    };
    diffs.extend(collect_gain_control_diffs(
        id.name_str(),
        role,
        (min, max),
        expected_range,
        tlv_buf.as_ref().map(|b| (b.length, b.tlv.as_slice())),
        expected_tlv,
        &val_buf[..val_len],
        expected_value,
    ));
    (Some(ctl), diffs)
}

/// After switching `"Speaker Protection Interface"` to `"Speaker Protection"`, re-enumerate
/// controls so range transitions (immediate in `macaudio_spk_enter_lease()`, async on mock
/// user controls via `ELEM_REPLACE`) are visible before checking `volume_controls`.
fn wait_for_lease_interface_elems(
    fd: c_int,
    hw_card: u32,
    vol_names: &[String],
    expected_range: (i64, i64),
) -> Result<Vec<SndCtlElemId>, String> {
    let mut elems = enum_ctl_elems(fd)?;
    let all_matched = |es: &[SndCtlElemId]| -> bool {
        let mut seen = HashSet::new();
        vol_names.iter().all(|name| {
            let Ok(id) = find_mixer_ctl(es, &mut seen, name, hw_card, "volume") else {
                return false;
            };
            let Ok(info) = query_elem_info(fd, id) else {
                return false;
            };
            matches!(info.integer_range(), Some((min, max, _)) if (min, max) == expected_range)
        })
    };
    if all_matched(&elems) {
        return Ok(elems);
    }
    for _ in 0..MOCK_SETTLE_MAX_MS {
        if sleep_stoppable_ms(1)? == WaitOutcome::StopRequested {
            break;
        }
        elems = enum_ctl_elems(fd)?;
        if all_matched(&elems) {
            return Ok(elems);
        }
    }
    Ok(elems)
}

fn resolve_enum_ctl(fd: c_int, id: SndCtlElemId, target_item: &str) -> Result<EnumCtl, String> {
    let base = query_elem_info(fd, id)?;
    if base.elem_type != SNDRV_CTL_ELEM_TYPE_ENUMERATED || base.count != 1 {
        return Err(format!(
            "control '{}' must be scalar enumerated (type={} count={})",
            id.name_str(),
            base.elem_type,
            base.count
        ));
    }
    let items = base
        .enum_items()
        .ok_or_else(|| format!("control '{}' missing enum item count", id.name_str()))?;
    if items == 0 || items > MAX_ENUM_ITEMS {
        return Err(format!(
            "control '{}' enum item count {items} outside 1..={MAX_ENUM_ITEMS}",
            id.name_str()
        ));
    }
    let mut matched = None;
    for idx in 0..items {
        let mut info = SndCtlElemInfo {
            id,
            ..SndCtlElemInfo::default()
        };
        info.set_enum_item(idx);
        ioctl_retry_stoppable(fd, SNDRV_CTL_IOCTL_ELEM_INFO, &mut info)
            .map_err(|e| format!("ELEM_INFO '{}'[{idx}]: {e}", id.name_str()))?;
        if info.id != id || info.elem_type != SNDRV_CTL_ELEM_TYPE_ENUMERATED {
            return Err(format!("control identity changed for '{}'", id.name_str()));
        }
        if info.enum_item_name() == Some(target_item) {
            if matched.is_some() {
                return Err(format!(
                    "control '{}' has duplicate enum item '{target_item}'",
                    id.name_str()
                ));
            }
            matched = Some(idx);
        }
    }
    let expected_item = matched.ok_or_else(|| {
        format!(
            "control '{}' does not offer enum item '{target_item}'",
            id.name_str()
        )
    })?;
    Ok(EnumCtl { id, expected_item })
}

fn write_and_verify_enum(fd: c_int, ctl: EnumCtl) -> Result<(), String> {
    let mut val = SndCtlElemValue {
        id: ctl.id,
        ..SndCtlElemValue::default()
    };
    val.set_enum_slot(0, ctl.expected_item);
    ioctl_retry_stoppable(fd, SNDRV_CTL_IOCTL_ELEM_WRITE, &mut val)
        .map_err(|e| format!("ELEM_WRITE '{}': {e}", ctl.id.name_str()))?;

    let mut rd = SndCtlElemValue {
        id: ctl.id,
        ..SndCtlElemValue::default()
    };
    ioctl_retry_stoppable(fd, SNDRV_CTL_IOCTL_ELEM_READ, &mut rd)
        .map_err(|e| format!("ELEM_READ '{}': {e}", ctl.id.name_str()))?;
    if rd.id.numid != ctl.id.numid || rd.get_enum_slot(0) != ctl.expected_item {
        return Err(format!(
            "readback mismatch on enum '{}': got {}, expected {}",
            ctl.id.name_str(),
            rd.get_enum_slot(0),
            ctl.expected_item
        ));
    }
    Ok(())
}

fn resolve_int_or_bool_ctl(
    fd: c_int,
    id: SndCtlElemId,
    require_scalar: bool,
    required_values: &[i64],
) -> Result<ScalarCtl, String> {
    let info = query_elem_info(fd, id)?;
    let count = validate_ctl_slot_count(info.elem_type, info.count, id.name_str())?;
    if require_scalar && count != 1 {
        return Err(format!(
            "control '{}' must be scalar (count={count})",
            id.name_str()
        ));
    }
    match info.elem_type {
        SNDRV_CTL_ELEM_TYPE_BOOLEAN => {
            for &v in required_values {
                if !(0..=1).contains(&v) {
                    return Err(format!(
                        "boolean control '{}' cannot hold required value {v}",
                        id.name_str()
                    ));
                }
            }
        }
        SNDRV_CTL_ELEM_TYPE_INTEGER | SNDRV_CTL_ELEM_TYPE_INTEGER64 => {
            let (min, max, _) = info
                .integer_range()
                .ok_or_else(|| format!("control '{}' missing integer range", id.name_str()))?;
            for &v in required_values {
                if v < min || v > max {
                    return Err(format!(
                        "control '{}' range {min}..={max} excludes required value {v}",
                        id.name_str()
                    ));
                }
            }
        }
        other => {
            return Err(format!(
                "control '{}' unsupported type {other}",
                id.name_str()
            ));
        }
    }
    Ok(ScalarCtl {
        id,
        elem_type: info.elem_type,
        count,
    })
}

fn write_and_verify_int(fd: c_int, ctl: ScalarCtl, target: i64) -> Result<(), String> {
    let mut val = SndCtlElemValue {
        id: ctl.id,
        ..SndCtlElemValue::default()
    };
    for slot in 0..ctl.count {
        val.set_int_slot(ctl.elem_type, slot, target);
    }
    ioctl_retry_stoppable(fd, SNDRV_CTL_IOCTL_ELEM_WRITE, &mut val)
        .map_err(|e| format!("ELEM_WRITE '{}': {e}", ctl.id.name_str()))?;

    let mut rd = SndCtlElemValue {
        id: ctl.id,
        ..SndCtlElemValue::default()
    };
    ioctl_retry_stoppable(fd, SNDRV_CTL_IOCTL_ELEM_READ, &mut rd)
        .map_err(|e| format!("ELEM_READ '{}': {e}", ctl.id.name_str()))?;
    if rd.id.numid != ctl.id.numid {
        return Err(format!("readback numid mismatch on '{}'", ctl.id.name_str()));
    }
    for slot in 0..ctl.count {
        let got = rd.get_int_slot(ctl.elem_type, slot);
        if got != target {
            return Err(format!(
                "readback mismatch on '{}'[{slot}]: got {got}, expected {target}",
                ctl.id.name_str()
            ));
        }
    }
    Ok(())
}

fn read_scalar_int(fd: c_int, ctl: ScalarCtl) -> Result<i64, String> {
    let mut rd = SndCtlElemValue {
        id: ctl.id,
        ..SndCtlElemValue::default()
    };
    ioctl_retry_stoppable(fd, SNDRV_CTL_IOCTL_ELEM_READ, &mut rd)
        .map_err(|e| format!("ELEM_READ '{}': {e}", ctl.id.name_str()))?;
    if rd.id.numid != ctl.id.numid {
        return Err(format!("read numid mismatch on '{}'", ctl.id.name_str()));
    }
    Ok(rd.get_int_slot(ctl.elem_type, 0))
}

/// R5, T4, T6: Negotiate PCM hw_params in one pass (`HW_PARAMS` refines internally) and
/// verify exact singleton access, format, and subformat masks plus exact intervals.
fn configure_pcm_hw_params_with_format(
    fd: c_int,
    label: &str,
    format: u32,
    sample_rate_hz: u32,
    channels: usize,
    period_frames: usize,
    buffer_frames: usize,
) -> Result<(), String> {
    let mut hw = SndPcmHwParams::any();
    hw.masks[SNDRV_PCM_HW_PARAM_ACCESS] = SndMask::single(SNDRV_PCM_ACCESS_RW_INTERLEAVED);
    hw.masks[SNDRV_PCM_HW_PARAM_FORMAT] = SndMask::single(format);
    hw.masks[SNDRV_PCM_HW_PARAM_SUBFORMAT] = SndMask::single(SNDRV_PCM_SUBFORMAT_STD);
    hw.set_interval_exact(SNDRV_PCM_HW_PARAM_CHANNELS, channels as u32);
    hw.set_interval_exact(SNDRV_PCM_HW_PARAM_RATE, sample_rate_hz);
    hw.set_interval_exact(SNDRV_PCM_HW_PARAM_PERIOD_SIZE, period_frames as u32);
    hw.set_interval_exact(SNDRV_PCM_HW_PARAM_BUFFER_SIZE, buffer_frames as u32);

    ioctl_retry_stoppable(fd, SNDRV_PCM_IOCTL_HW_PARAMS, &mut hw)
        .map_err(|e| format!("{label} HW_PARAMS: {e}"))?;
    verify_hw_params(
        &hw,
        label,
        format,
        sample_rate_hz,
        channels,
        period_frames,
        buffer_frames,
    )
}

fn configure_pcm_hw_params(
    fd: c_int,
    label: &str,
    sample_rate_hz: u32,
    channels: usize,
    period_frames: usize,
    buffer_frames: usize,
) -> Result<(), String> {
    configure_pcm_hw_params_with_format(
        fd,
        label,
        SNDRV_PCM_FORMAT_S32_LE,
        sample_rate_hz,
        channels,
        period_frames,
        buffer_frames,
    )
}

fn verify_hw_params(
    hw: &SndPcmHwParams,
    label: &str,
    expected_format: u32,
    sample_rate_hz: u32,
    channels: usize,
    period_frames: usize,
    buffer_frames: usize,
) -> Result<(), String> {
    if !hw.masks[SNDRV_PCM_HW_PARAM_ACCESS].is_single(SNDRV_PCM_ACCESS_RW_INTERLEAVED) {
        return Err(format!("{label}: access mask is not exact RW_INTERLEAVED"));
    }
    if !hw.masks[SNDRV_PCM_HW_PARAM_FORMAT].is_single(expected_format) {
        return Err(format!(
            "{label}: format mask is not exact format {expected_format}"
        ));
    }
    if !hw.masks[SNDRV_PCM_HW_PARAM_SUBFORMAT].is_single(SNDRV_PCM_SUBFORMAT_STD) {
        return Err(format!("{label}: subformat mask is not exact STD"));
    }
    for (param, expected, name) in [
        (SNDRV_PCM_HW_PARAM_CHANNELS, channels as u32, "channels"),
        (SNDRV_PCM_HW_PARAM_RATE, sample_rate_hz, "rate"),
        (SNDRV_PCM_HW_PARAM_PERIOD_SIZE, period_frames as u32, "period"),
        (SNDRV_PCM_HW_PARAM_BUFFER_SIZE, buffer_frames as u32, "buffer"),
    ] {
        let iv = hw.interval(param);
        if iv.min != expected || iv.max != expected {
            return Err(format!("{label}: {name} {}..={} != {expected}", iv.min, iv.max));
        }
    }
    Ok(())
}

fn configure_hw_playback_sw_params(
    fd: c_int,
    label: &str,
    period_frames: usize,
    hw_buffer_frames: usize,
) -> Result<(), String> {
    let start_periods = (hw_buffer_frames / (2 * period_frames)).max(1) + 1;
    let start_threshold = (period_frames.saturating_mul(start_periods)).min(hw_buffer_frames) as u64;
    let mut sw = SndPcmSwParams {
        tstamp_mode: 0,
        period_step: 1,
        sleep_min: 0,
        avail_min: period_frames as u64,
        xfer_align: 1,
        start_threshold,
        stop_threshold: hw_buffer_frames as u64,
        silence_threshold: 0,
        silence_size: 0,
        ..SndPcmSwParams::default()
    };
    ioctl_retry_stoppable(fd, SNDRV_PCM_IOCTL_SW_PARAMS, &mut sw)
        .map_err(|e| format!("{label} SW_PARAMS (pass 1): {e}"))?;
    if sw.boundary < hw_buffer_frames as u64 {
        return Err(format!(
            "{label}: invalid kernel sw_params boundary {} < {hw_buffer_frames}",
            sw.boundary
        ));
    }
    let boundary = sw.boundary;
    sw.silence_threshold = 0;
    sw.silence_size = boundary;
    ioctl_retry_stoppable(fd, SNDRV_PCM_IOCTL_SW_PARAMS, &mut sw)
        .map_err(|e| format!("{label} SW_PARAMS (pass 2): {e}"))?;
    if sw.start_threshold != start_threshold
        || sw.stop_threshold != hw_buffer_frames as u64
        || sw.silence_threshold != 0
        || sw.silence_size != boundary
    {
        return Err(format!(
            "{label}: sw_params verification failed (start={} stop={} silence_thr={} silence_sz={} boundary={boundary})",
            sw.start_threshold, sw.stop_threshold, sw.silence_threshold, sw.silence_size
        ));
    }
    Ok(())
}

fn configure_loopback_capture_sw_params(
    fd: c_int,
    label: &str,
    period_frames: usize,
    buffer_frames: usize,
) -> Result<(), String> {
    let mut sw = SndPcmSwParams {
        tstamp_mode: 0,
        period_step: 1,
        sleep_min: 0,
        avail_min: period_frames as u64,
        xfer_align: 1,
        start_threshold: 1,
        stop_threshold: buffer_frames as u64,
        silence_threshold: 0,
        silence_size: 0,
        ..SndPcmSwParams::default()
    };
    ioctl_retry_stoppable(fd, SNDRV_PCM_IOCTL_SW_PARAMS, &mut sw)
        .map_err(|e| format!("{label} SW_PARAMS: {e}"))?;
    Ok(())
}

/// Dedicated 2-pass SW_PARAMS for IV-sense capture PCM (`pcmC<H>D2c`): sets
/// `start_threshold = sw.boundary` (disabling implicit `READI_FRAMES` auto-start so ONLY
/// an explicit `SNDRV_PCM_IOCTL_START` under an active speaker lease can ever start capture!)
/// and verifies exact readback.
fn configure_sense_capture_sw_params(
    fd: c_int,
    label: &str,
    period_frames: usize,
    buffer_frames: usize,
) -> Result<(), String> {
    let mut sw = SndPcmSwParams {
        tstamp_mode: 0,
        period_step: 1,
        sleep_min: 0,
        avail_min: period_frames as u64,
        xfer_align: 1,
        start_threshold: buffer_frames as u64,
        stop_threshold: buffer_frames as u64,
        silence_threshold: 0,
        silence_size: 0,
        ..SndPcmSwParams::default()
    };
    ioctl_retry_stoppable(fd, SNDRV_PCM_IOCTL_SW_PARAMS, &mut sw)
        .map_err(|e| format!("{label} SW_PARAMS (pass 1): {e}"))?;
    if sw.boundary < buffer_frames as u64 {
        return Err(format!(
            "{label}: invalid kernel sw_params boundary {} < {buffer_frames}",
            sw.boundary
        ));
    }
    let boundary = sw.boundary;
    sw.start_threshold = boundary;
    sw.stop_threshold = buffer_frames as u64;
    sw.avail_min = period_frames as u64;
    ioctl_retry_stoppable(fd, SNDRV_PCM_IOCTL_SW_PARAMS, &mut sw)
        .map_err(|e| format!("{label} SW_PARAMS (pass 2): {e}"))?;
    if sw.start_threshold != boundary
        || sw.stop_threshold != buffer_frames as u64
        || sw.avail_min != period_frames as u64
    {
        return Err(format!(
            "{label}: sense sw_params verification failed (start={} stop={} avail_min={} boundary={boundary})",
            sw.start_threshold, sw.stop_threshold, sw.avail_min
        ));
    }
    Ok(())
}

fn drain_ctl_events_nonblock(fd: c_int, stop_flag: &AtomicBool) -> Result<(), String> {
    let mut ev = SndCtlEvent {
        event_type: 0,
        elem: SndCtlEventElem {
            mask: 0,
            id: SndCtlElemId::default(),
        },
    };
    let ev_size = std::mem::size_of::<SndCtlEvent>();
    for _ in 0..MAX_EVENTS_PER_DRAIN {
        if stop_flag.load(Ordering::SeqCst) {
            return Ok(());
        }
        // SAFETY: `fd` is `O_NONBLOCK` and `ev` is sized for one `SndCtlEvent`.
        let rc = unsafe { read(fd, (&mut ev as *mut SndCtlEvent) as *mut c_void, ev_size) };
        if rc > 0 {
            if rc as usize != ev_size {
                return Err(format!("short loopback control event read ({rc}/{ev_size})"));
            }
            continue;
        }
        if rc == 0 {
            return Err("loopback control stream EOF".into());
        }
        let e = io::Error::last_os_error();
        match e.raw_os_error() {
            Some(EAGAIN) => return Ok(()),
            Some(EINTR) => {
                if stop_flag.load(Ordering::SeqCst) {
                    return Ok(());
                }
            }
            Some(ENODEV) => return Err(format!("loopback control removed: {e}")),
            _ => return Err(format!("loopback control read: {e}")),
        }
    }
    Ok(())
}

/// Wait in `poll(2)` on the ALSA control fd and the stop `eventfd` with a 60 s backstop
/// (`<= 1 wake/min` at idle), waking immediately on either a control event or `SIGTERM`/`SIGINT`
/// with zero race window between checking `stop_flag` and entering `poll(2)`.
fn poll_idle_ctl_or_stop(
    ctl_fd: c_int,
    stop_fd: c_int,
    stop_flag: &AtomicBool,
) -> Result<WaitOutcome, String> {
    loop {
        if stop_flag.load(Ordering::SeqCst) {
            return Ok(WaitOutcome::StopRequested);
        }
        let mut pfds = [
            PollFd {
                fd: ctl_fd,
                events: POLLIN,
                revents: 0,
            },
            PollFd {
                fd: stop_fd,
                events: POLLIN,
                revents: 0,
            },
        ];
        // SAFETY: `pfds` points to 2 valid `PollFd` entries.
        let rc = unsafe { poll(pfds.as_mut_ptr(), 2 as c_ulong, IDLE_POLL_BACKSTOP_MS) };
        if stop_flag.load(Ordering::SeqCst) {
            return Ok(WaitOutcome::StopRequested);
        }
        if rc < 0 {
            let e = io::Error::last_os_error();
            if e.raw_os_error() == Some(EINTR) {
                return Ok(WaitOutcome::Wakeup);
            }
            return Err(format!("loopback control poll: {e}"));
        }
        if rc == 0 {
            return Ok(WaitOutcome::Wakeup);
        }
        if (pfds[1].revents & (POLLHUP | POLLNVAL | POLLERR)) != 0 {
            return Err(format!("stop eventfd poll error 0x{:x}", pfds[1].revents));
        }
        if (pfds[0].revents & (POLLHUP | POLLNVAL | POLLERR)) != 0 {
            return Err(format!("loopback control poll error 0x{:x}", pfds[0].revents));
        }
        if (pfds[1].revents & POLLIN) != 0 {
            drain_stop_event_fd(stop_fd);
            if stop_flag.load(Ordering::SeqCst) {
                return Ok(WaitOutcome::StopRequested);
            }
        }
        if (pfds[0].revents & POLLIN) != 0 {
            drain_ctl_events_nonblock(ctl_fd, stop_flag)?;
            if stop_flag.load(Ordering::SeqCst) {
                return Ok(WaitOutcome::StopRequested);
            }
            return Ok(WaitOutcome::Wakeup);
        }
    }
}

/// RAII hardware & loopback guard guaranteeing lease revocation (`0`) and hardware PCM drop
/// execute before unlocking or closing file descriptors. Per `macaudio.c` rev2 (`T1`), closing
/// `hw_ctl` or unlocking immediately invokes `__macaudio_spk_floor` / `macaudio_spk_unlock`.
pub struct LinuxSignalPathBackend {
    loopback_ctl: File,
    loopback_pcm: File,
    loopback_locked: Vec<SndCtlElemId>,
    slave_active_ctl: ScalarCtl,
    rate_shift_ctl: ScalarCtl,

    hw_ctl: File,
    hw_pcm: File,
    sense_pcm: Option<File>,
    sense_channels: usize,
    sense_partial_buf: ZeroizeI16Buf,
    sense_partial_frames: usize,
    state_dir: PathBuf,
    hw_locked: Vec<SndCtlElemId>,
    lease_ctl: ScalarCtl,
    sleeps_ctl: ScalarCtl,
    route_ctl: EnumCtl,
    volume_ctls: Vec<ScalarCtl>,
    volume_floor: i64,
    volume_operating_gain: i64,
    checked_first_grant_volume: bool,
    lease_held: bool,

    period_frames: usize,
    channels: usize,
    zero_buf: Vec<i32>,
    shutdown_done: bool,
    shutdown_result: Result<(), String>,
}

fn write_zero_lease(fd: c_int, lease_ctl: ScalarCtl) -> Result<(), String> {
    let mut val = SndCtlElemValue {
        id: lease_ctl.id,
        ..SndCtlElemValue::default()
    };
    val.set_int_slot(lease_ctl.elem_type, 0, 0);
    ioctl_retry_teardown(fd, SNDRV_CTL_IOCTL_ELEM_WRITE, &mut val)
        .map_err(|e| format!("revoke '{}': {e}", lease_ctl.id.name_str()))
}

/// Shared safe-first teardown for both live shutdown (`safe_shutdown`) and failed/check open.
/// Writes `0` to `lease_ctl` and drops `hw_pcm` before resetting rate shift, dropping loopback
/// PCM, and unlocking controls (ALWAYS unlocking the lease control first).
#[allow(clippy::too_many_arguments)]
fn teardown_handles(
    hw_ctl: Option<&File>,
    hw_pcm: Option<&File>,
    sense_pcm: Option<&File>,
    hw_locked: &mut Vec<SndCtlElemId>,
    lease_ctl: Option<ScalarCtl>,
    lb_ctl: Option<&File>,
    lb_pcm: Option<&File>,
    lb_locked: &mut Vec<SndCtlElemId>,
    rate_shift_ctl: Option<ScalarCtl>,
) -> Result<(), String> {
    let lease_res = match (hw_ctl, lease_ctl) {
        (Some(ctl), Some(lctl)) => write_zero_lease(ctl.as_raw_fd(), lctl),
        _ => Ok(()),
    };
    if let Some(pcm) = hw_pcm {
        let _ = ioctl_noarg_retry_teardown(pcm.as_raw_fd(), SNDRV_PCM_IOCTL_DROP);
    }
    if let Some(pcm) = sense_pcm {
        let _ = ioctl_noarg_retry_teardown(pcm.as_raw_fd(), SNDRV_PCM_IOCTL_DROP);
    }
    if let (Some(ctl), Some(rctl)) = (lb_ctl, rate_shift_ctl) {
        let mut val = SndCtlElemValue {
            id: rctl.id,
            ..SndCtlElemValue::default()
        };
        val.set_int_slot(rctl.elem_type, 0, RATE_SHIFT_BASE);
        let _ = ioctl_retry_teardown(ctl.as_raw_fd(), SNDRV_CTL_IOCTL_ELEM_WRITE, &mut val);
    }
    if let Some(pcm) = lb_pcm {
        let _ = ioctl_noarg_retry_teardown(pcm.as_raw_fd(), SNDRV_PCM_IOCTL_DROP);
    }
    if let Some(ctl) = hw_ctl {
        let order = match lease_ctl {
            Some(lctl) => hw_unlock_order(hw_locked, lctl.id.numid),
            None => hw_locked.iter().copied().rev().collect(),
        };
        for mut id in order {
            let _ = ioctl_retry_teardown(ctl.as_raw_fd(), SNDRV_CTL_IOCTL_ELEM_UNLOCK, &mut id);
        }
        hw_locked.clear();
    }
    if let Some(ctl) = lb_ctl {
        for mut id in lb_locked.drain(..).rev() {
            let _ = ioctl_retry_teardown(ctl.as_raw_fd(), SNDRV_CTL_IOCTL_ELEM_UNLOCK, &mut id);
        }
    }
    lease_res
}

fn collect<T>(diffs: &mut Vec<String>, res: Result<T, String>) -> Option<T> {
    match res {
        Ok(v) => Some(v),
        Err(e) => {
            diffs.push(e);
            None
        }
    }
}

impl LinuxSignalPathBackend {
    /// Single unified open + check path shared by both real service startup and silent `--check`.
    /// Accumulates EVERY difference across loopback and hardware cards without stopping at the
    /// first, NEVER grants a lease (`> 0`) or starts playback, and tears down cleanly via
    /// `teardown_handles` if any difference is found.
    fn open_and_check(
        profile: &SignalPathProfile,
        state_dir: &Path,
    ) -> Result<Self, Vec<String>> {
        let Some(bounds) = known_model_bounds(&profile.id) else {
            return Err(vec![format!(
                "unknown model profile id '{}' (no compiled bounds)",
                profile.id
            )]);
        };
        let kg = &profile.kernel_guard;
        let lim = &profile.limiter;
        let mut diffs: Vec<String> = Vec::new();

        let mut lb_ctl: Option<File> = None;
        let mut lb_pcm: Option<File> = None;
        let mut lb_locked: Vec<SndCtlElemId> = Vec::new();
        let mut lb_ident: Option<(u32, i32, u64, u64)> = None;
        let mut slave_active_ctl: Option<ScalarCtl> = None;
        let mut rate_shift_ctl: Option<ScalarCtl> = None;

        // 1. Open and configure loopback card FIRST so PipeWire is hard-constrained to exact format.
        if let Some(lb_card) = collect(
            &mut diffs,
            find_alsa_card_in(Path::new("/sys/class/sound"), &kg.loopback_card_id)
                .map_err(|e| format!("loopback card: {e}")),
        ) {
            if let Some((ctl_file, lb_ci)) = collect(
                &mut diffs,
                open_ctl_device(lb_card, &kg.loopback_card_id)
                    .map_err(|e| format!("loopback control: {e}")),
            ) {
                if lb_ci.driver_str() != "Loopback" {
                    diffs.push(format!(
                        "loopback card {lb_card} ('{}') driver '{}' != expected 'Loopback'",
                        kg.loopback_card_id,
                        lb_ci.driver_str()
                    ));
                }
                if let Some(m) = collect(
                    &mut diffs,
                    ctl_file
                        .metadata()
                        .map_err(|e| format!("fstat loopback control: {e}")),
                ) {
                    lb_ident = Some((lb_card, lb_ci.card, m.dev(), m.ino()));
                }
                let fd = ctl_file.as_raw_fd();
                lb_ctl = Some(ctl_file);
                if let Some(lb_elems) = collect(
                    &mut diffs,
                    enum_ctl_elems(fd).map_err(|e| format!("loopback ELEM_LIST: {e}")),
                ) {
                    let mut lb_seen = HashSet::new();
                    let find_lb = |seen: &mut HashSet<u32>, name: &str| {
                        find_unique_ctl(
                            &lb_elems,
                            seen,
                            SNDRV_CTL_ELEM_IFACE_PCM,
                            kg.loopback_capture_device,
                            0,
                            0,
                            name,
                            lb_card,
                            name,
                        )
                    };

                    collect(
                        &mut diffs,
                        find_lb(&mut lb_seen, "PCM Notify").and_then(|id| {
                            let ctl = resolve_int_or_bool_ctl(fd, id, true, &[0])?;
                            lock_ctl(fd, &mut lb_locked, id)?;
                            write_and_verify_int(fd, ctl, 0)
                        }),
                    );
                    slave_active_ctl = collect(
                        &mut diffs,
                        find_lb(&mut lb_seen, "PCM Slave Active")
                            .and_then(|id| resolve_int_or_bool_ctl(fd, id, true, &[0, 1])),
                    );
                    // C4: Lock "PCM Rate Shift 100000" BEFORE resetting it to 100000 so seat
                    // users with controlC<L> access cannot tamper with loopback rate shift.
                    collect(
                        &mut diffs,
                        find_lb(&mut lb_seen, "PCM Rate Shift 100000").and_then(|id| {
                            let ctl = resolve_int_or_bool_ctl(
                                fd,
                                id,
                                true,
                                &[
                                    ppm_to_rate_shift_raw(-MAX_RATE_SHIFT_PPM),
                                    RATE_SHIFT_BASE,
                                    ppm_to_rate_shift_raw(MAX_RATE_SHIFT_PPM),
                                ],
                            )?;
                            lock_ctl(fd, &mut lb_locked, id)?;
                            rate_shift_ctl = Some(ctl);
                            write_and_verify_int(fd, ctl, RATE_SHIFT_BASE)
                        }),
                    );
                    let mut sub: c_int = 1;
                    collect(
                        &mut diffs,
                        ioctl_retry_stoppable(fd, SNDRV_CTL_IOCTL_SUBSCRIBE_EVENTS, &mut sub)
                            .map_err(|e| format!("loopback SUBSCRIBE_EVENTS: {e}")),
                    );
                }
            }

            let lb_pcm_path = format!("/dev/snd/pcmC{lb_card}D{}c", kg.loopback_capture_device);
            if let Some(pcm_file) = collect(
                &mut diffs,
                open_and_verify_pcm_device(
                    &lb_pcm_path,
                    lb_card,
                    kg.loopback_capture_device,
                    SNDRV_PCM_STREAM_CAPTURE,
                ),
            ) {
                let pfd = pcm_file.as_raw_fd();
                lb_pcm = Some(pcm_file);
                let lb_buf = lim.period_frames.saturating_mul(8);
                if collect(
                    &mut diffs,
                    configure_pcm_hw_params(
                        pfd,
                        &lb_pcm_path,
                        lim.sample_rate_hz,
                        lim.channels,
                        lim.period_frames,
                        lb_buf,
                    ),
                )
                .is_some()
                {
                    collect(
                        &mut diffs,
                        configure_loopback_capture_sw_params(
                            pfd,
                            &lb_pcm_path,
                            lim.period_frames,
                            lb_buf,
                        ),
                    );
                    // P4 & T5: PREPARE sets `cable->valid` in `aloop.c` (locking PipeWire's
                    // format); the main loop issues START once the source becomes active.
                    collect(
                        &mut diffs,
                        ioctl_noarg_retry_stoppable(pfd, SNDRV_PCM_IOCTL_PREPARE)
                            .map_err(|e| format!("{lb_pcm_path} startup PREPARE: {e}")),
                    );
                }
            }
        }

        // 2. Open hardware card, verify it is strictly distinct from loopback (`F9b`), and check
        // every required control without stopping at the first mismatch.
        let mut hw_ctl: Option<File> = None;
        let mut hw_pcm: Option<File> = None;
        let mut sense_pcm: Option<File> = None;
        let sense_channels = lim
            .thermal_sense
            .as_ref()
            .map_or(0, |ts| ts.sense_channels);
        let mut hw_locked: Vec<SndCtlElemId> = Vec::new();
        let mut lease_ctl: Option<ScalarCtl> = None;
        let mut sleeps_ctl: Option<ScalarCtl> = None;
        let mut route_ctl: Option<EnumCtl> = None;
        let mut volume_ctls: Vec<ScalarCtl> = Vec::with_capacity(kg.volume_controls.len());

        if let Some(hw_card) = collect(
            &mut diffs,
            find_alsa_card_in(Path::new("/sys/class/sound"), &kg.hw_card_id)
                .map_err(|e| format!("hw card: {e}")),
        ) {
            if let Some((lb_card, _, _, _)) = lb_ident {
                if hw_card == lb_card {
                    diffs.push(format!(
                        "hw card {hw_card} ('{}') aliases loopback card {lb_card}",
                        kg.hw_card_id
                    ));
                }
            }
            if let Some((ctl_file, hw_ci)) = collect(
                &mut diffs,
                open_ctl_device(hw_card, &kg.hw_card_id).map_err(|e| format!("hw control: {e}")),
            ) {
                if let Some(hm) = collect(
                    &mut diffs,
                    ctl_file
                        .metadata()
                        .map_err(|e| format!("fstat hw control: {e}")),
                ) {
                    if let Some((_, lb_c, lb_dev, lb_ino)) = lb_ident {
                        if hw_ci.card == lb_c || (hm.dev() == lb_dev && hm.ino() == lb_ino) {
                            diffs.push(
                                "hardware and loopback control devices resolved to the same device"
                                    .into(),
                            );
                        }
                    }
                }
                let fd = ctl_file.as_raw_fd();
                hw_ctl = Some(ctl_file);

                if let Some(initial_elems) = collect(
                    &mut diffs,
                    enum_ctl_elems(fd).map_err(|e| format!("hw ELEM_LIST: {e}")),
                ) {
                    // 2a. Lock and select v2 interface FIRST so macaudio_spk_enter_lease() sets
                    // floor 0, fixes amp gains at 10, and unlocks speaker volume range to 0..=201.
                    // Because `interface_control` is pushed onto `hw_locked` first, `hw_unlock_order`
                    // unlocks `lease_ctl` FIRST and `interface_control` LAST on teardown.
                    let mut pre_seen = HashSet::new();
                    collect(
                        &mut diffs,
                        find_mixer_ctl(
                            &initial_elems,
                            &mut pre_seen,
                            &kg.interface_control,
                            hw_card,
                            "interface",
                        )
                        .and_then(|id| {
                            let ctl = resolve_enum_ctl(fd, id, &kg.interface_value)?;
                            lock_ctl(fd, &mut hw_locked, id)?;
                            write_and_verify_enum(fd, ctl)
                        }),
                    );

                    // Re-enumerate after entering lease interface (immediate on real macaudio.c;
                    // picks up replaced user control numids on mock cards).
                    let hw_elems = collect(
                        &mut diffs,
                        wait_for_lease_interface_elems(
                            fd,
                            hw_card,
                            &kg.volume_controls,
                            bounds.volume_range,
                        ),
                    )
                    .unwrap_or(initial_elems);
                    let mut hw_seen = HashSet::new();
                    let _ = find_mixer_ctl(
                        &hw_elems,
                        &mut hw_seen,
                        &kg.interface_control,
                        hw_card,
                        "interface",
                    );

                    // 2b. Lock lease control and write 0 immediately (NEVER write > 0 here).
                    collect(
                        &mut diffs,
                        find_mixer_ctl(&hw_elems, &mut hw_seen, &kg.lease_control, hw_card, "lease")
                            .and_then(|id| {
                                let ctl = resolve_int_or_bool_ctl(
                                    fd,
                                    id,
                                    true,
                                    &[0, i64::from(kg.lease_ms)],
                                )?;
                                lock_ctl(fd, &mut hw_locked, id)?;
                                lease_ctl = Some(ctl);
                                write_zero_lease(fd, ctl)
                            }),
                    );

                    // 2c. F9: Verify "Speaker Protection Sleeps" exists and is readable.
                    sleeps_ctl = collect(
                        &mut diffs,
                        find_mixer_ctl(
                            &hw_elems,
                            &mut hw_seen,
                            &kg.sleeps_control,
                            hw_card,
                            "sleeps",
                        )
                        .and_then(|id| {
                            let ctl = resolve_int_or_bool_ctl(fd, id, true, &[0])?;
                            let v = read_scalar_int(fd, ctl)?;
                            u32::try_from(v)
                                .map(|_| ctl)
                                .map_err(|_| format!("'{}' out-of-range initial value {v}", kg.sleeps_control))
                        }),
                    );

                    // 2d. R7: Verify ALL volume controls (0..=201, TLV, floor 0) and ALL amp gain
                    // controls (0..=10, TLV, fixed 10).
                    for vol_name in &kg.volume_controls {
                        if let Some(vid) = collect(
                            &mut diffs,
                            find_mixer_ctl(&hw_elems, &mut hw_seen, vol_name, hw_card, "volume"),
                        ) {
                            let (ctl_opt, d) = inspect_gain_control(
                                fd,
                                vid,
                                "volume",
                                bounds.volume_range,
                                bounds.volume_tlv,
                                bounds.volume_floor,
                            );
                            diffs.extend(d);
                            if let Some(c) = ctl_opt {
                                volume_ctls.push(c);
                            }
                        }
                    }
                    for gain_name in &kg.amp_gain_controls {
                        if let Some(gid) = collect(
                            &mut diffs,
                            find_mixer_ctl(&hw_elems, &mut hw_seen, gain_name, hw_card, "amp gain"),
                        ) {
                            let (_, d) = inspect_gain_control(
                                fd,
                                gid,
                                "amp gain",
                                bounds.amp_gain_range,
                                bounds.amp_gain_tlv,
                                bounds.amp_gain_fixed,
                            );
                            diffs.extend(d);
                        }
                    }

                    // 2e. Lock route control, set Secondary, and verify by readback.
                    route_ctl = collect(
                        &mut diffs,
                        find_mixer_ctl(&hw_elems, &mut hw_seen, &kg.route_control, hw_card, "route")
                            .and_then(|id| {
                                let ctl = resolve_enum_ctl(fd, id, &kg.route_value)?;
                                lock_ctl(fd, &mut hw_locked, id)?;
                                write_and_verify_enum(fd, ctl)?;
                                Ok(ctl)
                            }),
                    );

                    // 2f. Mandatory crossover control locked at 0 (1-way models).
                    collect(
                        &mut diffs,
                        find_mixer_ctl(
                            &hw_elems,
                            &mut hw_seen,
                            &kg.crossover_control,
                            hw_card,
                            "crossover",
                        )
                        .and_then(|id| {
                            let ctl = resolve_int_or_bool_ctl(fd, id, true, &[0])?;
                            lock_ctl(fd, &mut hw_locked, id)?;
                            write_and_verify_int(fd, ctl, 0)
                        }),
                    );

                    // 2g. Mandatory sense switches set to 1 and locked.
                    for sw_name in &kg.sense_switches {
                        collect(
                            &mut diffs,
                            find_mixer_ctl(&hw_elems, &mut hw_seen, sw_name, hw_card, "sense switch")
                                .and_then(|id| {
                                    let ctl = resolve_int_or_bool_ctl(fd, id, false, &[1])?;
                                    lock_ctl(fd, &mut hw_locked, id)?;
                                    write_and_verify_int(fd, ctl, 1)
                                }),
                        );
                    }

                    // 2h. Mandatory speaker switch set to 1 and locked.
                    collect(
                        &mut diffs,
                        find_mixer_ctl(
                            &hw_elems,
                            &mut hw_seen,
                            &kg.speaker_switch,
                            hw_card,
                            "speaker switch",
                        )
                        .and_then(|id| {
                            let ctl = resolve_int_or_bool_ctl(fd, id, false, &[1])?;
                            lock_ctl(fd, &mut hw_locked, id)?;
                            write_and_verify_int(fd, ctl, 1)
                        }),
                    );
                }
            }

            // 3. Open and verify hardware playback PCM with bounded buffer and stall-to-silence.
            let hw_pcm_path = format!("/dev/snd/pcmC{hw_card}D{}p", kg.hw_playback_device);
            if let Some(pcm_file) = collect(
                &mut diffs,
                open_and_verify_pcm_device(
                    &hw_pcm_path,
                    hw_card,
                    kg.hw_playback_device,
                    SNDRV_PCM_STREAM_PLAYBACK,
                ),
            ) {
                let pfd = pcm_file.as_raw_fd();
                hw_pcm = Some(pcm_file);
                if collect(
                    &mut diffs,
                    configure_pcm_hw_params(
                        pfd,
                        &hw_pcm_path,
                        lim.sample_rate_hz,
                        lim.channels,
                        lim.period_frames,
                        lim.hw_buffer_frames,
                    ),
                )
                .is_some()
                {
                    collect(
                        &mut diffs,
                        configure_hw_playback_sw_params(
                            pfd,
                            &hw_pcm_path,
                            lim.period_frames,
                            lim.hw_buffer_frames,
                        ),
                    );
                }
            }

            // 4. Optional Stage 2b IV-sense capture PCM (`pcmC<H>D<sense_dev>c`, S16_LE).
            //    Privacy invariant: open & configure HW/SW params ONLY; NEVER start capture
            //    here — the engine starts sense capture solely while granted & playing audio.
            if let Some(ts) = &lim.thermal_sense {
                let sense_pcm_path =
                    format!("/dev/snd/pcmC{hw_card}D{}c", ts.sense_pcm_device);
                if let Some(pcm_file) = collect(
                    &mut diffs,
                    open_and_verify_pcm_device(
                        &sense_pcm_path,
                        hw_card,
                        ts.sense_pcm_device,
                        SNDRV_PCM_STREAM_CAPTURE,
                    ),
                ) {
                    let sfd = pcm_file.as_raw_fd();
                    sense_pcm = Some(pcm_file);
                    let sense_buf_frames = lim.period_frames.saturating_mul(8);
                    if collect(
                        &mut diffs,
                        configure_pcm_hw_params_with_format(
                            sfd,
                            &sense_pcm_path,
                            SNDRV_PCM_FORMAT_S16_LE,
                            lim.sample_rate_hz,
                            ts.sense_channels,
                            lim.period_frames,
                            sense_buf_frames,
                        ),
                    )
                    .is_some()
                    {
                        collect(
                            &mut diffs,
                            configure_sense_capture_sw_params(
                                sfd,
                                &sense_pcm_path,
                                lim.period_frames,
                                sense_buf_frames,
                            ),
                        );
                    }
                }
            }
        }

        if diffs.is_empty() {
            match (
                lb_ctl,
                lb_pcm,
                slave_active_ctl,
                rate_shift_ctl,
                hw_ctl,
                hw_pcm,
                lease_ctl,
                sleeps_ctl,
                route_ctl,
            ) {
                (
                    Some(loopback_ctl),
                    Some(loopback_pcm),
                    Some(slave_active_ctl),
                    Some(rate_shift_ctl),
                    Some(hw_ctl),
                    Some(hw_pcm),
                    Some(lease_ctl),
                    Some(sleeps_ctl),
                    Some(route_ctl),
                ) => {
                    return Ok(Self {
                        loopback_ctl,
                        loopback_pcm,
                        loopback_locked: lb_locked,
                        slave_active_ctl,
                        rate_shift_ctl,
                        hw_ctl,
                        hw_pcm,
                        sense_pcm,
                        sense_channels,
                        sense_partial_buf: ZeroizeI16Buf::new(
                            lim.period_frames.saturating_mul(sense_channels),
                        ),
                        sense_partial_frames: 0,
                        state_dir: state_dir.to_path_buf(),
                        hw_locked,
                        lease_ctl,
                        sleeps_ctl,
                        route_ctl,
                        volume_ctls,
                        volume_floor: bounds.volume_floor,
                        volume_operating_gain: bounds.volume_operating_gain,
                        checked_first_grant_volume: false,
                        lease_held: false,
                        period_frames: lim.period_frames,
                        channels: lim.channels,
                        zero_buf: vec![0i32; lim.period_frames.saturating_mul(lim.channels)],
                        shutdown_done: false,
                        shutdown_result: Ok(()),
                    });
                }
                (lc, lp, _, rsc, hc, hp, lsc, _, _) => {
                    diffs.push("internal error: incomplete backend state after open".into());
                    let _ = teardown_handles(
                        hc.as_ref(),
                        hp.as_ref(),
                        sense_pcm.as_ref(),
                        &mut hw_locked,
                        lsc,
                        lc.as_ref(),
                        lp.as_ref(),
                        &mut lb_locked,
                        rsc,
                    );
                    return Err(diffs);
                }
            }
        }

        let _ = teardown_handles(
            hw_ctl.as_ref(),
            hw_pcm.as_ref(),
            sense_pcm.as_ref(),
            &mut hw_locked,
            lease_ctl,
            lb_ctl.as_ref(),
            lb_pcm.as_ref(),
            &mut lb_locked,
            rate_shift_ctl,
        );
        Err(diffs)
    }

    pub fn open_with_state_dir(
        profile: &SignalPathProfile,
        state_dir: &Path,
    ) -> Result<Self, String> {
        Self::open_and_check(profile, state_dir).map_err(|diffs| diffs.join("; "))
    }

    pub fn open(profile: &SignalPathProfile) -> Result<Self, String> {
        Self::open_with_state_dir(profile, Path::new(DEFAULT_STATE_DIR))
    }

    /// Verify after the first grant that `macaudio_spk_gain(ma, true)` raised every speaker
    /// volume control to `volume_operating_gain` (`201` on J313). On real `macaudio.c` this
    /// succeeds immediately on the first read (0 ms); on async mock user controls, retries up
    /// to 10 ms only while still at `volume_floor` (`0`).
    fn verify_first_grant_operating_gain(&self) -> Result<(), String> {
        for attempt in 0..=10 {
            let mut still_at_floor = false;
            let mut mismatch = None;
            for &ctl in &self.volume_ctls {
                let (vals, len) = read_all_int_slots(self.hw_ctl.as_raw_fd(), ctl)?;
                for (slot, &got) in vals[..len].iter().enumerate() {
                    if got != self.volume_operating_gain {
                        if got == self.volume_floor {
                            still_at_floor = true;
                        }
                        mismatch = Some(format!(
                            "post-grant volume '{}'[{slot}] value {got} != expected {}",
                            ctl.id.name_str(),
                            self.volume_operating_gain
                        ));
                    }
                }
            }
            let Some(err) = mismatch else {
                return Ok(());
            };
            if !still_at_floor || attempt == 10 {
                return Err(err);
            }
            if sleep_stoppable_ms(1)? == WaitOutcome::StopRequested {
                return Err(err);
            }
        }
        unreachable!()
    }

    /// F2, F6, T1: Idempotent safe teardown. Writes `0` to `lease_control` and drops `hw_pcm`
    /// BEFORE logging; unlocks lease control first, then remaining controls.
    pub fn safe_shutdown(&mut self) -> Result<(), String> {
        if self.shutdown_done {
            return self.shutdown_result.clone();
        }
        self.shutdown_done = true;

        self.lease_held = false;
        self.sense_partial_buf.zeroize_volatile();
        self.sense_partial_frames = 0;

        let lease_res = teardown_handles(
            Some(&self.hw_ctl),
            Some(&self.hw_pcm),
            self.sense_pcm.as_ref(),
            &mut self.hw_locked,
            Some(self.lease_ctl),
            Some(&self.loopback_ctl),
            Some(&self.loopback_pcm),
            &mut self.loopback_locked,
            Some(self.rate_shift_ctl),
        );
        if let Err(ref e) = lease_res {
            log!("rouge-audio-dsp: shutdown revoke failed: {e}");
        }
        self.shutdown_result = lease_res;
        self.shutdown_result.clone()
    }
}

impl Drop for LinuxSignalPathBackend {
    fn drop(&mut self) {
        let _ = self.safe_shutdown();
    }
}

/// F2, F8, R4: Non-blocking bounded hardware playback write; rejects out-of-range frame counts
/// and enforces the earlier of `now + HW_WRITE_POLL_NS` and `block_deadline_ns`.
fn write_hw_samples(
    hw_pcm_fd: c_int,
    period_frames: usize,
    channels: usize,
    buf: &[i32],
    block_deadline_ns: u64,
) -> Result<(), PcmWriteError> {
    if STOP_REQUESTED.load(Ordering::SeqCst) {
        return Err(PcmWriteError::Interrupted);
    }
    let expected_samples = period_frames.saturating_mul(channels);
    if buf.len() != expected_samples {
        return Err(PcmWriteError::Io(format!(
            "playback buffer len {} != expected {expected_samples}",
            buf.len()
        )));
    }

    let deadline_ns = boottime_ns()
        .map_err(PcmWriteError::Io)?
        .saturating_add(HW_WRITE_POLL_NS)
        .min(block_deadline_ns);
    let mut frames_written: usize = 0;

    let timeout_err = |fd: c_int, written: usize, expected: usize| {
        let _ = ioctl_noarg_retry_teardown(fd, SNDRV_PCM_IOCTL_DROP);
        if written > 0 {
            PcmWriteError::ShortWrite { written, expected }
        } else {
            PcmWriteError::TimedOut
        }
    };

    loop {
        if STOP_REQUESTED.load(Ordering::SeqCst) {
            return Err(PcmWriteError::Interrupted);
        }
        if boottime_ns().map_err(PcmWriteError::Io)? >= deadline_ns {
            return Err(timeout_err(hw_pcm_fd, frames_written, period_frames));
        }
        let rem_frames = period_frames.saturating_sub(frames_written);
        let sample_off = frames_written.saturating_mul(channels);
        let mut xfer = SndXferi {
            result: 0,
            // SAFETY: `sample_off < buf.len()` because `frames_written < period_frames`.
            buf: unsafe { buf.as_ptr().add(sample_off) } as *mut c_void,
            frames: rem_frames as u64,
        };
        let need_poll = match ioctl_once(hw_pcm_fd, SNDRV_PCM_IOCTL_WRITEI_FRAMES, &mut xfer) {
            Ok(()) => {
                let Ok(wrote) = usize::try_from(xfer.result) else {
                    let _ = ioctl_noarg_retry_teardown(hw_pcm_fd, SNDRV_PCM_IOCTL_DROP);
                    return Err(PcmWriteError::Io(format!(
                        "hw write invalid result {}",
                        xfer.result
                    )));
                };
                if wrote == 0 || wrote > rem_frames {
                    let _ = ioctl_noarg_retry_teardown(hw_pcm_fd, SNDRV_PCM_IOCTL_DROP);
                    return Err(PcmWriteError::Io(format!(
                        "hw write frames {wrote} outside 1..={rem_frames}"
                    )));
                }
                frames_written = frames_written.saturating_add(wrote);
                if frames_written == period_frames {
                    return Ok(());
                }
                true
            }
            Err(e) => match e.raw_os_error() {
                Some(EAGAIN) => true,
                Some(EINTR) => {
                    if STOP_REQUESTED.load(Ordering::SeqCst) {
                        return Err(PcmWriteError::Interrupted);
                    }
                    false
                }
                Some(EPIPE) => return Err(PcmWriteError::Underrun),
                Some(ESTRPIPE) => return Err(PcmWriteError::Suspended),
                _ => return Err(PcmWriteError::Io(format!("WRITEI_FRAMES: {e}"))),
            },
        };

        if need_poll {
            let rem_ns = deadline_ns.saturating_sub(boottime_ns().map_err(PcmWriteError::Io)?);
            if rem_ns == 0 {
                return Err(timeout_err(hw_pcm_fd, frames_written, period_frames));
            }
            let rem_ms = rem_ns.div_ceil(1_000_000).min(i32::MAX as u64) as c_int;
            let mut pfd = PollFd {
                fd: hw_pcm_fd,
                events: POLLOUT,
                revents: 0,
            };
            // SAFETY: `pfd` is a valid single `PollFd`.
            let rc = unsafe { poll(&mut pfd, 1, rem_ms) };
            if STOP_REQUESTED.load(Ordering::SeqCst) {
                return Err(PcmWriteError::Interrupted);
            }
            if rc < 0 {
                let pe = io::Error::last_os_error();
                if pe.raw_os_error() == Some(EINTR) {
                    continue;
                }
                return Err(PcmWriteError::Io(format!("hw playback poll: {pe}")));
            }
            if rc == 0 || boottime_ns().map_err(PcmWriteError::Io)? >= deadline_ns {
                return Err(timeout_err(hw_pcm_fd, frames_written, period_frames));
            }
            if (pfd.revents & (POLLHUP | POLLNVAL)) != 0 {
                return Err(PcmWriteError::Io(format!(
                    "hw playback hangup 0x{:x}",
                    pfd.revents
                )));
            }
        }
    }
}

impl SignalPathBackend for LinuxSignalPathBackend {
    fn stop_requested(&self) -> bool {
        STOP_REQUESTED.load(Ordering::SeqCst)
    }

    fn now_boottime_ns(&self) -> Result<u64, String> {
        boottime_ns()
    }

    fn is_loopback_active(&mut self) -> Result<bool, String> {
        Ok(read_scalar_int(self.loopback_ctl.as_raw_fd(), self.slave_active_ctl)? != 0)
    }

    fn wait_for_active_or_stop(&mut self) -> Result<WaitOutcome, String> {
        let stop_fd = ensure_stop_event_fd()?;
        poll_idle_ctl_or_stop(self.loopback_ctl.as_raw_fd(), stop_fd, &STOP_REQUESTED)
    }

    fn sleep_stoppable_ms(&mut self, ms: u32) -> Result<WaitOutcome, String> {
        sleep_stoppable_ms(ms)
    }

    fn prepare_and_start_loopback_capture(&mut self) -> Result<(), String> {
        let _ = ioctl_noarg_retry_stoppable(self.loopback_pcm.as_raw_fd(), SNDRV_PCM_IOCTL_DROP);
        ioctl_noarg_retry_stoppable(self.loopback_pcm.as_raw_fd(), SNDRV_PCM_IOCTL_PREPARE)
            .map_err(|e| format!("loopback PREPARE: {e}"))?;
        ioctl_noarg_retry_stoppable(self.loopback_pcm.as_raw_fd(), SNDRV_PCM_IOCTL_START)
            .map_err(|e| format!("loopback START: {e}"))
    }

    fn drop_loopback_capture(&mut self) -> Result<(), String> {
        ioctl_noarg_retry_teardown(self.loopback_pcm.as_raw_fd(), SNDRV_PCM_IOCTL_DROP)
            .map_err(|e| format!("loopback DROP: {e}"))
    }

    /// P5, F8, R4, R11: Non-blocking 20 ms bounded capture read; rejects out-of-range frame counts
    /// and enforces deadline after every wait and `EINTR`.
    fn read_loopback_period(&mut self, buf: &mut [i32]) -> Result<(), PcmReadError> {
        let expected_samples = self.period_frames.saturating_mul(self.channels);
        if buf.len() != expected_samples {
            return Err(PcmReadError::Io(format!(
                "capture buffer len {} != expected {expected_samples}",
                buf.len()
            )));
        }

        let deadline_ns = boottime_ns()
            .map_err(PcmReadError::Io)?
            .saturating_add(ACTIVE_READ_POLL_NS);
        let mut frames_read: usize = 0;

        loop {
            if STOP_REQUESTED.load(Ordering::SeqCst) {
                return Err(PcmReadError::Interrupted);
            }
            let rem_ns = deadline_ns.saturating_sub(boottime_ns().map_err(PcmReadError::Io)?);
            if rem_ns == 0 {
                return Err(PcmReadError::Timeout);
            }
            let rem_ms = rem_ns.div_ceil(1_000_000).min(i32::MAX as u64) as c_int;

            let mut pfds = [
                PollFd {
                    fd: self.loopback_pcm.as_raw_fd(),
                    events: POLLIN,
                    revents: 0,
                },
                PollFd {
                    fd: self.loopback_ctl.as_raw_fd(),
                    events: POLLIN,
                    revents: 0,
                },
            ];
            // SAFETY: `pfds` points to 2 valid `PollFd` entries.
            let rc = unsafe { poll(pfds.as_mut_ptr(), 2 as c_ulong, rem_ms) };
            if STOP_REQUESTED.load(Ordering::SeqCst) {
                return Err(PcmReadError::Interrupted);
            }
            if rc < 0 {
                let e = io::Error::last_os_error();
                if e.raw_os_error() == Some(EINTR) {
                    continue;
                }
                return Err(PcmReadError::Io(format!("loopback poll: {e}")));
            }
            if rc == 0 || boottime_ns().map_err(PcmReadError::Io)? >= deadline_ns {
                return Err(PcmReadError::Timeout);
            }

            if (pfds[1].revents & (POLLERR | POLLHUP | POLLNVAL)) != 0 {
                return Err(PcmReadError::Io(format!(
                    "loopback control poll error 0x{:x}",
                    pfds[1].revents
                )));
            }
            if (pfds[1].revents & POLLIN) != 0 {
                drain_ctl_events_nonblock(self.loopback_ctl.as_raw_fd(), &STOP_REQUESTED)
                    .map_err(PcmReadError::Io)?;
                if !self.is_loopback_active().map_err(PcmReadError::Io)? {
                    return Err(PcmReadError::Inactive);
                }
            }

            if (pfds[0].revents & (POLLHUP | POLLNVAL)) != 0 {
                return Err(PcmReadError::Io(format!(
                    "loopback PCM hangup 0x{:x}",
                    pfds[0].revents
                )));
            }
            if (pfds[0].revents & (POLLIN | POLLERR)) == 0 {
                continue;
            }

            let rem_frames = self.period_frames.saturating_sub(frames_read);
            let sample_off = frames_read.saturating_mul(self.channels);
            let mut xfer = SndXferi {
                result: 0,
                // SAFETY: `sample_off < buf.len()` because `frames_read < self.period_frames`.
                buf: unsafe { buf.as_mut_ptr().add(sample_off) } as *mut c_void,
                frames: rem_frames as u64,
            };
            match ioctl_once(
                self.loopback_pcm.as_raw_fd(),
                SNDRV_PCM_IOCTL_READI_FRAMES,
                &mut xfer,
            ) {
                Ok(()) => {
                    let Ok(got) = usize::try_from(xfer.result) else {
                        return Err(PcmReadError::Io(format!(
                            "loopback invalid read result {}",
                            xfer.result
                        )));
                    };
                    if got == 0 || got > rem_frames {
                        return Err(PcmReadError::Io(format!(
                            "loopback read frames {got} outside 1..={rem_frames}"
                        )));
                    }
                    frames_read = frames_read.saturating_add(got);
                    if frames_read == self.period_frames {
                        return Ok(());
                    }
                }
                Err(e) => match e.raw_os_error() {
                    Some(EAGAIN) => continue,
                    Some(EINTR) => {
                        if STOP_REQUESTED.load(Ordering::SeqCst) {
                            return Err(PcmReadError::Interrupted);
                        }
                    }
                    Some(EPIPE) => return Err(PcmReadError::Overrun),
                    Some(ESTRPIPE) => return Err(PcmReadError::Suspended),
                    _ => return Err(PcmReadError::Io(format!("READI_FRAMES: {e}"))),
                },
            }
        }
    }

    fn read_sleep_count(&mut self) -> Result<u32, String> {
        let raw = read_scalar_int(self.hw_ctl.as_raw_fd(), self.sleeps_ctl)?;
        u32::try_from(raw)
            .map_err(|_| format!("invalid '{}' value {raw}", self.sleeps_ctl.id.name_str()))
    }

    fn verify_and_ensure_route(&mut self) -> Result<(), String> {
        let mut rd = SndCtlElemValue {
            id: self.route_ctl.id,
            ..SndCtlElemValue::default()
        };
        ioctl_retry_stoppable(self.hw_ctl.as_raw_fd(), SNDRV_CTL_IOCTL_ELEM_READ, &mut rd)
            .map_err(|e| format!("ELEM_READ '{}': {e}", self.route_ctl.id.name_str()))?;
        if rd.id.numid == self.route_ctl.id.numid
            && rd.get_enum_slot(0) == self.route_ctl.expected_item
        {
            return Ok(());
        }
        write_and_verify_enum(self.hw_ctl.as_raw_fd(), self.route_ctl)
    }

    fn grant_or_renew_lease(&mut self, lease_ms: u32) -> Result<(), LeaseWriteError> {
        let mut val = SndCtlElemValue {
            id: self.lease_ctl.id,
            ..SndCtlElemValue::default()
        };
        val.set_int_slot(self.lease_ctl.elem_type, 0, i64::from(lease_ms));
        match retry_unlock_ioctl(
            || ioctl_once(self.hw_ctl.as_raw_fd(), SNDRV_CTL_IOCTL_ELEM_WRITE, &mut val),
            || STOP_REQUESTED.load(Ordering::SeqCst),
        ) {
            Ok(()) => {
                if !self.checked_first_grant_volume {
                    if let Err(msg) = self.verify_first_grant_operating_gain() {
                        let _ = self.revoke_lease();
                        return Err(LeaseWriteError::Io(msg));
                    }
                    self.checked_first_grant_volume = true;
                }
                self.lease_held = true;
                Ok(())
            }
            Err(e) => match e.raw_os_error() {
                Some(EBUSY) => Err(LeaseWriteError::RouteMoved),
                Some(ETIMEDOUT) => Err(LeaseWriteError::TimedOut),
                Some(EINTR) => Err(LeaseWriteError::Interrupted),
                _ => Err(LeaseWriteError::Io(format!(
                    "ELEM_WRITE '{}': {e}",
                    self.lease_ctl.id.name_str()
                ))),
            },
        }
    }

    fn revoke_lease(&mut self) -> Result<(), String> {
        self.lease_held = false;
        let _ = self.drop_sense_capture();
        write_zero_lease(self.hw_ctl.as_raw_fd(), self.lease_ctl)
    }

    fn prepare_hw_playback(&mut self) -> Result<(), String> {
        ioctl_noarg_retry_stoppable(self.hw_pcm.as_raw_fd(), SNDRV_PCM_IOCTL_PREPARE)
            .map_err(|e| format!("hw PREPARE: {e}"))
    }

    fn drop_hw_playback(&mut self) -> Result<(), String> {
        ioctl_noarg_retry_teardown(self.hw_pcm.as_raw_fd(), SNDRV_PCM_IOCTL_DROP)
            .map_err(|e| format!("hw DROP: {e}"))
    }

    /// F2, F8, R4: Non-blocking bounded hardware playback write of a verified [`ProcessedBlock`].
    fn write_hw_period(
        &mut self,
        block: &ProcessedBlock<'_>,
        block_deadline_ns: u64,
    ) -> Result<(), PcmWriteError> {
        write_hw_samples(
            self.hw_pcm.as_raw_fd(),
            self.period_frames,
            self.channels,
            block.samples(),
            block_deadline_ns,
        )
    }

    /// F2, F8, R4: Non-blocking bounded hardware playback write of one period of digital zeros.
    fn write_hw_zero_period(&mut self, block_deadline_ns: u64) -> Result<(), PcmWriteError> {
        write_hw_samples(
            self.hw_pcm.as_raw_fd(),
            self.period_frames,
            self.channels,
            &self.zero_buf,
            block_deadline_ns,
        )
    }

    fn hw_playback_status(&mut self) -> Result<HwPlaybackStatus, String> {
        let mut status = SndPcmStatus::default();
        ioctl_retry_stoppable(self.hw_pcm.as_raw_fd(), SNDRV_PCM_IOCTL_STATUS, &mut status)
            .map_err(|e| format!("hw STATUS: {e}"))?;
        Ok(HwPlaybackStatus {
            is_running: status.state == SNDRV_PCM_STATE_RUNNING,
            delay_frames: status.delay,
        })
    }

    fn set_rate_shift_ppm(&mut self, ppm: i32) -> Result<(), String> {
        let raw = ppm_to_rate_shift_raw(ppm);
        let mut val = SndCtlElemValue {
            id: self.rate_shift_ctl.id,
            ..SndCtlElemValue::default()
        };
        val.set_int_slot(self.rate_shift_ctl.elem_type, 0, raw);
        ioctl_retry_stoppable(
            self.loopback_ctl.as_raw_fd(),
            SNDRV_CTL_IOCTL_ELEM_WRITE,
            &mut val,
        )
        .map_err(|e| format!("rate shift write ({raw}): {e}"))
    }

    fn has_sense_pcm(&self) -> bool {
        self.sense_pcm.is_some()
    }

    fn prepare_and_start_sense_capture(&mut self) -> Result<(), String> {
        self.sense_partial_buf.zeroize_volatile();
        self.sense_partial_frames = 0;
        if !self.lease_held {
            return Err("refusing sense capture start without active speaker protection lease".into());
        }
        let Some(pcm) = self.sense_pcm.as_ref() else {
            return Ok(());
        };
        let fd = pcm.as_raw_fd();
        let _ = ioctl_noarg_retry_stoppable(fd, SNDRV_PCM_IOCTL_DROP);
        ioctl_noarg_retry_stoppable(fd, SNDRV_PCM_IOCTL_PREPARE)
            .map_err(|e| format!("sense PREPARE: {e}"))?;
        if let Err(e) = ioctl_noarg_retry_stoppable(fd, SNDRV_PCM_IOCTL_START) {
            // Leave sense PCM strictly dropped if START fails after PREPARE.
            let _ = ioctl_noarg_retry_teardown(fd, SNDRV_PCM_IOCTL_DROP);
            return Err(format!("sense START: {e}"));
        }
        Ok(())
    }

    fn drop_sense_capture(&mut self) -> Result<(), String> {
        self.sense_partial_buf.zeroize_volatile();
        self.sense_partial_frames = 0;
        let Some(pcm) = self.sense_pcm.as_ref() else {
            return Ok(());
        };
        ioctl_noarg_retry_teardown(pcm.as_raw_fd(), SNDRV_PCM_IOCTL_DROP)
            .map_err(|e| format!("sense DROP: {e}"))
    }

    fn read_sense_period_nonblocking(
        &mut self,
        buf: &mut [i16],
    ) -> Result<SenseReadStatus, SenseReadError> {
        if !self.lease_held {
            buf.fill(0);
            self.sense_partial_buf.zeroize_volatile();
            self.sense_partial_frames = 0;
            return Err(SenseReadError::Io(
                "refusing sense read without active speaker protection lease".into(),
            ));
        }
        let Some(pcm) = self.sense_pcm.as_ref() else {
            return Ok(SenseReadStatus::WouldBlock);
        };
        let expected_samples = self.period_frames.saturating_mul(self.sense_channels);
        if buf.len() != expected_samples || self.sense_partial_buf.len() != expected_samples {
            buf.fill(0);
            self.sense_partial_buf.zeroize_volatile();
            self.sense_partial_frames = 0;
            return Err(SenseReadError::Io(format!(
                "sense buffer len {} != expected {expected_samples}",
                buf.len()
            )));
        }
        let fd = pcm.as_raw_fd();
        loop {
            if STOP_REQUESTED.load(Ordering::SeqCst) {
                self.sense_partial_buf.zeroize_volatile();
                self.sense_partial_frames = 0;
                return Err(SenseReadError::Interrupted);
            }
            let rem_frames = self.period_frames.saturating_sub(self.sense_partial_frames);
            let sample_off = self.sense_partial_frames.saturating_mul(self.sense_channels);
            let mut xfer = SndXferi {
                result: 0,
                // SAFETY: `sample_off < sense_partial_buf.len()` because
                // `sense_partial_frames < self.period_frames`.
                buf: unsafe { self.sense_partial_buf.as_mut_ptr().add(sample_off) } as *mut c_void,
                frames: rem_frames as u64,
            };
            match ioctl_once(fd, SNDRV_PCM_IOCTL_READI_FRAMES, &mut xfer) {
                Ok(()) => {
                    let Ok(got) = usize::try_from(xfer.result) else {
                        self.sense_partial_buf.zeroize_volatile();
                        self.sense_partial_frames = 0;
                        return Err(SenseReadError::Io(format!(
                            "sense invalid read result {}",
                            xfer.result
                        )));
                    };
                    if got == 0 || got > rem_frames {
                        self.sense_partial_buf.zeroize_volatile();
                        self.sense_partial_frames = 0;
                        return Err(SenseReadError::Io(format!(
                            "sense read frames {got} outside 1..={rem_frames}"
                        )));
                    }
                    self.sense_partial_frames = self.sense_partial_frames.saturating_add(got);
                    if self.sense_partial_frames == self.period_frames {
                        buf.copy_from_slice(self.sense_partial_buf.as_slice());
                        // Privacy invariant: volatile-zero staging buffer immediately after handoff.
                        self.sense_partial_buf.zeroize_volatile();
                        self.sense_partial_frames = 0;
                        return Ok(SenseReadStatus::Ready);
                    }
                }
                Err(e) => match e.raw_os_error() {
                    Some(EAGAIN) => return Ok(SenseReadStatus::WouldBlock),
                    Some(EINTR) => {
                        if STOP_REQUESTED.load(Ordering::SeqCst) {
                            self.sense_partial_buf.zeroize_volatile();
                            self.sense_partial_frames = 0;
                            return Err(SenseReadError::Interrupted);
                        }
                        return Ok(SenseReadStatus::WouldBlock);
                    }
                    Some(EPIPE) => {
                        self.sense_partial_buf.zeroize_volatile();
                        self.sense_partial_frames = 0;
                        return Err(SenseReadError::Overrun);
                    }
                    Some(ESTRPIPE) => {
                        self.sense_partial_buf.zeroize_volatile();
                        self.sense_partial_frames = 0;
                        return Err(SenseReadError::Suspended);
                    }
                    _ => {
                        self.sense_partial_buf.zeroize_volatile();
                        self.sense_partial_frames = 0;
                        return Err(SenseReadError::Io(format!("sense READI_FRAMES: {e}")));
                    }
                },
            }
        }
    }

    fn check_electrical_fault_latch(&self) -> Result<bool, String> {
        check_electrical_fault_latch_in(&self.state_dir)
    }

    fn write_electrical_fault_latch(&mut self, reason_code: &str) -> Result<(), String> {
        write_electrical_fault_latch_in(&self.state_dir, reason_code)
    }
}

/// Silent `--check` mode: executes the exact same `open_and_check` path as real service
/// startup, verifies whether the persistent electrical-fault boot latch is active, prints
/// EVERY difference without stopping at the first, NEVER grants a lease (`> 0`) or plays
/// audio, and immediately runs `safe_shutdown()` on success so all controls unlock cleanly.
pub fn run_alsa_signal_path_check_with_state_dir(
    profile: &SignalPathProfile,
    state_dir: &Path,
) -> Result<(), String> {
    install_signal_handlers()?;
    let mut latch_diff: Option<String> = None;
    match check_electrical_fault_latch_in(state_dir) {
        Ok(true) => {
            latch_diff = Some(format!(
                "electrical fault latch is ACTIVE in {} (speakers muted until next boot)",
                state_dir.display()
            ));
        }
        Ok(false) => {}
        Err(e) => {
            latch_diff = Some(format!("electrical fault latch check failed: {e}"));
        }
    }
    match LinuxSignalPathBackend::open_and_check(profile, state_dir) {
        Ok(mut backend) => {
            if let Err(e) = backend.safe_shutdown() {
                return Err(format!("check teardown failed: {e}"));
            }
            if let Some(msg) = latch_diff {
                log!("rouge-audio-dsp: check diff 1/1: {msg}");
                return Err("check failed with 1 difference(s)".into());
            }
            _ = std::io::Write::write_fmt(
                &mut std::io::stdout(),
                format_args!("rouge-audio-dsp: check ok (profile={}, 0 differences)\n", profile.id),
            );
            Ok(())
        }
        Err(mut diffs) => {
            if let Some(msg) = latch_diff {
                diffs.push(msg);
            }
            let total = diffs.len();
            for (idx, msg) in diffs.iter().enumerate() {
                log!("rouge-audio-dsp: check diff {}/{total}: {msg}", idx + 1);
            }
            Err(format!("check failed with {total} difference(s)"))
        }
    }
}

pub fn run_alsa_signal_path_check(profile: &SignalPathProfile) -> Result<(), String> {
    run_alsa_signal_path_check_with_state_dir(profile, Path::new(DEFAULT_STATE_DIR))
}

pub fn run_alsa_signal_path_lease_service_with_state_dir(
    profile: &SignalPathProfile,
    state_dir: &Path,
) -> Result<(), ServiceError> {
    install_signal_handlers().map_err(ServiceError::general)?;
    let mut backend = match LinuxSignalPathBackend::open_with_state_dir(profile, state_dir) {
        Ok(b) => b,
        Err(_) if STOP_REQUESTED.load(Ordering::SeqCst) => return Ok(()),
        Err(e) => return Err(ServiceError::general(e)),
    };
    log!(
        "rouge-audio-dsp: active profile={} guard={} hw={} dev={} loopback={} rate={}Hz ch={} period={} buf={} ceiling_cdb={}",
        profile.id,
        profile.kernel_guard.kind,
        profile.kernel_guard.hw_card_id,
        profile.kernel_guard.hw_playback_device,
        profile.kernel_guard.loopback_card_id,
        profile.limiter.sample_rate_hz,
        profile.limiter.channels,
        profile.limiter.period_frames,
        profile.limiter.hw_buffer_frames,
        profile.limiter.ceiling_cdb,
    );
    let run_res = run_signal_path_service_status(profile, &mut backend);
    let shutdown_res = backend.safe_shutdown();
    match (run_res, shutdown_res) {
        (Ok(_stats), Ok(())) => Ok(()),
        (Ok(_), Err(s)) => Err(ServiceError::general(format!("safe shutdown failed: {s}"))),
        (Err(e), Ok(())) => Err(e),
        (Err(e), Err(s)) => Err(ServiceError {
            exit_code: e.exit_code,
            message: format!("{}; safe shutdown failed: {s}", e.message),
        }),
    }
}

pub fn run_alsa_signal_path_lease_service(profile: &SignalPathProfile) -> Result<(), ServiceError> {
    run_alsa_signal_path_lease_service_with_state_dir(profile, Path::new(DEFAULT_STATE_DIR))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write as _;
    use std::os::unix::net::UnixStream;
    use std::sync::Arc;
    use std::time::{Duration, Instant};

    use crate::alsa::linux::{close, create_stop_event_fd, write_eventfd_one};

    struct OwnedRawFd(c_int);
    impl Drop for OwnedRawFd {
        fn drop(&mut self) {
            if self.0 >= 0 {
                // SAFETY: `self.0` is an exclusively owned test descriptor.
                unsafe {
                    close(self.0);
                }
            }
        }
    }

    fn elem(numid: u32) -> SndCtlElemId {
        SndCtlElemId {
            numid,
            ..SndCtlElemId::default()
        }
    }

    #[test]
    fn test_idle_wait_wakes_immediately_on_stop_eventfd() {
        let (ctl_rx, _ctl_tx) = UnixStream::pair().expect("UnixStream::pair");
        ctl_rx.set_nonblocking(true).expect("set_nonblocking");
        let stop_fd = OwnedRawFd(create_stop_event_fd().expect("create_stop_event_fd"));
        let stop_flag = Arc::new(AtomicBool::new(false));

        let ctl_raw = ctl_rx.as_raw_fd();
        let stop_raw = stop_fd.0;
        let stop_flag_bg = Arc::clone(&stop_flag);
        let ready = Arc::new(AtomicBool::new(false));
        let ready_bg = Arc::clone(&ready);
        let signaler = std::thread::spawn(move || {
            while !ready_bg.load(Ordering::Acquire) {
                std::thread::yield_now();
            }
            std::thread::sleep(Duration::from_millis(15));
            let sent = Instant::now();
            stop_flag_bg.store(true, Ordering::SeqCst);
            write_eventfd_one(stop_raw);
            sent
        });

        ready.store(true, Ordering::Release);
        let outcome = poll_idle_ctl_or_stop(ctl_raw, stop_raw, &stop_flag).expect("idle wait");
        let woke = Instant::now();
        let sent = signaler.join().expect("signaler thread");

        assert_eq!(outcome, WaitOutcome::StopRequested);
        assert!(
            woke.saturating_duration_since(sent) < Duration::from_secs(2),
            "idle wait took {:?} after stop signal (expected < 2 s)",
            woke.saturating_duration_since(sent)
        );
    }

    #[test]
    fn test_idle_wait_blocks_without_timer_and_wakes_on_ctl_event() {
        let (ctl_rx, mut ctl_tx) = UnixStream::pair().expect("UnixStream::pair");
        ctl_rx.set_nonblocking(true).expect("set_nonblocking");
        let stop_fd = OwnedRawFd(create_stop_event_fd().expect("create_stop_event_fd"));
        let stop_flag = Arc::new(AtomicBool::new(false));
        let woke_flag = Arc::new(AtomicBool::new(false));

        let ctl_raw = ctl_rx.as_raw_fd();
        let stop_raw = stop_fd.0;
        let stop_flag_bg = Arc::clone(&stop_flag);
        let woke_flag_bg = Arc::clone(&woke_flag);
        let waiter = std::thread::spawn(move || {
            let res = poll_idle_ctl_or_stop(ctl_raw, stop_raw, &stop_flag_bg);
            let woke_at = Instant::now();
            woke_flag_bg.store(true, Ordering::SeqCst);
            (res, woke_at)
        });

        // Stay silent for 120 ms: with the 60 s backstop, no short timer should wake the thread.
        std::thread::sleep(Duration::from_millis(120));
        assert!(
            !woke_flag.load(Ordering::SeqCst),
            "idle wait woke spuriously with no control event or stop signal"
        );

        // Emit one exact-size ALSA control event and verify immediate wakeup and drain.
        let ev_bytes = [0u8; std::mem::size_of::<SndCtlEvent>()];
        let sent = Instant::now();
        ctl_tx.write_all(&ev_bytes).expect("write control event");

        let (res, woke_at) = waiter.join().expect("waiter thread");
        assert_eq!(res.expect("idle wait wakeup"), WaitOutcome::Wakeup);
        assert!(
            woke_at.saturating_duration_since(sent) < Duration::from_secs(2),
            "control-event wakeup took {:?} (expected < 2 s)",
            woke_at.saturating_duration_since(sent)
        );

        // Confirm `drain_ctl_events_nonblock` actually drained the event (next read is EAGAIN).
        let mut probe = [0u8; 1];
        let rc = unsafe { read(ctl_raw, probe.as_mut_ptr().cast::<c_void>(), 1) };
        assert_eq!(rc, -1);
        assert_eq!(io::Error::last_os_error().raw_os_error(), Some(EAGAIN));
    }

    #[test]
    fn test_idle_wait_drains_stale_stop_eventfd_and_reports_ctl_hangup() {
        let (ctl_rx, mut ctl_tx) = UnixStream::pair().expect("UnixStream::pair");
        ctl_rx.set_nonblocking(true).expect("set_nonblocking");
        let stop_fd = OwnedRawFd(create_stop_event_fd().expect("create_stop_event_fd"));
        let stop_flag = Arc::new(AtomicBool::new(false));
        let woke_flag = Arc::new(AtomicBool::new(false));

        // Seed a stale readability count without setting `stop_flag`: must drain and keep waiting.
        write_eventfd_one(stop_fd.0);

        let ctl_raw = ctl_rx.as_raw_fd();
        let stop_raw = stop_fd.0;
        let stop_flag_bg = Arc::clone(&stop_flag);
        let woke_flag_bg = Arc::clone(&woke_flag);
        let waiter = std::thread::spawn(move || {
            let res = poll_idle_ctl_or_stop(ctl_raw, stop_raw, &stop_flag_bg);
            woke_flag_bg.store(true, Ordering::SeqCst);
            res
        });

        // Confirm the waiter actually drained `stop_fd` (no longer POLLIN) rather than ignoring it
        // or busy-looping.
        let drain_deadline = Instant::now() + Duration::from_secs(1);
        let mut drained = false;
        while Instant::now() < drain_deadline {
            let mut pfd = PollFd {
                fd: stop_raw,
                events: POLLIN,
                revents: 0,
            };
            // SAFETY: `pfd` is a valid single `PollFd` for the live test eventfd.
            let rc = unsafe { poll(&mut pfd, 1, 0) };
            assert!(
                rc >= 0,
                "poll(stop_fd) failed: {}",
                io::Error::last_os_error()
            );
            if rc == 0 {
                drained = true;
                break;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        assert!(drained, "waiter did not drain stale stop eventfd within 1 s");

        std::thread::sleep(Duration::from_millis(50));
        assert!(
            !woke_flag.load(Ordering::SeqCst),
            "stale eventfd count caused spurious return without stop_flag"
        );

        let ev_bytes = [0u8; std::mem::size_of::<SndCtlEvent>()];
        ctl_tx.write_all(&ev_bytes).expect("write control event");
        assert_eq!(
            waiter.join().expect("waiter thread").expect("wakeup"),
            WaitOutcome::Wakeup
        );

        // Hangup on the control peer must return an error immediately.
        drop(ctl_tx);
        let err = poll_idle_ctl_or_stop(ctl_raw, stop_raw, &stop_flag).unwrap_err();
        assert!(
            err.contains("loopback control poll error"),
            "unexpected hangup error: {err}"
        );
    }

    #[test]
    fn test_hw_unlock_order_unlocks_lease_control_first() {
        let locked = vec![elem(10), elem(20), elem(30), elem(40), elem(50)];
        let got: Vec<u32> = hw_unlock_order(&locked, 10)
            .into_iter()
            .map(|id| id.numid)
            .collect();
        assert_eq!(got, vec![10, 50, 40, 30, 20]);

        let got_mid: Vec<u32> = hw_unlock_order(&locked, 30)
            .into_iter()
            .map(|id| id.numid)
            .collect();
        assert_eq!(got_mid, vec![30, 50, 40, 20, 10]);
    }

    #[test]
    fn test_collect_gain_control_diffs_range_floor_and_multi_diff() {
        use crate::profiles::J313_MODEL_BOUNDS;

        // 1. Valid J313 volume in lease mode: open range 0..=201, TLV, floor 0.
        let ok_vol = collect_gain_control_diffs(
            "Left Speaker Playback Volume",
            "volume",
            (0, 201),
            J313_MODEL_BOUNDS.volume_range,
            Some((16, &J313_MODEL_BOUNDS.volume_tlv)),
            J313_MODEL_BOUNDS.volume_tlv,
            &[0],
            J313_MODEL_BOUNDS.volume_floor,
        );
        assert!(ok_vol.is_empty(), "unexpected diffs: {ok_vol:?}");

        // 2. Refuses a card that keeps locked range (0, 1) after interface switch.
        let locked_range = collect_gain_control_diffs(
            "Left Speaker Playback Volume",
            "volume",
            (0, 1),
            J313_MODEL_BOUNDS.volume_range,
            Some((16, &J313_MODEL_BOUNDS.volume_tlv)),
            J313_MODEL_BOUNDS.volume_tlv,
            &[0],
            J313_MODEL_BOUNDS.volume_floor,
        );
        assert_eq!(locked_range.len(), 1);
        assert!(locked_range[0].contains("0..=1 != expected 0..=201"));

        // 3. Refuses a card whose volume is not at floor (0) before grant.
        let non_floor = collect_gain_control_diffs(
            "Left Speaker Playback Volume",
            "volume",
            (0, 201),
            J313_MODEL_BOUNDS.volume_range,
            Some((16, &J313_MODEL_BOUNDS.volume_tlv)),
            J313_MODEL_BOUNDS.volume_tlv,
            &[50],
            J313_MODEL_BOUNDS.volume_floor,
        );
        assert_eq!(non_floor.len(), 1);
        assert!(non_floor[0].contains("value 50 != expected 0"));

        // 4. Accumulates ALL simultaneous differences (range + TLV + value) in one pass.
        let multi = collect_gain_control_diffs(
            "Left Speaker Playback Volume",
            "volume",
            (0, 1),
            J313_MODEL_BOUNDS.volume_range,
            Some((16, &[1, 8, 0, 50])),
            J313_MODEL_BOUNDS.volume_tlv,
            &[1],
            J313_MODEL_BOUNDS.volume_floor,
        );
        assert_eq!(multi.len(), 3, "expected all 3 diffs, got {multi:?}");

        // 5. Missing TLV (None when TLV_READ already failed) does not emit a duplicate TLV diff.
        let no_tlv = collect_gain_control_diffs(
            "Left Speaker Playback Volume",
            "volume",
            (0, 1),
            J313_MODEL_BOUNDS.volume_range,
            None,
            J313_MODEL_BOUNDS.volume_tlv,
            &[0],
            J313_MODEL_BOUNDS.volume_floor,
        );
        assert_eq!(no_tlv.len(), 1, "expected only range diff, got {no_tlv:?}");

        // 6. Valid J313 amp gain: range 0..=10, TLV, fixed value 10.
        let ok_amp = collect_gain_control_diffs(
            "Left Amp Gain Volume",
            "amp gain",
            (0, 10),
            J313_MODEL_BOUNDS.amp_gain_range,
            Some((16, &J313_MODEL_BOUNDS.amp_gain_tlv)),
            J313_MODEL_BOUNDS.amp_gain_tlv,
            &[10],
            J313_MODEL_BOUNDS.amp_gain_fixed,
        );
        assert!(ok_amp.is_empty(), "unexpected amp diffs: {ok_amp:?}");
    }
}
