// SPDX-License-Identifier: GPL-3.0-only
//! Direct `/dev/sep-bio` v5 backend (`SepBioBackend`) talking directly to the
//! Linux 7.4.0 kernel ioctl interface without any external helper process,
//! plus a deterministic `MockBiometricsBackend` gated behind `#[cfg(feature = "mock")]`.

use std::fmt;
use std::fs::{File, OpenOptions};
use std::io;
#[cfg(not(target_os = "linux"))]
use std::io::Read;
use std::os::unix::io::RawFd;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use crate::uapi::{
    self, guidance_name, Delete, EnrolPoll, EnrolStart, Info, List, Lockout, VerifyPoll,
    VerifyStart, WipingEnrolStart, WipingVerifyPoll, WipingVerifyStart,
};

/// Maximum length in bytes of a user-provided fingerprint label.
pub const MAX_USER_LABEL_LEN: usize = 64;

/// Maximum duration for a single enrollment session on `CLOCK_BOOTTIME` (120 s).
pub const ENROLL_TIMEOUT_NS: u64 = 120 * 1_000_000_000;

/// Maximum duration for a single verification session on `CLOCK_BOOTTIME` (30 s).
pub const VERIFY_TIMEOUT_NS: u64 = 30 * 1_000_000_000;

/// Maximum tolerated drift in `CLOCK_BOOTTIME - CLOCK_MONOTONIC` before
/// treating the system as having slept (defense-in-depth against direct
/// `/sys/power/state` suspends).
pub const SLEEP_DRIFT_THRESHOLD_NS: u64 = 1_000_000_000;

/// `poll(2)` slice duration so timeouts and sleep drift are checked promptly
/// even while the cancel pipe wakes cancellation immediately.
const POLL_SLICE_MS: i32 = 250;

/// Minimum delay between two consecutive readable poll iterations that produced
/// no new progress/event, preventing 100% CPU busy-spinning on a hot-readable fd.
const NO_PROGRESS_POLL_FLOOR: Duration = Duration::from_millis(5);

/// Bounded retry limits for repeatable read/status/poll/cancel ioctls (#12, item 2).
const MAX_EINTR_RETRIES: u32 = 8;
const MAX_EAGAIN_RETRIES: u32 = 5;
const EAGAIN_BACKOFF: Duration = Duration::from_millis(5);

/// Bounded `EBUSY` retries during aborted-enrollment cleanup while the kernel
/// capture worker finishes exiting after `IOC_CANCEL` (item 3, #5768).
const CLEANUP_EBUSY_RETRIES: u32 = 20;
const CLEANUP_EBUSY_BACKOFF: Duration = Duration::from_millis(50);

/// Honest device status snapshot from `/dev/sep-bio`.
/// Intentionally does NOT implement `Default` so unavailable sensors can never
/// fabricate zeroed/placeholder status (B4 / #18).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeviceStatus {
    pub sensor_present: bool,
    pub enrolled_count: u32,
    pub locked_out: bool,
    pub lockout_after_boot: bool,
    pub lockout_failed_attempts: bool,
}

/// Enrolled fingerprint record returned by `ListEnrolled(uid)`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EnrolledPrint {
    pub id: String,
    pub label: String,
    pub finger: u32,
    pub owner_uid: Option<u32>,
}

/// Intermediate progress or retry event emitted during enrollment.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EnrollProgress {
    pub stage: u32,
    pub stages_total: u32,
    pub progress_percent: u32,
    pub guidance: String,
    pub retry: bool,
}

/// Terminal outcome of a single enrollment capture.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EnrollDone {
    pub status: String,
    pub id: String,
}

/// Terminal outcome of a single verification capture.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VerifyDone {
    pub status: String,
    pub id: String,
    pub guidance: String,
    pub started: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BackendError {
    NoSensor,
    Busy,
    NotFound,
    CapacityFull,
    Lockout,
    ReadOnlyStore,
    UnsupportedVerifyAccount,
    InvalidArg(String),
    Internal(String),
}

impl fmt::Display for BackendError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BackendError::NoSensor => write!(f, "no Touch ID sensor available"),
            BackendError::Busy => write!(f, "biometric sensor is busy"),
            BackendError::NotFound => write!(f, "enrolled fingerprint not found"),
            BackendError::CapacityFull => write!(f, "fingerprint capacity full"),
            BackendError::Lockout => write!(f, "biometrics locked out; password required"),
            BackendError::ReadOnlyStore => write!(f, "biometric persistence store is read-only"),
            BackendError::UnsupportedVerifyAccount => {
                write!(f, "per-account verification is not supported by this kernel")
            }
            BackendError::InvalidArg(s) => write!(f, "invalid argument: {s}"),
            BackendError::Internal(s) => write!(f, "backend error: {s}"),
        }
    }
}

impl std::error::Error for BackendError {}

/// High-level biometric backend interface powering `com.rougeos.Biometrics`.
pub trait BiometricsBackend: Send + Sync {
    fn status(&self) -> Result<DeviceStatus, BackendError>;
    fn list_enrolled(&self, uid: u32) -> Result<Vec<EnrolledPrint>, BackendError>;
    /// Runs a complete enrollment capture. Calls `on_started(tag)` immediately
    /// after `IOC_ENROL_START` succeeds so the caller can clean up a leftover
    /// print if the enrollment aborts, errors, or panics before committing
    /// `"completed"`.
    fn enroll(
        &self,
        uid: u32,
        label: &str,
        cancel: &AtomicBool,
        cancel_fd: Option<RawFd>,
        on_started: &mut dyn FnMut(String),
        on_progress: &mut dyn FnMut(EnrollProgress),
    ) -> Result<EnrollDone, BackendError>;
    /// Runs a complete verification capture. Calls `on_started()` immediately
    /// after `IOC_VERIFY_START` succeeds.
    fn verify(
        &self,
        uid: u32,
        cancel: &AtomicBool,
        cancel_fd: Option<RawFd>,
        on_started: &mut dyn FnMut(),
        on_retry: &mut dyn FnMut(String),
    ) -> Result<VerifyDone, BackendError>;
    fn cancel(&self) -> Result<(), BackendError>;
    fn delete(&self, uid: u32, id_hex: &str) -> Result<(), BackendError>;
    fn delete_all(&self, uid: u32) -> Result<u32, BackendError>;
    /// Deletes any leftover print written by the kernel for `(uid, tag)` when
    /// an enrollment did not commit as `"completed"`. Retries transient `EBUSY`
    /// on both `list()` and `delete()`.
    fn cleanup_aborted_enroll(&self, uid: u32, tag: &str) -> Result<bool, BackendError>;
    fn invalidate(&self) {}
}

/// Checks whether `path` is a character device node without following symlinks.
///
/// Only `ErrorKind::NotFound` returns `Ok(false)` (no sensor). Any other
/// metadata error (e.g. `EACCES`, `ELOOP`, `ENOTDIR`) or a non-char-device
/// entry returns `Err(...)` so startup fails cleanly instead of lying `NoSensor`.
pub fn device_node_present(path: &Path) -> io::Result<bool> {
    use std::os::unix::fs::FileTypeExt;
    match std::fs::symlink_metadata(path) {
        Ok(meta) => {
            if meta.file_type().is_char_device() {
                Ok(true)
            } else {
                Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    format!("{} is not a character device", path.display()),
                ))
            }
        }
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(e) => Err(e),
    }
}

// ============================================================================
// Clocks (`CLOCK_BOOTTIME` and `CLOCK_MONOTONIC`)
// ============================================================================

#[cfg(target_os = "linux")]
fn read_clock_ns(clock_id: libc::clockid_t) -> u64 {
    let mut ts = libc::timespec {
        tv_sec: 0,
        tv_nsec: 0,
    };
    // SAFETY: `ts` is a valid aligned `timespec` out-pointer.
    let rc = unsafe { libc::clock_gettime(clock_id, &mut ts) };
    if rc != 0 || ts.tv_sec < 0 || ts.tv_nsec < 0 {
        return 0;
    }
    (ts.tv_sec as u64)
        .saturating_mul(1_000_000_000)
        .saturating_add(ts.tv_nsec as u64)
}

#[cfg(target_os = "linux")]
pub fn clock_boottime_ns() -> u64 {
    read_clock_ns(libc::CLOCK_BOOTTIME)
}

#[cfg(target_os = "linux")]
pub fn clock_monotonic_ns() -> u64 {
    read_clock_ns(libc::CLOCK_MONOTONIC)
}

#[cfg(not(target_os = "linux"))]
pub fn clock_boottime_ns() -> u64 {
    use std::sync::OnceLock;
    use std::time::Instant;
    static EPOCH: OnceLock<Instant> = OnceLock::new();
    EPOCH.get_or_init(Instant::now).elapsed().as_nanos() as u64
}

#[cfg(not(target_os = "linux"))]
pub fn clock_monotonic_ns() -> u64 {
    clock_boottime_ns()
}

// ============================================================================
// Validation, UUID hex encoding, and strict byte-level FP1 label parsing
// ============================================================================

fn validate_uid(uid: u32) -> Result<(), BackendError> {
    if uid == 0 || uid == u32::MAX {
        return Err(BackendError::InvalidArg(
            "uid must be a non-zero user id".into(),
        ));
    }
    Ok(())
}

/// Validates a user-supplied fingerprint label.
pub fn validate_label(label: &str) -> Result<(), BackendError> {
    if label.is_empty() || label.len() > MAX_USER_LABEL_LEN {
        return Err(BackendError::InvalidArg(
            "label must be 1..=64 UTF-8 bytes".into(),
        ));
    }
    if label.bytes().any(|b| b < 0x20 || b == 0x7f) {
        return Err(BackendError::InvalidArg(
            "label must not contain control characters or NUL".into(),
        ));
    }
    Ok(())
}

/// Encodes a 16-byte UUID as 32 lowercase hex characters.
pub fn encode_uuid_hex(uuid: &[u8; uapi::UUID_LEN]) -> String {
    let mut s = String::with_capacity(uapi::UUID_LEN * 2);
    for b in uuid {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

/// Parses a 32-character hex UUID string into 16 raw bytes.
pub fn decode_uuid_hex(hex: &str) -> Result<[u8; uapi::UUID_LEN], BackendError> {
    if hex.len() != uapi::UUID_LEN * 2 {
        return Err(BackendError::InvalidArg(
            "fingerprint id must be 32 hex characters".into(),
        ));
    }
    let bytes = hex.as_bytes();
    let mut out = [0u8; uapi::UUID_LEN];
    for (i, slot) in out.iter_mut().enumerate() {
        let hi = hex_nibble(bytes[i * 2])?;
        let lo = hex_nibble(bytes[i * 2 + 1])?;
        *slot = (hi << 4) | lo;
    }
    Ok(out)
}

fn hex_nibble(c: u8) -> Result<u8, BackendError> {
    match c {
        b'0'..=b'9' => Ok(c - b'0'),
        b'a'..=b'f' => Ok(c - b'a' + 10),
        b'A'..=b'F' => Ok(c - b'A' + 10),
        _ => Err(BackendError::InvalidArg(
            "fingerprint id contains non-hex character".into(),
        )),
    }
}

/// Formats an `EnrolStart.label` as `FP1-YYYYMMDD-<finger_char>-<8hex>-<uid>:<user_label>\0`.
pub fn format_kernel_enrol_label(
    uid: u32,
    finger: u32,
    user_label: &str,
    tag_bytes: [u8; 4],
    yyyymmdd: [u8; 8],
) -> Result<[u8; uapi::LABEL_LEN], BackendError> {
    validate_uid(uid)?;
    if !(1..=10).contains(&finger) {
        return Err(BackendError::InvalidArg(
            "finger slot out of range 1..=10".into(),
        ));
    }
    validate_label(user_label)?;
    let finger_char = b"123456789A"[(finger - 1) as usize] as char;
    let date_str = std::str::from_utf8(&yyyymmdd).unwrap_or("20260101");
    let tag_hex = format!(
        "{:02x}{:02x}{:02x}{:02x}",
        tag_bytes[0], tag_bytes[1], tag_bytes[2], tag_bytes[3]
    );
    let full = format!("FP1-{date_str}-{finger_char}-{tag_hex}-{uid}:{user_label}");
    let raw = full.as_bytes();
    if raw.len() >= uapi::LABEL_LEN {
        return Err(BackendError::InvalidArg(
            "formatted kernel label too long".into(),
        ));
    }
    let mut buf = [0u8; uapi::LABEL_LEN];
    buf[..raw.len()].copy_from_slice(raw);
    Ok(buf)
}

/// Strictly parses a NUL-terminated kernel identity label on raw bytes BEFORE
/// any UTF-8 conversion into `(owner_uid, finger, tag_hex, display_label)`.
///
/// The fixed prefix `FP1-YYYYMMDD-<finger>-<8hex>-` is validated byte-by-byte
/// (`YYYYMMDD` ASCII digits, `<finger>` in `1..=9|A`, `<8hex>` ASCII hex).
/// `<uid>` must be canonical non-zero decimal ASCII digits (no `+`/`-` sign,
/// no leading `'0'`, not `u32::MAX`). Anything else yields `owner_uid = None`.
pub fn parse_kernel_label_with_tag(
    raw: &[u8; uapi::LABEL_LEN],
) -> (Option<u32>, u32, Option<String>, String) {
    let nul_pos = raw.iter().position(|&b| b == 0).unwrap_or(raw.len());
    let bytes = &raw[..nul_pos];

    if bytes.len() >= 25
        && bytes.starts_with(b"FP1-")
        && bytes[4..12].iter().all(u8::is_ascii_digit)
        && bytes[12] == b'-'
        && bytes[14] == b'-'
        && bytes[15..23].iter().all(u8::is_ascii_hexdigit)
        && bytes[23] == b'-'
    {
        if let Some(finger_idx) = b"123456789A".iter().position(|&c| c == bytes[13]) {
            let finger = (finger_idx + 1) as u32;
            // SAFETY-EQUIV: `bytes[15..23]` were just verified as ASCII hex digits.
            let tag = std::str::from_utf8(&bytes[15..23])
                .unwrap_or("")
                .to_ascii_lowercase();
            let tail = &bytes[24..];
            if let Some(colon) = tail.iter().position(|&b| b == b':') {
                let uid_bytes = &tail[..colon];
                let label_bytes = &tail[colon + 1..];
                if !uid_bytes.is_empty()
                    && uid_bytes[0] != b'0'
                    && uid_bytes.iter().all(u8::is_ascii_digit)
                {
                    if let Some(uid) = std::str::from_utf8(uid_bytes)
                        .ok()
                        .and_then(|s| s.parse::<u32>().ok())
                        .filter(|&u| u != 0 && u != u32::MAX)
                    {
                        return (
                            Some(uid),
                            finger,
                            Some(tag),
                            String::from_utf8_lossy(label_bytes).into_owned(),
                        );
                    }
                }
            }
            return (
                None,
                finger,
                Some(tag),
                String::from_utf8_lossy(tail).into_owned(),
            );
        }
    }

    (None, 0, None, String::from_utf8_lossy(bytes).into_owned())
}

/// Parses a NUL-terminated kernel identity label back into `(owner_uid, finger, display_label)`.
pub fn parse_kernel_label(raw: &[u8; uapi::LABEL_LEN]) -> (Option<u32>, u32, String) {
    let (owner_uid, finger, _, label) = parse_kernel_label_with_tag(raw);
    (owner_uid, finger, label)
}

fn utc_yyyymmdd() -> [u8; 8] {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    // Howard Hinnant civil-from-days algorithm (UTC).
    let z = (secs / 86_400) as i64 + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = (yoe as i64) + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = if m <= 2 { y + 1 } else { y };
    let formatted = format!("{:04}{:02}{:02}", year.clamp(1970, 9999), m, d);
    let mut out = [b'0'; 8];
    out.copy_from_slice(&formatted.as_bytes()[..8]);
    out
}

#[cfg(target_os = "linux")]
pub fn read_random_bytes<const N: usize>() -> Result<[u8; N], BackendError> {
    let mut buf = [0u8; N];
    let mut filled = 0usize;
    while filled < N {
        // SAFETY: `buf[filled..]` is valid writable storage of length `N - filled`.
        let rc = unsafe { libc::getrandom(buf[filled..].as_mut_ptr().cast(), N - filled, 0) };
        if rc < 0 {
            let err = io::Error::last_os_error();
            if err.raw_os_error() == Some(libc::EINTR) {
                continue;
            }
            return Err(BackendError::Internal(format!(
                "getrandom(2) failed: {err}"
            )));
        }
        if rc == 0 {
            return Err(BackendError::Internal(
                "getrandom(2) returned 0 bytes".into(),
            ));
        }
        filled += rc as usize;
    }
    Ok(buf)
}

#[cfg(not(target_os = "linux"))]
pub fn read_random_bytes<const N: usize>() -> Result<[u8; N], BackendError> {
    let mut file = File::open("/dev/urandom")
        .map_err(|e| BackendError::Internal(format!("open /dev/urandom failed: {e}")))?;
    let mut buf = [0u8; N];
    file.read_exact(&mut buf)
        .map_err(|e| BackendError::Internal(format!("read /dev/urandom failed: {e}")))?;
    Ok(buf)
}

fn choose_finger_slot(existing: &[EnrolledPrint], label: &str) -> u32 {
    let lower = label.trim().to_ascii_lowercase();
    let preferred = match lower.as_str() {
        "left-thumb" => Some(1),
        "left-index-finger" | "left-index" => Some(2),
        "left-middle-finger" | "left-middle" => Some(3),
        "left-ring-finger" | "left-ring" => Some(4),
        "left-little-finger" | "left-little" => Some(5),
        "right-thumb" => Some(6),
        "right-index-finger" | "right-index" => Some(7),
        "right-middle-finger" | "right-middle" => Some(8),
        "right-ring-finger" | "right-ring" => Some(9),
        "right-little-finger" | "right-little" => Some(10),
        _ => None,
    };
    if let Some(slot) = preferred {
        if !existing.iter().any(|p| p.finger == slot) {
            return slot;
        }
    }
    for slot in 1..=10 {
        if !existing.iter().any(|p| p.finger == slot) {
            return slot;
        }
    }
    ((existing.len() % 10) + 1) as u32
}

// ============================================================================
// Low-level `/dev/sep-bio` ioctl transport trait (Linux + unit-testable fake)
// ============================================================================

/// Readiness outcome from `poll(2)` on `/dev/sep-bio` + optional cancel pipe.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PollReady {
    Timeout,
    Readable,
    Cancelled,
    Disconnected,
}

/// Linux errno wrapper for `/dev/sep-bio` ioctls.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DevErrno {
    Eperm,
    Enoent,
    Eintr,
    Eio,
    Eagain,
    Ebusy,
    Enodev,
    Einval,
    Enotty,
    Enospc,
    Erofs,
    Other(i32),
}

impl DevErrno {
    pub fn from_raw(errno: i32) -> Self {
        match errno {
            libc::EPERM => DevErrno::Eperm,
            libc::ENOENT => DevErrno::Enoent,
            libc::EINTR => DevErrno::Eintr,
            libc::EIO => DevErrno::Eio,
            libc::EAGAIN => DevErrno::Eagain,
            libc::EBUSY => DevErrno::Ebusy,
            libc::ENODEV => DevErrno::Enodev,
            libc::EINVAL => DevErrno::Einval,
            libc::ENOTTY => DevErrno::Enotty,
            libc::ENOSPC => DevErrno::Enospc,
            libc::EROFS => DevErrno::Erofs,
            other => DevErrno::Other(other),
        }
    }

    pub fn into_backend_error(self, op: &str) -> BackendError {
        match self {
            DevErrno::Enodev => BackendError::NoSensor,
            DevErrno::Ebusy => BackendError::Busy,
            DevErrno::Enospc => BackendError::CapacityFull,
            DevErrno::Erofs => BackendError::ReadOnlyStore,
            DevErrno::Enoent => BackendError::NotFound,
            DevErrno::Einval => BackendError::InvalidArg(format!("{op}: EINVAL")),
            DevErrno::Eperm => BackendError::Internal(format!("{op}: EPERM")),
            DevErrno::Eintr => BackendError::Internal(format!("{op}: EINTR")),
            DevErrno::Eio => BackendError::Internal(format!("{op}: EIO")),
            DevErrno::Eagain => BackendError::Internal(format!("{op}: EAGAIN")),
            DevErrno::Enotty => BackendError::Internal(format!("{op}: ENOTTY")),
            DevErrno::Other(n) => BackendError::Internal(format!("{op}: errno {n}")),
        }
    }
}

/// Low-level abstraction over `/dev/sep-bio` ioctls.
pub trait BioIoctl: Send + Sync {
    fn get_info(&self) -> Result<Info, DevErrno>;
    fn list(&self) -> Result<Box<List>, DevErrno>;
    fn prepare_enrol(&self, req: &EnrolStart) -> Result<(), DevErrno>;
    fn enrol_start(&self, req: &EnrolStart) -> Result<(), DevErrno>;
    fn enrol_poll(&self) -> Result<EnrolPoll, DevErrno>;
    fn verify_start(&self, req: &VerifyStart) -> Result<(), DevErrno>;
    fn verify_poll(&self) -> Result<WipingVerifyPoll, DevErrno>;
    fn cancel(&self) -> Result<(), DevErrno>;
    fn delete(&self, req: &Delete) -> Result<(), DevErrno>;
    fn lockout_state(&self) -> Result<Lockout, DevErrno>;
    fn wait_readable(
        &self,
        timeout_ms: i32,
        cancel_fd: Option<RawFd>,
    ) -> Result<PollReady, DevErrno>;

    /// Drops/invalidates any cached device file descriptor so the next
    /// operation reopens cleanly (#3 / A3 / B4).
    fn invalidate(&self) {}

    fn clock_boottime_ns(&self) -> u64 {
        clock_boottime_ns()
    }

    fn clock_monotonic_ns(&self) -> u64 {
        clock_monotonic_ns()
    }
}

// ============================================================================
// Real Linux `/dev/sep-bio` v5 ioctl driver
// ============================================================================

/// Speaks directly to `/dev/sep-bio` via Linux ioctls.
pub struct LinuxSepBioDev {
    bio_path: PathBuf,
    file: Mutex<Option<Arc<File>>>,
}

impl LinuxSepBioDev {
    pub fn new() -> Self {
        Self::with_path(uapi::DEVICE_PATH)
    }

    pub fn with_path(bio_path: impl Into<PathBuf>) -> Self {
        Self {
            bio_path: bio_path.into(),
            file: Mutex::new(None),
        }
    }

    fn open_device_handle(&self) -> Result<Arc<File>, DevErrno> {
        let mut guard = self.file.lock().map_err(|_| DevErrno::Eio)?;
        if let Some(ref f) = *guard {
            return Ok(Arc::clone(f));
        }
        let opened = open_chardev_nofollow(&self.bio_path, true)?;
        let arc = Arc::new(opened);
        *guard = Some(Arc::clone(&arc));
        Ok(arc)
    }

    fn drop_cached_handle(&self) {
        if let Ok(mut guard) = self.file.lock() {
            *guard = None;
        }
    }

    fn ioctl_bio<T>(&self, cmd: u32, arg: *mut T) -> Result<(), DevErrno> {
        let file = self.open_device_handle()?;
        let res = run_ioctl(&file, cmd, arg);
        if matches!(res, Err(DevErrno::Enodev)) {
            self.drop_cached_handle();
        }
        res
    }
}

impl Default for LinuxSepBioDev {
    fn default() -> Self {
        Self::new()
    }
}

fn open_chardev_nofollow(path: &Path, writable: bool) -> Result<File, DevErrno> {
    use std::os::unix::fs::{FileTypeExt, OpenOptionsExt};

    let file = OpenOptions::new()
        .read(true)
        .write(writable)
        .custom_flags(libc::O_NOFOLLOW | libc::O_CLOEXEC)
        .open(path)
        .map_err(|e| match e.raw_os_error() {
            Some(libc::ENOENT) => DevErrno::Enodev,
            Some(n) => DevErrno::from_raw(n),
            None => DevErrno::Eio,
        })?;

    let meta = file.metadata().map_err(|_| DevErrno::Eio)?;
    if !meta.file_type().is_char_device() {
        return Err(DevErrno::Enodev);
    }
    Ok(file)
}

#[cfg(target_os = "linux")]
fn run_ioctl<T>(file: &File, cmd: u32, arg: *mut T) -> Result<(), DevErrno> {
    use std::os::unix::io::AsRawFd;

    // SAFETY: `file` is an open `/dev/sep-bio` char device and `arg` points to
    // the exact `#[repr(C)]` UAPI struct matching `cmd` (or null for `_IO`).
    let ret = unsafe { libc::ioctl(file.as_raw_fd(), cmd as _, arg) };
    if ret < 0 {
        let code = io::Error::last_os_error()
            .raw_os_error()
            .unwrap_or(libc::EIO);
        return Err(DevErrno::from_raw(code));
    }
    Ok(())
}

#[cfg(not(target_os = "linux"))]
fn run_ioctl<T>(_file: &File, _cmd: u32, _arg: *mut T) -> Result<(), DevErrno> {
    Err(DevErrno::Enodev)
}

#[cfg(target_os = "linux")]
fn poll_dev_and_cancel(
    file: &File,
    timeout_ms: i32,
    cancel_fd: Option<RawFd>,
) -> Result<PollReady, DevErrno> {
    use std::os::unix::io::AsRawFd;

    let mut pfds = [
        libc::pollfd {
            fd: file.as_raw_fd(),
            events: libc::POLLIN,
            revents: 0,
        },
        libc::pollfd {
            fd: cancel_fd.unwrap_or(-1),
            events: libc::POLLIN,
            revents: 0,
        },
    ];
    let nfds = if cancel_fd.is_some() { 2 } else { 1 };

    // SAFETY: `pfds` holds `nfds` valid `libc::pollfd` entries.
    let rc = unsafe { libc::poll(pfds.as_mut_ptr(), nfds, timeout_ms) };
    if rc < 0 {
        let code = io::Error::last_os_error()
            .raw_os_error()
            .unwrap_or(libc::EIO);
        if code == libc::EINTR {
            return Ok(PollReady::Timeout);
        }
        return Err(DevErrno::from_raw(code));
    }
    if rc == 0 {
        return Ok(PollReady::Timeout);
    }
    if cancel_fd.is_some() && pfds[1].revents != 0 {
        return Ok(PollReady::Cancelled);
    }
    if (pfds[0].revents & (libc::POLLERR | libc::POLLHUP | libc::POLLNVAL)) != 0 {
        return Ok(PollReady::Disconnected);
    }
    if (pfds[0].revents & libc::POLLIN) != 0 {
        return Ok(PollReady::Readable);
    }
    Ok(PollReady::Timeout)
}

#[cfg(not(target_os = "linux"))]
fn poll_dev_and_cancel(
    _file: &File,
    _timeout_ms: i32,
    _cancel_fd: Option<RawFd>,
) -> Result<PollReady, DevErrno> {
    Err(DevErrno::Enodev)
}

impl BioIoctl for LinuxSepBioDev {
    fn get_info(&self) -> Result<Info, DevErrno> {
        let mut info = Info::default();
        self.ioctl_bio(uapi::IOC_GET_INFO, &mut info)?;
        Ok(info)
    }

    fn list(&self) -> Result<Box<List>, DevErrno> {
        let mut out = Box::new(List::default());
        self.ioctl_bio(uapi::IOC_LIST, out.as_mut())?;
        Ok(out)
    }

    fn prepare_enrol(&self, req: &EnrolStart) -> Result<(), DevErrno> {
        let mut copy = WipingEnrolStart(*req);
        self.ioctl_bio(uapi::IOC_PREPARE_ENROL, &mut copy.0)
    }

    fn enrol_start(&self, req: &EnrolStart) -> Result<(), DevErrno> {
        let mut copy = WipingEnrolStart(*req);
        self.ioctl_bio(uapi::IOC_ENROL_START, &mut copy.0)
    }

    fn enrol_poll(&self) -> Result<EnrolPoll, DevErrno> {
        let mut poll = EnrolPoll::default();
        self.ioctl_bio(uapi::IOC_ENROL_POLL, &mut poll)?;
        Ok(poll)
    }

    fn verify_start(&self, req: &VerifyStart) -> Result<(), DevErrno> {
        let mut copy = WipingVerifyStart(*req);
        self.ioctl_bio(uapi::IOC_VERIFY_START, &mut copy.0)
    }

    fn verify_poll(&self) -> Result<WipingVerifyPoll, DevErrno> {
        let mut poll = WipingVerifyPoll(VerifyPoll::default());
        self.ioctl_bio(uapi::IOC_VERIFY_POLL, &mut poll.0)?;
        Ok(poll)
    }

    /// Runs `IOC_CANCEL`, retrying `EINTR` up to `MAX_EINTR_RETRIES`. `ENOENT`
    /// means no active operation and is benign; any other error drops the cached
    /// `/dev/sep-bio` handle so the next operation reopens cleanly (#3, item 2).
    fn cancel(&self) -> Result<(), DevErrno> {
        let file = {
            let guard = self.file.lock().map_err(|_| DevErrno::Eio)?;
            guard.as_ref().map(Arc::clone)
        };
        let Some(f) = file else {
            return Ok(());
        };
        let mut eintr = 0u32;
        loop {
            match run_ioctl::<u8>(&f, uapi::IOC_CANCEL, core::ptr::null_mut()) {
                Ok(()) | Err(DevErrno::Enoent) => return Ok(()),
                Err(DevErrno::Eintr) if eintr < MAX_EINTR_RETRIES => {
                    eintr += 1;
                }
                Err(e) => {
                    self.drop_cached_handle();
                    return Err(e);
                }
            }
        }
    }

    fn delete(&self, req: &Delete) -> Result<(), DevErrno> {
        let mut copy = *req;
        self.ioctl_bio(uapi::IOC_DELETE, &mut copy)
    }

    fn lockout_state(&self) -> Result<Lockout, DevErrno> {
        let mut lo = Lockout::default();
        self.ioctl_bio(uapi::IOC_LOCKOUT_STATE, &mut lo)?;
        Ok(lo)
    }

    fn wait_readable(
        &self,
        timeout_ms: i32,
        cancel_fd: Option<RawFd>,
    ) -> Result<PollReady, DevErrno> {
        let file = self.open_device_handle()?;
        let ready = poll_dev_and_cancel(&file, timeout_ms, cancel_fd)?;
        if ready == PollReady::Disconnected {
            self.drop_cached_handle();
        }
        Ok(ready)
    }

    fn invalidate(&self) {
        self.drop_cached_handle();
    }
}

// ============================================================================
// SepBioBackend<D>: Direct `/dev/sep-bio` v5 state machine
// ============================================================================

/// Production backend speaking directly to `/dev/sep-bio` v5.
pub struct SepBioBackend<D: BioIoctl = LinuxSepBioDev> {
    dev: D,
}

impl SepBioBackend<LinuxSepBioDev> {
    pub fn new() -> Self {
        Self::with_dev(LinuxSepBioDev::new())
    }
}

impl Default for SepBioBackend<LinuxSepBioDev> {
    fn default() -> Self {
        Self::new()
    }
}

/// Cancels an active kernel capture session if the poll loop exits via error,
/// panic, or unexpected state without observing a clean terminal kernel state.
struct CancelOnDrop<'a, D: BioIoctl> {
    backend: &'a SepBioBackend<D>,
    armed: bool,
}

impl<'a, D: BioIoctl> CancelOnDrop<'a, D> {
    fn new(backend: &'a SepBioBackend<D>) -> Self {
        Self {
            backend,
            armed: true,
        }
    }

    fn disarm(&mut self) {
        self.armed = false;
    }
}

impl<D: BioIoctl> Drop for CancelOnDrop<'_, D> {
    fn drop(&mut self) {
        if self.armed {
            let _ = self.backend.cancel_device();
        }
    }
}

impl<D: BioIoctl> SepBioBackend<D> {
    pub fn with_dev(dev: D) -> Self {
        Self { dev }
    }

    /// Retries `EINTR` and bounded transient `EAGAIN` on repeatable read/status/poll ioctls (#12).
    fn retry_repeatable<T>(&self, mut f: impl FnMut() -> Result<T, DevErrno>) -> Result<T, DevErrno> {
        let mut eintr = 0u32;
        let mut eagain = 0u32;
        loop {
            match f() {
                Ok(v) => return Ok(v),
                Err(DevErrno::Eintr) if eintr < MAX_EINTR_RETRIES => {
                    eintr += 1;
                }
                Err(DevErrno::Eagain) if eagain < MAX_EAGAIN_RETRIES => {
                    eagain += 1;
                    std::thread::sleep(EAGAIN_BACKOFF);
                }
                Err(e) => return Err(e),
            }
        }
    }

    /// Bounded retry helper for aborted-enrollment cleanup (`list()` and `delete()`):
    /// retries transient `EBUSY` while the kernel capture worker finishes exiting
    /// after `IOC_CANCEL`, plus `EINTR`/`EAGAIN` (item 3, #5768).
    fn retry_cleanup<T>(&self, mut f: impl FnMut() -> Result<T, DevErrno>) -> Result<T, DevErrno> {
        let mut eintr = 0u32;
        let mut eagain = 0u32;
        let mut ebusy = 0u32;
        loop {
            match f() {
                Ok(v) => return Ok(v),
                Err(DevErrno::Eintr) if eintr < MAX_EINTR_RETRIES => {
                    eintr += 1;
                }
                Err(DevErrno::Eagain) if eagain < MAX_EAGAIN_RETRIES => {
                    eagain += 1;
                    std::thread::sleep(EAGAIN_BACKOFF);
                }
                Err(DevErrno::Ebusy) if ebusy < CLEANUP_EBUSY_RETRIES => {
                    ebusy += 1;
                    std::thread::sleep(CLEANUP_EBUSY_BACKOFF);
                }
                Err(e) => return Err(e),
            }
        }
    }

    /// Cancels an active kernel operation (retrying `EINTR`) and invalidates the
    /// cached handle on any error other than `ENOENT` (#3, item 2).
    fn cancel_device(&self) -> Result<(), BackendError> {
        let mut eintr = 0u32;
        loop {
            match self.dev.cancel() {
                Ok(()) | Err(DevErrno::Enoent) => return Ok(()),
                Err(DevErrno::Eintr) if eintr < MAX_EINTR_RETRIES => {
                    eintr += 1;
                }
                Err(e) => {
                    self.dev.invalidate();
                    return Err(e.into_backend_error("IOC_CANCEL"));
                }
            }
        }
    }

    fn checked_list_slice(list: &List) -> Result<&[uapi::Identity], BackendError> {
        let count = list.count as usize;
        if count > uapi::MAX_IDENTITIES {
            return Err(BackendError::Internal(
                "kernel reported identity count exceeding list capacity".into(),
            ));
        }
        Ok(&list.id[..count])
    }

    fn read_all_identities(&self) -> Result<Vec<EnrolledPrint>, BackendError> {
        let list = self
            .retry_repeatable(|| self.dev.list())
            .map_err(|e| e.into_backend_error("IOC_LIST"))?;
        let slice = Self::checked_list_slice(&list)?;
        let mut out = Vec::with_capacity(slice.len());
        for ident in slice {
            if ident.uuid == [0u8; uapi::UUID_LEN] {
                continue;
            }
            let (owner_uid, finger, label) = parse_kernel_label(&ident.label);
            out.push(EnrolledPrint {
                id: encode_uuid_hex(&ident.uuid),
                label,
                finger,
                owner_uid,
            });
        }
        Ok(out)
    }

    fn read_checked_info(&self) -> Result<Info, BackendError> {
        let info = self
            .retry_repeatable(|| self.dev.get_info())
            .map_err(|e| e.into_backend_error("IOC_GET_INFO"))?;
        if info.version != uapi::IFACE_VERSION {
            return Err(BackendError::Internal(format!(
                "unsupported /dev/sep-bio version {} (expected {})",
                info.version,
                uapi::IFACE_VERSION
            )));
        }
        Ok(info)
    }
}

impl<D: BioIoctl> BiometricsBackend for SepBioBackend<D> {
    fn status(&self) -> Result<DeviceStatus, BackendError> {
        let info = self.read_checked_info()?;
        let lockout = self
            .retry_repeatable(|| self.dev.lockout_state())
            .map_err(|e| e.into_backend_error("IOC_LOCKOUT_STATE"))?;
        let enrolled_count = if (info.reserved[0] & uapi::INFO_LIVE_COUNT_VALID) != 0 {
            info.reserved[1]
        } else {
            info.enrolled
        };
        Ok(DeviceStatus {
            sensor_present: info.sensor_present != 0,
            enrolled_count,
            locked_out: lockout.locked != 0,
            lockout_after_boot: (lockout.flags & uapi::LOCKOUT_FLAG_AFTER_BOOT) != 0,
            lockout_failed_attempts: (lockout.flags & uapi::LOCKOUT_FLAG_FAILED_ATTEMPTS) != 0,
        })
    }

    fn list_enrolled(&self, uid: u32) -> Result<Vec<EnrolledPrint>, BackendError> {
        validate_uid(uid)?;
        let all = self.read_all_identities()?;
        Ok(all
            .into_iter()
            .filter(|p| p.owner_uid == Some(uid))
            .collect())
    }

    fn enroll(
        &self,
        uid: u32,
        label: &str,
        cancel: &AtomicBool,
        cancel_fd: Option<RawFd>,
        on_started: &mut dyn FnMut(String),
        on_progress: &mut dyn FnMut(EnrollProgress),
    ) -> Result<EnrollDone, BackendError> {
        validate_uid(uid)?;
        validate_label(label)?;

        if cancel.load(Ordering::SeqCst) {
            return Ok(EnrollDone {
                status: "cancelled".to_string(),
                id: String::new(),
            });
        }

        // Capture clocks BEFORE IOC_ENROL_START (item 1).
        let start_boot = self.dev.clock_boottime_ns();
        let start_mono = self.dev.clock_monotonic_ns();
        let start_offset = start_boot.saturating_sub(start_mono);
        let deadline_boot = start_boot.saturating_add(ENROLL_TIMEOUT_NS);

        let info = self.read_checked_info()?;
        if info.sensor_present == 0 {
            return Err(BackendError::NoSensor);
        }
        let live_count = if (info.reserved[0] & uapi::INFO_LIVE_COUNT_VALID) != 0 {
            info.reserved[1]
        } else {
            info.enrolled
        };
        if live_count >= info.capacity {
            return Err(BackendError::CapacityFull);
        }

        let existing = self.list_enrolled(uid)?;
        let finger = choose_finger_slot(&existing, label);
        let tag = read_random_bytes::<4>()?;
        let tag_hex = format!(
            "{:02x}{:02x}{:02x}{:02x}",
            tag[0], tag[1], tag[2], tag[3]
        );
        let kernel_label = format_kernel_enrol_label(uid, finger, label, tag, utc_yyyymmdd())?;

        // Re-check cancel right before starting the sensor (item 7).
        if cancel.load(Ordering::SeqCst) {
            return Ok(EnrollDone {
                status: "cancelled".to_string(),
                id: String::new(),
            });
        }

        let req = WipingEnrolStart(EnrolStart {
            flags: 0,
            account_uid: uid,
            finger,
            reserved: 0,
            label: kernel_label,
        });

        let prepared = match self.dev.prepare_enrol(&req.0) {
            Ok(()) => true,
            Err(DevErrno::Enotty) => false,
            Err(e) => return Err(e.into_backend_error("IOC_PREPARE_ENROL")),
        };

        if let Err(e) = self.dev.enrol_start(&req.0) {
            if prepared {
                let _ = self.cancel_device();
            }
            return Err(e.into_backend_error("IOC_ENROL_START"));
        }

        on_started(tag_hex);
        let mut cancel_guard = CancelOnDrop::new(self);

        // Unified dedup across (progress_percent, stage, stages_total, guidance, retry) (#16).
        let mut last_event: Option<(u32, u32, u32, u32, bool)> = None;
        let mut consecutive_no_progress = false;

        loop {
            if cancel.load(Ordering::SeqCst) {
                let _ = self.cancel_device();
                cancel_guard.disarm();
                return Ok(EnrollDone {
                    status: "cancelled".to_string(),
                    id: String::new(),
                });
            }

            let now_boot = self.dev.clock_boottime_ns();
            let now_mono = self.dev.clock_monotonic_ns();
            if now_boot
                .saturating_sub(now_mono)
                .saturating_sub(start_offset)
                > SLEEP_DRIFT_THRESHOLD_NS
            {
                let _ = self.cancel_device();
                self.dev.invalidate();
                cancel_guard.disarm();
                return Ok(EnrollDone {
                    status: "cancelled".to_string(),
                    id: String::new(),
                });
            }

            if now_boot >= deadline_boot {
                let _ = self.cancel_device();
                cancel_guard.disarm();
                return Ok(EnrollDone {
                    status: "timeout".to_string(),
                    id: String::new(),
                });
            }

            match self.dev.wait_readable(POLL_SLICE_MS, cancel_fd) {
                Ok(PollReady::Timeout) => {
                    consecutive_no_progress = false;
                    continue;
                }
                Ok(PollReady::Cancelled) => {
                    let _ = self.cancel_device();
                    cancel_guard.disarm();
                    return Ok(EnrollDone {
                        status: "cancelled".to_string(),
                        id: String::new(),
                    });
                }
                Ok(PollReady::Disconnected) | Err(DevErrno::Enodev) => {
                    self.dev.invalidate();
                    cancel_guard.disarm();
                    return Ok(EnrollDone {
                        status: "disconnected".to_string(),
                        id: String::new(),
                    });
                }
                Ok(PollReady::Readable) => {}
                Err(e) => return Err(e.into_backend_error("poll(enrol)")),
            }

            let poll = match self.retry_repeatable(|| self.dev.enrol_poll()) {
                Ok(p) => p,
                Err(DevErrno::Enodev) => {
                    self.dev.invalidate();
                    cancel_guard.disarm();
                    return Ok(EnrollDone {
                        status: "disconnected".to_string(),
                        id: String::new(),
                    });
                }
                Err(e) => return Err(e.into_backend_error("IOC_ENROL_POLL")),
            };
            let gname = guidance_name(poll.guidance).to_string();

            match poll.state {
                uapi::STATE_PENDING | uapi::STATE_PROGRESS => {
                    let retry = poll.status == uapi::STATUS_RETRY;
                    let emit_candidate = poll.state == uapi::STATE_PROGRESS
                        || retry
                        || poll.guidance != uapi::GUIDANCE_NONE;
                    if !emit_candidate {
                        if consecutive_no_progress {
                            std::thread::sleep(NO_PROGRESS_POLL_FLOOR);
                        }
                        consecutive_no_progress = true;
                        continue;
                    }
                    let snap = (
                        poll.progress_percent,
                        poll.stage,
                        poll.stages_total,
                        poll.guidance,
                        retry,
                    );
                    if last_event == Some(snap) {
                        std::thread::sleep(NO_PROGRESS_POLL_FLOOR);
                        consecutive_no_progress = true;
                    } else {
                        last_event = Some(snap);
                        consecutive_no_progress = false;
                        on_progress(EnrollProgress {
                            stage: poll.stage,
                            stages_total: poll.stages_total,
                            progress_percent: poll.progress_percent,
                            guidance: gname,
                            retry,
                        });
                    }
                }
                uapi::STATE_DONE => {
                    cancel_guard.disarm();
                    // Post-poll sleep & deadline check BEFORE accepting STATE_DONE (item 1).
                    let post_boot = self.dev.clock_boottime_ns();
                    let post_mono = self.dev.clock_monotonic_ns();
                    if post_boot
                        .saturating_sub(post_mono)
                        .saturating_sub(start_offset)
                        > SLEEP_DRIFT_THRESHOLD_NS
                    {
                        let _ = self.cancel_device();
                        self.dev.invalidate();
                        return Ok(EnrollDone {
                            status: "cancelled".to_string(),
                            id: String::new(),
                        });
                    }
                    if post_boot >= deadline_boot {
                        let _ = self.cancel_device();
                        return Ok(EnrollDone {
                            status: "timeout".to_string(),
                            id: String::new(),
                        });
                    }
                    if poll.uuid == [0u8; uapi::UUID_LEN] {
                        return Ok(EnrollDone {
                            status: "failed".to_string(),
                            id: String::new(),
                        });
                    }
                    return Ok(EnrollDone {
                        status: "completed".to_string(),
                        id: encode_uuid_hex(&poll.uuid),
                    });
                }
                uapi::STATE_FAILED => {
                    cancel_guard.disarm();
                    let status = match poll.status {
                        uapi::STATUS_LOCAL if cancel.load(Ordering::SeqCst) => "cancelled",
                        uapi::STATUS_SENSOR => "disconnected",
                        uapi::STATUS_TOO_MANY => "full",
                        uapi::STATUS_TIMEOUT => "timeout",
                        _ => "failed",
                    };
                    return Ok(EnrollDone {
                        status: status.to_string(),
                        id: String::new(),
                    });
                }
                _ => {
                    // Unknown state: keep `cancel_guard` armed so the kernel session is cancelled.
                    return Ok(EnrollDone {
                        status: "failed".to_string(),
                        id: String::new(),
                    });
                }
            }
        }
    }

    fn verify(
        &self,
        uid: u32,
        cancel: &AtomicBool,
        cancel_fd: Option<RawFd>,
        on_started: &mut dyn FnMut(),
        on_retry: &mut dyn FnMut(String),
    ) -> Result<VerifyDone, BackendError> {
        validate_uid(uid)?;

        if cancel.load(Ordering::SeqCst) {
            return Ok(VerifyDone {
                status: "cancelled".to_string(),
                id: String::new(),
                guidance: "none".to_string(),
                started: false,
            });
        }

        // Capture clocks BEFORE IOC_VERIFY_START (item 1).
        let start_boot = self.dev.clock_boottime_ns();
        let start_mono = self.dev.clock_monotonic_ns();
        let start_offset = start_boot.saturating_sub(start_mono);
        let deadline_boot = start_boot.saturating_add(VERIFY_TIMEOUT_NS);

        let info = self.read_checked_info()?;
        if info.sensor_present == 0 {
            return Err(BackendError::NoSensor);
        }

        // Always require kernel-side per-account verification. Map to Internal
        // so NotAllowed strictly means non-root caller everywhere.
        let verify_account_supported = (info.reserved[0] & uapi::INFO_VERIFY_ACCOUNT) != 0;
        if !verify_account_supported {
            return Err(BackendError::UnsupportedVerifyAccount);
        }

        // #4414 #2: check enrolled prints for `uid` BEFORE touching the sensor.
        let list = self
            .retry_repeatable(|| self.dev.list())
            .map_err(|e| e.into_backend_error("IOC_LIST"))?;
        let slice = Self::checked_list_slice(&list)?;
        let mut allowed_uuids = Vec::new();
        for ident in slice {
            if ident.uuid == [0u8; uapi::UUID_LEN] {
                continue;
            }
            let (owner_uid, _, _) = parse_kernel_label(&ident.label);
            if owner_uid == Some(uid) {
                allowed_uuids.push(ident.uuid);
            }
        }
        if allowed_uuids.is_empty() {
            return Err(BackendError::NotFound);
        }

        // Fail closed when lockout query fails or lockout is active.
        let lo = self
            .retry_repeatable(|| self.dev.lockout_state())
            .map_err(|e| e.into_backend_error("IOC_LOCKOUT_STATE"))?;
        if lo.locked != 0 {
            return Err(BackendError::Lockout);
        }

        // Re-check cancel right before starting the sensor (item 7).
        if cancel.load(Ordering::SeqCst) {
            return Ok(VerifyDone {
                status: "cancelled".to_string(),
                id: String::new(),
                guidance: "none".to_string(),
                started: false,
            });
        }

        let nonce = read_random_bytes::<{ uapi::NONCE_LEN }>()?;
        let req = WipingVerifyStart(VerifyStart {
            flags: uapi::VERIFY_ACCOUNT,
            account_uid: uid,
            nonce,
        });

        self.dev
            .verify_start(&req.0)
            .map_err(|e| e.into_backend_error("IOC_VERIFY_START"))?;

        on_started();
        let mut cancel_guard = CancelOnDrop::new(self);
        let mut last_retry: Option<(u32, u32)> = None;
        let mut consecutive_no_progress = false;

        loop {
            if cancel.load(Ordering::SeqCst) {
                let _ = self.cancel_device();
                cancel_guard.disarm();
                return Ok(VerifyDone {
                    status: "cancelled".to_string(),
                    id: String::new(),
                    guidance: "none".to_string(),
                    started: true,
                });
            }

            let now_boot = self.dev.clock_boottime_ns();
            let now_mono = self.dev.clock_monotonic_ns();
            if now_boot
                .saturating_sub(now_mono)
                .saturating_sub(start_offset)
                > SLEEP_DRIFT_THRESHOLD_NS
            {
                let _ = self.cancel_device();
                self.dev.invalidate();
                cancel_guard.disarm();
                return Ok(VerifyDone {
                    status: "cancelled".to_string(),
                    id: String::new(),
                    guidance: "none".to_string(),
                    started: true,
                });
            }

            if now_boot >= deadline_boot {
                let _ = self.cancel_device();
                cancel_guard.disarm();
                return Ok(VerifyDone {
                    status: "timeout".to_string(),
                    id: String::new(),
                    guidance: "none".to_string(),
                    started: true,
                });
            }

            match self.dev.wait_readable(POLL_SLICE_MS, cancel_fd) {
                Ok(PollReady::Timeout) => {
                    consecutive_no_progress = false;
                    continue;
                }
                Ok(PollReady::Cancelled) => {
                    let _ = self.cancel_device();
                    cancel_guard.disarm();
                    return Ok(VerifyDone {
                        status: "cancelled".to_string(),
                        id: String::new(),
                        guidance: "none".to_string(),
                        started: true,
                    });
                }
                Ok(PollReady::Disconnected) | Err(DevErrno::Enodev) => {
                    self.dev.invalidate();
                    cancel_guard.disarm();
                    return Ok(VerifyDone {
                        status: "disconnected".to_string(),
                        id: String::new(),
                        guidance: "none".to_string(),
                        started: true,
                    });
                }
                Ok(PollReady::Readable) => {}
                Err(e) => return Err(e.into_backend_error("poll(verify)")),
            }

            // `poll` is wrapped in `WipingVerifyPoll` so `token` and `uuid`
            // are unconditionally wiped on drop and never logged or emitted.
            let poll = match self.retry_repeatable(|| self.dev.verify_poll()) {
                Ok(p) => p,
                Err(DevErrno::Enodev) => {
                    self.dev.invalidate();
                    cancel_guard.disarm();
                    return Ok(VerifyDone {
                        status: "disconnected".to_string(),
                        id: String::new(),
                        guidance: "none".to_string(),
                        started: true,
                    });
                }
                Err(e) => return Err(e.into_backend_error("IOC_VERIFY_POLL")),
            };
            let gname = guidance_name(poll.0.guidance).to_string();

            match poll.0.state {
                uapi::STATE_PENDING | uapi::STATE_PROGRESS => {
                    if poll.0.status == uapi::STATUS_RETRY
                        || poll.0.guidance != uapi::GUIDANCE_NONE
                    {
                        let snap = (poll.0.status, poll.0.guidance);
                        if last_retry == Some(snap) {
                            std::thread::sleep(NO_PROGRESS_POLL_FLOOR);
                            consecutive_no_progress = true;
                        } else {
                            last_retry = Some(snap);
                            consecutive_no_progress = false;
                            on_retry(gname);
                        }
                    } else {
                        if consecutive_no_progress {
                            std::thread::sleep(NO_PROGRESS_POLL_FLOOR);
                        }
                        consecutive_no_progress = true;
                    }
                    continue;
                }
                uapi::STATE_DONE => {
                    cancel_guard.disarm();
                    // Post-poll sleep & deadline check BEFORE accepting STATE_DONE (item 1).
                    let post_boot = self.dev.clock_boottime_ns();
                    let post_mono = self.dev.clock_monotonic_ns();
                    if post_boot
                        .saturating_sub(post_mono)
                        .saturating_sub(start_offset)
                        > SLEEP_DRIFT_THRESHOLD_NS
                    {
                        let _ = self.cancel_device();
                        self.dev.invalidate();
                        return Ok(VerifyDone {
                            status: "cancelled".to_string(),
                            id: String::new(),
                            guidance: "none".to_string(),
                            started: true,
                        });
                    }
                    if post_boot >= deadline_boot {
                        let _ = self.cancel_device();
                        return Ok(VerifyDone {
                            status: "timeout".to_string(),
                            id: String::new(),
                            guidance: "none".to_string(),
                            started: true,
                        });
                    }

                    // Clean match and clean no_match both require status == 0 (item 8).
                    return match poll.0.result {
                        uapi::MATCH_MATCH if poll.0.status == 0 => {
                            let valid_uuid = poll.0.uuid != [0u8; uapi::UUID_LEN];
                            let valid_token = poll.0.token != [0u8; uapi::TOKEN_LEN];
                            if valid_uuid && valid_token {
                                if allowed_uuids.contains(&poll.0.uuid) {
                                    Ok(VerifyDone {
                                        status: "matched".to_string(),
                                        id: encode_uuid_hex(&poll.0.uuid),
                                        guidance: gname,
                                        started: true,
                                    })
                                } else {
                                    Ok(VerifyDone {
                                        status: "no_match".to_string(),
                                        id: String::new(),
                                        guidance: gname,
                                        started: true,
                                    })
                                }
                            } else {
                                Ok(VerifyDone {
                                    status: "failed".to_string(),
                                    id: String::new(),
                                    guidance: gname,
                                    started: true,
                                })
                            }
                        }
                        uapi::MATCH_NO_MATCH if poll.0.status == 0 => Ok(VerifyDone {
                            status: "no_match".to_string(),
                            id: String::new(),
                            guidance: gname,
                            started: true,
                        }),
                        _ => Ok(VerifyDone {
                            status: "failed".to_string(),
                            id: String::new(),
                            guidance: gname,
                            started: true,
                        }),
                    };
                }
                uapi::STATE_FAILED => {
                    cancel_guard.disarm();
                    if poll.0.status == uapi::STATUS_RETRY {
                        on_retry(gname.clone());
                        return Ok(VerifyDone {
                            status: "failed".to_string(),
                            id: String::new(),
                            guidance: gname,
                            started: true,
                        });
                    }
                    let status = match poll.0.status {
                        uapi::STATUS_LOCKOUT => "locked_out",
                        uapi::STATUS_TIMEOUT => "timeout",
                        uapi::STATUS_SENSOR => "disconnected",
                        uapi::STATUS_LOCAL if cancel.load(Ordering::SeqCst) => "cancelled",
                        _ => "failed",
                    };
                    return Ok(VerifyDone {
                        status: status.to_string(),
                        id: String::new(),
                        guidance: gname,
                        started: true,
                    });
                }
                _ => {
                    // Unknown state: keep `cancel_guard` armed so the kernel session is cancelled.
                    return Ok(VerifyDone {
                        status: "failed".to_string(),
                        id: String::new(),
                        guidance: gname,
                        started: true,
                    });
                }
            }
        }
    }

    fn cancel(&self) -> Result<(), BackendError> {
        self.cancel_device()
    }

    fn delete(&self, uid: u32, id_hex: &str) -> Result<(), BackendError> {
        validate_uid(uid)?;
        let uuid = decode_uuid_hex(id_hex)?;
        let normalized = encode_uuid_hex(&uuid);

        let owned = self.list_enrolled(uid)?;
        if !owned.iter().any(|p| p.id == normalized) {
            return Err(BackendError::NotFound);
        }

        self.dev
            .delete(&Delete { uuid })
            .map_err(|e| e.into_backend_error("IOC_DELETE"))
    }

    fn delete_all(&self, uid: u32) -> Result<u32, BackendError> {
        validate_uid(uid)?;
        let owned = self.list_enrolled(uid)?;
        let mut deleted = 0u32;
        for print in owned {
            let uuid = decode_uuid_hex(&print.id)?;
            self.dev
                .delete(&Delete { uuid })
                .map_err(|e| e.into_backend_error("IOC_DELETE"))?;
            deleted = deleted.saturating_add(1);
        }
        Ok(deleted)
    }

    fn cleanup_aborted_enroll(&self, uid: u32, tag_hex: &str) -> Result<bool, BackendError> {
        validate_uid(uid)?;
        let list = self
            .retry_cleanup(|| self.dev.list())
            .map_err(|e| e.into_backend_error("IOC_LIST"))?;
        let slice = Self::checked_list_slice(&list)?;
        let mut deleted = false;
        for ident in slice {
            if ident.uuid == [0u8; uapi::UUID_LEN] {
                continue;
            }
            let (owner_uid, _, tag, _) = parse_kernel_label_with_tag(&ident.label);
            if owner_uid == Some(uid) && tag.as_deref() == Some(tag_hex) {
                self.retry_cleanup(|| self.dev.delete(&Delete { uuid: ident.uuid }))
                    .map_err(|e| e.into_backend_error("IOC_DELETE"))?;
                deleted = true;
            }
        }
        Ok(deleted)
    }

    fn invalidate(&self) {
        self.dev.invalidate();
    }
}

// ============================================================================
// Deterministic MockBiometricsBackend (strictly gated behind `feature = "mock"`)
// ============================================================================

#[cfg(feature = "mock")]
pub mod mock {
    use std::collections::VecDeque;
    use std::sync::{Arc, Mutex};
    use std::thread;
    use std::time::{Duration, Instant};

    use super::*;

    pub const MOCK_LOCKOUT_THRESHOLD: u32 = 5;
    const MOCK_CAPACITY: u32 = 3;

    #[derive(Clone, Debug, PartialEq, Eq)]
    pub enum MockVerifyOutcome {
        Match(Option<String>),
        NoMatch,
        RetryThen {
            guidance: String,
            next: Box<MockVerifyOutcome>,
        },
        Lockout,
        Timeout,
        Disconnected,
        Failed,
        SlowWaitMs(u64),
        Panic,
    }

    #[derive(Clone, Debug, PartialEq, Eq)]
    pub enum MockEnrollOutcome {
        Success,
        DuplicateRetries,
        FailAtStage(u32),
        DisconnectAtStage(u32),
        Timeout,
        SlowWaitMs(u64),
        Panic,
    }

    type Hook = Arc<dyn Fn() + Send + Sync>;

    struct MockState {
        device_available: bool,
        status_ebusy: bool,
        builtin_present: bool,
        external_present: bool,
        capacity: u32,
        enroll_stages: u32,
        next_id: u64,
        enrolled: Vec<EnrolledPrint>,
        locked_out: bool,
        failures: u32,
        after_boot: bool,
        failed_attempts_lockout: bool,
        verify_queue: VecDeque<MockVerifyOutcome>,
        enroll_queue: VecDeque<MockEnrollOutcome>,
        verify_start_calls: u32,
        enroll_start_calls: u32,
        cancel_calls: u32,
        invalidate_calls: u32,
        events: Vec<&'static str>,
        fail_next_cancel: bool,
        fail_next_cleanup: Option<BackendError>,
        verify_account_unsupported: bool,
        short_op_hook: Option<Hook>,
        cleanup_hook: Option<Hook>,
    }

    #[derive(Clone)]
    pub struct MockBiometricsBackend {
        state: Arc<Mutex<MockState>>,
    }

    impl MockBiometricsBackend {
        pub fn new() -> Self {
            Self {
                state: Arc::new(Mutex::new(MockState {
                    device_available: true,
                    status_ebusy: false,
                    builtin_present: true,
                    external_present: false,
                    capacity: MOCK_CAPACITY,
                    enroll_stages: 4,
                    next_id: 1,
                    enrolled: Vec::new(),
                    locked_out: false,
                    failures: 0,
                    after_boot: false,
                    failed_attempts_lockout: false,
                    verify_queue: VecDeque::new(),
                    enroll_queue: VecDeque::new(),
                    verify_start_calls: 0,
                    enroll_start_calls: 0,
                    cancel_calls: 0,
                    invalidate_calls: 0,
                    events: Vec::new(),
                    fail_next_cancel: false,
                    fail_next_cleanup: None,
                    verify_account_unsupported: false,
                    short_op_hook: None,
                    cleanup_hook: None,
                })),
            }
        }

        pub fn set_device_available(&self, available: bool) {
            self.state.lock().unwrap().device_available = available;
        }

        pub fn set_status_ebusy(&self, busy: bool) {
            self.state.lock().unwrap().status_ebusy = busy;
        }

        pub fn set_verify_account_unsupported(&self, unsupported: bool) {
            self.state.lock().unwrap().verify_account_unsupported = unsupported;
        }

        pub fn fail_next_cleanup(&self, err: BackendError) {
            self.state.lock().unwrap().fail_next_cleanup = Some(err);
        }

        pub fn set_short_op_hook(&self, hook: Option<Hook>) {
            self.state.lock().unwrap().short_op_hook = hook;
        }

        pub fn set_cleanup_hook(&self, hook: Option<Hook>) {
            self.state.lock().unwrap().cleanup_hook = hook;
        }

        pub fn push_verify_outcome(&self, outcome: MockVerifyOutcome) {
            self.state.lock().unwrap().verify_queue.push_back(outcome);
        }

        pub fn push_enroll_outcome(&self, outcome: MockEnrollOutcome) {
            self.state.lock().unwrap().enroll_queue.push_back(outcome);
        }

        pub fn verify_start_calls(&self) -> u32 {
            self.state.lock().unwrap().verify_start_calls
        }

        pub fn enroll_start_calls(&self) -> u32 {
            self.state.lock().unwrap().enroll_start_calls
        }

        pub fn cancel_calls(&self) -> u32 {
            self.state.lock().unwrap().cancel_calls
        }

        pub fn invalidate_calls(&self) -> u32 {
            self.state.lock().unwrap().invalidate_calls
        }

        pub fn events(&self) -> Vec<&'static str> {
            self.state.lock().unwrap().events.clone()
        }

        pub fn fail_next_cancel(&self) {
            self.state.lock().unwrap().fail_next_cancel = true;
        }

        fn wait_ms_interruptible(ms: u64, cancel: &AtomicBool, cancel_fd: Option<RawFd>) -> bool {
            let deadline = Instant::now() + Duration::from_millis(ms);
            while Instant::now() < deadline {
                if cancel.load(Ordering::SeqCst) {
                    return true;
                }
                let rem_ms = deadline
                    .saturating_duration_since(Instant::now())
                    .as_millis()
                    .clamp(1, 50) as i32;
                if let Some(fd) = cancel_fd {
                    let mut pfd = libc::pollfd {
                        fd,
                        events: libc::POLLIN,
                        revents: 0,
                    };
                    // SAFETY: valid single pollfd on cancel pipe read end.
                    let rc = unsafe { libc::poll(&mut pfd, 1, rem_ms) };
                    if rc > 0 && pfd.revents != 0 {
                        return true;
                    }
                } else {
                    thread::sleep(Duration::from_millis(rem_ms as u64));
                }
            }
            cancel.load(Ordering::SeqCst)
        }
    }

    impl Default for MockBiometricsBackend {
        fn default() -> Self {
            Self::new()
        }
    }

    impl BiometricsBackend for MockBiometricsBackend {
        fn status(&self) -> Result<DeviceStatus, BackendError> {
            let st = self.state.lock().unwrap();
            if !st.device_available {
                return Err(BackendError::NoSensor);
            }
            if st.status_ebusy {
                return Err(BackendError::Busy);
            }
            Ok(DeviceStatus {
                sensor_present: st.builtin_present || st.external_present,
                enrolled_count: st.enrolled.len() as u32,
                locked_out: st.locked_out,
                lockout_after_boot: st.after_boot,
                lockout_failed_attempts: st.failed_attempts_lockout,
            })
        }

        fn list_enrolled(&self, uid: u32) -> Result<Vec<EnrolledPrint>, BackendError> {
            validate_uid(uid)?;
            let hook = self.state.lock().unwrap().short_op_hook.clone();
            if let Some(h) = hook {
                h();
            }
            let st = self.state.lock().unwrap();
            if !st.device_available {
                return Err(BackendError::NoSensor);
            }
            Ok(st
                .enrolled
                .iter()
                .filter(|p| p.owner_uid == Some(uid))
                .cloned()
                .collect())
        }

        fn enroll(
            &self,
            uid: u32,
            label: &str,
            cancel: &AtomicBool,
            cancel_fd: Option<RawFd>,
            on_started: &mut dyn FnMut(String),
            on_progress: &mut dyn FnMut(EnrollProgress),
        ) -> Result<EnrollDone, BackendError> {
            validate_uid(uid)?;
            validate_label(label)?;
            if cancel.load(Ordering::SeqCst) {
                return Ok(EnrollDone {
                    status: "cancelled".to_string(),
                    id: String::new(),
                });
            }

            let (finger, stages, outcome, id_hex) = {
                let mut st = self.state.lock().unwrap();
                if !st.device_available || !(st.builtin_present || st.external_present) {
                    return Err(BackendError::NoSensor);
                }
                if st.enrolled.len() as u32 >= st.capacity {
                    return Err(BackendError::CapacityFull);
                }
                let existing: Vec<EnrolledPrint> = st
                    .enrolled
                    .iter()
                    .filter(|p| p.owner_uid == Some(uid))
                    .cloned()
                    .collect();
                let finger = choose_finger_slot(&existing, label);
                let outcome = st
                    .enroll_queue
                    .pop_front()
                    .unwrap_or(MockEnrollOutcome::Success);
                st.enroll_start_calls += 1;
                let id_num = st.next_id;
                st.next_id += 1;
                let id_hex = format!("{id_num:032x}");
                (finger, st.enroll_stages, outcome, id_hex)
            };

            on_started(id_hex.clone());

            match outcome {
                MockEnrollOutcome::Panic => panic!("injected mock enroll panic"),
                MockEnrollOutcome::Timeout => {
                    return Ok(EnrollDone {
                        status: "timeout".to_string(),
                        id: String::new(),
                    });
                }
                MockEnrollOutcome::SlowWaitMs(ms) => {
                    if Self::wait_ms_interruptible(ms, cancel, cancel_fd) {
                        return Ok(EnrollDone {
                            status: "cancelled".to_string(),
                            id: String::new(),
                        });
                    }
                }
                MockEnrollOutcome::DuplicateRetries => {
                    on_progress(EnrollProgress {
                        stage: 0,
                        stages_total: stages,
                        progress_percent: 0,
                        guidance: "center".to_string(),
                        retry: true,
                    });
                }
                _ => {}
            }

            for stage in 1..=stages {
                if cancel.load(Ordering::SeqCst) {
                    return Ok(EnrollDone {
                        status: "cancelled".to_string(),
                        id: String::new(),
                    });
                }
                match outcome {
                    MockEnrollOutcome::FailAtStage(s) if s == stage => {
                        return Ok(EnrollDone {
                            status: "failed".to_string(),
                            id: String::new(),
                        });
                    }
                    MockEnrollOutcome::DisconnectAtStage(s) if s == stage => {
                        return Ok(EnrollDone {
                            status: "disconnected".to_string(),
                            id: String::new(),
                        });
                    }
                    _ => {
                        let pct = ((stage * 100) / stages).min(100);
                        on_progress(EnrollProgress {
                            stage,
                            stages_total: stages,
                            progress_percent: pct,
                            guidance: if stage < stages {
                                "lift-and-move".to_string()
                            } else {
                                "none".to_string()
                            },
                            retry: false,
                        });
                    }
                }
            }

            {
                let mut st = self.state.lock().unwrap();
                st.enrolled.push(EnrolledPrint {
                    id: id_hex.clone(),
                    label: label.to_string(),
                    finger,
                    owner_uid: Some(uid),
                });
            }
            Ok(EnrollDone {
                status: "completed".to_string(),
                id: id_hex,
            })
        }

        fn verify(
            &self,
            uid: u32,
            cancel: &AtomicBool,
            cancel_fd: Option<RawFd>,
            on_started: &mut dyn FnMut(),
            on_retry: &mut dyn FnMut(String),
        ) -> Result<VerifyDone, BackendError> {
            validate_uid(uid)?;
            if cancel.load(Ordering::SeqCst) {
                return Ok(VerifyDone {
                    status: "cancelled".to_string(),
                    id: String::new(),
                    guidance: "none".to_string(),
                    started: false,
                });
            }

            let mut outcome = {
                let mut st = self.state.lock().unwrap();
                if !st.device_available || !(st.builtin_present || st.external_present) {
                    return Err(BackendError::NoSensor);
                }
                if st.verify_account_unsupported {
                    return Err(BackendError::UnsupportedVerifyAccount);
                }
                if !st.enrolled.iter().any(|p| p.owner_uid == Some(uid)) {
                    return Err(BackendError::NotFound);
                }
                if st.locked_out {
                    return Err(BackendError::Lockout);
                }
                st.verify_start_calls += 1;
                st.verify_queue
                    .pop_front()
                    .unwrap_or(MockVerifyOutcome::Match(None))
            };

            on_started();

            loop {
                match outcome {
                    MockVerifyOutcome::RetryThen { guidance, next } => {
                        on_retry(guidance);
                        if cancel.load(Ordering::SeqCst) {
                            return Ok(VerifyDone {
                                status: "cancelled".to_string(),
                                id: String::new(),
                                guidance: "none".to_string(),
                                started: true,
                            });
                        }
                        outcome = *next;
                    }
                    MockVerifyOutcome::SlowWaitMs(ms) => {
                        if Self::wait_ms_interruptible(ms, cancel, cancel_fd) {
                            return Ok(VerifyDone {
                                status: "cancelled".to_string(),
                                id: String::new(),
                                guidance: "none".to_string(),
                                started: true,
                            });
                        }
                        outcome = MockVerifyOutcome::Match(None);
                    }
                    MockVerifyOutcome::Panic => panic!("injected mock verify panic"),
                    other => {
                        outcome = other;
                        break;
                    }
                }
            }

            if cancel.load(Ordering::SeqCst) {
                return Ok(VerifyDone {
                    status: "cancelled".to_string(),
                    id: String::new(),
                    guidance: "none".to_string(),
                    started: true,
                });
            }

            let mut st = self.state.lock().unwrap();
            let done = match outcome {
                MockVerifyOutcome::Match(explicit_id) => {
                    let id = explicit_id.unwrap_or_else(|| {
                        st.enrolled
                            .iter()
                            .find(|p| p.owner_uid == Some(uid))
                            .map(|p| p.id.clone())
                            .unwrap_or_default()
                    });
                    st.failures = 0;
                    VerifyDone {
                        status: "matched".to_string(),
                        id,
                        guidance: "none".to_string(),
                        started: true,
                    }
                }
                MockVerifyOutcome::NoMatch => {
                    st.failures += 1;
                    if st.failures >= MOCK_LOCKOUT_THRESHOLD {
                        st.locked_out = true;
                        st.failed_attempts_lockout = true;
                        VerifyDone {
                            status: "locked_out".to_string(),
                            id: String::new(),
                            guidance: "none".to_string(),
                            started: true,
                        }
                    } else {
                        VerifyDone {
                            status: "no_match".to_string(),
                            id: String::new(),
                            guidance: "none".to_string(),
                            started: true,
                        }
                    }
                }
                MockVerifyOutcome::Lockout => {
                    st.locked_out = true;
                    st.failed_attempts_lockout = true;
                    st.failures = MOCK_LOCKOUT_THRESHOLD;
                    VerifyDone {
                        status: "locked_out".to_string(),
                        id: String::new(),
                        guidance: "none".to_string(),
                        started: true,
                    }
                }
                MockVerifyOutcome::Timeout => VerifyDone {
                    status: "timeout".to_string(),
                    id: String::new(),
                    guidance: "none".to_string(),
                    started: true,
                },
                MockVerifyOutcome::Disconnected => VerifyDone {
                    status: "disconnected".to_string(),
                    id: String::new(),
                    guidance: "none".to_string(),
                    started: true,
                },
                _ => VerifyDone {
                    status: "failed".to_string(),
                    id: String::new(),
                    guidance: "none".to_string(),
                    started: true,
                },
            };
            Ok(done)
        }

        fn cancel(&self) -> Result<(), BackendError> {
            let mut st = self.state.lock().unwrap();
            st.cancel_calls += 1;
            st.events.push("cancel");
            if st.fail_next_cancel {
                st.fail_next_cancel = false;
                st.invalidate_calls += 1;
                st.events.push("invalidate");
                return Err(BackendError::Internal("IOC_CANCEL: EIO".into()));
            }
            Ok(())
        }

        fn delete(&self, uid: u32, id_hex: &str) -> Result<(), BackendError> {
            validate_uid(uid)?;
            let uuid = decode_uuid_hex(id_hex)?;
            let normalized = encode_uuid_hex(&uuid);
            let hook = self.state.lock().unwrap().short_op_hook.clone();
            if let Some(h) = hook {
                h();
            }
            let mut st = self.state.lock().unwrap();
            if !st.device_available {
                return Err(BackendError::NoSensor);
            }
            let before = st.enrolled.len();
            st.enrolled
                .retain(|p| !(p.owner_uid == Some(uid) && p.id == normalized));
            if st.enrolled.len() == before {
                return Err(BackendError::NotFound);
            }
            Ok(())
        }

        fn delete_all(&self, uid: u32) -> Result<u32, BackendError> {
            validate_uid(uid)?;
            let hook = self.state.lock().unwrap().short_op_hook.clone();
            if let Some(h) = hook {
                h();
            }
            let mut st = self.state.lock().unwrap();
            if !st.device_available {
                return Err(BackendError::NoSensor);
            }
            let before = st.enrolled.len();
            st.enrolled.retain(|p| p.owner_uid != Some(uid));
            Ok((before - st.enrolled.len()) as u32)
        }

        fn cleanup_aborted_enroll(&self, uid: u32, tag: &str) -> Result<bool, BackendError> {
            validate_uid(uid)?;
            let hook = self.state.lock().unwrap().cleanup_hook.clone();
            if let Some(h) = hook {
                h();
            }
            let mut st = self.state.lock().unwrap();
            if let Some(err) = st.fail_next_cleanup.take() {
                return Err(err);
            }
            let before = st.enrolled.len();
            st.enrolled
                .retain(|p| !(p.owner_uid == Some(uid) && p.id == tag));
            Ok(st.enrolled.len() < before)
        }

        fn invalidate(&self) {
            let mut st = self.state.lock().unwrap();
            st.invalidate_calls += 1;
            st.events.push("invalidate");
        }
    }
}

// ============================================================================
// Unit tests exercising SepBioBackend directly against an in-memory v5 ioctl
// state machine (runs under BOTH `--no-default-features` AND `--features mock`)
// ============================================================================

#[cfg(test)]
mod tests {
    use std::collections::VecDeque;
    use std::time::Instant;

    use super::*;
    use crate::uapi::Identity;

    struct FakeSepBioDev {
        state: Mutex<FakeBioState>,
    }

    struct FakeBioState {
        device_present: bool,
        sensor_present: bool,
        verify_account: bool,
        store_writable: bool,
        identities: Vec<Identity>,
        lockout: Lockout,
        info_errs: VecDeque<DevErrno>,
        list_errs: VecDeque<DevErrno>,
        delete_errs: VecDeque<DevErrno>,
        enrol_poll_errs: VecDeque<DevErrno>,
        verify_poll_errs: VecDeque<DevErrno>,
        cancel_errs: VecDeque<DevErrno>,
        enrol_polls: VecDeque<EnrolPoll>,
        verify_polls: VecDeque<VerifyPoll>,
        verify_start_calls: u32,
        enrol_start_calls: u32,
        cancel_count: u32,
        invalidate_count: u32,
        events: Vec<&'static str>,
        boottime_ns: u64,
        monotonic_ns: u64,
        /// Optional clock advance injected during `wait_readable`.
        wait_clock_steps: VecDeque<(u64, u64)>,
        /// Optional clock advance injected during `verify_poll` / `enrol_poll`
        /// (exercises post-poll sleep & deadline checks on `STATE_DONE`, item 1).
        poll_clock_steps: VecDeque<(u64, u64)>,
    }

    impl FakeSepBioDev {
        fn new() -> Self {
            Self {
                state: Mutex::new(FakeBioState {
                    device_present: true,
                    sensor_present: true,
                    verify_account: true,
                    store_writable: true,
                    identities: Vec::new(),
                    lockout: Lockout::default(),
                    info_errs: VecDeque::new(),
                    list_errs: VecDeque::new(),
                    delete_errs: VecDeque::new(),
                    enrol_poll_errs: VecDeque::new(),
                    verify_poll_errs: VecDeque::new(),
                    cancel_errs: VecDeque::new(),
                    enrol_polls: VecDeque::new(),
                    verify_polls: VecDeque::new(),
                    verify_start_calls: 0,
                    enrol_start_calls: 0,
                    cancel_count: 0,
                    invalidate_count: 0,
                    events: Vec::new(),
                    boottime_ns: 10_000_000_000,
                    monotonic_ns: 10_000_000_000,
                    wait_clock_steps: VecDeque::new(),
                    poll_clock_steps: VecDeque::new(),
                }),
            }
        }
    }

    impl BioIoctl for FakeSepBioDev {
        fn get_info(&self) -> Result<Info, DevErrno> {
            let mut st = self.state.lock().unwrap();
            if let Some(err) = st.info_errs.pop_front() {
                return Err(err);
            }
            if !st.device_present {
                return Err(DevErrno::Enodev);
            }
            let mut flags = uapi::INFO_LIVE_COUNT_VALID;
            if st.verify_account {
                flags |= uapi::INFO_VERIFY_ACCOUNT;
            }
            Ok(Info {
                version: uapi::IFACE_VERSION,
                sensor_present: u32::from(st.sensor_present),
                enrolled: st.identities.len() as u32,
                capacity: 3,
                enroll_stages: 36,
                reserved: [flags, st.identities.len() as u32, 0],
            })
        }

        fn list(&self) -> Result<Box<List>, DevErrno> {
            let mut st = self.state.lock().unwrap();
            if let Some(err) = st.list_errs.pop_front() {
                return Err(err);
            }
            if !st.device_present {
                return Err(DevErrno::Enodev);
            }
            let mut out = Box::new(List::default());
            for ident in &st.identities {
                let idx = out.count as usize;
                if idx >= uapi::MAX_IDENTITIES {
                    break;
                }
                out.id[idx] = *ident;
                out.count += 1;
            }
            Ok(out)
        }

        fn prepare_enrol(&self, _req: &EnrolStart) -> Result<(), DevErrno> {
            let st = self.state.lock().unwrap();
            if !st.device_present || !st.sensor_present {
                return Err(DevErrno::Enodev);
            }
            if !st.store_writable {
                return Err(DevErrno::Erofs);
            }
            Ok(())
        }

        fn enrol_start(&self, req: &EnrolStart) -> Result<(), DevErrno> {
            let mut st = self.state.lock().unwrap();
            if !st.device_present || !st.sensor_present {
                return Err(DevErrno::Enodev);
            }
            if !st.store_writable {
                return Err(DevErrno::Erofs);
            }
            if st.identities.len() >= 3 {
                return Err(DevErrno::Enospc);
            }
            st.enrol_start_calls += 1;
            let uuid = [0x10 + st.identities.len() as u8; uapi::UUID_LEN];
            st.identities.push(Identity {
                uuid,
                label: req.label,
            });
            if st.enrol_polls.is_empty() {
                st.enrol_polls.push_back(EnrolPoll {
                    state: uapi::STATE_DONE,
                    stage: 36,
                    stages_total: 36,
                    status: 0,
                    uuid,
                    guidance: uapi::GUIDANCE_NONE,
                    progress_percent: 100,
                });
            }
            Ok(())
        }

        fn enrol_poll(&self) -> Result<EnrolPoll, DevErrno> {
            let mut st = self.state.lock().unwrap();
            if let Some(err) = st.enrol_poll_errs.pop_front() {
                return Err(err);
            }
            if let Some((boot, mono)) = st.poll_clock_steps.pop_front() {
                st.boottime_ns = boot;
                st.monotonic_ns = mono;
            }
            Ok(st.enrol_polls.pop_front().unwrap_or(EnrolPoll {
                state: uapi::STATE_FAILED,
                status: uapi::STATUS_LOCAL,
                ..EnrolPoll::default()
            }))
        }

        fn verify_start(&self, req: &VerifyStart) -> Result<(), DevErrno> {
            let mut st = self.state.lock().unwrap();
            if !st.device_present || !st.sensor_present {
                return Err(DevErrno::Enodev);
            }
            assert_eq!(req.flags, uapi::VERIFY_ACCOUNT);
            assert!(req.nonce.iter().any(|&b| b != 0));
            st.verify_start_calls += 1;
            Ok(())
        }

        fn verify_poll(&self) -> Result<WipingVerifyPoll, DevErrno> {
            let mut st = self.state.lock().unwrap();
            if let Some(err) = st.verify_poll_errs.pop_front() {
                return Err(err);
            }
            if let Some((boot, mono)) = st.poll_clock_steps.pop_front() {
                st.boottime_ns = boot;
                st.monotonic_ns = mono;
            }
            let poll = st.verify_polls.pop_front().unwrap_or(VerifyPoll {
                state: uapi::STATE_FAILED,
                result: uapi::MATCH_NOT_COMPARED,
                status: uapi::STATUS_LOCAL,
                ..VerifyPoll::default()
            });
            Ok(WipingVerifyPoll(poll))
        }

        fn cancel(&self) -> Result<(), DevErrno> {
            let mut st = self.state.lock().unwrap();
            st.cancel_count += 1;
            st.events.push("cancel");
            if let Some(err) = st.cancel_errs.pop_front() {
                return Err(err);
            }
            Ok(())
        }

        fn delete(&self, req: &Delete) -> Result<(), DevErrno> {
            let mut st = self.state.lock().unwrap();
            if let Some(err) = st.delete_errs.pop_front() {
                return Err(err);
            }
            if !st.store_writable {
                return Err(DevErrno::Erofs);
            }
            st.identities.retain(|i| i.uuid != req.uuid);
            Ok(())
        }

        fn lockout_state(&self) -> Result<Lockout, DevErrno> {
            Ok(self.state.lock().unwrap().lockout)
        }

        fn wait_readable(
            &self,
            _timeout_ms: i32,
            _cancel_fd: Option<RawFd>,
        ) -> Result<PollReady, DevErrno> {
            let mut st = self.state.lock().unwrap();
            if let Some((boot, mono)) = st.wait_clock_steps.pop_front() {
                st.boottime_ns = boot;
                st.monotonic_ns = mono;
            }
            Ok(PollReady::Readable)
        }

        fn invalidate(&self) {
            let mut st = self.state.lock().unwrap();
            st.invalidate_count += 1;
            st.events.push("invalidate");
        }

        fn clock_boottime_ns(&self) -> u64 {
            self.state.lock().unwrap().boottime_ns
        }

        fn clock_monotonic_ns(&self) -> u64 {
            self.state.lock().unwrap().monotonic_ns
        }
    }

    fn make_id(uuid: u8, text: &str) -> Identity {
        let mut id = Identity {
            uuid: [uuid; uapi::UUID_LEN],
            ..Identity::default()
        };
        id.label[..text.len()].copy_from_slice(text.as_bytes());
        id
    }

    // Item 1: Post-poll sleep drift & deadline checks override STATE_DONE match/completed.
    #[test]
    fn item1_post_poll_sleep_and_deadline_override_state_done() {
        // 1a. Verify STATE_DONE + MATCH_MATCH arrives after sleep -> "cancelled" (NEVER "matched").
        let fake = FakeSepBioDev::new();
        {
            let mut st = fake.state.lock().unwrap();
            st.identities
                .push(make_id(0xAA, "FP1-20261222-7-aabbccdd-1000:Alice"));
            st.verify_polls.push_back(VerifyPoll {
                state: uapi::STATE_DONE,
                result: uapi::MATCH_MATCH,
                status: 0,
                guidance: uapi::GUIDANCE_NONE,
                uuid: [0xAA; uapi::UUID_LEN],
                token: [0x55; uapi::TOKEN_LEN],
                deadline_ns: 0,
            });
            // Clock jumps +5s on boottime only DURING verify_poll!
            st.poll_clock_steps
                .push_back((15_000_000_000, 10_000_000_000));
        }
        let backend = SepBioBackend::with_dev(fake);
        let done = backend
            .verify(1000, &AtomicBool::new(false), None, &mut || {}, &mut |_| {})
            .unwrap();
        assert_eq!(done.status, "cancelled");
        assert!(done.id.is_empty());
        assert_eq!(
            backend.dev.state.lock().unwrap().events,
            vec!["cancel", "invalidate"],
            "cancel MUST run before invalidate on sleep drift"
        );

        // 1b. Verify STATE_DONE + MATCH_MATCH arrives past 30s CLOCK_BOOTTIME deadline -> "timeout".
        let fake2 = FakeSepBioDev::new();
        {
            let mut st = fake2.state.lock().unwrap();
            st.identities
                .push(make_id(0xAA, "FP1-20261222-7-aabbccdd-1000:Alice"));
            st.verify_polls.push_back(VerifyPoll {
                state: uapi::STATE_DONE,
                result: uapi::MATCH_MATCH,
                status: 0,
                guidance: uapi::GUIDANCE_NONE,
                uuid: [0xAA; uapi::UUID_LEN],
                token: [0x55; uapi::TOKEN_LEN],
                deadline_ns: 0,
            });
            st.poll_clock_steps.push_back((
                10_000_000_000 + VERIFY_TIMEOUT_NS,
                10_000_000_000 + VERIFY_TIMEOUT_NS,
            ));
        }
        let backend2 = SepBioBackend::with_dev(fake2);
        let done2 = backend2
            .verify(1000, &AtomicBool::new(false), None, &mut || {}, &mut |_| {})
            .unwrap();
        assert_eq!(done2.status, "timeout");
        assert!(done2.id.is_empty());

        // 1c. Enroll STATE_DONE arrives past 120s deadline -> "timeout" AND cleanup deletes leftover!
        let fake3 = FakeSepBioDev::new();
        {
            let mut st = fake3.state.lock().unwrap();
            st.poll_clock_steps.push_back((
                10_000_000_000 + ENROLL_TIMEOUT_NS,
                10_000_000_000 + ENROLL_TIMEOUT_NS,
            ));
        }
        let backend3 = SepBioBackend::with_dev(fake3);
        let mut started_tag = None;
        let done3 = backend3
            .enroll(
                1000,
                "LateIndex",
                &AtomicBool::new(false),
                None,
                &mut |t| started_tag = Some(t),
                &mut |_| {},
            )
            .unwrap();
        assert_eq!(done3.status, "timeout");
        let tag = started_tag.expect("started_tag recorded");
        assert_eq!(backend3.cleanup_aborted_enroll(1000, &tag), Ok(true));
        assert!(backend3.list_enrolled(1000).unwrap().is_empty());
    }

    // Item 2: cancel() retries EINTR before failing/invalidating; ENOENT is benign.
    #[test]
    fn item2_cancel_retries_eintr_before_invalidating_handle() {
        let fake = FakeSepBioDev::new();
        {
            let mut st = fake.state.lock().unwrap();
            st.cancel_errs.push_back(DevErrno::Eintr);
            st.cancel_errs.push_back(DevErrno::Eintr);
            st.cancel_errs.push_back(DevErrno::Enoent);
        }
        let backend = SepBioBackend::with_dev(fake);
        assert_eq!(backend.cancel(), Ok(()));
        assert_eq!(backend.dev.state.lock().unwrap().cancel_count, 3);
        assert_eq!(backend.dev.state.lock().unwrap().invalidate_count, 0);

        // Hard error (EIO) invalidates cached handle.
        backend
            .dev
            .state
            .lock()
            .unwrap()
            .cancel_errs
            .push_back(DevErrno::Eio);
        assert!(matches!(backend.cancel(), Err(BackendError::Internal(_))));
        assert_eq!(backend.dev.state.lock().unwrap().invalidate_count, 1);
    }

    // Item 3 (#5768): cleanup_aborted_enroll retries EBUSY on both list() and delete(),
    // and returns Err when EBUSY retries exhaust.
    #[test]
    fn item3_cleanup_retries_ebusy_on_list_and_delete_and_errors_on_exhaustion() {
        let fake = FakeSepBioDev::new();
        {
            let mut st = fake.state.lock().unwrap();
            st.identities
                .push(make_id(0xAA, "FP1-20261222-1-11111111-1000:Existing"));
        }
        let backend = SepBioBackend::with_dev(fake);
        let mut tag = None;
        let _ = backend
            .enroll(
                1000,
                "Aborted",
                &AtomicBool::new(false),
                None,
                &mut |t| tag = Some(t),
                &mut |_| {},
            )
            .unwrap();
        let tag = tag.unwrap();
        assert_eq!(backend.list_enrolled(1000).unwrap().len(), 2);

        // Transient EBUSY on BOTH list() and delete() succeeds!
        {
            let mut st = backend.dev.state.lock().unwrap();
            st.list_errs.push_back(DevErrno::Ebusy);
            st.delete_errs.push_back(DevErrno::Ebusy);
        }
        assert_eq!(backend.cleanup_aborted_enroll(1000, &tag), Ok(true));
        let rem = backend.list_enrolled(1000).unwrap();
        assert_eq!(rem.len(), 1);
        assert_eq!(rem[0].label, "Existing");

        // Exhausting EBUSY retries on list() returns Err(BackendError::Busy).
        {
            let mut st = backend.dev.state.lock().unwrap();
            for _ in 0..=CLEANUP_EBUSY_RETRIES {
                st.list_errs.push_back(DevErrno::Ebusy);
            }
        }
        assert_eq!(
            backend.cleanup_aborted_enroll(1000, &tag),
            Err(BackendError::Busy)
        );
    }

    // Item 7: Pre-cancelled verify/enroll never touches the sensor.
    #[test]
    fn item7_pre_cancelled_capture_never_starts_sensor() {
        let fake = FakeSepBioDev::new();
        fake.state
            .lock()
            .unwrap()
            .identities
            .push(make_id(0xAA, "FP1-20261222-7-aabbccdd-1000:Alice"));
        let backend = SepBioBackend::with_dev(fake);
        let cancel = AtomicBool::new(true);

        let v = backend
            .verify(1000, &cancel, None, &mut || {}, &mut |_| {})
            .unwrap();
        assert_eq!(v.status, "cancelled");
        assert!(!v.started);
        assert_eq!(backend.dev.state.lock().unwrap().verify_start_calls, 0);

        let mut started = false;
        let e = backend
            .enroll(
                1000,
                "Index",
                &cancel,
                None,
                &mut |_| started = true,
                &mut |_| {},
            )
            .unwrap();
        assert_eq!(e.status, "cancelled");
        assert!(!started);
        assert_eq!(backend.dev.state.lock().unwrap().enrol_start_calls, 0);
    }

    // Item 8: STATE_DONE + MATCH_NO_MATCH + status != 0 is "failed", not "no_match".
    #[test]
    fn item8_state_done_no_match_with_nonzero_status_is_failed() {
        let fake = FakeSepBioDev::new();
        {
            let mut st = fake.state.lock().unwrap();
            st.identities
                .push(make_id(0xAA, "FP1-20261222-7-aabbccdd-1000:Alice"));
            st.verify_polls.push_back(VerifyPoll {
                state: uapi::STATE_DONE,
                result: uapi::MATCH_NO_MATCH,
                status: uapi::STATUS_SENSOR,
                guidance: uapi::GUIDANCE_NONE,
                ..VerifyPoll::default()
            });
        }
        let backend = SepBioBackend::with_dev(fake);
        let done = backend
            .verify(1000, &AtomicBool::new(false), None, &mut || {}, &mut |_| {})
            .unwrap();
        assert_eq!(done.status, "failed");

        // Clean status == 0 still yields "no_match".
        backend.dev.state.lock().unwrap().verify_polls.push_back(VerifyPoll {
            state: uapi::STATE_DONE,
            result: uapi::MATCH_NO_MATCH,
            status: 0,
            guidance: uapi::GUIDANCE_NONE,
            ..VerifyPoll::default()
        });
        let done2 = backend
            .verify(1000, &AtomicBool::new(false), None, &mut || {}, &mut |_| {})
            .unwrap();
        assert_eq!(done2.status, "no_match");
    }

    // Item 9: uid == 0 refused in every method; strict byte-level FP1 label parsing.
    #[test]
    fn item9_uid_zero_refused_and_strict_byte_level_fp1_label_parsing() {
        let fake = FakeSepBioDev::new();
        let backend = SepBioBackend::with_dev(fake);
        assert!(matches!(backend.list_enrolled(0), Err(BackendError::InvalidArg(_))));
        assert!(matches!(
            backend.verify(0, &AtomicBool::new(false), None, &mut || {}, &mut |_| {}),
            Err(BackendError::InvalidArg(_))
        ));
        assert!(matches!(
            backend.enroll(0, "Index", &AtomicBool::new(false), None, &mut |_| {}, &mut |_| {}),
            Err(BackendError::InvalidArg(_))
        ));
        assert!(matches!(
            backend.delete(0, "00000000000000000000000000000001"),
            Err(BackendError::InvalidArg(_))
        ));
        assert!(matches!(backend.delete_all(0), Err(BackendError::InvalidArg(_))));

        // Valid label parses cleanly with tag.
        let valid = format_kernel_enrol_label(
            1000,
            7,
            "Right Index",
            [0x12, 0x34, 0x56, 0x78],
            *b"20261222",
        )
        .unwrap();
        assert_eq!(
            parse_kernel_label_with_tag(&valid),
            (
                Some(1000),
                7,
                Some("12345678".to_string()),
                "Right Index".to_string()
            )
        );

        // Leading zeros, uid 0, signs, non-hex tag, non-digit date, username, invalid UTF-8 prefix -> owner_uid = None.
        let bad_labels: &[&[u8]] = &[
            b"FP1-20261222-7-aabbccdd-0:Zero",
            b"FP1-20261222-7-aabbccdd-01000:LeadingZero",
            b"FP1-20261222-7-aabbccdd-+1000:Plus",
            b"FP1-20261222-7-aabbccdd--1000:Minus",
            b"FP1-20261222-7-aabbccdd-root",
            b"FP1-20261222-7-aabbccdd-4294967295:Max",
            b"FP1-2026122X-7-aabbccdd-1000:BadDate",
            b"FP1-20261222-7-zzzzzzzz-1000:BadHex",
            b"FP1-20261222-Z-aabbccdd-1000:BadFinger",
            b"FP1-\xff\xfe001222-7-aabbccdd-1000:NonUtf8",
        ];
        for raw_slice in bad_labels {
            let mut raw = [0u8; uapi::LABEL_LEN];
            raw[..raw_slice.len()].copy_from_slice(raw_slice);
            let (owner, _, _, _) = parse_kernel_label_with_tag(&raw);
            assert_eq!(owner, None, "must reject as unowned: {raw_slice:?}");
        }
    }

    // Item 10: device_node_present returns Ok(false) ONLY for NotFound, Err for everything else.
    #[test]
    fn item10_device_node_present_treats_only_not_found_as_absent() {
        let missing = Path::new("/tmp/rouge-bio-nonexistent-node-987654321");
        assert!(!device_node_present(missing).unwrap());

        // Existing directory (not a char device) -> Err(InvalidInput).
        let dir_err = device_node_present(Path::new("/tmp")).unwrap_err();
        assert_eq!(dir_err.kind(), io::ErrorKind::InvalidInput);

        // Path through a regular file -> non-NotFound OS error (ENOTDIR) -> Err.
        let tmp_file = std::env::temp_dir().join(format!(
            "rouge-bio-test-file-{}",
            std::process::id()
        ));
        std::fs::write(&tmp_file, b"x").unwrap();
        assert_eq!(
            device_node_present(&tmp_file).unwrap_err().kind(),
            io::ErrorKind::InvalidInput
        );
        let child_of_file = tmp_file.join("sep-bio");
        assert!(device_node_present(&child_of_file).is_err());
        let _ = std::fs::remove_file(&tmp_file);
    }

    #[test]
    fn honest_status_and_repeatable_retries_and_enroll_dedup_and_verify_retry() {
        let fake = FakeSepBioDev::new();
        fake.state.lock().unwrap().device_present = false;
        let backend = SepBioBackend::with_dev(fake);
        assert_eq!(backend.status(), Err(BackendError::NoSensor));

        // Transient EINTR + EAGAIN on get_info succeeds.
        {
            let mut st = backend.dev.state.lock().unwrap();
            st.device_present = true;
            st.info_errs.push_back(DevErrno::Eintr);
            st.info_errs.push_back(DevErrno::Eagain);
        }
        assert!(backend.status().unwrap().sensor_present);

        // Deduplicate 4 identical enroll retries with 5 ms poll floor (#16).
        {
            let mut st = backend.dev.state.lock().unwrap();
            for _ in 0..4 {
                st.enrol_polls.push_back(EnrolPoll {
                    state: uapi::STATE_PENDING,
                    stage: 0,
                    stages_total: 36,
                    status: uapi::STATUS_RETRY,
                    uuid: [0; uapi::UUID_LEN],
                    guidance: uapi::GUIDANCE_CENTER,
                    progress_percent: 0,
                });
            }
            st.enrol_polls.push_back(EnrolPoll {
                state: uapi::STATE_DONE,
                stage: 36,
                stages_total: 36,
                status: 0,
                uuid: [0x10; uapi::UUID_LEN],
                guidance: uapi::GUIDANCE_NONE,
                progress_percent: 100,
            });
        }
        let t0 = Instant::now();
        let mut progress = Vec::new();
        let edone = backend
            .enroll(
                1000,
                "Index",
                &AtomicBool::new(false),
                None,
                &mut |_| {},
                &mut |p| progress.push(p),
            )
            .unwrap();
        assert!(t0.elapsed() >= Duration::from_millis(12));
        assert_eq!(progress.len(), 1);
        assert_eq!(edone.status, "completed");

        // Verify separates intermediate retry from terminal match (#17).
        {
            let mut st = backend.dev.state.lock().unwrap();
            st.verify_polls.push_back(VerifyPoll {
                state: uapi::STATE_PENDING,
                result: uapi::MATCH_NOT_COMPARED,
                status: uapi::STATUS_RETRY,
                guidance: uapi::GUIDANCE_TOO_FAST,
                ..VerifyPoll::default()
            });
            st.verify_polls.push_back(VerifyPoll {
                state: uapi::STATE_DONE,
                result: uapi::MATCH_MATCH,
                status: 0,
                guidance: uapi::GUIDANCE_NONE,
                uuid: [0x10; uapi::UUID_LEN],
                token: [0x77; uapi::TOKEN_LEN],
                deadline_ns: 0,
            });
        }
        let mut retries = Vec::new();
        let vdone = backend
            .verify(
                1000,
                &AtomicBool::new(false),
                None,
                &mut || {},
                &mut |g| retries.push(g),
            )
            .unwrap();
        assert_eq!(retries, vec!["too-fast".to_string()]);
        assert_eq!(vdone.status, "matched");
    }

    #[test]
    fn getrandom_returns_non_zero_bytes() {
        let a = read_random_bytes::<32>().unwrap();
        let b = read_random_bytes::<32>().unwrap();
        assert!(a.iter().any(|&x| x != 0));
        assert_ne!(a, b);
    }
}
