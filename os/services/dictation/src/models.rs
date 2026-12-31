// SPDX-License-Identifier: GPL-3.0-only
//! Safe model bundle opening (`openat2` with `RESOLVE_NO_SYMLINKS | RESOLVE_BENEATH`),
//! Ed25519 manifest signature verification against pinned keys, and zero-TOCTOU
//! SHA-256 verification over already-opened file descriptors.

use crate::crypto::{ct_eq, ed25519_verify, hex_decode, sha256};
use crate::ipc::is_valid_model_id;
use crate::json;
use std::ffi::CString;
use std::fs::File;
use std::io::{self, Read};
use std::os::fd::{AsFd, AsRawFd, BorrowedFd, FromRawFd, OwnedFd};
use std::path::Path;

pub const DEFAULT_MODELS_ROOT: &str = "/var/lib/rouge/models/dictation";
pub const DEFAULT_KEYS_DIR: &str = "/usr/share/rouge/dictation/keys";

const MAX_MANIFEST_BYTES: usize = 64 * 1024;
const MAX_SIG_BYTES: usize = 256;
const MAX_KEY_FILE_BYTES: usize = 256;
const MAX_MODEL_FILE_BYTES: usize = 512 * 1024 * 1024;
const MAX_MANIFEST_FILES: usize = 16;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModelError {
    NotFound,
    Invalid(&'static str),
}

#[derive(Debug, Clone)]
pub struct ManifestFileEntry {
    pub path: String,
    pub sha256: [u8; 32],
    pub size: u64,
}

#[derive(Debug, Clone)]
pub struct ModelManifest {
    pub format_version: u32,
    pub model_id: String,
    pub accelerator: String,
    pub mel_frames: usize,
    pub encoder_anec: String,
    pub decoder_cad2: String,
    pub tokenizer_json: String,
    pub files: Vec<ManifestFileEntry>,
}

#[derive(Debug, Clone)]
pub struct VerifiedModel {
    pub manifest: ModelManifest,
    pub encoder_anec: Vec<u8>,
    pub decoder_cad2: Vec<u8>,
    pub tokenizer_json: Vec<u8>,
}

fn is_safe_filename(name: &str) -> bool {
    if name.is_empty() || name.len() > 128 || name == "." || name == ".." || name.starts_with('.') {
        return false;
    }
    name.bytes()
        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
}

#[cfg(target_os = "linux")]
fn openat_beneath(dir: BorrowedFd<'_>, name: &str, is_dir: bool) -> io::Result<OwnedFd> {
    if !is_safe_filename(name) {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "unsafe filename"));
    }
    let cname = CString::new(name).map_err(|_| io::Error::from(io::ErrorKind::InvalidInput))?;
    // SAFETY: zero-initialized open_how populated with strict flags.
    let mut how: libc::open_how = unsafe { std::mem::zeroed() };
    let mut flags = libc::O_RDONLY | libc::O_NOFOLLOW | libc::O_CLOEXEC;
    if is_dir {
        flags |= libc::O_DIRECTORY;
    }
    how.flags = flags as u64;
    how.resolve = libc::RESOLVE_NO_SYMLINKS | libc::RESOLVE_BENEATH | libc::RESOLVE_NO_MAGICLINKS;
    // SAFETY: Linux openat2 syscall with valid CString and open_how size.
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
    if !is_safe_filename(name) {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "unsafe filename"));
    }
    let cname = CString::new(name).map_err(|_| io::Error::from(io::ErrorKind::InvalidInput))?;
    let mut flags = libc::O_RDONLY | libc::O_NOFOLLOW | libc::O_CLOEXEC;
    if is_dir {
        flags |= libc::O_DIRECTORY;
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
    let raw = path.to_str().ok_or_else(|| io::Error::from(io::ErrorKind::InvalidInput))?;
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

fn fstat_regular_size(fd: BorrowedFd<'_>) -> Result<u64, ModelError> {
    // SAFETY: zero-initialized stat populated by POSIX fstat.
    let mut st: libc::stat = unsafe { std::mem::zeroed() };
    if unsafe { libc::fstat(fd.as_raw_fd(), &mut st) } != 0 {
        return Err(ModelError::Invalid("stat_failed"));
    }
    if (st.st_mode & libc::S_IFMT) != libc::S_IFREG {
        return Err(ModelError::Invalid("not_regular_file"));
    }
    u64::try_from(st.st_size).map_err(|_| ModelError::Invalid("bad_file_size"))
}

fn read_regular_fd_bounded(fd: OwnedFd, max_bytes: usize) -> Result<Vec<u8>, ModelError> {
    let sz = fstat_regular_size(fd.as_fd())?;
    if sz > max_bytes as u64 {
        return Err(ModelError::Invalid("file_too_large"));
    }
    let file = File::from(fd);
    let mut buf = Vec::with_capacity(sz as usize);
    file.take((max_bytes as u64) + 1)
        .read_to_end(&mut buf)
        .map_err(|_| ModelError::Invalid("read_failed"))?;
    if buf.len() > max_bytes {
        return Err(ModelError::Invalid("file_too_large"));
    }
    Ok(buf)
}

/// Safely open `<models_root>/<model_id>` using `openat2(RESOLVE_NO_SYMLINKS|RESOLVE_BENEATH)`.
pub fn open_model_dir(models_root: &Path, model_id: &str) -> Result<OwnedFd, ModelError> {
    if !is_valid_model_id(model_id) {
        return Err(ModelError::Invalid("model_id"));
    }
    let root_fd = open_dir_root(models_root).map_err(|e| match e.kind() {
        io::ErrorKind::NotFound => ModelError::NotFound,
        _ => ModelError::Invalid("models_root"),
    })?;
    openat_beneath(root_fd.as_fd(), model_id, true).map_err(|e| {
        if e.kind() == io::ErrorKind::NotFound {
            ModelError::NotFound
        } else {
            ModelError::Invalid("unsafe_path")
        }
    })
}

fn parse_ed25519_key(raw: &[u8]) -> Option<[u8; 32]> {
    if raw.len() == 32 {
        let mut out = [0u8; 32];
        out.copy_from_slice(raw);
        return Some(out);
    }
    let text = std::str::from_utf8(raw).ok()?.trim();
    if text.len() == 64 {
        let decoded = hex_decode(text).ok()?;
        if decoded.len() == 32 {
            let mut out = [0u8; 32];
            out.copy_from_slice(&decoded);
            return Some(out);
        }
    }
    None
}

fn parse_ed25519_sig(raw: &[u8]) -> Option<[u8; 64]> {
    if raw.len() == 64 {
        let mut out = [0u8; 64];
        out.copy_from_slice(raw);
        return Some(out);
    }
    let text = std::str::from_utf8(raw).ok()?.trim();
    if text.len() == 128 {
        let decoded = hex_decode(text).ok()?;
        if decoded.len() == 64 {
            let mut out = [0u8; 64];
            out.copy_from_slice(&decoded);
            return Some(out);
        }
    }
    None
}

/// Load pinned Ed25519 public keys (`*.pub`) from `keys_dir` without following symlinks.
pub fn load_pinned_keys(keys_dir: &Path) -> Vec<[u8; 32]> {
    let Ok(dir_fd) = open_dir_root(keys_dir) else {
        return Vec::new();
    };
    let Ok(entries) = std::fs::read_dir(keys_dir) else {
        return Vec::new();
    };
    let mut keys = Vec::new();
    for entry in entries.flatten() {
        let fname = entry.file_name();
        let Some(name) = fname.to_str() else {
            continue;
        };
        if !name.ends_with(".pub") || !is_safe_filename(name) {
            continue;
        }
        let Ok(fd) = openat_beneath(dir_fd.as_fd(), name, false) else {
            continue;
        };
        let Ok(bytes) = read_regular_fd_bounded(fd, MAX_KEY_FILE_BYTES) else {
            continue;
        };
        if let Some(pk) = parse_ed25519_key(&bytes) {
            keys.push(pk);
        }
    }
    keys
}

fn parse_manifest(bytes: &[u8], expected_model_id: &str) -> Result<ModelManifest, ModelError> {
    let text = std::str::from_utf8(bytes).map_err(|_| ModelError::Invalid("manifest_utf8"))?;
    let root = json::parse(text).map_err(|_| ModelError::Invalid("manifest_json"))?;
    root.require_known_fields(
        &[
            "format_version",
            "model_id",
            "accelerator",
            "mel_frames",
            "encoder_anec",
            "decoder_cad2",
            "tokenizer_json",
            "files",
        ],
        "manifest",
    )
    .map_err(|_| ModelError::Invalid("manifest_fields"))?;

    let format_version = root
        .get_u32("format_version")
        .map_err(|_| ModelError::Invalid("manifest_version"))?;
    if format_version != 1 {
        return Err(ModelError::Invalid("manifest_version"));
    }

    let model_id = root
        .get_str("model_id")
        .map_err(|_| ModelError::Invalid("manifest_model_id"))?;
    if model_id != expected_model_id || !is_valid_model_id(model_id) {
        return Err(ModelError::Invalid("manifest_model_id"));
    }

    let accelerator = root
        .get_str("accelerator")
        .map_err(|_| ModelError::Invalid("manifest_accelerator"))?;
    if accelerator.is_empty() || accelerator.len() > 64 {
        return Err(ModelError::Invalid("manifest_accelerator"));
    }

    let mel_frames = root
        .get_u32("mel_frames")
        .map_err(|_| ModelError::Invalid("manifest_mel_frames"))? as usize;
    if !(2..=16_384).contains(&mel_frames) {
        return Err(ModelError::Invalid("manifest_mel_frames"));
    }

    let encoder_anec = root
        .get_str("encoder_anec")
        .map_err(|_| ModelError::Invalid("manifest_files"))?;
    let decoder_cad2 = root
        .get_str("decoder_cad2")
        .map_err(|_| ModelError::Invalid("manifest_files"))?;
    let tokenizer_json = root
        .get_str("tokenizer_json")
        .map_err(|_| ModelError::Invalid("manifest_files"))?;

    if !is_safe_filename(encoder_anec)
        || !is_safe_filename(decoder_cad2)
        || !is_safe_filename(tokenizer_json)
    {
        return Err(ModelError::Invalid("unsafe_path"));
    }

    let arr = root
        .get_array("files")
        .map_err(|_| ModelError::Invalid("manifest_files"))?;
    if arr.is_empty() || arr.len() > MAX_MANIFEST_FILES {
        return Err(ModelError::Invalid("manifest_files"));
    }

    let mut files = Vec::with_capacity(arr.len());
    for item in arr {
        item.require_known_fields(&["path", "sha256", "size"], "manifest.files[]")
            .map_err(|_| ModelError::Invalid("manifest_files"))?;
        let path = item
            .get_str("path")
            .map_err(|_| ModelError::Invalid("manifest_files"))?;
        if !is_safe_filename(path) {
            return Err(ModelError::Invalid("unsafe_path"));
        }
        if files.iter().any(|e: &ManifestFileEntry| e.path == path) {
            return Err(ModelError::Invalid("duplicate_file"));
        }
        let hex = item
            .get_str("sha256")
            .map_err(|_| ModelError::Invalid("manifest_hash"))?;
        if hex.len() != 64 {
            return Err(ModelError::Invalid("manifest_hash"));
        }
        let decoded = hex_decode(hex).map_err(|_| ModelError::Invalid("manifest_hash"))?;
        let mut digest = [0u8; 32];
        digest.copy_from_slice(&decoded);
        let size = item
            .get_u64("size")
            .map_err(|_| ModelError::Invalid("manifest_size"))?;
        if size == 0 || size > MAX_MODEL_FILE_BYTES as u64 {
            return Err(ModelError::Invalid("manifest_size"));
        }
        files.push(ManifestFileEntry {
            path: path.to_string(),
            sha256: digest,
            size,
        });
    }

    for required in [encoder_anec, decoder_cad2, tokenizer_json] {
        if !files.iter().any(|f| f.path == required) {
            return Err(ModelError::Invalid("missing_required_file"));
        }
    }

    Ok(ModelManifest {
        format_version,
        model_id: model_id.to_string(),
        accelerator: accelerator.to_string(),
        mel_frames,
        encoder_anec: encoder_anec.to_string(),
        decoder_cad2: decoder_cad2.to_string(),
        tokenizer_json: tokenizer_json.to_string(),
        files,
    })
}

/// Verify `manifest.json` + `manifest.sig` inside an already-opened model dir FD.
pub fn verify_manifest_in_dir(
    model_dir_fd: BorrowedFd<'_>,
    expected_model_id: &str,
    keys: &[[u8; 32]],
) -> Result<ModelManifest, ModelError> {
    if keys.is_empty() {
        return Err(ModelError::Invalid("no_keys"));
    }
    let manifest_fd = openat_beneath(model_dir_fd, "manifest.json", false)
        .map_err(|_| ModelError::Invalid("missing_manifest"))?;
    let sig_fd = openat_beneath(model_dir_fd, "manifest.sig", false)
        .map_err(|_| ModelError::Invalid("missing_signature"))?;

    let manifest_bytes = read_regular_fd_bounded(manifest_fd, MAX_MANIFEST_BYTES)?;
    let sig_bytes = read_regular_fd_bounded(sig_fd, MAX_SIG_BYTES)?;
    let sig = parse_ed25519_sig(&sig_bytes).ok_or(ModelError::Invalid("bad_signature"))?;

    let sig_ok = keys
        .iter()
        .any(|pk| ed25519_verify(pk, &manifest_bytes, &sig));
    if !sig_ok {
        return Err(ModelError::Invalid("bad_signature"));
    }

    parse_manifest(&manifest_bytes, expected_model_id)
}

/// Zero-TOCTOU load: verifies the Ed25519 manifest signature, then opens every
/// listed payload file with `openat2(RESOLVE_NO_SYMLINKS|RESOLVE_BENEATH)`,
/// reads its exact bytes from that FD, and verifies its SHA-256 before returning.
pub fn verify_and_load_model_from_dir_fd(
    model_dir_fd: BorrowedFd<'_>,
    expected_model_id: &str,
    keys: &[[u8; 32]],
) -> Result<VerifiedModel, ModelError> {
    let manifest = verify_manifest_in_dir(model_dir_fd, expected_model_id, keys)?;

    let mut encoder_anec = None;
    let mut decoder_cad2 = None;
    let mut tokenizer_json = None;

    for entry in &manifest.files {
        let fd = openat_beneath(model_dir_fd, &entry.path, false)
            .map_err(|_| ModelError::Invalid("unsafe_path"))?;
        let actual_size = fstat_regular_size(fd.as_fd())?;
        if actual_size != entry.size {
            return Err(ModelError::Invalid("size_mismatch"));
        }
        let data = read_regular_fd_bounded(fd, entry.size as usize)?;
        if data.len() as u64 != entry.size {
            return Err(ModelError::Invalid("size_mismatch"));
        }
        let digest = sha256(&data);
        if !ct_eq(&digest, &entry.sha256) {
            return Err(ModelError::Invalid("hash_mismatch"));
        }
        if entry.path == manifest.encoder_anec {
            encoder_anec = Some(data);
        } else if entry.path == manifest.decoder_cad2 {
            decoder_cad2 = Some(data);
        } else if entry.path == manifest.tokenizer_json {
            tokenizer_json = Some(data);
        }
    }

    Ok(VerifiedModel {
        manifest,
        encoder_anec: encoder_anec.ok_or(ModelError::Invalid("missing_required_file"))?,
        decoder_cad2: decoder_cad2.ok_or(ModelError::Invalid("missing_required_file"))?,
        tokenizer_json: tokenizer_json.ok_or(ModelError::Invalid("missing_required_file"))?,
    })
}

/// List model IDs under `models_root` whose manifests verify against `keys_dir`.
pub fn list_verified_models(models_root: &Path, keys_dir: &Path) -> Vec<String> {
    let keys = load_pinned_keys(keys_dir);
    if keys.is_empty() {
        return Vec::new();
    }
    let Ok(root_fd) = open_dir_root(models_root) else {
        return Vec::new();
    };
    let Ok(entries) = std::fs::read_dir(models_root) else {
        return Vec::new();
    };
    let mut found = Vec::new();
    for entry in entries.flatten() {
        let fname = entry.file_name();
        let Some(name) = fname.to_str() else {
            continue;
        };
        if !is_valid_model_id(name) {
            continue;
        }
        let Ok(dir_fd) = openat_beneath(root_fd.as_fd(), name, true) else {
            continue;
        };
        if verify_manifest_in_dir(dir_fd.as_fd(), name, &keys).is_ok() {
            found.push(name.to_string());
        }
    }
    found.sort();
    found
}
