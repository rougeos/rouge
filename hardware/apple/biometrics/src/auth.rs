// SPDX-License-Identifier: MIT
//! Strict per-method caller authorization for `io.rouge.Biometrics`.
//!
//! Because any local process can connect to the system D-Bus, every method
//! call is explicitly authorized against the caller's kernel-authenticated
//! identity:
//!
//! - `Status`: root (`uid == 0`) or an active, local, non-sandboxed `seat0`
//!   session user.
//! - `ListEnrolled(uid)` / `VerifyStart(uid)`: root, or an active, local,
//!   non-sandboxed `seat0` session user querying/verifying **their own** UID
//!   (`uid == caller_uid`). Cross-UID requests are always rejected.
//! - `VerifyCancel`: root, or the exact unique D-Bus sender (`sender`) that
//!   started the in-flight verify (still verified as active `seat0` user).
//! - `EnrollStart` / `EnrollCancel` / `Delete` / `DeleteAll`: strictly **root
//!   only** (`uid == 0`) until account-owner secret verification is settled.
//!
//! Caller identity is obtained with zero PID-reuse race and zero `/proc/<pid>`
//! reads: the daemon requests `org.freedesktop.DBus.GetConnectionCredentials`
//! over a UNIX-FD-negotiated control connection, receives the bus's kernel-pinned
//! `ProcessFD` via `SCM_RIGHTS` (`MSG_CMSG_CLOEXEC`), queries `PIDFD_GET_INFO`
//! for credentials + `cgroupid`, and verifies non-root callers via a bounded
//! `O_NOFOLLOW` cgroupfs inode walk under `/sys/fs/cgroup/user.slice/user-<uid>.slice`.
//! This allows the service unit to run as non-root with `ProtectProc=invisible`.
//!
//! All failures fail closed (`PermissionDenied`).

use core::mem::{offset_of, size_of};
use std::fmt;
use std::fs::{File, OpenOptions};
use std::io::Read;
use std::os::unix::io::OwnedFd;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use crate::dbus::{
    DbusConnection, DbusValue, DBUS_INTERFACE_DBUS, DBUS_PATH_DBUS, DBUS_SERVICE_DBUS,
};
use crate::uapi::_iowr;

/// Minimum UID allowed as an `EnrollStart` target (human accounts per `os/docs/service.md`).
pub const HUMAN_UID_MIN: u32 = 1000;

/// Maximum UID allowed as an `EnrollStart` target (human accounts per `os/docs/service.md`).
pub const HUMAN_UID_MAX: u32 = 60000;

/// Maximum size read from `/run/systemd/seats/*` and `/run/systemd/sessions/*`.
const MAX_STATE_FILE_BYTES: usize = 8192;

/// Maximum directory depth walked below `/sys/fs/cgroup/user.slice/user-<uid>.slice`.
pub const MAX_CGROUP_WALK_DEPTH: usize = 4;

/// Maximum number of cgroup subdirectories visited during a single caller check.
pub const MAX_CGROUP_WALK_ENTRIES: usize = 512;

/// Hard safety cap on raw `readdir` entries per cgroup directory (control files + subdirs).
#[cfg(target_os = "linux")]
const MAX_CGROUP_DIR_RAW_ENTRIES: usize = 4096;

// ============================================================================
// Linux 7.4.0 `include/uapi/linux/pidfd.h` UAPI definitions
// ============================================================================

pub const PIDFS_IOCTL_MAGIC: u32 = 0xFF;

pub const PIDFD_INFO_PID: u64 = 1 << 0;
pub const PIDFD_INFO_CREDS: u64 = 1 << 1;
pub const PIDFD_INFO_CGROUPID: u64 = 1 << 2;
pub const PIDFD_INFO_EXIT: u64 = 1 << 3;
pub const PIDFD_INFO_COREDUMP: u64 = 1 << 4;
pub const PIDFD_INFO_SUPPORTED_MASK: u64 = 1 << 5;
pub const PIDFD_INFO_COREDUMP_SIGNAL: u64 = 1 << 6;
pub const PIDFD_INFO_COREDUMP_CODE: u64 = 1 << 7;

pub const PIDFD_INFO_SIZE_VER0: usize = 64;
pub const PIDFD_INFO_SIZE_VER1: usize = 72;
pub const PIDFD_INFO_SIZE_VER2: usize = 80;
pub const PIDFD_INFO_SIZE_VER3: usize = 88;

/// Exact layout of Linux 7.4.0 `struct pidfd_info` (`include/uapi/linux/pidfd.h`).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PidfdInfo {
    pub mask: u64,
    pub cgroupid: u64,
    pub pid: u32,
    pub tgid: u32,
    pub ppid: u32,
    pub ruid: u32,
    pub rgid: u32,
    pub euid: u32,
    pub egid: u32,
    pub suid: u32,
    pub sgid: u32,
    pub fsuid: u32,
    pub fsgid: u32,
    pub exit_code: i32,
    pub coredump_mask: u32,
    pub coredump_signal: u32,
    pub coredump_code: u32,
    pub coredump_pad: u32,
    pub supported_mask: u64,
}

/// `_IOWR(PIDFS_IOCTL_MAGIC, 11, struct pidfd_info)` (`0xC058_FF0B`).
pub const PIDFD_GET_INFO: u32 = _iowr::<PidfdInfo>(PIDFS_IOCTL_MAGIC, 11);

// Compile-time ABI size and offset assertions matching `include/uapi/linux/pidfd.h`.
const _: () = {
    assert!(size_of::<PidfdInfo>() == PIDFD_INFO_SIZE_VER3);
    assert!(PIDFD_INFO_SIZE_VER0 == 64);
    assert!(PIDFD_INFO_SIZE_VER3 == 88);

    assert!(offset_of!(PidfdInfo, mask) == 0);
    assert!(offset_of!(PidfdInfo, cgroupid) == 8);
    assert!(offset_of!(PidfdInfo, pid) == 16);
    assert!(offset_of!(PidfdInfo, tgid) == 20);
    assert!(offset_of!(PidfdInfo, ppid) == 24);
    assert!(offset_of!(PidfdInfo, ruid) == 28);
    assert!(offset_of!(PidfdInfo, rgid) == 32);
    assert!(offset_of!(PidfdInfo, euid) == 36);
    assert!(offset_of!(PidfdInfo, egid) == 40);
    assert!(offset_of!(PidfdInfo, suid) == 44);
    assert!(offset_of!(PidfdInfo, sgid) == 48);
    assert!(offset_of!(PidfdInfo, fsuid) == 52);
    assert!(offset_of!(PidfdInfo, fsgid) == 56);
    assert!(offset_of!(PidfdInfo, exit_code) == 60);
    assert!(offset_of!(PidfdInfo, coredump_mask) == 64);
    assert!(offset_of!(PidfdInfo, coredump_signal) == 68);
    assert!(offset_of!(PidfdInfo, coredump_code) == 72);
    assert!(offset_of!(PidfdInfo, coredump_pad) == 76);
    assert!(offset_of!(PidfdInfo, supported_mask) == 80);

    assert!(PIDFD_GET_INFO == 0xC058_FF0B);
};

// ============================================================================
// PeerIdentity & Authorization Policy
// ============================================================================

/// Validated identity of a D-Bus caller.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PeerIdentity {
    /// Unique D-Bus sender name (e.g. `":1.42"`).
    pub sender: String,
    /// Authoritative Unix UID verified across `GetConnectionCredentials` and `PIDFD_GET_INFO`.
    pub uid: u32,
    /// Authoritative Unix PID from `PIDFD_GET_INFO` on the bus-supplied `ProcessFD`.
    pub pid: u32,
    /// True iff `uid` is the active, local (`REMOTE=0`) session owner on `seat0`.
    pub is_active_seat0_user: bool,
    /// True if the caller's cgroup inode falls inside a Flatpak sandbox (`app-flatpak-*.scope`).
    /// Per D183, sandbox detection may only restrict privileges, never grant them.
    pub is_sandboxed: bool,
}

/// Operations subject to authorization.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AuthAction<'a> {
    Status,
    ListEnrolled { target_uid: u32 },
    VerifyStart { target_uid: u32 },
    VerifyCancel { active_owner: Option<&'a str> },
    EnrollStart { target_uid: u32 },
    EnrollCancel,
    Delete { target_uid: u32 },
    DeleteAll { target_uid: u32 },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AuthError {
    PermissionDenied(String),
    InvalidTargetUid,
}

impl fmt::Display for AuthError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AuthError::PermissionDenied(msg) => write!(f, "permission denied: {msg}"),
            AuthError::InvalidTargetUid => write!(f, "invalid target uid"),
        }
    }
}

impl std::error::Error for AuthError {}

/// Resolves a D-Bus unique sender name (`":1.N"`) to a verified `PeerIdentity`.
pub trait PeerResolver: Send + Sync {
    fn resolve(&self, sender: &str) -> Result<PeerIdentity, AuthError>;
}

/// Validates whether `peer` is permitted to perform `action`.
///
/// Always fails closed on unknown, cross-UID, inactive, remote, or sandboxed callers.
pub fn authorize(peer: &PeerIdentity, action: AuthAction<'_>) -> Result<(), AuthError> {
    if !is_valid_unique_sender(&peer.sender) {
        return Err(AuthError::PermissionDenied(
            "caller must have a valid unique D-Bus sender name".into(),
        ));
    }

    // Validate target UID bounds before checking permissions.
    match action {
        AuthAction::ListEnrolled { target_uid }
        | AuthAction::VerifyStart { target_uid }
        | AuthAction::EnrollStart { target_uid }
        | AuthAction::Delete { target_uid }
        | AuthAction::DeleteAll { target_uid }
            if target_uid == u32::MAX =>
        {
            return Err(AuthError::InvalidTargetUid);
        }
        _ => {}
    }

    // Root (UID 0) is trusted for system administration and privileged account mediation,
    // except EnrollStart only targets human UIDs (1000..=60000).
    if peer.uid == 0 {
        if let AuthAction::EnrollStart { target_uid } = action {
            if !(HUMAN_UID_MIN..=HUMAN_UID_MAX).contains(&target_uid) {
                return Err(AuthError::InvalidTargetUid);
            }
        }
        return Ok(());
    }

    // Non-root callers running inside a Flatpak sandbox are never permitted.
    if peer.is_sandboxed {
        return Err(AuthError::PermissionDenied(
            "sandboxed callers are not permitted to access io.rouge.Biometrics".into(),
        ));
    }

    match action {
        AuthAction::Status => {
            if peer.is_active_seat0_user {
                Ok(())
            } else {
                Err(AuthError::PermissionDenied(
                    "Status requires root or an active local seat0 session".into(),
                ))
            }
        }
        AuthAction::ListEnrolled { target_uid } => {
            if !peer.is_active_seat0_user {
                return Err(AuthError::PermissionDenied(
                    "ListEnrolled requires root or an active local seat0 session".into(),
                ));
            }
            if peer.uid != target_uid {
                return Err(AuthError::PermissionDenied(
                    "cannot list enrolled biometrics for another user".into(),
                ));
            }
            Ok(())
        }
        AuthAction::VerifyStart { target_uid } => {
            if !peer.is_active_seat0_user {
                return Err(AuthError::PermissionDenied(
                    "VerifyStart requires root or an active local seat0 session".into(),
                ));
            }
            if peer.uid != target_uid {
                return Err(AuthError::PermissionDenied(
                    "cannot verify biometrics for another user".into(),
                ));
            }
            Ok(())
        }
        AuthAction::VerifyCancel { active_owner: _ } => {
            if !peer.is_active_seat0_user {
                return Err(AuthError::PermissionDenied(
                    "VerifyCancel requires root or an active local seat0 session".into(),
                ));
            }
            // Active non-root seat0 callers always pass auth here; BiometricsService
            // checks `cap.owner_sender == peer.sender` and returns NoActionInProgress
            // whenever this caller does not own an active verify (never PermissionDenied,
            // eliminating any cross-caller activity oracle).
            Ok(())
        }
        AuthAction::EnrollStart { .. }
        | AuthAction::EnrollCancel
        | AuthAction::Delete { .. }
        | AuthAction::DeleteAll { .. } => Err(AuthError::PermissionDenied(
            "enrollment and deletion require root authorization".into(),
        )),
    }
}

pub fn is_valid_unique_sender(sender: &str) -> bool {
    sender.starts_with(':')
        && sender.len() >= 3
        && sender.len() <= 255
        && sender
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b':' || b == b'.' || b == b'-' || b == b'_')
}

// ============================================================================
// Production Linux D-Bus ProcessFD + PIDFD_GET_INFO + cgroupfs PeerResolver
// ============================================================================

/// Resolves D-Bus peer credentials via a dedicated control connection to
/// `org.freedesktop.DBus.GetConnectionCredentials` (`UnixUserID` + `ProcessFD`),
/// queries `PIDFD_GET_INFO` directly on the bus-supplied pidfd (zero PID reuse,
/// zero `/proc/<pid>` reads), verifies non-root cgroup membership via a bounded
/// `O_NOFOLLOW` walk of `/sys/fs/cgroup/user.slice/user-<uid>.slice`, and
/// checks active local `seat0` ownership via root-owned `systemd-logind` files.
pub struct LinuxDbusPeerResolver {
    control: Mutex<DbusConnection>,
    run_systemd: PathBuf,
    cgroup_root: PathBuf,
    require_root_owner: bool,
}

impl LinuxDbusPeerResolver {
    pub fn new(control: DbusConnection) -> Self {
        Self::with_roots(control, "/run/systemd", "/sys/fs/cgroup")
    }

    pub fn with_roots(
        control: DbusConnection,
        run_systemd: impl Into<PathBuf>,
        cgroup_root: impl Into<PathBuf>,
    ) -> Self {
        Self {
            control: Mutex::new(control),
            run_systemd: run_systemd.into(),
            cgroup_root: cgroup_root.into(),
            require_root_owner: true,
        }
    }

    #[cfg(test)]
    fn with_roots_allow_nonroot_state(
        control: DbusConnection,
        run_systemd: impl Into<PathBuf>,
        cgroup_root: impl Into<PathBuf>,
    ) -> Self {
        Self {
            control: Mutex::new(control),
            run_systemd: run_systemd.into(),
            cgroup_root: cgroup_root.into(),
            require_root_owner: false,
        }
    }

    fn query_connection_credentials(&self, sender: &str) -> Result<(u32, OwnedFd), AuthError> {
        let mut conn = self
            .control
            .lock()
            .map_err(|_| AuthError::PermissionDenied("control bus lock poisoned".into()))?;

        if !conn.unix_fd_negotiated {
            return Err(AuthError::PermissionDenied(
                "D-Bus control connection did not negotiate UNIX FD passing".into(),
            ));
        }

        let mut reply = conn
            .call_control(
                DBUS_SERVICE_DBUS,
                DBUS_PATH_DBUS,
                DBUS_INTERFACE_DBUS,
                "GetConnectionCredentials",
                vec![DbusValue::String(sender.to_string())],
            )
            .map_err(|_| {
                AuthError::PermissionDenied("GetConnectionCredentials failed".into())
            })?;

        if !conn.unix_fd_negotiated {
            return Err(AuthError::PermissionDenied(
                "D-Bus control connection did not negotiate UNIX FD passing".into(),
            ));
        }

        let entries = reply
            .body
            .first()
            .and_then(DbusValue::as_array)
            .ok_or_else(|| {
                AuthError::PermissionDenied("GetConnectionCredentials missing dict body".into())
            })?;

        let mut unix_uid: Option<u32> = None;
        let mut process_fd_idx: Option<u32> = None;

        for item in entries {
            if let DbusValue::DictEntry(k, v) = item {
                if let (Some(key), DbusValue::Variant(inner)) = (k.as_str(), v.as_ref()) {
                    match key {
                        "UnixUserID" => unix_uid = inner.as_u32(),
                        "ProcessFD" => process_fd_idx = inner.as_unix_fd(),
                        _ => {}
                    }
                }
            }
        }

        let uid = unix_uid.ok_or_else(|| {
            AuthError::PermissionDenied("GetConnectionCredentials missing UnixUserID".into())
        })?;
        // Never fall back to GetConnectionUnixProcessID + pidfd_open: missing ProcessFD fails closed.
        let fd_idx = process_fd_idx.ok_or_else(|| {
            AuthError::PermissionDenied("GetConnectionCredentials missing ProcessFD".into())
        })? as usize;

        if fd_idx >= reply.fds.len() {
            return Err(AuthError::PermissionDenied(
                "ProcessFD index out of bounds".into(),
            ));
        }

        // Take ownership of the ProcessFD; any other FDs in `reply.fds` close on drop.
        let pidfd = reply.fds.swap_remove(fd_idx);
        Ok((uid, pidfd))
    }
}

impl PeerResolver for LinuxDbusPeerResolver {
    fn resolve(&self, sender: &str) -> Result<PeerIdentity, AuthError> {
        if !is_valid_unique_sender(sender) {
            return Err(AuthError::PermissionDenied(
                "invalid D-Bus unique sender name".into(),
            ));
        }

        let (uid, pidfd) = self.query_connection_credentials(sender)?;
        if uid == u32::MAX {
            return Err(AuthError::PermissionDenied("overflow UID refused".into()));
        }

        let info = pidfd_get_info(&pidfd)?;

        // Verify kernel populated BOTH credentials and cgroupid.
        let required_mask = PIDFD_INFO_CREDS | PIDFD_INFO_CGROUPID;
        if (info.mask & required_mask) != required_mask {
            return Err(AuthError::PermissionDenied(
                "PIDFD_GET_INFO missing required CREDS or CGROUPID bits".into(),
            ));
        }

        // Verify all four UID credentials on the pinned pidfd match D-Bus UnixUserID.
        if info.ruid != uid || info.euid != uid || info.suid != uid || info.fsuid != uid {
            return Err(AuthError::PermissionDenied(
                "pidfd UID credentials do not match D-Bus UnixUserID".into(),
            ));
        }

        // Root is authorized immediately after confirming ruid/euid/suid/fsuid == 0.
        if uid == 0 {
            return Ok(PeerIdentity {
                sender: sender.to_string(),
                uid: 0,
                pid: info.pid,
                is_active_seat0_user: true,
                is_sandboxed: false,
            });
        }

        // Check active local seat0 ownership BEFORE walking cgroupfs so non-seat0
        // callers cannot amplify CPU/syscall work on the main event loop.
        let is_active_seat0_user =
            check_active_seat0_user(&self.run_systemd, uid, self.require_root_owner);
        if !is_active_seat0_user {
            return Ok(PeerIdentity {
                sender: sender.to_string(),
                uid,
                pid: info.pid,
                is_active_seat0_user: false,
                is_sandboxed: false,
            });
        }

        // Active seat0 non-root caller: verify cgroupid != 0 belongs to user-<uid>.slice on cgroupfs.
        if info.cgroupid == 0 {
            return Err(AuthError::PermissionDenied(
                "caller pidfd reported zero cgroupid".into(),
            ));
        }
        let is_sandboxed = find_cgroup_in_user_slice(&self.cgroup_root, uid, info.cgroupid)?;

        Ok(PeerIdentity {
            sender: sender.to_string(),
            uid,
            pid: info.pid,
            is_active_seat0_user: true,
            is_sandboxed,
        })
    }
}

/// Invokes `ioctl(pidfd, PIDFD_GET_INFO, &mut info)` returning the raw OS errno on failure.
#[cfg(target_os = "linux")]
pub fn pidfd_get_info_raw(pidfd: &OwnedFd) -> Result<PidfdInfo, i32> {
    use std::os::unix::io::AsRawFd;

    #[cfg(target_env = "musl")]
    extern "C" {
        fn ioctl(fd: core::ffi::c_int, request: core::ffi::c_int, ...) -> core::ffi::c_int;
    }
    #[cfg(not(target_env = "musl"))]
    extern "C" {
        fn ioctl(fd: core::ffi::c_int, request: core::ffi::c_ulong, ...) -> core::ffi::c_int;
    }

    let mut info = PidfdInfo {
        mask: PIDFD_INFO_PID | PIDFD_INFO_CREDS | PIDFD_INFO_CGROUPID,
        ..PidfdInfo::default()
    };

    // SAFETY: `pidfd` is a valid owned file descriptor and `info` matches
    // Linux 7.4.0's `struct pidfd_info` layout (verified at compile time).
    let ret = unsafe {
        #[cfg(target_env = "musl")]
        {
            ioctl(
                pidfd.as_raw_fd(),
                PIDFD_GET_INFO as core::ffi::c_int,
                &mut info as *mut PidfdInfo,
            )
        }
        #[cfg(not(target_env = "musl"))]
        {
            ioctl(
                pidfd.as_raw_fd(),
                PIDFD_GET_INFO as core::ffi::c_ulong,
                &mut info as *mut PidfdInfo,
            )
        }
    };
    if ret < 0 {
        return Err(std::io::Error::last_os_error().raw_os_error().unwrap_or(5));
    }
    Ok(info)
}

/// Invokes `ioctl(pidfd, PIDFD_GET_INFO, &mut info)` requesting PID, CREDS, and CGROUPID.
#[cfg(target_os = "linux")]
pub fn pidfd_get_info(pidfd: &OwnedFd) -> Result<PidfdInfo, AuthError> {
    pidfd_get_info_raw(pidfd).map_err(|_| {
        AuthError::PermissionDenied("PIDFD_GET_INFO ioctl failed".into())
    })
}

#[cfg(not(target_os = "linux"))]
pub fn pidfd_get_info(_pidfd: &OwnedFd) -> Result<PidfdInfo, AuthError> {
    Err(AuthError::PermissionDenied(
        "PIDFD_GET_INFO is Linux-only".into(),
    ))
}

// ============================================================================
// Bounded `O_NOFOLLOW` cgroupfs inode walk (ZERO `/proc/<pid>` reads!)
// ============================================================================

#[inline]
fn is_flatpak_scope_bytes(name: &[u8]) -> bool {
    name.starts_with(b"app-flatpak-") && name.ends_with(b".scope")
}

/// Walks `<cgroup_root>/user.slice/user-<uid>.slice` (strictly bounded: max depth
/// [`MAX_CGROUP_WALK_DEPTH`], max [`MAX_CGROUP_WALK_ENTRIES`] subdirectories,
/// `O_NOFOLLOW | O_DIRECTORY | O_CLOEXEC`, `st_dev` pinned to `cgroup_root`)
/// searching for a directory whose `st_ino == target_cgroupid`.
///
/// - Returns `Ok(true)` if matched inside any `app-flatpak-*.scope` subtree (sandboxed).
/// - Returns `Ok(false)` if matched in a non-sandboxed cgroup inside `user-<uid>.slice`.
/// - Returns `Err(AuthError::PermissionDenied)` if `target_cgroupid == 0` or not found.
pub fn find_cgroup_in_user_slice(
    cgroup_root: &Path,
    uid: u32,
    target_cgroupid: u64,
) -> Result<bool, AuthError> {
    if target_cgroupid == 0 {
        return Err(AuthError::PermissionDenied("zero cgroupid refused".into()));
    }
    match find_cgroup_in_user_slice_impl(cgroup_root, uid, target_cgroupid) {
        Some(is_sandboxed) => Ok(is_sandboxed),
        None => Err(AuthError::PermissionDenied(
            "caller cgroup is not inside user-<uid>.slice".into(),
        )),
    }
}

#[cfg(target_os = "linux")]
fn find_cgroup_in_user_slice_impl(
    cgroup_root: &Path,
    uid: u32,
    target_cgroupid: u64,
) -> Option<bool> {
    use core::ffi::{c_char, c_int, c_void, CStr};
    use std::ffi::CString;
    use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
    use std::os::unix::io::{AsRawFd, FromRawFd, IntoRawFd, OwnedFd};

    #[cfg(target_arch = "aarch64")]
    const O_DIRECTORY: c_int = 0o40000;
    #[cfg(target_arch = "aarch64")]
    const O_NOFOLLOW: c_int = 0o100000;

    #[cfg(not(target_arch = "aarch64"))]
    const O_DIRECTORY: c_int = 0o200000;
    #[cfg(not(target_arch = "aarch64"))]
    const O_NOFOLLOW: c_int = 0o400000;

    const O_RDONLY: c_int = 0;
    const O_CLOEXEC: c_int = 0o2000000;
    const DT_UNKNOWN: u8 = 0;
    const DT_DIR: u8 = 4;

    extern "C" {
        fn openat(dirfd: c_int, pathname: *const c_char, flags: c_int, ...) -> c_int;
        fn fdopendir(fd: c_int) -> *mut c_void;
        fn readdir(dirp: *mut c_void) -> *const u8;
        fn closedir(dirp: *mut c_void) -> c_int;
    }

    struct DirGuard(*mut c_void);
    impl Drop for DirGuard {
        fn drop(&mut self) {
            if !self.0.is_null() {
                // SAFETY: `self.0` was returned by `fdopendir` and has not been closed yet.
                unsafe {
                    let _ = closedir(self.0);
                }
            }
        }
    }

    fn openat_dir(parent_fd: c_int, name: *const c_char, root_dev: u64) -> Option<(File, u64)> {
        // SAFETY: `parent_fd` is an open directory FD and `name` is NUL-terminated.
        let fd = unsafe {
            openat(
                parent_fd,
                name,
                O_RDONLY | O_DIRECTORY | O_NOFOLLOW | O_CLOEXEC,
            )
        };
        if fd < 0 {
            return None;
        }
        // SAFETY: `fd` is a freshly opened directory descriptor we exclusively own.
        let file = unsafe { File::from_raw_fd(fd) };
        let meta = file.metadata().ok()?;
        if !meta.is_dir() || meta.dev() != root_dev {
            return None;
        }
        Some((file, meta.ino()))
    }

    fn walk_dir(
        dir_file: File,
        dir_ino: u64,
        root_dev: u64,
        target_cgroupid: u64,
        depth: usize,
        in_sandbox: bool,
        visited_dirs: &mut usize,
    ) -> Option<bool> {
        if dir_ino == target_cgroupid {
            return Some(in_sandbox);
        }
        if depth >= MAX_CGROUP_WALK_DEPTH {
            return None;
        }

        let raw_fd = dir_file.into_raw_fd();
        // SAFETY: `raw_fd` is a valid open directory FD whose ownership transfers to `fdopendir`
        // upon success; on failure we immediately re-wrap and drop it.
        let dir_ptr = unsafe { fdopendir(raw_fd) };
        if dir_ptr.is_null() {
            let _ = unsafe { OwnedFd::from_raw_fd(raw_fd) };
            return None;
        }
        let _dir_guard = DirGuard(dir_ptr);

        let mut raw_seen = 0usize;
        loop {
            if raw_seen >= MAX_CGROUP_DIR_RAW_ENTRIES {
                break;
            }
            // SAFETY: `dir_ptr` is a live `DIR*` stream owned by `_dir_guard`.
            let ent_ptr = unsafe { readdir(dir_ptr) };
            if ent_ptr.is_null() {
                break;
            }
            raw_seen += 1;

            // On 64-bit Linux (`aarch64` & `x86_64`), `struct dirent` has:
            // d_ino @ 0 (u64), d_off @ 8 (i64), d_reclen @ 16 (u16), d_type @ 18 (u8), d_name @ 19.
            let d_type = unsafe { *ent_ptr.add(18) };
            if d_type != DT_DIR && d_type != DT_UNKNOWN {
                continue;
            }

            let name_ptr = unsafe { ent_ptr.add(19).cast::<c_char>() };
            let name_bytes = unsafe { CStr::from_ptr(name_ptr).to_bytes() };
            if name_bytes == b"." || name_bytes == b".." || name_bytes.is_empty() {
                continue;
            }

            if *visited_dirs >= MAX_CGROUP_WALK_ENTRIES {
                return None;
            }
            *visited_dirs += 1;

            let Some((child_file, child_ino)) = openat_dir(raw_fd, name_ptr, root_dev) else {
                continue;
            };
            let child_in_sandbox = in_sandbox || is_flatpak_scope_bytes(name_bytes);
            if let Some(found) = walk_dir(
                child_file,
                child_ino,
                root_dev,
                target_cgroupid,
                depth + 1,
                child_in_sandbox,
                visited_dirs,
            ) {
                return Some(found);
            }
        }
        None
    }

    let root_file = OpenOptions::new()
        .read(true)
        .custom_flags(O_DIRECTORY | O_NOFOLLOW | O_CLOEXEC)
        .open(cgroup_root)
        .ok()?;
    let root_meta = root_file.metadata().ok()?;
    if !root_meta.is_dir() {
        return None;
    }
    let root_dev = root_meta.dev();

    let user_slice_name = CString::new("user.slice").ok()?;
    let (user_slice_file, _) = openat_dir(root_file.as_raw_fd(), user_slice_name.as_ptr(), root_dev)?;
    drop(root_file);

    let uid_slice_name = CString::new(format!("user-{uid}.slice")).ok()?;
    let (uid_slice_file, uid_slice_ino) =
        openat_dir(user_slice_file.as_raw_fd(), uid_slice_name.as_ptr(), root_dev)?;
    drop(user_slice_file);

    let mut visited_dirs = 1usize;
    walk_dir(
        uid_slice_file,
        uid_slice_ino,
        root_dev,
        target_cgroupid,
        0,
        false,
        &mut visited_dirs,
    )
}

#[cfg(not(target_os = "linux"))]
fn find_cgroup_in_user_slice_impl(
    cgroup_root: &Path,
    uid: u32,
    target_cgroupid: u64,
) -> Option<bool> {
    use std::os::unix::fs::{MetadataExt, OpenOptionsExt};

    const O_DIRECTORY: i32 = 0x100000;
    const O_NOFOLLOW: i32 = 0x0100;
    const O_CLOEXEC: i32 = 0x1000000;

    fn open_dir_checked(path: &Path, expected_dev: Option<u64>) -> Option<(u64, u64)> {
        let f = OpenOptions::new()
            .read(true)
            .custom_flags(O_DIRECTORY | O_NOFOLLOW | O_CLOEXEC)
            .open(path)
            .ok()?;
        let meta = f.metadata().ok()?;
        if !meta.is_dir() {
            return None;
        }
        if let Some(dev) = expected_dev {
            if meta.dev() != dev {
                return None;
            }
        }
        Some((meta.dev(), meta.ino()))
    }

    fn walk_path(
        dir: &Path,
        dir_ino: u64,
        root_dev: u64,
        target_cgroupid: u64,
        depth: usize,
        in_sandbox: bool,
        visited_dirs: &mut usize,
    ) -> Option<bool> {
        if dir_ino == target_cgroupid {
            return Some(in_sandbox);
        }
        if depth >= MAX_CGROUP_WALK_DEPTH {
            return None;
        }
        let entries = std::fs::read_dir(dir).ok()?;
        for ent in entries.flatten() {
            let ft = match ent.file_type() {
                Ok(ft) => ft,
                Err(_) => continue,
            };
            if !ft.is_dir() || ft.is_symlink() {
                continue;
            }
            if *visited_dirs >= MAX_CGROUP_WALK_ENTRIES {
                return None;
            }
            *visited_dirs += 1;
            let child_path = ent.path();
            let Some((_, child_ino)) = open_dir_checked(&child_path, Some(root_dev)) else {
                continue;
            };
            let name_os = ent.file_name();
            let name_bytes = name_os.to_string_lossy();
            let child_in_sandbox = in_sandbox || is_flatpak_scope_bytes(name_bytes.as_bytes());
            if let Some(found) = walk_path(
                &child_path,
                child_ino,
                root_dev,
                target_cgroupid,
                depth + 1,
                child_in_sandbox,
                visited_dirs,
            ) {
                return Some(found);
            }
        }
        None
    }

    let (root_dev, _) = open_dir_checked(cgroup_root, None)?;
    let user_slice = cgroup_root.join("user.slice");
    let _ = open_dir_checked(&user_slice, Some(root_dev))?;
    let uid_slice = user_slice.join(format!("user-{uid}.slice"));
    let (_, uid_slice_ino) = open_dir_checked(&uid_slice, Some(root_dev))?;

    let mut visited_dirs = 1usize;
    walk_path(
        &uid_slice,
        uid_slice_ino,
        root_dev,
        target_cgroupid,
        0,
        false,
        &mut visited_dirs,
    )
}

// ============================================================================
// Active `seat0` verification via root-owned `systemd-logind` state files
// ============================================================================

/// Checks `/run/systemd/seats/seat0` and `/run/systemd/sessions/<active>` to verify
/// that `uid` currently owns the active, local (`REMOTE=0`) user session on `seat0`.
///
/// When `require_root_owner` is `true` (production), refuses any file not owned by UID 0
/// or not a regular file (opened with `O_NOFOLLOW`).
pub fn check_active_seat0_user(run_systemd: &Path, uid: u32, require_root_owner: bool) -> bool {
    let seat_path = run_systemd.join("seats/seat0");
    let Ok(seat_text) = read_bounded_regular_file(&seat_path, require_root_owner) else {
        return false;
    };
    let Some(active_session) = parse_kv_line(&seat_text, "ACTIVE") else {
        return false;
    };
    let Some(active_uid_str) = parse_kv_line(&seat_text, "ACTIVE_UID") else {
        return false;
    };
    if active_uid_str.parse::<u32>().ok() != Some(uid) {
        return false;
    }
    if !is_safe_session_id(active_session) {
        return false;
    }

    let session_path = run_systemd.join("sessions").join(active_session);
    let Ok(sess_text) = read_bounded_regular_file(&session_path, require_root_owner) else {
        return false;
    };

    let sess_uid = parse_kv_line(&sess_text, "UID").and_then(|v| v.parse::<u32>().ok());
    let sess_seat = parse_kv_line(&sess_text, "SEAT");
    let sess_state = parse_kv_line(&sess_text, "STATE");
    let sess_remote = parse_kv_line(&sess_text, "REMOTE");
    let sess_class = parse_kv_line(&sess_text, "CLASS");

    sess_uid == Some(uid)
        && sess_seat == Some("seat0")
        && sess_state == Some("active")
        && sess_remote == Some("0")
        && matches!(sess_class, Some("user") | Some("user-early"))
}

fn is_safe_session_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 64
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

fn parse_kv_line<'a>(content: &'a str, key: &str) -> Option<&'a str> {
    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        if let Some((k, v)) = trimmed.split_once('=') {
            if k == key {
                return Some(v);
            }
        }
    }
    None
}

fn read_bounded_regular_file(path: &Path, require_root_owner: bool) -> Result<String, ()> {
    use std::os::unix::fs::{MetadataExt, OpenOptionsExt};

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

    let mut file = OpenOptions::new()
        .read(true)
        .custom_flags(O_NOFOLLOW | O_CLOEXEC)
        .open(path)
        .map_err(|_| ())?;
    let meta = file.metadata().map_err(|_| ())?;
    if !meta.is_file() {
        return Err(());
    }
    if require_root_owner && meta.uid() != 0 {
        return Err(());
    }
    let mut buf = Vec::with_capacity(meta.len().min(MAX_STATE_FILE_BYTES as u64) as usize);
    let mut limited = (&mut file).take((MAX_STATE_FILE_BYTES + 1) as u64);
    limited.read_to_end(&mut buf).map_err(|_| ())?;
    if buf.len() > MAX_STATE_FILE_BYTES {
        return Err(());
    }
    String::from_utf8(buf).map_err(|_| ())
}

// ============================================================================
// MockPeerResolver (tests & `mock` feature ONLY)
// ============================================================================

#[cfg(any(test, feature = "mock"))]
#[derive(Default)]
pub struct MockPeerResolver {
    peers: Mutex<std::collections::HashMap<String, PeerIdentity>>,
    default_peer: Mutex<Option<PeerIdentity>>,
}

#[cfg(any(test, feature = "mock"))]
impl MockPeerResolver {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_default_root() -> Self {
        let r = Self::new();
        r.set_default(PeerIdentity {
            sender: ":1.0".into(),
            uid: 0,
            pid: 1,
            is_active_seat0_user: true,
            is_sandboxed: false,
        });
        r
    }

    pub fn insert(&self, peer: PeerIdentity) {
        self.peers
            .lock()
            .unwrap()
            .insert(peer.sender.clone(), peer);
    }

    pub fn set_default(&self, peer: PeerIdentity) {
        *self.default_peer.lock().unwrap() = Some(peer);
    }
}

#[cfg(any(test, feature = "mock"))]
impl PeerResolver for MockPeerResolver {
    fn resolve(&self, sender: &str) -> Result<PeerIdentity, AuthError> {
        if !is_valid_unique_sender(sender) {
            return Err(AuthError::PermissionDenied(
                "invalid unique sender name".into(),
            ));
        }
        if let Some(p) = self.peers.lock().unwrap().get(sender).cloned() {
            return Ok(p);
        }
        if let Some(mut def) = self.default_peer.lock().unwrap().clone() {
            def.sender = sender.to_string();
            return Ok(def);
        }
        Err(AuthError::PermissionDenied(format!(
            "unregistered sender '{sender}'"
        )))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn peer(sender: &str, uid: u32, active: bool, sandboxed: bool) -> PeerIdentity {
        PeerIdentity {
            sender: sender.into(),
            uid,
            pid: 4242,
            is_active_seat0_user: active,
            is_sandboxed: sandboxed,
        }
    }

    #[cfg(target_os = "linux")]
    fn running_kernel_version() -> (u32, u32) {
        let raw = std::fs::read_to_string("/proc/sys/kernel/osrelease")
            .expect("failed to read /proc/sys/kernel/osrelease");
        let mut parts = raw.trim().split('.');
        let major: u32 = parts
            .next()
            .and_then(|s| s.parse().ok())
            .unwrap_or_else(|| panic!("failed to parse kernel major version from '{raw}'"));
        let minor_raw = parts
            .next()
            .unwrap_or_else(|| panic!("failed to parse kernel minor version from '{raw}'"));
        let minor_digits: String = minor_raw
            .chars()
            .take_while(|c| c.is_ascii_digit())
            .collect();
        let minor: u32 = minor_digits
            .parse()
            .unwrap_or_else(|_| panic!("failed to parse kernel minor version from '{raw}'"));
        (major, minor)
    }

    #[test]
    fn pidfd_info_layout_and_ioctl_number_match_uapi() {
        assert_eq!(size_of::<PidfdInfo>(), 88);
        assert_eq!(PIDFD_INFO_SIZE_VER0, 64);
        assert_eq!(PIDFD_INFO_SIZE_VER3, 88);
        assert_eq!(offset_of!(PidfdInfo, mask), 0);
        assert_eq!(offset_of!(PidfdInfo, cgroupid), 8);
        assert_eq!(offset_of!(PidfdInfo, pid), 16);
        assert_eq!(offset_of!(PidfdInfo, ruid), 28);
        assert_eq!(offset_of!(PidfdInfo, euid), 36);
        assert_eq!(offset_of!(PidfdInfo, suid), 44);
        assert_eq!(offset_of!(PidfdInfo, fsuid), 52);
        assert_eq!(offset_of!(PidfdInfo, exit_code), 60);
        assert_eq!(offset_of!(PidfdInfo, coredump_mask), 64);
        assert_eq!(offset_of!(PidfdInfo, supported_mask), 80);
        assert_eq!(PIDFD_GET_INFO, 0xC058_FF0B);

        #[cfg(target_os = "linux")]
        {
            use std::os::unix::io::FromRawFd;
            let kver = running_kernel_version();
            if kver < (6, 13) {
                eprintln!(
                    "skipping PIDFD_GET_INFO runtime check: kernel {}.{} < 6.13",
                    kver.0, kver.1
                );
                return;
            }
            const SYS_PIDFD_OPEN: core::ffi::c_long = 434;
            extern "C" {
                fn syscall(num: core::ffi::c_long, ...) -> core::ffi::c_long;
            }
            let raw = unsafe {
                syscall(
                    SYS_PIDFD_OPEN,
                    std::process::id() as core::ffi::c_int,
                    0 as core::ffi::c_uint,
                )
            };
            if raw < 0 {
                let errno = std::io::Error::last_os_error().raw_os_error().unwrap_or(0);
                panic!(
                    "pidfd_open(self) failed on Linux {}.{} with errno {errno}",
                    kver.0, kver.1
                );
            }
            let pidfd = unsafe { OwnedFd::from_raw_fd(raw as core::ffi::c_int) };
            let info = pidfd_get_info_raw(&pidfd).unwrap_or_else(|errno| {
                panic!(
                    "PIDFD_GET_INFO on self pidfd failed on Linux {}.{} with errno {errno}",
                    kver.0, kver.1
                )
            });
            assert_eq!(
                info.mask & (PIDFD_INFO_PID | PIDFD_INFO_CREDS | PIDFD_INFO_CGROUPID),
                PIDFD_INFO_PID | PIDFD_INFO_CREDS | PIDFD_INFO_CGROUPID
            );
            assert_eq!(info.pid, std::process::id());
            let my_uid = crate::dbus::effective_uid();
            assert_eq!(info.ruid, my_uid);
            assert_eq!(info.euid, my_uid);
            assert_eq!(info.suid, my_uid);
            assert_eq!(info.fsuid, my_uid);
            assert_ne!(info.cgroupid, 0);
        }
    }

    #[test]
    fn root_is_authorized_for_all_valid_actions() {
        let root = peer(":1.1", 0, false, false);
        assert!(authorize(&root, AuthAction::Status).is_ok());
        assert!(authorize(&root, AuthAction::ListEnrolled { target_uid: 1000 }).is_ok());
        assert!(authorize(&root, AuthAction::VerifyStart { target_uid: 1000 }).is_ok());
        assert!(authorize(
            &root,
            AuthAction::VerifyCancel {
                active_owner: Some(":1.99")
            }
        )
        .is_ok());
        assert!(authorize(&root, AuthAction::EnrollStart { target_uid: 1000 }).is_ok());
        assert!(authorize(&root, AuthAction::EnrollStart { target_uid: 60000 }).is_ok());
        assert!(authorize(&root, AuthAction::EnrollCancel).is_ok());
        assert!(authorize(&root, AuthAction::Delete { target_uid: 1000 }).is_ok());
        assert!(authorize(&root, AuthAction::DeleteAll { target_uid: 1000 }).is_ok());

        // EnrollStart rejects non-human UIDs (root 0, system users like 851, 999, 60001, u32::MAX).
        for bad_uid in [0u32, 1, 851, 999, 60001, u32::MAX] {
            assert_eq!(
                authorize(&root, AuthAction::EnrollStart { target_uid: bad_uid }),
                Err(AuthError::InvalidTargetUid),
                "EnrollStart should reject uid {bad_uid}"
            );
        }
    }

    #[test]
    fn active_seat0_user_may_status_list_and_verify_only_own_uid() {
        let alice = peer(":1.10", 1000, true, false);
        assert!(authorize(&alice, AuthAction::Status).is_ok());
        assert!(authorize(&alice, AuthAction::ListEnrolled { target_uid: 1000 }).is_ok());
        assert!(authorize(&alice, AuthAction::VerifyStart { target_uid: 1000 }).is_ok());
        assert!(authorize(
            &alice,
            AuthAction::VerifyCancel {
                active_owner: Some(":1.10")
            }
        )
        .is_ok());

        // Cross-UID calls MUST be rejected!
        assert!(authorize(&alice, AuthAction::ListEnrolled { target_uid: 1001 }).is_err());
        assert!(authorize(&alice, AuthAction::VerifyStart { target_uid: 1001 }).is_err());
        assert!(authorize(&alice, AuthAction::VerifyStart { target_uid: 0 }).is_err());

        // VerifyCancel passes authorization for an active seat0 caller even when another
        // caller owns the capture; BiometricsService::call_verify_cancel enforces ownership
        // and returns NoActionInProgress (never PermissionDenied) to avoid an activity oracle.
        assert!(authorize(
            &alice,
            AuthAction::VerifyCancel {
                active_owner: Some(":1.11")
            }
        )
        .is_ok());

        // Enrollment and deletion are strictly root-only.
        assert!(authorize(&alice, AuthAction::EnrollStart { target_uid: 1000 }).is_err());
        assert!(authorize(&alice, AuthAction::EnrollCancel).is_err());
        assert!(authorize(&alice, AuthAction::Delete { target_uid: 1000 }).is_err());
        assert!(authorize(&alice, AuthAction::DeleteAll { target_uid: 1000 }).is_err());
    }

    #[test]
    fn inactive_remote_and_sandboxed_callers_are_rejected_for_everything() {
        let inactive = peer(":1.20", 1000, false, false);
        let sandboxed = peer(":1.21", 1000, true, true);
        let invalid_sender = peer("io.rouge.Fake", 0, true, false);

        for caller in [&inactive, &sandboxed, &invalid_sender] {
            assert!(authorize(caller, AuthAction::Status).is_err());
            assert!(authorize(caller, AuthAction::ListEnrolled { target_uid: 1000 }).is_err());
            assert!(authorize(caller, AuthAction::VerifyStart { target_uid: 1000 }).is_err());
            assert!(authorize(
                caller,
                AuthAction::VerifyCancel {
                    active_owner: Some(&caller.sender)
                }
            )
            .is_err());
            assert!(authorize(caller, AuthAction::EnrollStart { target_uid: 1000 }).is_err());
            assert!(authorize(caller, AuthAction::Delete { target_uid: 1000 }).is_err());
            assert!(authorize(caller, AuthAction::DeleteAll { target_uid: 1000 }).is_err());
        }
    }

    #[test]
    fn active_seat0_file_parser_enforces_local_active_user_session() {
        let base = std::env::temp_dir().join(format!(
            "rouge-bio-seat-test-{}-{}",
            std::process::id(),
            0
        ));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(base.join("seats")).unwrap();
        std::fs::create_dir_all(base.join("sessions")).unwrap();

        std::fs::write(
            base.join("seats/seat0"),
            "IS_VTCONSOLE=1\nACTIVE=3\nACTIVE_UID=1000\n",
        )
        .unwrap();
        std::fs::write(
            base.join("sessions/3"),
            "UID=1000\nSEAT=seat0\nSTATE=active\nREMOTE=0\nCLASS=user\n",
        )
        .unwrap();

        assert!(check_active_seat0_user(&base, 1000, false));
        assert!(!check_active_seat0_user(&base, 1001, false));

        // Remote session must be rejected even if ACTIVE_UID matches.
        std::fs::write(
            base.join("sessions/3"),
            "UID=1000\nSEAT=seat0\nSTATE=active\nREMOTE=1\nCLASS=user\n",
        )
        .unwrap();
        assert!(!check_active_seat0_user(&base, 1000, false));

        // Closing/online-not-active session must be rejected.
        std::fs::write(
            base.join("sessions/3"),
            "UID=1000\nSEAT=seat0\nSTATE=online\nREMOTE=0\nCLASS=user\n",
        )
        .unwrap();
        assert!(!check_active_seat0_user(&base, 1000, false));

        // Path traversal session ID must be rejected.
        std::fs::write(
            base.join("seats/seat0"),
            "ACTIVE=../evil\nACTIVE_UID=1000\n",
        )
        .unwrap();
        assert!(!check_active_seat0_user(&base, 1000, false));

        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn active_seat0_refuses_non_root_owned_file_when_require_root_owner_true() {
        let base = std::env::temp_dir().join(format!(
            "rouge-bio-seat-owner-test-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(base.join("seats")).unwrap();
        std::fs::create_dir_all(base.join("sessions")).unwrap();

        let seat_path = base.join("seats/seat0");
        let sess_path = base.join("sessions/3");
        std::fs::write(&seat_path, "ACTIVE=3\nACTIVE_UID=1000\n").unwrap();
        std::fs::write(
            &sess_path,
            "UID=1000\nSEAT=seat0\nSTATE=active\nREMOTE=0\nCLASS=user\n",
        )
        .unwrap();

        // If the test happens to run as root, chown the seat file to UID 1000 so
        // `require_root_owner = true` still exercises non-root file rejection.
        if crate::dbus::effective_uid() == 0 {
            use std::ffi::CString;
            use std::os::unix::ffi::OsStrExt;
            extern "C" {
                fn chown(path: *const core::ffi::c_char, owner: u32, group: u32) -> core::ffi::c_int;
            }
            let c_seat = CString::new(seat_path.as_os_str().as_bytes()).unwrap();
            let rc = unsafe { chown(c_seat.as_ptr(), 1000, 1000) };
            assert_eq!(rc, 0, "chown seat0 to uid 1000 failed");
        }

        // Positive control without root-owner check passes.
        assert!(check_active_seat0_user(&base, 1000, false));
        // With `require_root_owner = true`, non-root-owned seat file MUST be refused!
        assert!(!check_active_seat0_user(&base, 1000, true));

        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn cgroup_walk_matches_user_slice_detects_flatpak_and_rejects_escapes() {
        use std::os::unix::fs::{symlink, MetadataExt};

        let base = std::env::temp_dir().join(format!(
            "rouge-bio-cg-test-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&base);

        let session_dir = base.join("user.slice/user-1000.slice/session-c13.scope");
        let desktop_app = base.join(
            "user.slice/user-1000.slice/user@1000.service/app.slice/app-io.rouge.Settings.service",
        );
        let flatpak_scope = base.join(
            "user.slice/user-1000.slice/user@1000.service/app.slice/app-flatpak-org.foo.Bar-123.scope",
        );
        let flatpak_child = flatpak_scope.join("app");
        let too_deep = flatpak_child.join("level5");
        let root_session = base.join("user.slice/user-0.slice/session-c75.scope");

        for dir in [
            &session_dir,
            &desktop_app,
            &flatpak_scope,
            &flatpak_child,
            &too_deep,
            &root_session,
        ] {
            std::fs::create_dir_all(dir).unwrap();
        }
        // Populate control-file decoys like real cgroupfs to verify regular files are skipped.
        std::fs::write(base.join("user.slice/user-1000.slice/cgroup.procs"), "1234\n").unwrap();

        // Plant a symlink inside user-1000.slice pointing to user-0.slice/session-c75.scope.
        let escape_link = base.join("user.slice/user-1000.slice/escape-link");
        symlink(&root_session, &escape_link).unwrap();

        let ino = |p: &Path| std::fs::symlink_metadata(p).unwrap().ino();

        // Non-sandboxed session & desktop app inside user-1000.slice -> allowed (is_sandboxed = false).
        assert_eq!(find_cgroup_in_user_slice(&base, 1000, ino(&session_dir)), Ok(false));
        assert_eq!(find_cgroup_in_user_slice(&base, 1000, ino(&desktop_app)), Ok(false));

        // Flatpak scope & its nested child -> detected as sandboxed (is_sandboxed = true).
        assert_eq!(find_cgroup_in_user_slice(&base, 1000, ino(&flatpak_scope)), Ok(true));
        assert_eq!(find_cgroup_in_user_slice(&base, 1000, ino(&flatpak_child)), Ok(true));

        // user-0.slice/session-c75.scope MUST be refused for UID 1000 even with symlink escape!
        assert!(find_cgroup_in_user_slice(&base, 1000, ino(&root_session)).is_err());

        // Depth > MAX_CGROUP_WALK_DEPTH (5) MUST be refused.
        assert!(find_cgroup_in_user_slice(&base, 1000, ino(&too_deep)).is_err());

        // Unknown cgroupid and 0 MUST be refused.
        assert!(find_cgroup_in_user_slice(&base, 1000, u64::MAX - 9).is_err());
        assert!(find_cgroup_in_user_slice(&base, 1000, 0).is_err());

        // Symlinked user-2000.slice itself MUST be refused.
        let sym_slice = base.join("user.slice/user-2000.slice");
        symlink(base.join("user.slice/user-1000.slice"), &sym_slice).unwrap();
        assert!(find_cgroup_in_user_slice(&base, 2000, ino(&session_dir)).is_err());

        let _ = std::fs::remove_dir_all(&base);
    }

    #[cfg(all(target_os = "linux", target_pointer_width = "64"))]
    #[test]
    fn linux_resolver_enforces_process_fd_and_pidfd_get_info_over_unix_stream_pair() {
        use std::io::Write;
        use std::os::unix::io::{AsRawFd, FromRawFd};
        use std::os::unix::net::UnixStream;

        use crate::dbus::{read_message, write_message, write_message_with_fds, DbusMessage};

        let kver = running_kernel_version();
        if kver < (6, 13) {
            eprintln!(
                "skipping linux_resolver test: kernel {}.{} < 6.13",
                kver.0, kver.1
            );
            return;
        }
        const SYS_PIDFD_OPEN: core::ffi::c_long = 434;
        extern "C" {
            fn syscall(num: core::ffi::c_long, ...) -> core::ffi::c_long;
        }

        // On Linux >= 6.13, pidfd_open and PIDFD_GET_INFO MUST succeed (never skip on ENOTTY/EINVAL).
        let probe_raw = unsafe {
            syscall(
                SYS_PIDFD_OPEN,
                std::process::id() as core::ffi::c_int,
                0 as core::ffi::c_uint,
            )
        };
        if probe_raw < 0 {
            let errno = std::io::Error::last_os_error().raw_os_error().unwrap_or(0);
            panic!(
                "pidfd_open(self) failed on Linux {}.{} with errno {errno}",
                kver.0, kver.1
            );
        }
        let probe_fd = unsafe { OwnedFd::from_raw_fd(probe_raw as core::ffi::c_int) };
        pidfd_get_info_raw(&probe_fd).unwrap_or_else(|errno| {
            panic!(
                "PIDFD_GET_INFO failed on Linux {}.{} with errno {errno}",
                kver.0, kver.1
            )
        });
        drop(probe_fd);

        let my_uid = crate::dbus::effective_uid();
        let (client_sock, mut server_sock) = UnixStream::pair().unwrap();

        let server = std::thread::spawn(move || {
            // Minimal SASL server agreeing to UNIX FD passing.
            let mut buf = [0u8; 1];
            server_sock.read_exact(&mut buf).unwrap();
            assert_eq!(buf[0], 0);
            let read_line = |s: &mut UnixStream| -> String {
                let mut line = Vec::new();
                let mut b = [0u8; 1];
                loop {
                    s.read_exact(&mut b).unwrap();
                    line.push(b[0]);
                    if line.ends_with(b"\r\n") {
                        line.truncate(line.len() - 2);
                        return String::from_utf8(line).unwrap();
                    }
                }
            };
            assert!(read_line(&mut server_sock).starts_with("AUTH EXTERNAL "));
            server_sock.write_all(b"OK 1122334455667788\r\n").unwrap();
            assert_eq!(read_line(&mut server_sock), "NEGOTIATE_UNIX_FD");
            server_sock.write_all(b"AGREE_UNIX_FD\r\n").unwrap();
            assert_eq!(read_line(&mut server_sock), "BEGIN");

            // Handle Hello.
            let hello = read_message(&mut server_sock).unwrap();
            assert_eq!(hello.member.as_deref(), Some("Hello"));
            let mut hello_rep = DbusMessage::method_return(
                1,
                hello.serial,
                Some(":1.9"),
                vec![DbusValue::String(":1.9".into())],
            );
            hello_rep.sender = Some(DBUS_SERVICE_DBUS.into());
            write_message(&mut server_sock, &hello_rep).unwrap();

            // Helper to open a fresh pidfd for self.
            let open_self_pidfd = || -> OwnedFd {
                let raw = unsafe {
                    syscall(
                        SYS_PIDFD_OPEN,
                        std::process::id() as core::ffi::c_int,
                        0 as core::ffi::c_uint,
                    )
                };
                assert!(raw >= 0);
                unsafe { OwnedFd::from_raw_fd(raw as core::ffi::c_int) }
            };

            // Case 1: Missing ProcessFD -> must fail closed with specific reason.
            let c1 = read_message(&mut server_sock).unwrap();
            assert_eq!(c1.member.as_deref(), Some("GetConnectionCredentials"));
            let mut r1 = DbusMessage::method_return(
                2,
                c1.serial,
                Some(":1.9"),
                vec![DbusValue::dict_sv(vec![
                    ("UnixUserID".into(), DbusValue::Uint32(my_uid)),
                    ("ProcessID".into(), DbusValue::Uint32(std::process::id())),
                ])],
            );
            r1.sender = Some(DBUS_SERVICE_DBUS.into());
            write_message(&mut server_sock, &r1).unwrap();

            // Case 2: Non-pidfd (/dev/null) passed as ProcessFD -> PIDFD_GET_INFO ENOTTY -> fail closed.
            let c2 = read_message(&mut server_sock).unwrap();
            let devnull = File::open("/dev/null").unwrap();
            let mut r2 = DbusMessage::method_return(
                3,
                c2.serial,
                Some(":1.9"),
                vec![DbusValue::dict_sv(vec![
                    ("UnixUserID".into(), DbusValue::Uint32(my_uid)),
                    ("ProcessFD".into(), DbusValue::UnixFd(0)),
                ])],
            );
            r2.sender = Some(DBUS_SERVICE_DBUS.into());
            r2.unix_fds = Some(1);
            write_message_with_fds(&mut server_sock, &r2, &[devnull.as_raw_fd()]).unwrap();

            // Case 3: Real pidfd but mismatched UnixUserID -> must fail closed.
            let c3 = read_message(&mut server_sock).unwrap();
            let p3 = open_self_pidfd();
            let mut r3 = DbusMessage::method_return(
                4,
                c3.serial,
                Some(":1.9"),
                vec![DbusValue::dict_sv(vec![
                    ("UnixUserID".into(), DbusValue::Uint32(my_uid.wrapping_add(1))),
                    ("ProcessFD".into(), DbusValue::UnixFd(0)),
                ])],
            );
            r3.sender = Some(DBUS_SERVICE_DBUS.into());
            r3.unix_fds = Some(1);
            write_message_with_fds(&mut server_sock, &r3, &[p3.as_raw_fd()]).unwrap();

            // Case 4 (N5): Real pidfd + matching UnixUserID, NOT on seat0, with nonexistent
            // cgroup root -> must return Ok(is_active_seat0_user = false) WITHOUT walking cgroupfs!
            // Case 5: Real pidfd + matching UnixUserID, active on seat0, with empty cgroup tree
            // -> must walk cgroupfs and refuse specifically on cgroup outside user-<uid>.slice.
            if my_uid != 0 {
                for serial in [5u32, 6u32] {
                    let c = read_message(&mut server_sock).unwrap();
                    let p = open_self_pidfd();
                    let mut r = DbusMessage::method_return(
                        serial,
                        c.serial,
                        Some(":1.9"),
                        vec![DbusValue::dict_sv(vec![
                            ("UnixUserID".into(), DbusValue::Uint32(my_uid)),
                            ("ProcessFD".into(), DbusValue::UnixFd(0)),
                        ])],
                    );
                    r.sender = Some(DBUS_SERVICE_DBUS.into());
                    r.unix_fds = Some(1);
                    write_message_with_fds(&mut server_sock, &r, &[p.as_raw_fd()]).unwrap();
                }
            }
        });

        let control = DbusConnection::connect_stream(client_sock, my_uid).unwrap();
        assert!(control.unix_fd_negotiated);

        let base = std::env::temp_dir().join(format!("rouge-bio-res-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(base.join("seats")).unwrap();
        std::fs::create_dir_all(base.join("sessions")).unwrap();
        let poisoned_cgroup = base.join("nonexistent-poisoned-cgroup-root");

        let resolver =
            LinuxDbusPeerResolver::with_roots_allow_nonroot_state(control, &base, &poisoned_cgroup);

        // Verify EXACT refusal reasons (not just generic PermissionDenied).
        let err_msg = |r: Result<PeerIdentity, AuthError>| match r {
            Err(AuthError::PermissionDenied(m)) => m,
            other => panic!("expected PermissionDenied, got {other:?}"),
        };

        assert!(
            err_msg(resolver.resolve(":1.10")).contains("missing ProcessFD"),
            "case 1 must refuse specifically for missing ProcessFD"
        );
        assert!(
            err_msg(resolver.resolve(":1.11")).contains("PIDFD_GET_INFO ioctl failed"),
            "case 2 must refuse specifically on PIDFD_GET_INFO failure"
        );
        assert!(
            err_msg(resolver.resolve(":1.12")).contains("do not match D-Bus UnixUserID"),
            "case 3 must refuse specifically on UID mismatch"
        );
        if my_uid != 0 {
            // Case 4 (N5): No seat0 state -> returns Ok(is_active_seat0_user == false) without
            // touching poisoned_cgroup!
            let non_seat0 = resolver
                .resolve(":1.13")
                .expect("non-seat0 user must not error on nonexistent cgroup root");
            assert_eq!(non_seat0.uid, my_uid);
            assert!(!non_seat0.is_active_seat0_user);
            assert!(!non_seat0.is_sandboxed);
            assert!(authorize(&non_seat0, AuthAction::Status).is_err());

            // Case 5: Now populate active seat0 state for my_uid -> resolver proceeds to cgroup walk
            // and refuses specifically because poisoned_cgroup does not contain user-<uid>.slice!
            std::fs::write(
                base.join("seats/seat0"),
                format!("ACTIVE=3\nACTIVE_UID={my_uid}\n"),
            )
            .unwrap();
            std::fs::write(
                base.join("sessions/3"),
                format!("UID={my_uid}\nSEAT=seat0\nSTATE=active\nREMOTE=0\nCLASS=user\n"),
            )
            .unwrap();
            assert!(
                err_msg(resolver.resolve(":1.14")).contains("not inside user-<uid>.slice"),
                "case 5 must refuse specifically on cgroup outside user-<uid>.slice"
            );
        }

        drop(resolver);
        server.join().unwrap();
        let _ = std::fs::remove_dir_all(&base);
    }

    #[cfg(all(target_os = "linux", target_pointer_width = "64"))]
    #[test]
    fn f2_f3_control_bus_resists_oversized_signals_floods_spoofed_replies_and_reconnects() {
        use std::io::Write;
        use std::os::unix::io::AsRawFd;
        use std::os::unix::net::{UnixListener, UnixStream};
        use std::time::{SystemTime, UNIX_EPOCH};

        use crate::dbus::{
            read_message, write_message, write_message_with_fds, DbusAddress, DbusMessage,
        };

        fn fake_handshake(s: &mut UnixStream) {
            let mut nul = [0u8; 1];
            s.read_exact(&mut nul).unwrap();
            let read_line = |s: &mut UnixStream| -> String {
                let mut line = Vec::new();
                let mut b = [0u8; 1];
                loop {
                    s.read_exact(&mut b).unwrap();
                    line.push(b[0]);
                    if line.ends_with(b"\r\n") {
                        line.truncate(line.len() - 2);
                        return String::from_utf8(line).unwrap();
                    }
                }
            };
            assert!(read_line(s).starts_with("AUTH EXTERNAL "));
            s.write_all(b"OK 00112233445566778899aabbccddeeff\r\n").unwrap();
            assert_eq!(read_line(s), "NEGOTIATE_UNIX_FD");
            s.write_all(b"AGREE_UNIX_FD\r\n").unwrap();
            assert_eq!(read_line(s), "BEGIN");
            let hello = read_message(s).unwrap();
            let mut rep = DbusMessage::method_return(
                1,
                hello.serial,
                Some(":1.9"),
                vec![DbusValue::String(":1.9".into())],
            );
            rep.sender = Some(DBUS_SERVICE_DBUS.into());
            write_message(s, &rep).unwrap();
        }

        fn creds_reply_no_fd(serial: u32, reply_to: u32, sender: &str) -> DbusMessage {
            let mut r = DbusMessage::method_return(
                serial,
                reply_to,
                Some(":1.9"),
                vec![DbusValue::dict_sv(vec![(
                    "UnixUserID".into(),
                    DbusValue::Uint32(1000),
                )])],
            );
            r.sender = Some(sender.into());
            r
        }

        fn with_raw_body(template: DbusMessage, body: &[u8]) -> Vec<u8> {
            let wire = template.marshal().unwrap();
            let old_len = u32::from_le_bytes([wire[4], wire[5], wire[6], wire[7]]) as usize;
            let mut out = wire[..wire.len() - old_len].to_vec();
            out[4..8].copy_from_slice(&(body.len() as u32).to_le_bytes());
            out.extend_from_slice(body);
            out
        }

        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let sock_path = std::env::temp_dir().join(format!(
            "rouge-bio-ctrl-dos-{}-{nanos}.sock",
            std::process::id()
        ));
        let _ = std::fs::remove_file(&sock_path);
        let listener = UnixListener::bind(&sock_path).unwrap();
        let addr = DbusAddress::UnixPath(sock_path.clone());

        let server = std::thread::spawn(move || {
            // Connection 1: serves F2 (oversized 1.5 MiB signal), F3 (300 small signals with FDs),
            // spoofed non-org.freedesktop.DBus MethodReturn, then drops socket mid-call!
            let (mut s1, _) = listener.accept().unwrap();
            fake_handshake(&mut s1);

            // Call 1 (F2): 1.5 MiB unicast signal arrives before real reply.
            let c1 = read_message(&mut s1).unwrap();
            let mut big_sig = DbusMessage::signal(
                10,
                "/x",
                "x.Attack",
                "Huge",
                vec![DbusValue::String("x".into())],
            );
            big_sig.destination = Some(":1.9".into());
            big_sig.sender = Some(":1.66".into());
            let mut big_body = ((1536 * 1024) as u32).to_le_bytes().to_vec();
            big_body.resize(4 + 1536 * 1024, b'A');
            big_body.push(0);
            s1.write_all(&with_raw_body(big_sig, &big_body)).unwrap();
            write_message(&mut s1, &creds_reply_no_fd(11, c1.serial, DBUS_SERVICE_DBUS)).unwrap();

            // Call 2 (F3): 300 unicast signals (some carrying SCM_RIGHTS FDs) + spoofed reply from :1.66,
            // followed by real org.freedesktop.DBus reply.
            let c2 = read_message(&mut s1).unwrap();
            let devnull = File::open("/dev/null").unwrap();
            for i in 0..300u32 {
                let mut sig = DbusMessage::signal(
                    100 + i,
                    "/x",
                    "x.Attack",
                    "Noise",
                    if i % 50 == 0 {
                        vec![DbusValue::UnixFd(0)]
                    } else {
                        vec![DbusValue::Byte(1)]
                    },
                );
                sig.destination = Some(":1.9".into());
                sig.sender = Some(":1.66".into());
                if i % 50 == 0 {
                    sig.unix_fds = Some(1);
                    write_message_with_fds(&mut s1, &sig, &[devnull.as_raw_fd()]).unwrap();
                } else {
                    write_message(&mut s1, &sig).unwrap();
                }
            }
            // Spoofed reply with matching reply_serial but wrong sender (:1.66) AND a
            // DIFFERENT body (missing UnixUserID!) -> if sender check were missing,
            // resolver would fail with "missing UnixUserID" instead of "missing ProcessFD"!
            let mut spoof = DbusMessage::method_return(
                999,
                c2.serial,
                Some(":1.9"),
                vec![DbusValue::dict_sv(vec![(
                    "SpoofedNotUnixUserID".into(),
                    DbusValue::Uint32(0),
                )])],
            );
            spoof.sender = Some(":1.66".into());
            write_message(&mut s1, &spoof).unwrap();
            // Real reply from org.freedesktop.DBus (has UnixUserID=1000, no ProcessFD)
            write_message(&mut s1, &creds_reply_no_fd(1000, c2.serial, DBUS_SERVICE_DBUS)).unwrap();

            // Call 3: read call then abruptly close connection to trigger automatic reconnect!
            let _c3 = read_message(&mut s1).unwrap();
            drop(s1);

            // Connection 2: automatic reconnect + retry of Call 3!
            let (mut s2, _) = listener.accept().unwrap();
            fake_handshake(&mut s2);
            let c3_retry = read_message(&mut s2).unwrap();
            assert_eq!(c3_retry.member.as_deref(), Some("GetConnectionCredentials"));
            write_message(
                &mut s2,
                &creds_reply_no_fd(2, c3_retry.serial, DBUS_SERVICE_DBUS),
            )
            .unwrap();
        });

        let control = DbusConnection::connect_with_uid(&addr, 851).unwrap();
        let empty = std::env::temp_dir().join(format!(
            "rouge-bio-ctrl-empty-{}-{nanos}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&empty);
        std::fs::create_dir_all(&empty).unwrap();

        let resolver = LinuxDbusPeerResolver::with_roots(control, &empty, &empty);
        let check_missing_pfd = |res: Result<PeerIdentity, AuthError>, label: &str| {
            let msg = format!("{res:?}");
            assert!(
                msg.contains("missing ProcessFD"),
                "{label}: expected healthy reply parsed through to 'missing ProcessFD', got {msg}"
            );
        };

        // F2: 1.5 MiB signal drained cleanly, real reply still parsed!
        check_missing_pfd(resolver.resolve(":1.10"), "F2 after 1.5 MiB signal");
        // F3 + spoofed reply: 300 signals (with FDs) + spoofed reply discarded, real reply parsed!
        check_missing_pfd(resolver.resolve(":1.11"), "F3 after 300 signals + spoof");
        // Reconnect: socket dropped mid-call, resolver reconnects once and parses retried reply!
        check_missing_pfd(resolver.resolve(":1.12"), "auto-reconnect on transport drop");

        drop(resolver);
        server.join().unwrap();
        let _ = std::fs::remove_file(&sock_path);
        let _ = std::fs::remove_dir_all(&empty);
    }
}
