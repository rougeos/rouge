// SPDX-License-Identifier: MIT
//! Direct `/dev/sep-bio` v5 backend (`SepBioBackend`) talking directly to the
//! Linux 7.4.0 kernel ioctl interface without any external helper process,
//! plus a deterministic `MockBiometricsBackend` gated behind `#[cfg(feature = "mock")]`.

use std::fmt;
use std::fs::{File, OpenOptions};
#[cfg(not(target_os = "linux"))]
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use crate::uapi::{
    self, guidance_name, Delete, EnrolPoll, EnrolStart, Info, List, Lockout, VerifyPoll,
    VerifyStart, WipingEnrolStart, WipingVerifyPoll, WipingVerifyStart,
};

/// Maximum length in bytes of a user-provided fingerprint label.
pub const MAX_USER_LABEL_LEN: usize = 64;

/// Maximum duration for a single enrollment session before timing out.
const ENROLL_TIMEOUT: Duration = Duration::from_secs(120);

/// Maximum duration for a single verification session before timing out.
const VERIFY_TIMEOUT: Duration = Duration::from_secs(60);

/// `poll(2)` slice duration so cancellation and timeouts are checked promptly.
const POLL_SLICE_MS: i32 = 250;

/// Minimum delay between two consecutive readable poll iterations that produced
/// no new progress/event, preventing 100% CPU busy-spinning on a hot-readable fd.
const NO_PROGRESS_POLL_FLOOR: Duration = Duration::from_millis(5);

/// Status snapshot exposed by `io.rouge.Biometrics.Status()`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeviceStatus {
    pub interface_version: u32,
    pub sensor_present: bool,
    pub sensor_name: String,
    pub enrolled_count: u32,
    pub capacity: u32,
    pub enroll_stages: u32,
    pub verify_account_supported: bool,
    pub locked_out: bool,
    pub lockout_failures: u32,
    pub lockout_after_boot: bool,
    pub lockout_failed_attempts: bool,
}

impl Default for DeviceStatus {
    fn default() -> Self {
        Self {
            interface_version: uapi::IFACE_VERSION,
            sensor_present: false,
            sensor_name: "none".to_string(),
            enrolled_count: 0,
            capacity: uapi::SEP_USER_CAPACITY as u32,
            enroll_stages: uapi::ENROL_MAX_CAPTURES,
            verify_account_supported: false,
            locked_out: false,
            lockout_failures: 0,
            lockout_after_boot: false,
            lockout_failed_attempts: false,
        }
    }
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

/// Terminal or retry verification event emitted during verification.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum VerifyEvent {
    Result {
        status: String,
        matched: bool,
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
    PermissionDenied(String),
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
            BackendError::PermissionDenied(s) => write!(f, "permission denied: {s}"),
            BackendError::InvalidArg(s) => write!(f, "invalid argument: {s}"),
            BackendError::Internal(s) => write!(f, "backend error: {s}"),
        }
    }
}

impl std::error::Error for BackendError {}

/// High-level biometric backend interface powering `io.rouge.Biometrics`.
pub trait BiometricsBackend: Send + Sync {
    fn status(&self) -> Result<DeviceStatus, BackendError>;
    fn list_enrolled(&self, uid: u32) -> Result<Vec<EnrolledPrint>, BackendError>;
    fn enroll_begin(&self, uid: u32, label: &str) -> Result<(), BackendError>;
    fn enroll_poll_loop(
        &self,
        cancel: &AtomicBool,
        on_event: &mut dyn FnMut(EnrollEvent),
    ) -> Result<(), BackendError>;
    fn verify_begin(&self, uid: u32) -> Result<(), BackendError>;
    fn verify_poll_loop(
        &self,
        cancel: &AtomicBool,
        on_event: &mut dyn FnMut(VerifyEvent),
    ) -> Result<(), BackendError>;
    fn cancel(&self) -> Result<(), BackendError>;
    fn delete(&self, uid: u32, id_hex: &str) -> Result<(), BackendError>;
    fn delete_all(&self, uid: u32) -> Result<(), BackendError>;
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
    for i in 0..uapi::UUID_LEN {
        let hi = hex_nibble(bytes[i * 2])?;
        let lo = hex_nibble(bytes[i * 2 + 1])?;
        out[i] = (hi << 4) | lo;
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
        return Err(BackendError::InvalidArg("finger slot out of range 1..=10".into()));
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
        return Err(BackendError::InvalidArg("formatted kernel label too long".into()));
    }
    let mut buf = [0u8; uapi::LABEL_LEN];
    buf[..raw.len()].copy_from_slice(raw);
    Ok(buf)
}

/// Parses a NUL-terminated kernel identity label back into `(owner_uid, finger, display_label)`.
pub fn parse_kernel_label(raw: &[u8; uapi::LABEL_LEN]) -> (Option<u32>, u32, String) {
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
        let tail = &text[24..];
        if let Some((uid_part, label_part)) = tail.split_once(':') {
            if let Ok(uid) = uid_part.parse::<u32>() {
                return (Some(uid), finger, label_part.to_string());
            }
        }
        // Fallback for FP1 labels carrying a username instead of uid:label.
        if let Some(uid) = resolve_passwd_uid(tail) {
            return (Some(uid), finger, tail.to_string());
        }
        return (None, finger, tail.to_string());
    }

    (None, 0, text)
}

fn resolve_passwd_uid(username: &str) -> Option<u32> {
    if username.is_empty() {
        return None;
    }
    let contents = std::fs::read_to_string("/etc/passwd").ok()?;
    for line in contents.lines() {
        let mut parts = line.split(':');
        let name = parts.next()?;
        let _pw = parts.next()?;
        let uid_s = parts.next()?;
        if name == username {
            return uid_s.parse::<u32>().ok();
        }
    }
    None
}

fn utc_yyyymmdd() -> [u8; 8] {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    // Howard Hinnant civil-from-days algorithm (UTC, zero external crates).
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
fn read_random_bytes<const N: usize>() -> Result<[u8; N], BackendError> {
    extern "C" {
        fn getrandom(buf: *mut u8, buflen: usize, flags: core::ffi::c_uint) -> isize;
    }
    const EINTR: i32 = 4;
    let mut buf = [0u8; N];
    let mut filled = 0usize;
    while filled < N {
        // SAFETY: `buf[filled..]` is valid writable storage of length `N - filled`.
        let rc = unsafe { getrandom(buf[filled..].as_mut_ptr(), N - filled, 0) };
        if rc < 0 {
            let err = std::io::Error::last_os_error();
            if err.raw_os_error() == Some(EINTR) {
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
fn read_random_bytes<const N: usize>() -> Result<[u8; N], BackendError> {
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
// Low-level /dev/sep-bio ioctl transport trait (Linux + unit-testable fake)
// ============================================================================

/// Poll readiness outcome from `poll(2)` on `/dev/sep-bio`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PollReady {
    Timeout,
    Readable,
    Disconnected,
}

/// Linux errno wrapper for `/dev/sep-bio` ioctls.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DevErrno {
    Eperm,
    Enoent,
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
            1 => DevErrno::Eperm,
            2 => DevErrno::Enoent,
            5 => DevErrno::Eio,
            11 => DevErrno::Eagain,
            16 => DevErrno::Ebusy,
            19 => DevErrno::Enodev,
            22 => DevErrno::Einval,
            25 => DevErrno::Enotty,
            28 => DevErrno::Enospc,
            30 => DevErrno::Erofs,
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
            DevErrno::Eperm => BackendError::Internal(format!("{op}: EPERM (needs CAP_SYS_ADMIN)")),
            DevErrno::Eio => BackendError::Internal(format!("{op}: EIO")),
            DevErrno::Eagain => BackendError::Internal(format!("{op}: EAGAIN")),
            DevErrno::Enotty => BackendError::Internal(format!("{op}: ENOTTY")),
            DevErrno::Other(n) => BackendError::Internal(format!("{op}: errno {n}")),
        }
    }
}

/// Low-level abstraction over `/dev/sep-bio` and `/dev/sep-bio-rearm` ioctls.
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
    fn wait_readable(&self, timeout_ms: i32) -> Result<PollReady, DevErrno>;
    fn sensor_name_hint(&self) -> Option<String>;
}

// ============================================================================
// Real Linux `/dev/sep-bio` v5 ioctl driver
// ============================================================================

/// Speaks directly to `/dev/sep-bio` and `/dev/sep-bio-rearm` via Linux ioctls.
pub struct LinuxSepBioDev {
    bio_path: PathBuf,
    rearm_path: PathBuf,
    sys_root: PathBuf,
    file: Mutex<Option<Arc<File>>>,
}

impl LinuxSepBioDev {
    pub fn new() -> Self {
        Self::with_paths(uapi::DEVICE_PATH, uapi::REARM_DEVICE_PATH, "/sys")
    }

    pub fn with_paths(
        bio_path: impl Into<PathBuf>,
        rearm_path: impl Into<PathBuf>,
        sys_root: impl Into<PathBuf>,
    ) -> Self {
        Self {
            bio_path: bio_path.into(),
            rearm_path: rearm_path.into(),
            sys_root: sys_root.into(),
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

    #[cfg(all(target_os = "linux", target_arch = "aarch64"))]
    const O_NOFOLLOW: i32 = 0o100000;
    #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
    const O_NOFOLLOW: i32 = 0o400000;
    #[cfg(all(target_os = "linux", not(any(target_arch = "aarch64", target_arch = "x86_64"))))]
    const O_NOFOLLOW: i32 = 0o400000;
    #[cfg(not(target_os = "linux"))]
    const O_NOFOLLOW: i32 = 0x0100;

    #[cfg(target_os = "linux")]
    const O_CLOEXEC: i32 = 0o2000000;
    #[cfg(not(target_os = "linux"))]
    const O_CLOEXEC: i32 = 0x1000000;

    let file = OpenOptions::new()
        .read(true)
        .write(writable)
        .custom_flags(O_NOFOLLOW | O_CLOEXEC)
        .open(path)
        .map_err(|e| match e.raw_os_error() {
            Some(2) => DevErrno::Enodev,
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

    #[cfg(target_env = "musl")]
    extern "C" {
        fn ioctl(fd: core::ffi::c_int, request: core::ffi::c_int, ...) -> core::ffi::c_int;
    }
    #[cfg(not(target_env = "musl"))]
    extern "C" {
        fn ioctl(fd: core::ffi::c_int, request: core::ffi::c_ulong, ...) -> core::ffi::c_int;
    }

    // SAFETY: `file` is an open `/dev/sep-bio*` char device and `arg` points to
    // the exact `#[repr(C)]` UAPI struct matching `cmd` (or null for `_IO`).
    let ret = unsafe {
        #[cfg(target_env = "musl")]
        {
            ioctl(file.as_raw_fd(), cmd as core::ffi::c_int, arg)
        }
        #[cfg(not(target_env = "musl"))]
        {
            ioctl(file.as_raw_fd(), cmd as core::ffi::c_ulong, arg)
        }
    };
    if ret < 0 {
        let code = std::io::Error::last_os_error().raw_os_error().unwrap_or(5);
        return Err(DevErrno::from_raw(code));
    }
    Ok(())
}

#[cfg(not(target_os = "linux"))]
fn run_ioctl<T>(_file: &File, _cmd: u32, _arg: *mut T) -> Result<(), DevErrno> {
    Err(DevErrno::Enodev)
}

#[cfg(target_os = "linux")]
fn poll_fd(file: &File, timeout_ms: i32) -> Result<PollReady, DevErrno> {
    use std::os::unix::io::AsRawFd;

    const POLLIN: core::ffi::c_short = 0x0001;
    const POLLERR: core::ffi::c_short = 0x0008;
    const POLLHUP: core::ffi::c_short = 0x0010;
    const POLLNVAL: core::ffi::c_short = 0x0020;

    #[repr(C)]
    struct PollFd {
        fd: core::ffi::c_int,
        events: core::ffi::c_short,
        revents: core::ffi::c_short,
    }

    extern "C" {
        fn poll(fds: *mut PollFd, nfds: core::ffi::c_ulong, timeout: core::ffi::c_int)
            -> core::ffi::c_int;
    }

    let mut pfd = PollFd {
        fd: file.as_raw_fd(),
        events: POLLIN,
        revents: 0,
    };
    // SAFETY: valid single-element `PollFd` slice.
    let rc = unsafe { poll(&mut pfd, 1, timeout_ms) };
    if rc < 0 {
        let code = std::io::Error::last_os_error().raw_os_error().unwrap_or(5);
        if code == 4 {
            // EINTR: treat as slice timeout so caller checks cancel flag.
            return Ok(PollReady::Timeout);
        }
        return Err(DevErrno::from_raw(code));
    }
    if rc == 0 {
        return Ok(PollReady::Timeout);
    }
    if (pfd.revents & (POLLERR | POLLHUP | POLLNVAL)) != 0 {
        return Ok(PollReady::Disconnected);
    }
    if (pfd.revents & POLLIN) != 0 {
        return Ok(PollReady::Readable);
    }
    Ok(PollReady::Timeout)
}

#[cfg(not(target_os = "linux"))]
fn poll_fd(_file: &File, _timeout_ms: i32) -> Result<PollReady, DevErrno> {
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
            Err(e) => Err(e),
        }
    }

    fn delete(&self, req: &Delete) -> Result<(), DevErrno> {
        let mut copy = *req;
        self.ioctl_bio(uapi::IOC_DELETE, &mut copy)
    }

    fn lockout_state(&self) -> Result<Lockout, DevErrno> {
        let mut lo = Lockout::default();
        match self.ioctl_bio(uapi::IOC_LOCKOUT_STATE, &mut lo) {
            Ok(()) => return Ok(lo),
            Err(DevErrno::Enotty) => {}
            Err(e) => return Err(e),
        }
        // Fallback for older kernels that expose IOC_LOCKOUT_STATE only on /dev/sep-bio-rearm.
        let rearm = open_chardev_nofollow(&self.rearm_path, false)?;
        run_ioctl(&rearm, uapi::IOC_LOCKOUT_STATE, &mut lo)?;
        Ok(lo)
    }

    fn wait_readable(&self, timeout_ms: i32) -> Result<PollReady, DevErrno> {
        let file = self.open_device_handle()?;
        let ready = poll_fd(&file, timeout_ms)?;
        if ready == PollReady::Disconnected {
            self.drop_cached_handle();
        }
        Ok(ready)
    }

    fn sensor_name_hint(&self) -> Option<String> {
        // Inspect only the exact driver-bound sysfs diag directory.
        let driver_dir = self.sys_root.join("bus/platform/drivers/apple_sep");
        let entries = std::fs::read_dir(&driver_dir).ok()?;
        for ent in entries.flatten() {
            let diag = ent.path().join("diag");
            if !diag.is_dir() {
                continue;
            }
            let builtin = std::fs::read_to_string(diag.join("sensor"))
                .ok()
                .map(|s| s.trim() == "online")
                .unwrap_or(false);
            let external = std::fs::read_to_string(diag.join("stac"))
                .ok()
                .map(|s| s.trim() == "online")
                .unwrap_or(false);
            return match (builtin, external) {
                (true, true) => Some("Apple Touch ID (built-in + external)".to_string()),
                (true, false) => Some("Apple Touch ID (built-in)".to_string()),
                (false, true) => Some("Apple Touch ID (external)".to_string()),
                (false, false) => None,
            };
        }
        None
    }
}

// ============================================================================
// SepBioBackend<D>: Direct `/dev/sep-bio` v5 state machine
// ============================================================================

/// Production backend speaking directly to `/dev/sep-bio` v5.
pub struct SepBioBackend<D: BioIoctl = LinuxSepBioDev> {
    dev: D,
    active_verify_uuids: Mutex<Vec<[u8; uapi::UUID_LEN]>>,
}

impl SepBioBackend<LinuxSepBioDev> {
    pub fn new() -> Self {
        Self {
            dev: LinuxSepBioDev::new(),
            active_verify_uuids: Mutex::new(Vec::new()),
        }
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
        if self.armed {
            let _ = self.dev.cancel();
        }
    }
}

impl<D: BioIoctl> SepBioBackend<D> {
    pub fn with_dev(dev: D) -> Self {
        Self {
            dev,
            active_verify_uuids: Mutex::new(Vec::new()),
        }
    }

    fn checked_list_slice<'a>(list: &'a List) -> Result<&'a [uapi::Identity], BackendError> {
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
            .dev
            .list()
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
            .dev
            .get_info()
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
        let info = match self.read_checked_info() {
            Ok(i) => i,
            Err(BackendError::NoSensor) => return Ok(DeviceStatus::default()),
            Err(e) => return Err(e),
        };
        let lockout = self
            .dev
            .lockout_state()
            .map_err(|e| e.into_backend_error("IOC_LOCKOUT_STATE"))?;
        let sensor_present = info.sensor_present != 0;
        let sensor_name = if sensor_present {
            self.dev
                .sensor_name_hint()
                .unwrap_or_else(|| "Apple Touch ID".to_string())
        } else {
            "none".to_string()
        };
        let enrolled_count = if (info.reserved[0] & uapi::INFO_LIVE_COUNT_VALID) != 0 {
            info.reserved[1]
        } else {
            info.enrolled
        };
        Ok(DeviceStatus {
            interface_version: info.version,
            sensor_present,
            sensor_name,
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
        let all = self.read_all_identities()?;
        Ok(all
            .into_iter()
            .filter(|p| p.owner_uid == Some(uid))
            .collect())
    }

    fn enroll_begin(&self, uid: u32, label: &str) -> Result<(), BackendError> {
        if uid == u32::MAX {
            return Err(BackendError::InvalidArg("invalid uid".into()));
        }
        validate_label(label)?;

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
                let _ = self.dev.cancel();
            }
            return Err(e.into_backend_error("IOC_ENROL_START"));
        }
        Ok(())
    }

    fn enroll_poll_loop(
        &self,
        cancel: &AtomicBool,
        on_event: &mut dyn FnMut(EnrollEvent),
    ) -> Result<(), BackendError> {
        let mut cancel_guard = CancelOnDrop::new(&self.dev);
        let deadline = Instant::now() + ENROLL_TIMEOUT;
        let mut last_guidance = uapi::GUIDANCE_NONE;
        let mut last_progress: Option<(u32, u32, u32, u32)> = None;
        let mut consecutive_no_progress = false;

        loop {
            if cancel.load(Ordering::SeqCst) {
                let _ = self.dev.cancel();
                cancel_guard.disarm();
                on_event(EnrollEvent::Done {
                    status: "cancelled".to_string(),
                    id: String::new(),
                });
                return Ok(());
            }
            if Instant::now() >= deadline {
                let _ = self.dev.cancel();
                cancel_guard.disarm();
                on_event(EnrollEvent::Done {
                    status: "timeout".to_string(),
                    id: String::new(),
                });
                return Ok(());
            }

            match self.dev.wait_readable(POLL_SLICE_MS) {
                Ok(PollReady::Timeout) => {
                    consecutive_no_progress = false;
                    continue;
                }
                Ok(PollReady::Disconnected) => {
                    cancel_guard.disarm();
                    on_event(EnrollEvent::Done {
                        status: "disconnected".to_string(),
                        id: String::new(),
                    });
                    return Ok(());
                }
                Ok(PollReady::Readable) => {}
                Err(DevErrno::Enodev) => {
                    cancel_guard.disarm();
                    on_event(EnrollEvent::Done {
                        status: "disconnected".to_string(),
                        id: String::new(),
                    });
                    return Ok(());
                }
                Err(e) => return Err(e.into_backend_error("poll(enrol)")),
            }

            let poll = self
                .dev
                .enrol_poll()
                .map_err(|e| e.into_backend_error("IOC_ENROL_POLL"))?;
            let gname = guidance_name(poll.guidance).to_string();

            match poll.state {
                uapi::STATE_PENDING => {
                    if poll.status == uapi::STATUS_RETRY {
                        last_guidance = poll.guidance;
                        consecutive_no_progress = false;
                        on_event(EnrollEvent::Progress {
                            stage: poll.stage,
                            stages_total: poll.stages_total,
                            progress_percent: poll.progress_percent,
                            guidance: gname,
                            retry: true,
                        });
                    } else if poll.guidance != last_guidance {
                        last_guidance = poll.guidance;
                        consecutive_no_progress = false;
                        on_event(EnrollEvent::Progress {
                            stage: poll.stage,
                            stages_total: poll.stages_total,
                            progress_percent: poll.progress_percent,
                            guidance: gname,
                            retry: false,
                        });
                    } else {
                        if consecutive_no_progress {
                            std::thread::sleep(NO_PROGRESS_POLL_FLOOR);
                        }
                        consecutive_no_progress = true;
                    }
                }
                uapi::STATE_PROGRESS => {
                    let snap = (
                        poll.stage,
                        poll.progress_percent,
                        poll.guidance,
                        poll.status,
                    );
                    if last_progress == Some(snap) {
                        if consecutive_no_progress {
                            std::thread::sleep(NO_PROGRESS_POLL_FLOOR);
                        }
                        consecutive_no_progress = true;
                    } else {
                        last_progress = Some(snap);
                        last_guidance = poll.guidance;
                        consecutive_no_progress = false;
                        on_event(EnrollEvent::Progress {
                            stage: poll.stage,
                            stages_total: poll.stages_total,
                            progress_percent: poll.progress_percent,
                            guidance: gname,
                            retry: poll.status == uapi::STATUS_RETRY,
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
                        uapi::STATUS_TOO_MANY => "too-many",
                        uapi::STATUS_TIMEOUT => "timeout",
                        uapi::STATUS_LOCKOUT => "lockout",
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

        let info = self.read_checked_info()?;
        if info.sensor_present == 0 {
            return Err(BackendError::NoSensor);
        }

        // Always require kernel-side per-account verification so VerifyStart never
        // acts as an enrollment-presence oracle for other users and never opens a
        // cross-user matching window.
        let verify_account_supported = (info.reserved[0] & uapi::INFO_VERIFY_ACCOUNT) != 0;
        if !verify_account_supported {
            return Err(BackendError::PermissionDenied(
                "per-account verification is not supported by this kernel".into(),
            ));
        }

        // Fail closed when lockout query fails or lockout is active.
        let lo = self
            .dev
            .lockout_state()
            .map_err(|e| e.into_backend_error("IOC_LOCKOUT_STATE"))?;
        if lo.locked != 0 {
            return Err(BackendError::Lockout);
        }

        let list = self
            .dev
            .list()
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

        let deadline = Instant::now() + VERIFY_TIMEOUT;
        let mut consecutive_no_progress = false;

        loop {
            if cancel.load(Ordering::SeqCst) {
                let _ = self.dev.cancel();
                cancel_guard.disarm();
                on_event(VerifyEvent::Result {
                    status: "cancelled".to_string(),
                    matched: false,
                    id: String::new(),
                    guidance: "none".to_string(),
                });
                return Ok(());
            }
            if Instant::now() >= deadline {
                let _ = self.dev.cancel();
                cancel_guard.disarm();
                on_event(VerifyEvent::Result {
                    status: "timeout".to_string(),
                    matched: false,
                    id: String::new(),
                    guidance: "none".to_string(),
                });
                return Ok(());
            }

            match self.dev.wait_readable(POLL_SLICE_MS) {
                Ok(PollReady::Timeout) => {
                    consecutive_no_progress = false;
                    continue;
                }
                Ok(PollReady::Disconnected) => {
                    cancel_guard.disarm();
                    on_event(VerifyEvent::Result {
                        status: "disconnected".to_string(),
                        matched: false,
                        id: String::new(),
                        guidance: "none".to_string(),
                    });
                    return Ok(());
                }
                Ok(PollReady::Readable) => {}
                Err(DevErrno::Enodev) => {
                    cancel_guard.disarm();
                    on_event(VerifyEvent::Result {
                        status: "disconnected".to_string(),
                        matched: false,
                        id: String::new(),
                        guidance: "none".to_string(),
                    });
                    return Ok(());
                }
                Err(e) => return Err(e.into_backend_error("poll(verify)")),
            }

            // `poll` is wrapped in `WipingVerifyPoll` so `token` and `uuid`
            // are unconditionally wiped on drop and never logged or emitted.
            let poll = self
                .dev
                .verify_poll()
                .map_err(|e| e.into_backend_error("IOC_VERIFY_POLL"))?;
            let gname = guidance_name(poll.0.guidance).to_string();

            match poll.0.state {
                uapi::STATE_PENDING | uapi::STATE_PROGRESS => {
                    if consecutive_no_progress {
                        std::thread::sleep(NO_PROGRESS_POLL_FLOOR);
                    }
                    consecutive_no_progress = true;
                    continue;
                }
                uapi::STATE_DONE => {
                    cancel_guard.disarm();
                    // Driver contract: a clean local match sets state == STATE_DONE, result == MATCH_MATCH, and status == 0.
                    match poll.0.result {
                        uapi::MATCH_MATCH if poll.0.status == 0 => {
                            let valid_uuid = poll.0.uuid != [0u8; uapi::UUID_LEN];
                            let valid_token = poll.0.token != [0u8; uapi::TOKEN_LEN];
                            if valid_uuid && valid_token {
                                if allowed_uuids.contains(&poll.0.uuid) {
                                    let id = encode_uuid_hex(&poll.0.uuid);
                                    on_event(VerifyEvent::Result {
                                        status: "match".to_string(),
                                        matched: true,
                                        id,
                                        guidance: gname,
                                    });
                                } else {
                                    on_event(VerifyEvent::Result {
                                        status: "no-match".to_string(),
                                        matched: false,
                                        id: String::new(),
                                        guidance: gname,
                                    });
                                }
                            } else {
                                on_event(VerifyEvent::Result {
                                    status: "failed".to_string(),
                                    matched: false,
                                    id: String::new(),
                                    guidance: gname,
                                });
                            }
                        }
                        uapi::MATCH_NO_MATCH => {
                            on_event(VerifyEvent::Result {
                                status: "no-match".to_string(),
                                matched: false,
                                id: String::new(),
                                guidance: gname,
                            });
                        }
                        _ => {
                            on_event(VerifyEvent::Result {
                                status: "failed".to_string(),
                                matched: false,
                                id: String::new(),
                                guidance: gname,
                            });
                        }
                    }
                    return Ok(());
                }
                uapi::STATE_FAILED => {
                    cancel_guard.disarm();
                    let status = match poll.0.status {
                        uapi::STATUS_LOCKOUT => "lockout",
                        uapi::STATUS_RETRY => "retry",
                        uapi::STATUS_TIMEOUT => "timeout",
                        uapi::STATUS_SENSOR => "disconnected",
                        uapi::STATUS_LOCAL if cancel.load(Ordering::SeqCst) => "cancelled",
                        _ => "failed",
                    };
                    on_event(VerifyEvent::Result {
                        status: status.to_string(),
                        matched: false,
                        id: String::new(),
                        guidance: gname,
                    });
                    return Ok(());
                }
                _ => {
                    // Unknown state: keep `cancel_guard` armed so the kernel session is cancelled.
                    on_event(VerifyEvent::Result {
                        status: "failed".to_string(),
                        matched: false,
                        id: String::new(),
                        guidance: gname,
                    });
                    return Ok(());
                }
            }
        }
    }

    fn cancel(&self) -> Result<(), BackendError> {
        self.dev
            .cancel()
            .map_err(|e| e.into_backend_error("IOC_CANCEL"))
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

    fn delete_all(&self, uid: u32) -> Result<(), BackendError> {
        if uid == u32::MAX {
            return Err(BackendError::InvalidArg("invalid uid".into()));
        }
        // Delete only prints owned by uid.
        let owned = self.list_enrolled(uid)?;
        for print in owned {
            let uuid = decode_uuid_hex(&print.id)?;
            self.dev
                .delete(&Delete { uuid })
                .map_err(|e| e.into_backend_error("IOC_DELETE"))?;
        }
        Ok(())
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
    use std::time::Duration;

    use super::*;

    pub const MOCK_LOCKOUT_THRESHOLD: u32 = 5;

    #[derive(Clone, Debug, PartialEq, Eq)]
    pub enum MockVerifyOutcome {
        Match(Option<String>),
        NoMatch,
        Retry,
        Lockout,
        Disconnected,
        SlowWaitMs(u64),
    }

    #[derive(Clone, Debug, PartialEq, Eq)]
    pub enum MockEnrollOutcome {
        Success,
        FailAtStage(u32),
        DisconnectAtStage(u32),
        SlowWaitMs(u64),
    }

    struct MockState {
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
        pending_verify: Option<u32>,
        verify_queue: VecDeque<MockVerifyOutcome>,
        enroll_queue: VecDeque<MockEnrollOutcome>,
    }

    #[derive(Clone)]
    pub struct MockBiometricsBackend {
        state: Arc<Mutex<MockState>>,
    }

    impl MockBiometricsBackend {
        pub fn new() -> Self {
            Self {
                state: Arc::new(Mutex::new(MockState {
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
                    pending_verify: None,
                    verify_queue: VecDeque::new(),
                    enroll_queue: VecDeque::new(),
                })),
            }
        }

        pub fn headless_desktop() -> Self {
            let m = Self::new();
            m.state.lock().unwrap().builtin_present = false;
            m
        }

        pub fn set_external_sensor(&self, present: bool) {
            self.state.lock().unwrap().external_present = present;
        }

        pub fn set_enroll_stages(&self, stages: u32) {
            self.state.lock().unwrap().enroll_stages = stages.max(1);
        }

        pub fn push_verify_outcome(&self, outcome: MockVerifyOutcome) {
            self.state.lock().unwrap().verify_queue.push_back(outcome);
        }

        pub fn push_enroll_outcome(&self, outcome: MockEnrollOutcome) {
            self.state.lock().unwrap().enroll_queue.push_back(outcome);
        }

        pub fn rearm(&self) {
            let mut st = self.state.lock().unwrap();
            st.locked_out = false;
            st.failures = 0;
            st.after_boot = false;
            st.failed_attempts_lockout = false;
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
            let sensor_present = st.builtin_present || st.external_present;
            let sensor_name = match (st.builtin_present, st.external_present) {
                (true, true) => "Apple Touch ID (built-in + external)".to_string(),
                (true, false) => "Apple Touch ID (built-in)".to_string(),
                (false, true) => "Apple Touch ID (external)".to_string(),
                (false, false) => "none".to_string(),
            };
            Ok(DeviceStatus {
                interface_version: uapi::IFACE_VERSION,
                sensor_present,
                sensor_name,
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
            let st = self.state.lock().unwrap();
            Ok(st
                .enrolled
                .iter()
                .filter(|p| p.owner_uid == Some(uid))
                .cloned()
                .collect())
        }

        fn enroll_begin(&self, uid: u32, label: &str) -> Result<(), BackendError> {
            validate_label(label)?;
            let mut st = self.state.lock().unwrap();
            if !(st.builtin_present || st.external_present) {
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

            if let MockEnrollOutcome::SlowWaitMs(ms) = outcome {
                let mut waited = 0u64;
                while waited < ms {
                    if cancel.load(Ordering::SeqCst) {
                        on_event(EnrollEvent::Done {
                            status: "cancelled".to_string(),
                            id: String::new(),
                        });
                        return Ok(());
                    }
                    thread::sleep(Duration::from_millis(10));
                    waited += 10;
                }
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
                id
            };
            on_event(EnrollEvent::Done {
                status: "completed".to_string(),
                id,
            });
            Ok(())
        }

        fn verify_begin(&self, uid: u32) -> Result<(), BackendError> {
            let mut st = self.state.lock().unwrap();
            if !(st.builtin_present || st.external_present) {
                return Err(BackendError::NoSensor);
            }
            if st.pending_enroll.is_some() || st.pending_verify.is_some() {
                return Err(BackendError::Busy);
            }
            if st.locked_out {
                return Err(BackendError::Lockout);
            }
            if !st.enrolled.iter().any(|p| p.owner_uid == Some(uid)) {
                return Err(BackendError::NotFound);
            }
            st.pending_verify = Some(uid);
            Ok(())
        }

        fn verify_poll_loop(
            &self,
            cancel: &AtomicBool,
            on_event: &mut dyn FnMut(VerifyEvent),
        ) -> Result<(), BackendError> {
            if cancel.load(Ordering::SeqCst) {
                on_event(VerifyEvent::Result {
                    status: "cancelled".to_string(),
                    matched: false,
                    id: String::new(),
                    guidance: "none".to_string(),
                });
                return Ok(());
            }
            let (uid, outcome) = {
                let mut st = self.state.lock().unwrap();
                let Some(uid) = st.pending_verify.take() else {
                    if cancel.load(Ordering::SeqCst) {
                        on_event(VerifyEvent::Result {
                            status: "cancelled".to_string(),
                            matched: false,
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

            if let MockVerifyOutcome::SlowWaitMs(ms) = outcome {
                let mut waited = 0u64;
                while waited < ms {
                    if cancel.load(Ordering::SeqCst) {
                        on_event(VerifyEvent::Result {
                            status: "cancelled".to_string(),
                            matched: false,
                            id: String::new(),
                            guidance: "none".to_string(),
                        });
                        return Ok(());
                    }
                    thread::sleep(Duration::from_millis(10));
                    waited += 10;
                }
            }

            if cancel.load(Ordering::SeqCst) {
                on_event(VerifyEvent::Result {
                    status: "cancelled".to_string(),
                    matched: false,
                    id: String::new(),
                    guidance: "none".to_string(),
                });
                return Ok(());
            }

            let ev = {
                let mut st = self.state.lock().unwrap();
                match outcome {
                    MockVerifyOutcome::Match(_) | MockVerifyOutcome::SlowWaitMs(_) => {
                        let id = match outcome {
                            MockVerifyOutcome::Match(Some(id)) => id,
                            _ => st
                                .enrolled
                                .iter()
                                .find(|p| p.owner_uid == Some(uid))
                                .map(|p| p.id.clone())
                                .unwrap_or_default(),
                        };
                        st.failures = 0;
                        VerifyEvent::Result {
                            status: "match".to_string(),
                            matched: true,
                            id,
                            guidance: "none".to_string(),
                        }
                    }
                    MockVerifyOutcome::NoMatch => {
                        st.failures += 1;
                        if st.failures >= MOCK_LOCKOUT_THRESHOLD {
                            st.locked_out = true;
                            st.failed_attempts_lockout = true;
                            VerifyEvent::Result {
                                status: "lockout".to_string(),
                                matched: false,
                                id: String::new(),
                                guidance: "none".to_string(),
                            }
                        } else {
                            VerifyEvent::Result {
                                status: "no-match".to_string(),
                                matched: false,
                                id: String::new(),
                                guidance: "none".to_string(),
                            }
                        }
                    }
                    MockVerifyOutcome::Retry => VerifyEvent::Result {
                        status: "retry".to_string(),
                        matched: false,
                        id: String::new(),
                        guidance: "center".to_string(),
                    },
                    MockVerifyOutcome::Lockout => {
                        st.locked_out = true;
                        st.failed_attempts_lockout = true;
                        st.failures = MOCK_LOCKOUT_THRESHOLD;
                        VerifyEvent::Result {
                            status: "lockout".to_string(),
                            matched: false,
                            id: String::new(),
                            guidance: "none".to_string(),
                        }
                    }
                    MockVerifyOutcome::Disconnected => VerifyEvent::Result {
                        status: "disconnected".to_string(),
                        matched: false,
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
            if st.pending_enroll.take().is_some() {
                let _ = st.enroll_queue.pop_front();
            }
            if st.pending_verify.take().is_some() {
                let _ = st.verify_queue.pop_front();
            }
            Ok(())
        }

        fn delete(&self, uid: u32, id_hex: &str) -> Result<(), BackendError> {
            let uuid = decode_uuid_hex(id_hex)?;
            let normalized = encode_uuid_hex(&uuid);
            let mut st = self.state.lock().unwrap();
            let before = st.enrolled.len();
            st.enrolled
                .retain(|p| !(p.owner_uid == Some(uid) && p.id == normalized));
            if st.enrolled.len() == before {
                return Err(BackendError::NotFound);
            }
            Ok(())
        }

        fn delete_all(&self, uid: u32) -> Result<(), BackendError> {
            let mut st = self.state.lock().unwrap();
            st.enrolled.retain(|p| p.owner_uid != Some(uid));
            Ok(())
        }
    }
}

// ============================================================================
// Unit tests exercising SepBioBackend directly against an in-memory v5 ioctl
// state machine (runs under default features AND --features mock!)
// ============================================================================

#[cfg(test)]
mod tests {
    use std::collections::VecDeque;

    use super::*;
    use crate::uapi::Identity;

    /// In-memory v5 `/dev/sep-bio` ioctl fake for unit tests.
    struct FakeSepBioDev {
        state: Mutex<FakeBioState>,
    }

    struct FakeBioState {
        sensor_present: bool,
        verify_account: bool,
        store_writable: bool,
        identities: Vec<Identity>,
        override_list_count: Option<u32>,
        lockout: Lockout,
        lockout_err: Option<DevErrno>,
        enrol_start_err: Option<DevErrno>,
        enrol_poll_err: Option<DevErrno>,
        verify_poll_err: Option<DevErrno>,
        enrol_polls: VecDeque<EnrolPoll>,
        verify_polls: VecDeque<VerifyPoll>,
        last_verify_start: Option<VerifyStart>,
        prepared_count: u32,
        cancelled: bool,
        cancel_count: u32,
    }

    impl FakeSepBioDev {
        fn new() -> Self {
            Self {
                state: Mutex::new(FakeBioState {
                    sensor_present: true,
                    verify_account: true,
                    store_writable: true,
                    identities: Vec::new(),
                    override_list_count: None,
                    lockout: Lockout::default(),
                    lockout_err: None,
                    enrol_start_err: None,
                    enrol_poll_err: None,
                    verify_poll_err: None,
                    enrol_polls: VecDeque::new(),
                    verify_polls: VecDeque::new(),
                    last_verify_start: None,
                    prepared_count: 0,
                    cancelled: false,
                    cancel_count: 0,
                }),
            }
        }

        /// Validates an `EnrolStart` request against the v5 UAPI format.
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
            let st = self.state.lock().unwrap();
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
            let st = self.state.lock().unwrap();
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
            if !st.sensor_present {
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
            if !st.sensor_present {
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
            if let Some(err) = st.enrol_poll_err {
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
            if !st.sensor_present {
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
            // Nonce must come from /dev/urandom (not all zero).
            assert!(req.nonce.iter().any(|&b| b != 0));
            st.last_verify_start = Some(*req);
            st.cancelled = false;
            Ok(())
        }

        fn verify_poll(&self) -> Result<WipingVerifyPoll, DevErrno> {
            let mut st = self.state.lock().unwrap();
            if let Some(err) = st.verify_poll_err {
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

        fn wait_readable(&self, _timeout_ms: i32) -> Result<PollReady, DevErrno> {
            Ok(PollReady::Readable)
        }

        fn sensor_name_hint(&self) -> Option<String> {
            Some("Apple Touch ID (built-in)".to_string())
        }
    }

    #[test]
    fn kernel_enrol_label_passes_bio_rs_validation_and_roundtrips() {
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

        // Slot 10 encodes as 'A'.
        let label10 = format_kernel_enrol_label(
            1001,
            10,
            "right-little-finger",
            [0xaa, 0xbb, 0xcc, 0xdd],
            *b"20261222",
        )
        .unwrap();
        let req10 = EnrolStart {
            flags: 0,
            account_uid: 1001,
            finger: 10,
            reserved: 0,
            label: label10,
        };
        assert!(FakeSepBioDev::validate_enrol_request(&req10).is_ok());
        assert_eq!(label10[13], b'A');
    }

    #[test]
    fn sep_bio_backend_enroll_verify_delete_and_multiuser_isolation() {
        let fake = FakeSepBioDev::new();
        let backend = SepBioBackend::with_dev(fake);

        let st = backend.status().unwrap();
        assert_eq!(st.interface_version, 5);
        assert!(st.sensor_present);
        assert_eq!(st.capacity, 3);
        assert_eq!(st.enroll_stages, 36);
        assert!(st.verify_account_supported);
        assert!(!st.locked_out);

        // Enroll for UID 1000 and UID 1001.
        let cancel = AtomicBool::new(false);
        backend.enroll_begin(1000, "Right Index").unwrap();
        let mut evs = Vec::new();
        backend
            .enroll_poll_loop(&cancel, &mut |e| evs.push(e))
            .unwrap();
        assert_eq!(evs.len(), 3);
        assert!(matches!(
            evs[0],
            EnrollEvent::Progress {
                retry: true,
                ref guidance,
                ..
            } if guidance == "center"
        ));
        assert!(matches!(
            evs[1],
            EnrollEvent::Progress {
                stage: 1,
                retry: false,
                ..
            }
        ));
        let uid1000_id = match &evs[2] {
            EnrollEvent::Done { status, id } => {
                assert_eq!(status, "completed");
                assert_eq!(id.len(), 32);
                id.clone()
            }
            other => panic!("unexpected done event: {other:?}"),
        };

        backend.enroll_begin(1001, "Left Thumb").unwrap();
        backend.enroll_poll_loop(&cancel, &mut |_| {}).unwrap();

        let p1000 = backend.list_enrolled(1000).unwrap();
        let p1001 = backend.list_enrolled(1001).unwrap();
        assert_eq!(p1000.len(), 1);
        assert_eq!(p1001.len(), 1);
        assert_eq!(p1000[0].label, "Right Index");
        assert_eq!(p1001[0].label, "Left Thumb");

        // UID 1000 cannot delete UID 1001's UUID.
        assert_eq!(backend.delete(1000, &p1001[0].id), Err(BackendError::NotFound));

        // Verify for UID 1000 sends VERIFY_ACCOUNT + account_uid=1000 and handles match cleanly.
        backend.verify_begin(1000).unwrap();
        {
            let mut st = backend.dev.state.lock().unwrap();
            let vs = st.last_verify_start.unwrap();
            assert_eq!(vs.flags, uapi::VERIFY_ACCOUNT);
            assert_eq!(vs.account_uid, 1000);
            st.verify_polls.push_back(VerifyPoll {
                state: uapi::STATE_DONE,
                result: uapi::MATCH_MATCH,
                status: 0,
                guidance: uapi::GUIDANCE_NONE,
                uuid: [0x10; uapi::UUID_LEN],
                token: [0x99; uapi::TOKEN_LEN],
                deadline_ns: 12345,
            });
        }
        let mut vevs = Vec::new();
        backend
            .verify_poll_loop(&cancel, &mut |e| vevs.push(e))
            .unwrap();
        assert_eq!(
            vevs,
            vec![VerifyEvent::Result {
                status: "match".to_string(),
                matched: true,
                id: uid1000_id,
                guidance: "none".to_string(),
            }]
        );

        // Lockout blocks verify_begin immediately (fail closed).
        backend.dev.state.lock().unwrap().lockout = Lockout {
            locked: 1,
            failures: 5,
            reserved: 0,
            flags: uapi::LOCKOUT_FLAG_FAILED_ATTEMPTS,
        };
        assert_eq!(backend.verify_begin(1000), Err(BackendError::Lockout));

        // DeleteAll(1000) deletes ONLY UID 1000's print, leaving UID 1001 intact!
        backend.delete_all(1000).unwrap();
        assert!(backend.list_enrolled(1000).unwrap().is_empty());
        assert_eq!(backend.list_enrolled(1001).unwrap().len(), 1);
    }

    #[test]
    fn read_only_store_maps_to_readonly_error() {
        let fake = FakeSepBioDev::new();
        fake.state.lock().unwrap().store_writable = false;
        let backend = SepBioBackend::with_dev(fake);
        assert_eq!(
            backend.enroll_begin(1000, "Index"),
            Err(BackendError::ReadOnlyStore)
        );
    }

    #[test]
    fn r4_always_refuses_verify_begin_without_verify_account() {
        let fake = FakeSepBioDev::new();
        let make_id = |uuid: u8, text: &str| -> Identity {
            let mut id = Identity::default();
            id.uuid = [uuid; uapi::UUID_LEN];
            id.label[..text.len()].copy_from_slice(text.as_bytes());
            id
        };
        {
            let mut st = fake.state.lock().unwrap();
            st.verify_account = false;
            st.identities.push(make_id(
                0xAA,
                "FP1-20261222-7-aabbccdd-1000:Alice Index",
            ));
        }
        let backend = SepBioBackend::with_dev(fake);

        // R4: Even when ONLY target_uid (Alice, 1000) has prints enrolled,
        // verify_begin MUST refuse when verify_account_supported is false (no oracle!).
        match backend.verify_begin(1000) {
            Err(BackendError::PermissionDenied(msg)) => {
                assert_eq!(
                    msg,
                    "per-account verification is not supported by this kernel",
                    "unexpected refusal message: {msg}"
                );
            }
            other => panic!(
                "expected PermissionDenied for single-user without verify_account, got {other:?}"
            ),
        }

        // Adding another user's print (Bob, UID 1001) -> verify_begin returns the exact same error.
        backend.dev.state.lock().unwrap().identities.push(make_id(
            0xBB,
            "FP1-20261222-1-11223344-1001:Bob Thumb",
        ));
        assert_eq!(
            backend.verify_begin(1000),
            Err(BackendError::PermissionDenied(
                "per-account verification is not supported by this kernel".into()
            ))
        );

        // Replacing Bob's print with an unowned/unparseable print -> same error.
        {
            let mut st = backend.dev.state.lock().unwrap();
            st.identities.pop();
            st.identities.push(make_id(0xCC, "unowned-legacy-label"));
        }
        assert_eq!(
            backend.verify_begin(1000),
            Err(BackendError::PermissionDenied(
                "per-account verification is not supported by this kernel".into()
            ))
        );

        // Enabling verify_account restores single-user/multi-user verification cleanly.
        backend.dev.state.lock().unwrap().verify_account = true;
        backend.verify_begin(1000).unwrap();
    }

    #[test]
    fn f4_downgrades_wrong_uid_match_uuid_to_no_match() {
        let fake = FakeSepBioDev::new();
        let make_id = |uuid: u8, text: &str| -> Identity {
            let mut id = Identity::default();
            id.uuid = [uuid; uapi::UUID_LEN];
            id.label[..text.len()].copy_from_slice(text.as_bytes());
            id
        };
        {
            let mut st = fake.state.lock().unwrap();
            st.verify_account = true;
            st.identities.push(make_id(
                0xAA,
                "FP1-20261222-7-aabbccdd-1000:Alice Index",
            ));
            st.identities.push(make_id(
                0xBB,
                "FP1-20261222-1-11223344-1001:Bob Thumb",
            ));
        }
        let backend = SepBioBackend::with_dev(fake);

        // Start verification for Alice (1000), but kernel/hardware returns Bob's UUID (0xBB).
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
            .verify_poll_loop(&AtomicBool::new(false), &mut |e| evs.push(e))
            .unwrap();
        assert_eq!(
            evs,
            vec![VerifyEvent::Result {
                status: "no-match".to_string(),
                matched: false,
                id: String::new(),
                guidance: "none".to_string(),
            }]
        );
    }

    #[test]
    fn m3_lockout_query_failure_fails_closed_in_status_and_verify_begin() {
        let fake = FakeSepBioDev::new();
        {
            let mut id = Identity::default();
            id.uuid = [0xAA; uapi::UUID_LEN];
            let text = "FP1-20261222-7-aabbccdd-1000:Alice Index";
            id.label[..text.len()].copy_from_slice(text.as_bytes());
            let mut st = fake.state.lock().unwrap();
            st.identities.push(id);
            st.lockout_err = Some(DevErrno::Eio);
        }
        let backend = SepBioBackend::with_dev(fake);

        assert!(
            matches!(backend.status(), Err(BackendError::Internal(ref m)) if m.contains("IOC_LOCKOUT_STATE")),
            "status() must fail closed when lockout_state() errors"
        );
        assert!(
            matches!(backend.verify_begin(1000), Err(BackendError::Internal(ref m)) if m.contains("IOC_LOCKOUT_STATE")),
            "verify_begin() must fail closed when lockout_state() errors"
        );
    }

    #[test]
    fn m4_a7_rejects_oversized_kernel_identity_count() {
        let fake = FakeSepBioDev::new();
        {
            let mut st = fake.state.lock().unwrap();
            st.override_list_count = Some((uapi::MAX_IDENTITIES + 1) as u32);
        }
        let backend = SepBioBackend::with_dev(fake);

        for (name, res) in [
            ("list_enrolled", backend.list_enrolled(1000).map(|_| ())),
            ("verify_begin", backend.verify_begin(1000)),
            ("delete_all", backend.delete_all(1000)),
        ] {
            assert!(
                matches!(res, Err(BackendError::Internal(ref m)) if m.contains("exceeding list capacity")),
                "{name} must reject list.count = 33 instead of truncating, got {res:?}"
            );
        }
    }

    #[test]
    fn m8_cancels_kernel_session_on_enrol_start_fail_poll_err_and_unknown_state_with_poll_floor() {
        // 1. enrol_start fails AFTER prepare_enrol succeeds -> cancel() MUST be called!
        let fake = FakeSepBioDev::new();
        fake.state.lock().unwrap().enrol_start_err = Some(DevErrno::Eio);
        let backend = SepBioBackend::with_dev(fake);
        assert!(backend.enroll_begin(1000, "Index").is_err());
        assert_eq!(backend.dev.state.lock().unwrap().prepared_count, 1);
        assert_eq!(
            backend.dev.state.lock().unwrap().cancel_count,
            1,
            "cancel() must be called when enrol_start fails after prepare_enrol"
        );

        // 2. enrol_poll returns error -> cancel() MUST be called!
        {
            let mut st = backend.dev.state.lock().unwrap();
            st.enrol_start_err = None;
            st.enrol_poll_err = Some(DevErrno::Eio);
            st.cancel_count = 0;
        }
        let cancel = AtomicBool::new(false);
        assert!(backend.enroll_poll_loop(&cancel, &mut |_| {}).is_err());
        assert_eq!(
            backend.dev.state.lock().unwrap().cancel_count,
            1,
            "cancel() must be called when enrol_poll fails"
        );

        // 3. enrol_poll returns unknown state -> cancel() MUST be called!
        {
            let mut st = backend.dev.state.lock().unwrap();
            st.enrol_poll_err = None;
            st.cancel_count = 0;
            st.enrol_polls.push_back(EnrolPoll {
                state: 99,
                ..EnrolPoll::default()
            });
        }
        let mut evs = Vec::new();
        backend.enroll_poll_loop(&cancel, &mut |e| evs.push(e)).unwrap();
        assert_eq!(
            backend.dev.state.lock().unwrap().cancel_count,
            1,
            "cancel() must be called on unknown enrol_poll state"
        );
        assert_eq!(
            evs,
            vec![EnrollEvent::Done {
                status: "failed".into(),
                id: String::new(),
            }]
        );

        // 4. verify_poll returns error -> cancel() MUST be called!
        {
            let mut st = backend.dev.state.lock().unwrap();
            st.verify_poll_err = Some(DevErrno::Eio);
            st.cancel_count = 0;
        }
        assert!(backend.verify_poll_loop(&cancel, &mut |_| {}).is_err());
        assert_eq!(
            backend.dev.state.lock().unwrap().cancel_count,
            1,
            "cancel() must be called when verify_poll fails"
        );

        // 5. verify_poll returns unknown state -> cancel() MUST be called!
        {
            let mut st = backend.dev.state.lock().unwrap();
            st.verify_poll_err = None;
            st.cancel_count = 0;
            st.verify_polls.push_back(VerifyPoll {
                state: 99,
                ..VerifyPoll::default()
            });
        }
        let mut vevs = Vec::new();
        backend.verify_poll_loop(&cancel, &mut |e| vevs.push(e)).unwrap();
        assert_eq!(
            backend.dev.state.lock().unwrap().cancel_count,
            1,
            "cancel() must be called on unknown verify_poll state"
        );
        assert_eq!(
            vevs,
            vec![VerifyEvent::Result {
                status: "failed".into(),
                matched: false,
                id: String::new(),
                guidance: "none".into(),
            }]
        );

        // 6. Consecutive no-progress readable polls honor the 5 ms poll floor (no 100% CPU spin).
        {
            let mut st = backend.dev.state.lock().unwrap();
            st.cancel_count = 0;
            for _ in 0..4 {
                st.verify_polls.push_back(VerifyPoll {
                    state: uapi::STATE_PENDING,
                    ..VerifyPoll::default()
                });
            }
            st.verify_polls.push_back(VerifyPoll {
                state: uapi::STATE_DONE,
                result: uapi::MATCH_NO_MATCH,
                status: 0,
                ..VerifyPoll::default()
            });
        }
        let start = Instant::now();
        backend.verify_poll_loop(&cancel, &mut |_| {}).unwrap();
        assert!(
            start.elapsed() >= Duration::from_millis(12),
            "4 consecutive STATE_PENDING polls should sleep at least 3x5ms, elapsed {:?}",
            start.elapsed()
        );
        // Clean STATE_DONE should NOT call cancel().
        assert_eq!(backend.dev.state.lock().unwrap().cancel_count, 0);
    }

    #[test]
    fn m9_match_requires_clean_zero_status() {
        let fake = FakeSepBioDev::new();
        {
            let mut id = Identity::default();
            id.uuid = [0xAA; uapi::UUID_LEN];
            let text = "FP1-20261222-7-aabbccdd-1000:Alice Index";
            id.label[..text.len()].copy_from_slice(text.as_bytes());
            fake.state.lock().unwrap().identities.push(id);
        }
        let backend = SepBioBackend::with_dev(fake);
        backend.verify_begin(1000).unwrap();

        // Kernel returns STATE_DONE + MATCH_MATCH + valid UUID & token, BUT status != 0!
        backend.dev.state.lock().unwrap().verify_polls.push_back(VerifyPoll {
            state: uapi::STATE_DONE,
            result: uapi::MATCH_MATCH,
            status: uapi::STATUS_LOCKOUT,
            guidance: uapi::GUIDANCE_NONE,
            uuid: [0xAA; uapi::UUID_LEN],
            token: [0x77; uapi::TOKEN_LEN],
            deadline_ns: 12345,
        });
        let mut evs = Vec::new();
        backend
            .verify_poll_loop(&AtomicBool::new(false), &mut |e| evs.push(e))
            .unwrap();
        assert_eq!(
            evs,
            vec![VerifyEvent::Result {
                status: "failed".to_string(),
                matched: false,
                id: String::new(),
                guidance: "none".to_string(),
            }],
            "MATCH_MATCH with non-zero status must NEVER report matched=true"
        );
    }
}
