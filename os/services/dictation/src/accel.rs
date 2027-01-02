// SPDX-License-Identifier: GPL-3.0-only
//! Maker-agnostic accelerator profile loader and `AccelBackend` interface (D193).
//!
//! Hardware-variant profiles live under `/usr/share/rouge/variants/<vendor>/dictation/*.json`
//! and are opened strictly via `openat2(RESOLVE_NO_SYMLINKS | RESOLVE_BENEATH)`.
//! When no valid profile is installed (generic x86_64 or non-Apple aarch64 images),
//! `resolve_backend` returns `NoAccelBackend` without probing `/dev/accel/*`.

use crate::backends::apple_ane::AppleAneBackend;
use crate::json;
use crate::models::{read_dir_names_from_fd, ModelManifest};

use std::ffi::CString;
use std::fs::File;
use std::io::{self, Read};
use std::os::fd::{AsFd, AsRawFd, BorrowedFd, FromRawFd, OwnedFd};
use std::path::Path;

/// Vendor folders, and profiles in one of them.
const MAX_PROFILE_NAMES: usize = 64;

pub const DEFAULT_PROFILES_ROOT: &str = "/usr/share/rouge/variants";
pub const MAX_PROFILE_BO_BYTES: usize = 256 << 20;
const MAX_PROFILE_BYTES: usize = 16 * 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AccelProfileError {
    UnsafePath,
    InvalidJson,
    InvalidField(&'static str),
    DuplicateProfile,
    UnknownBackend,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccelProfile {
    pub format_version: u32,
    pub vendor: String,
    pub backend: String,
    pub device: String,
    pub fallback_device: Option<String>,
    pub drm_driver_name: String,
    pub max_total_bo_bytes: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AccelError {
    Unavailable(&'static str),
    ModelInvalid(&'static str),
    Failed(&'static str),
}

/// Encoder hidden-state output returned by an [`AccelBackend`], preserving
/// explicit `[frames, dim]` dimensions so callers never silently reinterpret a
/// flattened vector.
#[derive(Debug, Clone, PartialEq)]
pub struct EncoderOutput {
    pub data: Vec<f32>,
    pub frames: usize,
    pub dim: usize,
}

/// Maker-agnostic inference accelerator backend interface.
pub trait AccelBackend: Send + Sync {
    /// Probe whether the configured hardware accelerator is currently usable.
    /// Returns `(true, Some(accelerator_id))` when ready or `(false, None)` otherwise.
    fn probe(&self) -> (bool, Option<String>);

    /// Check whether a signed model manifest's `accelerator` identifier is
    /// compatible with this backend / machine.
    fn matches_accelerator(&self, model_accel: &str) -> bool;

    /// Stream and execute the precompiled encoder subgraphs listed in `manifest`
    /// from `model_dir_fd`, returning `f32` encoder hidden states with explicit
    /// `[frames, dim]` dimensions.
    fn run_encoder(
        &self,
        model_dir_fd: BorrowedFd<'_>,
        manifest: &ModelManifest,
        mel_data: &[f32],
        mel_frames: usize,
    ) -> Result<EncoderOutput, AccelError>;
}

/// No-op fail-closed backend used when no matching hardware profile is installed.
#[derive(Debug, Default, Clone, Copy)]
pub struct NoAccelBackend;

impl AccelBackend for NoAccelBackend {
    fn probe(&self) -> (bool, Option<String>) {
        (false, None)
    }

    fn matches_accelerator(&self, _model_accel: &str) -> bool {
        false
    }

    fn run_encoder(
        &self,
        _model_dir_fd: BorrowedFd<'_>,
        _manifest: &ModelManifest,
        _mel_data: &[f32],
        _mel_frames: usize,
    ) -> Result<EncoderOutput, AccelError> {
        Err(AccelError::Unavailable("no_accelerator"))
    }
}

fn is_safe_component(name: &str) -> bool {
    if name.is_empty() || name.len() > 128 || name == "." || name == ".." || name.starts_with('.') {
        return false;
    }
    name.bytes()
        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
}

fn is_valid_id(s: &str, max_len: usize) -> bool {
    !s.is_empty()
        && s.len() <= max_len
        && s.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'-' | b'_'))
}

fn is_valid_accel_device_path(path: &str) -> bool {
    let Some(node) = path.strip_prefix("/dev/accel/") else {
        return false;
    };
    !node.is_empty()
        && node.len() <= 64
        && node != "."
        && node != ".."
        && !node.contains('/')
        && node
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
}

#[cfg(target_os = "linux")]
fn openat_beneath(dir: BorrowedFd<'_>, name: &str, is_dir: bool) -> io::Result<OwnedFd> {
    if !is_safe_component(name) {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "unsafe name"));
    }
    let cname = CString::new(name).map_err(|_| io::Error::from(io::ErrorKind::InvalidInput))?;
    // SAFETY: zero-initialized open_how populated with strict flags.
    let mut how: libc::open_how = unsafe { std::mem::zeroed() };
    let mut flags = libc::O_RDONLY | libc::O_NOFOLLOW | libc::O_CLOEXEC;
    if is_dir {
        flags |= libc::O_DIRECTORY;
    } else {
        flags |= libc::O_NONBLOCK;
    }
    how.flags = flags as u64;
    how.resolve = libc::RESOLVE_NO_SYMLINKS | libc::RESOLVE_BENEATH | libc::RESOLVE_NO_MAGICLINKS;
    // SAFETY: Linux openat2 syscall with valid CString and struct size.
    let fd = unsafe {
        libc::syscall(
            libc::SYS_openat2,
            dir.as_raw_fd(),
            cname.as_ptr(),
            &how as *const libc::open_how,
            std::mem::size_of::<libc::open_how>(),
        )
    };
    if fd < 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: newly opened descriptor owned by us.
    Ok(unsafe { OwnedFd::from_raw_fd(fd as libc::c_int) })
}

#[cfg(not(target_os = "linux"))]
fn openat_beneath(dir: BorrowedFd<'_>, name: &str, is_dir: bool) -> io::Result<OwnedFd> {
    if !is_safe_component(name) {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "unsafe name"));
    }
    let cname = CString::new(name).map_err(|_| io::Error::from(io::ErrorKind::InvalidInput))?;
    let mut flags = libc::O_RDONLY | libc::O_NOFOLLOW | libc::O_CLOEXEC;
    if is_dir {
        flags |= libc::O_DIRECTORY;
    } else {
        flags |= libc::O_NONBLOCK;
    }
    // SAFETY: POSIX openat with single non-slash component and O_NOFOLLOW.
    let fd = unsafe { libc::openat(dir.as_raw_fd(), cname.as_ptr(), flags) };
    if fd < 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: newly opened descriptor owned by us.
    Ok(unsafe { OwnedFd::from_raw_fd(fd) })
}

fn open_dir_root(path: &Path) -> io::Result<OwnedFd> {
    let raw = path
        .to_str()
        .ok_or_else(|| io::Error::from(io::ErrorKind::InvalidInput))?;
    let cpath = CString::new(raw).map_err(|_| io::Error::from(io::ErrorKind::InvalidInput))?;
    let flags = libc::O_RDONLY | libc::O_DIRECTORY | libc::O_NOFOLLOW | libc::O_CLOEXEC;
    // SAFETY: POSIX open with valid CString.
    let fd = unsafe { libc::open(cpath.as_ptr(), flags) };
    if fd < 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: newly opened descriptor owned by us.
    Ok(unsafe { OwnedFd::from_raw_fd(fd) })
}

fn lstat_ftype(dir_fd: BorrowedFd<'_>, name: &str) -> Option<libc::mode_t> {
    let cname = CString::new(name).ok()?;
    let mut st: libc::stat = unsafe { std::mem::zeroed() };
    // SAFETY: fstatat with AT_SYMLINK_NOFOLLOW inspects the directory entry itself.
    if unsafe { libc::fstatat(dir_fd.as_raw_fd(), cname.as_ptr(), &mut st, libc::AT_SYMLINK_NOFOLLOW) }
        != 0
    {
        return None;
    }
    Some(st.st_mode & libc::S_IFMT)
}

fn is_non_dir_non_symlink_entry(dir_fd: BorrowedFd<'_>, name: &str) -> bool {
    matches!(lstat_ftype(dir_fd, name), Some(ft) if ft != libc::S_IFDIR && ft != libc::S_IFLNK)
}

fn is_symlink_entry(dir_fd: BorrowedFd<'_>, name: &str) -> bool {
    lstat_ftype(dir_fd, name) == Some(libc::S_IFLNK)
}

fn read_regular_profile_fd(fd: OwnedFd) -> Result<Vec<u8>, AccelProfileError> {
    let mut st: libc::stat = unsafe { std::mem::zeroed() };
    if unsafe { libc::fstat(fd.as_raw_fd(), &mut st) } != 0 {
        return Err(AccelProfileError::UnsafePath);
    }
    if (st.st_mode & libc::S_IFMT) != libc::S_IFREG {
        return Err(AccelProfileError::UnsafePath);
    }
    let Ok(sz) = usize::try_from(st.st_size) else {
        return Err(AccelProfileError::InvalidField("size"));
    };
    if sz == 0 || sz > MAX_PROFILE_BYTES {
        return Err(AccelProfileError::InvalidField("size"));
    }
    let file = File::from(fd);
    let mut buf = Vec::with_capacity(sz);
    file.take((MAX_PROFILE_BYTES as u64) + 1)
        .read_to_end(&mut buf)
        .map_err(|_| AccelProfileError::UnsafePath)?;
    if buf.len() > MAX_PROFILE_BYTES {
        return Err(AccelProfileError::InvalidField("size"));
    }
    Ok(buf)
}

pub fn parse_accel_profile(
    bytes: &[u8],
    expected_vendor: Option<&str>,
) -> Result<AccelProfile, AccelProfileError> {
    let text = std::str::from_utf8(bytes).map_err(|_| AccelProfileError::InvalidJson)?;
    let root = json::parse(text).map_err(|_| AccelProfileError::InvalidJson)?;
    root.require_known_fields(
        &[
            "format_version",
            "vendor",
            "backend",
            "device",
            "fallback_device",
            "drm_driver_name",
            "max_total_bo_bytes",
        ],
        "accel_profile",
    )
    .map_err(|_| AccelProfileError::InvalidField("unknown_field"))?;

    let format_version = root
        .get_u32("format_version")
        .map_err(|_| AccelProfileError::InvalidField("format_version"))?;
    if format_version != 1 {
        return Err(AccelProfileError::InvalidField("format_version"));
    }

    let vendor = root
        .get_str("vendor")
        .map_err(|_| AccelProfileError::InvalidField("vendor"))?;
    if !is_valid_id(vendor, 64) {
        return Err(AccelProfileError::InvalidField("vendor"));
    }
    if let Some(exp) = expected_vendor {
        if vendor != exp {
            return Err(AccelProfileError::InvalidField("vendor"));
        }
    }

    let backend = root
        .get_str("backend")
        .map_err(|_| AccelProfileError::InvalidField("backend"))?;
    if !is_valid_id(backend, 64) {
        return Err(AccelProfileError::InvalidField("backend"));
    }

    let device = root
        .get_str("device")
        .map_err(|_| AccelProfileError::InvalidField("device"))?;
    if !is_valid_accel_device_path(device) {
        return Err(AccelProfileError::InvalidField("device"));
    }

    let fallback_device = match root
        .get_opt("fallback_device")
        .map_err(|_| AccelProfileError::InvalidField("fallback_device"))?
    {
        Some(v) => {
            let s = v
                .as_str()
                .map_err(|_| AccelProfileError::InvalidField("fallback_device"))?;
            if !is_valid_accel_device_path(s) {
                return Err(AccelProfileError::InvalidField("fallback_device"));
            }
            Some(s.to_string())
        }
        None => None,
    };

    let drm_driver_name = root
        .get_str("drm_driver_name")
        .map_err(|_| AccelProfileError::InvalidField("drm_driver_name"))?;
    if !is_valid_id(drm_driver_name, 32) {
        return Err(AccelProfileError::InvalidField("drm_driver_name"));
    }

    let bo_u64 = root
        .get_u64("max_total_bo_bytes")
        .map_err(|_| AccelProfileError::InvalidField("max_total_bo_bytes"))?;
    let max_total_bo_bytes = usize::try_from(bo_u64)
        .map_err(|_| AccelProfileError::InvalidField("max_total_bo_bytes"))?;
    if max_total_bo_bytes == 0 || max_total_bo_bytes > MAX_PROFILE_BO_BYTES {
        return Err(AccelProfileError::InvalidField("max_total_bo_bytes"));
    }

    Ok(AccelProfile {
        format_version,
        vendor: vendor.to_string(),
        backend: backend.to_string(),
        device: device.to_string(),
        fallback_device,
        drm_driver_name: drm_driver_name.to_string(),
        max_total_bo_bytes,
    })
}

/// Discover and validate the unique dictation accelerator profile under
/// `<profiles_root>/*/dictation/*.json`.
///
/// Returns:
/// - `Ok(None)` when `profiles_root` does not exist or contains no `dictation/*.json` profiles.
/// - `Ok(Some(profile))` when exactly one valid profile is present.
/// - `Err(_)` (fail closed) on symlinks, unknown JSON fields, invalid device
///   paths, out-of-range BO limits, unknown backends, or duplicate profiles.
pub fn load_accel_profile(profiles_root: &Path) -> Result<Option<AccelProfile>, AccelProfileError> {
    let root_fd = match open_dir_root(profiles_root) {
        Ok(fd) => fd,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(_) => return Err(AccelProfileError::UnsafePath),
    };
    let vendors = read_dir_names_from_fd(root_fd.as_fd(), true, MAX_PROFILE_NAMES)
        .map_err(|_| AccelProfileError::UnsafePath)?;

    let mut found: Vec<AccelProfile> = Vec::new();
    for vendor in vendors {
        // Shared top-level /usr/share/rouge/variants/ may hold unrelated
        // non-directory files or dotfiles; skip those while still rejecting
        // symlinks and unsafe vendor directories.
        if vendor.starts_with('.') {
            if is_symlink_entry(root_fd.as_fd(), &vendor) {
                return Err(AccelProfileError::UnsafePath);
            }
            continue;
        }
        if !is_safe_component(&vendor) {
            if is_non_dir_non_symlink_entry(root_fd.as_fd(), &vendor) {
                continue;
            }
            return Err(AccelProfileError::UnsafePath);
        }
        let vendor_fd = match openat_beneath(root_fd.as_fd(), &vendor, true) {
            Ok(fd) => fd,
            Err(e)
                if e.raw_os_error() == Some(libc::ENOTDIR)
                    && is_non_dir_non_symlink_entry(root_fd.as_fd(), &vendor) =>
            {
                continue;
            }
            Err(_) => return Err(AccelProfileError::UnsafePath),
        };
        let dict_fd = match openat_beneath(vendor_fd.as_fd(), "dictation", true) {
            Ok(fd) => fd,
            Err(e) if e.kind() == io::ErrorKind::NotFound => continue,
            Err(_) => return Err(AccelProfileError::UnsafePath),
        };
        let entries = read_dir_names_from_fd(dict_fd.as_fd(), true, MAX_PROFILE_NAMES)
            .map_err(|_| AccelProfileError::UnsafePath)?;
        for name in entries {
            if !name.ends_with(".json") {
                continue;
            }
            let file_fd = openat_beneath(dict_fd.as_fd(), &name, false)
                .map_err(|_| AccelProfileError::UnsafePath)?;
            let raw = read_regular_profile_fd(file_fd)?;
            let profile = parse_accel_profile(&raw, Some(&vendor))?;
            found.push(profile);
        }
    }

    match found.len() {
        0 => Ok(None),
        1 => {
            let prof = found.pop().unwrap();
            if prof.backend != "apple-ane-v1" {
                return Err(AccelProfileError::UnknownBackend);
            }
            Ok(Some(prof))
        }
        _ => Err(AccelProfileError::DuplicateProfile),
    }
}

/// Resolve the active `AccelBackend` from `profiles_root` or an explicit device
/// override (used by tests and standalone `--worker` benchmarking).
///
/// Always fails closed to `NoAccelBackend` when no valid profile is installed
/// or when profile validation fails, never probing `/dev/accel/*` on machines
/// without a matching profile.
pub fn resolve_backend(
    profiles_root: &Path,
    accel_device_override: Option<&str>,
) -> Box<dyn AccelBackend> {
    if let Some(dev) = accel_device_override {
        return Box::new(AppleAneBackend::from_device_override(dev));
    }
    match load_accel_profile(profiles_root) {
        Ok(Some(profile)) => match profile.backend.as_str() {
            "apple-ane-v1" => Box::new(AppleAneBackend::from_profile(profile)),
            _ => Box::new(NoAccelBackend),
        },
        Ok(None) => Box::new(NoAccelBackend),
        Err(e) => {
            crate::log!(
                "rouge-dictation: accelerator profile validation failed ({e:?}); accelerator disabled"
            );
            Box::new(NoAccelBackend)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::os::unix::fs::symlink;
    use std::sync::atomic::{AtomicU64, Ordering};

    static SEQ: AtomicU64 = AtomicU64::new(0);

    fn temp_profiles(tag: &str) -> std::path::PathBuf {
        let n = SEQ.fetch_add(1, Ordering::Relaxed);
        let p = std::env::temp_dir().join(format!(
            "rouge-dictation-prof-{}-{}-{}",
            tag,
            std::process::id(),
            n
        ));
        let _ = fs::remove_dir_all(&p);
        fs::create_dir_all(&p).unwrap();
        p
    }

    const VALID_APPLE_JSON: &str = r#"{
  "format_version": 1,
  "vendor": "apple",
  "backend": "apple-ane-v1",
  "device": "/dev/accel/apple-ane",
  "fallback_device": "/dev/accel/accel0",
  "drm_driver_name": "ane",
  "max_total_bo_bytes": 268435456
}"#;

    #[test]
    fn missing_or_empty_profiles_root_yields_no_accel_backend() {
        let missing = std::env::temp_dir().join("rouge-dictation-no-such-profiles-root");
        let _ = fs::remove_dir_all(&missing);
        assert_eq!(load_accel_profile(&missing).unwrap(), None);
        let backend = resolve_backend(&missing, None);
        assert_eq!(backend.probe(), (false, None));
        assert!(!backend.matches_accelerator("apple-h13"));

        // Vendor dir without dictation/ subdir also yields None.
        let empty = temp_profiles("empty");
        fs::create_dir_all(empty.join("apple/power")).unwrap();
        assert_eq!(load_accel_profile(&empty).unwrap(), None);
        let _ = fs::remove_dir_all(&empty);
    }

    #[test]
    fn valid_apple_profile_loads_cleanly() {
        let root = temp_profiles("valid");
        let dir = root.join("apple/dictation");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("apple-ane.json"), VALID_APPLE_JSON).unwrap();

        let prof = load_accel_profile(&root).unwrap().unwrap();
        assert_eq!(prof.format_version, 1);
        assert_eq!(prof.vendor, "apple");
        assert_eq!(prof.backend, "apple-ane-v1");
        assert_eq!(prof.device, "/dev/accel/apple-ane");
        assert_eq!(prof.fallback_device.as_deref(), Some("/dev/accel/accel0"));
        assert_eq!(prof.drm_driver_name, "ane");
        assert_eq!(prof.max_total_bo_bytes, 256 << 20);

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn profile_validation_fails_closed_on_bad_fields_symlinks_and_duplicates() {
        // 1. Unknown JSON field rejected
        let bad_field = r#"{
  "format_version": 1,
  "vendor": "apple",
  "backend": "apple-ane-v1",
  "device": "/dev/accel/apple-ane",
  "drm_driver_name": "ane",
  "max_total_bo_bytes": 268435456,
  "extra": true
}"#;
        assert_eq!(
            parse_accel_profile(bad_field.as_bytes(), Some("apple")),
            Err(AccelProfileError::InvalidField("unknown_field"))
        );

        // 2. Non-/dev/accel/ device path rejected
        let bad_dev = r#"{
  "format_version": 1,
  "vendor": "apple",
  "backend": "apple-ane-v1",
  "device": "/dev/mem",
  "drm_driver_name": "ane",
  "max_total_bo_bytes": 268435456
}"#;
        assert_eq!(
            parse_accel_profile(bad_dev.as_bytes(), Some("apple")),
            Err(AccelProfileError::InvalidField("device"))
        );

        // 3. Traversal in device path rejected
        let bad_trav = r#"{
  "format_version": 1,
  "vendor": "apple",
  "backend": "apple-ane-v1",
  "device": "/dev/accel/../mem",
  "drm_driver_name": "ane",
  "max_total_bo_bytes": 268435456
}"#;
        assert_eq!(
            parse_accel_profile(bad_trav.as_bytes(), Some("apple")),
            Err(AccelProfileError::InvalidField("device"))
        );

        // 4. Oversized max_total_bo_bytes rejected
        let bad_bo = r#"{
  "format_version": 1,
  "vendor": "apple",
  "backend": "apple-ane-v1",
  "device": "/dev/accel/apple-ane",
  "drm_driver_name": "ane",
  "max_total_bo_bytes": 536870912
}"#;
        assert_eq!(
            parse_accel_profile(bad_bo.as_bytes(), Some("apple")),
            Err(AccelProfileError::InvalidField("max_total_bo_bytes"))
        );

        // 5. Symlinked profile rejected
        let root_sym = temp_profiles("symlink");
        let dir_sym = root_sym.join("apple/dictation");
        fs::create_dir_all(&dir_sym).unwrap();
        let target = root_sym.join("outside.json");
        fs::write(&target, VALID_APPLE_JSON).unwrap();
        symlink(&target, dir_sym.join("apple-ane.json")).unwrap();
        assert_eq!(
            load_accel_profile(&root_sym),
            Err(AccelProfileError::UnsafePath)
        );
        let _ = fs::remove_dir_all(&root_sym);

        // 6. Duplicate profiles rejected
        let root_dup = temp_profiles("dup");
        let dir_dup = root_dup.join("apple/dictation");
        fs::create_dir_all(&dir_dup).unwrap();
        fs::write(dir_dup.join("a.json"), VALID_APPLE_JSON).unwrap();
        fs::write(dir_dup.join("b.json"), VALID_APPLE_JSON).unwrap();
        assert_eq!(
            load_accel_profile(&root_dup),
            Err(AccelProfileError::DuplicateProfile)
        );
        let _ = fs::remove_dir_all(&root_dup);
    }
}
