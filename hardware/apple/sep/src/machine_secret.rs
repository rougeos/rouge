// SPDX-License-Identifier: GPL-3.0-only
//! Apple Silicon SEP `machine-secret` keeper for Rouge
//! (`/usr/libexec/rouge/variants/apple/machine-secret`).
//!
//! Implements the `machine-secret` keeper contract (`os/docs/sealing.md` section 5,
//! `os/docs/hardware-variant.md`):
//! - `probe [--wait SECONDS]`: exits `0` (ready), `1` (absent/no SEP), `2` (present but broken/timed out).
//!   Respects `ROUGE_KEEPER_STATE` and loads `modprobe apple-sep state_dir="$ROUGE_KEEPER_STATE"` if needed.
//! - `derive LABEL`: RFC 9380 `P256_XMD:SHA-256_SSWU_RO_` `HashToCurve_P256("rouge-sep-derive-v1" || LABEL)`
//!   -> `SEP_KEY_DERIVE` (in-enclave ECDH with the kernel-managed machine key)
//!   -> `HKDF-SHA256(ikm=Z, salt="rouge-sep-derive-v1", info=LABEL)` -> exact 32 non-zero raw bytes.
//! - `describe`: honest capability summary (`boot-state=none`, because `SEP_KEY_DERIVE`
//!   does not gate or alter its answer based on boot chain verification).
//! - `clear`: invokes `SEP_KEY_CLEAR` (`SEP_KEY_CLEAR_ALL`) to rotate the enclave identity secret,
//!   mint a fresh machine key, and advance the monotonic clear generation. The keeper stores no
//!   files of its own and performs no filesystem deletion.

use std::env;
use std::ffi::OsString;
use std::fmt;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use crate::crypto::{hash_to_curve_p256, hkdf_sha256, zeroize, SecretBytes};
use crate::transport::{BootSecuritySnapshot, SepError, SepResult, SepTransport};
use crate::uapi::*;

/// Environment variable set by `rouge-keeper` pointing to the persistent SEP state directory
/// on `@machine` (never ephemeral tmpfs `/var`).
pub const ENV_KEEPER_STATE: &str = "ROUGE_KEEPER_STATE";

/// Default persistent SEP state directory under `@machine` when `ROUGE_KEEPER_STATE` is unset.
pub const DEFAULT_KEEPER_STATE_DIR: &str = "/var/lib/rouge/machine/keeper/apple";

/// Domain prefix for `HashToCurve_P256(DOMAIN || LABEL)` and HKDF-SHA256 salt.
pub const DERIVE_DOMAIN: &[u8] = b"rouge-sep-derive-v1";

/// RFC 9380 Domain Separation Tag for `P256_XMD:SHA-256_SSWU_RO_`.
pub const DERIVE_H2C_DST: &[u8] = b"rouge-sep-derive-v1-P256_XMD:SHA-256_SSWU_RO_";

/// Output length of `derive LABEL` in raw bytes.
pub const DERIVE_OUTPUT_LEN: usize = 32;

/// Default `--wait` timeout for `probe` (seconds).
pub const DEFAULT_PROBE_WAIT_SECS: u64 = 10;

/// Maximum permitted `--wait` timeout for `probe` (seconds).
pub const MAX_PROBE_WAIT_SECS: u64 = 3600;

/// Exit codes matching the `rougeos/rouge` `/usr/libexec/rouge/machine-secret` probe contract.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProbeOutcome {
    /// Exit 0: Apple SEP hardware present, driver loaded, keystore open, `SEP_KEY_DERIVE` ready.
    Ready = 0,
    /// Exit 1: Non-Apple machine (no Apple Silicon Device Tree root compatible entry).
    Absent = 1,
    /// Exit 2: Apple Silicon hardware (or unreadable DT), but driver failed, timed out, or misconfigured.
    Broken = 2,
}

impl ProbeOutcome {
    pub const fn exit_code(self) -> u8 {
        self as u8
    }
}

/// Hardware family determined structurally from `<sys_root>/firmware/devicetree/base/compatible`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HardwareFamily {
    /// Root Device Tree `compatible` contains an `apple,*` entry.
    Apple,
    /// Root Device Tree `compatible` is readable, within the 64 KiB cap, has at least one
    /// non-empty entry, and contains no `apple,*` entry.
    NonApple,
}

/// Current effective UID on Unix (used only by tests and `--features mock` CLI).
#[cfg(all(unix, any(test, feature = "mock")))]
pub fn current_euid() -> u32 {
    extern "C" {
        fn geteuid() -> u32;
    }
    // SAFETY: `geteuid` is a POSIX syscall with no preconditions and cannot fail.
    unsafe { geteuid() }
}

/// Inspects `path` via `lstat` (`symlink_metadata`) without creating or modifying it.
///
/// Refuses if `lstat` fails, if `path` is a symlink, if `path` is not a directory,
/// or (on Unix) if its owner UID does not match `expected_uid` (`0` in production).
pub fn validate_state_dir_owned_by(path: &Path, expected_uid: u32) -> Result<(), String> {
    let meta = fs::symlink_metadata(path)
        .map_err(|e| format!("state_dir {} cannot be inspected: {e}", path.display()))?;
    let ft = meta.file_type();
    if ft.is_symlink() {
        return Err(format!("state_dir {} must not be a symlink", path.display()));
    }
    if !ft.is_dir() {
        return Err(format!("state_dir {} must be a directory", path.display()));
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        let actual_uid = meta.uid();
        if actual_uid != expected_uid {
            return Err(format!(
                "state_dir {} owned by uid {actual_uid}, expected uid {expected_uid}",
                path.display()
            ));
        }
    }
    #[cfg(not(unix))]
    {
        let _ = expected_uid;
    }
    Ok(())
}

/// Host environment hooks for hardware family detection, state-dir verification, and `modprobe`.
pub trait HostEnv: Send + Sync {
    /// Decides the hardware family from the Device Tree root `compatible` property.
    /// Requires positive evidence of another machine to return `Ok(HardwareFamily::NonApple)`;
    /// any open/read error (including `NotFound`), oversized file, or empty entry list MUST
    /// return `Err(...)` (fail closed -> `Broken`).
    fn detect_hardware_family(&self) -> Result<HardwareFamily, String>;
    /// Validates `state_dir` on disk via `lstat` without creating or chmodding it.
    fn validate_state_dir(&self, state_dir: &Path) -> Result<(), String>;
    /// Loads `apple-sep` with `state_dir=<state_dir>`, respecting `deadline`.
    fn load_sep_module(&self, state_dir: &Path, deadline: Instant) -> Result<(), String>;
    /// Sleep interval while polling for SEP bring-up.
    fn sleep_poll(&self, d: Duration) {
        thread::sleep(d);
    }
}

/// Real Linux host implementation inspecting `<sys_root>/firmware/devicetree/base/compatible`,
/// validating root ownership of `state_dir`, and invoking `modprobe apple-sep state_dir=...`
/// with a hard deadline.
pub struct LinuxHostEnv {
    sys_root: PathBuf,
    modprobe_bin: PathBuf,
    expected_state_uid: u32,
}

impl LinuxHostEnv {
    pub fn new() -> Self {
        Self {
            sys_root: PathBuf::from("/sys"),
            modprobe_bin: PathBuf::from("modprobe"),
            expected_state_uid: 0,
        }
    }

    pub fn with_roots(sys_root: impl Into<PathBuf>, modprobe_bin: impl Into<PathBuf>) -> Self {
        Self {
            sys_root: sys_root.into(),
            modprobe_bin: modprobe_bin.into(),
            expected_state_uid: 0,
        }
    }

    #[cfg(any(test, feature = "mock"))]
    pub fn with_expected_state_uid(mut self, uid: u32) -> Self {
        self.expected_state_uid = uid;
        self
    }

    fn run_command_with_deadline(
        cmd: &mut Command,
        deadline: Instant,
        desc: &str,
    ) -> Result<(), String> {
        const CHILD_POLL_INTERVAL: Duration = Duration::from_millis(20);

        let mut child = cmd
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| format!("failed to execute {desc}: {e}"))?;

        loop {
            match child.try_wait() {
                Ok(Some(status)) => {
                    if status.success() {
                        return Ok(());
                    }
                    let mut stderr_buf = Vec::new();
                    if let Some(stderr) = child.stderr.take() {
                        let _ = stderr.take(4096).read_to_end(&mut stderr_buf);
                    }
                    let stderr = String::from_utf8_lossy(&stderr_buf);
                    return Err(format!(
                        "{desc} failed ({status}): {}",
                        stderr.trim()
                    ));
                }
                Ok(None) => {
                    let now = Instant::now();
                    if now >= deadline {
                        let _ = child.kill();
                        let _ = child.wait();
                        return Err(format!("{desc} timed out"));
                    }
                    let remaining = deadline.saturating_duration_since(now);
                    thread::sleep(CHILD_POLL_INTERVAL.min(remaining));
                }
                Err(e) => {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err(format!("failed waiting for {desc}: {e}"));
                }
            }
        }
    }
}

impl Default for LinuxHostEnv {
    fn default() -> Self {
        Self::new()
    }
}

impl HostEnv for LinuxHostEnv {
    fn detect_hardware_family(&self) -> Result<HardwareFamily, String> {
        const MAX_DT_COMPATIBLE_BYTES: usize = 65_536;

        let compat_path = self.sys_root.join("firmware/devicetree/base/compatible");
        let file = match fs::File::open(&compat_path) {
            Ok(f) => f,
            Err(e)
                if e.kind() == std::io::ErrorKind::NotFound
                    && self.sys_root.join("firmware/acpi").is_dir() =>
            {
                return Ok(HardwareFamily::NonApple);
            }
            Err(e) => {
                return Err(format!(
                    "failed to open device tree compatible {}: {e}",
                    compat_path.display()
                ));
            }
        };
        let mut bytes = Vec::new();
        file.take((MAX_DT_COMPATIBLE_BYTES + 1) as u64)
            .read_to_end(&mut bytes)
            .map_err(|e| {
                format!(
                    "failed to read device tree compatible {}: {e}",
                    compat_path.display()
                )
            })?;
        if bytes.len() > MAX_DT_COMPATIBLE_BYTES {
            return Err("device tree compatible exceeds 64 KiB".to_string());
        }
        let mut saw_non_empty = false;
        for entry in bytes.split(|&b| b == 0).filter(|entry| !entry.is_empty()) {
            if entry.starts_with(b"apple,") {
                return Ok(HardwareFamily::Apple);
            }
            saw_non_empty = true;
        }
        if saw_non_empty {
            Ok(HardwareFamily::NonApple)
        } else {
            Err("device tree compatible has no non-empty entries".to_string())
        }
    }

    fn validate_state_dir(&self, state_dir: &Path) -> Result<(), String> {
        validate_state_dir_owned_by(state_dir, self.expected_state_uid)
    }

    fn load_sep_module(&self, state_dir: &Path, deadline: Instant) -> Result<(), String> {
        let dir_str = state_dir
            .to_str()
            .ok_or_else(|| "ROUGE_KEEPER_STATE path is not valid UTF-8".to_string())?;
        let normalized = normalize_state_dir(dir_str)?;
        validate_state_dir_owned_by(Path::new(&normalized), self.expected_state_uid)?;

        let arg = format!("state_dir={normalized}");
        let mut cmd = Command::new(&self.modprobe_bin);
        cmd.args(["apple-sep", &arg]);
        Self::run_command_with_deadline(&mut cmd, deadline, &format!("modprobe apple-sep {arg}"))
    }
}

/// Resolves a `ROUGE_KEEPER_STATE` value (or `None` when unset) strictly without trimming.
///
/// - `None` -> [`DEFAULT_KEEPER_STATE_DIR`]
/// - `Some(val)` -> must be valid UTF-8 and a strictly normalized absolute path.
pub fn resolve_keeper_state_dir_from(val: Option<OsString>) -> Result<PathBuf, String> {
    match val {
        None => Ok(PathBuf::from(DEFAULT_KEEPER_STATE_DIR)),
        Some(os) => {
            let s = os
                .to_str()
                .ok_or_else(|| format!("{ENV_KEEPER_STATE} is not valid UTF-8"))?;
            let validated = normalize_state_dir(s)?;
            Ok(PathBuf::from(validated))
        }
    }
}

/// Resolves `ROUGE_KEEPER_STATE` from the process environment via `env::var_os`.
///
/// Returns `Ok(DEFAULT_KEEPER_STATE_DIR)` only when the variable is unset.
/// Empty, non-UTF-8, whitespace-padded, relative, or non-normalized values return `Err`.
pub fn resolve_keeper_state_dir() -> Result<PathBuf, String> {
    resolve_keeper_state_dir_from(env::var_os(ENV_KEEPER_STATE))
}

/// Strictly validates a `state_dir` path to match the kernel driver's
/// `sep_store_validate_state_dir` contract:
/// - non-empty
/// - starts with `'/'`, never ends with `'/'` (rejects bare `"/"` and trailing slashes)
/// - no `"//"`, no `"."`, no `".."` components
/// - no whitespace, control, newline, or NUL characters (never trims)
pub fn normalize_state_dir(raw: &str) -> Result<String, String> {
    if raw.is_empty() {
        return Err("state_dir must not be empty".to_string());
    }
    if raw
        .bytes()
        .any(|b| b < 0x21 || b == 0x7f)
        || raw.chars().any(|c| c.is_whitespace() || c.is_control())
    {
        return Err(format!(
            "state_dir contains forbidden whitespace or control characters: {raw:?}"
        ));
    }
    if !raw.starts_with('/') {
        return Err(format!("state_dir must be an absolute path: {raw:?}"));
    }
    if raw.ends_with('/') {
        return Err(format!(
            "state_dir must not be root '/' or end with '/': {raw:?}"
        ));
    }
    if raw.contains("//") {
        return Err(format!("state_dir must not contain '//': {raw:?}"));
    }
    for comp in raw[1..].split('/') {
        if comp.is_empty() || comp == "." || comp == ".." {
            return Err(format!(
                "state_dir must be normalized without '.' or '..': {raw:?}"
            ));
        }
    }
    Ok(raw.to_string())
}

/// Deterministically maps `label` to an uncompressed NIST P-256 curve point
/// (`0x04 || X || Y`, 65 bytes) using RFC 9380 `P256_XMD:SHA-256_SSWU_RO_`:
///
/// $$P(\text{LABEL}) = \text{HashToCurve}_{\text{P-256}}(\text{"rouge-sep-derive-v1"} \parallel \text{LABEL})$$
pub fn label_to_p256_point(label: &[u8]) -> SepResult<[u8; SEP_KEY_PUB_LEN]> {
    if label.is_empty() {
        return Err(SepError::Einval);
    }
    let mut msg = Vec::with_capacity(DERIVE_DOMAIN.len() + label.len());
    msg.extend_from_slice(DERIVE_DOMAIN);
    msg.extend_from_slice(label);
    hash_to_curve_p256(&msg, DERIVE_H2C_DST)
        .ok_or_else(|| SepError::Protocol("RFC 9380 HashToCurve_P256 returned infinity".into()))
}

/// Derives the 32-byte machine secret from the raw 32-byte ECDH shared X coordinate `Z`:
///
/// `HKDF-SHA256(ikm=Z, salt="rouge-sep-derive-v1", info=LABEL)` (32 bytes).
pub fn kdf_from_shared(shared_x: &[u8; SEP_KEY_DERIVE_SHARED_LEN], label: &[u8]) -> SepResult<SecretBytes> {
    if label.is_empty() || shared_x.iter().all(|&b| b == 0) {
        return Err(SepError::Einval);
    }
    let okm = hkdf_sha256(DERIVE_DOMAIN, shared_x, label, DERIVE_OUTPUT_LEN)
        .map_err(|_| SepError::Einval)?;
    if okm.len() != DERIVE_OUTPUT_LEN || okm.iter().all(|&b| b == 0) {
        return Err(SepError::Eio);
    }
    Ok(SecretBytes::new(okm))
}

/// Result of a single readiness check in `probe()`.
enum ReadyCheck {
    Ready,
    Retry { sysfs_present: bool, reason: String },
    Fatal(String),
}

/// Checks whether a live `apple_sep` instance is ready and configured with `expected_state_dir`.
///
/// - `diag/state_dir` missing (`None`) while the driver is binding is retryable until the probe
///   deadline expires (`ReadyCheck::Retry`, which becomes `Broken` exit `2` on timeout).
/// - `diag/state_dir` present (`Some`) but invalid or mismatched fails closed immediately with
///   zero retries (`ReadyCheck::Fatal` -> exit `2`).
fn check_ready(transport: &dyn SepTransport, expected_state_dir: &str) -> ReadyCheck {
    let diag = transport.read_diag();
    if diag.sysfs_path.is_none() {
        return ReadyCheck::Retry {
            sysfs_present: false,
            reason: "apple_sep sysfs diag group not present yet".into(),
        };
    }
    let Some(actual) = diag.state_dir.as_deref() else {
        return ReadyCheck::Retry {
            sysfs_present: true,
            reason: format!(
                "apple_sep diag/state_dir missing or unreadable yet (expected {expected_state_dir:?}; refusing unverified state_dir)"
            ),
        };
    };
    let norm_actual = match normalize_state_dir(actual) {
        Ok(v) => v,
        Err(e) => {
            return ReadyCheck::Fatal(format!(
                "apple_sep diag/state_dir={actual:?} invalid ({e}); expected {expected_state_dir:?}"
            ));
        }
    };
    if norm_actual != expected_state_dir {
        return ReadyCheck::Fatal(format!(
            "apple_sep loaded with state_dir={actual:?}, expected {expected_state_dir:?} (refusing ephemeral or mismatched state)"
        ));
    }
    match diag.keystore.as_deref() {
        Some("open") => {}
        Some("closed") => {
            return ReadyCheck::Fatal("apple_sep keystore bring-up ended closed".into());
        }
        other => {
            return ReadyCheck::Retry {
                sysfs_present: true,
                reason: format!("apple_sep keystore still pending ({other:?})"),
            };
        }
    }
    let info = match transport.key_get_info() {
        Ok(info) => info,
        Err(e) => {
            return ReadyCheck::Retry {
                sysfs_present: true,
                reason: format!("/dev/sep-key unavailable: {e}"),
            };
        }
    };
    if (info.features & SEP_KEY_FEATURE_DERIVE) == 0 {
        return ReadyCheck::Fatal(format!(
            "/dev/sep-key lacks SEP_KEY_FEATURE_DERIVE (features=0x{:x}); upgrade kernel",
            info.features
        ));
    }
    ReadyCheck::Ready
}

/// Implements `machine-secret probe [--wait SECONDS]`.
///
/// Decides the hardware family FIRST from the Device Tree root `compatible` property before
/// validating `--wait` or `state_dir`:
/// - `ProbeOutcome::Absent` (exit `1`): Non-Apple machine (positive non-Apple DT `compatible`).
/// - `ProbeOutcome::Ready` (exit `0`): Apple Silicon SEP ready for `derive`.
/// - `ProbeOutcome::Broken` (exit `2`): Missing/unreadable/empty/oversized DT, or Apple Silicon
///   hardware with invalid timeout/state_dir, load failure, timeout, or misconfiguration.
pub fn probe(
    transport: &dyn SepTransport,
    host: &dyn HostEnv,
    state_dir: &Path,
    wait_secs: u64,
) -> (ProbeOutcome, String) {
    // 10 -> 20 -> 50 ms backoff cuts average probe wake latency from ~50 ms
    // while keeping polling light across multi-second SEP startup (T842).
    const POLL_BACKOFF_MS: [u64; 3] = [10, 20, 50];
    let mut poll_step: usize = 0;
    let mut next_poll_interval = || {
        let ms = POLL_BACKOFF_MS[poll_step.min(POLL_BACKOFF_MS.len() - 1)];
        poll_step = poll_step.saturating_add(1);
        Duration::from_millis(ms)
    };

    // First decide the hardware family structurally from DT root compatible.
    // On NonApple machines, return Absent (1) immediately before validating wait_secs or state_dir.
    // On Apple hardware, probe may ONLY return Ready (0) or Broken (2), NEVER Absent (1).
    match host.detect_hardware_family() {
        Ok(HardwareFamily::Apple) => {}
        Ok(HardwareFamily::NonApple) => {
            return (
                ProbeOutcome::Absent,
                "no Apple Silicon hardware detected".into(),
            );
        }
        Err(e) => {
            return (ProbeOutcome::Broken, e);
        }
    }

    if wait_secs > MAX_PROBE_WAIT_SECS {
        return (
            ProbeOutcome::Broken,
            format!("--wait value {wait_secs}s exceeds maximum {MAX_PROBE_WAIT_SECS}s"),
        );
    }
    let Some(deadline) = Instant::now().checked_add(Duration::from_secs(wait_secs)) else {
        return (
            ProbeOutcome::Broken,
            format!("--wait value {wait_secs}s overflows clock deadline"),
        );
    };

    let expected_dir = match state_dir
        .to_str()
        .ok_or_else(|| "ROUGE_KEEPER_STATE path is not valid UTF-8".to_string())
        .and_then(normalize_state_dir)
    {
        Ok(d) => d,
        Err(e) => {
            return (
                ProbeOutcome::Broken,
                format!("invalid ROUGE_KEEPER_STATE path: {e}"),
            );
        }
    };

    // Validate the existing state_dir via lstat without creating or chmodding it.
    if let Err(e) = host.validate_state_dir(Path::new(&expected_dir)) {
        return (ProbeOutcome::Broken, e);
    }

    // Fast path: check if driver is already loaded and ready.
    match check_ready(transport, &expected_dir) {
        ReadyCheck::Ready => return (ProbeOutcome::Ready, "apple-sep ready".into()),
        ReadyCheck::Fatal(fatal) => return (ProbeOutcome::Broken, fatal),
        ReadyCheck::Retry {
            sysfs_present: false,
            ..
        } => {
            // Load apple-sep with explicit state_dir if not yet bound, bounded by whole-probe deadline.
            if let Err(e) = host.load_sep_module(Path::new(&expected_dir), deadline) {
                return (ProbeOutcome::Broken, e);
            }
        }
        ReadyCheck::Retry {
            sysfs_present: true,
            reason,
        } => {
            let now = Instant::now();
            if now >= deadline {
                return (
                    ProbeOutcome::Broken,
                    format!("apple-sep not ready after {wait_secs}s: {reason}"),
                );
            }
            let remaining = deadline.saturating_duration_since(now);
            host.sleep_poll(next_poll_interval().min(remaining));
        }
    }

    loop {
        match check_ready(transport, &expected_dir) {
            ReadyCheck::Ready => return (ProbeOutcome::Ready, "apple-sep ready".into()),
            ReadyCheck::Fatal(fatal) => return (ProbeOutcome::Broken, fatal),
            ReadyCheck::Retry { reason, .. } => {
                let now = Instant::now();
                if now >= deadline {
                    return (
                        ProbeOutcome::Broken,
                        format!("apple-sep not ready after {wait_secs}s: {reason}"),
                    );
                }
                let remaining = deadline.saturating_duration_since(now);
                host.sleep_poll(next_poll_interval().min(remaining));
            }
        }
    }
}

/// Implements `machine-secret derive LABEL` using the kernel-managed machine ref-key
/// (`SEP_KEY_DERIVE_MACHINE_KEY`).
pub fn derive_label(transport: &dyn SepTransport, label: &[u8]) -> SepResult<SecretBytes> {
    let peer_point = label_to_p256_point(label)?;
    let mut shared = transport.key_derive(SEP_KEY_DERIVE_MACHINE_KEY, &[], &peer_point)?;
    let result = kdf_from_shared(&shared, label);
    zeroize(&mut shared);
    result
}

/// Derives a 32-byte secret using an explicit plain (`Policy::None`) `SEPK` v1 handle.
/// Used in unit tests for planted/foreign handle rejection and post-clear replay refusal.
#[cfg(test)]
pub fn derive_label_with_handle(
    transport: &dyn SepTransport,
    handle: &[u8],
    label: &[u8],
) -> SepResult<SecretBytes> {
    let peer_point = label_to_p256_point(label)?;
    let mut shared = transport.key_derive(0, handle, &peer_point)?;
    let result = kdf_from_shared(&shared, label);
    zeroize(&mut shared);
    result
}

/// Structured output of `machine-secret describe`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BackendDescription {
    pub backend: String,
    pub profile: String,
    pub protocol: String,
    pub bus_protected: bool,
    pub boot_state: String,
    pub boot_chain_verified: bool,
    pub reduced_reason: Option<String>,
    pub state_dir: String,
    pub xart_guard: String,
    pub clear_supported: bool,
}

impl BackendDescription {
    fn push_kv(out: &mut String, key: &str, value: &str) -> Result<(), String> {
        if value.contains('\n') || value.contains('\r') {
            return Err(format!(
                "describe field {key:?} contains forbidden newline character"
            ));
        }
        out.push_str(key);
        out.push('=');
        out.push_str(value);
        out.push('\n');
        Ok(())
    }

    /// Renders canonical single-line `key=value` lines for
    /// `/usr/libexec/rouge/variants/apple/machine-secret describe`.
    ///
    /// Fails closed if any field contains `'\n'` or `'\r'`.
    pub fn format_kv(&self) -> Result<String, String> {
        let mut out = String::new();
        // Required contract keys (os/docs/sealing.md, os/docs/hardware-variant.md):
        Self::push_kv(&mut out, "machine-bound", "yes")?;
        Self::push_kv(&mut out, "boot-state", &self.boot_state)?;
        Self::push_kv(&mut out, "survives-os-update", "yes")?;
        Self::push_kv(
            &mut out,
            "cleared-by",
            if self.clear_supported {
                "machine-secret-clear"
            } else {
                "erase-all-content-or-recovery"
            },
        )?;
        Self::push_kv(&mut out, "answers-in-initramfs", "no")?;
        // Additional diagnostic metadata:
        Self::push_kv(&mut out, "backend", &self.backend)?;
        Self::push_kv(&mut out, "profile", &self.profile)?;
        Self::push_kv(&mut out, "protocol", &self.protocol)?;
        Self::push_kv(
            &mut out,
            "bus-protected",
            if self.bus_protected { "yes" } else { "no" },
        )?;
        Self::push_kv(
            &mut out,
            "boot-chain-verified",
            if self.boot_chain_verified { "yes" } else { "no" },
        )?;
        if let Some(reason) = &self.reduced_reason {
            Self::push_kv(&mut out, "reduced-reason", reason)?;
        }
        Self::push_kv(&mut out, "state-dir", &self.state_dir)?;
        Self::push_kv(&mut out, "xart-guard", &self.xart_guard)?;
        Self::push_kv(
            &mut out,
            "clear-supported",
            if self.clear_supported { "yes" } else { "no" },
        )?;
        let summary = format!(
            "Apple Silicon Secure Enclave ({}, {}/{}, in-enclave ECDH)",
            self.backend, self.profile, self.protocol
        );
        Self::push_kv(&mut out, "summary", &summary)?;
        Ok(out)
    }
}

/// Evaluates informational boot-chain verification status from `aurora/boot_security`.
///
/// Fails closed: any missing or unreadable attribute (including `advisory`) counts as
/// not verified. This field is informational only; `boot-state` remains `none` because
/// `SEP_KEY_DERIVE` itself does not depend on what was booted.
fn is_boot_chain_verified(bs: &BootSecuritySnapshot) -> bool {
    bs.state.as_deref() == Some("verified")
        && bs.advisory == Some(false)
        && bs.pnon_crosscheck.as_deref() == Some("match")
}

/// Implements `machine-secret describe`.
///
/// Fails closed if `SEP_KEY_GET_INFO` fails rather than guessing `cleared-by`.
pub fn describe(transport: &dyn SepTransport) -> SepResult<BackendDescription> {
    let key_info = transport.key_get_info()?;
    let diag = transport.read_diag();
    let bs = transport.read_boot_security();
    let boot_chain_verified = is_boot_chain_verified(&bs);

    let profile = diag
        .profile
        .clone()
        .unwrap_or_else(|| "unknown".to_string());
    let protocol = diag
        .protocol
        .clone()
        .unwrap_or_else(|| "unknown".to_string());
    let state_dir = diag
        .state_dir
        .clone()
        .unwrap_or_else(|| "unknown".to_string());
    let xart_guard = diag
        .xart_guard
        .clone()
        .unwrap_or_else(|| "unknown".to_string());
    let clear_supported = (key_info.features & SEP_KEY_FEATURE_CLEAR) != 0;

    Ok(BackendDescription {
        backend: "apple-sep".to_string(),
        profile,
        protocol,
        bus_protected: true,
        boot_state: "none".to_string(),
        boot_chain_verified,
        reduced_reason: Some("derive-not-bound-to-boot-state".to_string()),
        state_dir,
        xart_guard,
        clear_supported,
    })
}

/// Errors returned by `machine-secret clear`, carrying the exact CLI exit code.
#[derive(Debug)]
pub enum ClearError {
    /// Exit 1: open error, `SEP_KEY_GET_INFO` failure, or `SEP_KEY_CLEAR` ioctl error.
    Failed(SepError),
    /// Exit 2: driver `SEP_KEY_GET_INFO` succeeded without `SEP_KEY_FEATURE_CLEAR`.
    Unsupported(u32),
}

impl ClearError {
    pub const fn exit_code(&self) -> u8 {
        match self {
            ClearError::Failed(_) => 1,
            ClearError::Unsupported(_) => 2,
        }
    }
}

impl fmt::Display for ClearError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ClearError::Failed(e) => write!(f, "{e}"),
            ClearError::Unsupported(features) => write!(
                f,
                "/dev/sep-key driver does not support SEP_KEY_CLEAR (features=0x{features:x})"
            ),
        }
    }
}

impl std::error::Error for ClearError {}

/// Implements `machine-secret clear`.
///
/// First queries `SEP_KEY_GET_INFO`:
/// - If `GET_INFO` succeeds and `SEP_KEY_FEATURE_CLEAR` is unset -> `Err(ClearError::Unsupported)` (exit `2`).
/// - Otherwise invokes `SEP_KEY_CLEAR` (`SEP_KEY_CLEAR_ALL`) -> `Ok(gen)` (exit `0`).
/// - Any transport/ioctl failure (`GET_INFO` failure, open error, `SEP_KEY_CLEAR` error) -> `Err(ClearError::Failed)` (exit `1`).
pub fn clear(transport: &dyn SepTransport) -> Result<u32, ClearError> {
    let info = transport.key_get_info().map_err(ClearError::Failed)?;
    if (info.features & SEP_KEY_FEATURE_CLEAR) == 0 {
        return Err(ClearError::Unsupported(info.features));
    }
    transport
        .key_clear(SEP_KEY_CLEAR_ALL)
        .map_err(ClearError::Failed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::crypto::{hex_encode, p256_validate_pubkey};
    use crate::transport::{BootSecuritySnapshot, MockSepTransport, SepDiagSnapshot};
    use std::sync::atomic::{AtomicUsize, Ordering};

    struct MockHostEnv {
        family: Result<HardwareFamily, String>,
        load_calls: AtomicUsize,
        fail_load: bool,
    }

    impl MockHostEnv {
        fn present() -> Self {
            Self {
                family: Ok(HardwareFamily::Apple),
                load_calls: AtomicUsize::new(0),
                fail_load: false,
            }
        }

        fn absent() -> Self {
            Self {
                family: Ok(HardwareFamily::NonApple),
                load_calls: AtomicUsize::new(0),
                fail_load: false,
            }
        }
    }

    impl HostEnv for MockHostEnv {
        fn detect_hardware_family(&self) -> Result<HardwareFamily, String> {
            self.family.clone()
        }

        fn validate_state_dir(&self, _state_dir: &Path) -> Result<(), String> {
            Ok(())
        }

        fn load_sep_module(&self, _state_dir: &Path, _deadline: Instant) -> Result<(), String> {
            self.load_calls.fetch_add(1, Ordering::SeqCst);
            if self.fail_load {
                return Err("simulated modprobe failure".into());
            }
            Ok(())
        }

        fn sleep_poll(&self, _d: Duration) {}
    }

    struct FixedSharedSecretTransport {
        expected_peer_point: [u8; SEP_KEY_PUB_LEN],
        fixed_shared: [u8; SEP_KEY_DERIVE_SHARED_LEN],
    }

    impl SepTransport for FixedSharedSecretTransport {
        fn key_get_info(&self) -> SepResult<SepKeyInfo> {
            Err(SepError::EopNotSupp)
        }

        fn key_derive(
            &self,
            flags: u32,
            handle: &[u8],
            peer_point: &[u8; SEP_KEY_PUB_LEN],
        ) -> SepResult<[u8; SEP_KEY_DERIVE_SHARED_LEN]> {
            assert_eq!(flags, SEP_KEY_DERIVE_MACHINE_KEY);
            assert!(handle.is_empty());
            assert_eq!(peer_point, &self.expected_peer_point);
            Ok(self.fixed_shared)
        }

        fn key_clear(&self, _flags: u32) -> SepResult<u32> {
            Err(SepError::EopNotSupp)
        }

        fn read_diag(&self) -> SepDiagSnapshot {
            SepDiagSnapshot::default()
        }

        fn read_boot_security(&self) -> BootSecuritySnapshot {
            BootSecuritySnapshot::default()
        }
    }

    #[test]
    fn golden_e2e_derive_fixed_label_and_fixed_shared_secret() {
        let label = b"rouge machine-area v2";
        let fixed_shared: [u8; SEP_KEY_DERIVE_SHARED_LEN] = [
            0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88,
            0x99, 0xaa, 0xbb, 0xcc, 0xdd, 0xee, 0xff, 0x00,
            0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88,
            0x99, 0xaa, 0xbb, 0xcc, 0xdd, 0xee, 0xff, 0x00,
        ];
        // Independently verified RFC 9380 P256_XMD:SHA-256_SSWU_RO_ point for
        // msg = "rouge-sep-derive-v1" || "rouge machine-area v2",
        // dst = "rouge-sep-derive-v1-P256_XMD:SHA-256_SSWU_RO_".
        let expected_peer_point: [u8; SEP_KEY_PUB_LEN] = crate::crypto::hex_decode(
            "04\
             7296d76f35f016c1205f206174dfd1122126e5bfe7cccc8afb5e0e201da6ab5c\
             a1c4c172f931ccfbc5a40844a780bc3d988202b2d2e7c14e3801d97e0ad4e16b",
        )
        .unwrap()
        .try_into()
        .unwrap();

        let transport = FixedSharedSecretTransport {
            expected_peer_point,
            fixed_shared,
        };
        let derived = derive_label(&transport, label).unwrap();
        assert_eq!(derived.len(), 32);
        // Independently verified HKDF-SHA256(
        //   salt="rouge-sep-derive-v1",
        //   ikm=112233445566778899aabbccddeeff00112233445566778899aabbccddeeff00,
        //   info="rouge machine-area v2",
        //   L=32
        // )
        assert_eq!(
            hex_encode(derived.as_slice()),
            "de14fa7cc77bc745b0b447e1f0cd02714c3caaf1cade303ae1e32f0514619e14"
        );

        // Full deterministic mock ECDH + HKDF-SHA256 golden vector.
        let mock = MockSepTransport::with_seed(b"rouge-golden-machine-seed-v1");
        let mock_derived = derive_label(&mock, label).unwrap();
        assert_eq!(
            hex_encode(mock_derived.as_slice()),
            "87fa59505e970985e2d96fcf899818bb21dc5978f247faaf58ddfbaea0c66db1"
        );
    }

    #[test]
    fn rfc9380_label_mapping_and_hkdf_derivation_deterministic_and_distinct() {
        let sep = MockSepTransport::new();

        // Deterministic RFC 9380 point mapping
        let pt1 = label_to_p256_point(b"rouge machine-area v1").unwrap();
        let pt2 = label_to_p256_point(b"rouge machine-area v1").unwrap();
        let pt_id = label_to_p256_point(b"rouge machine-id v1").unwrap();
        assert_eq!(pt1, pt2);
        assert_ne!(pt1, pt_id);
        assert!(p256_validate_pubkey(&pt1).is_some());
        assert!(p256_validate_pubkey(&pt_id).is_some());
        assert_eq!(
            hex_encode(&pt1[1..33]),
            "702c265122f0764a6ca5fdbc2a76382273e664017c0ff11be7359ec75230cade"
        );
        assert!(matches!(label_to_p256_point(b""), Err(SepError::Einval)));

        // Derive returns exact 32 non-zero deterministic bytes per label
        let s_area_1 = derive_label(&sep, b"rouge machine-area v1").unwrap();
        let s_area_2 = derive_label(&sep, b"rouge machine-area v1").unwrap();
        let s_id = derive_label(&sep, b"rouge machine-id v1").unwrap();
        assert_eq!(s_area_1.len(), 32);
        assert!(!s_area_1.iter().all(|&b| b == 0));
        assert_eq!(s_area_1.as_slice(), s_area_2.as_slice());
        assert_ne!(s_area_1.as_slice(), s_id.as_slice());

        // Different machines (different hardware UID/ref-key) derive distinct secrets for same label
        let other_mac = MockSepTransport::with_seed(b"another-mac-hardware-uid");
        let s_other = derive_label(&other_mac, b"rouge machine-area v1").unwrap();
        assert_ne!(s_area_1.as_slice(), s_other.as_slice());

        // HKDF-SHA256 matches direct computation from raw SEP_KEY_DERIVE shared X
        let raw_z = sep
            .key_derive(SEP_KEY_DERIVE_MACHINE_KEY, &[], &pt1)
            .unwrap();
        let expected = hkdf_sha256(DERIVE_DOMAIN, &raw_z, b"rouge machine-area v1", 32).unwrap();
        assert_eq!(s_area_1.as_slice(), expected.as_slice());
    }

    #[test]
    fn planted_and_foreign_blobs_refused_and_post_clear_replay_refused() {
        let sep = MockSepTransport::new();
        let foreign_mac = MockSepTransport::with_seed(b"foreign-attacker-mac");

        // 1. Foreign handle minted on another Mac is refused with EkeyRejected.
        let foreign_handle = foreign_mac.mint_test_handle(false);
        assert!(matches!(
            derive_label_with_handle(&sep, &foreign_handle, b"rouge machine-area v1"),
            Err(SepError::EkeyRejected)
        ));

        // 2. Planted garbage / truncated / biometric handles are refused with Einval.
        let garbage = [0xdeu8; 64];
        assert!(matches!(
            derive_label_with_handle(&sep, &garbage, b"rouge machine-area v1"),
            Err(SepError::Einval)
        ));
        let bio_handle = sep.mint_test_handle(true);
        assert!(matches!(
            derive_label_with_handle(&sep, &bio_handle, b"rouge machine-area v1"),
            Err(SepError::Einval)
        ));

        // 3. Off-curve peer point is refused with Einval before enclave ECDH.
        let mut off_curve = label_to_p256_point(b"rouge machine-area v1").unwrap();
        off_curve[64] ^= 0x01;
        assert!(matches!(
            sep.key_derive(SEP_KEY_DERIVE_MACHINE_KEY, &[], &off_curve),
            Err(SepError::Einval)
        ));

        // 4. Pre-clear handle and pre-clear machine-secret derivation.
        let pre_clear_secret = derive_label(&sep, b"rouge machine-area v1").unwrap();
        let pre_clear_handle = sep.mint_test_handle(false);
        let pre_clear_handle_secret =
            derive_label_with_handle(&sep, &pre_clear_handle, b"rouge machine-area v1").unwrap();
        assert_eq!(pre_clear_handle_secret.len(), 32);

        // 5. Invoke clear: bumps generation, rotates keybag + machine ref-key via SEP_KEY_CLEAR only.
        let gen = clear(&sep).unwrap();
        assert_eq!(gen, 1);

        // 6. Post-clear derivation produces a completely different 32-byte secret!
        let post_clear_secret = derive_label(&sep, b"rouge machine-area v1").unwrap();
        assert_ne!(pre_clear_secret.as_slice(), post_clear_secret.as_slice());

        // 7. Replaying the pre-clear handle is permanently refused with EkeyRejected!
        assert!(matches!(
            derive_label_with_handle(&sep, &pre_clear_handle, b"rouge machine-area v1"),
            Err(SepError::EkeyRejected)
        ));
    }

    #[test]
    fn probe_exit_codes_and_state_dir_mismatch_and_describe_honesty() {
        let state = Path::new("/var/lib/rouge/machine/keeper/apple");

        // Ready SEP -> exit 0
        let sep = MockSepTransport::new();
        let host = MockHostEnv::present();
        let (outcome, _) = probe(&sep, &host, state, 1);
        assert_eq!(outcome, ProbeOutcome::Ready);
        assert_eq!(outcome.exit_code(), 0);

        // Missing/unreadable state_dir past deadline MUST fail closed as broken (exit 2)
        sep.clear_state_dir();
        let (outcome, msg) = probe(&sep, &host, state, 0);
        assert_eq!(outcome, ProbeOutcome::Broken);
        assert_eq!(outcome.exit_code(), 2);
        assert!(msg.contains("state_dir"));

        // Also verify fail-closed on LinuxSepTransport when diag/state_dir file is missing
        let missing_dir = std::env::temp_dir().join(format!(
            "rouge-machine-secret-missing-state-dir-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&missing_dir);
        let diag = missing_dir.join("bus/platform/drivers/apple_sep/242400000.sep/diag");
        fs::create_dir_all(&diag).unwrap();
        fs::write(diag.join("keystore"), "open\n").unwrap();
        let missing_t =
            crate::transport::LinuxSepTransport::with_roots(missing_dir.join("dev"), &missing_dir);
        let (outcome, msg) = probe(&missing_t, &host, state, 0);
        assert_eq!(outcome, ProbeOutcome::Broken);
        assert_eq!(outcome.exit_code(), 2);
        assert!(msg.contains("state_dir"));
        let _ = fs::remove_dir_all(&missing_dir);

        // State dir mismatch (e.g. driver loaded against ephemeral /var/lib) -> exit 2
        sep.set_state_dir("/var/lib");
        let (outcome, msg) = probe(&sep, &host, state, 1);
        assert_eq!(outcome, ProbeOutcome::Broken);
        assert_eq!(outcome.exit_code(), 2);
        assert!(msg.contains("state_dir"));
        sep.set_state_dir("/var/lib/rouge/machine/keeper/apple");

        // Closed keystore -> exit 2
        sep.set_keystore_state("closed");
        let (outcome, _) = probe(&sep, &host, state, 1);
        assert_eq!(outcome, ProbeOutcome::Broken);
        assert_eq!(outcome.exit_code(), 2);

        // Absent hardware (LinuxSepTransport pointing at empty sysfs + MockHostEnv::absent) -> exit 1
        let empty = std::env::temp_dir().join(format!(
            "rouge-machine-secret-absent-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&empty);
        fs::create_dir_all(&empty).unwrap();
        let absent_t = crate::transport::LinuxSepTransport::with_roots(empty.join("dev"), &empty);
        let absent_h = MockHostEnv::absent();
        let (outcome, _) = probe(&absent_t, &absent_h, state, 0);
        assert_eq!(outcome, ProbeOutcome::Absent);
        assert_eq!(outcome.exit_code(), 1);

        // Hardware present in DT but modprobe fails -> exit 2
        let mut failing_h = MockHostEnv::present();
        failing_h.fail_load = true;
        let (outcome, _) = probe(&absent_t, &failing_h, state, 0);
        assert_eq!(outcome, ProbeOutcome::Broken);
        assert_eq!(outcome.exit_code(), 2);
        assert_eq!(failing_h.load_calls.load(Ordering::SeqCst), 1);

        // Describe MUST fail when GET_INFO fails (K6: never print guessed cleared-by)
        assert!(describe(&absent_t).is_err());
        let _ = fs::remove_dir_all(&empty);

        // Describe fallback when diag/state_dir is unavailable (with GET_INFO succeeding)
        // MUST be "unknown" (not "/var/lib")
        sep.set_keystore_state("open");
        sep.clear_state_dir();
        let desc_no_state = describe(&sep).unwrap();
        assert_eq!(desc_no_state.state_dir, "unknown");
        assert_eq!(desc_no_state.boot_state, "none");
        sep.set_state_dir("/var/lib/rouge/machine/keeper/apple");

        // Describe honesty: even with verified boot chain + matching pnon, boot-state MUST be "none"
        // because SEP_KEY_DERIVE itself does not gate or alter answers based on boot chain state.
        let desc = describe(&sep).unwrap();
        assert_eq!(desc.backend, "apple-sep");
        assert_eq!(desc.boot_state, "none");
        assert!(desc.boot_chain_verified);
        assert!(desc.reduced_reason.is_some());
        assert!(desc.bus_protected);
        assert!(desc.clear_supported);
        let kv = desc.format_kv().unwrap();
        assert!(kv.contains("backend=apple-sep\n"));
        assert!(kv.contains("boot-state=none\n"));
        assert!(kv.contains("boot-chain-verified=yes\n"));
        assert!(kv.contains("bus-protected=yes\n"));

        // Unreadable advisory (None) MUST count as not verified (never silently verified)
        sep.set_boot_security(BootSecuritySnapshot {
            state: Some("verified".to_string()),
            advisory: None,
            pnon_crosscheck: Some("match".to_string()),
        });
        let desc_unreadable_advisory = describe(&sep).unwrap();
        assert_eq!(desc_unreadable_advisory.boot_state, "none");
        assert!(!desc_unreadable_advisory.boot_chain_verified);
        assert!(desc_unreadable_advisory
            .format_kv()
            .unwrap()
            .contains("boot-chain-verified=no\n"));

        // Tethered/unverified boot chain reports boot-state=none and boot-chain-verified=no
        sep.set_boot_security(BootSecuritySnapshot {
            state: Some("none".to_string()),
            advisory: Some(true),
            pnon_crosscheck: None,
        });
        let desc_unverified = describe(&sep).unwrap();
        assert_eq!(desc_unverified.boot_state, "none");
        assert!(!desc_unverified.boot_chain_verified);
        assert!(desc_unverified.reduced_reason.is_some());
        assert!(desc_unverified
            .format_kv()
            .unwrap()
            .contains("boot-state=none\n"));
        assert!(desc_unverified
            .format_kv()
            .unwrap()
            .contains("boot-chain-verified=no\n"));
    }

    #[test]
    fn k1_devicetree_apple_family_detection_never_returns_absent_on_apple() {
        let base = std::env::temp_dir().join(format!("rouge-sep-k1-dt-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        let state = base.join("state");
        fs::create_dir_all(&state).unwrap();
        #[cfg(unix)]
        let uid = current_euid();

        // 1. Apple compatible with missing SEP/diag -> Broken (2), never Absent (1)
        let apple_sys = base.join("apple-sys");
        fs::create_dir_all(apple_sys.join("firmware/devicetree/base")).unwrap();
        fs::write(
            apple_sys.join("firmware/devicetree/base/compatible"),
            b"apple,j313\0apple,t8103\0",
        )
        .unwrap();
        let t_apple =
            crate::transport::LinuxSepTransport::with_roots(apple_sys.join("dev"), &apple_sys);
        let h_apple = LinuxHostEnv::with_roots(&apple_sys, "/bin/false");
        #[cfg(unix)]
        let h_apple = h_apple.with_expected_state_uid(uid);
        assert_eq!(h_apple.detect_hardware_family(), Ok(HardwareFamily::Apple));
        let (outcome, _) = probe(&t_apple, &h_apple, &state, 0);
        assert_eq!(outcome, ProbeOutcome::Broken);
        assert_eq!(outcome.exit_code(), 2);

        // 2. Non-Apple compatible (even with a stray *.sep platform device) -> Absent (1)
        let qemu_sys = base.join("qemu-sys");
        fs::create_dir_all(qemu_sys.join("firmware/devicetree/base")).unwrap();
        fs::write(
            qemu_sys.join("firmware/devicetree/base/compatible"),
            b"qemu,virt\0",
        )
        .unwrap();
        fs::create_dir_all(qemu_sys.join("bus/platform/devices/242400000.sep")).unwrap();
        let t_qemu =
            crate::transport::LinuxSepTransport::with_roots(qemu_sys.join("dev"), &qemu_sys);
        let h_qemu = LinuxHostEnv::with_roots(&qemu_sys, "/bin/false");
        let (outcome, _) = probe(&t_qemu, &h_qemu, &state, 0);
        assert_eq!(outcome, ProbeOutcome::Absent);
        assert_eq!(outcome.exit_code(), 1);

        // 3a. Mounted sysfs (firmware/ exists) without devicetree -> Err / Broken (2) (L1)
        let nodt_sys = base.join("nodt-sys");
        fs::create_dir_all(nodt_sys.join("firmware")).unwrap();
        let t_nodt =
            crate::transport::LinuxSepTransport::with_roots(nodt_sys.join("dev"), &nodt_sys);
        let h_nodt = LinuxHostEnv::with_roots(&nodt_sys, "/bin/false");
        assert!(h_nodt.detect_hardware_family().is_err());
        let (outcome, _) = probe(&t_nodt, &h_nodt, &state, 0);
        assert_eq!(outcome, ProbeOutcome::Broken);
        assert_eq!(outcome.exit_code(), 2);

        // 3b. Empty sysfs root (no firmware/ dir -> sysfs not mounted / wrong root) -> Broken (2)
        let empty_sys = base.join("empty-sys");
        fs::create_dir_all(&empty_sys).unwrap();
        let t_empty =
            crate::transport::LinuxSepTransport::with_roots(empty_sys.join("dev"), &empty_sys);
        let h_empty = LinuxHostEnv::with_roots(&empty_sys, "/bin/false");
        assert!(h_empty.detect_hardware_family().is_err());
        let (outcome, _) = probe(&t_empty, &h_empty, &state, 0);
        assert_eq!(outcome, ProbeOutcome::Broken);
        assert_eq!(outcome.exit_code(), 2);

        // 3c. ACPI host (firmware/acpi/ exists) without devicetree -> NonApple / Absent (1)
        let acpi_sys = base.join("acpi-sys");
        fs::create_dir_all(acpi_sys.join("firmware/acpi")).unwrap();
        let t_acpi =
            crate::transport::LinuxSepTransport::with_roots(acpi_sys.join("dev"), &acpi_sys);
        let h_acpi = LinuxHostEnv::with_roots(&acpi_sys, "/bin/false");
        assert_eq!(h_acpi.detect_hardware_family(), Ok(HardwareFamily::NonApple));
        let (outcome, _) = probe(&t_acpi, &h_acpi, &state, 0);
        assert_eq!(outcome, ProbeOutcome::Absent);
        assert_eq!(outcome.exit_code(), 1);

        // 4a. Unreadable compatible (EISDIR via directory — works even as root) -> Broken (2)
        let dir_sys = base.join("eisdir-sys");
        fs::create_dir_all(dir_sys.join("firmware/devicetree/base/compatible")).unwrap();
        let t_dir =
            crate::transport::LinuxSepTransport::with_roots(dir_sys.join("dev"), &dir_sys);
        let h_dir = LinuxHostEnv::with_roots(&dir_sys, "/bin/false");
        let (outcome, _) = probe(&t_dir, &h_dir, &state, 0);
        assert_eq!(outcome, ProbeOutcome::Broken);
        assert_eq!(outcome.exit_code(), 2);

        // 4b. Unreadable parent directory (chmod 0000 -> PermissionDenied when non-root) -> Broken (2)
        #[cfg(unix)]
        if uid != 0 {
            use std::os::unix::fs::PermissionsExt;
            let perm_sys = base.join("eperm-sys");
            let dt_base = perm_sys.join("firmware/devicetree/base");
            fs::create_dir_all(&dt_base).unwrap();
            fs::write(dt_base.join("compatible"), b"qemu,virt\0").unwrap();
            fs::set_permissions(&dt_base, fs::Permissions::from_mode(0o000)).unwrap();
            let t_perm =
                crate::transport::LinuxSepTransport::with_roots(perm_sys.join("dev"), &perm_sys);
            let h_perm = LinuxHostEnv::with_roots(&perm_sys, "/bin/false");
            let (outcome, _) = probe(&t_perm, &h_perm, &state, 0);
            let _ = fs::set_permissions(&dt_base, fs::Permissions::from_mode(0o755));
            assert_eq!(outcome, ProbeOutcome::Broken);
            assert_eq!(outcome.exit_code(), 2);
        }

        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn k2_probe_rejects_excessive_wait_and_kills_slow_modprobe() {
        let state = Path::new("/var/lib/rouge/machine/keeper/apple");
        let sep = MockSepTransport::new();
        let host = MockHostEnv::present();

        // wait_secs > 3600 and u64::MAX must fail with Broken (2) without panic
        let (outcome, _) = probe(&sep, &host, state, 3601);
        assert_eq!(outcome, ProbeOutcome::Broken);
        assert_eq!(outcome.exit_code(), 2);
        let (outcome, _) = probe(&sep, &host, state, u64::MAX);
        assert_eq!(outcome, ProbeOutcome::Broken);
        assert_eq!(outcome.exit_code(), 2);

        // Slow child process test: modprobe hangs (`sleep 30`), probe with wait_secs=1
        // must kill & reap it and return Broken (2) promptly within deadline.
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let base =
                std::env::temp_dir().join(format!("rouge-sep-k2-timeout-{}", std::process::id()));
            let _ = fs::remove_dir_all(&base);
            let state_dir = base.join("state");
            let sys = base.join("sys");
            fs::create_dir_all(&state_dir).unwrap();
            fs::create_dir_all(sys.join("firmware/devicetree/base")).unwrap();
            fs::write(
                sys.join("firmware/devicetree/base/compatible"),
                b"apple,j313\0",
            )
            .unwrap();
            let slow_script = base.join("slow-modprobe.sh");
            fs::write(&slow_script, "#!/bin/sh\nexec sleep 30\n").unwrap();
            fs::set_permissions(&slow_script, fs::Permissions::from_mode(0o755)).unwrap();

            let t = crate::transport::LinuxSepTransport::with_roots(sys.join("dev"), &sys);
            let h = LinuxHostEnv::with_roots(&sys, &slow_script)
                .with_expected_state_uid(current_euid());
            let start = Instant::now();
            let (outcome, msg) = probe(&t, &h, &state_dir, 1);
            let elapsed = start.elapsed();
            let _ = fs::remove_dir_all(&base);

            assert_eq!(outcome, ProbeOutcome::Broken);
            assert_eq!(outcome.exit_code(), 2);
            assert!(msg.contains("timed out"), "unexpected msg: {msg}");
            assert!(
                elapsed < Duration::from_secs(4),
                "slow modprobe was not killed promptly: elapsed={elapsed:?}"
            );
        }

        // Verify polling sleep never exceeds POLL_INTERVAL or remaining deadline
        struct RecordingHost {
            sleeps: std::sync::Mutex<Vec<Duration>>,
        }
        impl HostEnv for RecordingHost {
            fn detect_hardware_family(&self) -> Result<HardwareFamily, String> {
                Ok(HardwareFamily::Apple)
            }
            fn validate_state_dir(&self, _state_dir: &Path) -> Result<(), String> {
                Ok(())
            }
            fn load_sep_module(&self, _state_dir: &Path, _deadline: Instant) -> Result<(), String> {
                Ok(())
            }
            fn sleep_poll(&self, d: Duration) {
                self.sleeps.lock().unwrap().push(d);
                thread::sleep(d);
            }
        }
        let pending_sep = MockSepTransport::new();
        pending_sep.set_keystore_state("pending");
        let rec = RecordingHost {
            sleeps: std::sync::Mutex::new(Vec::new()),
        };
        let start = Instant::now();
        let (outcome, _) = probe(&pending_sep, &rec, state, 1);
        let elapsed = start.elapsed();
        assert_eq!(outcome, ProbeOutcome::Broken);
        let sleeps = rec.sleeps.lock().unwrap();
        assert!(sleeps.len() >= 3, "expected at least 3 polls in 1s: {sleeps:?}");
        assert_eq!(sleeps[0], Duration::from_millis(10));
        assert_eq!(sleeps[1], Duration::from_millis(20));
        assert_eq!(sleeps[2], Duration::from_millis(50));
        for &d in sleeps.iter() {
            assert!(d <= Duration::from_millis(50));
        }
        assert!(
            elapsed < Duration::from_millis(1500),
            "bounded poll loop overshot 1s deadline: {elapsed:?}"
        );
    }

    #[test]
    fn k3_strict_keeper_state_env_and_no_trimming() {
        // Unset -> default
        assert_eq!(
            resolve_keeper_state_dir_from(None).unwrap(),
            PathBuf::from(DEFAULT_KEEPER_STATE_DIR)
        );
        // Valid normalized absolute path
        assert_eq!(
            resolve_keeper_state_dir_from(Some(OsString::from(
                "/var/lib/rouge/machine/keeper/apple"
            )))
            .unwrap(),
            PathBuf::from("/var/lib/rouge/machine/keeper/apple")
        );
        // Empty, space-padded, relative, trailing slash, double-slash, dot, dot-dot, control
        for bad in [
            "",
            " ",
            " /var/lib/rouge/machine/keeper/apple ",
            "/var/lib/rouge/machine/keeper/apple ",
            " /var/lib/rouge/machine/keeper/apple",
            "/var/lib/rouge/machine/keeper/apple/",
            "/",
            "/var/lib//rouge/machine/keeper/apple",
            "/var/lib/./rouge/machine/keeper/apple",
            "/var/lib/../rouge/machine/keeper/apple",
            "relative/path",
            "/var/lib/rouge\n/apple",
            "/var/lib/rouge\0/apple",
            "/var/lib/rouge\t/apple",
        ] {
            assert!(
                resolve_keeper_state_dir_from(Some(OsString::from(bad))).is_err(),
                "K3: expected error for ROUGE_KEEPER_STATE={bad:?}"
            );
            assert!(
                normalize_state_dir(bad).is_err(),
                "K3: expected error for normalize_state_dir({bad:?})"
            );
        }

        // Non-UTF-8 OsString rejected
        #[cfg(unix)]
        {
            use std::ffi::OsStr;
            use std::os::unix::ffi::OsStrExt;
            let non_utf8 = OsStr::from_bytes(b"/var/lib/\xff/apple").to_os_string();
            assert!(resolve_keeper_state_dir_from(Some(non_utf8)).is_err());
        }

        // Space-padded sysfs diag/state_dir must fail probe with Broken (2)
        let base = std::env::temp_dir().join(format!(
            "rouge-sep-k3-probe-sysfs-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&base);
        let diag = base.join("bus/platform/drivers/apple_sep/242400000.sep/diag");
        fs::create_dir_all(&diag).unwrap();
        fs::write(
            diag.join("state_dir"),
            "/var/lib/rouge/machine/keeper/apple \n",
        )
        .unwrap();
        fs::write(diag.join("keystore"), "open\n").unwrap();
        let t = crate::transport::LinuxSepTransport::with_roots(base.join("dev"), &base);
        let host = MockHostEnv::present();
        let (outcome, msg) = probe(
            &t,
            &host,
            Path::new("/var/lib/rouge/machine/keeper/apple"),
            0,
        );
        let _ = fs::remove_dir_all(&base);
        assert_eq!(outcome, ProbeOutcome::Broken);
        assert_eq!(outcome.exit_code(), 2);
        assert!(msg.contains("state_dir"), "unexpected msg: {msg}");
    }

    #[test]
    fn k4_state_dir_lstat_owner_check_never_creates_or_chmods() {
        let base = std::env::temp_dir().join(format!("rouge-sep-k4-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(&base).unwrap();
        #[cfg(unix)]
        let my_uid = current_euid();

        // 1. Missing directory -> refused, NEVER created
        let missing = base.join("must-not-be-created");
        let host = LinuxHostEnv::with_roots(&base, "/bin/true");
        #[cfg(unix)]
        let host = host.with_expected_state_uid(my_uid);
        let deadline = Instant::now() + Duration::from_secs(5);
        assert!(host.load_sep_module(&missing, deadline).is_err());
        assert!(!missing.exists(), "K4: keeper must NEVER create state_dir");

        // 2. Regular file -> refused
        let reg_file = base.join("regular-file");
        fs::write(&reg_file, b"not-a-dir").unwrap();
        #[cfg(unix)]
        assert!(validate_state_dir_owned_by(&reg_file, my_uid).is_err());

        // 3. Symlink to a real directory -> refused (lstat catches symlink)
        let real_dir = base.join("real-dir");
        fs::create_dir_all(&real_dir).unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::{symlink, PermissionsExt};
            let link = base.join("symlink-dir");
            symlink(&real_dir, &link).unwrap();
            assert!(validate_state_dir_owned_by(&link, my_uid).is_err());
            assert!(host.load_sep_module(&link, deadline).is_err());

            // 4. Wrong owner UID -> refused (expected_uid = 0 on non-root, or my_uid + 1 when root)
            let wrong_uid = if my_uid == 0 { 1 } else { 0 };
            assert!(validate_state_dir_owned_by(&real_dir, wrong_uid).is_err());

            // 5. Valid directory passes without modifying permissions (stays 0o755, not chmodded to 0o700)
            fs::set_permissions(&real_dir, fs::Permissions::from_mode(0o755)).unwrap();
            assert!(validate_state_dir_owned_by(&real_dir, my_uid).is_ok());
            assert!(host.load_sep_module(&real_dir, deadline).is_ok());
            let mode = fs::symlink_metadata(&real_dir).unwrap().permissions().mode() & 0o777;
            assert_eq!(mode, 0o755, "K4: keeper must NEVER chmod state_dir");
        }

        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn k5_clear_exact_exit_codes_0_1_2() {
        // Exit 0: GET_INFO has CLEAR bit and key_clear succeeds
        let ok_sep = MockSepTransport::new();
        assert_eq!(clear(&ok_sep).unwrap(), 1);

        // Exit 2: GET_INFO succeeds with SEP_KEY_FEATURE_CLEAR unset (key_clear never called)
        struct NoClearTransport;
        impl SepTransport for NoClearTransport {
            fn key_get_info(&self) -> SepResult<SepKeyInfo> {
                Ok(SepKeyInfo {
                    version: SEP_KEY_IFACE_VERSION,
                    flags_supported: 0,
                    handle_max: SEP_KEY_HANDLE_MAX as u32,
                    features: SEP_KEY_FEATURE_DERIVE, // CLEAR bit unset
                })
            }
            fn key_derive(
                &self,
                _: u32,
                _: &[u8],
                _: &[u8; SEP_KEY_PUB_LEN],
            ) -> SepResult<[u8; SEP_KEY_DERIVE_SHARED_LEN]> {
                Err(SepError::EopNotSupp)
            }
            fn key_clear(&self, _: u32) -> SepResult<u32> {
                panic!("K5: key_clear must not be called when SEP_KEY_FEATURE_CLEAR is unset");
            }
            fn read_diag(&self) -> SepDiagSnapshot {
                SepDiagSnapshot::default()
            }
            fn read_boot_security(&self) -> BootSecuritySnapshot {
                BootSecuritySnapshot::default()
            }
        }
        let err = clear(&NoClearTransport).unwrap_err();
        assert_eq!(err.exit_code(), 2);

        // Exit 1: GET_INFO fails (e.g. ENODEV / open error)
        let closed_sep = MockSepTransport::new();
        closed_sep.set_keystore_state("closed");
        let err = clear(&closed_sep).unwrap_err();
        assert_eq!(err.exit_code(), 1);

        // Exit 1: GET_INFO succeeds with CLEAR bit, but SEP_KEY_CLEAR ioctl fails
        struct FailingClearTransport;
        impl SepTransport for FailingClearTransport {
            fn key_get_info(&self) -> SepResult<SepKeyInfo> {
                Ok(SepKeyInfo {
                    version: SEP_KEY_IFACE_VERSION,
                    flags_supported: 0,
                    handle_max: SEP_KEY_HANDLE_MAX as u32,
                    features: SEP_KEY_FEATURE_DERIVE | SEP_KEY_FEATURE_CLEAR,
                })
            }
            fn key_derive(
                &self,
                _: u32,
                _: &[u8],
                _: &[u8; SEP_KEY_PUB_LEN],
            ) -> SepResult<[u8; SEP_KEY_DERIVE_SHARED_LEN]> {
                Err(SepError::EopNotSupp)
            }
            fn key_clear(&self, _: u32) -> SepResult<u32> {
                Err(SepError::Eio)
            }
            fn read_diag(&self) -> SepDiagSnapshot {
                SepDiagSnapshot::default()
            }
            fn read_boot_security(&self) -> BootSecuritySnapshot {
                BootSecuritySnapshot::default()
            }
        }
        let err = clear(&FailingClearTransport).unwrap_err();
        assert_eq!(err.exit_code(), 1);
    }

    #[test]
    fn k6_describe_fails_on_get_info_error_and_refuses_multiline_values() {
        // 1. GET_INFO failure MUST cause describe() to fail (never guess cleared-by)
        let closed_sep = MockSepTransport::new();
        closed_sep.set_keystore_state("closed");
        assert!(describe(&closed_sep).is_err());

        // 2. Values containing '\n' or '\r' MUST be refused by format_kv()
        let base_desc = BackendDescription {
            backend: "apple-sep".into(),
            profile: "M1".into(),
            protocol: "sepos13".into(),
            bus_protected: true,
            boot_state: "none".into(),
            boot_chain_verified: false,
            reduced_reason: None,
            state_dir: "/var/lib/rouge/machine/keeper/apple".into(),
            xart_guard: "1".into(),
            clear_supported: true,
        };
        assert!(base_desc.format_kv().is_ok());

        let mut with_lf = base_desc.clone();
        with_lf.profile = "M1\ninjected=yes".into();
        assert!(with_lf.format_kv().is_err());

        let mut with_cr = base_desc.clone();
        with_cr.state_dir = "/var/lib/rouge\r/apple".into();
        assert!(with_cr.format_kv().is_err());
    }

    #[test]
    fn l1_devicetree_compatible_positive_evidence_and_edge_cases() {
        let base = std::env::temp_dir().join(format!("rouge-sep-l1-dt-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        let state = base.join("state");
        fs::create_dir_all(&state).unwrap();
        #[cfg(unix)]
        let uid = current_euid();

        let make_env = |name: &str, content: Option<&[u8]>, create_base: bool, create_fw: bool| {
            let sys = base.join(name);
            if create_base {
                fs::create_dir_all(sys.join("firmware/devicetree/base")).unwrap();
            } else if create_fw {
                fs::create_dir_all(sys.join("firmware")).unwrap();
            } else {
                fs::create_dir_all(&sys).unwrap();
            }
            if let Some(bytes) = content {
                fs::write(sys.join("firmware/devicetree/base/compatible"), bytes).unwrap();
            }
            let t = crate::transport::LinuxSepTransport::with_roots(sys.join("dev"), &sys);
            let h = LinuxHostEnv::with_roots(&sys, "/bin/false");
            #[cfg(unix)]
            let h = h.with_expected_state_uid(uid);
            (t, h)
        };

        // Apple entry second in compatible list -> Apple / Broken (2), never Absent (1)
        let (t, h) = make_env("apple-second", Some(b"other,board\0apple,j313\0"), true, true);
        assert_eq!(h.detect_hardware_family(), Ok(HardwareFamily::Apple));
        let (outcome, _) = probe(&t, &h, &state, 0);
        assert_eq!(outcome, ProbeOutcome::Broken);

        // No trailing NUL: Apple
        let (t, h) = make_env("apple-no-nul", Some(b"apple,j313"), true, true);
        assert_eq!(h.detect_hardware_family(), Ok(HardwareFamily::Apple));
        let (outcome, _) = probe(&t, &h, &state, 0);
        assert_eq!(outcome, ProbeOutcome::Broken);

        // No trailing NUL: NonApple
        let (t, h) = make_env("virt-no-nul", Some(b"linux,dummy-virt"), true, true);
        assert_eq!(h.detect_hardware_family(), Ok(HardwareFamily::NonApple));
        let (outcome, _) = probe(&t, &h, &state, 0);
        assert_eq!(outcome, ProbeOutcome::Absent);

        // "other,apple,x" alone (with and without NUL) -> NonApple / Absent (1)
        for (name, bytes) in [
            ("other-apple-nul", b"other,apple,x\0".as_slice()),
            ("other-apple-no-nul", b"other,apple,x".as_slice()),
        ] {
            let (t, h) = make_env(name, Some(bytes), true, true);
            assert_eq!(
                h.detect_hardware_family(),
                Ok(HardwareFamily::NonApple),
                "case {name}"
            );
            let (outcome, _) = probe(&t, &h, &state, 0);
            assert_eq!(outcome, ProbeOutcome::Absent, "case {name}");
        }

        // Exact 64 KiB cap with valid non-Apple entry -> NonApple
        let mut exact_64k = vec![0u8; 65_536];
        exact_64k[..16].copy_from_slice(b"linux,dummy-virt");
        let (t, h) = make_env("exact-64k", Some(&exact_64k), true, true);
        assert_eq!(h.detect_hardware_family(), Ok(HardwareFamily::NonApple));
        let (outcome, _) = probe(&t, &h, &state, 0);
        assert_eq!(outcome, ProbeOutcome::Absent);

        // Fail-closed (Err / Broken (2)) cases:
        // empty file, lone NUL, only NULs, base/ without compatible,
        // firmware/ without devicetree, empty root (no firmware/), and >64 KiB (65_537 bytes)
        let mut over_64k = vec![b'a'; 65_537];
        over_64k[..17].copy_from_slice(b"linux,dummy-virt\0");

        let broken_cases: [(&str, Option<&[u8]>, bool, bool); 7] = [
            ("empty-file", Some(b""), true, true),
            ("lone-nul", Some(b"\0"), true, true),
            ("only-nuls", Some(b"\0\0\0"), true, true),
            ("base-no-compatible", None, true, true),
            ("fw-no-devicetree", None, false, true),
            ("empty-root", None, false, false),
            ("over-64k", Some(&over_64k), true, true),
        ];
        for (name, content, create_base, create_fw) in broken_cases {
            let (t, h) = make_env(name, content, create_base, create_fw);
            assert!(
                h.detect_hardware_family().is_err(),
                "L1: expected Err for {name}, got {:?}",
                h.detect_hardware_family()
            );
            let (outcome, _) = probe(&t, &h, &state, 0);
            assert_eq!(
                outcome,
                ProbeOutcome::Broken,
                "L1: expected ProbeOutcome::Broken (2) for {name}"
            );
            assert_eq!(outcome.exit_code(), 2);
        }

        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn l2_probe_decides_hardware_family_before_wait_and_state_dir() {
        let sep = MockSepTransport::new();
        let non_apple = MockHostEnv::absent();

        // NonApple with wait_secs = 3601 and u64::MAX -> Absent (1)
        let (outcome, _) = probe(&sep, &non_apple, Path::new("/var/lib/rouge/machine/keeper/apple"), 3601);
        assert_eq!(outcome, ProbeOutcome::Absent);
        assert_eq!(outcome.exit_code(), 1);

        let (outcome, _) = probe(&sep, &non_apple, Path::new("/var/lib/rouge/machine/keeper/apple"), u64::MAX);
        assert_eq!(outcome, ProbeOutcome::Absent);
        assert_eq!(outcome.exit_code(), 1);

        // NonApple with invalid/bad state_dir AND excessive wait -> Absent (1)
        for bad_state in ["", "relative/path", " /padded ", "/trailing/"] {
            let (outcome, _) = probe(&sep, &non_apple, Path::new(bad_state), 3601);
            assert_eq!(
                outcome,
                ProbeOutcome::Absent,
                "L2: NonApple must return Absent (1) even with bad state_dir={bad_state:?} and wait=3601"
            );
        }

        // Apple with wait_secs = 3601 or bad state_dir -> still Broken (2)
        let apple = MockHostEnv::present();
        let (outcome, _) = probe(&sep, &apple, Path::new("/var/lib/rouge/machine/keeper/apple"), 3601);
        assert_eq!(outcome, ProbeOutcome::Broken);
        let (outcome, _) = probe(&sep, &apple, Path::new(""), 1);
        assert_eq!(outcome, ProbeOutcome::Broken);
    }

    #[test]
    fn l3_probe_retries_missing_diag_state_dir_and_fails_immediately_on_mismatch() {
        struct SequencedDiagTransport {
            diag_calls: AtomicUsize,
            poll1_state_dir: Option<String>,
            poll2_state_dir: Option<String>,
        }

        impl SepTransport for SequencedDiagTransport {
            fn key_get_info(&self) -> SepResult<SepKeyInfo> {
                Ok(SepKeyInfo {
                    version: SEP_KEY_IFACE_VERSION,
                    flags_supported: 0,
                    handle_max: SEP_KEY_HANDLE_MAX as u32,
                    features: SEP_KEY_FEATURE_DERIVE | SEP_KEY_FEATURE_CLEAR,
                })
            }

            fn key_derive(
                &self,
                _: u32,
                _: &[u8],
                _: &[u8; SEP_KEY_PUB_LEN],
            ) -> SepResult<[u8; SEP_KEY_DERIVE_SHARED_LEN]> {
                Err(SepError::EopNotSupp)
            }

            fn key_clear(&self, _: u32) -> SepResult<u32> {
                Err(SepError::EopNotSupp)
            }

            fn read_diag(&self) -> SepDiagSnapshot {
                let n = self.diag_calls.fetch_add(1, Ordering::SeqCst);
                let state_dir = if n == 0 {
                    self.poll1_state_dir.clone()
                } else {
                    self.poll2_state_dir.clone()
                };
                SepDiagSnapshot {
                    sysfs_path: Some("/sys/bus/platform/drivers/apple_sep/242400000.sep/diag".into()),
                    profile: Some("M1".into()),
                    protocol: Some("sepos13".into()),
                    state_dir,
                    xart_guard: Some("1".into()),
                    keystore: Some("open".into()),
                }
            }

            fn read_boot_security(&self) -> BootSecuritySnapshot {
                BootSecuritySnapshot::default()
            }
        }

        let expected = "/var/lib/rouge/machine/keeper/apple";
        let state = Path::new(expected);
        let host = MockHostEnv::present();

        // 1. diag.state_dir = None on poll 1, then Some(expected) on poll 2 -> Ready (0)
        let t_transient = SequencedDiagTransport {
            diag_calls: AtomicUsize::new(0),
            poll1_state_dir: None,
            poll2_state_dir: Some(expected.into()),
        };
        let (outcome, msg) = probe(&t_transient, &host, state, 1);
        assert_eq!(outcome, ProbeOutcome::Ready, "L3: transient missing state_dir should retry to Ready, got: {msg}");
        assert_eq!(outcome.exit_code(), 0);
        assert!(t_transient.diag_calls.load(Ordering::SeqCst) >= 2);
        assert_eq!(host.load_calls.load(Ordering::SeqCst), 0);

        // 2. diag.state_dir = None past deadline -> Broken (2)
        let t_always_none = SequencedDiagTransport {
            diag_calls: AtomicUsize::new(0),
            poll1_state_dir: None,
            poll2_state_dir: None,
        };
        let (outcome, msg) = probe(&t_always_none, &host, state, 0);
        assert_eq!(outcome, ProbeOutcome::Broken);
        assert_eq!(outcome.exit_code(), 2);
        assert!(msg.contains("state_dir"), "unexpected msg: {msg}");

        // 3. diag.state_dir = Some(wrong) on poll 1 -> immediate Broken (2) with read_diag called ONLY ONCE
        let t_mismatch = SequencedDiagTransport {
            diag_calls: AtomicUsize::new(0),
            poll1_state_dir: Some("/var/lib".into()),
            poll2_state_dir: Some(expected.into()),
        };
        let (outcome, msg) = probe(&t_mismatch, &host, state, 1);
        assert_eq!(outcome, ProbeOutcome::Broken);
        assert_eq!(outcome.exit_code(), 2);
        assert!(msg.contains("state_dir"), "unexpected msg: {msg}");
        assert_eq!(
            t_mismatch.diag_calls.load(Ordering::SeqCst),
            1,
            "L3: mismatched state_dir must fail immediately with 0 retries"
        );

        // 4. diag.state_dir = Some(invalid/padded) on poll 1 -> immediate Broken (2) with read_diag called ONLY ONCE
        let t_invalid = SequencedDiagTransport {
            diag_calls: AtomicUsize::new(0),
            poll1_state_dir: Some("/var/lib/rouge/machine/keeper/apple ".into()),
            poll2_state_dir: Some(expected.into()),
        };
        let (outcome, _) = probe(&t_invalid, &host, state, 1);
        assert_eq!(outcome, ProbeOutcome::Broken);
        assert_eq!(
            t_invalid.diag_calls.load(Ordering::SeqCst),
            1,
            "L3: invalid state_dir must fail immediately with 0 retries"
        );
    }
}
