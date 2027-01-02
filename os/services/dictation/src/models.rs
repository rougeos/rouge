// SPDX-License-Identifier: GPL-3.0-only
//! Safe model bundle opening (`openat2` with `RESOLVE_NO_SYMLINKS | RESOLVE_BENEATH`),
//! manifest signature verification against pinned keys (`signed`), zero-TOCTOU
//! `fdopendir` enumeration, and per-file verification over already-opened file
//! descriptors: the kernel's fs-verity digest where the file and its manifest
//! entry both have one, SHA-256 over the whole file otherwise.

use crate::crypto::{ct_eq, hex_decode, sha256};
use crate::ipc::is_valid_model_id;
use crate::json;
pub(crate) use crate::safe_fs::read_dir_names_from_fd;
use crate::safe_fs::{
    fstat_regular_size, is_safe_filename, measure_verity, open_dir_root, openat_beneath,
    read_regular_fd_bounded,
};
use crate::signed::{verify, PublicKey, MAX_SIGNATURE_FILE_BYTES, MODEL_MANIFEST};
pub use crate::signed::load_pinned_keys;
use crate::tokenizer::is_safe_language_tag;
use std::io;
use std::os::fd::{AsFd, BorrowedFd, OwnedFd};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

pub const DEFAULT_MODELS_ROOT: &str = "/var/lib/rouge/models/dictation";
pub const DEFAULT_KEYS_DIR: &str = "/usr/share/rouge/dictation/keys";

const MAX_MANIFEST_BYTES: usize = 64 * 1024;
const MAX_MODEL_FILE_BYTES: usize = 512 * 1024 * 1024;
const MAX_MANIFEST_FILES: usize = 256;
const MAX_ENCODER_SUBGRAPHS: usize = 128;
const MAX_SUPPORTED_LANGUAGES: usize = 64;
const MAX_MODELS: usize = 256;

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
    /// fs-verity digest (SHA-256, 4096-byte blocks, no salt). A file that has fs-verity on is
    /// checked against this by the kernel's digest, and is not hashed.
    pub fsverity: Option<[u8; 32]>,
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
        item.require_known_fields(&["path", "sha256", "size", "fsverity"], "manifest.files[]")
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
        let fsverity = match item
            .get_opt("fsverity")
            .map_err(|_| ModelError::Invalid("manifest_files"))?
        {
            Some(v) => Some(
                v.as_str()
                    .ok()
                    .filter(|s| s.len() == 64 && !s.bytes().any(|b| b.is_ascii_uppercase()))
                    .and_then(|s| hex_decode(s).ok())
                    .and_then(|d| <[u8; 32]>::try_from(d).ok())
                    .ok_or(ModelError::Invalid("manifest_hash"))?,
            ),
            None => None,
        };
        files.push(ManifestFileEntry {
            path: path.to_string(),
            sha256: digest,
            size,
            fsverity,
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
    keys: &[PublicKey],
) -> Result<ModelManifest, ModelError> {
    if keys.is_empty() {
        return Err(ModelError::Invalid("no_keys"));
    }
    let manifest_fd = openat_beneath(model_dir_fd, "manifest.json", false)
        .map_err(|_| ModelError::Invalid("missing_manifest"))?;
    let sig_fd = openat_beneath(model_dir_fd, "manifest.sig", false)
        .map_err(|_| ModelError::Invalid("missing_signature"))?;

    // A manifest over its limit is refused before anything is checked; the signature is checked
    // over exactly the bytes read here, before they are parsed.
    let manifest_bytes = read_regular_fd_bounded(manifest_fd, MAX_MANIFEST_BYTES)
        .map_err(ModelError::Invalid)?;
    let sig_bytes = read_regular_fd_bounded(sig_fd, MAX_SIGNATURE_FILE_BYTES)
        .map_err(ModelError::Invalid)?;
    verify(keys, MODEL_MANIFEST, &manifest_bytes, &sig_bytes).map_err(ModelError::Invalid)?;

    parse_manifest(&manifest_bytes, expected_model_id)
}

/// Open, stat-check, read, and verify ONE manifest-listed file from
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
    let actual_size = fstat_regular_size(fd.as_fd()).map_err(ModelError::Invalid)?;
    if actual_size != entry.size {
        return Err(ModelError::Invalid("size_mismatch"));
    }
    // With fs-verity on and a digest signed for it, the kernel's digest of this very
    // descriptor decides, and every block read from it is checked against that. A
    // different digest is refused: hashing the file is no second chance.
    let verity = entry
        .fsverity
        .and_then(|want| measure_verity(fd.as_fd()).map(|got| (want, got)));
    if let Some((want, got)) = verity {
        if !got.is_some_and(|got| ct_eq(&got, &want)) {
            return Err(ModelError::Invalid("hash_mismatch"));
        }
    }
    let data = read_regular_fd_bounded(fd, entry.size as usize).map_err(ModelError::Invalid)?;
    if data.len() as u64 != entry.size {
        return Err(ModelError::Invalid("size_mismatch"));
    }
    if verity.is_none() {
        let digest = sha256(&data).ok_or(ModelError::Invalid("hash_failed"))?;
        if !ct_eq(&digest, &entry.sha256) {
            return Err(ModelError::Invalid("hash_mismatch"));
        }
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
        let actual_size = fstat_regular_size(fd.as_fd()).map_err(ModelError::Invalid)?;
        if actual_size != entry.size {
            return Err(ModelError::Invalid("size_mismatch"));
        }
    }
    Ok(())
}

/// Zero-TOCTOU full bundle load: verifies the manifest signature, then
/// opens, reads, and verifies every listed payload file from `model_dir_fd`
/// (`open_and_verify_model_file`).
pub fn verify_and_load_model_from_dir_fd(
    model_dir_fd: BorrowedFd<'_>,
    expected_model_id: &str,
    keys: &[PublicKey],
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

/// The manifests, by model ID, of the models under `models_root` whose signed
/// manifests verify against `keys_dir` AND whose referenced payload files are
/// present with matching regular-file sizes.
pub fn list_verified_models(models_root: &Path, keys_dir: &Path) -> Vec<ModelManifest> {
    let keys = load_pinned_keys(keys_dir);
    if keys.is_empty() {
        return Vec::new();
    }
    let Ok(root_fd) = open_dir_root(models_root) else {
        return Vec::new();
    };
    let names = match read_dir_names_from_fd(root_fd.as_fd(), false, MAX_MODELS) {
        Ok(names) => names,
        Err(e) => {
            static SAID: AtomicBool = AtomicBool::new(false);
            if e.kind() == io::ErrorKind::FileTooLarge && !SAID.swap(true, Ordering::Relaxed) {
                crate::log!("dictation: more than {MAX_MODELS} names in the models folder; none listed");
            }
            return Vec::new();
        }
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
                found.push(manifest);
            }
        }
    }
    found.sort_by(|a, b| a.model_id.cmp(&b.model_id));
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::crypto::sha256_hex;
    use crate::test_signing::TestKey;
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

        let key = TestKey::new();
        fs::write(keys_dir.join("test.pub"), key.key_file()).unwrap();

        let mut sg_names = Vec::new();
        let mut file_entries = Vec::new();
        for i in 0..98usize {
            let name = format!("sg_{i:03}.anec");
            let data = format!("subgraph-payload-{i:03}").into_bytes();
            fs::write(model_dir.join(&name), &data).unwrap();
            file_entries.push(format!(
                r#"{{"path": "{name}", "sha256": "{}", "size": {}}}"#,
                sha256_hex(&data).unwrap(),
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
                sha256_hex(content).unwrap(),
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
        let sig = key.signature_file(b"rouge/model-manifest/v1", manifest_json.as_bytes());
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
                sha256_hex(b"anec").unwrap(),
                sha256_hex(b"{}").unwrap(),
                sha256_hex(b"cad2").unwrap(),
                sha256_hex(b"{}").unwrap(),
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
    fn fsverity_is_optional_and_strictly_formed() {
        let manifest = |extra: &str| {
            format!(
                r#"{{"format_version": 1, "model_id": "m1", "accelerator": "apple-h13",
"mel_frames": 16, "encoder_anec": "a", "decoder_cad2": "a", "tokenizer_json": "a",
"files": [{{"path": "a", "sha256": "{}", "size": 4{extra}}}]}}"#,
                sha256_hex(b"anec").unwrap()
            )
        };
        let parsed = |extra: &str| {
            parse_manifest(manifest(extra).as_bytes(), "m1").map(|m| m.files[0].fsverity)
        };
        let field = |v: &str| format!(r#", "fsverity": "{v}""#);
        let good = "0a".repeat(32);
        assert_eq!(parsed(""), Ok(None));
        assert_eq!(parsed(&field(&good)), Ok(Some([0x0a; 32])));
        for bad in [&good[1..], &format!("{good}0"), &good.to_uppercase(), &"zz".repeat(32)] {
            assert_eq!(
                parsed(&field(bad)),
                Err(ModelError::Invalid("manifest_hash")),
                "{bad}"
            );
        }
        assert_eq!(
            parsed(r#", "fsverity": null"#),
            Err(ModelError::Invalid("manifest_hash"))
        );
        assert_eq!(
            parsed(&field(&good).repeat(2)),
            Err(ModelError::Invalid("manifest_json"))
        );
    }

    /// `FS_IOC_ENABLE_VERITY` with SHA-256, 4096-byte blocks, no salt. `false` where it
    /// is refused, as by a file system with no fs-verity.
    #[cfg(target_os = "linux")]
    fn enable_verity(path: &Path) -> bool {
        use std::os::fd::AsRawFd;
        // struct fsverity_enable_arg: 128 bytes; version 1, algorithm 1, block size 4096.
        let mut arg = [0u64; 16];
        arg[0] = 1 | (1 << 32);
        arg[1] = 4096;
        let file = fs::File::open(path).unwrap();
        // SAFETY: `arg` is the 128 bytes that the request names.
        unsafe { libc::ioctl(file.as_raw_fd(), 0x4080_6685_u32 as _, arg.as_ptr()) == 0 }
    }

    /// The digest of a file of at most one block, computed as the signing side does.
    #[cfg(target_os = "linux")]
    fn verity_digest(data: &[u8]) -> [u8; 32] {
        assert!(data.len() <= 4096);
        let mut block = data.to_vec();
        block.resize(4096, 0);
        let mut descriptor = [0u8; 256];
        descriptor[..3].copy_from_slice(&[1, 1, 12]);
        descriptor[8..16].copy_from_slice(&(data.len() as u64).to_le_bytes());
        descriptor[16..48].copy_from_slice(&sha256(&block).unwrap());
        sha256(&descriptor).unwrap()
    }

    /// Needs a file system with fs-verity under the temporary folder; set
    /// `ROUGE_TEST_VERITY=required` to fail instead of leaving it out.
    #[test]
    #[cfg(target_os = "linux")]
    fn a_file_with_verity_is_checked_by_its_digest_and_never_hashed_instead() {
        let base = std::env::temp_dir().join(format!("rouge-dictation-verity-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(&base).unwrap();
        fs::write(base.join("verity"), b"model bytes").unwrap();
        fs::write(base.join("plain"), b"model bytes").unwrap();
        if !enable_verity(&base.join("verity")) {
            assert_ne!(
                std::env::var("ROUGE_TEST_VERITY").as_deref(),
                Ok("required"),
                "no fs-verity here"
            );
            crate::log!("left out: no fs-verity on the file system of {}", base.display());
            let _ = fs::remove_dir_all(&base);
            return;
        }
        let dir = open_dir_root(&base).unwrap();
        let right = verity_digest(b"model bytes");
        let hash = sha256(b"model bytes").unwrap();
        let read = |name: &str, sha: [u8; 32], fsverity: Option<[u8; 32]>| {
            let mut manifest = parse_manifest(
                format!(
                    r#"{{"format_version": 1, "model_id": "m1", "accelerator": "apple-h13",
"mel_frames": 16, "encoder_anec": "{name}", "decoder_cad2": "{name}", "tokenizer_json": "{name}",
"files": [{{"path": "{name}", "sha256": "{}", "size": 11}}]}}"#,
                    sha256_hex(b"model bytes").unwrap()
                )
                .as_bytes(),
                "m1",
            )
            .unwrap();
            manifest.files[0].sha256 = sha;
            manifest.files[0].fsverity = fsverity;
            open_and_verify_model_file(dir.as_fd(), &manifest, name)
        };
        let mismatch = Err(ModelError::Invalid("hash_mismatch"));
        let ok = Ok(b"model bytes".to_vec());
        // Both sides: the digest decides, and the file is not hashed.
        assert_eq!(read("verity", [0; 32], Some(right)), ok);
        // A wrong digest is refused although the SHA-256 is right.
        assert_eq!(read("verity", hash, Some([0; 32])), mismatch);
        // Without one of the two the whole file is hashed.
        assert_eq!(read("verity", hash, None), ok);
        assert_eq!(read("verity", [0; 32], None), mismatch);
        assert_eq!(read("plain", hash, Some([0; 32])), ok);
        assert_eq!(read("plain", [0; 32], Some(right)), mismatch);
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn a_folder_with_more_names_than_allowed_is_refused_and_lists_nothing() {
        let base = std::env::temp_dir().join(format!("rouge-dictation-most-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        let (root, keys_dir) = (base.join("models"), base.join("keys"));
        fs::create_dir_all(root.join("m1")).unwrap();
        fs::create_dir_all(&keys_dir).unwrap();
        let key = TestKey::new();
        fs::write(keys_dir.join("k.pub"), key.key_file()).unwrap();
        let manifest = format!(
            r#"{{"format_version": 1, "model_id": "m1", "accelerator": "apple-h13",
"mel_frames": 16, "encoder_anec": "a", "decoder_cad2": "a", "tokenizer_json": "a",
"files": [{{"path": "a", "sha256": "{}", "size": 4}}]}}"#,
            sha256_hex(b"anec").unwrap()
        );
        fs::write(root.join("m1/a"), b"anec").unwrap();
        let sig = key.signature_file(b"rouge/model-manifest/v1", manifest.as_bytes());
        fs::write(root.join("m1/manifest.sig"), sig).unwrap();
        fs::write(root.join("m1/manifest.json"), manifest).unwrap();
        for i in 1..MAX_MODELS {
            fs::write(root.join(format!("x{i}")), b"").unwrap();
        }
        let listed = list_verified_models(&root, &keys_dir);
        assert_eq!(listed.iter().map(|m| &m.model_id).collect::<Vec<_>>(), ["m1"]);
        fs::write(root.join("one-more"), b"").unwrap();
        assert!(list_verified_models(&root, &keys_dir).is_empty());
        let _ = fs::remove_dir_all(&base);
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
        let first = read_dir_names_from_fd(dir_fd.as_fd(), true, 64).unwrap();
        let second = read_dir_names_from_fd(dir_fd.as_fd(), true, 64).unwrap();
        assert_eq!(first, vec!["a.txt".to_string(), "b.txt".to_string()]);
        assert_eq!(second, first);

        #[cfg(target_os = "linux")]
        {
            use std::ffi::OsStr;
            use std::os::unix::ffi::OsStrExt;
            fs::write(base.join(OsStr::from_bytes(b"bad_\xff.txt")), b"x").unwrap();
            let err = read_dir_names_from_fd(dir_fd.as_fd(), true, 64).unwrap_err();
            assert_eq!(err.kind(), io::ErrorKind::InvalidData);
            let non_strict = read_dir_names_from_fd(dir_fd.as_fd(), false, 64).unwrap();
            assert_eq!(non_strict, vec!["a.txt".to_string(), "b.txt".to_string()]);
        }

        let _ = fs::remove_dir_all(&base);
    }
}
