// SPDX-License-Identifier: MIT
//! Real Linux LP64 ALSA control ioctl backend (Stage C1a; included by `src/alsa.rs`).

use std::collections::HashSet;
use std::ffi::{c_int, c_short, c_ulong, c_void};
use std::fs::{File, OpenOptions};
use std::io;
use std::os::fd::AsRawFd;
use std::os::unix::fs::OpenOptionsExt;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use crate::profiles::SpeakerProfile;
use crate::{remaining_lease_hold_ns, run_lease_loop, LeaseError, LeaseEvent, LeaseExit, LeaseOps};

use super::*;

const MAX_CTL_ELEMENTS: u32 = 4096;
const MAX_ENUM_RETRIES: usize = 3;
const MAX_EVENTS_PER_DRAIN: usize = 64;
const MAX_REPROBE_ATTEMPTS: usize = 10;
const CLOCK_MONOTONIC: c_int = 1;
const CLOCK_BOOTTIME: c_int = 7;
const VOL_RECHECK_MASK: u32 =
    SNDRV_CTL_EVENT_MASK_VALUE | SNDRV_CTL_EVENT_MASK_INFO | SNDRV_CTL_EVENT_MASK_TLV;

const SIGINT: c_int = 2;
const SIGTERM: c_int = 15;
const EINTR: i32 = 4;
const EAGAIN: i32 = 11;
const EBUSY: i32 = 16;
const ENODEV: i32 = 19;
const EINVAL: i32 = 22;
const EPIPE: i32 = 32;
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

#[repr(C)]
struct PollFd { fd: c_int, events: c_short, revents: c_short }
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct TimeSpec { tv_sec: i64, tv_nsec: i64 }
#[repr(C)]
struct SigSet { val: [c_ulong; 16] }
#[repr(C)]
struct SigAction { sa_handler: usize, sa_mask: SigSet, sa_flags: c_int, _pad: c_int, sa_restorer: usize }

const _: () = {
    assert!(std::mem::size_of::<TimeSpec>() == 16 && std::mem::offset_of!(TimeSpec, tv_nsec) == 8);
    assert!(std::mem::size_of::<SigAction>() == 152 && std::mem::offset_of!(SigAction, sa_mask) == 8
        && std::mem::offset_of!(SigAction, sa_flags) == 136 && std::mem::offset_of!(SigAction, sa_restorer) == 144);
};

extern "C" {
    fn ioctl(fd: c_int, request: c_ulong, ...) -> c_int;
    fn poll(fds: *mut PollFd, nfds: c_ulong, timeout: c_int) -> c_int;
    fn read(fd: c_int, buf: *mut c_void, count: usize) -> isize;
    fn sigaction(sig: c_int, act: *const SigAction, oldact: *mut SigAction) -> c_int;
    fn clock_gettime(clk_id: c_int, tp: *mut TimeSpec) -> c_int;
}

static STOP_REQUESTED: AtomicBool = AtomicBool::new(false);
extern "C" fn handle_stop_signal(_sig: c_int) { STOP_REQUESTED.store(true, Ordering::SeqCst); }
fn fatal(m: impl Into<String>) -> LeaseError { LeaseError::Fatal(m.into()) }

fn install_signal_handlers() -> Result<(), String> {
    STOP_REQUESTED.store(false, Ordering::SeqCst);
    let act = SigAction {
        sa_handler: handle_stop_signal as *const () as usize,
        sa_mask: SigSet { val: [0; 16] },
        sa_flags: 0,
        _pad: 0,
        sa_restorer: 0,
    };
    // SAFETY: `act` matches glibc LP64 `struct sigaction`; handler only stores an atomic.
    for sig in [SIGINT, SIGTERM] {
        if unsafe { sigaction(sig, &act, std::ptr::null_mut()) } < 0 {
            return Err(format!("sigaction({sig}): {}", io::Error::last_os_error()));
        }
    }
    Ok(())
}

fn clock_ns(clk_id: c_int, label: &str) -> Result<u128, String> {
    let mut ts = TimeSpec::default();
    // SAFETY: `ts` matches Linux LP64 `struct timespec`.
    if unsafe { clock_gettime(clk_id, &mut ts) } < 0 {
        return Err(format!("clock_gettime({label}): {}", io::Error::last_os_error()));
    }
    if ts.tv_sec < 0 || ts.tv_nsec < 0 || ts.tv_nsec >= 1_000_000_000 {
        return Err(format!("invalid {label}"));
    }
    Ok(u128::from(ts.tv_sec as u64) * 1_000_000_000 + u128::from(ts.tv_nsec as u64))
}

/// Linux `CLOCK_BOOTTIME` in milliseconds (counts suspend time; I6 lapse detection).
pub fn boottime_ms() -> Result<u64, String> {
    Ok((clock_ns(CLOCK_BOOTTIME, "CLOCK_BOOTTIME")? / 1_000_000) as u64)
}

/// Linux `CLOCK_MONOTONIC` in full nanoseconds (pauses during suspend; I5/F1 shutdown lock hold).
pub fn monotonic_ns() -> Result<u128, String> { clock_ns(CLOCK_MONOTONIC, "CLOCK_MONOTONIC") }

/// Wait at least `ns` on full-resolution `CLOCK_MONOTONIC` (never returns early on `EINTR`; I5/F1).
pub fn wait_monotonic_ns(ns: u128) {
    let start = monotonic_ns().ok();
    let mut waited = 0u128;
    while waited < ns {
        let rem = ns.saturating_sub(waited).min(20_000_000);
        std::thread::sleep(Duration::from_nanos(rem as u64));
        waited = match (start, monotonic_ns().ok()) {
            (Some(s), Some(now)) => now.saturating_sub(s),
            _ => waited.saturating_add(rem),
        };
    }
}

fn is_transient(e: &io::Error) -> bool {
    matches!(e.raw_os_error(), Some(EAGAIN | EBUSY | EPIPE | ESTRPIPE))
}
fn classify(ctx: &str, e: io::Error) -> LeaseError {
    let m = format!("{ctx}: {e}");
    if is_transient(&e) { LeaseError::Transient(m) } else { LeaseError::Fatal(m) }
}

/// Stop-aware renewal ioctl loop: never retries `EINTR` when `stop_requested()` is true (I5).
pub fn retry_unlock_ioctl<F, S>(mut do_ioctl: F, mut stop_requested: S) -> io::Result<()>
where
    F: FnMut() -> io::Result<()>,
    S: FnMut() -> bool,
{
    if stop_requested() { return Err(io::Error::from_raw_os_error(EINTR)); }
    loop {
        match do_ioctl() {
            Ok(()) => return Ok(()),
            Err(e) if e.raw_os_error() == Some(EINTR) => if stop_requested() { return Err(e); },
            Err(e) => return Err(e),
        }
    }
}

fn ioctl_once<T>(fd: c_int, req: u32, arg: *mut T) -> io::Result<()> {
    // SAFETY: `fd` is an open ALSA control descriptor and `arg` matches `req`.
    if unsafe { ioctl(fd, c_ulong::from(req), arg as *mut c_void) } < 0 {
        Err(io::Error::last_os_error())
    } else {
        Ok(())
    }
}

fn ioctl_retry<T>(fd: c_int, req: u32, arg: *mut T) -> io::Result<()> {
    loop {
        match ioctl_once(fd, req, arg) {
            Err(e) if e.raw_os_error() == Some(EINTR) => continue,
            other => return other,
        }
    }
}

fn find_unique(elems: &[SndCtlElemId], name: &str, card: u32, role: &str) -> Result<SndCtlElemId, String> {
    let mut it = elems.iter().copied().filter(|id| id.name_str() == name);
    let first = it.next().ok_or_else(|| format!("missing {role} '{name}' on card {card}"))?;
    if it.next().is_some() { return Err(format!("ambiguous {role} '{name}' on card {card}")); }
    Ok(first)
}

/// I2: Refresh range/TLV, write safe raw, and refresh+retry once on `EINVAL`.
pub fn write_safe_ctl_with<Q, W>(
    ctl: &mut VolumeControl, safe_cdb: i32, max_cdb: i32,
    mut query_vol: Q, mut write_elem: W,
) -> Result<i64, LeaseError>
where
    Q: FnMut(SndCtlElemId) -> Result<VolumeControl, LeaseError>,
    W: FnMut(&mut SndCtlElemValue) -> io::Result<()>,
{
    for attempt in 0..2 {
        *ctl = query_vol(ctl.id)?;
        let raw = resolve_gain_write_raw_cdb(safe_cdb, safe_cdb, max_cdb, ctl.min, ctl.max, ctl.raw_step, ctl.tlv).map_err(fatal)?;
        let mut p = build_ctl_elem_value(ctl, raw);
        match write_elem(&mut p) {
            Ok(()) => return Ok(raw),
            Err(e) if attempt == 0 && e.raw_os_error() == Some(EINVAL) => continue,
            Err(e) => return Err(classify("ELEM_WRITE", e)),
        }
    }
    unreachable!()
}

/// Minimal ALSA control & monotonic-clock backend seam for `AlsaControlGuard`.
pub trait CtlBackend {
    fn raw_fd(&self) -> c_int;
    fn card_info(&self, ci: &mut SndCtlCardInfo) -> io::Result<()>;
    fn elem_list(&self, list: &mut SndCtlElemList) -> io::Result<()>;
    fn elem_info(&self, info: &mut SndCtlElemInfo) -> io::Result<()>;
    fn tlv_read(&self, buf: &mut SndCtlTlvBuf) -> io::Result<()>;
    fn elem_read(&self, val: &mut SndCtlElemValue) -> io::Result<()>;
    fn elem_write(&self, val: &mut SndCtlElemValue) -> io::Result<()>;
    fn elem_write_once(&self, val: &mut SndCtlElemValue) -> io::Result<()>;
    fn elem_lock(&self, id: &mut SndCtlElemId) -> io::Result<()>;
    fn elem_unlock(&self, id: &mut SndCtlElemId) -> io::Result<()>;
    fn subscribe_events(&self, sub: &mut c_int) -> io::Result<()>;
    fn monotonic_ns(&self) -> Result<u128, String>;
    fn wait_monotonic_ns(&self, ns: u128);
}

pub struct OsCtlFd(File);
impl CtlBackend for OsCtlFd {
    fn raw_fd(&self) -> c_int { self.0.as_raw_fd() }
    fn card_info(&self, ci: &mut SndCtlCardInfo) -> io::Result<()> { ioctl_retry(self.raw_fd(), SNDRV_CTL_IOCTL_CARD_INFO, ci) }
    fn elem_list(&self, list: &mut SndCtlElemList) -> io::Result<()> { ioctl_retry(self.raw_fd(), SNDRV_CTL_IOCTL_ELEM_LIST, list) }
    fn elem_info(&self, info: &mut SndCtlElemInfo) -> io::Result<()> { ioctl_retry(self.raw_fd(), SNDRV_CTL_IOCTL_ELEM_INFO, info) }
    fn tlv_read(&self, buf: &mut SndCtlTlvBuf) -> io::Result<()> { ioctl_retry(self.raw_fd(), SNDRV_CTL_IOCTL_TLV_READ, buf) }
    fn elem_read(&self, val: &mut SndCtlElemValue) -> io::Result<()> { ioctl_retry(self.raw_fd(), SNDRV_CTL_IOCTL_ELEM_READ, val) }
    fn elem_write(&self, val: &mut SndCtlElemValue) -> io::Result<()> { ioctl_retry(self.raw_fd(), SNDRV_CTL_IOCTL_ELEM_WRITE, val) }
    fn elem_write_once(&self, val: &mut SndCtlElemValue) -> io::Result<()> { ioctl_once(self.raw_fd(), SNDRV_CTL_IOCTL_ELEM_WRITE, val) }
    fn elem_lock(&self, id: &mut SndCtlElemId) -> io::Result<()> { ioctl_retry(self.raw_fd(), SNDRV_CTL_IOCTL_ELEM_LOCK, id) }
    fn elem_unlock(&self, id: &mut SndCtlElemId) -> io::Result<()> { ioctl_retry(self.raw_fd(), SNDRV_CTL_IOCTL_ELEM_UNLOCK, id) }
    fn subscribe_events(&self, sub: &mut c_int) -> io::Result<()> { ioctl_retry(self.raw_fd(), SNDRV_CTL_IOCTL_SUBSCRIBE_EVENTS, sub) }
    fn monotonic_ns(&self) -> Result<u128, String> { monotonic_ns() }
    fn wait_monotonic_ns(&self, ns: u128) { wait_monotonic_ns(ns) }
}

#[derive(Clone, Copy)]
struct ActivityCtl { id: SndCtlElemId, elem_type: i32 }

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DrainOutcome { Wakeup, InfoChanged, CardRemoved(String) }

/// Drain up to `MAX_EVENTS_PER_DRAIN` ALSA control events from a non-blocking fd (F2).
pub fn drain_ctl_events<S: Fn() -> bool>(
    fd: c_int, vol_numids: &[u32], unlock_numid: u32, activity_numid: Option<u32>, stop_requested: S,
) -> Result<DrainOutcome, LeaseError> {
    let mut ev = SndCtlEvent { event_type: 0, elem: SndCtlEventElem { mask: 0, id: SndCtlElemId::default() } };
    let mut saw_info = false;
    for _ in 0..MAX_EVENTS_PER_DRAIN {
        if stop_requested() { return Ok(DrainOutcome::Wakeup); }
        // SAFETY: `fd` is `O_NONBLOCK` and `ev` holds one `SndCtlEvent`.
        let rc = unsafe { read(fd, (&mut ev as *mut SndCtlEvent) as *mut c_void, std::mem::size_of::<SndCtlEvent>()) };
        if rc > 0 {
            if rc as usize != std::mem::size_of::<SndCtlEvent>() {
                return Err(fatal(format!("short ALSA event read: {rc} bytes")));
            }
            if ev.event_type != 0 { continue; }
            let numid = ev.elem.id.numid;
            let is_vol = vol_numids.contains(&numid);
            let ours = is_vol || numid == unlock_numid || activity_numid == Some(numid);
            if ev.elem.mask == SNDRV_CTL_EVENT_MASK_REMOVE && ours {
                return Ok(DrainOutcome::CardRemoved(format!("control '{}' removed", ev.elem.id.name_str())));
            }
            if is_vol && (ev.elem.mask & VOL_RECHECK_MASK) != 0 { saw_info = true; }
            continue;
        }
        if rc == 0 { return Ok(DrainOutcome::CardRemoved("control stream EOF".into())); }
        let e = io::Error::last_os_error();
        match e.raw_os_error() {
            Some(EAGAIN) => break,
            Some(EINTR) if stop_requested() => break,
            Some(EINTR) => continue,
            Some(ENODEV) => return Ok(DrainOutcome::CardRemoved(format!("removed: {e}"))),
            _ => return Err(classify("event read", e)),
        }
    }
    Ok(if saw_info { DrainOutcome::InfoChanged } else { DrainOutcome::Wakeup })
}

pub struct AlsaControlGuard<B: CtlBackend = OsCtlFd> {
    backend: B,
    unlock_name: String,
    unlock_id: SndCtlElemId,
    unlock_type: i32,
    unlock_magic: i64,
    activity_ctl: Option<ActivityCtl>,
    volume_controls: Vec<VolumeControl>,
    volume_numids: Vec<u32>,
    locked_ids: Vec<SndCtlElemId>,
    safe_cdb: i32,
    max_cdb: i32,
    step_cdb: i32,
    lease_timeout_ms: u64,
    lease_active: bool,
    last_grant_mono_ns: Option<u128>,
    shutdown_done: bool,
    shutdown_result: Result<(), String>,
}

impl AlsaControlGuard<OsCtlFd> {
    fn open(card: u32, profile: &SpeakerProfile) -> Result<Self, String> {
        let dev = format!("/dev/snd/controlC{card}");
        let file = OpenOptions::new().read(true).write(true)
            .custom_flags(O_NOFOLLOW_LINUX | O_NONBLOCK_LINUX | O_CLOEXEC_LINUX)
            .open(&dev).map_err(|e| format!("open {dev}: {e}"))?;
        Self::open_with(OsCtlFd(file), card, &dev, profile)
    }
}

impl<B: CtlBackend> AlsaControlGuard<B> {
    pub fn open_with(backend: B, card: u32, dev: &str, profile: &SpeakerProfile) -> Result<Self, String> {
        // I8: Verify opened card identity via CARD_INFO.
        let mut ci = SndCtlCardInfo::default();
        backend.card_info(&mut ci).map_err(|e| format!("CARD_INFO: {e}"))?;
        if ci.card != card as i32 || ci.id_str() != profile.card_id_match {
            return Err(format!("{dev} card={} id='{}' mismatch", ci.card, ci.id_str()));
        }

        let elems = Self::enum_elems(&backend)?;
        let kg = &profile.kernel_guard;
        let mut used = HashSet::new();
        let unlock_id = find_unique(&elems, &kg.unlock_control, card, "unlock")?;
        used.insert(unlock_id.numid);
        let uinfo = Self::query_scalar(&backend, unlock_id, &kg.unlock_control)?;
        let (u_min, u_max, _) = uinfo.integer_range().ok_or("unlock control non-integer")?;
        if !(u_min <= 0 && 0 <= u_max) {
            return Err(format!(
                "unlock control '{}' range {u_min}..={u_max} does not accept revoking write 0",
                kg.unlock_control
            ));
        }
        let unlock_magic = unlock_magic_for_range(kg.unlock_magic, u_min, u_max)?;

        let activity_ctl = match kg.activity_control.as_deref() {
            Some(name) => {
                let id = find_unique(&elems, name, card, "activity")?;
                if !used.insert(id.numid) { return Err(format!("activity '{name}' shares numid")); }
                let info = Self::query_scalar(&backend, id, name)?;
                Some(ActivityCtl { id, elem_type: info.elem_type })
            }
            None => None,
        };

        let mut driver_ids = Vec::with_capacity(profile.drivers.len());
        for drv in &profile.drivers {
            let id = find_unique(&elems, &drv.mixer_volume_control, card, &drv.name)?;
            if !used.insert(id.numid) { return Err(format!("volume '{}' shares numid", drv.mixer_volume_control)); }
            driver_ids.push(id);
        }

        // F2/I3: Seed all identified volume controls BEFORE locking/querying so any startup
        // error still clamps every identified control; conservatively assume a live lease
        // until `revoke_unlock()` confirms `Ok(true)`.
        let volume_numids: Vec<u32> = driver_ids.iter().map(|id| id.numid).collect();
        let volume_controls: Vec<VolumeControl> = driver_ids.iter().copied().map(VolumeControl::placeholder).collect();
        let mut g = Self {
            backend, unlock_name: kg.unlock_control.clone(), unlock_id, unlock_type: uinfo.elem_type,
            unlock_magic, activity_ctl,
            volume_controls, volume_numids, locked_ids: Vec::new(),
            safe_cdb: profile.safe_gain_cdb, max_cdb: profile.max_gain_cdb,
            step_cdb: profile.amp_step_cdb, lease_timeout_ms: kg.lease_timeout_ms,
            lease_active: true, last_grant_mono_ns: None, shutdown_done: false, shutdown_result: Ok(()),
        };
        g.lock_id(unlock_id)?;
        for &id in &driver_ids { g.lock_id(id)?; }
        // I3/F2: Query, clamp, and readback-verify EVERY identified control (even if one fails).
        g.clamp_all_safe(true).map_err(LeaseError::into_message)?;
        g.revoke_unlock().map_err(LeaseError::into_message)?;
        let mut sub: c_int = 1;
        g.backend.subscribe_events(&mut sub).map_err(|e| format!("SUBSCRIBE: {e}"))?;
        Ok(g)
    }

    pub fn lease_active(&self) -> bool { self.lease_active }
    pub fn last_grant_mono_ns(&self) -> Option<u128> { self.last_grant_mono_ns }
    pub fn locked_count(&self) -> usize { self.locked_ids.len() }

    fn enum_elems(backend: &B) -> Result<Vec<SndCtlElemId>, String> {
        for _ in 0..MAX_ENUM_RETRIES {
            let mut list = SndCtlElemList::default();
            backend.elem_list(&mut list).map_err(|e| format!("ELEM_LIST: {e}"))?;
            let exp = list.count;
            if exp == 0 || exp > MAX_CTL_ELEMENTS { return Err(format!("bad control count {exp}")); }
            let mut elems = vec![SndCtlElemId::default(); exp as usize];
            list.space = exp; list.pids = elems.as_mut_ptr();
            backend.elem_list(&mut list).map_err(|e| format!("ELEM_LIST fetch: {e}"))?;
            if list.count == exp && list.used == exp { return Ok(elems); }
        }
        Err("ALSA control list changed during enumeration".into())
    }

    fn fd(&self) -> c_int { self.backend.raw_fd() }

    fn query_info(backend: &B, id: SndCtlElemId) -> Result<SndCtlElemInfo, LeaseError> {
        let mut info = SndCtlElemInfo { id, ..SndCtlElemInfo::default() };
        backend.elem_info(&mut info).map_err(|e| classify("ELEM_INFO", e))?;
        if info.id != id { return Err(fatal(format!("control identity changed for '{}'", id.name_str()))); }
        Ok(info)
    }

    fn query_scalar(backend: &B, id: SndCtlElemId, name: &str) -> Result<SndCtlElemInfo, String> {
        let info = Self::query_info(backend, id).map_err(LeaseError::into_message)?;
        if validate_ctl_slot_count(info.elem_type, info.count, name)? != 1 {
            return Err(format!("control '{name}' must be scalar"));
        }
        Ok(info)
    }

    fn query_tlv(backend: &B, info: &SndCtlElemInfo) -> Result<TlvDbScale, LeaseError> {
        if (info.access & SNDRV_CTL_ELEM_ACCESS_TLV_READ) == 0 {
            return Err(fatal(format!("'{}' lacks TLV_READ", info.id.name_str())));
        }
        let mut buf = SndCtlTlvBuf::for_numid(info.id.numid);
        backend.tlv_read(&mut buf).map_err(|e| classify("TLV_READ", e))?;
        let n = buf.length as usize;
        if n < 8 || n % 4 != 0 || n > buf.tlv.len() * 4 {
            return Err(fatal(format!("'{}' invalid TLV len {n}", info.id.name_str())));
        }
        parse_tlv_db_scale(&buf.tlv[..n / 4]).map_err(fatal)
    }

    fn query_vol(backend: &B, id: SndCtlElemId, step_cdb: i32, safe_cdb: i32, max_cdb: i32, zero_top: bool) -> Result<VolumeControl, LeaseError> {
        let info = Self::query_info(backend, id)?;
        let (min, max, step) = info.integer_range().ok_or_else(|| fatal(format!("'{}' non-integer", id.name_str())))?;
        let count = validate_ctl_slot_count(info.elem_type, info.count, id.name_str()).map_err(fatal)?;
        let tlv = Self::query_tlv(backend, &info)?;
        let raw_step = validate_volume_mapping(min, max, step, tlv, step_cdb, safe_cdb, max_cdb, zero_top).map_err(fatal)?;
        Ok(VolumeControl { id, elem_type: info.elem_type, count, min, max, raw_step, tlv })
    }

    fn lock_id(&mut self, mut id: SndCtlElemId) -> Result<(), String> {
        self.backend.elem_lock(&mut id).map_err(|e| format!("ELEM_LOCK '{}': {e}", id.name_str()))?;
        self.locked_ids.push(id);
        Ok(())
    }

    pub fn refresh_ranges(&mut self, zero_top: bool) -> Result<(), LeaseError> {
        for ctl in &mut self.volume_controls {
            *ctl = Self::query_vol(&self.backend, ctl.id, self.step_cdb, self.safe_cdb, self.max_cdb, zero_top)?;
        }
        Ok(())
    }

    fn write_safe_one(backend: &B, ctl: &mut VolumeControl, step_cdb: i32, safe_cdb: i32, max_cdb: i32) -> Result<i64, LeaseError> {
        write_safe_ctl_with(
            ctl, safe_cdb, max_cdb,
            |id| Self::query_vol(backend, id, step_cdb, safe_cdb, max_cdb, false),
            |p| backend.elem_write(p),
        )
    }

    pub fn clamp_all_safe(&mut self, verify: bool) -> Result<(), LeaseError> {
        let (step_cdb, safe_cdb, max_cdb) = (self.step_cdb, self.safe_cdb, self.max_cdb);
        let backend = &self.backend;
        clamp_controls_to_safe_err(
            &mut self.volume_controls, safe_cdb, max_cdb, verify,
            |ctl, s, m| Self::write_safe_one(backend, ctl, step_cdb, s, m),
            |ctl| {
                let mut v = SndCtlElemValue { id: ctl.id, ..SndCtlElemValue::default() };
                backend.elem_read(&mut v).map_err(|e| classify("ELEM_READ", e))?;
                Ok(v)
            },
        )
    }

    pub fn write_ceiling(&mut self) -> Result<(), LeaseError> {
        let backend = &self.backend;
        raise_controls_to_ceiling_err(
            &self.volume_controls, self.safe_cdb, self.max_cdb,
            |ctl, val| {
                let mut p = *val;
                backend.elem_write(&mut p)
                    .map_err(|e| classify(&format!("ELEM_WRITE '{}'", ctl.id.name_str()), e))
            },
            |ctl| {
                let mut v = SndCtlElemValue { id: ctl.id, ..SndCtlElemValue::default() };
                backend.elem_read(&mut v)
                    .map_err(|e| classify(&format!("ELEM_READ '{}'", ctl.id.name_str()), e))?;
                Ok(v)
            },
        )
    }

    pub fn ping_unlock(&mut self) -> Result<(), LeaseError> {
        let mut val = SndCtlElemValue { id: self.unlock_id, ..SndCtlElemValue::default() };
        val.set_int_slot(self.unlock_type, 0, self.unlock_magic);
        match retry_unlock_ioctl(|| self.backend.elem_write_once(&mut val), || STOP_REQUESTED.load(Ordering::SeqCst)) {
            Ok(()) => { self.lease_active = true; self.last_grant_mono_ns = self.backend.monotonic_ns().ok(); Ok(()) }
            Err(e) if e.raw_os_error() == Some(EINTR) => Err(fatal("stop requested during unlock renewal")),
            Err(e) => Err(classify(&format!("ping '{}'", self.unlock_name), e)),
        }
    }

    pub fn revoke_unlock(&mut self) -> Result<bool, LeaseError> {
        let mut rev = SndCtlElemValue { id: self.unlock_id, ..SndCtlElemValue::default() };
        rev.set_int_slot(self.unlock_type, 0, 0);
        self.backend.elem_write(&mut rev)
            .map_err(|e| classify(&format!("revoke '{}'", self.unlock_name), e))?;
        self.lease_active = false;
        self.last_grant_mono_ns = None;
        Ok(true)
    }

    fn read_activity(&self) -> Result<Option<bool>, LeaseError> {
        let Some(act) = self.activity_ctl else { return Ok(None); };
        let mut val = SndCtlElemValue { id: act.id, ..SndCtlElemValue::default() };
        self.backend.elem_read(&mut val).map_err(|e| classify("ELEM_READ", e))?;
        if val.id.numid != act.id.numid { return Err(fatal("activity numid mismatch")); }
        Ok(Some(decode_activity_rate(act.elem_type, val.get_int_slot(act.elem_type, 0)).map_err(fatal)? > 0))
    }

    pub fn drain_events(&self) -> Result<DrainOutcome, LeaseError> {
        drain_ctl_events(
            self.fd(), &self.volume_numids, self.unlock_id.numid,
            self.activity_ctl.map(|a| a.id.numid),
            || STOP_REQUESTED.load(Ordering::SeqCst),
        )
    }

    /// I5/F1: Idempotent shutdown: clamp+revoke FIRST, hold ELEM_LOCK on full-resolution
    /// `CLOCK_MONOTONIC` (+ kernel-timer margin) if lease unrevoked, release locks, then
    /// log and return Err on failure during active lease.
    pub fn safe_shutdown(&mut self) -> Result<(), String> {
        if self.shutdown_done { return self.shutdown_result.clone(); }
        self.shutdown_done = true;
        let was_active = self.lease_active;
        let clamp_res = self.clamp_all_safe(false).map_err(LeaseError::into_message);
        let (rev_ok, rev_err) = match self.revoke_unlock() {
            Ok(r) => (r, None),
            Err(e) => (false, Some(e.into_message())),
        };
        if was_active && !rev_ok {
            let hold_ns = self.backend.monotonic_ns()
                .map(|now| remaining_lease_hold_ns(true, false, self.last_grant_mono_ns, now, self.lease_timeout_ms))
                .unwrap_or_else(|_| remaining_lease_hold_ns(true, false, None, 0, self.lease_timeout_ms));
            if hold_ns > 0 { self.backend.wait_monotonic_ns(hold_ns); }
            self.lease_active = false;
            self.last_grant_mono_ns = None;
        }
        for mut id in self.locked_ids.drain(..).rev() {
            let _ = self.backend.elem_unlock(&mut id);
        }
        let mut errs = Vec::new();
        if let Err(c) = clamp_res { eprintln!("rouge-audio-dsp: shutdown clamp failed: {c}"); errs.push(c); }
        if let Some(r) = rev_err {
            eprintln!("rouge-audio-dsp: shutdown revoke failed: {r}");
            if was_active { errs.push(format!("revoke failed during active lease: {r}")); }
        }
        self.shutdown_result = if errs.is_empty() { Ok(()) } else { Err(errs.join("; ")) };
        self.shutdown_result.clone()
    }
}

impl<B: CtlBackend> Drop for AlsaControlGuard<B> {
    fn drop(&mut self) { let _ = self.safe_shutdown(); }
}

fn wait_boottime(ms: u64, interruptible: bool) -> bool {
    let start = boottime_ms().ok();
    let mut waited = 0u64;
    while waited < ms {
        if interruptible && STOP_REQUESTED.load(Ordering::SeqCst) { return true; }
        let rem = ms.saturating_sub(waited).min(20);
        std::thread::sleep(Duration::from_millis(rem));
        waited = match (start, boottime_ms().ok()) {
            (Some(s), Some(now)) => now.saturating_sub(s),
            _ => waited.saturating_add(rem),
        };
    }
    interruptible && STOP_REQUESTED.load(Ordering::SeqCst)
}

struct Adapter<'a> { ctl: &'a mut AlsaControlGuard<OsCtlFd> }
impl<'a> LeaseOps for Adapter<'a> {
    fn stop_requested(&self) -> bool { STOP_REQUESTED.load(Ordering::SeqCst) }
    fn has_activity_control(&self) -> bool { self.ctl.activity_ctl.is_some() }
    fn now_boottime_ms(&self) -> Result<u64, LeaseError> { boottime_ms().map_err(fatal) }
    fn read_activity_active(&mut self) -> Result<Option<bool>, LeaseError> { self.ctl.read_activity() }
    fn refresh_ranges(&mut self, z: bool) -> Result<(), LeaseError> { self.ctl.refresh_ranges(z) }
    fn clamp_all_safe(&mut self, v: bool) -> Result<(), LeaseError> { self.ctl.clamp_all_safe(v) }
    fn write_ceiling_gain(&mut self) -> Result<(), LeaseError> { self.ctl.write_ceiling() }
    fn ping_unlock(&mut self) -> Result<(), LeaseError> { self.ctl.ping_unlock() }
    fn revoke_unlock(&mut self) -> Result<bool, LeaseError> { self.ctl.revoke_unlock() }
    fn sleep_backoff(&mut self, ms: u64) -> bool { wait_boottime(ms, true) }

    fn poll_control(&mut self, timeout_ms: u64) -> Result<LeaseEvent, LeaseError> {
        let mut pfd = PollFd { fd: self.ctl.fd(), events: POLLIN, revents: 0 };
        // SAFETY: `pfd` is a valid single `PollFd`.
        let rc = unsafe { poll(&mut pfd, 1, timeout_ms.min(i32::MAX as u64) as c_int) };
        if STOP_REQUESTED.load(Ordering::SeqCst) { return Ok(LeaseEvent::StopRequested); }
        if rc < 0 {
            let e = io::Error::last_os_error();
            return match e.raw_os_error() {
                Some(EINTR) => Ok(LeaseEvent::Timeout),
                _ if is_transient(&e) => Ok(LeaseEvent::TransientFault(format!("poll: {e}"))),
                _ => Err(fatal(format!("ALSA poll: {e}"))),
            };
        }
        if rc == 0 { return Ok(LeaseEvent::Timeout); }
        if (pfd.revents & (POLLHUP | POLLNVAL)) != 0 {
            return Ok(LeaseEvent::CardLost(format!("hangup 0x{:x}", pfd.revents)));
        }
        if (pfd.revents & POLLERR) != 0 {
            return Ok(LeaseEvent::TransientFault(format!("POLLERR 0x{:x}", pfd.revents)));
        }
        if (pfd.revents & POLLIN) != 0 {
            return Ok(match self.ctl.drain_events()? {
                DrainOutcome::Wakeup => LeaseEvent::ControlWakeup,
                DrainOutcome::InfoChanged => LeaseEvent::ControlInfoChanged,
                DrainOutcome::CardRemoved(m) => LeaseEvent::CardLost(m),
            });
        }
        Ok(LeaseEvent::Timeout)
    }
}

/// F3: Outer service lifecycle with checked shutdown and fd close BEFORE hot-reprobe.
pub fn run_service_with_reprobe<B, L, R, W, S>(
    mut card: u32,
    initial: AlsaControlGuard<B>,
    mut run_loop: L,
    mut reprobe_once: R,
    mut wait_step: W,
    stop_requested: S,
) -> Result<(), String>
where
    B: CtlBackend,
    L: FnMut(&mut AlsaControlGuard<B>) -> Result<LeaseExit, String>,
    R: FnMut() -> Result<(u32, AlsaControlGuard<B>), String>,
    W: FnMut(u64) -> bool,
    S: Fn() -> bool,
{
    let mut ctl = Some(initial);
    loop {
        let res = run_loop(ctl.as_mut().unwrap());
        match res {
            Ok(LeaseExit::Stop) => return ctl.take().unwrap().safe_shutdown(),
            Ok(LeaseExit::CardLost(reason)) => {
                let mut old = ctl.take().unwrap();
                let shutdown_res = old.safe_shutdown();
                drop(old);
                if let Err(s) = shutdown_res {
                    return Err(format!("card {card} lost ({reason}); shutdown failed: {s}"));
                }
                if stop_requested() { return Ok(()); }
                eprintln!("rouge-audio-dsp: card {card} lost ({reason}); re-probing");
                let (mut backoff, mut last_err, mut reopened) = (250u64, reason, None);
                for _ in 0..MAX_REPROBE_ATTEMPTS {
                    if wait_step(backoff) { return Ok(()); }
                    backoff = backoff.saturating_mul(2).min(2000);
                    match reprobe_once() {
                        Ok(pair) => { reopened = Some(pair); break; }
                        Err(e) => last_err = e,
                    }
                }
                match reopened {
                    Some((idx, guard)) => { card = idx; ctl = Some(guard); }
                    None => return Err(format!("card hot-reprobe failed: {last_err}")),
                }
            }
            Err(err) => return match ctl.take().unwrap().safe_shutdown() {
                Ok(()) => Err(err),
                Err(s) => Err(format!("{err}; {s}")),
            },
        }
    }
}

pub fn run_alsa_volume_lock_service(profile: &SpeakerProfile) -> Result<(), String> {
    profile.validate()?;
    install_signal_handlers()?;
    let card = find_alsa_card_in(Path::new("/sys/class/sound"), &profile.card_id_match)?;
    let ctl = AlsaControlGuard::open(card, profile)?;
    eprintln!(
        "rouge-audio-dsp: active profile={} guard={} card={} safe_cdb={} max_cdb={}",
        profile.id, profile.kernel_guard.kind_str(), card, profile.safe_gain_cdb, profile.max_gain_cdb
    );
    run_service_with_reprobe(
        card,
        ctl,
        |g| run_lease_loop(profile, &mut Adapter { ctl: g }),
        || {
            find_alsa_card_in(Path::new("/sys/class/sound"), &profile.card_id_match)
                .and_then(|idx| AlsaControlGuard::open(idx, profile).map(|g| (idx, g)))
        },
        |ms| wait_boottime(ms, true),
        || STOP_REQUESTED.load(Ordering::SeqCst),
    )
}
