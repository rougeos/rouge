// SPDX-License-Identifier: MIT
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
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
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

/// Exit codes matching the `rougeos/rouge` `/usr/libexec/rouge/machine-secret` probe contract.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProbeOutcome {
    /// Exit 0: Apple SEP hardware present, driver loaded, keystore open, `SEP_KEY_DERIVE` ready.
    Ready = 0,
    /// Exit 1: No Apple SEP hardware on this machine (e.g. VM or non-Apple system).
    Absent = 1,
    /// Exit 2: Apple SEP hardware is present, but driver failed, timed out, or state_dir mismatched.
    Broken = 2,
}

impl ProbeOutcome {
    pub const fn exit_code(self) -> u8 {
        self as u8
    }
}

/// Host environment hooks for hardware detection and `modprobe` (mockable in host unit tests).
pub trait HostEnv: Send + Sync {
    /// Returns true if Apple SEP hardware is present in the platform bus or Device Tree.
    fn sep_hardware_present(&self) -> bool;
    /// Loads `apple-sep` with `state_dir=<state_dir>`.
    fn load_sep_module(&self, state_dir: &Path) -> Result<(), String>;
    /// Sleep interval while polling for SEP bring-up.
    fn sleep_poll(&self, d: Duration) {
        thread::sleep(d);
    }
}

/// Real Linux host implementation inspecting `/sys/firmware/devicetree` and `/sys/bus/platform`
/// and invoking `modprobe apple-sep state_dir=...`.
pub struct LinuxHostEnv {
    sys_root: PathBuf,
    modprobe_bin: PathBuf,
}

impl LinuxHostEnv {
    pub fn new() -> Self {
        Self {
            sys_root: PathBuf::from("/sys"),
            modprobe_bin: PathBuf::from("modprobe"),
        }
    }

    pub fn with_roots(sys_root: impl Into<PathBuf>, modprobe_bin: impl Into<PathBuf>) -> Self {
        Self {
            sys_root: sys_root.into(),
            modprobe_bin: modprobe_bin.into(),
        }
    }

    fn dt_node_has_apple_sep(dir: &Path) -> bool {
        if let Ok(compat) = fs::read(dir.join("compatible")) {
            if compat.split(|&b| b == 0).any(|entry| entry == b"apple,sep") {
                return true;
            }
        }
        false
    }
}

impl Default for LinuxHostEnv {
    fn default() -> Self {
        Self::new()
    }
}

impl HostEnv for LinuxHostEnv {
    fn sep_hardware_present(&self) -> bool {
        // 1. Platform bus device matching *.sep (whether bound or unbound to apple-sep)
        let plat_dir = self.sys_root.join("bus/platform/devices");
        if let Ok(entries) = fs::read_dir(&plat_dir) {
            for ent in entries.flatten() {
                let name = ent.file_name();
                let s = name.to_string_lossy();
                if s.ends_with(".sep") || s == "sep" {
                    return true;
                }
                if Self::dt_node_has_apple_sep(&ent.path().join("of_node")) {
                    return true;
                }
            }
        }
        // 2. Device Tree nodes under /sys/firmware/devicetree/base/soc or arm-io
        for sub in [
            "firmware/devicetree/base/soc",
            "firmware/devicetree/base/arm-io",
        ] {
            let base = self.sys_root.join(sub);
            if let Ok(entries) = fs::read_dir(&base) {
                for ent in entries.flatten() {
                    let path = ent.path();
                    if path.is_dir() && Self::dt_node_has_apple_sep(&path) {
                        return true;
                    }
                }
            }
        }
        false
    }

    fn load_sep_module(&self, state_dir: &Path) -> Result<(), String> {
        let dir_str = state_dir
            .to_str()
            .ok_or_else(|| "ROUGE_KEEPER_STATE path is not valid UTF-8".to_string())?;
        let normalized = normalize_state_dir(dir_str)?;
        fs::create_dir_all(&normalized)
            .map_err(|e| format!("failed to create state dir {normalized}: {e}"))?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = fs::set_permissions(&normalized, fs::Permissions::from_mode(0o700));
        }
        let arg = format!("state_dir={normalized}");
        let output = Command::new(&self.modprobe_bin)
            .args(["apple-sep", &arg])
            .output()
            .map_err(|e| format!("failed to execute modprobe: {e}"))?;
        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(format!(
                "modprobe apple-sep {} failed ({}): {}",
                arg,
                output.status,
                stderr.trim()
            ));
        }
        Ok(())
    }
}

/// Resolves `ROUGE_KEEPER_STATE` from the environment or returns [`DEFAULT_KEEPER_STATE_DIR`].
pub fn resolve_keeper_state_dir() -> PathBuf {
    match env::var(ENV_KEEPER_STATE) {
        Ok(val) if !val.trim().is_empty() => PathBuf::from(val.trim()),
        _ => PathBuf::from(DEFAULT_KEEPER_STATE_DIR),
    }
}

/// Validates and normalizes a `state_dir` path to match the kernel driver's
/// `sep_store_validate_state_dir` contract (absolute, no `..`, no whitespace/control chars,
/// trailing slashes stripped, never bare `/`).
pub fn normalize_state_dir(raw: &str) -> Result<String, String> {
    if raw.is_empty() {
        return Err("state_dir must not be empty".to_string());
    }
    if !raw.starts_with('/') {
        return Err(format!("state_dir must be an absolute path: {raw:?}"));
    }
    if raw.bytes().any(|b| b < 0x21 || b == 0x7f) {
        return Err(format!(
            "state_dir contains forbidden whitespace or control characters: {raw:?}"
        ));
    }
    let trimmed = raw.trim_end_matches('/');
    if trimmed.is_empty() {
        return Err("state_dir must not be root '/'".to_string());
    }
    for comp in trimmed.split('/') {
        if comp == ".." {
            return Err(format!("state_dir must not contain '..': {raw:?}"));
        }
    }
    Ok(trimmed.to_string())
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

/// Checks whether a live `apple_sep` instance is ready and configured with `expected_state_dir`.
///
/// Fails closed as broken (`Err((true, ...))` -> exit `2`) if `diag/state_dir` is missing,
/// unreadable, malformed, or does not match `expected_state_dir`.
fn check_ready(
    transport: &dyn SepTransport,
    expected_state_dir: &str,
) -> Result<(), (bool, String)> {
    let diag = transport.read_diag();
    if diag.sysfs_path.is_none() {
        return Err((false, "apple_sep sysfs diag group not present yet".into()));
    }
    let Some(actual) = diag.state_dir.as_deref() else {
        return Err((
            true,
            format!(
                "apple_sep diag/state_dir missing or unreadable (expected {expected_state_dir:?}; refusing unverified state_dir)"
            ),
        ));
    };
    let norm_actual = normalize_state_dir(actual).map_err(|e| {
        (
            true,
            format!(
                "apple_sep diag/state_dir={actual:?} invalid ({e}); expected {expected_state_dir:?}"
            ),
        )
    })?;
    if norm_actual != expected_state_dir {
        return Err((
            true,
            format!(
                "apple_sep loaded with state_dir={actual:?}, expected {expected_state_dir:?} (refusing ephemeral or mismatched state)"
            ),
        ));
    }
    match diag.keystore.as_deref() {
        Some("open") => {}
        Some("closed") => {
            return Err((true, "apple_sep keystore bring-up ended closed".into()));
        }
        other => {
            return Err((
                false,
                format!("apple_sep keystore still pending ({other:?})"),
            ));
        }
    }
    let info = transport
        .key_get_info()
        .map_err(|e| (false, format!("/dev/sep-key unavailable: {e}")))?;
    if (info.features & SEP_KEY_FEATURE_DERIVE) == 0 {
        return Err((
            true,
            format!(
                "/dev/sep-key lacks SEP_KEY_FEATURE_DERIVE (features=0x{:x}); upgrade kernel",
                info.features
            ),
        ));
    }
    Ok(())
}

/// Implements `machine-secret probe [--wait SECONDS]`.
///
/// Returns `(ProbeOutcome, diagnostic_message)`:
/// - `ProbeOutcome::Ready` (exit `0`): SEP hardware ready for `derive`.
/// - `ProbeOutcome::Absent` (exit `1`): No Apple SEP hardware detected.
/// - `ProbeOutcome::Broken` (exit `2`): SEP present, but load failed, timed out, or misconfigured.
pub fn probe(
    transport: &dyn SepTransport,
    host: &dyn HostEnv,
    state_dir: &Path,
    wait_secs: u64,
) -> (ProbeOutcome, String) {
    let expected_dir = match state_dir.to_str().ok_or("non-UTF-8 state_dir").and_then(|s| normalize_state_dir(s).map_err(|_| "invalid state_dir")) {
        Ok(d) => d,
        Err(_) => {
            return (
                ProbeOutcome::Broken,
                format!("invalid ROUGE_KEEPER_STATE path: {}", state_dir.display()),
            );
        }
    };

    // Fast path: driver already loaded and ready.
    match check_ready(transport, &expected_dir) {
        Ok(()) => return (ProbeOutcome::Ready, "apple-sep ready".into()),
        Err((true, fatal)) => return (ProbeOutcome::Broken, fatal),
        Err((false, _)) => {}
    }

    // Check whether Apple SEP hardware exists at all on this machine.
    let diag = transport.read_diag();
    if diag.sysfs_path.is_none() && !host.sep_hardware_present() {
        return (
            ProbeOutcome::Absent,
            "no Apple SEP hardware detected".into(),
        );
    }

    // Load apple-sep with explicit state_dir if not yet bound.
    if diag.sysfs_path.is_none() {
        if let Err(e) = host.load_sep_module(Path::new(&expected_dir)) {
            return (ProbeOutcome::Broken, e);
        }
    }

    let deadline = Instant::now() + Duration::from_secs(wait_secs);
    loop {
        match check_ready(transport, &expected_dir) {
            Ok(()) => return (ProbeOutcome::Ready, "apple-sep ready".into()),
            Err((true, fatal)) => return (ProbeOutcome::Broken, fatal),
            Err((false, reason)) => {
                if Instant::now() >= deadline {
                    return (
                        ProbeOutcome::Broken,
                        format!("apple-sep not ready after {wait_secs}s: {reason}"),
                    );
                }
                host.sleep_poll(Duration::from_millis(100));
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
    /// Renders canonical `key=value` lines for `/usr/libexec/rouge/variants/apple/machine-secret describe`.
    pub fn format_kv(&self) -> String {
        let mut out = String::new();
        // Required contract keys (os/docs/sealing.md, os/docs/hardware-variant.md):
        out.push_str("machine-bound=yes\n");
        out.push_str(&format!("boot-state={}\n", self.boot_state));
        out.push_str("survives-os-update=yes\n");
        out.push_str(if self.clear_supported {
            "cleared-by=machine-secret-clear\n"
        } else {
            "cleared-by=erase-all-content-or-recovery\n"
        });
        out.push_str("answers-in-initramfs=no\n");
        // Additional diagnostic metadata:
        out.push_str(&format!("backend={}\n", self.backend));
        out.push_str(&format!("profile={}\n", self.profile));
        out.push_str(&format!("protocol={}\n", self.protocol));
        out.push_str(&format!(
            "bus-protected={}\n",
            if self.bus_protected { "yes" } else { "no" }
        ));
        out.push_str(&format!(
            "boot-chain-verified={}\n",
            if self.boot_chain_verified { "yes" } else { "no" }
        ));
        if let Some(reason) = &self.reduced_reason {
            out.push_str(&format!("reduced-reason={reason}\n"));
        }
        out.push_str(&format!("state-dir={}\n", self.state_dir));
        out.push_str(&format!("xart-guard={}\n", self.xart_guard));
        out.push_str(&format!(
            "clear-supported={}\n",
            if self.clear_supported { "yes" } else { "no" }
        ));
        out.push_str(&format!(
            "summary=Apple Silicon Secure Enclave ({}, {}/{}, in-enclave ECDH)\n",
            self.backend, self.profile, self.protocol
        ));
        out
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
pub fn describe(transport: &dyn SepTransport) -> BackendDescription {
    let diag = transport.read_diag();
    let bs = transport.read_boot_security();
    let key_info = transport.key_get_info().ok();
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
    let clear_supported = key_info
        .map(|i| (i.features & SEP_KEY_FEATURE_CLEAR) != 0)
        .unwrap_or(false);

    BackendDescription {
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
    }
}

/// Implements `machine-secret clear`.
///
/// Invokes `SEP_KEY_CLEAR` (`SEP_KEY_CLEAR_ALL`) on `/dev/sep-key`, rotating the
/// enclave identity secret, minting a new machine key, and advancing the persisted
/// monotonic clear generation. The keeper stores no files of its own.
pub fn clear(transport: &dyn SepTransport) -> SepResult<u32> {
    transport.key_clear(SEP_KEY_CLEAR_ALL)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::crypto::{hex_encode, p256_validate_pubkey};
    use crate::transport::{BootSecuritySnapshot, MockSepTransport, SepDiagSnapshot};
    use std::sync::atomic::{AtomicUsize, Ordering};

    struct MockHostEnv {
        hw_present: bool,
        load_calls: AtomicUsize,
        fail_load: bool,
    }

    impl MockHostEnv {
        fn present() -> Self {
            Self {
                hw_present: true,
                load_calls: AtomicUsize::new(0),
                fail_load: false,
            }
        }

        fn absent() -> Self {
            Self {
                hw_present: false,
                load_calls: AtomicUsize::new(0),
                fail_load: false,
            }
        }
    }

    impl HostEnv for MockHostEnv {
        fn sep_hardware_present(&self) -> bool {
            self.hw_present
        }

        fn load_sep_module(&self, _state_dir: &Path) -> Result<(), String> {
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

        // Missing/unreadable state_dir MUST fail closed as broken (exit 2)
        sep.clear_state_dir();
        let (outcome, msg) = probe(&sep, &host, state, 1);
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

        // Describe fallback when diag/state_dir is unavailable MUST be "unknown" (not "/var/lib")
        let desc_absent = describe(&absent_t);
        assert_eq!(desc_absent.state_dir, "unknown");
        assert_eq!(desc_absent.boot_state, "none");
        assert!(!desc_absent.boot_chain_verified);
        let _ = fs::remove_dir_all(&empty);

        // Describe honesty: even with verified boot chain + matching pnon, boot-state MUST be "none"
        // because SEP_KEY_DERIVE itself does not gate or alter answers based on boot chain state.
        sep.set_keystore_state("open");
        let desc = describe(&sep);
        assert_eq!(desc.backend, "apple-sep");
        assert_eq!(desc.boot_state, "none");
        assert!(desc.boot_chain_verified);
        assert!(desc.reduced_reason.is_some());
        assert!(desc.bus_protected);
        assert!(desc.clear_supported);
        let kv = desc.format_kv();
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
        let desc_unreadable_advisory = describe(&sep);
        assert_eq!(desc_unreadable_advisory.boot_state, "none");
        assert!(!desc_unreadable_advisory.boot_chain_verified);
        assert!(desc_unreadable_advisory
            .format_kv()
            .contains("boot-chain-verified=no\n"));

        // Tethered/unverified boot chain reports boot-state=none and boot-chain-verified=no
        sep.set_boot_security(BootSecuritySnapshot {
            state: Some("none".to_string()),
            advisory: Some(true),
            pnon_crosscheck: None,
        });
        let desc_unverified = describe(&sep);
        assert_eq!(desc_unverified.boot_state, "none");
        assert!(!desc_unverified.boot_chain_verified);
        assert!(desc_unverified.reduced_reason.is_some());
        assert!(desc_unverified.format_kv().contains("boot-state=none\n"));
        assert!(desc_unverified
            .format_kv()
            .contains("boot-chain-verified=no\n"));
    }
}
