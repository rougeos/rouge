// SPDX-License-Identifier: GPL-3.0-only
//! One-shot isolated worker subprocess runner and execution pipeline.
//!
//! Each `Transcribe` request spawns a fresh `rouge-dictation --worker` process
//! that inherits ONLY three validated descriptors passed explicitly via
//! `--audio-fd`, `--model-dir-fd`, and `--result-fd`, while all other FDs `>= 3`
//! (including Rust's internal exec-error pipe) are marked `FD_CLOEXEC` via
//! `CLOSE_RANGE_CLOEXEC` so `execve` closes them atomically without breaking
//! spawn error reporting.
//!
//! The parent monitors both the result pipe and client socket in a single
//! dual-FD `poll()`, enforces the wall-clock deadline and client-disconnect
//! cancellation with `SIGKILL` + `wait`, and the worker exits immediately upon
//! completion so all accelerator BOs and model weights are released by the OS.

use crate::anec::parse_anec_header;
use crate::ane_uapi::{
    accelerator_matches_chip_family, linux_client::AneDevice, AneError, DEFAULT_ACCEL_DEVICE,
};
use crate::decoder::DecoderModel;
use crate::ipc::{
    is_valid_language, is_valid_model_id, peer_has_left, read_exact_audio_fd, MAX_SAMPLE_COUNT,
    MIN_SAMPLE_COUNT, REQUIRED_SAMPLE_RATE,
};
use crate::json;
use crate::math::{f16_to_f32, f32_to_f16};
use crate::mel::{extract_mel_features, pcm16le_to_f32, DEFAULT_DITHER, HOP_LENGTH, N_MELS};
use crate::models::{
    load_pinned_keys, load_verified_file, verify_manifest_in_dir, ModelError, ModelManifest,
    DEFAULT_KEYS_DIR,
};
use crate::tokenizer::Tokenizer;

use std::fs::File;
use std::io::{self, Write};
use std::os::fd::{AsFd, AsRawFd, BorrowedFd, FromRawFd, OwnedFd, RawFd};
use std::os::unix::net::UnixStream;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

pub const WORKER_AUDIO_FD: RawFd = 3;
pub const WORKER_MODEL_DIR_FD: RawFd = 4;
pub const WORKER_RESULT_FD: RawFd = 5;

const RESULT_MAX_BYTES: usize = 64 * 1024;
const MAX_DECODE_TOKENS: usize = 512;
const WORKER_DECODER_THREADS: usize = 4;

#[cfg(target_os = "linux")]
const CLOSE_RANGE_CLOEXEC: usize = 4;

#[derive(Debug, Clone)]
pub struct WorkerArgs {
    pub model_id: String,
    pub language: String,
    pub sample_rate: u32,
    pub sample_count: u32,
    pub keys_dir: PathBuf,
    pub accel_device: String,
}

#[derive(Debug, Clone)]
struct WorkerCliArgs {
    args: WorkerArgs,
    audio_fd: RawFd,
    model_dir_fd: RawFd,
    result_fd: RawFd,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WorkerOutcome {
    Ok {
        transcript: String,
        language: String,
        duration_ms: u64,
    },
    Error {
        error: String,
        code: String,
    },
    Timeout,
    ClientDisconnected,
}

#[cfg(target_os = "linux")]
fn create_cloexec_pipe() -> io::Result<(OwnedFd, OwnedFd)> {
    let mut fds = [-1 as libc::c_int; 2];
    // SAFETY: Linux pipe2 atomically creates a pipe with O_CLOEXEC set.
    if unsafe { libc::pipe2(fds.as_mut_ptr(), libc::O_CLOEXEC) } != 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: newly created pipe descriptors owned by us.
    let read_fd = unsafe { OwnedFd::from_raw_fd(fds[0]) };
    let write_fd = unsafe { OwnedFd::from_raw_fd(fds[1]) };
    Ok((read_fd, write_fd))
}

#[cfg(not(target_os = "linux"))]
fn create_cloexec_pipe() -> io::Result<(OwnedFd, OwnedFd)> {
    let mut fds = [-1 as libc::c_int; 2];
    // SAFETY: POSIX pipe fills two ints.
    if unsafe { libc::pipe(fds.as_mut_ptr()) } != 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: newly created pipe descriptors.
    let read_fd = unsafe { OwnedFd::from_raw_fd(fds[0]) };
    let write_fd = unsafe { OwnedFd::from_raw_fd(fds[1]) };
    for fd in [read_fd.as_raw_fd(), write_fd.as_raw_fd()] {
        let flags = unsafe { libc::fcntl(fd, libc::F_GETFD) };
        if flags < 0 || unsafe { libc::fcntl(fd, libc::F_SETFD, flags | libc::FD_CLOEXEC) } != 0 {
            return Err(io::Error::last_os_error());
        }
    }
    Ok((read_fd, write_fd))
}

/// Ensure an `OwnedFd` has descriptor number `>= 3` (never colliding with
/// stdin/stdout/stderr setup during `Command::spawn`).
fn ensure_fd_ge_3(fd: OwnedFd) -> io::Result<OwnedFd> {
    if fd.as_raw_fd() >= 3 {
        return Ok(fd);
    }
    // SAFETY: F_DUPFD_CLOEXEC creates a new FD >= 3 with FD_CLOEXEC set.
    let moved = unsafe { libc::fcntl(fd.as_raw_fd(), libc::F_DUPFD_CLOEXEC, 3) };
    if moved < 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: newly duplicated FD owned by us; original `fd` closes on drop.
    Ok(unsafe { OwnedFd::from_raw_fd(moved) })
}

/// Async-signal-safe `pre_exec` hook: mark every descriptor `>= 3` as
/// `FD_CLOEXEC` (leaving Rust's internal exec-error pipe open until `execve`
/// succeeds!) and clear `FD_CLOEXEC` on ONLY the three explicit worker FDs.
unsafe fn prepare_worker_fds(a: RawFd, b: RawFd, c: RawFd) -> io::Result<()> {
    #[cfg(target_os = "linux")]
    {
        // CLOSE_RANGE_CLOEXEC ensures no unrelated FD leaks across exec while
        // preserving std::process::Command's internal O_CLOEXEC error pipe.
        // Fail closed if the kernel rejects close_range.
        if libc::syscall(
            libc::SYS_close_range,
            3usize,
            u32::MAX as usize,
            CLOSE_RANGE_CLOEXEC,
        ) != 0
        {
            return Err(io::Error::last_os_error());
        }
    }
    for fd in [a, b, c] {
        if libc::fcntl(fd, libc::F_SETFD, 0) < 0 {
            return Err(io::Error::last_os_error());
        }
    }
    Ok(())
}

/// Spawn a 1-shot worker subprocess, monitor its result pipe + deadline + client
/// liveness via a single dual-FD `poll()`, and `SIGKILL` + reap it on timeout or
/// client disconnect.
pub fn spawn_worker_job(
    worker_exe: Option<&Path>,
    args: &WorkerArgs,
    audio_fd: OwnedFd,
    model_dir_fd: OwnedFd,
    timeout: Duration,
    client_stream: Option<&UnixStream>,
) -> WorkerOutcome {
    let exe = match worker_exe {
        Some(p) => p.to_path_buf(),
        None => match std::env::current_exe() {
            Ok(p) => p,
            Err(_) => {
                return WorkerOutcome::Error {
                    error: "Failed".into(),
                    code: "worker_exe".into(),
                }
            }
        },
    };

    let (read_fd, write_fd) = match create_cloexec_pipe() {
        Ok(p) => p,
        Err(_) => {
            return WorkerOutcome::Error {
                error: "Failed".into(),
                code: "pipe_failed".into(),
            }
        }
    };

    let (audio_fd, model_dir_fd, write_fd) = match (
        ensure_fd_ge_3(audio_fd),
        ensure_fd_ge_3(model_dir_fd),
        ensure_fd_ge_3(write_fd),
    ) {
        (Ok(a), Ok(m), Ok(w)) => (a, m, w),
        _ => {
            return WorkerOutcome::Error {
                error: "Failed".into(),
                code: "fd_setup".into(),
            }
        }
    };

    let a_raw = audio_fd.as_raw_fd();
    let m_raw = model_dir_fd.as_raw_fd();
    let w_raw = write_fd.as_raw_fd();

    let mut cmd = Command::new(exe);
    cmd.arg("--worker")
        .arg("--model-id")
        .arg(&args.model_id)
        .arg("--language")
        .arg(&args.language)
        .arg("--sample-rate")
        .arg(args.sample_rate.to_string())
        .arg("--sample-count")
        .arg(args.sample_count.to_string())
        .arg("--keys-dir")
        .arg(&args.keys_dir)
        .arg("--accel-device")
        .arg(&args.accel_device)
        .arg("--audio-fd")
        .arg(a_raw.to_string())
        .arg("--model-dir-fd")
        .arg(m_raw.to_string())
        .arg("--result-fd")
        .arg(w_raw.to_string())
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::inherit());

    // SAFETY: prepare_worker_fds calls only async-signal-safe syscalls/fcntl,
    // and `a_raw`, `m_raw`, `w_raw` are distinct open FDs >= 3 created before
    // `Command::spawn` allocates its internal error pipe.
    unsafe {
        cmd.pre_exec(move || prepare_worker_fds(a_raw, m_raw, w_raw));
    }

    let mut child = match cmd.spawn() {
        Ok(c) => c,
        Err(_) => {
            return WorkerOutcome::Error {
                error: "Failed".into(),
                code: "worker_spawn".into(),
            }
        }
    };

    // Parent drops its copies of the child's FDs immediately so EOF is observed on exit.
    drop(write_fd);
    drop(audio_fd);
    drop(model_dir_fd);

    let deadline = Instant::now() + timeout;
    let mut out_buf = Vec::new();
    let mut chunk = [0u8; 4096];

    loop {
        if let Some(stream) = client_stream {
            if peer_has_left(stream) {
                let _ = child.kill();
                let _ = child.wait();
                return WorkerOutcome::ClientDisconnected;
            }
        }
        let Some(left) = deadline.checked_duration_since(Instant::now()) else {
            let _ = child.kill();
            let _ = child.wait();
            return WorkerOutcome::Timeout;
        };

        let wait_ms = left.as_millis().clamp(1, libc::c_int::MAX as u128) as libc::c_int;
        let mut pfds = [
            libc::pollfd {
                fd: read_fd.as_raw_fd(),
                events: libc::POLLIN,
                revents: 0,
            },
            libc::pollfd {
                fd: client_stream.map_or(-1, AsRawFd::as_raw_fd),
                events: 0,
                revents: 0,
            },
        ];
        let nfds: libc::nfds_t = if client_stream.is_some() { 2 } else { 1 };
        // SAFETY: `pfds[..nfds]` holds valid pollfd structs.
        let pr = unsafe { libc::poll(pfds.as_mut_ptr(), nfds, wait_ms) };
        if pr < 0 {
            if io::Error::last_os_error().kind() == io::ErrorKind::Interrupted {
                continue;
            }
            let _ = child.kill();
            let _ = child.wait();
            return WorkerOutcome::Error {
                error: "Failed".into(),
                code: "worker_poll".into(),
            };
        }
        if pr == 0 {
            continue;
        }
        if nfds == 2
            && (pfds[1].revents & (libc::POLLHUP | libc::POLLERR | libc::POLLNVAL)) != 0
        {
            let _ = child.kill();
            let _ = child.wait();
            return WorkerOutcome::ClientDisconnected;
        }
        if pfds[0].revents == 0 {
            continue;
        }

        // SAFETY: reads into our stack buffer.
        let n = unsafe { libc::read(read_fd.as_raw_fd(), chunk.as_mut_ptr().cast(), chunk.len()) };
        if n < 0 {
            let err = io::Error::last_os_error();
            if matches!(err.kind(), io::ErrorKind::Interrupted | io::ErrorKind::WouldBlock) {
                continue;
            }
            let _ = child.kill();
            let _ = child.wait();
            return WorkerOutcome::Error {
                error: "Failed".into(),
                code: "worker_read".into(),
            };
        }
        if n == 0 {
            break;
        }
        let got = n as usize;
        if out_buf.len() + got > RESULT_MAX_BYTES {
            let _ = child.kill();
            let _ = child.wait();
            return WorkerOutcome::Error {
                error: "Failed".into(),
                code: "worker_output_too_large".into(),
            };
        }
        out_buf.extend_from_slice(&chunk[..got]);
    }

    // Reap worker with remaining budget; kill if it somehow lingered after closing pipe.
    loop {
        match child.try_wait() {
            Ok(Some(_status)) => break,
            Ok(None) => {
                if Instant::now() >= deadline {
                    let _ = child.kill();
                    let _ = child.wait();
                    return WorkerOutcome::Timeout;
                }
                std::thread::sleep(Duration::from_millis(5));
            }
            Err(_) => {
                let _ = child.kill();
                let _ = child.wait();
                break;
            }
        }
    }

    parse_worker_result(&out_buf)
}

pub fn parse_worker_result(bytes: &[u8]) -> WorkerOutcome {
    let Ok(text) = std::str::from_utf8(bytes) else {
        return WorkerOutcome::Error {
            error: "Failed".into(),
            code: "worker_bad_output".into(),
        };
    };
    let Ok(v) = json::parse(text) else {
        return WorkerOutcome::Error {
            error: "Failed".into(),
            code: "worker_bad_output".into(),
        };
    };
    match v.get_bool("ok") {
        Ok(true) => {
            let Ok(transcript) = v.get_str("transcript") else {
                return WorkerOutcome::Error {
                    error: "Failed".into(),
                    code: "worker_bad_output".into(),
                };
            };
            let Ok(language) = v.get_str("language") else {
                return WorkerOutcome::Error {
                    error: "Failed".into(),
                    code: "worker_bad_output".into(),
                };
            };
            let Ok(duration_ms) = v.get_u64("duration_ms") else {
                return WorkerOutcome::Error {
                    error: "Failed".into(),
                    code: "worker_bad_output".into(),
                };
            };
            WorkerOutcome::Ok {
                transcript: transcript.to_string(),
                language: language.to_string(),
                duration_ms,
            }
        }
        Ok(false) => {
            let error = v.get_str("error").unwrap_or("Failed").to_string();
            if error == "Timeout" {
                return WorkerOutcome::Timeout;
            }
            let code = v.get_str("code").unwrap_or("worker_failed").to_string();
            WorkerOutcome::Error { error, code }
        }
        Err(_) => WorkerOutcome::Error {
            error: "Failed".into(),
            code: "worker_bad_output".into(),
        },
    }
}

fn write_worker_result(mut result_file: File, outcome: &WorkerOutcome) {
    let payload = match outcome {
        WorkerOutcome::Ok {
            transcript,
            language,
            duration_ms,
        } => format!(
            "{{\"ok\":true,\"transcript\":{},\"language\":{},\"duration_ms\":{}}}",
            json::encode_string(transcript),
            json::encode_string(language),
            duration_ms
        ),
        WorkerOutcome::Error { error, code } => format!(
            "{{\"ok\":false,\"error\":{},\"code\":{}}}",
            json::encode_string(error),
            json::encode_string(code)
        ),
        WorkerOutcome::Timeout => "{\"ok\":false,\"error\":\"Timeout\"}".into(),
        WorkerOutcome::ClientDisconnected => {
            "{\"ok\":false,\"error\":\"Failed\",\"code\":\"disconnected\"}".into()
        }
    };
    let _ = result_file.write_all(payload.as_bytes());
    let _ = result_file.flush();
}

/// Core verified worker execution pipeline.
///
/// Streams model files one-by-one from `model_dir_fd` after verifying the
/// Ed25519 manifest signature, dropping raw byte buffers immediately after
/// parsing or hardware execution to keep peak RSS well below `MemoryMax=2G`.
pub(crate) fn execute_worker_pipeline<E>(
    args: &WorkerArgs,
    audio_fd: OwnedFd,
    model_dir_fd: OwnedFd,
    run_encoder: E,
) -> WorkerOutcome
where
    E: FnOnce(
        BorrowedFd<'_>,
        &ModelManifest,
        &[f32],
        usize,
        usize,
    ) -> Result<(Vec<f32>, usize), (&'static str, &'static str)>,
{
    let started = Instant::now();
    if !is_valid_model_id(&args.model_id) {
        return WorkerOutcome::Error {
            error: "InvalidParameter".into(),
            code: "model_id".into(),
        };
    }
    if !is_valid_language(&args.language) {
        return WorkerOutcome::Error {
            error: "InvalidParameter".into(),
            code: "language".into(),
        };
    }
    if args.sample_rate != REQUIRED_SAMPLE_RATE {
        return WorkerOutcome::Error {
            error: "InvalidParameter".into(),
            code: "sample_rate".into(),
        };
    }
    if !(MIN_SAMPLE_COUNT..=MAX_SAMPLE_COUNT).contains(&args.sample_count) {
        return WorkerOutcome::Error {
            error: "InvalidParameter".into(),
            code: "sample_count".into(),
        };
    }

    let expected_bytes = (args.sample_count as usize) * 2;
    let raw_pcm = match read_exact_audio_fd(audio_fd.as_fd(), expected_bytes, Duration::from_secs(10))
    {
        Ok(b) => b,
        Err(code) => {
            return WorkerOutcome::Error {
                error: "InvalidParameter".into(),
                code: code.into(),
            }
        }
    };
    drop(audio_fd);

    let samples = match pcm16le_to_f32(&raw_pcm) {
        Ok(s) => s,
        Err(_) => {
            return WorkerOutcome::Error {
                error: "InvalidParameter".into(),
                code: "audio_format".into(),
            }
        }
    };
    drop(raw_pcm);

    let keys = load_pinned_keys(&args.keys_dir);
    let manifest = match verify_manifest_in_dir(model_dir_fd.as_fd(), &args.model_id, &keys) {
        Ok(m) => m,
        Err(ModelError::NotFound) => {
            return WorkerOutcome::Error {
                error: "ModelNotFound".into(),
                code: "not_found".into(),
            }
        }
        Err(ModelError::Invalid(code)) => {
            return WorkerOutcome::Error {
                error: "ModelInvalid".into(),
                code: code.into(),
            }
        }
    };

    // Reject recordings whose valid mel frame count exceeds the compiled model's
    // fixed encoder frame capacity (never silently truncate audio).
    if samples.len() / HOP_LENGTH > manifest.mel_frames {
        return WorkerOutcome::Error {
            error: "InvalidParameter".into(),
            code: "audio_too_long".into(),
        };
    }
    let mel = match extract_mel_features(&samples, Some(manifest.mel_frames), DEFAULT_DITHER) {
        Ok(m) => m,
        Err(_) => {
            return WorkerOutcome::Error {
                error: "InvalidParameter".into(),
                code: "audio_too_long".into(),
            }
        }
    };
    drop(samples);

    // Load & parse tokenizer, then drop raw JSON bytes immediately.
    let tokenizer = {
        let tok_bytes = match load_verified_file(
            model_dir_fd.as_fd(),
            &manifest,
            &manifest.tokenizer_json,
        ) {
            Ok(b) => b,
            Err(ModelError::NotFound) => {
                return WorkerOutcome::Error {
                    error: "ModelNotFound".into(),
                    code: "not_found".into(),
                }
            }
            Err(ModelError::Invalid(code)) => {
                return WorkerOutcome::Error {
                    error: "ModelInvalid".into(),
                    code: code.into(),
                }
            }
        };
        match Tokenizer::from_bytes_with_eos(&tok_bytes, manifest.eos_token_id) {
            Ok(t) => t,
            Err(_) => {
                return WorkerOutcome::Error {
                    error: "ModelInvalid".into(),
                    code: "tokenizer_invalid".into(),
                }
            }
        }
    };

    let prompt_ids = match tokenizer.build_prompt_with_languages(
        &args.language,
        "verbatim",
        true,
        manifest.supported_languages.as_deref(),
    ) {
        Ok(ids) => ids,
        Err(_) => {
            return WorkerOutcome::Error {
                error: "InvalidParameter".into(),
                code: "language".into(),
            }
        }
    };

    // Load & parse decoder weights, then drop raw CAD2 bytes immediately.
    let decoder = {
        let dec_bytes = match load_verified_file(
            model_dir_fd.as_fd(),
            &manifest,
            &manifest.decoder_cad2,
        ) {
            Ok(b) => b,
            Err(ModelError::NotFound) => {
                return WorkerOutcome::Error {
                    error: "ModelNotFound".into(),
                    code: "not_found".into(),
                }
            }
            Err(ModelError::Invalid(code)) => {
                return WorkerOutcome::Error {
                    error: "ModelInvalid".into(),
                    code: code.into(),
                }
            }
        };
        match DecoderModel::from_packed_bytes(&dec_bytes) {
            Ok(d) => d,
            Err(_) => {
                return WorkerOutcome::Error {
                    error: "ModelInvalid".into(),
                    code: "decoder_invalid".into(),
                }
            }
        }
    };

    // Cross-check tokenizer vocabulary, EOS ID, and declared encoder dim against decoder.
    if tokenizer.id_to_token.len() > decoder.cfg.vocab_size
        || (tokenizer.eos_token_id as usize) >= decoder.cfg.vocab_size
    {
        return WorkerOutcome::Error {
            error: "ModelInvalid".into(),
            code: "vocab_mismatch".into(),
        };
    }
    if let Some(enc_dim) = manifest.enc_dim {
        if enc_dim != decoder.cfg.enc_proj_size {
            return WorkerOutcome::Error {
                error: "ModelInvalid".into(),
                code: "enc_dim_mismatch".into(),
            };
        }
    }

    // Stream encoder subgraphs one-by-one from `model_dir_fd`.
    let (enc_hidden, t_enc) = match run_encoder(
        model_dir_fd.as_fd(),
        &manifest,
        &mel.data,
        mel.frames,
        decoder.cfg.enc_proj_size,
    ) {
        Ok(out) => out,
        Err((error, code)) => {
            return WorkerOutcome::Error {
                error: error.into(),
                code: code.into(),
            }
        }
    };
    drop(mel);
    drop(model_dir_fd);

    if let Some(expected_frames) = manifest.enc_frames {
        if t_enc != expected_frames {
            return WorkerOutcome::Error {
                error: "Failed".into(),
                code: "accel_output_shape".into(),
            };
        }
    }

    let generated = match decoder.greedy_decode_with_eos(
        &enc_hidden,
        t_enc,
        &prompt_ids,
        MAX_DECODE_TOKENS,
        WORKER_DECODER_THREADS,
        tokenizer.eos_token_id,
    ) {
        Ok(ids) => ids,
        Err(msg) if msg == "decode_limit" => {
            return WorkerOutcome::Error {
                error: "Failed".into(),
                code: "decode_limit".into(),
            }
        }
        Err(_) => {
            return WorkerOutcome::Error {
                error: "Failed".into(),
                code: "decode_failed".into(),
            }
        }
    };

    let transcript = match tokenizer.decode_checked(&generated, true) {
        Ok(t) => t,
        Err(code) => {
            return WorkerOutcome::Error {
                error: "Failed".into(),
                code: code.into(),
            }
        }
    };
    let duration_ms = started.elapsed().as_millis() as u64;
    WorkerOutcome::Ok {
        transcript,
        language: args.language.clone(),
        duration_ms,
    }
}

fn run_hardware_encoder_streaming(
    accel_device: &str,
    model_dir_fd: BorrowedFd<'_>,
    manifest: &ModelManifest,
    mel_data: &[f32],
    mel_frames: usize,
    enc_proj_size: usize,
) -> Result<(Vec<f32>, usize), (&'static str, &'static str)> {
    if manifest.encoder_subgraphs.is_empty() {
        return Err(("ModelInvalid", "no_encoder_subgraphs"));
    }
    let expected_mel_elems = mel_frames
        .checked_mul(N_MELS)
        .ok_or(("ModelInvalid", "mel_shape_overflow"))?;
    if mel_data.len() != expected_mel_elems {
        return Err(("Failed", "mel_shape_mismatch"));
    }

    let dev = AneDevice::open(accel_device).map_err(|e| match e {
        AneError::Unavailable(c) => ("Unavailable", c),
        AneError::Failed(_) => ("Failed", "accel_open"),
    })?;
    if !accelerator_matches_chip_family(&manifest.accelerator, dev.caps.chip_family) {
        return Err(("Unavailable", "accelerator_mismatch"));
    }

    let mut current_tensor = Vec::with_capacity(mel_data.len() * 2);
    for &v in mel_data {
        current_tensor.extend_from_slice(&f32_to_f16(v).to_le_bytes());
    }

    for (idx, sg_path) in manifest.encoder_subgraphs.iter().enumerate() {
        let anec_bytes =
            load_verified_file(model_dir_fd, manifest, sg_path).map_err(|e| match e {
                ModelError::NotFound => ("ModelNotFound", "not_found"),
                ModelError::Invalid(c) => ("ModelInvalid", c),
            })?;
        let hdr = parse_anec_header(&anec_bytes).map_err(|_| ("ModelInvalid", "anec_invalid"))?;
        let in_slots = hdr.input_slots();
        let out_slots = hdr.output_slots();
        if in_slots.len() != 1 || out_slots.len() != 1 {
            return Err(("ModelInvalid", "anec_io_count"));
        }
        let in_slot = in_slots[0];
        let in_layout = hdr
            .surface_layout(in_slot)
            .map_err(|_| ("ModelInvalid", "anec_invalid"))?;
        if idx == 0 && in_layout.logical_elems != expected_mel_elems {
            return Err(("ModelInvalid", "anec_input_shape"));
        }
        if current_tensor.len() != in_layout.logical_bytes {
            return Err(("ModelInvalid", "anec_input_shape"));
        }

        let outputs = dev
            .run_anec(&anec_bytes, &[(in_slot, &current_tensor)])
            .map_err(|e| match e {
                AneError::Unavailable(c) => ("Unavailable", c),
                AneError::Failed(_) => ("Failed", "accel_submit"),
            })?;
        // Immediately drop raw subgraph bytes before advancing to the next stage.
        drop(anec_bytes);

        let (_, raw_out) = outputs
            .into_iter()
            .next()
            .ok_or(("Failed", "accel_no_output"))?;
        let out_layout = hdr
            .surface_layout(out_slots[0])
            .map_err(|_| ("ModelInvalid", "anec_invalid"))?;
        if raw_out.len() != out_layout.logical_bytes {
            return Err(("Failed", "accel_output_shape"));
        }
        current_tensor = raw_out;
    }

    if enc_proj_size == 0 || current_tensor.len() % 2 != 0 {
        return Err(("Failed", "accel_output_shape"));
    }
    let total_elems = current_tensor.len() / 2;
    if total_elems == 0 || total_elems % enc_proj_size != 0 {
        return Err(("Failed", "accel_output_shape"));
    }
    let t_enc = total_elems / enc_proj_size;
    let mut hidden = Vec::with_capacity(total_elems);
    for pair in current_tensor.chunks_exact(2) {
        hidden.push(f16_to_f32(u16::from_le_bytes([pair[0], pair[1]])));
    }
    Ok((hidden, t_enc))
}

fn parse_worker_cli(argv: &[String]) -> Result<WorkerCliArgs, &'static str> {
    let mut model_id = None;
    let mut language = None;
    let mut sample_rate = None;
    let mut sample_count = None;
    let mut keys_dir = PathBuf::from(DEFAULT_KEYS_DIR);
    let mut accel_device = DEFAULT_ACCEL_DEVICE.to_string();
    let mut audio_fd = WORKER_AUDIO_FD;
    let mut model_dir_fd = WORKER_MODEL_DIR_FD;
    let mut result_fd = WORKER_RESULT_FD;

    let mut i = 0;
    while i < argv.len() {
        match argv[i].as_str() {
            "--worker" => i += 1,
            "--model-id" => {
                let v = argv.get(i + 1).ok_or("missing_arg_value")?;
                model_id = Some(v.clone());
                i += 2;
            }
            "--language" => {
                let v = argv.get(i + 1).ok_or("missing_arg_value")?;
                language = Some(v.clone());
                i += 2;
            }
            "--sample-rate" => {
                let v = argv.get(i + 1).ok_or("missing_arg_value")?;
                sample_rate = Some(v.parse::<u32>().map_err(|_| "bad_sample_rate")?);
                i += 2;
            }
            "--sample-count" => {
                let v = argv.get(i + 1).ok_or("missing_arg_value")?;
                sample_count = Some(v.parse::<u32>().map_err(|_| "bad_sample_count")?);
                i += 2;
            }
            "--keys-dir" => {
                let v = argv.get(i + 1).ok_or("missing_arg_value")?;
                keys_dir = PathBuf::from(v);
                i += 2;
            }
            "--accel-device" => {
                let v = argv.get(i + 1).ok_or("missing_arg_value")?;
                accel_device = v.clone();
                i += 2;
            }
            "--audio-fd" => {
                let v = argv.get(i + 1).ok_or("missing_arg_value")?;
                audio_fd = v.parse::<RawFd>().map_err(|_| "bad_fd_arg")?;
                i += 2;
            }
            "--model-dir-fd" => {
                let v = argv.get(i + 1).ok_or("missing_arg_value")?;
                model_dir_fd = v.parse::<RawFd>().map_err(|_| "bad_fd_arg")?;
                i += 2;
            }
            "--result-fd" => {
                let v = argv.get(i + 1).ok_or("missing_arg_value")?;
                result_fd = v.parse::<RawFd>().map_err(|_| "bad_fd_arg")?;
                i += 2;
            }
            _ => return Err("unknown_arg"),
        }
    }

    if audio_fd < 3
        || model_dir_fd < 3
        || result_fd < 3
        || audio_fd == model_dir_fd
        || audio_fd == result_fd
        || model_dir_fd == result_fd
    {
        return Err("bad_fd_arg");
    }

    Ok(WorkerCliArgs {
        args: WorkerArgs {
            model_id: model_id.ok_or("missing_model_id")?,
            language: language.ok_or("missing_language")?,
            sample_rate: sample_rate.ok_or("missing_sample_rate")?,
            sample_count: sample_count.ok_or("missing_sample_count")?,
            keys_dir,
            accel_device,
        },
        audio_fd,
        model_dir_fd,
        result_fd,
    })
}

/// Extract `--result-fd` even if another CLI flag fails so the worker can still
/// report `BadRequest` on the exact result pipe the parent is reading.
fn peek_result_fd(argv: &[String]) -> RawFd {
    let mut i = 0;
    while i + 1 < argv.len() {
        if argv[i] == "--result-fd" {
            if let Ok(fd) = argv[i + 1].parse::<RawFd>() {
                if fd >= 3 {
                    return fd;
                }
            }
        }
        i += 1;
    }
    WORKER_RESULT_FD
}

/// Entry point when invoked as `rouge-dictation --worker ...`.
/// Never prints audio samples or transcript text to stdout or stderr.
pub fn run_worker_cli(argv: &[String]) -> i32 {
    let parsed = match parse_worker_cli(argv) {
        Ok(p) => p,
        Err(code) => {
            // SAFETY: parent passed result pipe FD (defaulting to WORKER_RESULT_FD).
            let result_file = unsafe { File::from_raw_fd(peek_result_fd(argv)) };
            write_worker_result(
                result_file,
                &WorkerOutcome::Error {
                    error: "BadRequest".into(),
                    code: code.into(),
                },
            );
            return 1;
        }
    };

    // SAFETY: parent cleared FD_CLOEXEC on these exact three validated FDs.
    let result_file = unsafe { File::from_raw_fd(parsed.result_fd) };
    let audio_fd = unsafe { OwnedFd::from_raw_fd(parsed.audio_fd) };
    let model_dir_fd = unsafe { OwnedFd::from_raw_fd(parsed.model_dir_fd) };

    let accel_dev = parsed.args.accel_device.clone();
    let outcome = execute_worker_pipeline(
        &parsed.args,
        audio_fd,
        model_dir_fd,
        |mdir, manifest, mel, frames, dim| {
            run_hardware_encoder_streaming(&accel_dev, mdir, manifest, mel, frames, dim)
        },
    );
    let code = if matches!(outcome, WorkerOutcome::Ok { .. }) {
        0
    } else {
        1
    };
    write_worker_result(result_file, &outcome);
    code
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::anec::{ANEC_HEADER_SIZE, ANEC_MAGIC, ANEC_VERSION, BAR_ROLE_INPUT, BAR_ROLE_OUTPUT};
    use crate::crypto::sha256_hex;
    use crate::crypto::test_signing::{ed25519_public_key, ed25519_sign};
    use crate::decoder::{CAD2_MAGIC, CAD2_VERSION};
    use crate::math::f32_to_f16;
    use crate::models::open_model_dir;
    use std::fs;
    use std::os::fd::IntoRawFd;

    fn build_valid_anec(in_h: u64, in_w: u64, out_h: u64, out_w: u64) -> Vec<u8> {
        let total = ANEC_HEADER_SIZE + 64;
        let mut buf = vec![0u8; total];
        buf[0..4].copy_from_slice(&ANEC_MAGIC);
        buf[4..8].copy_from_slice(&ANEC_VERSION.to_le_bytes());
        buf[8..16].copy_from_slice(&(total as u64).to_le_bytes());
        buf[16..20].copy_from_slice(&16u32.to_le_bytes()); // td_size
        buf[20..24].copy_from_slice(&1u32.to_le_bytes()); // td_count
        buf[24..32].copy_from_slice(&32u64.to_le_bytes()); // tsk_size
        buf[32..40].copy_from_slice(&32u64.to_le_bytes()); // krn_size
        buf[40..44].copy_from_slice(&1u32.to_le_bytes()); // src_count
        buf[44..48].copy_from_slice(&1u32.to_le_bytes()); // dst_count

        let in_bytes = (in_h * in_w * 2) as u32;
        let out_bytes = (out_h * out_w * 2) as u32;
        buf[0x30 + 4 * 4..0x30 + 5 * 4].copy_from_slice(&in_bytes.to_le_bytes());
        buf[0x30 + 5 * 4..0x30 + 6 * 4].copy_from_slice(&out_bytes.to_le_bytes());

        let write_nchw = |buf: &mut [u8], slot: usize, dims: [u64; 6]| {
            for (j, val) in dims.iter().enumerate() {
                let off = 0xb0 + (slot * 6 + j) * 8;
                buf[off..off + 8].copy_from_slice(&val.to_le_bytes());
            }
        };
        write_nchw(&mut buf, 4, [1, 1, in_h, in_w, in_w * 2, in_h * in_w * 2]);
        write_nchw(&mut buf, 5, [1, 1, out_h, out_w, out_w * 2, out_h * out_w * 2]);

        buf[0x6b0 + 4] = BAR_ROLE_INPUT;
        buf[0x6b0 + 5] = BAR_ROLE_OUTPUT;
        buf
    }

    fn build_minimal_cad2(vocab: usize, hidden: usize, enc_dim: usize) -> Vec<u8> {
        let mut out = Vec::new();
        out.extend_from_slice(&CAD2_MAGIC);
        out.extend_from_slice(&CAD2_VERSION.to_le_bytes());
        out.extend_from_slice(&1u32.to_le_bytes()); // num_layers
        out.extend_from_slice(&(vocab as u32).to_le_bytes());
        out.extend_from_slice(&(hidden as u32).to_le_bytes());
        out.extend_from_slice(&(enc_dim as u32).to_le_bytes());
        out.extend_from_slice(&1u32.to_le_bytes()); // num_heads
        out.extend_from_slice(&1u32.to_le_bytes()); // num_kv_heads
        out.extend_from_slice(&(hidden as u32).to_le_bytes()); // head_dim
        out.extend_from_slice(&(hidden as u32).to_le_bytes()); // intermediate_size
        out.extend_from_slice(&[0u8; 24]);

        for v in 0..vocab {
            for d in 0..hidden {
                // Prompt ends with token 6 (<|en|>): [0.2, 0, 0, 0] -> selects token 10 ("▁hello").
                // Feeding token 10 ([1.0, 1.0, 0, 0]) -> selects token 3 (EOS) cleanly.
                let val = match (v, d) {
                    (6, 0) => 0.2f32,
                    (10, 0) => 1.0f32,
                    (10, 1) => 1.0f32,
                    (3, 1) => 3.0f32,
                    _ => 0.0f32,
                };
                out.extend_from_slice(&f32_to_f16(val).to_le_bytes());
            }
        }
        for _ in 0..hidden {
            out.extend_from_slice(&1.0f32.to_le_bytes());
        }
        for _ in 0..(3 * hidden + 4 * hidden) {
            out.extend_from_slice(&1.0f32.to_le_bytes());
        }
        let mat_elems = 2 * hidden * enc_dim + 9 * hidden * hidden;
        for _ in 0..mat_elems {
            out.extend_from_slice(&f32_to_f16(0.0).to_le_bytes());
        }
        out
    }

    fn build_minimal_tokenizer() -> Vec<u8> {
        let json = r#"{
  "added_tokens": [
    {"id": 3, "content": "<|endoftext|>", "special": true},
    {"id": 4, "content": "<|startoftranscript|>", "special": true},
    {"id": 5, "content": "<|pnc|>", "special": true},
    {"id": 6, "content": "<|en|>", "special": true},
    {"id": 7, "content": "<|startofcontext|>", "special": true},
    {"id": 8, "content": "<|verbatim|>", "special": true}
  ],
  "model": {
    "vocab": {
      "\u2581": 9,
      "\u2581hello": 10,
      "\u2581world": 11
    }
  }
}"#;
        json.as_bytes().to_vec()
    }

    #[test]
    fn dt9_full_pipeline_mel_to_decoder_to_tokenizer_roundtrip() {
        let base = std::env::temp_dir().join(format!("rouge-dictation-dt9-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        let models_root = base.join("models");
        let model_dir = models_root.join("tiny-en");
        let keys_dir = base.join("keys");
        fs::create_dir_all(&model_dir).unwrap();
        fs::create_dir_all(&keys_dir).unwrap();

        let seed = [0x42u8; 32];
        let pk = ed25519_public_key(&seed);
        fs::write(keys_dir.join("test.pub"), pk).unwrap();

        let anec = build_valid_anec(16, 128, 2, 4);
        let cad2 = build_minimal_cad2(12, 4, 4);
        let tok = build_minimal_tokenizer();
        fs::write(model_dir.join("encoder.anec"), &anec).unwrap();
        fs::write(model_dir.join("decoder.cad2"), &cad2).unwrap();
        fs::write(model_dir.join("tokenizer.json"), &tok).unwrap();

        let manifest = format!(
            r#"{{
  "format_version": 1,
  "model_id": "tiny-en",
  "accelerator": "apple-h13",
  "mel_frames": 16,
  "enc_frames": 2,
  "enc_dim": 4,
  "eos_token_id": 3,
  "supported_languages": ["en"],
  "encoder_anec": "encoder.anec",
  "decoder_cad2": "decoder.cad2",
  "tokenizer_json": "tokenizer.json",
  "files": [
    {{"path": "encoder.anec", "sha256": "{}", "size": {}}},
    {{"path": "decoder.cad2", "sha256": "{}", "size": {}}},
    {{"path": "tokenizer.json", "sha256": "{}", "size": {}}}
  ]
}}"#,
            sha256_hex(&anec),
            anec.len(),
            sha256_hex(&cad2),
            cad2.len(),
            sha256_hex(&tok),
            tok.len()
        );
        let sig = ed25519_sign(&seed, manifest.as_bytes());
        fs::write(model_dir.join("manifest.json"), manifest.as_bytes()).unwrap();
        fs::write(model_dir.join("manifest.sig"), sig).unwrap();

        // Write 1600 samples (100 ms @ 16 kHz -> 10 valid mel frames <= 16).
        let audio_path = base.join("audio.pcm");
        let mut pcm = Vec::with_capacity(1600 * 2);
        for i in 0..1600usize {
            let s = ((i as f32 * 0.1).sin() * 10000.0) as i16;
            pcm.extend_from_slice(&s.to_le_bytes());
        }
        fs::write(&audio_path, &pcm).unwrap();
        let audio_file = File::open(&audio_path).unwrap();
        let audio_fd = unsafe { OwnedFd::from_raw_fd(audio_file.into_raw_fd()) };
        let mdir_fd = open_model_dir(&models_root, "tiny-en").unwrap();

        let args = WorkerArgs {
            model_id: "tiny-en".into(),
            language: "en".into(),
            sample_rate: 16_000,
            sample_count: 1600,
            keys_dir,
            accel_device: "/nonexistent/accel0".into(),
        };

        let mut mel_seen = false;
        let outcome =
            execute_worker_pipeline(&args, audio_fd, mdir_fd, |mdir, manifest, mel, frames, dim| {
                assert_eq!(frames, 16);
                assert_eq!(mel.len(), 16 * 128);
                assert!(mel.iter().all(|v| v.is_finite()));
                // Verify streaming load of encoder.anec works inside callback.
                let anec_bytes = load_verified_file(mdir, manifest, &manifest.encoder_subgraphs[0])
                    .map_err(|_| ("ModelInvalid", "hash_mismatch"))?;
                parse_anec_header(&anec_bytes).map_err(|_| ("ModelInvalid", "anec_invalid"))?;
                mel_seen = true;
                Ok((vec![0.5f32; 2 * dim], 2))
            });
        assert!(mel_seen);
        match outcome {
            WorkerOutcome::Ok {
                transcript,
                language,
                ..
            } => {
                assert_eq!(language, "en");
                assert!(!transcript.is_empty());
            }
            other => panic!("expected Ok outcome, got {other:?}"),
        }

        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn parse_worker_cli_rejects_missing_option_values() {
        let argv: Vec<String> = vec![
            "--worker",
            "--model-id",
            "m1",
            "--language",
            "en",
            "--sample-rate",
            "16000",
            "--sample-count",
            "1600",
            "--keys-dir",
        ]
        .into_iter()
        .map(String::from)
        .collect();
        assert_eq!(parse_worker_cli(&argv).unwrap_err(), "missing_arg_value");

        let argv2: Vec<String> = vec![
            "--worker",
            "--model-id",
            "m1",
            "--language",
            "en",
            "--sample-rate",
            "16000",
            "--sample-count",
            "1600",
            "--accel-device",
        ]
        .into_iter()
        .map(String::from)
        .collect();
        assert_eq!(parse_worker_cli(&argv2).unwrap_err(), "missing_arg_value");
    }
}
