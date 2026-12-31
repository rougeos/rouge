// SPDX-License-Identifier: GPL-3.0-only
//! Safe model bundle opening (`openat2` with `RESOLVE_NO_SYMLINKS | RESOLVE_BENEATH`),
//! Ed25519 manifest signature verification against pinned keys, zero-TOCTOU
//! `fdopendir` enumeration, and streaming per-file SHA-256 verification over
//! already-opened file descriptors.

use crate::crypto::{ct_eq, ed25519_verify, hex_decode, sha256};
use crate::ipc::is_valid_model_id;
use crate::json;
use crate::tokenizer::is_safe_language_tag;
use std::ffi::{CStr, CString};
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
const MAX_MANIFEST_FILES: usize = 256;
const MAX_ENCODER_SUBGRAPHS: usize = 128;
const MAX_SUPPORTED_LANGUAGES: usize = 64;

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
    pub enc_frames: Option<usize>,
    pub enc_dim: Option<usize>,
    pub eos_token_id: Option<u32>,
    pub supported_languages: Option<Vec<String>>,
    /// Ordered list of `.anec` encoder subgraphs (len == 1 for single-subgraph
    /// bundles using `encoder_anec`, or >= 1 for `encoder_subgraphs`).
    pub encoder_subgraphs: Vec<String>,
    pub plan_json: Option<String>,
    pub host_consts_bin: Option<String>,
    pub decoder_cad2: String,
    pub tokenizer_json: String,
    pub files: Vec<ManifestFileEntry>,
}

impl ModelManifest {
    pub fn file_entry(&self, path: &str) -> Option<&ManifestFileEntry> {
        self.files.iter().find(|e| e.path == path)
    }
}

#[derive(Debug, Clone)]
pub struct VerifiedModel {
    pub manifest: ModelManifest,
    pub encoder_subgraphs: Vec<Vec<u8>>,
    pub plan_json: Option<Vec<u8>>,
    pub host_consts_bin: Option<Vec<u8>>,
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
    } else {
        // O_NONBLOCK prevents a FIFO in models_root or keys_dir from blocking
        // openat2() before fstat_regular_size() rejects non-regular files.
        flags |= libc::O_NONBLOCK;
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

#[cfg(target_os = "linux")]
unsafe fn errno_ptr() -> *mut libc::c_int {
    libc::__errno_location()
}

#[cfg(target_os = "macos")]
unsafe fn errno_ptr() -> *mut libc::c_int {
    libc::__error()
}

/// Enumerate entry names directly from an already-opened directory descriptor
/// via `dup` + `fdopendir` + `rewinddir` + `readdir` (zero path TOCTOU).
///
/// Clears `errno` before every `readdir` call so I/O errors are never mistaken
/// for end-of-directory. When `strict_utf8` is true, any non-UTF-8 entry fails
/// closed with `ErrorKind::InvalidData`; when false, non-UTF-8 entries are
/// skipped.
pub(crate) fn read_dir_names_from_fd(
    dir_fd: BorrowedFd<'_>,
    strict_utf8: bool,
) -> io::Result<Vec<String>> {
    // SAFETY: dup creates an independent FD for fdopendir to own/close.
    let dup_fd = unsafe { libc::fcntl(dir_fd.as_raw_fd(), libc::F_DUPFD_CLOEXEC, 0) };
    if dup_fd < 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: dup_fd is a valid directory FD; fdopendir takes ownership on success.
    let dirp = unsafe { libc::fdopendir(dup_fd) };
    if dirp.is_null() {
        let err = io::Error::last_os_error();
        unsafe {
            libc::close(dup_fd);
        }
        return Err(err);
    }
    // SAFETY: rewind ensures iteration starts from offset 0 even if the caller
    // reused the directory descriptor.
    unsafe {
        libc::rewinddir(dirp);
    }

    let mut names = Vec::new();
    let mut read_err: Option<io::Error> = None;
    loop {
        // SAFETY: zero thread-local errno before readdir so a NULL return can
        // distinguish end-of-stream (errno == 0) from an I/O error (errno != 0).
        unsafe {
            *errno_ptr() = 0;
        }
        // SAFETY: dirp is a live DIR* owned exclusively by this call.
        let ent = unsafe { libc::readdir(dirp) };
        if ent.is_null() {
            // SAFETY: inspect errno immediately before closedir can clobber it.
            let err_no = unsafe { *errno_ptr() };
            if err_no != 0 {
                read_err = Some(io::Error::last_os_error());
            }
            break;
        }
        // SAFETY: d_name is NUL-terminated per POSIX.
        let cstr = unsafe { CStr::from_ptr((*ent).d_name.as_ptr()) };
        match cstr.to_str() {
            Ok(s) => {
                if s != "." && s != ".." {
                    names.push(s.to_string());
                }
            }
            Err(_) if strict_utf8 => {
                read_err = Some(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "non-UTF-8 directory entry",
                ));
                break;
            }
            Err(_) => {}
        }
    }
    // SAFETY: closes dirp and its underlying dup_fd exactly once.
    unsafe {
        libc::closedir(dirp);
    }
    if let Some(err) = read_err {
        return Err(err);
    }
    names.sort();
    Ok(names)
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

/// Load pinned Ed25519 public keys (`*.pub`) from `keys_dir` without following
/// symlinks, blocking on FIFOs, or re-traversing paths.
pub fn load_pinned_keys(keys_dir: &Path) -> Vec<[u8; 32]> {
    let Ok(dir_fd) = open_dir_root(keys_dir) else {
        return Vec::new();
    };
    let Ok(names) = read_dir_names_from_fd(dir_fd.as_fd(), false) else {
        return Vec::new();
    };
    let mut keys = Vec::new();
    for name in names {
        if !name.ends_with(".pub") || !is_safe_filename(&name) {
            continue;
        }
        let Ok(fd) = openat_beneath(dir_fd.as_fd(), &name, false) else {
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
            "enc_frames",
            "enc_dim",
            "eos_token_id",
            "supported_languages",
            "encoder_anec",
            "encoder_subgraphs",
            "plan_json",
            "host_consts_bin",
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
    if accelerator.is_empty()
        || accelerator.len() > 64
        || !accelerator
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
    {
        return Err(ModelError::Invalid("manifest_accelerator"));
    }

    let mel_frames = root
        .get_u32("mel_frames")
        .map_err(|_| ModelError::Invalid("manifest_mel_frames"))? as usize;
    if !(2..=16_384).contains(&mel_frames) {
        return Err(ModelError::Invalid("manifest_mel_frames"));
    }

    let enc_frames = match root
        .get_opt("enc_frames")
        .map_err(|_| ModelError::Invalid("manifest_fields"))?
    {
        Some(_) => {
            let v = root
                .get_u32("enc_frames")
                .map_err(|_| ModelError::Invalid("manifest_enc_frames"))?
                as usize;
            if !(1..=16_384).contains(&v) {
                return Err(ModelError::Invalid("manifest_enc_frames"));
            }
            Some(v)
        }
        None => None,
    };

    let enc_dim = match root
        .get_opt("enc_dim")
        .map_err(|_| ModelError::Invalid("manifest_fields"))?
    {
        Some(_) => {
            let v = root
                .get_u32("enc_dim")
                .map_err(|_| ModelError::Invalid("manifest_enc_dim"))? as usize;
            if !(1..=16_384).contains(&v) {
                return Err(ModelError::Invalid("manifest_enc_dim"));
            }
            Some(v)
        }
        None => None,
    };

    let eos_token_id = match root
        .get_opt("eos_token_id")
        .map_err(|_| ModelError::Invalid("manifest_fields"))?
    {
        Some(_) => Some(
            root.get_u32("eos_token_id")
                .map_err(|_| ModelError::Invalid("manifest_eos_token_id"))?,
        ),
        None => None,
    };

    let supported_languages = match root
        .get_opt("supported_languages")
        .map_err(|_| ModelError::Invalid("manifest_fields"))?
    {
        Some(v) => {
            let arr = v
                .as_array()
                .map_err(|_| ModelError::Invalid("manifest_languages"))?;
            if arr.is_empty() || arr.len() > MAX_SUPPORTED_LANGUAGES {
                return Err(ModelError::Invalid("manifest_languages"));
            }
            let mut langs = Vec::with_capacity(arr.len());
            for item in arr {
                let s = item
                    .as_str()
                    .map_err(|_| ModelError::Invalid("manifest_languages"))?;
                if !is_safe_language_tag(s) {
                    return Err(ModelError::Invalid("manifest_languages"));
                }
                langs.push(s.to_string());
            }
            Some(langs)
        }
        None => None,
    };

    let single_enc = root
        .get_opt("encoder_anec")
        .map_err(|_| ModelError::Invalid("manifest_files"))?;
    let multi_enc = root
        .get_opt("encoder_subgraphs")
        .map_err(|_| ModelError::Invalid("manifest_files"))?;

    let encoder_subgraphs = match (single_enc, multi_enc) {
        (Some(v), None) => {
            let s = v
                .as_str()
                .map_err(|_| ModelError::Invalid("manifest_files"))?;
            if !is_safe_filename(s) {
                return Err(ModelError::Invalid("unsafe_path"));
            }
            vec![s.to_string()]
        }
        (None, Some(v)) => {
            let arr = v
                .as_array()
                .map_err(|_| ModelError::Invalid("manifest_files"))?;
            if arr.is_empty() || arr.len() > MAX_ENCODER_SUBGRAPHS {
                return Err(ModelError::Invalid("manifest_files"));
            }
            let mut list = Vec::with_capacity(arr.len());
            for item in arr {
                let s = item
                    .as_str()
                    .map_err(|_| ModelError::Invalid("manifest_files"))?;
                if !is_safe_filename(s) {
                    return Err(ModelError::Invalid("unsafe_path"));
                }
                list.push(s.to_string());
            }
            list
        }
        _ => return Err(ModelError::Invalid("manifest_files")),
    };

    let plan_json = match root
        .get_opt("plan_json")
        .map_err(|_| ModelError::Invalid("manifest_files"))?
    {
        Some(v) => {
            let s = v
                .as_str()
                .map_err(|_| ModelError::Invalid("manifest_files"))?;
            if !is_safe_filename(s) {
                return Err(ModelError::Invalid("unsafe_path"));
            }
            Some(s.to_string())
        }
        None => None,
    };

    let host_consts_bin = match root
        .get_opt("host_consts_bin")
        .map_err(|_| ModelError::Invalid("manifest_files"))?
    {
        Some(v) => {
            let s = v
                .as_str()
                .map_err(|_| ModelError::Invalid("manifest_files"))?;
            if !is_safe_filename(s) {
                return Err(ModelError::Invalid("unsafe_path"));
            }
            Some(s.to_string())
        }
        None => None,
    };

    let decoder_cad2 = root
        .get_str("decoder_cad2")
        .map_err(|_| ModelError::Invalid("manifest_files"))?;
    let tokenizer_json = root
        .get_str("tokenizer_json")
        .map_err(|_| ModelError::Invalid("manifest_files"))?;

    if !is_safe_filename(decoder_cad2) || !is_safe_filename(tokenizer_json) {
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

    for sg in &encoder_subgraphs {
        if !files.iter().any(|f| f.path == *sg) {
            return Err(ModelError::Invalid("missing_required_file"));
        }
    }
    if let Some(ref plan) = plan_json {
        if !files.iter().any(|f| f.path == *plan) {
            return Err(ModelError::Invalid("missing_required_file"));
        }
    }
    if let Some(ref hc) = host_consts_bin {
        if !files.iter().any(|f| f.path == *hc) {
            return Err(ModelError::Invalid("missing_required_file"));
        }
    }
    for required in [decoder_cad2, tokenizer_json] {
        if !files.iter().any(|f| f.path == required) {
            return Err(ModelError::Invalid("missing_required_file"));
        }
    }

    Ok(ModelManifest {
        format_version,
        model_id: model_id.to_string(),
        accelerator: accelerator.to_string(),
        mel_frames,
        enc_frames,
        enc_dim,
        eos_token_id,
        supported_languages,
        encoder_subgraphs,
        plan_json,
        host_consts_bin,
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

/// Open, stat-check, read, and SHA-256-verify ONE manifest-listed file from
/// `model_dir_fd` via `openat2(RESOLVE_NO_SYMLINKS | RESOLVE_BENEATH)` with
/// zero TOCTOU so callers can stream large files one by one and drop each
/// buffer immediately after parsing or hardware submission.
pub fn open_and_verify_model_file(
    model_dir_fd: BorrowedFd<'_>,
    manifest: &ModelManifest,
    rel_path: &str,
) -> Result<Vec<u8>, ModelError> {
    let entry = manifest
        .file_entry(rel_path)
        .ok_or(ModelError::Invalid("missing_required_file"))?;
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
    Ok(data)
}

/// Alias for [`open_and_verify_model_file`].
pub fn load_verified_file(
    model_dir_fd: BorrowedFd<'_>,
    manifest: &ModelManifest,
    rel_path: &str,
) -> Result<Vec<u8>, ModelError> {
    open_and_verify_model_file(model_dir_fd, manifest, rel_path)
}

/// Verify that every file referenced by `manifest` exists as a non-symlink
/// regular file under `model_dir_fd` with the exact manifest-declared byte size.
pub fn check_manifest_files_present(
    model_dir_fd: BorrowedFd<'_>,
    manifest: &ModelManifest,
) -> Result<(), ModelError> {
    for entry in &manifest.files {
        let fd = openat_beneath(model_dir_fd, &entry.path, false)
            .map_err(|_| ModelError::Invalid("missing_required_file"))?;
        let actual_size = fstat_regular_size(fd.as_fd())?;
        if actual_size != entry.size {
            return Err(ModelError::Invalid("size_mismatch"));
        }
    }
    Ok(())
}

/// Zero-TOCTOU full bundle load: verifies the Ed25519 manifest signature, then
/// opens, reads, and SHA-256-verifies every listed payload file from `model_dir_fd`.
pub fn verify_and_load_model_from_dir_fd(
    model_dir_fd: BorrowedFd<'_>,
    expected_model_id: &str,
    keys: &[[u8; 32]],
) -> Result<VerifiedModel, ModelError> {
    let manifest = verify_manifest_in_dir(model_dir_fd, expected_model_id, keys)?;

    let mut encoder_subgraphs = Vec::with_capacity(manifest.encoder_subgraphs.len());
    for sg in &manifest.encoder_subgraphs {
        encoder_subgraphs.push(load_verified_file(model_dir_fd, &manifest, sg)?);
    }
    let plan_json = match manifest.plan_json.as_deref() {
        Some(p) => Some(load_verified_file(model_dir_fd, &manifest, p)?),
        None => None,
    };
    let host_consts_bin = match manifest.host_consts_bin.as_deref() {
        Some(hc) => Some(load_verified_file(model_dir_fd, &manifest, hc)?),
        None => None,
    };
    let decoder_cad2 = load_verified_file(model_dir_fd, &manifest, &manifest.decoder_cad2)?;
    let tokenizer_json = load_verified_file(model_dir_fd, &manifest, &manifest.tokenizer_json)?;

    // Also verify any extra files declared in manifest.files[] so nothing is skipped.
    for entry in &manifest.files {
        let already = entry.path == manifest.decoder_cad2
            || entry.path == manifest.tokenizer_json
            || manifest.plan_json.as_deref() == Some(entry.path.as_str())
            || manifest.host_consts_bin.as_deref() == Some(entry.path.as_str())
            || manifest.encoder_subgraphs.iter().any(|s| s == &entry.path);
        if !already {
            let _ = load_verified_file(model_dir_fd, &manifest, &entry.path)?;
        }
    }

    Ok(VerifiedModel {
        manifest,
        encoder_subgraphs,
        plan_json,
        host_consts_bin,
        decoder_cad2,
        tokenizer_json,
    })
}

/// List model IDs under `models_root` whose Ed25519 manifests verify against
/// `keys_dir` AND whose referenced payload files are present with matching
/// regular-file sizes.
pub fn list_verified_models(models_root: &Path, keys_dir: &Path) -> Vec<String> {
    let keys = load_pinned_keys(keys_dir);
    if keys.is_empty() {
        return Vec::new();
    }
    let Ok(root_fd) = open_dir_root(models_root) else {
        return Vec::new();
    };
    let Ok(names) = read_dir_names_from_fd(root_fd.as_fd(), false) else {
        return Vec::new();
    };
    let mut found = Vec::new();
    for name in names {
        if !is_valid_model_id(&name) {
            continue;
        }
        let Ok(dir_fd) = openat_beneath(root_fd.as_fd(), &name, true) else {
            continue;
        };
        if let Ok(manifest) = verify_manifest_in_dir(dir_fd.as_fd(), &name, &keys) {
            if check_manifest_files_present(dir_fd.as_fd(), &manifest).is_ok() {
                found.push(name);
            }
        }
    }
    found.sort();
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::crypto::sha256_hex;
    use crate::crypto::test_signing::{ed25519_public_key, ed25519_sign};
    use std::fs;

    #[test]
    fn nano_35s_98_subgraphs_101_files_manifest_and_streaming_verify() {
        let base = std::env::temp_dir().join(format!(
            "rouge-dictation-models-98-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&base);
        let models_root = base.join("models");
        let model_dir = models_root.join("cohere-nano-35s");
        let keys_dir = base.join("keys");
        fs::create_dir_all(&model_dir).unwrap();
        fs::create_dir_all(&keys_dir).unwrap();

        let seed = [0x77u8; 32];
        let pk = ed25519_public_key(&seed);
        fs::write(keys_dir.join("test.pub"), pk).unwrap();

        let mut sg_names = Vec::new();
        let mut file_entries = Vec::new();
        for i in 0..98usize {
            let name = format!("sg_{i:03}.anec");
            let data = format!("subgraph-payload-{i:03}").into_bytes();
            fs::write(model_dir.join(&name), &data).unwrap();
            file_entries.push(format!(
                r#"{{"path": "{name}", "sha256": "{}", "size": {}}}"#,
                sha256_hex(&data),
                data.len()
            ));
            sg_names.push(format!("\"{name}\""));
        }
        for (name, content) in [
            ("plan.json", b"{}" as &[u8]),
            ("host_consts.bin", &[0u8; 16]),
            ("decoder_fp16.bin", b"CAD2-stub"),
            ("tokenizer.json", b"{}"),
        ] {
            fs::write(model_dir.join(name), content).unwrap();
            file_entries.push(format!(
                r#"{{"path": "{name}", "sha256": "{}", "size": {}}}"#,
                sha256_hex(content),
                content.len()
            ));
        }

        let manifest_json = format!(
            r#"{{
  "format_version": 1,
  "model_id": "cohere-nano-35s",
  "accelerator": "apple-h13",
  "mel_frames": 3520,
  "encoder_subgraphs": [{}],
  "plan_json": "plan.json",
  "host_consts_bin": "host_consts.bin",
  "decoder_cad2": "decoder_fp16.bin",
  "tokenizer_json": "tokenizer.json",
  "files": [{}]
}}"#,
            sg_names.join(", "),
            file_entries.join(", ")
        );
        let sig = ed25519_sign(&seed, manifest_json.as_bytes());
        fs::write(model_dir.join("manifest.json"), manifest_json.as_bytes()).unwrap();
        fs::write(model_dir.join("manifest.sig"), sig).unwrap();

        let keys = load_pinned_keys(&keys_dir);
        let dir_fd = open_model_dir(&models_root, "cohere-nano-35s").unwrap();
        let manifest = verify_manifest_in_dir(dir_fd.as_fd(), "cohere-nano-35s", &keys).unwrap();
        assert_eq!(manifest.encoder_subgraphs.len(), 98);
        assert_eq!(manifest.host_consts_bin.as_deref(), Some("host_consts.bin"));
        assert_eq!(manifest.files.len(), 102);
        check_manifest_files_present(dir_fd.as_fd(), &manifest).unwrap();

        // Stream-verify every subgraph one by one via open_and_verify_model_file.
        for (i, sg) in manifest.encoder_subgraphs.iter().enumerate() {
            let bytes = open_and_verify_model_file(dir_fd.as_fd(), &manifest, sg).unwrap();
            assert_eq!(bytes, format!("subgraph-payload-{i:03}").into_bytes());
        }
        let hc = open_and_verify_model_file(dir_fd.as_fd(), &manifest, "host_consts.bin").unwrap();
        assert_eq!(hc, vec![0u8; 16]);

        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn host_consts_bin_validation_rejects_unsafe_name_and_missing_file_entry() {
        let base_json = |hc_field: &str| {
            format!(
                r#"{{
  "format_version": 1,
  "model_id": "m1",
  "accelerator": "apple-h13",
  "mel_frames": 16,
  "encoder_anec": "sg_000.anec",
  "plan_json": "plan.json",
  "host_consts_bin": "{hc_field}",
  "decoder_cad2": "decoder.cad2",
  "tokenizer_json": "tokenizer.json",
  "files": [
    {{"path": "sg_000.anec", "sha256": "{}", "size": 4}},
    {{"path": "plan.json", "sha256": "{}", "size": 2}},
    {{"path": "decoder.cad2", "sha256": "{}", "size": 4}},
    {{"path": "tokenizer.json", "sha256": "{}", "size": 2}}
  ]
}}"#,
                sha256_hex(b"anec"),
                sha256_hex(b"{}"),
                sha256_hex(b"cad2"),
                sha256_hex(b"{}"),
            )
        };
        assert_eq!(
            parse_manifest(base_json("../evil.bin").as_bytes(), "m1").unwrap_err(),
            ModelError::Invalid("unsafe_path")
        );
        assert_eq!(
            parse_manifest(base_json("host_consts.bin").as_bytes(), "m1").unwrap_err(),
            ModelError::Invalid("missing_required_file")
        );
    }

    #[test]
    fn read_dir_names_rewinds_and_enforces_strict_utf8() {
        let base = std::env::temp_dir().join(format!(
            "rouge-dictation-readdir-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(&base).unwrap();
        fs::write(base.join("b.txt"), b"b").unwrap();
        fs::write(base.join("a.txt"), b"a").unwrap();

        let dir_fd = open_dir_root(&base).unwrap();
        // Calling twice on the same directory descriptor must rewind and return identical entries.
        let first = read_dir_names_from_fd(dir_fd.as_fd(), true).unwrap();
        let second = read_dir_names_from_fd(dir_fd.as_fd(), true).unwrap();
        assert_eq!(first, vec!["a.txt".to_string(), "b.txt".to_string()]);
        assert_eq!(second, first);

        #[cfg(target_os = "linux")]
        {
            use std::ffi::OsStr;
            use std::os::unix::ffi::OsStrExt;
            fs::write(base.join(OsStr::from_bytes(b"bad_\xff.txt")), b"x").unwrap();
            let err = read_dir_names_from_fd(dir_fd.as_fd(), true).unwrap_err();
            assert_eq!(err.kind(), io::ErrorKind::InvalidData);
            let non_strict = read_dir_names_from_fd(dir_fd.as_fd(), false).unwrap();
            assert_eq!(non_strict, vec!["a.txt".to_string(), "b.txt".to_string()]);
        }

        let _ = fs::remove_dir_all(&base);
    }
}
