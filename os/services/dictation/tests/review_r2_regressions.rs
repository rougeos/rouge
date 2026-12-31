// SPDX-License-Identifier: GPL-3.0-only
//! Red-before-fix regression tests for Round 2 polish findings.

use rouge_dictation::decoder::{DecoderModel, CAD2_MAGIC, CAD2_VERSION};
use rouge_dictation::ipc::{
    parse_json_object, read_varlink_with_fds, send_varlink_with_fds, MESSAGE_MAX,
};
use rouge_dictation::math::f32_to_f16;
use rouge_dictation::policy::{CallerKind, VerifiedCaller};
use rouge_dictation::screen::AtScreen;
use rouge_dictation::{DictationService, ScreenLookup, ServiceConfig};

use std::fs;
use std::io::Write;
use std::net::Shutdown;
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::sync::Arc;
use std::thread;
use std::time::Duration;

fn minimal_never_eos_cad2() -> Vec<u8> {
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
    for v in 0..vocab {
        for d in 0..hidden {
            let val = if v == 10 && d == 0 { 2.0f32 } else { 0.01f32 };
            out.extend_from_slice(&f32_to_f16(val).to_le_bytes());
        }
    }
    for _ in 0..hidden {
        out.extend_from_slice(&1.0f32.to_le_bytes());
    }
    for _ in 0..(7 * hidden) {
        out.extend_from_slice(&1.0f32.to_le_bytes());
    }
    for _ in 0..(2 * hidden * enc_dim + 9 * hidden * hidden) {
        out.extend_from_slice(&f32_to_f16(0.0).to_le_bytes());
    }
    out
}

fn user_caller() -> VerifiedCaller {
    VerifiedCaller {
        uid: 1000,
        kind: CallerKind::UserUnsandboxed,
    }
}

fn call_raw(svc: &Arc<DictationService>, req_json: &str) -> String {
    let (client, server) = UnixStream::pair().unwrap();
    let svc_c = svc.clone();
    let t = thread::spawn(move || svc_c.handle_connection(server, user_caller()));
    send_varlink_with_fds(&client, req_json.as_bytes(), &[]).unwrap();
    let (raw, _) = read_varlink_with_fds(&client, MESSAGE_MAX, Duration::from_secs(5)).unwrap();
    t.join().unwrap();
    String::from_utf8(raw).unwrap()
}

// Item #5: Varlink MethodNotFound includes {"method": ...}, optional false flags accepted,
// true flags rejected, and truncated unterminated frame replies BadRequest ().
#[test]
fn r2_varlink_interop_method_not_found_flags_and_truncated_eof() {
    let svc = Arc::new(DictationService::new(ServiceConfig {
        models_root: PathBuf::from("/nonexistent/models"),
        keys_dir: PathBuf::from("/nonexistent/keys"),
        profiles_root: PathBuf::from("/nonexistent/profiles"),
        accel_device: None,
        screen_lookup: ScreenLookup::Fixed(Some(AtScreen {
            uid: 1000,
            class: "user".into(),
        })),
        job_timeout: Duration::from_secs(2),
        worker_exe: None,
    }));

    // 1. MethodNotFound must carry {"method": "<name>"} per Varlink spec.
    let resp = call_raw(&svc, r#"{"method":"com.rougeos.Dictation.NoSuchMethod","parameters":{}}"#);
    let v = parse_json_object(resp.as_bytes()).unwrap();
    assert_eq!(v.get_str("error").unwrap(), "org.varlink.service.MethodNotFound");
    assert_eq!(
        v.get("parameters").unwrap().get_str("method").unwrap(),
        "com.rougeos.Dictation.NoSuchMethod",
        "MethodNotFound must include method parameter: {resp}"
    );

    // 2. Optional more/oneway/upgrade = false must be accepted.
    let ok = call_raw(
        &svc,
        r#"{"method":"com.rougeos.Dictation.GetStatus","parameters":{},"more":false,"oneway":false,"upgrade":false}"#,
    );
    let ov = parse_json_object(ok.as_bytes()).unwrap();
    assert!(ov.get("parameters").is_ok() && ov.get_opt("error").unwrap().is_none(), "{ok}");

    // 3. more/oneway/upgrade = true must be rejected with BadRequest.
    for flag in ["more", "oneway", "upgrade"] {
        let bad = call_raw(
            &svc,
            &format!(r#"{{"method":"com.rougeos.Dictation.GetStatus","parameters":{{}},"{flag}":true}}"#),
        );
        let bv = parse_json_object(bad.as_bytes()).unwrap();
        assert_eq!(bv.get_str("error").unwrap(), "com.rougeos.Dictation.BadRequest", "{bad}");
    }

    // 4. Truncated non-empty frame without trailing NUL must receive BadRequest () before close.
    let (mut client, server) = UnixStream::pair().unwrap();
    let svc_c = svc.clone();
    let t = thread::spawn(move || svc_c.handle_connection(server, user_caller()));
    client.write_all(b"{\"method\":\"com.rougeos.Dictation.GetStatus\"").unwrap();
    client.shutdown(Shutdown::Write).unwrap();
    let (raw, _) = read_varlink_with_fds(&client, MESSAGE_MAX, Duration::from_secs(2))
        .expect("truncated frame should receive BadRequest () reply before close");
    t.join().unwrap();
    let tv = parse_json_object(&raw).unwrap();
    assert_eq!(tv.get_str("error").unwrap(), "com.rougeos.Dictation.BadRequest");
}

// Item #6: Decoder hitting max_new_tokens without EOS returns Err("decode_limit").
#[test]
fn r2_decoder_max_new_tokens_without_eos_returns_error() {
    let cad2 = minimal_never_eos_cad2();
    let model = DecoderModel::from_packed_bytes(&cad2).unwrap();
    let res = model.greedy_decode_with_eos(&vec![0.1f32; 2 * 4], 2, &[4, 5], 3, 1, 3);
    assert!(
        res.is_err(),
        "reaching max_new_tokens without EOS must return Err instead of silently truncating: {res:?}"
    );
}

// Items #1, #2, #3, #4, #7 static source & doc checks.
#[test]
fn r2_static_hardening_and_doc_checks() {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let worker_src = fs::read_to_string(manifest_dir.join("src/worker.rs")).unwrap();
    assert!(
        !worker_src.contains("let _ = libc::syscall(\n            libc::SYS_close_range"),
        "prepare_worker_fds must check SYS_close_range return value and fail closed"
    );
    assert!(
        worker_src.contains("libc::pipe2("),
        "create_cloexec_pipe must use pipe2(O_CLOEXEC) on Linux"
    );
    let apple_ane_mod = fs::read_to_string(manifest_dir.join("src/backends/apple_ane/mod.rs")).unwrap();
    assert!(
        apple_ane_mod.contains("no_encoder_subgraphs"),
        "AppleAneBackend::run_encoder must guard empty encoder_subgraphs"
    );

    let ane_src = fs::read_to_string(manifest_dir.join("src/backends/apple_ane/uapi.rs")).unwrap();
    assert!(
        ane_src.contains("DRM_IOCTL_VERSION"),
        "AneDevice::open_with_config must verify DRM driver name via DRM_IOCTL_VERSION first"
    );

    let ipc_src = fs::read_to_string(manifest_dir.join("src/ipc.rs")).unwrap();
    assert!(
        ipc_src.contains("accmode != libc::O_RDONLY && accmode != libc::O_RDWR"),
        "validate_audio_fd must reject all non-readable O_ACCMODE values (including 3)"
    );

    let idl = fs::read_to_string(manifest_dir.join("com.rougeos.Dictation.varlink")).unwrap();
    assert!(
        idl.contains("close their write end"),
        "varlink IDL should document FIFO writer close guidance"
    );
    assert!(
        idl.contains("SHA-256 verification runs on Transcribe"),
        "varlink IDL should document GetStatus vs Transcribe verification scope"
    );
    assert!(
        idl.contains("10 ms hop (160 samples)"),
        "varlink IDL should document 10 ms hop (160 samples) STFT framing"
    );
}
