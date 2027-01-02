// SPDX-License-Identifier: GPL-3.0-only
//! Comprehensive DT1-DT9 unit and integration test suite for `rouge-dictation`.

use rouge_dictation::backends::apple_ane::anec::{
    ANEC_HEADER_SIZE, ANEC_MAGIC, ANEC_VERSION, BAR_ROLE_INPUT, BAR_ROLE_OUTPUT,
};
use rouge_dictation::crypto::{self, sha256_hex};
use rouge_dictation::decoder::{CAD2_MAGIC, CAD2_VERSION};
use rouge_dictation::ipc::{
    parse_json_object, read_varlink_with_fds, send_varlink_with_fds, MAX_SAMPLE_COUNT, MESSAGE_MAX,
};
use rouge_dictation::math::f32_to_f16;
use rouge_dictation::models::{
    list_verified_models, load_pinned_keys, open_model_dir, verify_and_load_model_from_dir_fd,
    ModelError,
};
use rouge_dictation::policy::{CallerKind, VerifiedCaller};
use rouge_dictation::screen::AtScreen;
use rouge_dictation::signed::parse_key_file;
use rouge_dictation::{DictationService, ScreenLookup, ServiceConfig};

use std::fs::{self, File};
use std::io::Write;
use std::os::fd::{AsFd, AsRawFd, FromRawFd, OwnedFd};
use std::os::unix::fs::symlink;
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

static TEST_SEQ: AtomicU64 = AtomicU64::new(0);

fn temp_dir(tag: &str) -> PathBuf {
    let n = TEST_SEQ.fetch_add(1, Ordering::Relaxed);
    let p = std::env::temp_dir().join(format!(
        "rouge-dictation-it-{}-{}-{}",
        tag,
        std::process::id(),
        n
    ));
    let _ = fs::remove_dir_all(&p);
    fs::create_dir_all(&p).unwrap();
    p
}

#[path = "../src/test_signing.rs"]
mod test_signing;
use test_signing::TestKey;

fn minimal_anec() -> Vec<u8> {
    let total = ANEC_HEADER_SIZE + 64;
    let mut buf = vec![0u8; total];
    buf[0..4].copy_from_slice(&ANEC_MAGIC);
    buf[4..8].copy_from_slice(&ANEC_VERSION.to_le_bytes());
    buf[8..16].copy_from_slice(&(total as u64).to_le_bytes());
    buf[16..20].copy_from_slice(&16u32.to_le_bytes());
    buf[20..24].copy_from_slice(&1u32.to_le_bytes());
    buf[24..32].copy_from_slice(&32u64.to_le_bytes());
    buf[32..40].copy_from_slice(&32u64.to_le_bytes());
    buf[40..44].copy_from_slice(&1u32.to_le_bytes()); // src_count
    buf[44..48].copy_from_slice(&1u32.to_le_bytes()); // dst_count

    let in_bytes: u32 = 16 * 128 * 2;
    let out_bytes: u32 = 2 * 4 * 2;
    buf[0x30 + 4 * 4..0x30 + 5 * 4].copy_from_slice(&in_bytes.to_le_bytes());
    buf[0x30 + 5 * 4..0x30 + 6 * 4].copy_from_slice(&out_bytes.to_le_bytes());

    let write_nchw = |buf: &mut [u8], slot: usize, dims: [u64; 6]| {
        for (j, val) in dims.iter().enumerate() {
            let off = 0xb0 + (slot * 6 + j) * 8;
            buf[off..off + 8].copy_from_slice(&val.to_le_bytes());
        }
    };
    write_nchw(&mut buf, 4, [1, 1, 16, 128, 16 * 256, 256]);
    write_nchw(&mut buf, 5, [1, 1, 2, 4, 16, 8]);

    buf[0x6b0 + 4] = BAR_ROLE_INPUT;
    buf[0x6b0 + 5] = BAR_ROLE_OUTPUT;
    buf
}

fn minimal_cad2() -> Vec<u8> {
    let (vocab, hidden, enc_dim) = (12usize, 4usize, 4usize);
    let mut out = Vec::new();
    out.extend_from_slice(&CAD2_MAGIC);
    out.extend_from_slice(&CAD2_VERSION.to_le_bytes());
    out.extend_from_slice(&1u32.to_le_bytes());
    out.extend_from_slice(&(vocab as u32).to_le_bytes());
    out.extend_from_slice(&(hidden as u32).to_le_bytes());
    out.extend_from_slice(&(enc_dim as u32).to_le_bytes());
    out.extend_from_slice(&1u32.to_le_bytes());
    out.extend_from_slice(&1u32.to_le_bytes());
    out.extend_from_slice(&(hidden as u32).to_le_bytes());
    out.extend_from_slice(&(hidden as u32).to_le_bytes());
    out.extend_from_slice(&[0u8; 24]);
    for _ in 0..(vocab * hidden) {
        out.extend_from_slice(&f32_to_f16(0.1).to_le_bytes());
    }
    for _ in 0..hidden {
        out.extend_from_slice(&1.0f32.to_le_bytes());
    }
    for _ in 0..(7 * hidden) {
        out.extend_from_slice(&1.0f32.to_le_bytes());
    }
    for _ in 0..(2 * hidden * enc_dim + 9 * hidden * hidden) {
        out.extend_from_slice(&f32_to_f16(0.01).to_le_bytes());
    }
    out
}

fn minimal_tokenizer() -> Vec<u8> {
    br#"{
  "added_tokens": [
    {"id": 3, "content": "<|endoftext|>", "special": true},
    {"id": 4, "content": "<|startoftranscript|>", "special": true},
    {"id": 5, "content": "<|pnc|>", "special": true},
    {"id": 6, "content": "<|en|>", "special": true},
    {"id": 7, "content": "<|startofcontext|>", "special": true},
    {"id": 8, "content": "<|verbatim|>", "special": true}
  ],
  "model": { "vocab": { "\u2581": 9, "\u2581hello": 10 } }
}"#
    .to_vec()
}

fn create_signed_model(models_root: &Path, keys_dir: &Path, model_id: &str, key: &TestKey) {
    let mdir = models_root.join(model_id);
    fs::create_dir_all(&mdir).unwrap();
    fs::create_dir_all(keys_dir).unwrap();
    fs::write(keys_dir.join("rouge-test.pub"), key.key_file()).unwrap();

    let anec = minimal_anec();
    let cad2 = minimal_cad2();
    let tok = minimal_tokenizer();
    fs::write(mdir.join("encoder.anec"), &anec).unwrap();
    fs::write(mdir.join("decoder.cad2"), &cad2).unwrap();
    fs::write(mdir.join("tokenizer.json"), &tok).unwrap();

    let manifest = format!(
        r#"{{
  "format_version": 1,
  "model_id": "{model_id}",
  "accelerator": "apple-h13",
  "mel_frames": 16,
  "encoder_anec": "encoder.anec",
  "decoder_cad2": "decoder.cad2",
  "tokenizer_json": "tokenizer.json",
  "files": [
    {{"path": "encoder.anec", "sha256": "{}", "size": {}}},
    {{"path": "decoder.cad2", "sha256": "{}", "size": {}}},
    {{"path": "tokenizer.json", "sha256": "{}", "size": {}}}
  ]
}}"#,
        sha256_hex(&anec).unwrap(),
        anec.len(),
        sha256_hex(&cad2).unwrap(),
        cad2.len(),
        sha256_hex(&tok).unwrap(),
        tok.len()
    );
    let sig = key.signature_file(b"rouge/model-manifest/v1", manifest.as_bytes());
    fs::write(mdir.join("manifest.json"), manifest.as_bytes()).unwrap();
    fs::write(mdir.join("manifest.sig"), sig).unwrap();
}

fn call_service(
    svc: &Arc<DictationService>,
    caller: VerifiedCaller,
    req_json: &str,
    fds: &[std::os::fd::BorrowedFd<'_>],
) -> String {
    let (client, server) = UnixStream::pair().unwrap();
    let svc_c = svc.clone();
    let t = thread::spawn(move || svc_c.handle_connection(server, caller));
    // Early server refusal (e.g. NotAllowed) writes the error frame and closes
    // its end before reading the request, so the client write can legitimately
    // observe EPIPE/ECONNRESET while the refusal frame awaits in the recv buffer.
    match send_varlink_with_fds(&client, req_json.as_bytes(), fds) {
        Ok(()) => {}
        Err(e)
            if matches!(
                e.kind(),
                std::io::ErrorKind::BrokenPipe | std::io::ErrorKind::ConnectionReset
            ) => {}
        Err(e) => panic!("send_varlink_with_fds failed: {e}"),
    }
    let (raw, _rfds) = read_varlink_with_fds(&client, MESSAGE_MAX, Duration::from_secs(10)).unwrap();
    t.join().unwrap();
    String::from_utf8(raw).unwrap()
}

fn user_caller() -> VerifiedCaller {
    VerifiedCaller {
        uid: 1000,
        kind: CallerKind::UserUnsandboxed,
    }
}

fn write_pcm_file(dir: &Path, name: &str, samples: usize) -> File {
    let p = dir.join(name);
    let mut data = Vec::with_capacity(samples * 2);
    for i in 0..samples {
        let s = ((i as f32 * 0.05).sin() * 8000.0) as i16;
        data.extend_from_slice(&s.to_le_bytes());
    }
    fs::write(&p, &data).unwrap();
    File::open(&p).unwrap()
}

// ============================================================================
// DT1: GetStatus works without accelerator present (available=false)
// ============================================================================
#[test]
fn dt1_get_status_without_accelerator_and_with_verified_models() {
    let base = temp_dir("dt1");
    let models_root = base.join("models");
    let keys_dir = base.join("keys");
    fs::create_dir_all(&models_root).unwrap();
    fs::create_dir_all(&keys_dir).unwrap();

    let svc = Arc::new(DictationService::new(ServiceConfig {
        models_root: models_root.clone(),
        keys_dir: keys_dir.clone(),
        profiles_root: base.join("profiles"),
        accel_device: None,
        screen_lookup: ScreenLookup::Fixed(Some(AtScreen {
            uid: 1000,
            class: "user".into(),
        })),
        job_timeout: Duration::from_secs(5),
        worker_exe: Some(PathBuf::from(env!("CARGO_BIN_EXE_rouge-dictation"))),
    }));

    let resp = call_service(
        &svc,
        user_caller(),
        r#"{"method":"com.rougeos.Dictation.GetStatus","parameters":{}}"#,
        &[],
    );
    let v = parse_json_object(resp.as_bytes()).unwrap();
    let params = v.get("parameters").unwrap();
    assert!(!params.get_bool("available").unwrap());
    assert_eq!(params.get_str("accelerator").unwrap(), "none");
    assert!(params.get_array("models").unwrap().is_empty());

    // Without an accelerator no installed model can be called, so none is listed.
    create_signed_model(&models_root, &keys_dir, "cohere-nano-v1", &TestKey::new());
    fs::create_dir_all(models_root.join("unsigned-model")).unwrap();
    fs::write(models_root.join("unsigned-model/manifest.json"), b"{}").unwrap();

    let resp2 = call_service(
        &svc,
        user_caller(),
        r#"{"method":"com.rougeos.Dictation.GetStatus"}"#,
        &[],
    );
    let v2 = parse_json_object(resp2.as_bytes()).unwrap();
    assert!(v2.get("parameters").unwrap().get_array("models").unwrap().is_empty());
    // It is installed all the same; the unsigned one is not.
    let listed = list_verified_models(&models_root, &keys_dir);
    assert_eq!(listed.iter().map(|m| &m.model_id).collect::<Vec<_>>(), ["cohere-nano-v1"]);

    let _ = fs::remove_dir_all(&base);
}

// ============================================================================
// DT2: Invalid model_id & symlink escape refused (RESOLVE_NO_SYMLINKS|BENEATH)
// ============================================================================
#[test]
fn dt2_invalid_model_id_and_symlink_escape_refused() {
    let base = temp_dir("dt2");
    let models_root = base.join("models");
    let keys_dir = base.join("keys");
    let outside = base.join("outside");
    fs::create_dir_all(&models_root).unwrap();
    fs::create_dir_all(&outside).unwrap();

    let key = TestKey::new();
    create_signed_model(&models_root, &keys_dir, "good-model", &key);
    let svc = Arc::new(DictationService::new(ServiceConfig {
        models_root: models_root.clone(),
        keys_dir: keys_dir.clone(),
        profiles_root: base.join("profiles"),
        accel_device: None,
        screen_lookup: ScreenLookup::Fixed(Some(AtScreen {
            uid: 1000,
            class: "user".into(),
        })),
        job_timeout: Duration::from_secs(5),
        worker_exe: Some(PathBuf::from(env!("CARGO_BIN_EXE_rouge-dictation"))),
    }));

    let audio = write_pcm_file(&base, "a.pcm", 1600);
    for bad_id in [
        "../etc",
        "/etc/passwd",
        "good-model/sub",
        ".hidden",
        "..",
        ".",
        "BAD_UPPER",
        "",
        "has\u{0000}nul",
    ] {
        let req = format!(
            r#"{{"method":"com.rougeos.Dictation.Transcribe","parameters":{{"model_id":{},"language":"en","sample_rate":16000,"sample_count":1600}}}}"#,
            rouge_dictation::json::encode_string(bad_id)
        );
        let resp = call_service(&svc, user_caller(), &req, &[audio.as_fd()]);
        let v = parse_json_object(resp.as_bytes()).unwrap();
        let err = v.get_str("error").unwrap();
        assert!(
            err == "com.rougeos.Dictation.InvalidParameter"
                || err == "com.rougeos.Dictation.BadRequest",
            "bad_id={bad_id:?} got {resp}"
        );
    }

    // Symlinked model directory inside models_root MUST be refused.
    symlink(models_root.join("good-model"), models_root.join("sym-model")).unwrap();
    assert_eq!(
        open_model_dir(&models_root, "sym-model").unwrap_err(),
        ModelError::Invalid("unsafe_path")
    );
    let listed = list_verified_models(&models_root, &keys_dir);
    assert_eq!(listed.iter().map(|m| &m.model_id).collect::<Vec<_>>(), ["good-model"]);

    // Symlinked payload file inside an otherwise signed model dir MUST be refused.
    let target_file = outside.join("real.anec");
    fs::copy(models_root.join("good-model/encoder.anec"), &target_file).unwrap();
    fs::remove_file(models_root.join("good-model/encoder.anec")).unwrap();
    symlink(&target_file, models_root.join("good-model/encoder.anec")).unwrap();

    let dir_fd = open_model_dir(&models_root, "good-model").unwrap();
    let keys = load_pinned_keys(&keys_dir);
    assert_eq!(
        verify_and_load_model_from_dir_fd(dir_fd.as_fd(), "good-model", &keys).unwrap_err(),
        ModelError::Invalid("unsafe_path")
    );

    let _ = fs::remove_dir_all(&base);
}

// ============================================================================
// DT3: Unsigned / tampered manifest or tampered payload SHA-256 refused
// ============================================================================
#[test]
fn dt3_unsigned_or_tampered_manifest_and_payload_refused() {
    let base = temp_dir("dt3");
    let models_root = base.join("models");
    let keys_dir = base.join("keys");
    let key = TestKey::new();
    create_signed_model(&models_root, &keys_dir, "m-ok", &key);
    let keys = load_pinned_keys(&keys_dir);

    // Control: unmodified signed bundle loads cleanly.
    let fd_ok = open_model_dir(&models_root, "m-ok").unwrap();
    assert!(verify_and_load_model_from_dir_fd(fd_ok.as_fd(), "m-ok", &keys).is_ok());

    // 1. Missing signature file
    create_signed_model(&models_root, &keys_dir, "m-nosig", &key);
    fs::remove_file(models_root.join("m-nosig/manifest.sig")).unwrap();
    let fd = open_model_dir(&models_root, "m-nosig").unwrap();
    assert_eq!(
        verify_and_load_model_from_dir_fd(fd.as_fd(), "m-nosig", &keys).unwrap_err(),
        ModelError::Invalid("missing_signature")
    );

    // 2. Tampered manifest byte
    create_signed_model(&models_root, &keys_dir, "m-badman", &key);
    let mut mb = fs::read(models_root.join("m-badman/manifest.json")).unwrap();
    mb.push(b' ');
    fs::write(models_root.join("m-badman/manifest.json"), &mb).unwrap();
    let fd = open_model_dir(&models_root, "m-badman").unwrap();
    assert_eq!(
        verify_and_load_model_from_dir_fd(fd.as_fd(), "m-badman", &keys).unwrap_err(),
        ModelError::Invalid("bad_signature")
    );

    // 3. Wrong pinned key
    let other = TestKey::new().key_file();
    let wrong_keys = vec![parse_key_file(other.as_bytes()).unwrap()];
    let fd = open_model_dir(&models_root, "m-ok").unwrap();
    assert_eq!(
        verify_and_load_model_from_dir_fd(fd.as_fd(), "m-ok", &wrong_keys).unwrap_err(),
        ModelError::Invalid("signature_key_unknown")
    );
    assert_eq!(
        verify_and_load_model_from_dir_fd(fd.as_fd(), "m-ok", &[]).unwrap_err(),
        ModelError::Invalid("no_keys")
    );

    // 4. Tampered .anec payload (same length, flipped byte -> SHA-256 mismatch)
    create_signed_model(&models_root, &keys_dir, "m-badanec", &key);
    let mut anec = fs::read(models_root.join("m-badanec/encoder.anec")).unwrap();
    anec[ANEC_HEADER_SIZE] ^= 0xff;
    fs::write(models_root.join("m-badanec/encoder.anec"), &anec).unwrap();
    let fd = open_model_dir(&models_root, "m-badanec").unwrap();
    assert_eq!(
        verify_and_load_model_from_dir_fd(fd.as_fd(), "m-badanec", &keys).unwrap_err(),
        ModelError::Invalid("hash_mismatch")
    );

    // 5. Tampered decoder payload
    create_signed_model(&models_root, &keys_dir, "m-baddec", &key);
    let mut dec = fs::read(models_root.join("m-baddec/decoder.cad2")).unwrap();
    dec[64] ^= 0x01;
    fs::write(models_root.join("m-baddec/decoder.cad2"), &dec).unwrap();
    let fd = open_model_dir(&models_root, "m-baddec").unwrap();
    assert_eq!(
        verify_and_load_model_from_dir_fd(fd.as_fd(), "m-baddec", &keys).unwrap_err(),
        ModelError::Invalid("hash_mismatch")
    );

    let _ = fs::remove_dir_all(&base);
}

// ============================================================================
// DT4: Oversized/zero audio, bad sample_rate, missing/extra/wrong-type FDs
// ============================================================================
#[test]
fn dt4_audio_limits_and_fd_validation_refusals() {
    let base = temp_dir("dt4");
    let models_root = base.join("models");
    let keys_dir = base.join("keys");
    create_signed_model(&models_root, &keys_dir, "m1", &TestKey::new());

    let svc = Arc::new(DictationService::new(ServiceConfig {
        models_root,
        keys_dir,
        profiles_root: base.join("profiles"),
        accel_device: None,
        screen_lookup: ScreenLookup::Fixed(Some(AtScreen {
            uid: 1000,
            class: "user".into(),
        })),
        job_timeout: Duration::from_secs(5),
        worker_exe: Some(PathBuf::from(env!("CARGO_BIN_EXE_rouge-dictation"))),
    }));

    let good_audio = write_pcm_file(&base, "good.pcm", 1600);
    let empty_audio = write_pcm_file(&base, "empty.pcm", 0);
    let big_audio = write_pcm_file(&base, "big.pcm", 2000);

    // 1. Oversized sample_count (> 960_000)
    let r = call_service(
        &svc,
        user_caller(),
        &format!(
            r#"{{"method":"com.rougeos.Dictation.Transcribe","parameters":{{"model_id":"m1","language":"en","sample_rate":16000,"sample_count":{}}}}}"#,
            MAX_SAMPLE_COUNT + 1
        ),
        &[good_audio.as_fd()],
    );
    assert!(r.contains("InvalidParameter") && r.contains("sample_count"), "{r}");

    // 2. Zero sample_count
    let r = call_service(
        &svc,
        user_caller(),
        r#"{"method":"com.rougeos.Dictation.Transcribe","parameters":{"model_id":"m1","language":"en","sample_rate":16000,"sample_count":0}}"#,
        &[empty_audio.as_fd()],
    );
    assert!(r.contains("InvalidParameter") && r.contains("sample_count"), "{r}");

    // 3. Invalid sample_rate (!= 16000)
    let r = call_service(
        &svc,
        user_caller(),
        r#"{"method":"com.rougeos.Dictation.Transcribe","parameters":{"model_id":"m1","language":"en","sample_rate":44100,"sample_count":1600}}"#,
        &[good_audio.as_fd()],
    );
    assert!(r.contains("InvalidParameter") && r.contains("sample_rate"), "{r}");

    // 4. Missing SCM_RIGHTS FD (0 FDs)
    let r = call_service(
        &svc,
        user_caller(),
        r#"{"method":"com.rougeos.Dictation.Transcribe","parameters":{"model_id":"m1","language":"en","sample_rate":16000,"sample_count":1600}}"#,
        &[],
    );
    assert!(r.contains("InvalidParameter") && r.contains("audio_fd_count"), "{r}");

    // 5. Extra SCM_RIGHTS FD (2 FDs): rejected immediately by frame FD cap as BadRequest
    let r = call_service(
        &svc,
        user_caller(),
        r#"{"method":"com.rougeos.Dictation.Transcribe","parameters":{"model_id":"m1","language":"en","sample_rate":16000,"sample_count":1600}}"#,
        &[good_audio.as_fd(), good_audio.as_fd()],
    );
    assert!(r.contains("com.rougeos.Dictation.BadRequest"), "{r}");

    // 6. Unexpected FD attached to GetStatus
    let r = call_service(
        &svc,
        user_caller(),
        r#"{"method":"com.rougeos.Dictation.GetStatus","parameters":{}}"#,
        &[good_audio.as_fd()],
    );
    assert!(r.contains("InvalidParameter") && r.contains("unexpected_fd"), "{r}");

    // 7. Non-S_ISREG/S_ISFIFO FD: Unix socket FD refused
    let (sock_a, _sock_b) = UnixStream::pair().unwrap();
    let r = call_service(
        &svc,
        user_caller(),
        r#"{"method":"com.rougeos.Dictation.Transcribe","parameters":{"model_id":"m1","language":"en","sample_rate":16000,"sample_count":1600}}"#,
        &[sock_a.as_fd()],
    );
    assert!(r.contains("InvalidParameter") && r.contains("audio_fd_type"), "{r}");

    // 8. Non-S_ISREG/S_ISFIFO FD: directory FD refused
    let dir_file = File::open(&base).unwrap();
    let r = call_service(
        &svc,
        user_caller(),
        r#"{"method":"com.rougeos.Dictation.Transcribe","parameters":{"model_id":"m1","language":"en","sample_rate":16000,"sample_count":1600}}"#,
        &[dir_file.as_fd()],
    );
    assert!(r.contains("InvalidParameter") && r.contains("audio_fd_type"), "{r}");

    // 9. Regular file larger than declared sample_count * 2 refused
    let r = call_service(
        &svc,
        user_caller(),
        r#"{"method":"com.rougeos.Dictation.Transcribe","parameters":{"model_id":"m1","language":"en","sample_rate":16000,"sample_count":1600}}"#,
        &[big_audio.as_fd()],
    );
    assert!(r.contains("InvalidParameter") && r.contains("audio_oversized"), "{r}");

    // 10. Regular file empty refused
    let r = call_service(
        &svc,
        user_caller(),
        r#"{"method":"com.rougeos.Dictation.Transcribe","parameters":{"model_id":"m1","language":"en","sample_rate":16000,"sample_count":1600}}"#,
        &[empty_audio.as_fd()],
    );
    assert!(r.contains("InvalidParameter") && r.contains("audio_empty"), "{r}");

    let _ = fs::remove_dir_all(&base);
}

// ============================================================================
// DT5: Caller verification refuses Flatpak & non-root system units
// ============================================================================
#[test]
fn dt5_caller_policy_refuses_flatpak_and_system_units() {
    let base = temp_dir("dt5");
    let active_ann = AtScreen {
        uid: 1000,
        class: "user".into(),
    };
    let svc = Arc::new(DictationService::new(ServiceConfig {
        models_root: base.join("models"),
        keys_dir: base.join("keys"),
        profiles_root: base.join("profiles"),
        accel_device: None,
        screen_lookup: ScreenLookup::Fixed(Some(active_ann.clone())),
        job_timeout: Duration::from_secs(5),
        worker_exe: Some(PathBuf::from(env!("CARGO_BIN_EXE_rouge-dictation"))),
    }));

    let refused_callers = [
        VerifiedCaller {
            uid: 1000,
            kind: CallerKind::Flatpak {
                app_id: "org.example.Untrusted".into(),
            },
        },
        VerifiedCaller {
            uid: 1000,
            kind: CallerKind::Flatpak {
                app_id: "com.rougeos.Notes".into(),
            },
        },
        VerifiedCaller {
            uid: 853,
            kind: CallerKind::SystemUnit {
                unit: "rouge-audio-dsp.service".into(),
            },
        },
        // Second signed-in person (bob, uid 1001) while ann (uid 1000) is active on seat0.
        VerifiedCaller {
            uid: 1001,
            kind: CallerKind::UserUnsandboxed,
        },
    ];

    for caller in refused_callers {
        assert!(!caller.is_authorized(Some(&active_ann)));
        let resp = call_service(
            &svc,
            caller,
            r#"{"method":"com.rougeos.Dictation.GetStatus","parameters":{}}"#,
            &[],
        );
        let v = parse_json_object(resp.as_bytes()).unwrap();
        assert_eq!(v.get_str("error").unwrap(), "com.rougeos.Dictation.NotAllowed");
    }

    // Positive control: Root and active person on seat0 succeed on the same service.
    for allowed in [
        VerifiedCaller {
            uid: 0,
            kind: CallerKind::Root,
        },
        user_caller(),
    ] {
        assert!(allowed.is_authorized(Some(&active_ann)));
        let resp = call_service(
            &svc,
            allowed,
            r#"{"method":"com.rougeos.Dictation.GetStatus","parameters":{}}"#,
            &[],
        );
        let v = parse_json_object(resp.as_bytes()).unwrap();
        assert!(v.get("parameters").is_ok(), "{resp}");
    }

    // Fail closed when no active seat0 session can be determined:
    // user caller is refused, root still succeeds.
    let svc_no_seat = Arc::new(DictationService::new(ServiceConfig {
        models_root: base.join("models"),
        keys_dir: base.join("keys"),
        profiles_root: base.join("profiles"),
        accel_device: None,
        screen_lookup: ScreenLookup::Fixed(None),
        job_timeout: Duration::from_secs(5),
        worker_exe: Some(PathBuf::from(env!("CARGO_BIN_EXE_rouge-dictation"))),
    }));
    let resp_user_noseat = call_service(
        &svc_no_seat,
        user_caller(),
        r#"{"method":"com.rougeos.Dictation.GetStatus","parameters":{}}"#,
        &[],
    );
    assert_eq!(
        parse_json_object(resp_user_noseat.as_bytes())
            .unwrap()
            .get_str("error")
            .unwrap(),
        "com.rougeos.Dictation.NotAllowed"
    );
    let resp_root_noseat = call_service(
        &svc_no_seat,
        VerifiedCaller {
            uid: 0,
            kind: CallerKind::Root,
        },
        r#"{"method":"com.rougeos.Dictation.GetStatus","parameters":{}}"#,
        &[],
    );
    assert!(
        parse_json_object(resp_root_noseat.as_bytes())
            .unwrap()
            .get("parameters")
            .is_ok(),
        "{resp_root_noseat}"
    );

    #[cfg(target_os = "linux")]
    {
        let fp = rouge_peer::caller_for_tests(
            "/user.slice/user-1000.slice/user@1000.service/app.slice/app-flatpak-org.example.App-123.scope",
            1000,
        )
        .unwrap();
        assert!(!VerifiedCaller::from(&fp).is_authorized(Some(&active_ann)));

        let sys = rouge_peer::caller_for_tests("/system.slice/rouge-audio-dsp.service", 853).unwrap();
        assert!(!VerifiedCaller::from(&sys).is_authorized(Some(&active_ann)));

        let usr = rouge_peer::caller_for_tests(
            "/user.slice/user-1000.slice/user@1000.service/session.slice/rouge-compositor.service",
            1000,
        )
        .unwrap();
        assert!(VerifiedCaller::from(&usr).is_authorized(Some(&active_ann)));
        assert!(!VerifiedCaller::from(&usr).is_authorized(None));

        let other_usr = rouge_peer::caller_for_tests(
            "/user.slice/user-1001.slice/user@1001.service/session.slice/rouge-compositor.service",
            1001,
        )
        .unwrap();
        assert!(!VerifiedCaller::from(&other_usr).is_authorized(Some(&active_ann)));

        let root = rouge_peer::caller_for_tests("/system.slice/sshd.service", 0).unwrap();
        assert!(VerifiedCaller::from(&root).is_authorized(None));
        assert!(VerifiedCaller::from(&root).is_authorized(Some(&active_ann)));
    }

    let _ = fs::remove_dir_all(&base);
}

// ============================================================================
// DT6: 1-shot worker subprocess exits cleanly and is SIGKILLed on timeout
// ============================================================================
#[test]
fn dt6_worker_timeout_sigkill_and_concurrency_busy() {
    let base = temp_dir("dt6");
    let models_root = base.join("models");
    let keys_dir = base.join("keys");
    create_signed_model(&models_root, &keys_dir, "m-slow", &TestKey::new());

    // A tiny shell wrapper that ignores args and sleeps for 10s to test SIGKILL on timeout.
    let sleeper = base.join("hang-worker.sh");
    fs::write(&sleeper, "#!/bin/sh\nsleep 10\n").unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&sleeper, fs::Permissions::from_mode(0o755)).unwrap();
    }

    let svc = Arc::new(DictationService::new(ServiceConfig {
        models_root,
        keys_dir,
        profiles_root: base.join("profiles"),
        accel_device: None,
        screen_lookup: ScreenLookup::Fixed(Some(AtScreen {
            uid: 1000,
            class: "user".into(),
        })),
        job_timeout: Duration::from_millis(250),
        worker_exe: Some(sleeper),
    }));

    let audio1 = write_pcm_file(&base, "a1.pcm", 1600);
    let audio2 = write_pcm_file(&base, "a2.pcm", 1600);

    let req = r#"{"method":"com.rougeos.Dictation.Transcribe","parameters":{"model_id":"m-slow","language":"en","sample_rate":16000,"sample_count":1600}}"#;

    // Launch job 1 and verify concurrent job 2 gets Busy immediately while job 1 times out cleanly.
    let svc1 = svc.clone();
    let t0 = Instant::now();
    let h1 = thread::spawn(move || call_service(&svc1, user_caller(), req, &[audio1.as_fd()]));
    thread::sleep(Duration::from_millis(60));
    let r2 = call_service(&svc, user_caller(), req, &[audio2.as_fd()]);
    let r1 = h1.join().unwrap();
    let elapsed = t0.elapsed();

    assert!(r1.contains("com.rougeos.Dictation.Timeout"), "expected Timeout, got {r1}");
    assert!(r2.contains("com.rougeos.Dictation.Busy"), "expected Busy, got {r2}");
    assert!(elapsed < Duration::from_secs(3), "timeout kill took too long: {elapsed:?}");

    let _ = fs::remove_dir_all(&base);
}

// ============================================================================
// DT7: Zero audio / transcript leakage into stdout or stderr
// ============================================================================
#[test]
fn dt7_zero_audio_or_transcript_leakage_to_logs() {
    let base = temp_dir("dt7");
    let models_root = base.join("models");
    let keys_dir = base.join("keys");
    create_signed_model(&models_root, &keys_dir, "m-priv", &TestKey::new());

    // Audio contains recognizable ASCII sentinel bytes inside PCM16 payload.
    let sentinel = b"SECRET_AUDIO_SENTINEL_9876543210";
    let mut pcm = Vec::with_capacity(1600 * 2);
    while pcm.len() < 1600 * 2 {
        let take = (1600 * 2 - pcm.len()).min(sentinel.len());
        pcm.extend_from_slice(&sentinel[..take]);
    }
    let audio_path = base.join("secret.pcm");
    fs::write(&audio_path, &pcm).unwrap();
    let audio_file = File::open(&audio_path).unwrap();
    let mdir_fd = open_model_dir(&models_root, "m-priv").unwrap();

    // Create result pipe and spawn real worker binary directly, capturing stdout + stderr.
    let mut pfds = [-1 as libc::c_int; 2];
    assert_eq!(unsafe { libc::pipe(pfds.as_mut_ptr()) }, 0);
    let read_end = unsafe { OwnedFd::from_raw_fd(pfds[0]) };
    let write_end = unsafe { OwnedFd::from_raw_fd(pfds[1]) };

    let a_raw = audio_file.as_raw_fd();
    let m_raw = mdir_fd.as_raw_fd();
    let w_raw = write_end.as_raw_fd();

    use std::os::unix::process::CommandExt;
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_rouge-dictation"));
    cmd.args([
        "--worker",
        "--model-id",
        "m-priv",
        "--language",
        "en",
        "--sample-rate",
        "16000",
        "--sample-count",
        "1600",
        "--keys-dir",
        keys_dir.to_str().unwrap(),
        "--accel-device",
        "/nonexistent/accel0",
    ])
    .stdin(Stdio::null())
    .stdout(Stdio::piped())
    .stderr(Stdio::piped());

    unsafe {
        cmd.pre_exec(move || {
            let mut a = a_raw;
            let mut m = m_raw;
            let mut w = w_raw;
            for fd in [&mut a, &mut m, &mut w] {
                if *fd >= 3 && *fd <= 5 {
                    let mv = libc::fcntl(*fd, libc::F_DUPFD_CLOEXEC, 6);
                    if mv < 0 {
                        return Err(std::io::Error::last_os_error());
                    }
                    *fd = mv;
                }
            }
            for (src, dst) in [(a, 3), (m, 4), (w, 5)] {
                if libc::dup2(src, dst) < 0 {
                    return Err(std::io::Error::last_os_error());
                }
                if libc::fcntl(dst, libc::F_SETFD, 0) < 0 {
                    return Err(std::io::Error::last_os_error());
                }
            }
            Ok(())
        });
    }

    let child = cmd.spawn().unwrap();
    drop(write_end);
    drop(audio_file);
    drop(mdir_fd);

    let output = child.wait_with_output().unwrap();
    drop(read_end);

    assert!(output.stdout.is_empty(), "worker must never write to stdout");
    let stderr_str = String::from_utf8_lossy(&output.stderr);
    assert!(
        !stderr_str.contains("SECRET_AUDIO_SENTINEL"),
        "audio leaked to stderr: {stderr_str}"
    );
    assert!(
        !stderr_str.contains("hello"),
        "transcript leaked to stderr: {stderr_str}"
    );

    let _ = fs::remove_dir_all(&base);
}

// ============================================================================
// DT8: Unit file, sysusers, udev, varlink & blacklist static assertions
// ============================================================================
#[test]
fn dt8_static_unit_sysusers_udev_and_hygiene_assertions() {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let repo_root = manifest_dir
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .parent()
        .unwrap();

    let service = fs::read_to_string(manifest_dir.join("units/rouge-dictation.service")).unwrap();
    for required in [
        "User=rouge-dictation",
        "Group=rouge-dictation",
        "SupplementaryGroups=rouge-accel",
        "CapabilityBoundingSet=",
        "NoNewPrivileges=yes",
        "ProtectSystem=strict",
        "ReadOnlyPaths=/run",
        "BindReadOnlyPaths=-/var/lib/rouge/machine/models/dictation:/var/lib/rouge/models/dictation",
        "ProtectHome=yes",
        "PrivateTmp=yes",
        "PrivateDevices=no",
        "DevicePolicy=closed",
        "DeviceAllow=char-accel rw",
        "PrivateNetwork=yes",
        "IPAddressDeny=any",
        "RestrictAddressFamilies=AF_UNIX",
        "ProtectKernelTunables=yes",
        "ProtectKernelModules=yes",
        "ProtectKernelLogs=yes",
        "ProtectControlGroups=yes",
        "ProcSubset=pid",
        "MemoryDenyWriteExecute=yes",
        "SystemCallArchitectures=native",
        "SystemCallFilter=@system-service",
        "SystemCallFilter=~@privileged @resources @aio",
        "SystemCallFilter=prlimit64",
        "LimitCORE=0",
        "MemorySwapMax=0",
        "MemoryMax=2G",
        "TasksMax=16",
    ] {
        assert!(service.contains(required), "service unit missing: {required}");
    }
    let active_lines: Vec<&str> = service
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#') && !l.starts_with(';'))
        .collect();
    for forbidden in [
        "ProtectProc=invisible",
        "DynamicUser=yes",
        "RestrictSUIDSGID=yes",
    ] {
        assert!(
            !active_lines.contains(&forbidden),
            "service unit must not enable: {forbidden}"
        );
    }

    let socket = fs::read_to_string(manifest_dir.join("units/rouge-dictation.socket")).unwrap();
    assert!(socket.contains("ListenStream=/run/rouge-dictation/socket"));
    assert!(socket.contains("FlushPending=yes"));
    assert!(socket.contains("TriggerLimitIntervalSec=0"));

    let sysusers = fs::read_to_string(manifest_dir.join("sysusers.conf")).unwrap();
    assert!(sysusers.contains("u rouge-dictation 863 "));

    let varlink = fs::read_to_string(manifest_dir.join("com.rougeos.Dictation.varlink")).unwrap();
    assert!(varlink.contains("SPDX-License-Identifier: MIT OR Apache-2.0"));
    assert!(varlink.contains("interface com.rougeos.Dictation"));

    // Repo-level checks when running inside the git repository (skipped in isolated bst stage).
    let accel_sysusers = repo_root.join("os/files/dictation-rights/sysusers/50-rouge-accel.conf");
    if accel_sysusers.is_file() {
        let s = fs::read_to_string(&accel_sysusers).unwrap();
        assert!(s.contains("g rouge-accel 846"));
        assert!(!s.lines().any(|l| l.trim_start().starts_with("m ")));
    }
    let udev = repo_root.join("os/files/variants/apple/udev/72-accel-rouge-apple.rules");
    if udev.is_file() {
        let u = fs::read_to_string(&udev).unwrap();
        assert!(u.contains(r#"SUBSYSTEM!="accel""#));
        assert!(u.contains(r#"SUBSYSTEMS=="platform""#));
        assert!(u.contains(r#"DRIVERS=="ane""#));
        assert!(u.contains(r#"OWNER:="root""#));
        assert!(u.contains(r#"GROUP:="rouge-accel""#));
        assert!(u.contains(r#"MODE:="0660""#));
        assert!(u.contains(r#"TAG-="uaccess""#));
        assert!(u.contains(r#"SYMLINK+="accel/apple-ane""#));
        let loads: Vec<&str> = u.lines().filter(|l| l.contains("modprobe")).collect();
        assert_eq!(
            loads,
            [r#"ACTION=="add", SUBSYSTEM=="platform", ENV{OF_COMPATIBLE_0}=="apple,t8103-ane", RUN+="/usr/bin/modprobe ane""#],
            "the driver is loaded on the plain M1 only"
        );
    }
    let modprobe = repo_root.join("os/files/variants/apple/modprobe.d/50-rouge-apple.conf");
    if modprobe.is_file() {
        let m = fs::read_to_string(&modprobe).unwrap();
        for name in ["ane", "ane_t6021"] {
            assert!(
                m.lines().any(|l| l.trim() == format!("blacklist {name}")),
                "{name} must not load by itself on a chip it was not tried on"
            );
        }
        assert!(
            m.lines().any(|l| l.trim() == "options ane stats=0"),
            "the driver's counters would show every user when somebody dictates"
        );
    }
}

// ============================================================================
// DT9: End-to-end real worker subprocess roundtrip (S_ISREG & S_IFIFO FDs)
// ============================================================================
#[test]
fn dt9_real_worker_subprocess_reg_and_fifo_roundtrip() {
    let base = temp_dir("dt9");
    let models_root = base.join("models");
    let keys_dir = base.join("keys");
    create_signed_model(&models_root, &keys_dir, "m-e2e", &TestKey::new());

    let svc = Arc::new(DictationService::new(ServiceConfig {
        models_root,
        keys_dir,
        profiles_root: base.join("profiles"),
        accel_device: None,
        screen_lookup: ScreenLookup::Fixed(Some(AtScreen {
            uid: 1000,
            class: "user".into(),
        })),
        job_timeout: Duration::from_secs(10),
        worker_exe: Some(PathBuf::from(env!("CARGO_BIN_EXE_rouge-dictation"))),
    }));

    let req = r#"{"method":"com.rougeos.Dictation.Transcribe","parameters":{"model_id":"m-e2e","language":"en","sample_rate":16000,"sample_count":1600}}"#;

    // Case A: Regular file FD (S_ISREG)
    let reg = write_pcm_file(&base, "e2e.pcm", 1600);
    let resp_reg = call_service(&svc, user_caller(), req, &[reg.as_fd()]);
    let v = parse_json_object(resp_reg.as_bytes()).unwrap();
    assert_eq!(
        v.get_str("error").unwrap(),
        "com.rougeos.Dictation.Unavailable",
        "expected clean Unavailable after full signed-model + mel verification, got {resp_reg}"
    );
    assert_eq!(
        v.get("parameters").unwrap().get_str("code").unwrap(),
        "no_accelerator"
    );

    // Case B: Pipe FD (S_IFIFO) streaming exact 3200 bytes
    let mut pfds = [-1 as libc::c_int; 2];
    assert_eq!(unsafe { libc::pipe(pfds.as_mut_ptr()) }, 0);
    let fifo_read = unsafe { OwnedFd::from_raw_fd(pfds[0]) };
    let mut fifo_write = unsafe { File::from_raw_fd(pfds[1]) };
    let writer = thread::spawn(move || {
        let mut pcm = Vec::with_capacity(1600 * 2);
        for i in 0..1600usize {
            let s = ((i as f32 * 0.08).sin() * 12000.0) as i16;
            pcm.extend_from_slice(&s.to_le_bytes());
        }
        fifo_write.write_all(&pcm).unwrap();
        drop(fifo_write);
    });

    let resp_fifo = call_service(&svc, user_caller(), req, &[fifo_read.as_fd()]);
    writer.join().unwrap();
    let v2 = parse_json_object(resp_fifo.as_bytes()).unwrap();
    assert_eq!(
        v2.get_str("error").unwrap(),
        "com.rougeos.Dictation.Unavailable",
        "FIFO case failed: {resp_fifo}"
    );
    assert_eq!(
        v2.get("parameters").unwrap().get_str("code").unwrap(),
        "no_accelerator"
    );

    // Case C: Pipe FD sending oversized audio (> 3200 bytes) rejected by worker!
    let mut pfds2 = [-1 as libc::c_int; 2];
    assert_eq!(unsafe { libc::pipe(pfds2.as_mut_ptr()) }, 0);
    let fifo_read2 = unsafe { OwnedFd::from_raw_fd(pfds2[0]) };
    let mut fifo_write2 = unsafe { File::from_raw_fd(pfds2[1]) };
    let writer2 = thread::spawn(move || {
        let _ = fifo_write2.write_all(&vec![0u8; 3201]);
        drop(fifo_write2);
    });
    let resp_over = call_service(&svc, user_caller(), req, &[fifo_read2.as_fd()]);
    writer2.join().unwrap();
    assert!(
        resp_over.contains("InvalidParameter") && resp_over.contains("audio_oversized"),
        "oversized FIFO should be refused: {resp_over}"
    );

    let _ = fs::remove_dir_all(&base);
}
