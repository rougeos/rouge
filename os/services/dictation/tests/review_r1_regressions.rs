// SPDX-License-Identifier: GPL-3.0-only
//! Red-before-fix regression tests for all Round 1 outside-review findings
//! (rev1-codex #1-#10, rev1-agy-p1 #1-#22, rev1-agy-p2 #1-#13).

use rouge_dictation::backends::apple_ane::anec::{
    pack_fp16_surface, parse_anec_header, unpack_fp16_surface, ANEC_HEADER_SIZE, ANEC_MAGIC,
    ANEC_VERSION, BAR_ROLE_INPUT, BAR_ROLE_OUTPUT,
};
use rouge_dictation::backends::apple_ane::uapi::{
    accelerator_matches_chip_family, DRM_ANE_CHIP_H13, DRM_ANE_CHIP_H14, DRM_ANE_CHIP_H16,
};
use rouge_dictation::crypto::sha256_hex;
use rouge_dictation::decoder::{DecoderModel, CAD2_MAGIC, CAD2_VERSION};
use rouge_dictation::ipc::{
    parse_json_object, peer_has_left, read_exact_audio_fd, read_varlink_with_fds, refusal_frame,
    send_varlink_with_fds, validate_audio_fd, MESSAGE_MAX,
};
use rouge_dictation::json;
use rouge_dictation::math::{f32_to_f16, linear_f16, rms_norm_inplace, rms_norm_vec, softmax_inplace};
use rouge_dictation::mel::extract_mel_features;
use rouge_dictation::models::{
    list_verified_models, load_pinned_keys, open_model_dir, verify_and_load_model_from_dir_fd,
};
use rouge_dictation::policy::{CallerKind, VerifiedCaller};
use rouge_dictation::screen::AtScreen;
use rouge_dictation::tokenizer::Tokenizer;
use rouge_dictation::worker::{parse_worker_result, spawn_worker_job, WorkerArgs, WorkerOutcome};
use rouge_dictation::{worker_error_reply, DictationService, ScreenLookup, ServiceConfig};

use std::ffi::CString;
use std::fs::{self, File, OpenOptions};
use std::io::{Seek, SeekFrom, Write};
use std::net::Shutdown;
use std::os::fd::{AsFd, AsRawFd, FromRawFd, OwnedFd};
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc;
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

static SEQ: AtomicU64 = AtomicU64::new(0);

fn temp_dir(tag: &str) -> PathBuf {
    let n = SEQ.fetch_add(1, Ordering::Relaxed);
    let p = std::env::temp_dir().join(format!(
        "rouge-dictation-r1-{}-{}-{}",
        tag,
        std::process::id(),
        n
    ));
    let _ = fs::remove_dir_all(&p);
    fs::create_dir_all(&p).unwrap();
    p
}

fn minimal_cad2_bytes(vocab: usize, hidden: usize, enc_dim: usize) -> Vec<u8> {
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

// ============================================================================
// codex #1 & agy P2 #11: No silent truncation of long recordings; non-finite dither guarded
// ============================================================================
#[test]
fn r1_codex1_mel_rejects_audio_exceeding_model_frames_and_nan_dither() {
    // 16000 samples = 1.0s -> 100 valid mel frames; model only supports 16 frames.
    let samples = vec![0.05f32; 16_000];
    let res = extract_mel_features(&samples, Some(16), 0.0);
    assert!(
        res.is_err(),
        "audio exceeding target_frames must be rejected, not silently truncated"
    );

    // Non-finite dither must be ignored rather than poisoning mel with NaN.
    let short = vec![0.05f32; 1600];
    let mel = extract_mel_features(&short, Some(16), f32::NAN).unwrap();
    assert!(
        mel.data.iter().all(|v| v.is_finite()),
        "NaN dither must not produce NaN mel features"
    );
}

// ============================================================================
// codex #2, #3 & agy P1 #7: Strict .anec header validation (roles, tiles, nchw, td/tsk)
// ============================================================================
#[test]
fn r1_codex2_codex3_anec_header_validates_slots_tiles_and_nchw() {
    let base_anec = || {
        let total = ANEC_HEADER_SIZE + 64;
        let mut buf = vec![0u8; total];
        buf[0..4].copy_from_slice(&ANEC_MAGIC);
        buf[4..8].copy_from_slice(&ANEC_VERSION.to_le_bytes());
        buf[8..16].copy_from_slice(&(total as u64).to_le_bytes());
        buf[16..20].copy_from_slice(&16u32.to_le_bytes()); // td_size
        buf[20..24].copy_from_slice(&1u32.to_le_bytes()); // td_count
        buf[24..32].copy_from_slice(&32u64.to_le_bytes()); // tsk_size
        buf[32..40].copy_from_slice(&32u64.to_le_bytes()); // krn_size
        buf[0x6b0 + 4] = BAR_ROLE_INPUT;
        buf[0x6b0 + 5] = BAR_ROLE_OUTPUT;
        buf
    };

    // tiles[4] == 0 and nchw[4] == [0;6] MUST be rejected by parse_anec_header!
    let zero_tiles = base_anec();
    assert!(
        parse_anec_header(&zero_tiles).is_err(),
        "anec with zero tile size / missing nchw on input/output slot must fail validation"
    );

    // Invalid bar_role value (99) MUST be rejected.
    let mut bad_role = base_anec();
    bad_role[0x6b0 + 6] = 99;
    assert!(
        parse_anec_header(&bad_role).is_err(),
        "invalid bar_role must fail parse_anec_header"
    );

    // Input role on slot < 3 MUST be rejected.
    let mut low_slot = base_anec();
    low_slot[0x6b0 + 1] = BAR_ROLE_INPUT;
    assert!(
        parse_anec_header(&low_slot).is_err(),
        "BAR_ROLE_INPUT on slot < 3 must fail parse_anec_header"
    );

    // td_count == 0 MUST be rejected early in parse_anec_header.
    let mut bad_td = base_anec();
    bad_td[20..24].copy_from_slice(&0u32.to_le_bytes());
    assert!(
        parse_anec_header(&bad_td).is_err(),
        "td_count=0 must fail parse_anec_header"
    );
}

// ============================================================================
// codex #4: GetStatus / list_verified_models must NOT advertise incomplete models
// ============================================================================
#[test]
fn r1_codex4_list_verified_models_rejects_incomplete_bundle() {
    let base = temp_dir("codex4");
    let models_root = base.join("models");
    let keys_dir = base.join("keys");
    let mdir = models_root.join("incomplete-model");
    fs::create_dir_all(&mdir).unwrap();
    fs::create_dir_all(&keys_dir).unwrap();

    // Reuse an existing valid key+signature pair via integration helper? Generate a real
    // RFC 8032 test vector pair? No, let's check using a self-contained Ed25519 sign or
    // check via existing test: actually we can check directly by building a minimal Ed25519
    // key + sig from RFC 8032? Even simpler: let's include a tiny 3-line check only for
    // verifying missing files once signed — wait, let's check if crypto::test_signing is pub.
    // It's cfg(test) inside lib crate, so let's test list_verified_models with a small
    // manifest signed with a tiny local helper in this test!
    let seed = [0x51u8; 32];
    let pk = mini_sign::pk(&seed);
    fs::write(keys_dir.join("k.pub"), pk).unwrap();

    let dummy = b"payload";
    let manifest = format!(
        r#"{{
  "format_version": 1,
  "model_id": "incomplete-model",
  "accelerator": "apple-h13",
  "mel_frames": 8,
  "encoder_anec": "encoder.anec",
  "decoder_cad2": "decoder.cad2",
  "tokenizer_json": "tokenizer.json",
  "files": [
    {{"path": "encoder.anec", "sha256": "{}", "size": {}}},
    {{"path": "decoder.cad2", "sha256": "{}", "size": {}}},
    {{"path": "tokenizer.json", "sha256": "{}", "size": {}}}
  ]
}}"#,
        sha256_hex(dummy),
        dummy.len(),
        sha256_hex(dummy),
        dummy.len(),
        sha256_hex(dummy),
        dummy.len()
    );
    let sig = mini_sign::sign(&seed, manifest.as_bytes());
    fs::write(mdir.join("manifest.json"), manifest.as_bytes()).unwrap();
    fs::write(mdir.join("manifest.sig"), sig).unwrap();
    // Intentionally DO NOT write encoder.anec, decoder.cad2, tokenizer.json!

    let listed = list_verified_models(&models_root, &keys_dir);
    assert!(
        listed.is_empty(),
        "incomplete model missing payload files must not be advertised: {listed:?}"
    );

    let _ = fs::remove_dir_all(&base);
}

// ============================================================================
// codex #6 & agy P1 #16: Varlink IDL sample count matches MIN_SAMPLE_COUNT=320
// ============================================================================
#[test]
fn r1_codex6_varlink_idl_matches_min_sample_count() {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let idl = fs::read_to_string(manifest_dir.join("com.rougeos.Dictation.varlink")).unwrap();
    assert!(
        idl.contains("320..=960000"),
        "varlink IDL must document 320..=960000 samples, got:\n{idl}"
    );
    assert!(
        !idl.contains("1..=960000"),
        "varlink IDL must not claim 1..=960000 samples"
    );
}

// ============================================================================
// codex #8 & agy P2 #10: Duplicate tokenizer IDs rejected; no hardcoded 0..=3 special IDs
// ============================================================================
#[test]
fn r1_codex8_agy_p2_10_tokenizer_duplicate_ids_and_no_hardcoded_specials() {
    let dup_json = br#"{
  "added_tokens": [
    {"id": 3, "content": "<|endoftext|>", "special": true}
  ],
  "model": {
    "vocab": {
      "alpha": 10,
      "beta": 10
    }
  }
}"#;
    assert!(
        Tokenizer::from_bytes(dup_json).is_err(),
        "conflicting duplicate tokenizer IDs must be rejected deterministically"
    );

    // Token ID 2 is NOT marked special: true — must not be silently forced into special_ids!
    let custom_eos = br#"{
  "added_tokens": [
    {"id": 42, "content": "<|endoftext|>", "special": true}
  ],
  "model": {
    "vocab": {
      "hello": 2,
      "<|endoftext|>": 42
    }
  }
}"#;
    let tok = Tokenizer::from_bytes(custom_eos).unwrap();
    assert!(
        !tok.special_ids.contains(&2),
        "token id 2 must not be unconditionally forced into special_ids"
    );
    assert_eq!(tok.decode(&[2], true), "hello");
}

// ============================================================================
// codex #9 & agy P2 #8: FP16 subnormal sticky-bit rounding (0x3300_0001 -> 0x0001)
// ============================================================================
#[test]
fn r1_codex9_agy_p2_8_fp16_subnormal_sticky_rounding() {
    let v = f32::from_bits(0x3300_0001);
    assert_eq!(
        f32_to_f16(v),
        0x0001,
        "f32_to_f16(0x3300_0001) must round up to 0x0001 via sticky bit"
    );
    // Exact midpoint with even LSB (0x0000) still rounds to even (0x0000):
    assert_eq!(f32_to_f16(f32::from_bits(0x3300_0000)), 0x0000);
}

// ============================================================================
// codex #10 & agy P2 #9: Decoder rejects NaN logits instead of returning token 0
// ============================================================================
#[test]
fn r1_agy_p2_9_decoder_rejects_nan_logits() {
    let cad2 = minimal_cad2_bytes(12, 4, 4);
    let model = DecoderModel::from_packed_bytes(&cad2).unwrap();
    let nan_enc = vec![f32::NAN; 2 * 4];
    let res = model.greedy_decode(&nan_enc, 2, &[4, 5], 4, 1);
    assert!(
        res.is_err(),
        "greedy_decode must reject all-NaN logits instead of emitting token 0: {res:?}"
    );
}

// ============================================================================
// agy P1 #1: Bounded total SCM_RIGHTS FDs across entire Varlink frame (<= 1)
// ============================================================================
#[test]
fn r1_agy_p1_1_scm_rights_total_fd_cap_across_chunks() {
    let (client, server) = UnixStream::pair().unwrap();
    let tmp = temp_dir("p1-1");
    let f = File::create(tmp.join("f")).unwrap();

    // Send 4 chunks each carrying 1 FD (total 4 FDs in one Varlink frame before NUL).
    let sender = thread::spawn(move || {
        for _ in 0..4 {
            let chunk = [b' '];
            let mut iov = libc::iovec {
                iov_base: chunk.as_ptr() as *mut libc::c_void,
                iov_len: 1,
            };
            let fd_val: libc::c_int = f.as_raw_fd();
            let space = unsafe { libc::CMSG_SPACE(std::mem::size_of::<libc::c_int>() as u32) } as usize;
            let mut ctrl = vec![0u64; space.div_ceil(8)];
            let mut hdr: libc::msghdr = unsafe { std::mem::zeroed() };
            hdr.msg_iov = &mut iov;
            hdr.msg_iovlen = 1;
            hdr.msg_control = ctrl.as_mut_ptr().cast();
            hdr.msg_controllen = space as _;
            unsafe {
                let cmsg = libc::CMSG_FIRSTHDR(&hdr);
                (*cmsg).cmsg_level = libc::SOL_SOCKET;
                (*cmsg).cmsg_type = libc::SCM_RIGHTS;
                (*cmsg).cmsg_len = libc::CMSG_LEN(std::mem::size_of::<libc::c_int>() as u32) as _;
                libc::CMSG_DATA(cmsg)
                    .cast::<libc::c_int>()
                    .write_unaligned(fd_val);
                let _ = libc::sendmsg(client.as_raw_fd(), &hdr, 0);
            }
        }
        let _ = send_varlink_with_fds(&client, b"{}", &[]);
    });

    let res = read_varlink_with_fds(&server, MESSAGE_MAX, Duration::from_secs(2));
    sender.join().unwrap();
    assert!(
        res.is_err(),
        "frame with >1 total SCM_RIGHTS FDs across chunks must be rejected: {res:?}"
    );
    let _ = fs::remove_dir_all(&tmp);
}

// ============================================================================
// agy P1 #2: FIFO in keys_dir or models_root must never block openat_beneath
// ============================================================================
#[test]
fn r1_agy_p1_2_fifo_in_keys_dir_does_not_hang() {
    let base = temp_dir("p1-2");
    let keys_dir = base.join("keys");
    fs::create_dir_all(&keys_dir).unwrap();
    let fifo_path = keys_dir.join("hang.pub");
    let cpath = CString::new(fifo_path.to_str().unwrap()).unwrap();
    assert_eq!(unsafe { libc::mkfifo(cpath.as_ptr(), 0o600) }, 0);

    let (tx, rx) = mpsc::channel();
    let keys_clone = keys_dir.clone();
    thread::spawn(move || {
        let keys = load_pinned_keys(&keys_clone);
        let _ = tx.send(keys);
    });

    let res = rx.recv_timeout(Duration::from_millis(500));
    // Unblock hung thread if test failed so process can exit cleanly.
    if res.is_err() {
        let _ = OpenOptions::new().write(true).open(&fifo_path);
    }
    let _ = fs::remove_dir_all(&base);
    assert!(
        res.is_ok(),
        "load_pinned_keys hung on FIFO in keys_dir (missing O_NONBLOCK in openat_beneath)"
    );
}

// ============================================================================
// agy P1 #3: spawn_worker_job must preserve Rust exec-error pipe on exec failure
// ============================================================================
#[test]
fn r1_agy_p1_3_spawn_error_reports_worker_spawn_not_bad_output() {
    let base = temp_dir("p1-3");
    let audio_path = base.join("a.pcm");
    fs::write(&audio_path, vec![0u8; 3200]).unwrap();
    let af = File::open(&audio_path).unwrap();
    let df = File::open(&base).unwrap();
    let audio_fd: OwnedFd = af.into();
    let dir_fd: OwnedFd = df.into();

    let args = WorkerArgs {
        model_id: "m1".into(),
        language: "en".into(),
        sample_rate: 16_000,
        sample_count: 1600,
        keys_dir: base.clone(),
        profiles_root: base.join("profiles"),
        accel_device: None,
    };

    let outcome = spawn_worker_job(
        Some(&base.join("does-not-exist-worker-bin")),
        &args,
        audio_fd,
        dir_fd,
        Duration::from_secs(2),
        None,
    );
    let _ = fs::remove_dir_all(&base);
    assert_eq!(
        outcome,
        WorkerOutcome::Error {
            error: "Failed".into(),
            code: "worker_spawn".into(),
        },
        "failed execve must be reported via intact Rust exec-error pipe as worker_spawn"
    );
}

// ============================================================================
// agy P1 #4: read_exact_audio_fd on open FIFO, unrewound S_IFREG, and O_WRONLY
// ============================================================================
#[test]
fn r1_agy_p1_4_audio_fd_fifo_open_writer_pread_and_wronly() {
    // 1. FIFO with writer still open waiting for Varlink reply must NOT stall until timeout!
    let mut pfds = [-1 as libc::c_int; 2];
    assert_eq!(unsafe { libc::pipe(pfds.as_mut_ptr()) }, 0);
    let rfd = unsafe { OwnedFd::from_raw_fd(pfds[0]) };
    let mut wfile = unsafe { File::from_raw_fd(pfds[1]) };
    let payload = vec![0x2au8; 640];
    wfile.write_all(&payload).unwrap();
    // Keep wfile open!
    let t0 = Instant::now();
    let got = read_exact_audio_fd(rfd.as_fd(), 640, Duration::from_millis(300));
    let elapsed = t0.elapsed();
    drop(wfile);
    assert_eq!(
        got,
        Ok(payload.clone()),
        "FIFO with open writer must return immediately once expected_bytes arrive"
    );
    assert!(elapsed < Duration::from_millis(150), "stalled for {elapsed:?}");

    // 2. Unrewound S_IFREG (client sought to offset 300) must read from offset 0 via pread!
    let base = temp_dir("p1-4");
    let p = base.join("reg.pcm");
    fs::write(&p, &payload).unwrap();
    let mut reg = File::open(&p).unwrap();
    reg.seek(SeekFrom::Start(300)).unwrap();
    assert_eq!(
        read_exact_audio_fd(reg.as_fd(), 640, Duration::from_secs(1)),
        Ok(payload),
        "S_IFREG must read from offset 0 via pread regardless of caller file offset"
    );

    // 3. O_WRONLY descriptor must be rejected by validate_audio_fd!
    let wronly = OpenOptions::new().write(true).open(&p).unwrap();
    assert_eq!(
        validate_audio_fd(wronly.as_fd(), 640),
        Err("audio_fd_mode"),
        "O_WRONLY FD must be rejected"
    );
    let _ = fs::remove_dir_all(&base);
}

// ============================================================================
// agy P1 #5: peer_has_left must NOT treat client shutdown(SHUT_WR) as disconnect
// ============================================================================
#[test]
fn r1_agy_p1_5_peer_has_left_allows_client_shut_wr() {
    let (client, server) = UnixStream::pair().unwrap();
    send_varlink_with_fds(&client, b"{}", &[]).unwrap();
    let (_msg, _fds) = read_varlink_with_fds(&server, MESSAGE_MAX, Duration::from_secs(1)).unwrap();

    // Conforming single-request client calls shutdown(SHUT_WR) while waiting for reply.
    client.shutdown(Shutdown::Write).unwrap();
    assert!(
        !peer_has_left(&server),
        "client shutdown(SHUT_WR) must NOT be treated as disconnect"
    );

    // Dropping client completely closes read side -> now peer_has_left must be true.
    drop(client);
    assert!(
        peer_has_left(&server),
        "closed client socket must be detected as peer_has_left"
    );
}

// ============================================================================
// agy P1 #8: main.rs Varlink refusal payload must be NUL-terminated
// ============================================================================
#[test]
fn r1_agy_p1_8_main_refusal_is_nul_terminated() {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let main_src = fs::read_to_string(manifest_dir.join("src/main.rs")).unwrap();
    assert!(
        !main_src.contains("let refusal = error_reply(\"NotAllowed\", None).into_bytes();"),
        "main.rs refusal frame must include trailing NUL byte"
    );
}

// ============================================================================
// agy P1 #9: json::parse must handle 20,000-key vocab object in O(N) time (< 300ms)
// ============================================================================
#[test]
fn r1_agy_p1_9_json_parse_large_object_is_linear_time() {
    let mut s = String::with_capacity(20_000 * 16);
    s.push('{');
    for i in 0..20_000u32 {
        if i > 0 {
            s.push(',');
        }
        use std::fmt::Write as _;
        let _ = write!(s, "\"tok_{i}\":{i}");
    }
    s.push('}');
    let t0 = Instant::now();
    let v = json::parse(&s).unwrap();
    let elapsed = t0.elapsed();
    assert_eq!(v.as_object().unwrap().len(), 20_000);
    assert!(
        elapsed < Duration::from_millis(300),
        "20k-key JSON object took {elapsed:?} (must be O(N), not O(N^2))"
    );
}

// ============================================================================
// agy P1 #10: Parameterless Varlink errors (BadRequest, Timeout) emit empty parameters {}
// ============================================================================
#[test]
fn r1_agy_p1_10_parameterless_varlink_errors_have_empty_parameters() {
    let base = temp_dir("p1-10");
    let models_root = base.join("models");
    let keys_dir = base.join("keys");
    let mdir = models_root.join("m-err");
    fs::create_dir_all(&mdir).unwrap();
    fs::create_dir_all(&keys_dir).unwrap();

    // Fake worker that parses --result-fd and returns BadRequest with an internal code.
    let worker = base.join("badreq-worker.sh");
    fs::write(
        &worker,
        "#!/bin/sh\nRFD=5\nwhile [ $# -gt 0 ]; do\n  if [ \"$1\" = \"--result-fd\" ]; then RFD=\"$2\"; shift 2; else shift; fi\ndone\nprintf '{\"ok\":false,\"error\":\"BadRequest\",\"code\":\"missing_arg\"}' >&\"$RFD\"\n",
    )
    .unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&worker, fs::Permissions::from_mode(0o755)).unwrap();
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
        job_timeout: Duration::from_secs(2),
        worker_exe: Some(worker),
    }));
    let audio_path = base.join("a.pcm");
    fs::write(&audio_path, vec![0u8; 3200]).unwrap();
    let af = File::open(&audio_path).unwrap();

    let (client, server) = UnixStream::pair().unwrap();
    let svc_c = svc.clone();
    let t = thread::spawn(move || {
        svc_c.handle_connection(
            server,
            VerifiedCaller {
                uid: 1000,
                kind: CallerKind::UserUnsandboxed,
            },
        );
    });
    let req = r#"{"method":"com.rougeos.Dictation.Transcribe","parameters":{"model_id":"m-err","language":"en","sample_rate":16000,"sample_count":1600}}"#;
    send_varlink_with_fds(&client, req.as_bytes(), &[af.as_fd()]).unwrap();
    let (raw, _) = read_varlink_with_fds(&client, MESSAGE_MAX, Duration::from_secs(5)).unwrap();
    t.join().unwrap();

    let v = parse_json_object(&raw).unwrap();
    assert_eq!(v.get_str("error").unwrap(), "com.rougeos.Dictation.BadRequest");
    assert!(
        v.get("parameters").unwrap().as_object().unwrap().is_empty(),
        "BadRequest () must carry empty parameters, got: {}",
        String::from_utf8_lossy(&raw)
    );
    let _ = fs::remove_dir_all(&base);
}

// ============================================================================
// agy P2 #2: Tokenizer::build_prompt must reject arbitrary special-token injection via lang
// ============================================================================
#[test]
fn r1_agy_p2_2_tokenizer_blocks_special_token_injection() {
    let tok_json = br#"{
  "added_tokens": [
    {"id": 3, "content": "<|endoftext|>", "special": true},
    {"id": 4, "content": "<|startoftranscript|>", "special": true},
    {"id": 5, "content": "<|pnc|>", "special": true},
    {"id": 6, "content": "<|en|>", "special": true},
    {"id": 7, "content": "<|startofcontext|>", "special": true},
    {"id": 8, "content": "<|verbatim|>", "special": true},
    {"id": 9, "content": "<|nopnc|>", "special": true},
    {"id": 10, "content": "<|endoftranscript|>", "special": true}
  ],
  "model": { "vocab": { "\u2581": 11, "\u2581hi": 12 } }
}"#;
    let tok = Tokenizer::from_bytes(tok_json).unwrap();
    for injected in ["endoftranscript", "nopnc", "startofcontext", "endoftext", "evil_INJECT"] {
        let err = tok
            .build_prompt(injected, "verbatim", true)
            .expect_err(&format!("injected lang '{injected}' must be rejected"));
        assert!(
            !err.contains(injected),
            "error must not echo untrusted lang verbatim: {err}"
        );
    }
}

// ============================================================================
// agy P2 #5: Strict JSON tokenizer parser (no key spoofing, surrogate check, no silent EOF)
// ============================================================================
#[test]
fn r1_agy_p2_5_tokenizer_strict_json_parsing() {
    // 1. Key spoofing inside added_tokens string value must NOT hijack model.vocab.
    let spoofed = br#"{
  "added_tokens": [
    {"id": 3, "content": "<|endoftext|>", "special": true},
    {"id": 4, "content": "\"model\":{\"vocab\":{\"spoof\":99}}", "special": false}
  ],
  "model": {
    "vocab": {
      "real": 5
    }
  }
}"#;
    let tok = Tokenizer::from_bytes(spoofed).unwrap();
    assert!(tok.token_id("real").is_ok(), "real vocab must be parsed");
    assert!(tok.token_id("spoof").is_err(), "spoofed key inside string must not be parsed");

    // 2. Unpaired high surrogate followed by \u0041 must return Err (never panic or corrupt).
    let bad_surrogate = br#"{
  "added_tokens": [{"id": 3, "content": "<|endoftext|>", "special": true}],
  "model": { "vocab": { "\uD800\u0041": 5 } }
}"#;
    assert!(
        Tokenizer::from_bytes(bad_surrogate).is_err(),
        "unpaired high surrogate must be rejected"
    );

    // 3. Truncated JSON EOF inside model.vocab must return Err.
    let truncated = br#"{"added_tokens":[{"id":3,"content":"<|endoftext|>","special":true}],"model":{"vocab":{"a":5"#;
    assert!(
        Tokenizer::from_bytes(truncated).is_err(),
        "truncated tokenizer.json must be rejected"
    );
}

// ============================================================================
// agy P2 #6 & #13: linear_f16 seq==0, rms_norm empty, softmax_inplace all -inf
// ============================================================================
#[test]
fn r1_agy_p2_6_p2_13_math_edge_cases() {
    // seq == 0 with large out_dim*in_dim and threads == 4 must NOT divide by zero!
    let w = vec![0u16; 512 * 512];
    linear_f16(&[], &w, 0, 512, 512, &mut [], 4);

    // Empty rms_norm must not panic or divide by zero.
    let mut empty_out: [f32; 0] = [];
    rms_norm_vec(&[], &[], 1e-5, &mut empty_out);
    rms_norm_inplace(&mut [], &[], 1e-5);

    // All -inf softmax must not produce NaN.
    let mut scores = [f32::NEG_INFINITY; 4];
    softmax_inplace(&mut scores);
    assert!(
        scores.iter().all(|v| v.is_finite()),
        "softmax_inplace on all -inf must not yield NaN: {scores:?}"
    );
}

// ============================================================================
// Static checks for agy P1 #6, #12, #13, #14, #15, #17 and agy P2 #1, #3, #12
// ============================================================================
#[test]
fn r1_static_hardening_checks() {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let repo_root = manifest_dir
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .parent()
        .unwrap();

    // agy P1 #6 & #13: AneBo must not expose pub ptr, must implement Drop, and caps.size initialized.
    let ane_src = fs::read_to_string(manifest_dir.join("src/backends/apple_ane/uapi.rs")).unwrap();
    assert!(!ane_src.contains("pub ptr: *mut u8"), "AneBo must not expose pub ptr");
    assert!(ane_src.contains("impl Drop for AneBo"), "AneBo must implement RAII Drop");
    assert!(
        ane_src.contains("size_of::<DrmAneGetCaps>() as u32"),
        "DrmAneGetCaps.size must be initialized before ioctl"
    );

    // agy P2 #1: math.rs must use runtime assert_eq!, not debug_assert_eq!
    let math_src = fs::read_to_string(manifest_dir.join("src/math.rs")).unwrap();
    assert!(
        !math_src.contains("debug_assert_eq!"),
        "math.rs must use runtime assert_eq! before unsafe NEON loads"
    );

    // OpenSSL libcrypto FFI and constant-time equality check
    let crypto_src = fs::read_to_string(manifest_dir.join("src/crypto.rs")).unwrap();
    assert!(crypto_src.contains("black_box(diff)"), "ct_eq must use black_box");
    assert!(crypto_src.contains(r#"#[link(name = "crypto")]"#), "crypto.rs must link OpenSSL libcrypto");
    assert!(crypto_src.contains("EVP_DigestVerify"), "crypto.rs must verify Ed25519 via OpenSSL EVP");

    // agy P1 #14 & #15: systemd unit & udev symlink
    let service = fs::read_to_string(manifest_dir.join("units/rouge-dictation.service")).unwrap();
    assert!(service.contains("DeviceAllow=char-accel rw"), "use DeviceAllow=char-accel rw");
    assert!(service.contains("SystemCallFilter=prlimit64"), "allow prlimit64 for aarch64 getrlimit");

    let udev_path = repo_root.join("os/files/variants/apple/udev/72-accel-rouge-apple.rules");
    if udev_path.is_file() {
        let udev = fs::read_to_string(udev_path).unwrap();
        assert!(udev.contains(r#"SYMLINK+="accel/apple-ane""#), "udev rule must add stable symlink");
    }

    // agy P2 #3 & #12: dictation.bst unstripped symtab check, PIE/RELRO/NX, crate allowlist
    let bst_path = repo_root.join("os/elements/services/dictation/dictation.bst");
    if bst_path.is_file() {
        let bst = fs::read_to_string(bst_path).unwrap();
        assert!(bst.contains("CARGO_PROFILE_RELEASE_STRIP=none"), "must check unstripped symbols first");
        assert!(bst.contains("relro"), "must enable Full RELRO");
        assert!(bst.contains("noexecstack"), "must enforce NX stack");
        assert!(bst.contains("libc|libc-*"), "must enforce exact vendored crate allowlist");
    }

    // agy P1 #8: refusal_frame is NUL-terminated.
    let rf = refusal_frame();
    assert_eq!(rf.last(), Some(&0u8), "refusal_frame must end with NUL byte");
    let v = parse_json_object(&rf[..rf.len() - 1]).unwrap();
    assert_eq!(v.get_str("error").unwrap(), "com.rougeos.Dictation.NotAllowed");
    assert!(v.get("parameters").unwrap().as_object().unwrap().is_empty());
}

// ============================================================================
// Additional coverage: strided pack/unpack, multi-subgraph bundle, chip_family,
// decode_checked, max_new_tokens==0, Timeout outcome decode, worker_error_reply
// ============================================================================
#[test]
fn r1_surface_stride_pack_unpack_and_multisubgraph_bundle() {
    // Build an .anec with padded DMA row_stride (row_bytes=8, row_stride=16) and plane_stride=64.
    let total = ANEC_HEADER_SIZE + 64;
    let mut buf = vec![0u8; total];
    buf[0..4].copy_from_slice(&ANEC_MAGIC);
    buf[4..8].copy_from_slice(&ANEC_VERSION.to_le_bytes());
    buf[8..16].copy_from_slice(&(total as u64).to_le_bytes());
    buf[16..20].copy_from_slice(&16u32.to_le_bytes());
    buf[20..24].copy_from_slice(&1u32.to_le_bytes());
    buf[24..32].copy_from_slice(&32u64.to_le_bytes());
    buf[32..40].copy_from_slice(&32u64.to_le_bytes());
    buf[40..44].copy_from_slice(&1u32.to_le_bytes());
    buf[44..48].copy_from_slice(&1u32.to_le_bytes());
    buf[0x30 + 4 * 4..0x30 + 5 * 4].copy_from_slice(&128u32.to_le_bytes());
    buf[0x30 + 5 * 4..0x30 + 6 * 4].copy_from_slice(&128u32.to_le_bytes());
    let write_nchw = |b: &mut [u8], slot: usize, dims: [u64; 6]| {
        for (j, val) in dims.iter().enumerate() {
            let off = 0xb0 + (slot * 6 + j) * 8;
            b[off..off + 8].copy_from_slice(&val.to_le_bytes());
        }
    };
    // 1x1x2x4 FP16 (logical=16 bytes), row_stride=16 (8 bytes padding per row), plane_stride=64
    write_nchw(&mut buf, 4, [1, 1, 2, 4, 16, 64]);
    write_nchw(&mut buf, 5, [1, 1, 2, 4, 16, 64]);
    buf[0x6b0 + 4] = BAR_ROLE_INPUT;
    buf[0x6b0 + 5] = BAR_ROLE_OUTPUT;

    let hdr = parse_anec_header(&buf).unwrap();
    let layout = hdr.surface_layout(4).unwrap();
    assert_eq!(layout.logical_bytes, 16);
    assert_eq!(layout.required_bo_bytes, 64);

    // Exact size mismatch is rejected (never truncated silently!).
    let mut bo = vec![0xeeu8; 128];
    assert_eq!(pack_fp16_surface(&layout, &[0u8; 14], &mut bo), Err("input_size_mismatch"));
    assert_eq!(pack_fp16_surface(&layout, &[0u8; 18], &mut bo), Err("input_size_mismatch"));

    let dense: Vec<u8> = (1u8..=16).collect();
    pack_fp16_surface(&layout, &dense, &mut bo).unwrap();
    // Row 0 at 0..8, padding 8..16 zeroed; Row 1 at 16..24, trailing padding zeroed.
    assert_eq!(&bo[0..8], &dense[0..8]);
    assert_eq!(&bo[8..16], &[0u8; 8]);
    assert_eq!(&bo[16..24], &dense[8..16]);

    // Dirty DMA padding bytes MUST NOT leak into unpacked logical tensor!
    bo[8..16].fill(0xff);
    bo[24..128].fill(0xaa);
    let unpacked = unpack_fp16_surface(&layout, &bo).unwrap();
    assert_eq!(unpacked, dense);

    // Multi-subgraph bundle verification (encoder_subgraphs + plan_json + eos_token_id).
    let base = temp_dir("multi-sg");
    let models_root = base.join("models");
    let keys_dir = base.join("keys");
    let mdir = models_root.join("cohere-multi");
    fs::create_dir_all(&mdir).unwrap();
    fs::create_dir_all(&keys_dir).unwrap();
    let seed = [0x61u8; 32];
    fs::write(keys_dir.join("k.pub"), mini_sign::pk(&seed)).unwrap();

    let cad2 = minimal_cad2_bytes(12, 4, 4);
    let tok = br#"{"added_tokens":[{"id":3,"content":"<|endoftext|>","special":true}],"model":{"vocab":{"a":4}}}"#;
    let plan = br#"{"subgraphs":["sg_000.anec","sg_001.anec"]}"#;
    fs::write(mdir.join("sg_000.anec"), &buf).unwrap();
    fs::write(mdir.join("sg_001.anec"), &buf).unwrap();
    fs::write(mdir.join("plan.json"), plan).unwrap();
    fs::write(mdir.join("decoder.cad2"), &cad2).unwrap();
    fs::write(mdir.join("tokenizer.json"), tok).unwrap();

    let manifest = format!(
        r#"{{
  "format_version": 1,
  "model_id": "cohere-multi",
  "accelerator": "apple-h13",
  "mel_frames": 16,
  "enc_frames": 2,
  "enc_dim": 4,
  "eos_token_id": 3,
  "supported_languages": ["en", "fr"],
  "encoder_subgraphs": ["sg_000.anec", "sg_001.anec"],
  "plan_json": "plan.json",
  "decoder_cad2": "decoder.cad2",
  "tokenizer_json": "tokenizer.json",
  "files": [
    {{"path": "sg_000.anec", "sha256": "{}", "size": {}}},
    {{"path": "sg_001.anec", "sha256": "{}", "size": {}}},
    {{"path": "plan.json", "sha256": "{}", "size": {}}},
    {{"path": "decoder.cad2", "sha256": "{}", "size": {}}},
    {{"path": "tokenizer.json", "sha256": "{}", "size": {}}}
  ]
}}"#,
        sha256_hex(&buf),
        buf.len(),
        sha256_hex(&buf),
        buf.len(),
        sha256_hex(plan),
        plan.len(),
        sha256_hex(&cad2),
        cad2.len(),
        sha256_hex(tok),
        tok.len(),
    );
    fs::write(mdir.join("manifest.json"), manifest.as_bytes()).unwrap();
    fs::write(mdir.join("manifest.sig"), mini_sign::sign(&seed, manifest.as_bytes())).unwrap();

    let keys = load_pinned_keys(&keys_dir);
    let dfd = open_model_dir(&models_root, "cohere-multi").unwrap();
    let vm = verify_and_load_model_from_dir_fd(dfd.as_fd(), "cohere-multi", &keys).unwrap();
    assert_eq!(vm.encoder_subgraphs.len(), 2);
    assert!(vm.plan_json.is_some());
    assert_eq!(list_verified_models(&models_root, &keys_dir), vec!["cohere-multi"]);

    // Accelerator family cross-check.
    assert!(accelerator_matches_chip_family("apple-h13", DRM_ANE_CHIP_H13));
    assert!(accelerator_matches_chip_family("apple-h14", DRM_ANE_CHIP_H14));
    assert!(accelerator_matches_chip_family("apple-h16", DRM_ANE_CHIP_H16));
    assert!(!accelerator_matches_chip_family("apple-h14", DRM_ANE_CHIP_H13));

    // Unknown token ID in decode_checked is rejected rather than silently dropped.
    let parsed_tok = Tokenizer::from_bytes(tok).unwrap();
    assert_eq!(parsed_tok.decode_checked(&[999], true), Err("unknown_token_id"));

    // max_new_tokens == 0 returns empty immediately.
    let dec = DecoderModel::from_packed_bytes(&cad2).unwrap();
    assert_eq!(
        dec.greedy_decode_with_eos(&vec![0.1f32; 2 * 4], 2, &[4], 0, 1, 3)
            .unwrap(),
        Vec::<u32>::new()
    );

    // Timeout wire decoding & schema formatting.
    assert_eq!(
        parse_worker_result(br#"{"ok":false,"error":"Timeout","code":"timeout"}"#),
        WorkerOutcome::Timeout
    );
    let tm = worker_error_reply("Timeout", "timeout");
    let tv = parse_json_object(tm.as_bytes()).unwrap();
    assert!(tv.get("parameters").unwrap().as_object().unwrap().is_empty());

    let _ = fs::remove_dir_all(&base);
}

// Tiny test-only Ed25519 signer for r1_codex4 (lives strictly in tests/).
mod mini_sign {
    const SHA512_K: [u64; 80] = [
        0x428a2f98d728ae22, 0x7137449123ef65cd, 0xb5c0fbcfec4d3b2f, 0xe9b5dba58189dbbc,
        0x3956c25bf348b538, 0x59f111f1b605d019, 0x923f82a4af194f9b, 0xab1c5ed5da6d8118,
        0xd807aa98a3030242, 0x12835b0145706fbe, 0x243185be4ee4b28c, 0x550c7dc3d5ffb4e2,
        0x72be5d74f27b896f, 0x80deb1fe3b1696b1, 0x9bdc06a725c71235, 0xc19bf174cf692694,
        0xe49b69c19ef14ad2, 0xefbe4786384f25e3, 0x0fc19dc68b8cd5b5, 0x240ca1cc77ac9c65,
        0x2de92c6f592b0275, 0x4a7484aa6ea6e483, 0x5cb0a9dcbd41fbd4, 0x76f988da831153b5,
        0x983e5152ee66dfab, 0xa831c66d2db43210, 0xb00327c898fb213f, 0xbf597fc7beef0ee4,
        0xc6e00bf33da88fc2, 0xd5a79147930aa725, 0x06ca6351e003826f, 0x142929670a0e6e70,
        0x27b70a8546d22ffc, 0x2e1b21385c26c926, 0x4d2c6dfc5ac42aed, 0x53380d139d95b3df,
        0x650a73548baf63de, 0x766a0abb3c77b2a8, 0x81c2c92e47edaee6, 0x92722c851482353b,
        0xa2bfe8a14cf10364, 0xa81a664bbc423001, 0xc24b8b70d0f89791, 0xc76c51a30654be30,
        0xd192e819d6ef5218, 0xd69906245565a910, 0xf40e35855771202a, 0x106aa07032bbd1b8,
        0x19a4c116b8d2d0c8, 0x1e376c085141ab53, 0x2748774cdf8eeb99, 0x34b0bcb5e19b48a8,
        0x391c0cb3c5c95a63, 0x4ed8aa4ae3418acb, 0x5b9cca4f7763e373, 0x682e6ff3d6b2b8a3,
        0x748f82ee5defb2fc, 0x78a5636f43172f60, 0x84c87814a1f0ab72, 0x8cc702081a6439ec,
        0x90befffa23631e28, 0xa4506cebde82bde9, 0xbef9a3f7b2c67915, 0xc67178f2e372532b,
        0xca273eceea26619c, 0xd186b8c721c0c207, 0xeada7dd6cde0eb1e, 0xf57d4f7fee6ed178,
        0x06f067aa72176fba, 0x0a637dc5a2c898a6, 0x113f9804bef90dae, 0x1b710b35131c471b,
        0x28db77f523047d84, 0x32caab7b40c72493, 0x3c9ebe0a15c9bebc, 0x431d67c49c100d4c,
        0x4cc5d4becb3e42b6, 0x597f299cfc657e2a, 0x5fcb6fab3ad6faec, 0x6c44198c4a475817,
    ];
    fn sha512(parts: &[&[u8]]) -> [u8; 64] {
        let mut st = [
            0x6a09e667f3bcc908u64, 0xbb67ae8584caa73b, 0x3c6ef372fe94f82b, 0xa54ff53a5f1d36f1,
            0x510e527fade682d1, 0x9b05688c2b3e6c1f, 0x1f83d9abfb41bd6b, 0x5be0cd19137e2179,
        ];
        let mut all = Vec::new();
        for p in parts { all.extend_from_slice(p); }
        let bits = (all.len() as u128) * 8;
        all.push(0x80);
        while all.len() % 128 != 112 { all.push(0); }
        all.extend_from_slice(&bits.to_be_bytes());
        for blk in all.chunks_exact(128) {
            let mut w = [0u64; 80];
            for i in 0..16 { w[i] = u64::from_be_bytes(blk[8*i..8*i+8].try_into().unwrap()); }
            for i in 16..80 {
                let s0 = w[i-15].rotate_right(1) ^ w[i-15].rotate_right(8) ^ (w[i-15] >> 7);
                let s1 = w[i-2].rotate_right(19) ^ w[i-2].rotate_right(61) ^ (w[i-2] >> 6);
                w[i] = w[i-16].wrapping_add(s0).wrapping_add(w[i-7]).wrapping_add(s1);
            }
            let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut h] = st;
            for i in 0..80 {
                let s1 = e.rotate_right(14) ^ e.rotate_right(18) ^ e.rotate_right(41);
                let ch = (e & f) ^ ((!e) & g);
                let t1 = h.wrapping_add(s1).wrapping_add(ch).wrapping_add(SHA512_K[i]).wrapping_add(w[i]);
                let s0 = a.rotate_right(28) ^ a.rotate_right(34) ^ a.rotate_right(39);
                let maj = (a & b) ^ (a & c) ^ (b & c);
                let t2 = s0.wrapping_add(maj);
                h = g; g = f; f = e; e = d.wrapping_add(t1);
                d = c; c = b; b = a; a = t1.wrapping_add(t2);
            }
            for (s, x) in st.iter_mut().zip([a, b, c, d, e, f, g, h]) { *s = s.wrapping_add(x); }
        }
        let mut out = [0u8; 64];
        for i in 0..8 { out[8*i..8*i+8].copy_from_slice(&st[i].to_be_bytes()); }
        out
    }
    const M51: u64 = (1u64 << 51) - 1;
    #[derive(Clone, Copy)] struct Fe([u64; 5]);
    impl Fe {
        const ZERO: Fe = Fe([0; 5]);
        const ONE: Fe = Fe([1, 0, 0, 0, 0]);
        fn from_le(b: &[u8; 32]) -> Fe {
            let l = |o: usize| u64::from_le_bytes(b[o..o+8].try_into().unwrap());
            let (t0, t1, t2, t3) = (l(0), l(8), l(16), l(24));
            Fe([t0 & M51, ((t0 >> 51) | (t1 << 13)) & M51, ((t1 >> 38) | (t2 << 26)) & M51, ((t2 >> 25) | (t3 << 39)) & M51, (t3 >> 12) & M51])
        }
        fn red(mut self) -> Fe {
            for _ in 0..2 {
                let mut c = self.0[0] >> 51; self.0[0] &= M51;
                self.0[1] += c; c = self.0[1] >> 51; self.0[1] &= M51;
                self.0[2] += c; c = self.0[2] >> 51; self.0[2] &= M51;
                self.0[3] += c; c = self.0[3] >> 51; self.0[3] &= M51;
                self.0[4] += c; c = self.0[4] >> 51; self.0[4] &= M51;
                self.0[0] += c * 19;
            }
            self
        }
        fn to_bytes(self) -> [u8; 32] {
            let mut h = self.red().0;
            let mut q = (h[0] + 19) >> 51;
            for i in 1..5 { q = (h[i] + q) >> 51; }
            h[0] += 19 * q;
            let mut c = 0;
            for slot in &mut h { *slot += c; c = *slot >> 51; *slot &= M51; }
            let mut out = [0u8; 32];
            out[0..8].copy_from_slice(&(h[0] | (h[1] << 51)).to_le_bytes());
            out[8..16].copy_from_slice(&((h[1] >> 13) | (h[2] << 38)).to_le_bytes());
            out[16..24].copy_from_slice(&((h[2] >> 26) | (h[3] << 25)).to_le_bytes());
            out[24..32].copy_from_slice(&((h[3] >> 39) | (h[4] << 12)).to_le_bytes());
            out
        }
        fn add(self, o: Fe) -> Fe { Fe([self.0[0]+o.0[0], self.0[1]+o.0[1], self.0[2]+o.0[2], self.0[3]+o.0[3], self.0[4]+o.0[4]]).red() }
        fn sub(self, o: Fe) -> Fe {
            let (a, b) = (self.red().0, o.red().0);
            Fe([a[0]+0x000f_ffff_ffff_ffda-b[0], a[1]+0x000f_ffff_ffff_fffe-b[1], a[2]+0x000f_ffff_ffff_fffe-b[2], a[3]+0x000f_ffff_ffff_fffe-b[3], a[4]+0x000f_ffff_ffff_fffe-b[4]]).red()
        }
        fn mul(self, o: Fe) -> Fe {
            let (a, b) = (self.red().0.map(|x| x as u128), o.red().0.map(|x| x as u128));
            let mut c0 = a[0]*b[0] + 19*(a[1]*b[4] + a[2]*b[3] + a[3]*b[2] + a[4]*b[1]);
            let mut c1 = a[0]*b[1] + a[1]*b[0] + 19*(a[2]*b[4] + a[3]*b[3] + a[4]*b[2]);
            let mut c2 = a[0]*b[2] + a[1]*b[1] + a[2]*b[0] + 19*(a[3]*b[4] + a[4]*b[3]);
            let mut c3 = a[0]*b[3] + a[1]*b[2] + a[2]*b[1] + a[3]*b[0] + 19*(a[4]*b[4]);
            let mut c4 = a[0]*b[4] + a[1]*b[3] + a[2]*b[2] + a[3]*b[1] + a[4]*b[0];
            let m = M51 as u128;
            c1 += c0 >> 51; c0 &= m; c2 += c1 >> 51; c1 &= m; c3 += c2 >> 51; c2 &= m;
            c4 += c3 >> 51; c3 &= m; c0 += (c4 >> 51)*19; c4 &= m; c1 += c0 >> 51; c0 &= m;
            Fe([c0 as u64, c1 as u64, c2 as u64, c3 as u64, c4 as u64]).red()
        }
        fn sq(self) -> Fe { self.mul(self) }
        fn inv(self) -> Fe {
            let x2 = self.sq(); let x3 = x2.mul(self); let x15 = x3.sq().sq().mul(x3);
            let t0 = x15.sq().mul(self);
            let mut t1 = t0; for _ in 0..5 { t1 = t1.sq(); } t1 = t1.mul(t0);
            let mut t2 = t1; for _ in 0..10 { t2 = t2.sq(); } t2 = t2.mul(t1);
            let mut t3 = t2; for _ in 0..20 { t3 = t3.sq(); } t3 = t3.mul(t2);
            for _ in 0..10 { t3 = t3.sq(); }
            let t50 = t3.mul(t1);
            let mut t100 = t50; for _ in 0..50 { t100 = t100.sq(); } t100 = t100.mul(t50);
            let mut t200 = t100; for _ in 0..100 { t200 = t200.sq(); } t200 = t200.mul(t100);
            for _ in 0..50 { t200 = t200.sq(); }
            t200.mul(t50).sq().sq().mul(self).sq().sq().sq().mul(x3)
        }
    }
    #[derive(Clone, Copy)] struct Pt { x: Fe, y: Fe, z: Fe, t: Fe }
    impl Pt {
        const ID: Pt = Pt { x: Fe::ZERO, y: Fe::ONE, z: Fe::ONE, t: Fe::ZERO };
        fn base() -> Pt {
            let x = Fe::from_le(&[0x1a,0xd5,0x25,0x8f,0x60,0x2d,0x56,0xc9,0xb2,0xa7,0x25,0x95,0x60,0xc7,0x2c,0x69,0x5c,0xdc,0xd6,0xfd,0x31,0xe2,0xa4,0xc0,0xfe,0x53,0x6e,0xcd,0xd3,0x36,0x69,0x21]);
            let y = Fe::from_le(&[0x58,0x66,0x66,0x66,0x66,0x66,0x66,0x66,0x66,0x66,0x66,0x66,0x66,0x66,0x66,0x66,0x66,0x66,0x66,0x66,0x66,0x66,0x66,0x66,0x66,0x66,0x66,0x66,0x66,0x66,0x66,0x66]);
            Pt { x, y, z: Fe::ONE, t: x.mul(y) }
        }
        fn add(self, o: Pt) -> Pt {
            let d = Fe::from_le(&[0xa3,0x78,0x59,0x13,0xca,0x4d,0xeb,0x75,0xab,0xd8,0x41,0x41,0x4d,0x0a,0x70,0x00,0x98,0xe8,0x79,0x77,0x79,0x40,0xc7,0x8c,0x73,0xfe,0x6f,0x2b,0xee,0x6c,0x03,0x52]);
            let a = self.y.sub(self.x).mul(o.y.sub(o.x));
            let b = self.y.add(self.x).mul(o.y.add(o.x));
            let c = self.t.mul(d.add(d)).mul(o.t);
            let dd = self.z.add(self.z).mul(o.z);
            let e = b.sub(a); let f = dd.sub(c); let g = dd.add(c); let h = b.add(a);
            Pt { x: e.mul(f), y: g.mul(h), z: f.mul(g), t: e.mul(h) }
        }
        fn mul(self, s: &[u8; 32]) -> Pt {
            let mut acc = Pt::ID; let mut base = self;
            for &byte in s { for bit in 0..8 { if ((byte >> bit) & 1) == 1 { acc = acc.add(base); } base = base.add(base); } }
            acc
        }
        fn to_bytes(self) -> [u8; 32] {
            let zi = self.z.inv();
            let mut out = self.y.mul(zi).to_bytes();
            if (self.x.mul(zi).to_bytes()[0] & 1) == 1 { out[31] |= 0x80; }
            out
        }
    }
    const L: [u64; 4] = [0x5812_631a_5cf5_d3ed, 0x14de_f9de_a2f7_9cd6, 0, 0x1000_0000_0000_0000];
    fn ge(a: [u64; 4], b: [u64; 4]) -> bool { for i in (0..4).rev() { if a[i] != b[i] { return a[i] > b[i]; } } true }
    fn sub(a: [u64; 4], b: [u64; 4]) -> [u64; 4] {
        let mut o = [0u64; 4]; let mut bw = 0;
        for i in 0..4 { let (d1, b1) = a[i].overflowing_sub(b[i]); let (d2, b2) = d1.overflowing_sub(bw); o[i] = d2; bw = u64::from(b1 || b2); }
        o
    }
    fn add_l(a: [u64; 4], b: [u64; 4]) -> [u64; 4] {
        let mut o = [0u64; 4]; let mut c = 0;
        for i in 0..4 { let (s1, c1) = a[i].overflowing_add(b[i]); let (s2, c2) = s1.overflowing_add(c); o[i] = s2; c = u64::from(c1 || c2); }
        if c != 0 || ge(o, L) { o = sub(o, L); }
        o
    }
    fn red512(b: &[u8; 64]) -> [u8; 32] {
        let mut r = [0u64; 4];
        for &byte in b.iter().rev() {
            for bit in (0..8).rev() {
                let mut c = u64::from((byte >> bit) & 1);
                for s in &mut r { let nc = *s >> 63; *s = (*s << 1) | c; c = nc; }
                if c != 0 || ge(r, L) { r = sub(r, L); }
            }
        }
        let mut out = [0u8; 32];
        for i in 0..4 { out[8*i..8*i+8].copy_from_slice(&r[i].to_le_bytes()); }
        out
    }
    pub fn pk(seed: &[u8; 32]) -> [u8; 32] {
        let d = sha512(&[seed]);
        let mut s: [u8; 32] = d[0..32].try_into().unwrap();
        s[0] &= 248; s[31] &= 127; s[31] |= 64;
        Pt::base().mul(&s).to_bytes()
    }
    pub fn sign(seed: &[u8; 32], msg: &[u8]) -> [u8; 64] {
        let d = sha512(&[seed]);
        let mut s: [u8; 32] = d[0..32].try_into().unwrap();
        s[0] &= 248; s[31] &= 127; s[31] |= 64;
        let p = Pt::base().mul(&s).to_bytes();
        let r = red512(&sha512(&[&d[32..64], msg]));
        let rb = Pt::base().mul(&r).to_bytes();
        let k = red512(&sha512(&[&rb, &p, msg]));
        let to_u256 = |x: &[u8; 32]| [u64::from_le_bytes(x[0..8].try_into().unwrap()), u64::from_le_bytes(x[8..16].try_into().unwrap()), u64::from_le_bytes(x[16..24].try_into().unwrap()), u64::from_le_bytes(x[24..32].try_into().unwrap())];
        let mut acc = [0u64; 4]; let mut addend = to_u256(&k);
        while ge(addend, L) { addend = sub(addend, L); }
        for &byte in &s { for bit in 0..8 { if ((byte >> bit) & 1) == 1 { acc = add_l(acc, addend); } addend = add_l(addend, addend); } }
        let tot = add_l(to_u256(&r), acc);
        let mut sig = [0u8; 64];
        sig[0..32].copy_from_slice(&rb);
        for i in 0..4 { sig[32+8*i..40+8*i].copy_from_slice(&tot[i].to_le_bytes()); }
        sig
    }
}
