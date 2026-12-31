// SPDX-License-Identifier: GPL-3.0-only
//! SEP kernel transport abstraction (`SepTransport`), real Linux ioctl + sysfs
//! backend (`LinuxSepTransport`), and deterministic in-process simulator
//! (`MockSepTransport`) for the `machine-secret` keeper.

#[cfg(any(test, feature = "mock"))]
use std::collections::BTreeMap;
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};
#[cfg(any(test, feature = "mock"))]
use std::sync::Mutex;

use crate::crypto::zeroize;
#[cfg(any(test, feature = "mock"))]
use crate::crypto::{p256_validate_pubkey, sha256, P256KeyPair};
use crate::uapi::*;

/// Errors returned by SEP transport calls, preserving exact Linux errno semantics.
#[derive(Debug)]
pub enum SepError {
    Einval,
    EkeyRejected,
    Eacces,
    EnoKey,
    EopNotSupp,
    Enodev,
    Ebusy,
    Eperm,
    EnoBufs,
    Eio,
    NotFound(String),
    Protocol(String),
    Io(std::io::Error),
}

impl SepError {
    pub fn from_raw_os_error(errno: i32) -> Self {
        // Linux generic / aarch64 errno values
        match errno {
            1 => SepError::Eperm,
            5 => SepError::Eio,
            13 => SepError::Eacces,
            16 => SepError::Ebusy,
            19 => SepError::Enodev,
            22 => SepError::Einval,
            95 => SepError::EopNotSupp,
            105 => SepError::EnoBufs,
            126 => SepError::EnoKey,
            129 => SepError::EkeyRejected,
            _ => SepError::Io(std::io::Error::from_raw_os_error(errno)),
        }
    }
}

impl fmt::Display for SepError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SepError::Einval => write!(f, "EINVAL (invalid argument)"),
            SepError::EkeyRejected => write!(f, "EKEYREJECTED (enclave rejected key)"),
            SepError::Eacces => write!(f, "EACCES (access denied)"),
            SepError::EnoKey => write!(f, "ENOKEY (missing key or identity)"),
            SepError::EopNotSupp => write!(f, "EOPNOTSUPP (operation not supported)"),
            SepError::Enodev => write!(f, "ENODEV (SEP unavailable)"),
            SepError::Ebusy => write!(f, "EBUSY (device busy)"),
            SepError::Eperm => write!(f, "EPERM (permission denied)"),
            SepError::EnoBufs => write!(f, "ENOBUFS (reply buffer smaller than receive window)"),
            SepError::Eio => write!(f, "EIO (enclave I/O error)"),
            SepError::NotFound(p) => write!(f, "not found: {p}"),
            SepError::Protocol(m) => write!(f, "protocol error: {m}"),
            SepError::Io(e) => write!(f, "I/O error: {e}"),
        }
    }
}

impl std::error::Error for SepError {}

impl From<std::io::Error> for SepError {
    fn from(e: std::io::Error) -> Self {
        if let Some(code) = e.raw_os_error() {
            match code {
                2 => SepError::NotFound(e.to_string()),
                _ => SepError::from_raw_os_error(code),
            }
        } else {
            SepError::Io(e)
        }
    }
}

pub type SepResult<T> = Result<T, SepError>;

/// Snapshot of `/sys/bus/platform/drivers/apple_sep/*/diag/*` attributes used by the keeper.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SepDiagSnapshot {
    pub sysfs_path: Option<String>,
    pub profile: Option<String>,
    pub protocol: Option<String>,
    pub state_dir: Option<String>,
    pub xart_guard: Option<String>,
    pub keystore: Option<String>,
}

/// Snapshot of `/sys/firmware/aurora/boot_security/*` attributes used for informational fields.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BootSecuritySnapshot {
    pub state: Option<String>,
    pub advisory: Option<bool>,
    pub pnon_crosscheck: Option<String>,
}

/// Abstract transport speaking the kernel SEP ioctl ABI required by `machine-secret`.
pub trait SepTransport: Send + Sync {
    fn key_get_info(&self) -> SepResult<SepKeyInfo>;
    fn key_derive(
        &self,
        flags: u32,
        handle: &[u8],
        peer_point: &[u8; SEP_KEY_PUB_LEN],
    ) -> SepResult<[u8; SEP_KEY_DERIVE_SHARED_LEN]>;
    fn key_clear(&self, flags: u32) -> SepResult<u32>;
    fn read_diag(&self) -> SepDiagSnapshot;
    fn read_boot_security(&self) -> BootSecuritySnapshot;
}

// ============================================================================
// LinuxSepTransport — Real Linux ioctl + sysfs implementation
// ============================================================================

pub struct LinuxSepTransport {
    dev_root: PathBuf,
    sys_root: PathBuf,
}

impl LinuxSepTransport {
    pub fn new() -> Self {
        Self {
            dev_root: PathBuf::from("/dev"),
            sys_root: PathBuf::from("/sys"),
        }
    }

    pub fn with_roots(dev_root: impl Into<PathBuf>, sys_root: impl Into<PathBuf>) -> Self {
        Self {
            dev_root: dev_root.into(),
            sys_root: sys_root.into(),
        }
    }

    fn find_diag_dir(&self) -> Option<PathBuf> {
        // Scan ONLY the exact platform driver-bound sysfs directory:
        // <sys_root>/bus/platform/drivers/apple_sep/*/diag
        let driver_dir = self.sys_root.join("bus/platform/drivers/apple_sep");
        if let Ok(entries) = fs::read_dir(&driver_dir) {
            for ent in entries.flatten() {
                let diag = ent.path().join("diag");
                if diag.is_dir() {
                    return Some(diag);
                }
            }
        }
        None
    }

    fn read_trimmed(path: &Path) -> Option<String> {
        fs::read_to_string(path).ok().map(|s| s.trim().to_string())
    }

    /// Reads a sysfs attribute stripping ONLY a single trailing newline (`sysfs_emit("%s\n")`).
    /// Never trims leading or trailing spaces so space-padded values cannot falsely match.
    fn read_sysfs_line(path: &Path) -> Option<String> {
        fs::read_to_string(path).ok().map(|mut s| {
            if s.ends_with('\n') {
                s.pop();
            }
            s
        })
    }

    #[cfg(target_os = "linux")]
    fn do_ioctl<T>(&self, dev_name: &str, cmd: u32, arg: *mut T) -> SepResult<()> {
        use std::fs::OpenOptions;
        use std::os::unix::io::AsRawFd;

        #[cfg(target_env = "musl")]
        extern "C" {
            fn ioctl(fd: core::ffi::c_int, request: core::ffi::c_int, ...) -> core::ffi::c_int;
        }
        #[cfg(not(target_env = "musl"))]
        extern "C" {
            fn ioctl(fd: core::ffi::c_int, request: core::ffi::c_ulong, ...) -> core::ffi::c_int;
        }

        let path = self.dev_root.join(dev_name);
        let file = OpenOptions::new().read(true).write(true).open(&path)?;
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
            let err = std::io::Error::last_os_error();
            return Err(SepError::from(err));
        }
        Ok(())
    }

    #[cfg(not(target_os = "linux"))]
    fn do_ioctl<T>(&self, dev_name: &str, cmd: u32, arg: *mut T) -> SepResult<()> {
        let _ = (&self.dev_root, dev_name, cmd, arg);
        Err(SepError::EopNotSupp)
    }
}

impl Default for LinuxSepTransport {
    fn default() -> Self {
        Self::new()
    }
}

/// Heap-allocated `SepKeyDerive` request wrapper that wipes all fields on drop.
struct WipingDeriveReq(Box<SepKeyDerive>);

impl WipingDeriveReq {
    fn new() -> Self {
        Self(Box::new(SepKeyDerive::default()))
    }

    fn wipe(&mut self) {
        use std::sync::atomic::{compiler_fence, Ordering};
        // SAFETY: `flags` and `handle_len` are valid initialized `u32` fields.
        unsafe {
            core::ptr::write_volatile(&mut self.0.flags, 0);
            core::ptr::write_volatile(&mut self.0.handle_len, 0);
        }
        compiler_fence(Ordering::SeqCst);
        zeroize(&mut self.0.peer_point);
        zeroize(&mut self.0.reserved);
        zeroize(&mut self.0.shared);
        zeroize(&mut self.0.handle);
    }
}

impl Drop for WipingDeriveReq {
    fn drop(&mut self) {
        self.wipe();
    }
}

impl SepTransport for LinuxSepTransport {
    fn key_get_info(&self) -> SepResult<SepKeyInfo> {
        let mut info = SepKeyInfo::default();
        self.do_ioctl("sep-key", SEP_KEY_GET_INFO, &mut info)?;
        Ok(info)
    }

    fn key_derive(
        &self,
        flags: u32,
        handle: &[u8],
        peer_point: &[u8; SEP_KEY_PUB_LEN],
    ) -> SepResult<[u8; SEP_KEY_DERIVE_SHARED_LEN]> {
        if (flags & !SEP_KEY_DERIVE_MACHINE_KEY) != 0 {
            return Err(SepError::Einval);
        }
        if (flags & SEP_KEY_DERIVE_MACHINE_KEY) != 0 {
            if !handle.is_empty() {
                return Err(SepError::Einval);
            }
        } else if handle.is_empty() || handle.len() > SEP_KEY_HANDLE_MAX {
            return Err(SepError::Einval);
        }
        let mut req = WipingDeriveReq::new();
        req.0.flags = flags;
        req.0.handle_len = handle.len() as u32;
        req.0.peer_point = *peer_point;
        if !handle.is_empty() {
            req.0.handle[..handle.len()].copy_from_slice(handle);
        }
        // Check ioctl return and non-zero 32-byte shared output BEFORE copying out;
        // `req` is wiped on drop on both success and error paths.
        self.do_ioctl("sep-key", SEP_KEY_DERIVE, req.0.as_mut())?;
        if req.0.shared.len() != SEP_KEY_DERIVE_SHARED_LEN
            || req.0.shared.iter().all(|&b| b == 0)
        {
            return Err(SepError::Eio);
        }
        let out = req.0.shared;
        drop(req);
        Ok(out)
    }

    fn key_clear(&self, flags: u32) -> SepResult<u32> {
        if (flags & !SEP_KEY_CLEAR_ALL) != 0 {
            return Err(SepError::Einval);
        }
        let mut req = SepKeyClear {
            flags,
            generation: 0,
            reserved: [0; 2],
        };
        self.do_ioctl("sep-key", SEP_KEY_CLEAR, &mut req)?;
        Ok(req.generation)
    }

    fn read_diag(&self) -> SepDiagSnapshot {
        let Some(dir) = self.find_diag_dir() else {
            return SepDiagSnapshot::default();
        };
        SepDiagSnapshot {
            sysfs_path: Some(dir.display().to_string()),
            profile: Self::read_sysfs_line(&dir.join("profile")),
            protocol: Self::read_sysfs_line(&dir.join("protocol")),
            state_dir: Self::read_sysfs_line(&dir.join("state_dir")),
            xart_guard: Self::read_sysfs_line(&dir.join("xart_guard")),
            keystore: Self::read_sysfs_line(&dir.join("keystore")),
        }
    }

    fn read_boot_security(&self) -> BootSecuritySnapshot {
        let dir = self.sys_root.join("firmware/aurora/boot_security");
        if !dir.is_dir() {
            return BootSecuritySnapshot::default();
        }
        BootSecuritySnapshot {
            state: Self::read_trimmed(&dir.join("state")),
            advisory: Self::read_trimmed(&dir.join("advisory")).and_then(|s| match s.as_str() {
                "0" => Some(false),
                "1" => Some(true),
                _ => None,
            }),
            pnon_crosscheck: Self::read_trimmed(&dir.join("pnon_crosscheck")),
        }
    }
}

// ============================================================================
// MockSepTransport — Deterministic in-process SEP simulator for keeper tests
// ============================================================================

#[cfg(any(test, feature = "mock"))]
#[derive(Clone)]
struct MockStoredKey {
    keypair: P256KeyPair,
    clear_generation: u32,
}

#[cfg(any(test, feature = "mock"))]
struct MockSepState {
    profile_name: String,
    protocol_name: String,
    state_dir: Option<String>,
    xart_guard: u8,
    keystore_state: String,
    uid_key: [u8; 32],
    identity_bag_secret: [u8; 32],
    clear_generation: u32,
    machine_secret_key: P256KeyPair,
    sep_keys: BTreeMap<[u8; 16], MockStoredKey>,
    next_id: u64,
    boot_security: BootSecuritySnapshot,
}

#[cfg(any(test, feature = "mock"))]
impl MockSepState {
    fn new(seed: &[u8]) -> Self {
        let uid_key = sha256(&[seed, b":uid-key"].concat());
        let identity_bag_secret = sha256(&[seed, b":identity-bag-secret"].concat());
        let secret_seed = sha256(&[&uid_key[..], b":machine-secret-refkey:0"].concat());
        Self {
            profile_name: "T6001/J375c (M1 Max)".to_string(),
            protocol_name: "sepos13".to_string(),
            state_dir: Some("/var/lib/rouge/machine/keeper/apple".to_string()),
            xart_guard: 1,
            keystore_state: "open".to_string(),
            uid_key,
            identity_bag_secret,
            clear_generation: 0,
            machine_secret_key: P256KeyPair::from_seed(&secret_seed),
            sep_keys: BTreeMap::new(),
            next_id: 1,
            boot_security: BootSecuritySnapshot {
                state: Some("verified".to_string()),
                advisory: Some(false),
                pnon_crosscheck: Some("match".to_string()),
            },
        }
    }

    fn next_uuid(&mut self, tag: &[u8]) -> [u8; 16] {
        let id = self.next_id;
        self.next_id += 1;
        let digest = sha256(&[&self.uid_key[..], tag, &id.to_le_bytes()].concat());
        let mut out = [0u8; 16];
        out.copy_from_slice(&digest[..16]);
        out
    }

    fn parse_handle_id(&self, handle: &[u8]) -> SepResult<([u8; 16], u8, Option<u32>)> {
        if handle.len() < 12 || handle[0..4] != SEP_KEY_HANDLE_MAGIC {
            return Err(SepError::Einval);
        }
        let version = handle[4];
        let flags = handle[5];
        let blob_len = u32::from_le_bytes(handle[8..12].try_into().unwrap()) as usize;
        let (hdr_len, uid) = if version == SEP_KEY_HANDLE_VERSION_USER {
            if handle.len() < 16 {
                return Err(SepError::Einval);
            }
            let uid = u32::from_le_bytes(handle[12..16].try_into().unwrap());
            (16usize, Some(uid))
        } else if version == SEP_KEY_HANDLE_VERSION_V1 {
            (12usize, None)
        } else {
            return Err(SepError::Einval);
        };
        if handle.len() != hdr_len + blob_len || blob_len < 16 {
            return Err(SepError::Einval);
        }
        let mut id = [0u8; 16];
        id.copy_from_slice(&handle[hdr_len..hdr_len + 16]);
        Ok((id, flags, uid))
    }
}

/// Thread-safe deterministic in-process SEP simulator for keeper unit and e2e tests.
#[cfg(any(test, feature = "mock"))]
pub struct MockSepTransport {
    state: Mutex<MockSepState>,
}

#[cfg(any(test, feature = "mock"))]
impl MockSepTransport {
    pub fn new() -> Self {
        Self::with_seed(b"rouge-sep-m1-sepos13-default")
    }

    pub fn with_seed(seed: &[u8]) -> Self {
        Self {
            state: Mutex::new(MockSepState::new(seed)),
        }
    }

    pub fn set_state_dir(&self, dir: impl Into<String>) {
        self.state.lock().unwrap().state_dir = Some(dir.into());
    }

    pub fn clear_state_dir(&self) {
        self.state.lock().unwrap().state_dir = None;
    }

    pub fn set_keystore_state(&self, state: impl Into<String>) {
        self.state.lock().unwrap().keystore_state = state.into();
    }

    pub fn set_boot_security(&self, bs: BootSecuritySnapshot) {
        self.state.lock().unwrap().boot_security = bs;
    }

    /// Mints a synthetic `SEPK` v1 handle bound to this mock SEP instance's current
    /// clear generation, for testing foreign/biometric/pre-clear handle rejection.
    pub fn mint_test_handle(&self, biometry: bool) -> Vec<u8> {
        let mut st = self.state.lock().unwrap();
        let id = st.next_uuid(b"sep-key-v1");
        let seed = sha256(&[&st.uid_key[..], b":p256:", &id[..]].concat());
        let kp = P256KeyPair::from_seed(&seed);
        let clear_gen = st.clear_generation;
        st.sep_keys.insert(
            id,
            MockStoredKey {
                keypair: kp,
                clear_generation: clear_gen,
            },
        );
        let hflags = if biometry {
            SEP_KEY_HANDLE_FLAG_BIOMETRY
        } else {
            0
        };
        let mut handle = Vec::with_capacity(12 + 16);
        handle.extend_from_slice(&SEP_KEY_HANDLE_MAGIC);
        handle.push(SEP_KEY_HANDLE_VERSION_V1);
        handle.push(hflags);
        handle.extend_from_slice(&0u16.to_le_bytes());
        handle.extend_from_slice(&(16u32).to_le_bytes());
        handle.extend_from_slice(&id);
        handle
    }
}

#[cfg(any(test, feature = "mock"))]
impl Default for MockSepTransport {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(any(test, feature = "mock"))]
impl SepTransport for MockSepTransport {
    fn key_get_info(&self) -> SepResult<SepKeyInfo> {
        let st = self.state.lock().unwrap();
        if st.keystore_state != "open" {
            return Err(SepError::Enodev);
        }
        Ok(SepKeyInfo {
            version: SEP_KEY_IFACE_VERSION,
            flags_supported: 0,
            handle_max: SEP_KEY_HANDLE_MAX as u32,
            features: SEP_KEY_FEATURE_DERIVE | SEP_KEY_FEATURE_CLEAR,
        })
    }

    fn key_derive(
        &self,
        flags: u32,
        handle: &[u8],
        peer_point: &[u8; SEP_KEY_PUB_LEN],
    ) -> SepResult<[u8; SEP_KEY_DERIVE_SHARED_LEN]> {
        if (flags & !SEP_KEY_DERIVE_MACHINE_KEY) != 0 {
            return Err(SepError::Einval);
        }
        if p256_validate_pubkey(peer_point).is_none() {
            return Err(SepError::Einval);
        }
        let st = self.state.lock().unwrap();
        if st.keystore_state != "open" {
            return Err(SepError::Enodev);
        }
        let shared = if (flags & SEP_KEY_DERIVE_MACHINE_KEY) != 0 {
            if !handle.is_empty() {
                return Err(SepError::Einval);
            }
            st.machine_secret_key
                .ecdh(peer_point)
                .ok_or(SepError::Einval)?
        } else {
            let (id, hflags, uid) = st.parse_handle_id(handle)?;
            if uid.is_some() || hflags != 0 {
                return Err(SepError::Einval);
            }
            let stored = st.sep_keys.get(&id).ok_or(SepError::EkeyRejected)?;
            if stored.clear_generation != st.clear_generation {
                return Err(SepError::EkeyRejected);
            }
            stored.keypair.ecdh(peer_point).ok_or(SepError::Einval)?
        };
        if shared.iter().all(|&b| b == 0) {
            return Err(SepError::Eio);
        }
        Ok(shared)
    }

    fn key_clear(&self, flags: u32) -> SepResult<u32> {
        if (flags & !SEP_KEY_CLEAR_ALL) != 0 {
            return Err(SepError::Einval);
        }
        let effective = if flags == 0 { SEP_KEY_CLEAR_ALL } else { flags };
        let mut st = self.state.lock().unwrap();
        if st.keystore_state != "open" {
            return Err(SepError::Enodev);
        }
        st.clear_generation = st.clear_generation.saturating_add(1);
        let gen = st.clear_generation;
        if (effective & SEP_KEY_CLEAR_ROTATE_KEYBAG) != 0 {
            st.identity_bag_secret =
                sha256(&[&st.identity_bag_secret[..], b":rotated:", &gen.to_le_bytes()].concat());
        }
        if (effective & SEP_KEY_CLEAR_ROTATE_REFKEY) != 0 {
            let new_seed = sha256(
                &[
                    &st.uid_key[..],
                    &st.identity_bag_secret[..],
                    b":machine-secret-refkey:",
                    &gen.to_le_bytes(),
                ]
                .concat(),
            );
            st.machine_secret_key = P256KeyPair::from_seed(&new_seed);
        }
        Ok(gen)
    }

    fn read_diag(&self) -> SepDiagSnapshot {
        let st = self.state.lock().unwrap();
        SepDiagSnapshot {
            sysfs_path: Some("mock://sys/bus/platform/drivers/apple_sep/sep/diag".to_string()),
            profile: Some(st.profile_name.clone()),
            protocol: Some(st.protocol_name.clone()),
            state_dir: st.state_dir.clone(),
            xart_guard: Some(st.xart_guard.to_string()),
            keystore: Some(st.keystore_state.clone()),
        }
    }

    fn read_boot_security(&self) -> BootSecuritySnapshot {
        self.state.lock().unwrap().boot_security.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn linux_transport_scans_only_exact_apple_sep_driver_diag_and_boot_security() {
        let base = std::env::temp_dir().join(format!("rouge-sep-sysfs-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        let diag = base.join("bus/platform/drivers/apple_sep/242400000.sep/diag");
        fs::create_dir_all(&diag).unwrap();
        fs::write(diag.join("profile"), "T6001/J375c\n").unwrap();
        fs::write(diag.join("protocol"), "sepos13\n").unwrap();
        fs::write(diag.join("state_dir"), "/var/lib/rouge/machine/keeper/apple\n").unwrap();
        fs::write(diag.join("xart_guard"), "1\n").unwrap();
        fs::write(diag.join("keystore"), "open\n").unwrap();

        let bs = base.join("firmware/aurora/boot_security");
        fs::create_dir_all(&bs).unwrap();
        fs::write(bs.join("state"), "verified\n").unwrap();
        fs::write(bs.join("advisory"), "0\n").unwrap();
        fs::write(bs.join("pnon_crosscheck"), "match\n").unwrap();

        let t = LinuxSepTransport::with_roots(base.join("dev"), &base);
        let snap = t.read_diag();
        assert_eq!(snap.sysfs_path.as_deref(), Some(diag.to_str().unwrap()));
        assert_eq!(snap.profile.as_deref(), Some("T6001/J375c"));
        assert_eq!(snap.protocol.as_deref(), Some("sepos13"));
        assert_eq!(
            snap.state_dir.as_deref(),
            Some("/var/lib/rouge/machine/keeper/apple")
        );
        assert_eq!(snap.xart_guard.as_deref(), Some("1"));
        assert_eq!(snap.keystore.as_deref(), Some("open"));

        let bs_snap = t.read_boot_security();
        assert_eq!(bs_snap.state.as_deref(), Some("verified"));
        assert_eq!(bs_snap.advisory, Some(false));
        assert_eq!(bs_snap.pnon_crosscheck.as_deref(), Some("match"));

        // Invalid/unreadable advisory must parse as None (never silently false/verified)
        fs::write(bs.join("advisory"), "invalid\n").unwrap();
        assert_eq!(t.read_boot_security().advisory, None);
        fs::remove_file(bs.join("advisory")).unwrap();
        assert_eq!(t.read_boot_security().advisory, None);

        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn find_diag_dir_rejects_wildcard_hyphen_and_debugfs_paths() {
        let base =
            std::env::temp_dir().join(format!("rouge-sep-strict-diag-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);

        // Populate every previously-accepted fallback path, but NOT bus/platform/drivers/apple_sep/*/diag
        let wrong_driver = base.join("bus/platform/drivers/apple-sep/242400000.sep/diag");
        let wildcard_dev = base.join("bus/platform/devices/242400000.sep/diag");
        let debugfs_dir = base.join("kernel/debug/sep");
        for d in [&wrong_driver, &wildcard_dev, &debugfs_dir] {
            fs::create_dir_all(d).unwrap();
            fs::write(d.join("keystore"), "open\n").unwrap();
            fs::write(d.join("state_dir"), "/var/lib/rouge/machine/keeper/apple\n").unwrap();
        }

        let t = LinuxSepTransport::with_roots(base.join("dev"), &base);
        assert!(t.read_diag().sysfs_path.is_none());

        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn k3_sysfs_state_dir_does_not_trim_whitespace() {
        let base = std::env::temp_dir().join(format!(
            "rouge-sep-k3-sysfs-state-dir-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&base);
        let diag = base.join("bus/platform/drivers/apple_sep/242400000.sep/diag");
        fs::create_dir_all(&diag).unwrap();
        fs::write(
            diag.join("state_dir"),
            " /var/lib/rouge/machine/keeper/apple \n",
        )
        .unwrap();

        let t = LinuxSepTransport::with_roots(base.join("dev"), &base);
        let snap = t.read_diag();
        assert_eq!(
            snap.state_dir.as_deref(),
            Some(" /var/lib/rouge/machine/keeper/apple "),
            "K3: diag/state_dir must strip only a single trailing newline, not spaces"
        );

        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn k8_wiping_derive_req_zeroes_all_fields() {
        let mut req = WipingDeriveReq::new();
        req.0.flags = SEP_KEY_DERIVE_MACHINE_KEY;
        req.0.handle_len = 16;
        req.0.peer_point.fill(0x11);
        req.0.reserved.fill(0x22);
        req.0.shared.fill(0x33);
        req.0.handle[..16].fill(0x44);

        req.wipe();
        assert_eq!(req.0.flags, 0);
        assert_eq!(req.0.handle_len, 0);
        assert!(req.0.peer_point.iter().all(|&b| b == 0));
        assert!(req.0.reserved.iter().all(|&b| b == 0));
        assert!(req.0.shared.iter().all(|&b| b == 0));
        assert!(req.0.handle.iter().all(|&b| b == 0));
    }
}
