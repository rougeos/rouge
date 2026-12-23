// SPDX-License-Identifier: MIT
//! Direct `/dev/sep-bio` v5 backend (`SepBioBackend`) talking directly to the
//! Linux 7.4.0 kernel ioctl interface without any external helper process,
//! plus a deterministic `MockBiometricsBackend` gated behind `#[cfg(feature = "mock")]`.

use std::fmt;
use std::fs::{File, OpenOptions};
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

/// Bounded retry limits for repeatable read/status/poll ioctls (#12).
const MAX_EINTR_RETRIES: u32 = 8;
const MAX_EAGAIN_RETRIES: u32 = 5;
const EAGAIN_BACKOFF: Duration = Duration::from_millis(5);

/// Honest device status snapshot from `/dev/sep-bio`.
/// Intentionally does NOT implement `Default` so unavailable sensors can never
/// fabricate zeroed/placeholder status (B4 / #18).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeviceStatus {
    pub interface_version: u32,
    pub sensor_present: bool,
    pub enrolled_count: u32,
    pub capacity: u32,
    pub enroll_stages: u32,
    pub verify_account_supported: bool,
    pub locked_out: bool,
    pub lockout_failures: u32,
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

/// Live enrollment events emitted during an active enrollment capture.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EnrollEvent {
    Progress {
        stage: u32,
        stages_total: u32,
        progress_percent: u32,
        guidance: String,
        retry: bool,
    },
    Done {
        status: String,
        id: String,
    },
}

/// Intermediate retry guidance or terminal result emitted during verification (#17).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum VerifyEvent {
    Retry {
        guidance: String,
    },
    Done {
        status: String,
        id: String,
        guidance: String,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BackendError {
    NoSensor,
    Busy,
    NotFound,
    CapacityFull,
    Lockout,
    ReadOnlyStore,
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
    fn enroll_begin(&self, uid: u32, label: &str) -> Result<(), BackendError>;
    fn enroll_poll_loop(
        &self,
        cancel: &AtomicBool,
        cancel_fd: Option<RawFd>,
        on_event: &mut dyn FnMut(EnrollEvent),
    ) -> Result<(), BackendError>;
    fn verify_begin(&self, uid: u32) -> Result<(), BackendError>;
    fn verify_poll_loop(
        &self,
        cancel: &AtomicBool,
        cancel_fd: Option<RawFd>,
        on_event: &mut dyn FnMut(VerifyEvent),
    ) -> Result<(), BackendError>;
    fn cancel(&self) -> Result<(), BackendError>;
    fn delete(&self, uid: u32, id_hex: &str) -> Result<(), BackendError>;
    fn delete_all(&self, uid: u32) -> Result<u32, BackendError>;
    /// Deletes any leftover print written by the kernel for the active
    /// enrollment when the enrollment did not commit as `"completed"`.
    fn cleanup_aborted_enroll(&self, uid: u32) -> Result<bool, BackendError> {
        let _ = uid;
        Ok(false)
    }
    /// Clears the recorded tag of a cleanly completed enrollment.
    fn clear_active_enroll_tag(&self) {}
    fn invalidate(&self) {}
}

/// Returns `true` iff `path` exists without following symlinks and is a
/// character device node (used at startup to avoid a 90 s systemd device wait).
pub fn device_node_present(path: &Path) -> bool {
    use std::os::unix::fs::FileTypeExt;
    std::fs::symlink_metadata(path)
        .map(|m| m.file_type().is_char_device())
        .unwrap_or(false)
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
// Validation, UUID hex encoding, and kernel FP1 label encoding/decoding
// ============================================================================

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

/// Parses a NUL-terminated kernel identity label into
/// `(owner_uid, finger, tag_hex, display_label)`.
///
/// Labels without a numeric `<uid>:<label>` tail are treated as unowned
/// (`owner_uid = None`); `/etc/passwd` is never consulted.
pub fn parse_kernel_label_with_tag(
    raw: &[u8; uapi::LABEL_LEN],
) -> (Option<u32>, u32, Option<String>, String) {
    let nul_pos = raw.iter().position(|&b| b == 0).unwrap_or(raw.len());
    let text = String::from_utf8_lossy(&raw[..nul_pos]).into_owned();
    let bytes = text.as_bytes();

    if bytes.len() >= 25
        && bytes.starts_with(b"FP1-")
        && bytes[12] == b'-'
        && bytes[14] == b'-'
        && bytes[23] == b'-'
    {
        let finger = b"123456789A"
            .iter()
            .position(|&c| c == bytes[13])
            .map(|i| (i + 1) as u32)
            .unwrap_or(0);
        let tag = text[15..23].to_string();
        let tail = &text[24..];
        if let Some((uid_part, label_part)) = tail.split_once(':') {
            if let Ok(uid) = uid_part.parse::<u32>() {
                return (Some(uid), finger, Some(tag), label_part.to_string());
            }
        }
        return (None, finger, Some(tag), tail.to_string());
    }

    (None, 0, None, text)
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
            let err = std::io::Error::last_os_error();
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

/// Ownership match helper: `uid = 0` matches unowned prints (`owner_uid == None`),
/// while `uid > 0` matches prints owned by `uid`.
fn matches_owner(owner_uid: Option<u32>, uid: u32) -> bool {
    if uid == 0 {
        owner_uid.is_none()
    } else {
        owner_uid == Some(uid)
    }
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

    // SAFETY: `file` is an open `/dev/sep-bio*` char device and `arg` points to
    // the exact `#[repr(C)]` UAPI struct matching `cmd` (or null for `_IO`).
    let ret = unsafe { libc::ioctl(file.as_raw_fd(), cmd as _, arg) };
    if ret < 0 {
        let code = std::io::Error::last_os_error()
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
        let code = std::io::Error::last_os_error()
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

    /// Runs `IOC_CANCEL`. `ENOENT` means no active operation and is benign;
    /// any other error drops the cached `/dev/sep-bio` handle so the next
    /// operation reopens cleanly (#3).
    fn cancel(&self) -> Result<(), DevErrno> {
        let file = {
            let guard = self.file.lock().map_err(|_| DevErrno::Eio)?;
            guard.as_ref().map(Arc::clone)
        };
        let Some(f) = file else {
            return Ok(());
        };
        match run_ioctl::<u8>(&f, uapi::IOC_CANCEL, core::ptr::null_mut()) {
            Ok(()) | Err(DevErrno::Enoent) => Ok(()),
            Err(e) => {
                self.drop_cached_handle();
                Err(e)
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
    active_verify_uuids: Mutex<Vec<[u8; uapi::UUID_LEN]>>,
    active_enroll_tag: Mutex<Option<(u32, String)>>,
    last_clock_offset_ns: Mutex<Option<u64>>,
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
    dev: &'a D,
    armed: bool,
}

impl<'a, D: BioIoctl> CancelOnDrop<'a, D> {
    fn new(dev: &'a D) -> Self {
        Self { dev, armed: true }
    }

    fn disarm(&mut self) {
        self.armed = false;
    }
}

impl<D: BioIoctl> Drop for CancelOnDrop<'_, D> {
    fn drop(&mut self) {
        if self.armed && self.dev.cancel().is_err() {
            self.dev.invalidate();
        }
    }
}

impl<D: BioIoctl> SepBioBackend<D> {
    pub fn with_dev(dev: D) -> Self {
        Self {
            dev,
            active_verify_uuids: Mutex::new(Vec::new()),
            active_enroll_tag: Mutex::new(None),
            last_clock_offset_ns: Mutex::new(None),
        }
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

    /// Cancels an active kernel operation and invalidates the cached handle on
    /// any error other than `ENOENT` (#3).
    fn cancel_device(&self) -> Result<(), BackendError> {
        match self.dev.cancel() {
            Ok(()) | Err(DevErrno::Enoent) => Ok(()),
            Err(e) => {
                self.dev.invalidate();
                Err(e.into_backend_error("IOC_CANCEL"))
            }
        }
    }

    /// Detects `CLOCK_BOOTTIME - CLOCK_MONOTONIC` drift > 1 s between calls
    /// and invalidates cached device state (A3 / #13).
    fn observe_sleep_drift(&self) -> bool {
        let offset = self
            .dev
            .clock_boottime_ns()
            .saturating_sub(self.dev.clock_monotonic_ns());
        let mut guard = self
            .last_clock_offset_ns
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let drifted = guard
            .map(|prev| offset.saturating_sub(prev) > SLEEP_DRIFT_THRESHOLD_NS)
            .unwrap_or(false);
        *guard = Some(offset);
        if drifted {
            self.dev.invalidate();
        }
        drifted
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
        let _ = self.observe_sleep_drift();
        // Honest status (B4 / #18): propagate NoSensor cleanly; never fabricate defaults.
        let info = self.read_checked_info()?;
        let lockout = self
            .retry_repeatable(|| self.dev.lockout_state())
            .map_err(|e| e.into_backend_error("IOC_LOCKOUT_STATE"))?;
        let sensor_present = info.sensor_present != 0;
        let enrolled_count = if (info.reserved[0] & uapi::INFO_LIVE_COUNT_VALID) != 0 {
            info.reserved[1]
        } else {
            info.enrolled
        };
        Ok(DeviceStatus {
            interface_version: info.version,
            sensor_present,
            enrolled_count,
            capacity: info.capacity,
            enroll_stages: info.enroll_stages,
            verify_account_supported: (info.reserved[0] & uapi::INFO_VERIFY_ACCOUNT) != 0,
            locked_out: lockout.locked != 0,
            lockout_failures: lockout.failures,
            lockout_after_boot: (lockout.flags & uapi::LOCKOUT_FLAG_AFTER_BOOT) != 0,
            lockout_failed_attempts: (lockout.flags & uapi::LOCKOUT_FLAG_FAILED_ATTEMPTS) != 0,
        })
    }

    fn list_enrolled(&self, uid: u32) -> Result<Vec<EnrolledPrint>, BackendError> {
        if uid == u32::MAX {
            return Err(BackendError::InvalidArg("invalid uid".into()));
        }
        let _ = self.observe_sleep_drift();
        let all = self.read_all_identities()?;
        Ok(all
            .into_iter()
            .filter(|p| matches_owner(p.owner_uid, uid))
            .collect())
    }

    fn enroll_begin(&self, uid: u32, label: &str) -> Result<(), BackendError> {
        if uid == 0 || uid == u32::MAX {
            return Err(BackendError::InvalidArg(
                "uid must be a non-zero user id".into(),
            ));
        }
        validate_label(label)?;
        let _ = self.observe_sleep_drift();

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

        let req = WipingEnrolStart(EnrolStart {
            flags: 0,
            account_uid: uid,
            finger,
            reserved: 0,
            label: kernel_label,
        });

        // Prepare enrollment slot; tolerate ENOTTY if unsupported.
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
        *self
            .active_enroll_tag
            .lock()
            .unwrap_or_else(|e| e.into_inner()) = Some((uid, tag_hex));
        Ok(())
    }

    fn enroll_poll_loop(
        &self,
        cancel: &AtomicBool,
        cancel_fd: Option<RawFd>,
        on_event: &mut dyn FnMut(EnrollEvent),
    ) -> Result<(), BackendError> {
        let mut cancel_guard = CancelOnDrop::new(&self.dev);
        let start_boot = self.dev.clock_boottime_ns();
        let start_mono = self.dev.clock_monotonic_ns();
        let start_offset = start_boot.saturating_sub(start_mono);
        let deadline_boot = start_boot.saturating_add(ENROLL_TIMEOUT_NS);

        // Unified dedup across (progress_percent, stage, stages_total, guidance, retry) (#16).
        let mut last_event: Option<(u32, u32, u32, u32, bool)> = None;
        let mut consecutive_no_progress = false;

        loop {
            if cancel.load(Ordering::SeqCst) {
                let _ = self.cancel_device();
                cancel_guard.disarm();
                on_event(EnrollEvent::Done {
                    status: "cancelled".to_string(),
                    id: String::new(),
                });
                return Ok(());
            }

            let now_boot = self.dev.clock_boottime_ns();
            let now_mono = self.dev.clock_monotonic_ns();
            let now_offset = now_boot.saturating_sub(now_mono);
            if now_offset.saturating_sub(start_offset) > SLEEP_DRIFT_THRESHOLD_NS {
                let _ = self.cancel_device();
                self.dev.invalidate();
                cancel_guard.disarm();
                on_event(EnrollEvent::Done {
                    status: "cancelled".to_string(),
                    id: String::new(),
                });
                return Ok(());
            }

            if now_boot >= deadline_boot {
                let _ = self.cancel_device();
                cancel_guard.disarm();
                on_event(EnrollEvent::Done {
                    status: "timeout".to_string(),
                    id: String::new(),
                });
                return Ok(());
            }

            match self.dev.wait_readable(POLL_SLICE_MS, cancel_fd) {
                Ok(PollReady::Timeout) => {
                    consecutive_no_progress = false;
                    continue;
                }
                Ok(PollReady::Cancelled) => {
                    let _ = self.cancel_device();
                    cancel_guard.disarm();
                    on_event(EnrollEvent::Done {
                        status: "cancelled".to_string(),
                        id: String::new(),
                    });
                    return Ok(());
                }
                Ok(PollReady::Disconnected) | Err(DevErrno::Enodev) => {
                    self.dev.invalidate();
                    cancel_guard.disarm();
                    on_event(EnrollEvent::Done {
                        status: "disconnected".to_string(),
                        id: String::new(),
                    });
                    return Ok(());
                }
                Ok(PollReady::Readable) => {}
                Err(e) => return Err(e.into_backend_error("poll(enrol)")),
            }

            let poll = match self.retry_repeatable(|| self.dev.enrol_poll()) {
                Ok(p) => p,
                Err(DevErrno::Enodev) => {
                    self.dev.invalidate();
                    cancel_guard.disarm();
                    on_event(EnrollEvent::Done {
                        status: "disconnected".to_string(),
                        id: String::new(),
                    });
                    return Ok(());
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
                        on_event(EnrollEvent::Progress {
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
                    if poll.uuid == [0u8; uapi::UUID_LEN] {
                        on_event(EnrollEvent::Done {
                            status: "failed".to_string(),
                            id: String::new(),
                        });
                    } else {
                        on_event(EnrollEvent::Done {
                            status: "completed".to_string(),
                            id: encode_uuid_hex(&poll.uuid),
                        });
                    }
                    return Ok(());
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
                    on_event(EnrollEvent::Done {
                        status: status.to_string(),
                        id: String::new(),
                    });
                    return Ok(());
                }
                _ => {
                    // Unknown state: keep `cancel_guard` armed so the kernel session is cancelled.
                    on_event(EnrollEvent::Done {
                        status: "failed".to_string(),
                        id: String::new(),
                    });
                    return Ok(());
                }
            }
        }
    }

    fn verify_begin(&self, uid: u32) -> Result<(), BackendError> {
        if uid == u32::MAX {
            return Err(BackendError::InvalidArg("invalid uid".into()));
        }
        let _ = self.observe_sleep_drift();

        let info = self.read_checked_info()?;
        if info.sensor_present == 0 {
            return Err(BackendError::NoSensor);
        }

        // Always require kernel-side per-account verification so VerifyStart never
        // acts as an enrollment-presence oracle for other users and never opens a
        // cross-user matching window. Map to Internal so NotAllowed strictly means
        // non-root caller everywhere.
        let verify_account_supported = (info.reserved[0] & uapi::INFO_VERIFY_ACCOUNT) != 0;
        if !verify_account_supported {
            return Err(BackendError::Internal(
                "per-account verification is not supported by this kernel".into(),
            ));
        }

        // #4414 #2: check enrolled prints for `uid` BEFORE touching the sensor
        // (`IOC_VERIFY_START` is never called when `uid` has 0 enrolled prints).
        let list = self
            .retry_repeatable(|| self.dev.list())
            .map_err(|e| e.into_backend_error("IOC_LIST"))?;
        let slice = Self::checked_list_slice(&list)?;
        let mut allowed_uuids = Vec::new();
        if uid != 0 {
            for ident in slice {
                if ident.uuid == [0u8; uapi::UUID_LEN] {
                    continue;
                }
                let (owner_uid, _, _) = parse_kernel_label(&ident.label);
                if owner_uid == Some(uid) {
                    allowed_uuids.push(ident.uuid);
                }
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

        {
            let mut guard = self
                .active_verify_uuids
                .lock()
                .map_err(|_| BackendError::Internal("verify state lock poisoned".into()))?;
            *guard = allowed_uuids;
        }

        let nonce = read_random_bytes::<{ uapi::NONCE_LEN }>()?;
        let req = WipingVerifyStart(VerifyStart {
            flags: uapi::VERIFY_ACCOUNT,
            account_uid: uid,
            nonce,
        });

        if let Err(e) = self.dev.verify_start(&req.0) {
            if let Ok(mut guard) = self.active_verify_uuids.lock() {
                guard.clear();
            }
            return Err(e.into_backend_error("IOC_VERIFY_START"));
        }
        Ok(())
    }

    fn verify_poll_loop(
        &self,
        cancel: &AtomicBool,
        cancel_fd: Option<RawFd>,
        on_event: &mut dyn FnMut(VerifyEvent),
    ) -> Result<(), BackendError> {
        struct VerifyUuidClear<'a>(&'a Mutex<Vec<[u8; uapi::UUID_LEN]>>);
        impl Drop for VerifyUuidClear<'_> {
            fn drop(&mut self) {
                if let Ok(mut g) = self.0.lock() {
                    g.clear();
                }
            }
        }
        let _clear_guard = VerifyUuidClear(&self.active_verify_uuids);
        let mut cancel_guard = CancelOnDrop::new(&self.dev);
        let allowed_uuids = self
            .active_verify_uuids
            .lock()
            .map(|g| g.clone())
            .unwrap_or_default();

        let start_boot = self.dev.clock_boottime_ns();
        let start_mono = self.dev.clock_monotonic_ns();
        let start_offset = start_boot.saturating_sub(start_mono);
        let deadline_boot = start_boot.saturating_add(VERIFY_TIMEOUT_NS);

        let mut last_retry: Option<(u32, u32)> = None;
        let mut consecutive_no_progress = false;

        loop {
            if cancel.load(Ordering::SeqCst) {
                let _ = self.cancel_device();
                cancel_guard.disarm();
                on_event(VerifyEvent::Done {
                    status: "cancelled".to_string(),
                    id: String::new(),
                    guidance: "none".to_string(),
                });
                return Ok(());
            }

            let now_boot = self.dev.clock_boottime_ns();
            let now_mono = self.dev.clock_monotonic_ns();
            let now_offset = now_boot.saturating_sub(now_mono);
            if now_offset.saturating_sub(start_offset) > SLEEP_DRIFT_THRESHOLD_NS {
                let _ = self.cancel_device();
                self.dev.invalidate();
                cancel_guard.disarm();
                on_event(VerifyEvent::Done {
                    status: "cancelled".to_string(),
                    id: String::new(),
                    guidance: "none".to_string(),
                });
                return Ok(());
            }

            if now_boot >= deadline_boot {
                let _ = self.cancel_device();
                cancel_guard.disarm();
                on_event(VerifyEvent::Done {
                    status: "timeout".to_string(),
                    id: String::new(),
                    guidance: "none".to_string(),
                });
                return Ok(());
            }

            match self.dev.wait_readable(POLL_SLICE_MS, cancel_fd) {
                Ok(PollReady::Timeout) => {
                    consecutive_no_progress = false;
                    continue;
                }
                Ok(PollReady::Cancelled) => {
                    let _ = self.cancel_device();
                    cancel_guard.disarm();
                    on_event(VerifyEvent::Done {
                        status: "cancelled".to_string(),
                        id: String::new(),
                        guidance: "none".to_string(),
                    });
                    return Ok(());
                }
                Ok(PollReady::Disconnected) | Err(DevErrno::Enodev) => {
                    self.dev.invalidate();
                    cancel_guard.disarm();
                    on_event(VerifyEvent::Done {
                        status: "disconnected".to_string(),
                        id: String::new(),
                        guidance: "none".to_string(),
                    });
                    return Ok(());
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
                    on_event(VerifyEvent::Done {
                        status: "disconnected".to_string(),
                        id: String::new(),
                        guidance: "none".to_string(),
                    });
                    return Ok(());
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
                            on_event(VerifyEvent::Retry { guidance: gname });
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
                    // Driver contract: a clean local match sets state == STATE_DONE,
                    // result == MATCH_MATCH, and status == 0.
                    match poll.0.result {
                        uapi::MATCH_MATCH if poll.0.status == 0 => {
                            let valid_uuid = poll.0.uuid != [0u8; uapi::UUID_LEN];
                            let valid_token = poll.0.token != [0u8; uapi::TOKEN_LEN];
                            if valid_uuid && valid_token {
                                if allowed_uuids.contains(&poll.0.uuid) {
                                    let id = encode_uuid_hex(&poll.0.uuid);
                                    on_event(VerifyEvent::Done {
                                        status: "matched".to_string(),
                                        id,
                                        guidance: gname,
                                    });
                                } else {
                                    on_event(VerifyEvent::Done {
                                        status: "no_match".to_string(),
                                        id: String::new(),
                                        guidance: gname,
                                    });
                                }
                            } else {
                                on_event(VerifyEvent::Done {
                                    status: "failed".to_string(),
                                    id: String::new(),
                                    guidance: gname,
                                });
                            }
                        }
                        uapi::MATCH_NO_MATCH => {
                            on_event(VerifyEvent::Done {
                                status: "no_match".to_string(),
                                id: String::new(),
                                guidance: gname,
                            });
                        }
                        _ => {
                            on_event(VerifyEvent::Done {
                                status: "failed".to_string(),
                                id: String::new(),
                                guidance: gname,
                            });
                        }
                    }
                    return Ok(());
                }
                uapi::STATE_FAILED => {
                    cancel_guard.disarm();
                    if poll.0.status == uapi::STATUS_RETRY {
                        on_event(VerifyEvent::Retry {
                            guidance: gname.clone(),
                        });
                        on_event(VerifyEvent::Done {
                            status: "failed".to_string(),
                            id: String::new(),
                            guidance: gname,
                        });
                        return Ok(());
                    }
                    let status = match poll.0.status {
                        uapi::STATUS_LOCKOUT => "locked_out",
                        uapi::STATUS_TIMEOUT => "timeout",
                        uapi::STATUS_SENSOR => "disconnected",
                        uapi::STATUS_LOCAL if cancel.load(Ordering::SeqCst) => "cancelled",
                        _ => "failed",
                    };
                    on_event(VerifyEvent::Done {
                        status: status.to_string(),
                        id: String::new(),
                        guidance: gname,
                    });
                    return Ok(());
                }
                _ => {
                    // Unknown state: keep `cancel_guard` armed so the kernel session is cancelled.
                    on_event(VerifyEvent::Done {
                        status: "failed".to_string(),
                        id: String::new(),
                        guidance: gname,
                    });
                    return Ok(());
                }
            }
        }
    }

    fn cancel(&self) -> Result<(), BackendError> {
        self.cancel_device()
    }

    fn delete(&self, uid: u32, id_hex: &str) -> Result<(), BackendError> {
        if uid == u32::MAX {
            return Err(BackendError::InvalidArg("invalid uid".into()));
        }
        let uuid = decode_uuid_hex(id_hex)?;
        let normalized = encode_uuid_hex(&uuid);

        // Enforce strict per-UID ownership before issuing IOC_DELETE.
        let owned = self.list_enrolled(uid)?;
        if !owned.iter().any(|p| p.id == normalized) {
            return Err(BackendError::NotFound);
        }

        self.dev
            .delete(&Delete { uuid })
            .map_err(|e| e.into_backend_error("IOC_DELETE"))
    }

    fn delete_all(&self, uid: u32) -> Result<u32, BackendError> {
        if uid == u32::MAX {
            return Err(BackendError::InvalidArg("invalid uid".into()));
        }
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

    fn cleanup_aborted_enroll(&self, uid: u32) -> Result<bool, BackendError> {
        let recorded = self
            .active_enroll_tag
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .take();
        let Some((recorded_uid, tag_hex)) = recorded else {
            return Ok(false);
        };
        if recorded_uid != uid {
            return Ok(false);
        }
        let list = self
            .retry_repeatable(|| self.dev.list())
            .map_err(|e| e.into_backend_error("IOC_LIST"))?;
        let slice = Self::checked_list_slice(&list)?;
        let mut deleted = false;
        for ident in slice {
            if ident.uuid == [0u8; uapi::UUID_LEN] {
                continue;
            }
            let (owner_uid, _, tag, _) = parse_kernel_label_with_tag(&ident.label);
            if owner_uid == Some(uid) && tag.as_deref() == Some(tag_hex.as_str()) {
                self.dev
                    .delete(&Delete { uuid: ident.uuid })
                    .map_err(|e| e.into_backend_error("IOC_DELETE"))?;
                deleted = true;
            }
        }
        Ok(deleted)
    }

    fn clear_active_enroll_tag(&self) {
        *self
            .active_enroll_tag
            .lock()
            .unwrap_or_else(|e| e.into_inner()) = None;
    }

    fn invalidate(&self) {
        self.dev.invalidate();
        if let Ok(mut g) = self.last_clock_offset_ns.lock() {
            *g = None;
        }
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

    struct MockState {
        device_available: bool,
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
        pending_enroll: Option<(u32, String, u32)>,
        active_enroll_id: Option<(u32, String)>,
        pending_verify: Option<u32>,
        verify_queue: VecDeque<MockVerifyOutcome>,
        enroll_queue: VecDeque<MockEnrollOutcome>,
        verify_start_calls: u32,
        cancel_calls: u32,
        invalidate_calls: u32,
        fail_next_cancel: bool,
        fail_next_cleanup_delete: bool,
        verify_account_unsupported: bool,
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
                    builtin_present: true,
                    external_present: false,
                    capacity: uapi::SEP_USER_CAPACITY as u32,
                    enroll_stages: 4,
                    next_id: 1,
                    enrolled: Vec::new(),
                    locked_out: false,
                    failures: 0,
                    after_boot: false,
                    failed_attempts_lockout: false,
                    pending_enroll: None,
                    active_enroll_id: None,
                    pending_verify: None,
                    verify_queue: VecDeque::new(),
                    enroll_queue: VecDeque::new(),
                    verify_start_calls: 0,
                    cancel_calls: 0,
                    invalidate_calls: 0,
                    fail_next_cancel: false,
                    fail_next_cleanup_delete: false,
                    verify_account_unsupported: false,
                })),
            }
        }

        pub fn set_device_available(&self, available: bool) {
            self.state.lock().unwrap().device_available = available;
        }

        pub fn set_sensor_present(&self, present: bool) {
            self.state.lock().unwrap().builtin_present = present;
        }

        pub fn set_external_sensor(&self, present: bool) {
            self.state.lock().unwrap().external_present = present;
        }

        pub fn set_enroll_stages(&self, stages: u32) {
            self.state.lock().unwrap().enroll_stages = stages.max(1);
        }

        pub fn set_verify_account_unsupported(&self, unsupported: bool) {
            self.state.lock().unwrap().verify_account_unsupported = unsupported;
        }

        pub fn fail_next_cleanup_delete(&self) {
            self.state.lock().unwrap().fail_next_cleanup_delete = true;
        }

        pub fn push_verify_outcome(&self, outcome: MockVerifyOutcome) {
            self.state.lock().unwrap().verify_queue.push_back(outcome);
        }

        pub fn push_enroll_outcome(&self, outcome: MockEnrollOutcome) {
            self.state.lock().unwrap().enroll_queue.push_back(outcome);
        }

        pub fn add_unowned_print(&self, label: &str) -> String {
            let mut st = self.state.lock().unwrap();
            let id_num = st.next_id;
            st.next_id += 1;
            let id = format!("{id_num:032x}");
            st.enrolled.push(EnrolledPrint {
                id: id.clone(),
                label: label.to_string(),
                finger: 0,
                owner_uid: None,
            });
            id
        }

        pub fn verify_start_calls(&self) -> u32 {
            self.state.lock().unwrap().verify_start_calls
        }

        pub fn cancel_calls(&self) -> u32 {
            self.state.lock().unwrap().cancel_calls
        }

        pub fn invalidate_calls(&self) -> u32 {
            self.state.lock().unwrap().invalidate_calls
        }

        pub fn fail_next_cancel(&self) {
            self.state.lock().unwrap().fail_next_cancel = true;
        }

        pub fn rearm(&self) {
            let mut st = self.state.lock().unwrap();
            st.locked_out = false;
            st.failures = 0;
            st.after_boot = false;
            st.failed_attempts_lockout = false;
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
            let sensor_present = st.builtin_present || st.external_present;
            Ok(DeviceStatus {
                interface_version: uapi::IFACE_VERSION,
                sensor_present,
                enrolled_count: st.enrolled.len() as u32,
                capacity: st.capacity,
                enroll_stages: st.enroll_stages,
                verify_account_supported: true,
                locked_out: st.locked_out,
                lockout_failures: st.failures,
                lockout_after_boot: st.after_boot,
                lockout_failed_attempts: st.failed_attempts_lockout,
            })
        }

        fn list_enrolled(&self, uid: u32) -> Result<Vec<EnrolledPrint>, BackendError> {
            if uid == u32::MAX {
                return Err(BackendError::InvalidArg("invalid uid".into()));
            }
            let st = self.state.lock().unwrap();
            if !st.device_available {
                return Err(BackendError::NoSensor);
            }
            Ok(st
                .enrolled
                .iter()
                .filter(|p| matches_owner(p.owner_uid, uid))
                .cloned()
                .collect())
        }

        fn enroll_begin(&self, uid: u32, label: &str) -> Result<(), BackendError> {
            if uid == 0 || uid == u32::MAX {
                return Err(BackendError::InvalidArg(
                    "uid must be a non-zero user id".into(),
                ));
            }
            validate_label(label)?;
            let mut st = self.state.lock().unwrap();
            if !st.device_available || !(st.builtin_present || st.external_present) {
                return Err(BackendError::NoSensor);
            }
            if st.pending_enroll.is_some() || st.pending_verify.is_some() {
                return Err(BackendError::Busy);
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
            st.pending_enroll = Some((uid, label.to_string(), finger));
            Ok(())
        }

        fn enroll_poll_loop(
            &self,
            cancel: &AtomicBool,
            cancel_fd: Option<RawFd>,
            on_event: &mut dyn FnMut(EnrollEvent),
        ) -> Result<(), BackendError> {
            if cancel.load(Ordering::SeqCst) {
                on_event(EnrollEvent::Done {
                    status: "cancelled".to_string(),
                    id: String::new(),
                });
                return Ok(());
            }
            let (uid, label, finger, stages, outcome) = {
                let mut st = self.state.lock().unwrap();
                let Some((uid, label, finger)) = st.pending_enroll.take() else {
                    if cancel.load(Ordering::SeqCst) {
                        on_event(EnrollEvent::Done {
                            status: "cancelled".to_string(),
                            id: String::new(),
                        });
                        return Ok(());
                    }
                    return Err(BackendError::Internal("no pending enroll".into()));
                };
                let outcome = st
                    .enroll_queue
                    .pop_front()
                    .unwrap_or(MockEnrollOutcome::Success);
                (uid, label, finger, st.enroll_stages, outcome)
            };

            match outcome {
                MockEnrollOutcome::Panic => panic!("injected mock enroll panic"),
                MockEnrollOutcome::Timeout => {
                    on_event(EnrollEvent::Done {
                        status: "timeout".to_string(),
                        id: String::new(),
                    });
                    return Ok(());
                }
                MockEnrollOutcome::SlowWaitMs(ms) => {
                    if Self::wait_ms_interruptible(ms, cancel, cancel_fd) {
                        on_event(EnrollEvent::Done {
                            status: "cancelled".to_string(),
                            id: String::new(),
                        });
                        return Ok(());
                    }
                }
                MockEnrollOutcome::DuplicateRetries => {
                    on_event(EnrollEvent::Progress {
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
                    on_event(EnrollEvent::Done {
                        status: "cancelled".to_string(),
                        id: String::new(),
                    });
                    return Ok(());
                }
                match outcome {
                    MockEnrollOutcome::FailAtStage(s) if s == stage => {
                        on_event(EnrollEvent::Done {
                            status: "failed".to_string(),
                            id: String::new(),
                        });
                        return Ok(());
                    }
                    MockEnrollOutcome::DisconnectAtStage(s) if s == stage => {
                        on_event(EnrollEvent::Done {
                            status: "disconnected".to_string(),
                            id: String::new(),
                        });
                        return Ok(());
                    }
                    _ => {
                        let pct = ((stage * 100) / stages).min(100);
                        on_event(EnrollEvent::Progress {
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

            let id = {
                let mut st = self.state.lock().unwrap();
                let id_num = st.next_id;
                st.next_id += 1;
                let id = format!("{id_num:032x}");
                st.enrolled.push(EnrolledPrint {
                    id: id.clone(),
                    label,
                    finger,
                    owner_uid: Some(uid),
                });
                st.active_enroll_id = Some((uid, id.clone()));
                id
            };
            on_event(EnrollEvent::Done {
                status: "completed".to_string(),
                id,
            });
            Ok(())
        }

        fn verify_begin(&self, uid: u32) -> Result<(), BackendError> {
            if uid == u32::MAX {
                return Err(BackendError::InvalidArg("invalid uid".into()));
            }
            let mut st = self.state.lock().unwrap();
            if !st.device_available || !(st.builtin_present || st.external_present) {
                return Err(BackendError::NoSensor);
            }
            if st.pending_enroll.is_some() || st.pending_verify.is_some() {
                return Err(BackendError::Busy);
            }
            if st.verify_account_unsupported {
                return Err(BackendError::Internal(
                    "per-account verification is not supported by this kernel".into(),
                ));
            }
            // #4414 #2: return NotFound immediately without touching sensor when 0 prints exist.
            if uid == 0 || !st.enrolled.iter().any(|p| p.owner_uid == Some(uid)) {
                return Err(BackendError::NotFound);
            }
            if st.locked_out {
                return Err(BackendError::Lockout);
            }
            st.verify_start_calls += 1;
            st.pending_verify = Some(uid);
            Ok(())
        }

        fn verify_poll_loop(
            &self,
            cancel: &AtomicBool,
            cancel_fd: Option<RawFd>,
            on_event: &mut dyn FnMut(VerifyEvent),
        ) -> Result<(), BackendError> {
            if cancel.load(Ordering::SeqCst) {
                on_event(VerifyEvent::Done {
                    status: "cancelled".to_string(),
                    id: String::new(),
                    guidance: "none".to_string(),
                });
                return Ok(());
            }
            let (uid, mut outcome) = {
                let mut st = self.state.lock().unwrap();
                let Some(uid) = st.pending_verify.take() else {
                    if cancel.load(Ordering::SeqCst) {
                        on_event(VerifyEvent::Done {
                            status: "cancelled".to_string(),
                            id: String::new(),
                            guidance: "none".to_string(),
                        });
                        return Ok(());
                    }
                    return Err(BackendError::Internal("no pending verify".into()));
                };
                let outcome = st
                    .verify_queue
                    .pop_front()
                    .unwrap_or(MockVerifyOutcome::Match(None));
                (uid, outcome)
            };

            loop {
                match outcome {
                    MockVerifyOutcome::RetryThen { guidance, next } => {
                        on_event(VerifyEvent::Retry { guidance });
                        if cancel.load(Ordering::SeqCst) {
                            on_event(VerifyEvent::Done {
                                status: "cancelled".to_string(),
                                id: String::new(),
                                guidance: "none".to_string(),
                            });
                            return Ok(());
                        }
                        outcome = *next;
                    }
                    MockVerifyOutcome::SlowWaitMs(ms) => {
                        if Self::wait_ms_interruptible(ms, cancel, cancel_fd) {
                            on_event(VerifyEvent::Done {
                                status: "cancelled".to_string(),
                                id: String::new(),
                                guidance: "none".to_string(),
                            });
                            return Ok(());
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
                on_event(VerifyEvent::Done {
                    status: "cancelled".to_string(),
                    id: String::new(),
                    guidance: "none".to_string(),
                });
                return Ok(());
            }

            let ev = {
                let mut st = self.state.lock().unwrap();
                match outcome {
                    MockVerifyOutcome::Match(explicit_id) => {
                        let id = explicit_id.unwrap_or_else(|| {
                            st.enrolled
                                .iter()
                                .find(|p| p.owner_uid == Some(uid))
                                .map(|p| p.id.clone())
                                .unwrap_or_default()
                        });
                        st.failures = 0;
                        VerifyEvent::Done {
                            status: "matched".to_string(),
                            id,
                            guidance: "none".to_string(),
                        }
                    }
                    MockVerifyOutcome::NoMatch => {
                        st.failures += 1;
                        if st.failures >= MOCK_LOCKOUT_THRESHOLD {
                            st.locked_out = true;
                            st.failed_attempts_lockout = true;
                            VerifyEvent::Done {
                                status: "locked_out".to_string(),
                                id: String::new(),
                                guidance: "none".to_string(),
                            }
                        } else {
                            VerifyEvent::Done {
                                status: "no_match".to_string(),
                                id: String::new(),
                                guidance: "none".to_string(),
                            }
                        }
                    }
                    MockVerifyOutcome::Lockout => {
                        st.locked_out = true;
                        st.failed_attempts_lockout = true;
                        st.failures = MOCK_LOCKOUT_THRESHOLD;
                        VerifyEvent::Done {
                            status: "locked_out".to_string(),
                            id: String::new(),
                            guidance: "none".to_string(),
                        }
                    }
                    MockVerifyOutcome::Timeout => VerifyEvent::Done {
                        status: "timeout".to_string(),
                        id: String::new(),
                        guidance: "none".to_string(),
                    },
                    MockVerifyOutcome::Disconnected => VerifyEvent::Done {
                        status: "disconnected".to_string(),
                        id: String::new(),
                        guidance: "none".to_string(),
                    },
                    _ => VerifyEvent::Done {
                        status: "failed".to_string(),
                        id: String::new(),
                        guidance: "none".to_string(),
                    },
                }
            };
            on_event(ev);
            Ok(())
        }

        fn cancel(&self) -> Result<(), BackendError> {
            let mut st = self.state.lock().unwrap();
            st.cancel_calls += 1;
            if st.pending_enroll.take().is_some() {
                let _ = st.enroll_queue.pop_front();
            }
            if st.pending_verify.take().is_some() {
                let _ = st.verify_queue.pop_front();
            }
            if st.fail_next_cancel {
                st.fail_next_cancel = false;
                st.invalidate_calls += 1;
                return Err(BackendError::Internal("IOC_CANCEL: EIO".into()));
            }
            Ok(())
        }

        fn delete(&self, uid: u32, id_hex: &str) -> Result<(), BackendError> {
            if uid == u32::MAX {
                return Err(BackendError::InvalidArg("invalid uid".into()));
            }
            let uuid = decode_uuid_hex(id_hex)?;
            let normalized = encode_uuid_hex(&uuid);
            let mut st = self.state.lock().unwrap();
            if !st.device_available {
                return Err(BackendError::NoSensor);
            }
            let before = st.enrolled.len();
            st.enrolled
                .retain(|p| !(matches_owner(p.owner_uid, uid) && p.id == normalized));
            if st.enrolled.len() == before {
                return Err(BackendError::NotFound);
            }
            Ok(())
        }

        fn delete_all(&self, uid: u32) -> Result<u32, BackendError> {
            if uid == u32::MAX {
                return Err(BackendError::InvalidArg("invalid uid".into()));
            }
            let mut st = self.state.lock().unwrap();
            if !st.device_available {
                return Err(BackendError::NoSensor);
            }
            let before = st.enrolled.len();
            st.enrolled.retain(|p| !matches_owner(p.owner_uid, uid));
            Ok((before - st.enrolled.len()) as u32)
        }

        fn cleanup_aborted_enroll(&self, uid: u32) -> Result<bool, BackendError> {
            let mut st = self.state.lock().unwrap();
            let Some((rec_uid, id)) = st.active_enroll_id.take() else {
                return Ok(false);
            };
            if rec_uid != uid {
                return Ok(false);
            }
            if st.fail_next_cleanup_delete {
                st.fail_next_cleanup_delete = false;
                return Err(BackendError::Internal("IOC_DELETE: EIO".into()));
            }
            let before = st.enrolled.len();
            st.enrolled
                .retain(|p| !(p.owner_uid == Some(uid) && p.id == id));
            Ok(st.enrolled.len() < before)
        }

        fn clear_active_enroll_tag(&self) {
            self.state.lock().unwrap().active_enroll_id = None;
        }

        fn invalidate(&self) {
            self.state.lock().unwrap().invalidate_calls += 1;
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
        override_list_count: Option<u32>,
        lockout: Lockout,
        lockout_err: Option<DevErrno>,
        info_transient_errs: VecDeque<DevErrno>,
        list_transient_errs: VecDeque<DevErrno>,
        enrol_start_err: Option<DevErrno>,
        enrol_poll_errs: VecDeque<DevErrno>,
        verify_poll_errs: VecDeque<DevErrno>,
        cancel_err: Option<DevErrno>,
        enrol_polls: VecDeque<EnrolPoll>,
        verify_polls: VecDeque<VerifyPoll>,
        last_verify_start: Option<VerifyStart>,
        verify_start_calls: u32,
        prepared_count: u32,
        cancelled: bool,
        cancel_count: u32,
        invalidate_count: u32,
        boottime_ns: u64,
        monotonic_ns: u64,
        clock_steps: VecDeque<(u64, u64)>,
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
                    override_list_count: None,
                    lockout: Lockout::default(),
                    lockout_err: None,
                    info_transient_errs: VecDeque::new(),
                    list_transient_errs: VecDeque::new(),
                    enrol_start_err: None,
                    enrol_poll_errs: VecDeque::new(),
                    verify_poll_errs: VecDeque::new(),
                    cancel_err: None,
                    enrol_polls: VecDeque::new(),
                    verify_polls: VecDeque::new(),
                    last_verify_start: None,
                    verify_start_calls: 0,
                    prepared_count: 0,
                    cancelled: false,
                    cancel_count: 0,
                    invalidate_count: 0,
                    boottime_ns: 10_000_000_000,
                    monotonic_ns: 10_000_000_000,
                    clock_steps: VecDeque::new(),
                }),
            }
        }

        fn validate_enrol_request(request: &EnrolStart) -> Result<(), DevErrno> {
            if request.flags != 0
                || request.reserved != 0
                || request.account_uid == u32::MAX
                || !(1..=10).contains(&request.finger)
                || !request.label.starts_with(b"FP1-")
                || request.label[12] != b'-'
                || request.label[14] != b'-'
                || request.label[23] != b'-'
                || request.label[24] == 0
                || request.label[13] != b"123456789A"[request.finger as usize - 1]
                || !request.label.contains(&0)
            {
                return Err(DevErrno::Einval);
            }
            Ok(())
        }
    }

    impl BioIoctl for FakeSepBioDev {
        fn get_info(&self) -> Result<Info, DevErrno> {
            let mut st = self.state.lock().unwrap();
            if let Some(err) = st.info_transient_errs.pop_front() {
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
                capacity: uapi::SEP_USER_CAPACITY as u32,
                enroll_stages: uapi::ENROL_MAX_CAPTURES,
                reserved: [flags, st.identities.len() as u32, 0],
            })
        }

        fn list(&self) -> Result<Box<List>, DevErrno> {
            let mut st = self.state.lock().unwrap();
            if let Some(err) = st.list_transient_errs.pop_front() {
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
            if let Some(forced_count) = st.override_list_count {
                out.count = forced_count;
            }
            Ok(out)
        }

        fn prepare_enrol(&self, req: &EnrolStart) -> Result<(), DevErrno> {
            Self::validate_enrol_request(req)?;
            let mut st = self.state.lock().unwrap();
            if !st.device_present || !st.sensor_present {
                return Err(DevErrno::Enodev);
            }
            if !st.store_writable {
                return Err(DevErrno::Erofs);
            }
            st.prepared_count += 1;
            Ok(())
        }

        fn enrol_start(&self, req: &EnrolStart) -> Result<(), DevErrno> {
            Self::validate_enrol_request(req)?;
            let mut st = self.state.lock().unwrap();
            if let Some(err) = st.enrol_start_err {
                return Err(err);
            }
            if !st.device_present || !st.sensor_present {
                return Err(DevErrno::Enodev);
            }
            if !st.store_writable {
                return Err(DevErrno::Erofs);
            }
            if st.identities.len() >= uapi::SEP_USER_CAPACITY {
                return Err(DevErrno::Enospc);
            }
            st.cancelled = false;
            let uuid = [0x10 + st.identities.len() as u8; uapi::UUID_LEN];
            st.identities.push(Identity {
                uuid,
                label: req.label,
            });
            st.enrol_polls.push_back(EnrolPoll {
                state: uapi::STATE_PENDING,
                stage: 0,
                stages_total: uapi::ENROL_MAX_CAPTURES,
                status: uapi::STATUS_RETRY,
                uuid: [0; uapi::UUID_LEN],
                guidance: uapi::GUIDANCE_CENTER,
                progress_percent: 0,
            });
            st.enrol_polls.push_back(EnrolPoll {
                state: uapi::STATE_PROGRESS,
                stage: 1,
                stages_total: uapi::ENROL_MAX_CAPTURES,
                status: 0,
                uuid: [0; uapi::UUID_LEN],
                guidance: uapi::GUIDANCE_LIFT_AND_MOVE,
                progress_percent: 50,
            });
            st.enrol_polls.push_back(EnrolPoll {
                state: uapi::STATE_DONE,
                stage: uapi::ENROL_MAX_CAPTURES,
                stages_total: uapi::ENROL_MAX_CAPTURES,
                status: 0,
                uuid,
                guidance: uapi::GUIDANCE_NONE,
                progress_percent: 100,
            });
            Ok(())
        }

        fn enrol_poll(&self) -> Result<EnrolPoll, DevErrno> {
            let mut st = self.state.lock().unwrap();
            if let Some(err) = st.enrol_poll_errs.pop_front() {
                return Err(err);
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
            if !st.store_writable {
                return Err(DevErrno::Erofs);
            }
            match req.flags {
                0 if req.account_uid == 0 => {}
                uapi::VERIFY_ACCOUNT if st.verify_account && req.account_uid != u32::MAX => {}
                _ => return Err(DevErrno::Einval),
            }
            assert!(req.nonce.iter().any(|&b| b != 0));
            st.last_verify_start = Some(*req);
            st.verify_start_calls += 1;
            st.cancelled = false;
            Ok(())
        }

        fn verify_poll(&self) -> Result<WipingVerifyPoll, DevErrno> {
            let mut st = self.state.lock().unwrap();
            if let Some(err) = st.verify_poll_errs.pop_front() {
                return Err(err);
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
            st.cancelled = true;
            st.cancel_count += 1;
            if let Some(err) = st.cancel_err.take() {
                return Err(err);
            }
            Ok(())
        }

        fn delete(&self, req: &Delete) -> Result<(), DevErrno> {
            let mut st = self.state.lock().unwrap();
            if !st.store_writable {
                return Err(DevErrno::Erofs);
            }
            st.identities.retain(|i| i.uuid != req.uuid);
            Ok(())
        }

        fn lockout_state(&self) -> Result<Lockout, DevErrno> {
            let st = self.state.lock().unwrap();
            if let Some(err) = st.lockout_err {
                return Err(err);
            }
            Ok(st.lockout)
        }

        fn wait_readable(
            &self,
            _timeout_ms: i32,
            _cancel_fd: Option<RawFd>,
        ) -> Result<PollReady, DevErrno> {
            let mut st = self.state.lock().unwrap();
            if let Some((boot, mono)) = st.clock_steps.pop_front() {
                st.boottime_ns = boot;
                st.monotonic_ns = mono;
            }
            Ok(PollReady::Readable)
        }

        fn invalidate(&self) {
            self.state.lock().unwrap().invalidate_count += 1;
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

    #[test]
    fn kernel_enrol_label_roundtrips() {
        let label = format_kernel_enrol_label(
            1000,
            7,
            "Right Index",
            [0x12, 0x34, 0x56, 0x78],
            *b"20261222",
        )
        .unwrap();
        let req = EnrolStart {
            flags: 0,
            account_uid: 1000,
            finger: 7,
            reserved: 0,
            label,
        };
        assert!(FakeSepBioDev::validate_enrol_request(&req).is_ok());
        assert_eq!(
            parse_kernel_label(&label),
            (Some(1000), 7, "Right Index".to_string())
        );
    }

    #[test]
    fn honest_status_never_fabricates_default_when_unavailable() {
        let fake = FakeSepBioDev::new();
        fake.state.lock().unwrap().device_present = false;
        let backend = SepBioBackend::with_dev(fake);
        assert_eq!(backend.status(), Err(BackendError::NoSensor));
    }

    #[test]
    fn list_enrolled_uid_zero_returns_unowned_prints_and_delete_all_returns_count() {
        let fake = FakeSepBioDev::new();
        {
            let mut st = fake.state.lock().unwrap();
            st.identities
                .push(make_id(0xAA, "FP1-20261222-7-aabbccdd-1000:Alice Index"));
            st.identities
                .push(make_id(0xBB, "FP1-20261222-1-11223344-1000:Alice Thumb"));
            st.identities.push(make_id(0xCC, "legacy-unowned-print"));
        }
        let backend = SepBioBackend::with_dev(fake);

        let unowned = backend.list_enrolled(0).unwrap();
        assert_eq!(unowned.len(), 1);
        assert_eq!(unowned[0].label, "legacy-unowned-print");
        assert_eq!(unowned[0].owner_uid, None);

        let alice = backend.list_enrolled(1000).unwrap();
        assert_eq!(alice.len(), 2);

        assert_eq!(backend.delete_all(1000).unwrap(), 2);
        assert!(backend.list_enrolled(1000).unwrap().is_empty());
        assert_eq!(backend.list_enrolled(0).unwrap().len(), 1);
        assert_eq!(backend.delete_all(0).unwrap(), 1);
        assert!(backend.list_enrolled(0).unwrap().is_empty());
    }

    #[test]
    fn verify_with_zero_enrolled_prints_returns_not_found_without_touching_sensor() {
        let fake = FakeSepBioDev::new();
        let backend = SepBioBackend::with_dev(fake);
        assert_eq!(backend.verify_begin(1000), Err(BackendError::NotFound));
        assert_eq!(backend.verify_begin(0), Err(BackendError::NotFound));
        assert_eq!(
            backend.dev.state.lock().unwrap().verify_start_calls,
            0,
            "IOC_VERIFY_START must never be called when uid has 0 enrolled prints"
        );
    }

    #[test]
    fn cancel_error_invalidates_cached_handle_while_enoent_is_benign() {
        let fake = FakeSepBioDev::new();
        let backend = SepBioBackend::with_dev(fake);

        backend.dev.state.lock().unwrap().cancel_err = Some(DevErrno::Enoent);
        assert_eq!(backend.cancel(), Ok(()));
        assert_eq!(backend.dev.state.lock().unwrap().invalidate_count, 0);

        backend.dev.state.lock().unwrap().cancel_err = Some(DevErrno::Eio);
        assert!(matches!(backend.cancel(), Err(BackendError::Internal(_))));
        assert_eq!(backend.dev.state.lock().unwrap().invalidate_count, 1);
    }

    #[test]
    fn repeatable_ioctls_retry_eintr_and_eagain_and_map_enodev_to_disconnected() {
        let fake = FakeSepBioDev::new();
        {
            let mut st = fake.state.lock().unwrap();
            st.info_transient_errs.push_back(DevErrno::Eintr);
            st.info_transient_errs.push_back(DevErrno::Eagain);
            st.list_transient_errs.push_back(DevErrno::Eintr);
            st.identities
                .push(make_id(0xAA, "FP1-20261222-7-aabbccdd-1000:Alice Index"));
        }
        let backend = SepBioBackend::with_dev(fake);
        assert!(backend.status().unwrap().sensor_present);
        assert_eq!(backend.list_enrolled(1000).unwrap().len(), 1);

        // ENODEV during verify_poll maps cleanly to "disconnected" and invalidates handle.
        backend.verify_begin(1000).unwrap();
        backend
            .dev
            .state
            .lock()
            .unwrap()
            .verify_poll_errs
            .push_back(DevErrno::Enodev);
        let mut evs = Vec::new();
        backend
            .verify_poll_loop(&AtomicBool::new(false), None, &mut |e| evs.push(e))
            .unwrap();
        assert_eq!(
            evs,
            vec![VerifyEvent::Done {
                status: "disconnected".into(),
                id: String::new(),
                guidance: "none".into(),
            }]
        );
        assert_eq!(backend.dev.state.lock().unwrap().invalidate_count, 1);
    }

    #[test]
    fn verify_and_enroll_deadlines_use_clock_boottime_and_detect_sleep_drift() {
        // 1. Verify timeout on CLOCK_BOOTTIME (30 s) -> "timeout" + cancel.
        let fake = FakeSepBioDev::new();
        {
            let mut st = fake.state.lock().unwrap();
            st.identities
                .push(make_id(0xAA, "FP1-20261222-7-aabbccdd-1000:Alice Index"));
            st.verify_polls.push_back(VerifyPoll {
                state: uapi::STATE_PENDING,
                ..VerifyPoll::default()
            });
            // Advance both clocks by 30 s (no sleep drift, deadline expired).
            st.clock_steps
                .push_back((10_000_000_000 + VERIFY_TIMEOUT_NS, 10_000_000_000 + VERIFY_TIMEOUT_NS));
        }
        let backend = SepBioBackend::with_dev(fake);
        backend.verify_begin(1000).unwrap();
        let mut evs = Vec::new();
        backend
            .verify_poll_loop(&AtomicBool::new(false), None, &mut |e| evs.push(e))
            .unwrap();
        assert_eq!(
            evs,
            vec![VerifyEvent::Done {
                status: "timeout".into(),
                id: String::new(),
                guidance: "none".into(),
            }]
        );
        assert_eq!(backend.dev.state.lock().unwrap().cancel_count, 1);

        // 2. Sleep drift: CLOCK_BOOTTIME jumps +5 s while CLOCK_MONOTONIC stays fixed -> cancel + invalidate!
        let fake2 = FakeSepBioDev::new();
        {
            let mut st = fake2.state.lock().unwrap();
            st.identities
                .push(make_id(0xAA, "FP1-20261222-7-aabbccdd-1000:Alice Index"));
            st.verify_polls.push_back(VerifyPoll {
                state: uapi::STATE_PENDING,
                ..VerifyPoll::default()
            });
            st.clock_steps
                .push_back((15_000_000_000, 10_000_000_000));
        }
        let backend2 = SepBioBackend::with_dev(fake2);
        backend2.verify_begin(1000).unwrap();
        let mut evs2 = Vec::new();
        backend2
            .verify_poll_loop(&AtomicBool::new(false), None, &mut |e| evs2.push(e))
            .unwrap();
        assert_eq!(
            evs2,
            vec![VerifyEvent::Done {
                status: "cancelled".into(),
                id: String::new(),
                guidance: "none".into(),
            }]
        );
        assert_eq!(backend2.dev.state.lock().unwrap().cancel_count, 1);
        assert_eq!(backend2.dev.state.lock().unwrap().invalidate_count, 1);
    }

    #[test]
    fn enroll_deduplicates_unchanged_retries_with_poll_floor() {
        let fake = FakeSepBioDev::new();
        let backend = SepBioBackend::with_dev(fake);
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
                uuid: [0x22; uapi::UUID_LEN],
                guidance: uapi::GUIDANCE_NONE,
                progress_percent: 100,
            });
        }
        let start = Instant::now();
        let mut evs = Vec::new();
        backend
            .enroll_poll_loop(&AtomicBool::new(false), None, &mut |e| evs.push(e))
            .unwrap();
        assert!(
            start.elapsed() >= Duration::from_millis(12),
            "3 duplicate retries should incur at least 3x5ms poll floor, elapsed {:?}",
            start.elapsed()
        );
        // Only ONE retry Progress event + ONE Done event (3 duplicates suppressed!).
        assert_eq!(evs.len(), 2);
        assert_eq!(
            evs[0],
            EnrollEvent::Progress {
                stage: 0,
                stages_total: 36,
                progress_percent: 0,
                guidance: "center".into(),
                retry: true,
            }
        );
        assert!(matches!(evs[1], EnrollEvent::Done { ref status, .. } if status == "completed"));
    }

    #[test]
    fn verify_separates_intermediate_retry_from_terminal_done() {
        let fake = FakeSepBioDev::new();
        {
            let mut st = fake.state.lock().unwrap();
            st.identities
                .push(make_id(0xAA, "FP1-20261222-7-aabbccdd-1000:Alice Index"));
            st.verify_polls.push_back(VerifyPoll {
                state: uapi::STATE_PENDING,
                result: uapi::MATCH_NOT_COMPARED,
                status: uapi::STATUS_RETRY,
                guidance: uapi::GUIDANCE_TOO_FAST,
                ..VerifyPoll::default()
            });
            // Duplicate retry should be deduplicated.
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
                uuid: [0xAA; uapi::UUID_LEN],
                token: [0x55; uapi::TOKEN_LEN],
                deadline_ns: 1234,
            });
        }
        let backend = SepBioBackend::with_dev(fake);
        backend.verify_begin(1000).unwrap();
        let mut evs = Vec::new();
        backend
            .verify_poll_loop(&AtomicBool::new(false), None, &mut |e| evs.push(e))
            .unwrap();
        assert_eq!(
            evs,
            vec![
                VerifyEvent::Retry {
                    guidance: "too-fast".into(),
                },
                VerifyEvent::Done {
                    status: "matched".into(),
                    id: encode_uuid_hex(&[0xAA; uapi::UUID_LEN]),
                    guidance: "none".into(),
                }
            ]
        );
    }

    #[test]
    fn verify_downgrades_wrong_uid_match_and_nonzero_status() {
        let fake = FakeSepBioDev::new();
        {
            let mut st = fake.state.lock().unwrap();
            st.identities
                .push(make_id(0xAA, "FP1-20261222-7-aabbccdd-1000:Alice Index"));
            st.identities
                .push(make_id(0xBB, "FP1-20261222-1-11223344-1001:Bob Thumb"));
        }
        let backend = SepBioBackend::with_dev(fake);

        // Wrong UID uuid -> no_match.
        backend.verify_begin(1000).unwrap();
        backend.dev.state.lock().unwrap().verify_polls.push_back(VerifyPoll {
            state: uapi::STATE_DONE,
            result: uapi::MATCH_MATCH,
            status: 0,
            guidance: uapi::GUIDANCE_NONE,
            uuid: [0xBB; uapi::UUID_LEN],
            token: [0x77; uapi::TOKEN_LEN],
            deadline_ns: 0,
        });
        let mut evs = Vec::new();
        backend
            .verify_poll_loop(&AtomicBool::new(false), None, &mut |e| evs.push(e))
            .unwrap();
        assert_eq!(
            evs,
            vec![VerifyEvent::Done {
                status: "no_match".into(),
                id: String::new(),
                guidance: "none".into(),
            }]
        );

        // MATCH_MATCH with non-zero status -> failed.
        backend.verify_begin(1000).unwrap();
        backend.dev.state.lock().unwrap().verify_polls.push_back(VerifyPoll {
            state: uapi::STATE_DONE,
            result: uapi::MATCH_MATCH,
            status: uapi::STATUS_LOCKOUT,
            guidance: uapi::GUIDANCE_NONE,
            uuid: [0xAA; uapi::UUID_LEN],
            token: [0x77; uapi::TOKEN_LEN],
            deadline_ns: 0,
        });
        evs.clear();
        backend
            .verify_poll_loop(&AtomicBool::new(false), None, &mut |e| evs.push(e))
            .unwrap();
        assert_eq!(
            evs,
            vec![VerifyEvent::Done {
                status: "failed".into(),
                id: String::new(),
                guidance: "none".into(),
            }]
        );
    }

    #[test]
    fn getrandom_returns_non_zero_bytes() {
        let a = read_random_bytes::<32>().unwrap();
        let b = read_random_bytes::<32>().unwrap();
        assert!(a.iter().any(|&x| x != 0));
        assert_ne!(a, b);
    }

    #[test]
    fn parse_kernel_label_does_not_consult_etc_passwd() {
        let mut raw = [0u8; uapi::LABEL_LEN];
        let text = b"FP1-20261222-7-aabbccdd-root";
        raw[..text.len()].copy_from_slice(text);
        assert_eq!(parse_kernel_label(&raw), (None, 7, "root".to_string()));
    }

    #[test]
    fn cleanup_aborted_enroll_deletes_only_matching_tag_print() {
        let fake = FakeSepBioDev::new();
        {
            let mut st = fake.state.lock().unwrap();
            st.identities
                .push(make_id(0xAA, "FP1-20261222-1-11111111-1000:Existing Thumb"));
        }
        let backend = SepBioBackend::with_dev(fake);

        // Start enrollment (FakeSepBioDev inserts the enrolled identity with the generated tag).
        backend.enroll_begin(1000, "Aborted Index").unwrap();
        assert_eq!(backend.list_enrolled(1000).unwrap().len(), 2);

        // Abort cleanup must delete ONLY the new tagged print, leaving Existing Thumb intact.
        assert_eq!(backend.cleanup_aborted_enroll(1000), Ok(true));
        let remaining = backend.list_enrolled(1000).unwrap();
        assert_eq!(remaining.len(), 1);
        assert_eq!(remaining[0].label, "Existing Thumb");
    }

    #[test]
    fn verify_begin_without_verify_account_returns_internal() {
        let fake = FakeSepBioDev::new();
        {
            let mut st = fake.state.lock().unwrap();
            st.verify_account = false;
            st.identities
                .push(make_id(0xAA, "FP1-20261222-7-aabbccdd-1000:Alice Index"));
        }
        let backend = SepBioBackend::with_dev(fake);
        assert_eq!(
            backend.verify_begin(1000),
            Err(BackendError::Internal(
                "per-account verification is not supported by this kernel".into()
            ))
        );
    }
}
