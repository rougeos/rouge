// SPDX-License-Identifier: GPL-3.0-only
//! Red-before-fix regression tests for Round 3 two-harness security & correctness findings.

use rouge_dictation::accel::{load_accel_profile, AccelError, AccelProfileError};
use rouge_dictation::backends::apple_ane::anec::{
    AnecHeader, ANEC_HEADER_SIZE, ANEC_MAGIC, ANEC_TILE_COUNT, ANEC_VERSION, BAR_ROLE_INPUT,
    BAR_ROLE_OUTPUT, BAR_ROLE_SCRATCH,
};
use rouge_dictation::backends::apple_ane::plan::parse_bundle_plan;
use rouge_dictation::crypto::ed25519_verify;
use rouge_dictation::ipc::{
    parse_json_object, read_varlink_with_fds, send_varlink_with_fds, MESSAGE_MAX,
};
use rouge_dictation::models::{ManifestFileEntry, ModelManifest};
use rouge_dictation::policy::{CallerKind, VerifiedCaller};
use rouge_dictation::screen::AtScreen;
use rouge_dictation::worker::{spawn_worker_job, WorkerArgs, WorkerOutcome};
use rouge_dictation::{DictationService, ScreenLookup, ServiceConfig};

use std::ffi::OsStr;
use std::fs::{self, File};
use std::io::Read;
use std::os::fd::{AsFd, FromRawFd, IntoRawFd, OwnedFd};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::{symlink, PermissionsExt};
use std::os::unix::net::UnixStream;
use std::os::unix::process::CommandExt;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::Duration;

static SEQ: AtomicU64 = AtomicU64::new(0);

fn temp_dir(tag: &str) -> PathBuf {
    let n = SEQ.fetch_add(1, Ordering::Relaxed);
    let p = std::env::temp_dir().join(format!(
        "rouge-dictation-r3-{tag}-{}-{n}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&p);
    fs::create_dir_all(&p).unwrap();
    p
}

fn dummy_plan_manifest() -> ModelManifest {
    ModelManifest {
        format_version: 1,
        model_id: "r3-plan".into(),
        accelerator: "apple-h13".into(),
        mel_frames: 8,
        enc_frames: Some(2),
        enc_dim: Some(4),
        eos_token_id: Some(3),
        supported_languages: Some(vec!["en".into()]),
        encoder_subgraphs: vec!["sg_000.anec".into()],
        plan_json: Some("plan.json".into()),
        host_consts_bin: Some("host_consts.bin".into()),
        decoder_cad2: "decoder.cad2".into(),
        tokenizer_json: "tokenizer.json".into(),
        files: vec![
            ManifestFileEntry {
                path: "sg_000.anec".into(),
                sha256: [0u8; 32],
                size: 4160,
            },
            ManifestFileEntry {
                path: "plan.json".into(),
                sha256: [0u8; 32],
                size: 512,
            },
            ManifestFileEntry {
                path: "host_consts.bin".into(),
                sha256: [0u8; 32],
                size: 64,
            },
        ],
    }
}

// ============================================================================
// Finding #1: Non-canonical Ed25519 point encodings (y >= p and x=0 sign-bit-1)
// ============================================================================
#[test]
fn r3_crypto_rejects_non_canonical_y_ge_p_public_keys_and_r() {
    // Non-canonical encodings with y = p + 1 (0xee, 0xff..0xff, 0x7f / 0xff) reduce
    // mod p to y = 1 (identity point (0, 1)) if passed unchecked into a non-strict verifier.
    let mut y_p_plus_1_s0 = [0xffu8; 32];
    y_p_plus_1_s0[0] = 0xee;
    y_p_plus_1_s0[31] = 0x7f;

    let mut y_p_plus_1_s1 = [0xffu8; 32];
    y_p_plus_1_s1[0] = 0xee;
    y_p_plus_1_s1[31] = 0xff;

    // Non-canonical encodings with y = p (0xed, 0xff..0xff, 0x7f / 0xff) reduce
    // mod p to y = 0 (order-4 points (+/-i, 0)).
    let mut y_p_s0 = [0xffu8; 32];
    y_p_s0[0] = 0xed;
    y_p_s0[31] = 0x7f;

    let mut y_p_s1 = [0xffu8; 32];
    y_p_s1[0] = 0xed;
    y_p_s1[31] = 0xff;

    // Forged signature (R = identity (0, 1), S = 0).
    let mut sig_id_zero = [0u8; 64];
    sig_id_zero[0] = 0x01;

    // Forged signature with non-canonical R = y_p_plus_1_s0, S = 0.
    let mut sig_noncanon_r = [0u8; 64];
    sig_noncanon_r[0..32].copy_from_slice(&y_p_plus_1_s0);

    for pk in [y_p_plus_1_s0, y_p_plus_1_s1, y_p_s0, y_p_s1] {
        for b in 0u8..16 {
            let msg = [b];
            assert!(
                !ed25519_verify(&pk, &msg, &sig_id_zero),
                "non-canonical y>=p public key {pk:02x?} must be rejected (msg={b})"
            );
            assert!(
                !ed25519_verify(&pk, &msg, &sig_noncanon_r),
                "non-canonical y>=p public key & R must be rejected (msg={b})"
            );
        }
    }

    // Also verify non-canonical x=0 sign-bit-1 encodings in R are rejected.
    let mut x0_pos_s1 = [0u8; 32];
    x0_pos_s1[0] = 0x01;
    x0_pos_s1[31] = 0x80;
    let mut x0_neg_s1 = [0xffu8; 32];
    x0_neg_s1[0] = 0xec;
    x0_neg_s1[31] = 0xff;
    for r in [x0_pos_s1, x0_neg_s1, y_p_plus_1_s0, y_p_plus_1_s1, y_p_s0, y_p_s1] {
        let mut sig = [0u8; 64];
        sig[0..32].copy_from_slice(&r);
        // Valid RFC 8032 test 1 public key
        let pk1: [u8; 32] = [
            0xd7, 0x5a, 0x98, 0x01, 0x82, 0xb1, 0x0a, 0xb7, 0xd5, 0x4b, 0xfe, 0xd3, 0xc9, 0x64,
            0x07, 0x3a, 0x0e, 0xe1, 0x72, 0xf3, 0xda, 0xa6, 0x23, 0x25, 0xaf, 0x02, 0x1a, 0x68,
            0xf7, 0x07, 0x51, 0x1a,
        ];
        assert!(!ed25519_verify(&pk1, b"", &sig));
    }
}

// ============================================================================
// Finding #2: Top-level variants/ tolerance & strict UTF-8 inside dictation/
// ============================================================================
#[test]
fn r3_accel_top_level_variants_tolerates_files_and_dotfiles_but_fails_closed_inside_dictation() {
    const VALID_APPLE_JSON: &str = r#"{
  "format_version": 1,
  "vendor": "apple",
  "backend": "apple-ane-v1",
  "device": "/dev/accel/apple-ane",
  "fallback_device": "/dev/accel/accel0",
  "drm_driver_name": "ane",
  "max_total_bo_bytes": 268435456
}"#;

    let root = temp_dir("variants");
    let dir = root.join("apple/dictation");
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("apple-ane.json"), VALID_APPLE_JSON).unwrap();

    // Unrelated regular file and dotfile at top-level variants/ must be skipped cleanly.
    fs::write(root.join("README.txt"), b"shared variants directory").unwrap();
    fs::write(root.join(".keep"), b"").unwrap();

    let prof = load_accel_profile(&root)
        .expect("top-level non-dir files and dotfiles in variants/ must be tolerated")
        .expect("apple-ane.json must still load");
    assert_eq!(prof.vendor, "apple");

    // A symlink at top-level variants/ must still fail closed.
    let sym_root = temp_dir("variants-sym");
    let sym_target = temp_dir("variants-target");
    symlink(&sym_target, sym_root.join("apple")).unwrap();
    assert_eq!(
        load_accel_profile(&sym_root),
        Err(AccelProfileError::UnsafePath)
    );
    let _ = fs::remove_dir_all(&sym_root);
    let _ = fs::remove_dir_all(&sym_target);

    // Non-UTF-8 filename inside <vendor>/dictation/ must fail closed (strict mode).
    #[cfg(target_os = "linux")]
    {
        let bad_name = OsStr::from_bytes(b"bad_\xff.json");
        fs::write(dir.join(bad_name), b"{}").unwrap();
        assert_eq!(
            load_accel_profile(&root),
            Err(AccelProfileError::UnsafePath),
            "non-UTF-8 filename inside <vendor>/dictation/ must fail closed"
        );
    }

    let _ = fs::remove_dir_all(&root);
}

// ============================================================================
// Finding #5 (plan.rs): Step-produced output, non-overlapping host_consts,
// strict output.shape, and restricted (2, Nchw) singleton expansions
// ============================================================================
#[test]
fn r3_plan_rejects_non_step_output_overlapping_consts_bad_output_shape_and_2d_nchw_transpose() {
    let manifest = dummy_plan_manifest();

    // 1. plan.output pointing to a host_const (not produced by any step) must fail.
    let const_output_plan = r#"{
  "schema_version": "ane_bundle_v1",
  "frames": 8,
  "input": {"name": "input_features", "shape": [1, 8, 128], "dtype": "f32"},
  "output": {"name": "c0", "shape": [1, 2, 4], "dtype": "f32"},
  "host_consts": [
    {"name": "c0", "dtype": "f32", "shape": [1, 2, 4], "offset": 0, "bytes": 32}
  ],
  "steps": [
    {"kind": "ane", "id": 0, "anec": "sg_000.anec",
     "inputs": [{"name":"input_features","bar_slot":5,"logical_shape":[1,8,128],"nchw":[1,128,1,8],"storage":"seq_packed"}],
     "outputs": [{"name":"unused_out","bar_slot":4,"logical_shape":[1,2,4],"nchw":[1,4,1,2],"storage":"seq_packed"}]}
  ]
}"#;
    assert!(
        parse_bundle_plan(const_output_plan.as_bytes(), &manifest).is_err(),
        "plan.output naming a host_const instead of a step output must be rejected"
    );

    // 2. Overlapping host_consts [0, 32) and [16, 48) must fail.
    let overlap_consts_plan = r#"{
  "schema_version": "ane_bundle_v1",
  "frames": 8,
  "input": {"name": "input_features", "shape": [1, 8, 128], "dtype": "f32"},
  "output": {"name": "last_hidden_state", "shape": [1, 2, 4], "dtype": "f32"},
  "host_consts": [
    {"name": "c0", "dtype": "f32", "shape": [1, 1, 2, 4], "offset": 0, "bytes": 32},
    {"name": "c1", "dtype": "f32", "shape": [1, 1, 2, 4], "offset": 16, "bytes": 32}
  ],
  "steps": [
    {"kind": "ane", "id": 0, "anec": "sg_000.anec",
     "inputs": [{"name":"input_features","bar_slot":5,"logical_shape":[1,8,128],"nchw":[1,128,1,8],"storage":"seq_packed"}],
     "outputs": [{"name":"last_hidden_state","bar_slot":4,"logical_shape":[1,2,4],"nchw":[1,4,1,2],"storage":"seq_packed"}]}
  ]
}"#;
    assert!(
        parse_bundle_plan(overlap_consts_plan.as_bytes(), &manifest).is_err(),
        "overlapping host_consts byte ranges must be rejected"
    );

    // 3. Non-[1, T, D] / non-[T, D] output.shape (e.g. 4D [1, 1, 2, 4] or batch-2 [2, 1, 4]) must fail.
    for bad_shape in ["[1, 1, 2, 4]", "[2, 1, 4]", "[8]"] {
        let bad_out_plan = format!(
            r#"{{
  "schema_version": "ane_bundle_v1",
  "frames": 8,
  "input": {{"name": "input_features", "shape": [1, 8, 128], "dtype": "f32"}},
  "output": {{"name": "last_hidden_state", "shape": {bad_shape}, "dtype": "f32"}},
  "steps": [
    {{"kind": "ane", "id": 0, "anec": "sg_000.anec",
     "inputs": [{{"name":"input_features","bar_slot":5,"logical_shape":[1,8,128],"nchw":[1,128,1,8],"storage":"seq_packed"}}],
     "outputs": [{{"name":"last_hidden_state","bar_slot":4,"logical_shape":{bad_shape},"nchw":[1,1,2,4],"storage":"nchw"}}]}}
  ]
}}"#
        );
        assert_eq!(
            parse_bundle_plan(bad_out_plan.as_bytes(), &manifest).unwrap_err(),
            AccelError::ModelInvalid("plan_output_shape"),
            "output.shape {bad_shape} must be rejected"
        );
    }

    // 4. (2, StorageKind::Nchw) transposed or reshaped NCHW ([1, 4, 1, 2] or [2, 2, 1, 2] for [2, 4]) must fail.
    for bad_nchw in ["[1, 4, 1, 2]", "[2, 2, 1, 2]"] {
        let bad_2d_nchw = format!(
            r#"{{
  "schema_version": "ane_bundle_v1",
  "frames": 8,
  "input": {{"name": "input_features", "shape": [1, 8, 128], "dtype": "f32"}},
  "output": {{"name": "last_hidden_state", "shape": [2, 4], "dtype": "f32"}},
  "steps": [
    {{"kind": "ane", "id": 0, "anec": "sg_000.anec",
     "inputs": [{{"name":"input_features","bar_slot":5,"logical_shape":[1,8,128],"nchw":[1,128,1,8],"storage":"seq_packed"}}],
     "outputs": [{{"name":"last_hidden_state","bar_slot":4,"logical_shape":[2,4],"nchw":{bad_nchw},"storage":"nchw"}}]}}
  ]
}}"#
        );
        assert_eq!(
            parse_bundle_plan(bad_2d_nchw.as_bytes(), &manifest).unwrap_err(),
            AccelError::ModelInvalid("plan_surface_shape"),
            "2D nchw mapping [2,4] -> {bad_nchw} must be rejected"
        );
    }

    // Valid order-preserving singleton expansions of [2, 4] must succeed.
    for good_nchw in ["[1, 1, 2, 4]", "[1, 2, 1, 4]", "[1, 2, 4, 1]", "[2, 4, 1, 1]"] {
        let good_2d_nchw = format!(
            r#"{{
  "schema_version": "ane_bundle_v1",
  "frames": 8,
  "input": {{"name": "input_features", "shape": [1, 8, 128], "dtype": "f32"}},
  "output": {{"name": "last_hidden_state", "shape": [2, 4], "dtype": "f32"}},
  "steps": [
    {{"kind": "ane", "id": 0, "anec": "sg_000.anec",
     "inputs": [{{"name":"input_features","bar_slot":5,"logical_shape":[1,8,128],"nchw":[1,128,1,8],"storage":"seq_packed"}}],
     "outputs": [{{"name":"last_hidden_state","bar_slot":4,"logical_shape":[2,4],"nchw":{good_nchw},"storage":"nchw"}}]}}
  ]
}}"#
        );
        assert!(
            parse_bundle_plan(good_2d_nchw.as_bytes(), &manifest).is_ok(),
            "valid 2D nchw singleton expansion [2,4] -> {good_nchw} must succeed"
        );
    }
}

// ============================================================================
// Finding #5 (anec.rs): surface_layout enforces I/O BAR role & even plane_stride
// ============================================================================
#[test]
fn r3_anec_surface_layout_rejects_non_io_bar_role_and_odd_plane_stride() {
    let mut tiles = [0u32; ANEC_TILE_COUNT];
    let mut nchw = [[0u64; 6]; ANEC_TILE_COUNT];
    let mut bar_roles = [0u8; ANEC_TILE_COUNT];

    // Slot 4: valid input role, odd plane_stride (9 bytes, >= min 8, not % 2 == 0).
    tiles[4] = 64;
    nchw[4] = [1, 1, 1, 4, 9, 8];
    bar_roles[4] = BAR_ROLE_INPUT;

    // Slot 5: valid output role & strides.
    tiles[5] = 64;
    nchw[5] = [1, 1, 1, 4, 8, 8];
    bar_roles[5] = BAR_ROLE_OUTPUT;

    // Slot 6: BAR_ROLE_SCRATCH with populated tile & nchw.
    tiles[6] = 64;
    nchw[6] = [1, 1, 1, 4, 8, 8];
    bar_roles[6] = BAR_ROLE_SCRATCH;

    let hdr = AnecHeader {
        magic: ANEC_MAGIC,
        version: ANEC_VERSION,
        total_size: (ANEC_HEADER_SIZE + 64) as u64,
        td_size: 16,
        td_count: 1,
        tsk_size: 32,
        krn_size: 32,
        src_count: 1,
        dst_count: 1,
        tiles,
        nchw,
        bar_roles,
    };

    assert!(hdr.surface_layout(5).is_ok());
    assert!(
        hdr.surface_layout(4).is_err(),
        "odd plane_stride_bytes must be rejected by surface_layout"
    );
    assert!(
        hdr.surface_layout(6).is_err(),
        "non-I/O BAR role (SCRATCH) must be rejected by surface_layout"
    );
}

// ============================================================================
// Finding #5 (worker.rs): ExitStatus check & no unsafe FD 5 fallback on bad CLI
// ============================================================================
#[test]
fn r3_worker_exit_status_crash_converted_to_worker_crashed() {
    let dir = temp_dir("worker-crash");
    let script = dir.join("crash-worker.sh");
    fs::write(
        &script,
        "#!/bin/sh\nRFD=\"\"\nwhile [ $# -gt 0 ]; do\n  if [ \"$1\" = \"--result-fd\" ]; then RFD=\"$2\"; shift 2; else shift; fi\ndone\nprintf '{\"ok\":true,\"transcript\":\"bogus\",\"language\":\"en\",\"duration_ms\":1}' >&\"$RFD\"\nexit 42\n",
    )
    .unwrap();
    fs::set_permissions(&script, fs::Permissions::from_mode(0o755)).unwrap();

    let audio_path = dir.join("audio.pcm");
    fs::write(&audio_path, &[0u8; 640]).unwrap();
    let audio_fd = unsafe { OwnedFd::from_raw_fd(File::open(&audio_path).unwrap().into_raw_fd()) };
    let model_dir_fd = unsafe { OwnedFd::from_raw_fd(File::open(&dir).unwrap().into_raw_fd()) };

    let args = WorkerArgs {
        model_id: "m1".into(),
        language: "en".into(),
        sample_rate: 16_000,
        sample_count: 320,
        keys_dir: dir.clone(),
        profiles_root: dir.clone(),
        accel_device: None,
    };

    let outcome = spawn_worker_job(
        Some(&script),
        &args,
        audio_fd,
        model_dir_fd,
        Duration::from_secs(5),
        None,
    );
    assert_eq!(
        outcome,
        WorkerOutcome::Error {
            error: "Failed".into(),
            code: "worker_crashed".into(),
        },
        "non-zero exit after writing ok:true must be converted to worker_crashed"
    );

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn r3_worker_cli_error_without_result_fd_does_not_write_to_fd5() {
    let mut pfds = [-1 as libc::c_int; 2];
    assert_eq!(unsafe { libc::pipe(pfds.as_mut_ptr()) }, 0);
    let read_end = unsafe { OwnedFd::from_raw_fd(pfds[0]) };
    let write_end = unsafe { OwnedFd::from_raw_fd(pfds[1]) };
    let w_raw = std::os::fd::AsRawFd::as_raw_fd(&write_end);

    let mut cmd = Command::new(env!("CARGO_BIN_EXE_rouge-dictation"));
    cmd.args(["--worker", "--bogus-flag"])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());

    // Place our probe pipe at FD 5 without passing --result-fd.
    unsafe {
        cmd.pre_exec(move || {
            if w_raw != 5 && libc::dup2(w_raw, 5) < 0 {
                return Err(std::io::Error::last_os_error());
            }
            if libc::fcntl(5, libc::F_SETFD, 0) < 0 {
                return Err(std::io::Error::last_os_error());
            }
            Ok(())
        });
    }

    let mut child = cmd.spawn().unwrap();
    drop(write_end);
    let status = child.wait().unwrap();
    assert!(!status.success());

    let mut probe = Vec::new();
    File::from(read_end).read_to_end(&mut probe).unwrap();
    assert!(
        probe.is_empty(),
        "CLI error without explicit --result-fd must NEVER fabricate File from FD 5 (got: {:?})",
        String::from_utf8_lossy(&probe)
    );
}

// ============================================================================
// Finding #3: Active-seat re-verification before Transcribe dispatch (VT-switch TOCTOU)
// ============================================================================
#[test]
fn r3_transcribe_rechecks_active_seat_after_accept_closing_vt_switch_toctou() {
    let dir = temp_dir("vt-switch");
    let audio_path = dir.join("audio.pcm");
    fs::write(&audio_path, &[0u8; 640]).unwrap();
    let audio_file = File::open(&audio_path).unwrap();

    // Seat switches from uid 1000 (on accept) to uid 1001 (before Transcribe dispatch),
    // and in a second run switches to None (locked / no active seat).
    for second_seat in [
        Some(AtScreen {
            uid: 1001,
            class: "user".into(),
        }),
        None,
    ] {
        let calls = Arc::new(AtomicUsize::new(0));
        let calls_c = calls.clone();
        let second = second_seat.clone();
        let svc = Arc::new(DictationService::new(ServiceConfig {
            models_root: dir.join("models"),
            keys_dir: dir.join("keys"),
            profiles_root: dir.join("profiles"),
            accel_device: None,
            screen_lookup: ScreenLookup::Dynamic(Arc::new(move || {
                if calls_c.fetch_add(1, Ordering::SeqCst) == 0 {
                    Some(AtScreen {
                        uid: 1000,
                        class: "user".into(),
                    })
                } else {
                    second.clone()
                }
            })),
            job_timeout: Duration::from_secs(2),
            worker_exe: None,
        }));

        let caller = VerifiedCaller {
            uid: 1000,
            kind: CallerKind::UserUnsandboxed,
        };
        let (client, server) = UnixStream::pair().unwrap();
        let svc_c = svc.clone();
        let t = thread::spawn(move || svc_c.handle_connection(server, caller));

        let req = r#"{"method":"com.rougeos.Dictation.Transcribe","parameters":{"model_id":"m1","language":"en","sample_rate":16000,"sample_count":320}}"#;
        send_varlink_with_fds(&client, req.as_bytes(), &[audio_file.as_fd()]).unwrap();
        let (raw, _) =
            read_varlink_with_fds(&client, MESSAGE_MAX, Duration::from_secs(5)).unwrap();
        t.join().unwrap();

        let v = parse_json_object(&raw).unwrap();
        assert_eq!(
            v.get_str("error").unwrap(),
            "com.rougeos.Dictation.NotAllowed",
            "VT switch between accept and Transcribe must return NotAllowed (second_seat={second_seat:?})"
        );
        assert!(
            calls.load(Ordering::SeqCst) >= 2,
            "screen_lookup must be queried on accept AND re-checked before Transcribe"
        );
    }

    let _ = fs::remove_dir_all(&dir);
}

// ============================================================================
// Finding #4 & static source guards
// ============================================================================
#[test]
fn r3_static_bst_unit_and_hardening_guards() {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let bst_path = manifest_dir.join("../../elements/services/dictation/dictation.bst");
    if bst_path.exists() {
        let bst = fs::read_to_string(&bst_path).unwrap();
        assert!(
            bst.contains("s[1] == 11")
                || bst.contains("sh_type == 11")
                || bst.contains("SHT_DYNSYM"),
            "dictation.bst pre-strip audit must inspect SHT_DYNSYM (sh_type == 11) as well as SHT_SYMTAB"
        );
        assert!(
            bst.contains("'sign_manifest'"),
            "dictation.bst post-strip grep guard must include 'sign_manifest'"
        );
    }

    let unit = fs::read_to_string(manifest_dir.join("units/rouge-dictation.service")).unwrap();
    assert!(
        unit.contains("334.9 MiB"),
        "rouge-dictation.service MemoryMax=2G comment must cite the 334.9 MiB peak RSS measurement"
    );

    let accel_src = fs::read_to_string(manifest_dir.join("src/accel.rs")).unwrap();
    assert!(
        accel_src.contains("crate::log!"),
        "src/accel.rs resolve_backend must log profile validation errors before falling back"
    );

    let lib_src = fs::read_to_string(manifest_dir.join("src/lib.rs")).unwrap();
    assert!(
        !lib_src.contains("(sample_count as usize) * 2"),
        "src/lib.rs must use checked_mul(2) instead of unchecked cast multiply"
    );

    let worker_src = fs::read_to_string(manifest_dir.join("src/worker.rs")).unwrap();
    assert!(
        !worker_src.contains("peek_result_fd"),
        "src/worker.rs must remove unsafe peek_result_fd"
    );
}
