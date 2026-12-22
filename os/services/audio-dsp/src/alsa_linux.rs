// SPDX-License-Identifier: MIT
//! Real Linux LP64 ALSA control ioctl backend (Stage C1a; included by `src/alsa.rs`).

use std::cell::Cell;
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
use crate::{remaining_lease_hold_ms, run_lease_loop, LeaseError, LeaseEvent, LeaseExit, LeaseOps};

use super::*;

const MAX_CTL_ELEMENTS: u32 = 4096;
const MAX_ENUM_RETRIES: usize = 3;
const MAX_EVENTS_PER_DRAIN: usize = 64;
const MAX_REPROBE_ATTEMPTS: usize = 10;
const CLOCK_BOOTTIME: c_int = 7;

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

/// Linux `CLOCK_BOOTTIME` in milliseconds (counts suspend time; I6).
pub fn boottime_ms() -> Result<u64, String> {
    let mut ts = TimeSpec::default();
    // SAFETY: `ts` matches Linux LP64 `struct timespec`.
    if unsafe { clock_gettime(CLOCK_BOOTTIME, &mut ts) } < 0 {
        return Err(format!("clock_gettime: {}", io::Error::last_os_error()));
    }
    if ts.tv_sec < 0 || ts.tv_nsec < 0 || ts.tv_nsec >= 1_000_000_000 {
        return Err("invalid CLOCK_BOOTTIME".into());
    }
    Ok((ts.tv_sec as u64).saturating_mul(1000).saturating_add((ts.tv_nsec as u64) / 1_000_000))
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

#[derive(Clone, Copy)]
struct ActivityCtl { id: SndCtlElemId, elem_type: i32 }
enum DrainOutcome { Wakeup, InfoChanged, CardRemoved(String) }

struct AlsaControlGuard {
    file: File,
    unlock_name: String,
    unlock_id: SndCtlElemId,
    unlock_type: i32,
    unlock_magic: i64,
    unlock_accepts_zero: bool,
    activity_ctl: Option<ActivityCtl>,
    volume_controls: Vec<VolumeControl>,
    locked_ids: Vec<SndCtlElemId>,
    safe_cdb: i32,
    max_cdb: i32,
    step_cdb: i32,
    lease_timeout_ms: u64,
    lease_active: bool,
    last_grant_ms: Option<u64>,
    shutdown_done: bool,
    shutdown_result: Result<(), String>,
}

impl AlsaControlGuard {
    fn open(card: u32, profile: &SpeakerProfile) -> Result<Self, String> {
        let dev = format!("/dev/snd/controlC{card}");
        let file = OpenOptions::new().read(true).write(true)
            .custom_flags(O_NOFOLLOW_LINUX | O_NONBLOCK_LINUX | O_CLOEXEC_LINUX)
            .open(&dev).map_err(|e| format!("open {dev}: {e}"))?;
        let fd = file.as_raw_fd();

        // I8: Verify opened card identity via CARD_INFO.
        let mut ci = SndCtlCardInfo::default();
        ioctl_retry(fd, SNDRV_CTL_IOCTL_CARD_INFO, &mut ci).map_err(|e| format!("CARD_INFO: {e}"))?;
        if ci.card != card as i32 || ci.id_str() != profile.card_id_match {
            return Err(format!("{dev} card={} id='{}' mismatch", ci.card, ci.id_str()));
        }

        let elems = Self::enum_elems(fd)?;
        let kg = &profile.kernel_guard;
        let mut used = HashSet::new();
        let unlock_id = find_unique(&elems, &kg.unlock_control, card, "unlock")?;
        used.insert(unlock_id.numid);
        let uinfo = Self::query_scalar(fd, unlock_id, &kg.unlock_control)?;
        let (u_min, u_max, _) = uinfo.integer_range().ok_or("unlock control non-integer")?;
        let unlock_magic = unlock_magic_for_range(kg.unlock_magic, u_min, u_max)?;

        let activity_ctl = match kg.activity_control.as_deref() {
            Some(name) => {
                let id = find_unique(&elems, name, card, "activity")?;
                if !used.insert(id.numid) { return Err(format!("activity '{name}' shares numid")); }
                let info = Self::query_scalar(fd, id, name)?;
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

        let mut g = Self {
            file, unlock_name: kg.unlock_control.clone(), unlock_id, unlock_type: uinfo.elem_type,
            unlock_magic, unlock_accepts_zero: u_min <= 0 && 0 <= u_max, activity_ctl,
            volume_controls: Vec::with_capacity(driver_ids.len()), locked_ids: Vec::new(),
            safe_cdb: profile.safe_gain_cdb, max_cdb: profile.max_gain_cdb,
            step_cdb: profile.amp_step_cdb, lease_timeout_ms: kg.lease_timeout_ms,
            lease_active: false, last_grant_ms: None, shutdown_done: false, shutdown_result: Ok(()),
        };
        g.lock_id(unlock_id)?;
        for &id in &driver_ids { g.lock_id(id)?; }
        for id in driver_ids {
            let ctl = Self::query_vol(g.fd(), id, g.step_cdb, g.safe_cdb, g.max_cdb, false)
                .map_err(LeaseError::into_message)?;
            g.volume_controls.push(ctl);
        }
        // I3: Immediately clamp with readback verify and revoke unlock_control = 0.
        g.clamp_all_safe(true).map_err(LeaseError::into_message)?;
        g.revoke_unlock().map_err(LeaseError::into_message)?;
        let mut sub: c_int = 1;
        ioctl_retry(g.fd(), SNDRV_CTL_IOCTL_SUBSCRIBE_EVENTS, &mut sub).map_err(|e| format!("SUBSCRIBE: {e}"))?;
        Ok(g)
    }

    fn enum_elems(fd: c_int) -> Result<Vec<SndCtlElemId>, String> {
        for _ in 0..MAX_ENUM_RETRIES {
            let mut list = SndCtlElemList::default();
            ioctl_retry(fd, SNDRV_CTL_IOCTL_ELEM_LIST, &mut list).map_err(|e| format!("ELEM_LIST: {e}"))?;
            let exp = list.count;
            if exp == 0 || exp > MAX_CTL_ELEMENTS { return Err(format!("bad control count {exp}")); }
            let mut elems = vec![SndCtlElemId::default(); exp as usize];
            list.space = exp; list.pids = elems.as_mut_ptr();
            ioctl_retry(fd, SNDRV_CTL_IOCTL_ELEM_LIST, &mut list).map_err(|e| format!("ELEM_LIST fetch: {e}"))?;
            if list.count == exp && list.used == exp { return Ok(elems); }
        }
        Err("ALSA control list changed during enumeration".into())
    }

    fn fd(&self) -> c_int { self.file.as_raw_fd() }

    fn query_info(fd: c_int, id: SndCtlElemId) -> Result<SndCtlElemInfo, LeaseError> {
        let mut info = SndCtlElemInfo { id, ..SndCtlElemInfo::default() };
        ioctl_retry(fd, SNDRV_CTL_IOCTL_ELEM_INFO, &mut info).map_err(|e| classify("ELEM_INFO", e))?;
        if info.id != id { return Err(fatal(format!("control identity changed for '{}'", id.name_str()))); }
        Ok(info)
    }

    fn query_scalar(fd: c_int, id: SndCtlElemId, name: &str) -> Result<SndCtlElemInfo, String> {
        let info = Self::query_info(fd, id).map_err(LeaseError::into_message)?;
        if validate_ctl_slot_count(info.elem_type, info.count, name)? != 1 {
            return Err(format!("control '{name}' must be scalar"));
        }
        Ok(info)
    }

    fn query_tlv(fd: c_int, info: &SndCtlElemInfo) -> Result<TlvDbScale, LeaseError> {
        if (info.access & SNDRV_CTL_ELEM_ACCESS_TLV_READ) == 0 {
            return Err(fatal(format!("'{}' lacks TLV_READ", info.id.name_str())));
        }
        let mut buf = SndCtlTlvBuf::for_numid(info.id.numid);
        ioctl_retry(fd, SNDRV_CTL_IOCTL_TLV_READ, &mut buf).map_err(|e| classify("TLV_READ", e))?;
        let n = buf.length as usize;
        if n < 8 || n % 4 != 0 || n > buf.tlv.len() * 4 {
            return Err(fatal(format!("'{}' invalid TLV len {n}", info.id.name_str())));
        }
        parse_tlv_db_scale(&buf.tlv[..n / 4]).map_err(fatal)
    }

    fn query_vol(fd: c_int, id: SndCtlElemId, step_cdb: i32, safe_cdb: i32, max_cdb: i32, zero_top: bool) -> Result<VolumeControl, LeaseError> {
        let info = Self::query_info(fd, id)?;
        let (min, max, step) = info.integer_range().ok_or_else(|| fatal(format!("'{}' non-integer", id.name_str())))?;
        let count = validate_ctl_slot_count(info.elem_type, info.count, id.name_str()).map_err(fatal)?;
        let tlv = Self::query_tlv(fd, &info)?;
        let raw_step = validate_volume_mapping(min, max, step, tlv, step_cdb, safe_cdb, max_cdb, zero_top).map_err(fatal)?;
        Ok(VolumeControl { id, elem_type: info.elem_type, count, min, max, raw_step, tlv })
    }

    fn lock_id(&mut self, mut id: SndCtlElemId) -> Result<(), String> {
        ioctl_retry(self.fd(), SNDRV_CTL_IOCTL_ELEM_LOCK, &mut id).map_err(|e| format!("ELEM_LOCK '{}': {e}", id.name_str()))?;
        self.locked_ids.push(id);
        Ok(())
    }

    fn refresh_ranges(&mut self, zero_top: bool) -> Result<(), LeaseError> {
        let fd = self.fd();
        for ctl in &mut self.volume_controls {
            *ctl = Self::query_vol(fd, ctl.id, self.step_cdb, self.safe_cdb, self.max_cdb, zero_top)?;
        }
        Ok(())
    }

    /// I2: Refresh range/TLV, write safe raw, and refresh+retry once on `EINVAL`.
    fn write_safe_one(fd: c_int, ctl: &mut VolumeControl, step_cdb: i32, safe_cdb: i32, max_cdb: i32) -> Result<i64, LeaseError> {
        for attempt in 0..2 {
            *ctl = Self::query_vol(fd, ctl.id, step_cdb, safe_cdb, max_cdb, false)?;
            let raw = resolve_gain_write_raw_cdb(safe_cdb, safe_cdb, max_cdb, ctl.min, ctl.max, ctl.raw_step, ctl.tlv).map_err(fatal)?;
            let mut p = build_ctl_elem_value(ctl, raw);
            match ioctl_retry(fd, SNDRV_CTL_IOCTL_ELEM_WRITE, &mut p) {
                Ok(()) => return Ok(raw),
                Err(e) if attempt == 0 && e.raw_os_error() == Some(EINVAL) => continue,
                Err(e) => return Err(classify("ELEM_WRITE", e)),
            }
        }
        unreachable!()
    }

    fn clamp_all_safe(&mut self, verify: bool) -> Result<(), LeaseError> {
        let (fd, step_cdb, safe_cdb, max_cdb) = (self.fd(), self.step_cdb, self.safe_cdb, self.max_cdb);
        let (tr, ft) = (Cell::new(false), Cell::new(false));
        let track = |e: LeaseError| -> String {
            match &e { LeaseError::Transient(_) => tr.set(true), LeaseError::Fatal(_) => ft.set(true) }
            e.into_message()
        };
        clamp_controls_to_safe(
            &mut self.volume_controls, safe_cdb, max_cdb, verify,
            |ctl, s, m| Self::write_safe_one(fd, ctl, step_cdb, s, m).map_err(&track),
            |ctl| {
                let mut v = SndCtlElemValue { id: ctl.id, ..SndCtlElemValue::default() };
                ioctl_retry(fd, SNDRV_CTL_IOCTL_ELEM_READ, &mut v).map_err(|e| track(classify("ELEM_READ", e)))?;
                Ok(v)
            },
        ).map_err(|m| if tr.get() && !ft.get() { LeaseError::Transient(m) } else { LeaseError::Fatal(m) })
    }

    fn write_ceiling(&mut self) -> Result<(), LeaseError> {
        let fd = self.fd();
        let mut tr = false;
        raise_controls_to_ceiling(&self.volume_controls, self.safe_cdb, self.max_cdb, |ctl, val| {
            let mut p = *val;
            ioctl_retry(fd, SNDRV_CTL_IOCTL_ELEM_WRITE, &mut p).map_err(|e| {
                tr = is_transient(&e);
                format!("ELEM_WRITE '{}': {e}", ctl.id.name_str())
            })
        }).map_err(|m| if tr { LeaseError::Transient(m) } else { LeaseError::Fatal(m) })
    }

    fn ping_unlock(&mut self) -> Result<(), LeaseError> {
        let mut val = SndCtlElemValue { id: self.unlock_id, ..SndCtlElemValue::default() };
        val.set_int_slot(self.unlock_type, 0, self.unlock_magic);
        let fd = self.fd();
        match retry_unlock_ioctl(|| ioctl_once(fd, SNDRV_CTL_IOCTL_ELEM_WRITE, &mut val), || STOP_REQUESTED.load(Ordering::SeqCst)) {
            Ok(()) => { self.lease_active = true; self.last_grant_ms = boottime_ms().ok(); Ok(()) }
            Err(e) if e.raw_os_error() == Some(EINTR) => Err(fatal("stop requested during unlock renewal")),
            Err(e) => Err(classify(&format!("ping '{}'", self.unlock_name), e)),
        }
    }

    fn revoke_unlock(&mut self) -> Result<bool, LeaseError> {
        if !self.unlock_accepts_zero { return Ok(false); }
        let mut rev = SndCtlElemValue { id: self.unlock_id, ..SndCtlElemValue::default() };
        rev.set_int_slot(self.unlock_type, 0, 0);
        ioctl_retry(self.fd(), SNDRV_CTL_IOCTL_ELEM_WRITE, &mut rev)
            .map_err(|e| classify(&format!("revoke '{}'", self.unlock_name), e))?;
        self.lease_active = false;
        self.last_grant_ms = None;
        Ok(true)
    }

    fn read_activity(&self) -> Result<Option<bool>, LeaseError> {
        let Some(act) = self.activity_ctl else { return Ok(None); };
        let mut val = SndCtlElemValue { id: act.id, ..SndCtlElemValue::default() };
        ioctl_retry(self.fd(), SNDRV_CTL_IOCTL_ELEM_READ, &mut val).map_err(|e| classify("ELEM_READ", e))?;
        if val.id.numid != act.id.numid { return Err(fatal("activity numid mismatch")); }
        Ok(Some(decode_activity_rate(act.elem_type, val.get_int_slot(act.elem_type, 0)).map_err(fatal)? > 0))
    }

    fn drain_events(&self) -> Result<DrainOutcome, LeaseError> {
        let mut ev = SndCtlEvent { event_type: 0, elem: SndCtlEventElem { mask: 0, id: SndCtlElemId::default() } };
        let fd = self.fd();
        let mut saw_info = false;
        for _ in 0..MAX_EVENTS_PER_DRAIN {
            if STOP_REQUESTED.load(Ordering::SeqCst) { return Ok(DrainOutcome::Wakeup); }
            // SAFETY: `fd` is `O_NONBLOCK` and `ev` holds one `SndCtlEvent`.
            let rc = unsafe { read(fd, (&mut ev as *mut SndCtlEvent) as *mut c_void, std::mem::size_of::<SndCtlEvent>()) };
            if rc > 0 {
                if rc as usize != std::mem::size_of::<SndCtlEvent>() {
                    return Err(fatal(format!("short ALSA event read: {rc} bytes")));
                }
                if ev.event_type != 0 { continue; }
                let is_vol = self.volume_controls.iter().any(|v| v.id.numid == ev.elem.id.numid);
                let ours = is_vol || ev.elem.id.numid == self.unlock_id.numid
                    || self.activity_ctl.is_some_and(|a| a.id.numid == ev.elem.id.numid);
                if ev.elem.mask == SNDRV_CTL_EVENT_MASK_REMOVE && ours {
                    return Ok(DrainOutcome::CardRemoved(format!("control '{}' removed", ev.elem.id.name_str())));
                }
                if is_vol && (ev.elem.mask & SNDRV_CTL_EVENT_MASK_INFO) != 0 { saw_info = true; }
                continue;
            }
            if rc == 0 { return Ok(DrainOutcome::CardRemoved("control stream EOF".into())); }
            let e = io::Error::last_os_error();
            match e.raw_os_error() {
                Some(EAGAIN) => break,
                Some(EINTR) if STOP_REQUESTED.load(Ordering::SeqCst) => break,
                Some(EINTR) => continue,
                Some(ENODEV) => return Ok(DrainOutcome::CardRemoved(format!("removed: {e}"))),
                _ => return Err(classify("event read", e)),
            }
        }
        Ok(if saw_info { DrainOutcome::InfoChanged } else { DrainOutcome::Wakeup })
    }

    /// I5: Idempotent shutdown: clamp+revoke FIRST, hold ELEM_LOCK if lease unrevoked,
    /// release locks, then log and return Err if safety ops failed during an active lease.
    fn safe_shutdown(&mut self) -> Result<(), String> {
        if self.shutdown_done { return self.shutdown_result.clone(); }
        self.shutdown_done = true;
        let was_active = self.lease_active;
        let clamp_res = self.clamp_all_safe(false).map_err(LeaseError::into_message);
        let (rev_ok, rev_err) = match self.revoke_unlock() {
            Ok(r) => (r, None),
            Err(e) => (false, Some(e.into_message())),
        };
        if was_active && !rev_ok {
            let hold = boottime_ms()
                .map(|now| remaining_lease_hold_ms(true, false, self.last_grant_ms, now, self.lease_timeout_ms))
                .unwrap_or(self.lease_timeout_ms);
            if hold > 0 { wait_boottime(hold, false); }
            self.lease_active = false;
            self.last_grant_ms = None;
        }
        let fd = self.fd();
        for mut id in self.locked_ids.drain(..).rev() {
            let _ = ioctl_retry(fd, SNDRV_CTL_IOCTL_ELEM_UNLOCK, &mut id);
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

impl Drop for AlsaControlGuard {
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

struct Adapter<'a> { ctl: &'a mut AlsaControlGuard }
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

pub fn run_alsa_volume_lock_service(profile: &SpeakerProfile) -> Result<(), String> {
    profile.validate()?;
    install_signal_handlers()?;
    let mut card = find_alsa_card_in(Path::new("/sys/class/sound"), &profile.card_id_match)?;
    let mut ctl = AlsaControlGuard::open(card, profile)?;
    eprintln!(
        "rouge-audio-dsp: active profile={} guard={} card={} safe_cdb={} max_cdb={}",
        profile.id, profile.kernel_guard.kind_str(), card, profile.safe_gain_cdb, profile.max_gain_cdb
    );
    loop {
        match run_lease_loop(profile, &mut Adapter { ctl: &mut ctl }) {
            Ok(LeaseExit::Stop) => return ctl.safe_shutdown(),
            Ok(LeaseExit::CardLost(reason)) => {
                let _ = ctl.safe_shutdown();
                if STOP_REQUESTED.load(Ordering::SeqCst) { return Ok(()); }
                eprintln!("rouge-audio-dsp: card {card} lost ({reason}); re-probing");
                let (mut backoff, mut last_err, mut reopened) = (250u64, reason, None);
                for _ in 0..MAX_REPROBE_ATTEMPTS {
                    if wait_boottime(backoff, true) { return Ok(()); }
                    backoff = backoff.saturating_mul(2).min(2000);
                    match find_alsa_card_in(Path::new("/sys/class/sound"), &profile.card_id_match)
                        .and_then(|idx| AlsaControlGuard::open(idx, profile).map(|g| (idx, g)))
                    {
                        Ok(pair) => { reopened = Some(pair); break; }
                        Err(e) => last_err = e,
                    }
                }
                match reopened {
                    Some((idx, guard)) => { card = idx; ctl = guard; }
                    None => return Err(format!("card hot-reprobe failed: {last_err}")),
                }
            }
            Err(err) => return match ctl.safe_shutdown() {
                Ok(()) => Err(err),
                Err(s) => Err(format!("{err}; {s}")),
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use std::os::fd::FromRawFd;
    extern "C" { fn pipe2(fds: *mut c_int, flags: c_int) -> c_int; }

    #[test]
    fn test_drain_bounded_and_unrevocable_shutdown_hold() {
        let mut fds = [-1 as c_int; 2];
        assert_eq!(unsafe { pipe2(fds.as_mut_ptr(), O_NONBLOCK_LINUX) }, 0);
        let (r, mut w) = unsafe { (File::from_raw_fd(fds[0]), File::from_raw_fd(fds[1])) };
        w.write_all(&vec![0u8; std::mem::size_of::<SndCtlEvent>() * 80]).unwrap();
        let mut g = AlsaControlGuard {
            file: r, unlock_name: "Synth Guard Unlock".into(), unlock_id: SndCtlElemId::default(),
            unlock_type: SNDRV_CTL_ELEM_TYPE_INTEGER, unlock_magic: 0x5a5a_c3c3,
            unlock_accepts_zero: false, activity_ctl: None, volume_controls: Vec::new(),
            locked_ids: vec![SndCtlElemId::default()], safe_cdb: -2400, max_cdb: -1100, step_cdb: 50,
            lease_timeout_ms: 60, lease_active: true, last_grant_ms: Some(boottime_ms().unwrap()),
            shutdown_done: false, shutdown_result: Ok(()),
        };
        g.drain_events().unwrap();
        let mut probe = [0u8; std::mem::size_of::<SndCtlEvent>()];
        assert!(unsafe { read(g.fd(), probe.as_mut_ptr() as *mut c_void, probe.len()) } > 0);
        let t0 = boottime_ms().unwrap();
        g.safe_shutdown().unwrap();
        assert!(boottime_ms().unwrap().saturating_sub(t0) >= 50 && g.locked_ids.is_empty());
        g.locked_ids.push(SndCtlElemId::default());
        g.safe_shutdown().unwrap();
        assert_eq!(g.locked_ids.len(), 1);
        g.locked_ids.clear();
    }
}
