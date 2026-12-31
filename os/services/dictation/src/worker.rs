// SPDX-License-Identifier: GPL-3.0-only
//! One-shot isolated worker subprocess runner and execution pipeline.
//!
//! Each `Transcribe` request spawns a fresh `rouge-dictation --worker` process
//! that receives ONLY:
//! - FD 3: validated audio descriptor (`S_ISREG` or `S_IFIFO`)
//! - FD 4: `openat2`-opened model directory descriptor
//! - FD 5: write end of the result pipe
//!
//! The parent enforces a strict wall-clock deadline and client-disconnect
//! cancellation with `SIGKILL` + `wait`, and the worker exits immediately upon
//! completion so all accelerator BOs and model weights are released by the OS.

use crate::anec::{parse_anec_header, BAR_ROLE_INPUT};
use crate::ane_uapi::{linux_client::AneDevice, AneError, DEFAULT_ACCEL_DEVICE};
use crate::decoder::DecoderModel;
use crate::ipc::{
    is_valid_language, is_valid_model_id, peer_has_left, read_exact_audio_fd, MAX_SAMPLE_COUNT,
    MIN_SAMPLE_COUNT, REQUIRED_SAMPLE_RATE,
};
use crate::json;
use crate::math::{f16_to_f32, f32_to_f16};
use crate::mel::{extract_mel_features, pcm16le_to_f32, DEFAULT_DITHER};
use crate::models::{load_pinned_keys, verify_and_load_model_from_dir_fd, ModelError, DEFAULT_KEYS_DIR};
use crate::tokenizer::Tokenizer;

use std::fs::File;
use std::io::{self, Write};
use std::os::fd::{AsFd, AsRawFd, FromRawFd, OwnedFd, RawFd};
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

#[derive(Debug, Clone)]
pub struct WorkerArgs {
    pub model_id: String,
    pub language: String,
    pub sample_rate: u32,
    pub sample_count: u32,
    pub keys_dir: PathBuf,
    pub accel_device: String,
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

/// Async-signal-safe helper invoked in `pre_exec` to remap `(a, b, c)` onto
/// exactly FDs `(3, 4, 5)` without clobbering any of them, clear `FD_CLOEXEC`
/// on `3, 4, 5`, and close all higher descriptors.
unsafe fn remap_worker_fds(mut a: RawFd, mut b: RawFd, mut c: RawFd) -> io::Result<()> {
    // Move any input FD sitting in 3..=5 above 5 first so dup2 cannot collide.
    for fd in [&mut a, &mut b, &mut c] {
        if *fd >= 3 && *fd <= 5 {
            let moved = libc::fcntl(*fd, libc::F_DUPFD_CLOEXEC, 6);
            if moved < 0 {
                return Err(io::Error::last_os_error());
            }
            *fd = moved;
        }
    }
    for (src, dst) in [(a, WORKER_AUDIO_FD), (b, WORKER_MODEL_DIR_FD), (c, WORKER_RESULT_FD)] {
        if libc::dup2(src, dst) < 0 {
            return Err(io::Error::last_os_error());
        }
        // Clear FD_CLOEXEC so the worker inherits FDs 3, 4, 5 across exec.
        if libc::fcntl(dst, libc::F_SETFD, 0) < 0 {
            return Err(io::Error::last_os_error());
        }
    }
    // Close all descriptors >= 6 (best effort on non-Linux; close_range on Linux).
    #[cfg(target_os = "linux")]
    {
        if libc::syscall(libc::SYS_close_range, 6usize, u32::MAX as usize, 0usize) != 0 {
            for fd in [a, b, c] {
                if fd >= 6 {
                    libc::close(fd);
                }
            }
        }
    }
    #[cfg(not(target_os = "linux"))]
    {
        for fd in [a, b, c] {
            if fd >= 6 {
                libc::close(fd);
            }
        }
    }
    Ok(())
}

/// Spawn a 1-shot worker subprocess, monitor its result pipe + deadline + client
/// liveness, and `SIGKILL` + reap it on timeout or client disconnect.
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
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::inherit());

    // SAFETY: remap_worker_fds calls only async-signal-safe POSIX functions.
    unsafe {
        cmd.pre_exec(move || remap_worker_fds(a_raw, m_raw, w_raw));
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

        let slice_ms = left.as_millis().min(50).max(1) as libc::c_int;
        let mut pfd = libc::pollfd {
            fd: read_fd.as_raw_fd(),
            events: libc::POLLIN,
            revents: 0,
        };
        // SAFETY: one valid pollfd.
        let pr = unsafe { libc::poll(&mut pfd, 1, slice_ms) };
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

fn parse_worker_result(bytes: &[u8]) -> WorkerOutcome {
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
        WorkerOutcome::Timeout => "{\"ok\":false,\"error\":\"Timeout\",\"code\":\"timeout\"}".into(),
        WorkerOutcome::ClientDisconnected => {
            "{\"ok\":false,\"error\":\"Failed\",\"code\":\"disconnected\"}".into()
        }
    };
    let _ = result_file.write_all(payload.as_bytes());
    let _ = result_file.flush();
}

/// Core verified worker execution pipeline (parameterized by encoder callback so
/// unit tests can exercise the full mel -> decoder -> tokenizer pipeline while
/// release builds call ONLY the real Linux DRM accel UAPI).
pub(crate) fn execute_worker_pipeline<E>(
    args: &WorkerArgs,
    audio_fd: OwnedFd,
    model_dir_fd: OwnedFd,
    run_encoder: E,
) -> WorkerOutcome
where
    E: FnOnce(&[u8], &[f32], usize, usize) -> Result<(Vec<f32>, usize), (&'static str, &'static str)>,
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

    let keys = load_pinned_keys(&args.keys_dir);
    let model = match verify_and_load_model_from_dir_fd(model_dir_fd.as_fd(), &args.model_id, &keys)
    {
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
    drop(model_dir_fd);

    let mel = match extract_mel_features(&samples, Some(model.manifest.mel_frames), DEFAULT_DITHER) {
        Ok(m) => m,
        Err(_) => {
            return WorkerOutcome::Error {
                error: "Failed".into(),
                code: "mel_failed".into(),
            }
        }
    };

    let tokenizer = match Tokenizer::from_bytes(&model.tokenizer_json) {
        Ok(t) => t,
        Err(_) => {
            return WorkerOutcome::Error {
                error: "ModelInvalid".into(),
                code: "tokenizer_invalid".into(),
            }
        }
    };
    let decoder = match DecoderModel::from_packed_bytes(&model.decoder_cad2) {
        Ok(d) => d,
        Err(_) => {
            return WorkerOutcome::Error {
                error: "ModelInvalid".into(),
                code: "decoder_invalid".into(),
            }
        }
    };
    if parse_anec_header(&model.encoder_anec).is_err() {
        return WorkerOutcome::Error {
            error: "ModelInvalid".into(),
            code: "anec_invalid".into(),
        };
    }

    let (enc_hidden, t_enc) =
        match run_encoder(&model.encoder_anec, &mel.data, mel.frames, decoder.cfg.enc_proj_size) {
            Ok(out) => out,
            Err((error, code)) => {
                return WorkerOutcome::Error {
                    error: error.into(),
                    code: code.into(),
                }
            }
        };

    let prompt_ids = match tokenizer.build_prompt(&args.language, "verbatim", true) {
        Ok(ids) => ids,
        Err(_) => {
            return WorkerOutcome::Error {
                error: "InvalidParameter".into(),
                code: "language".into(),
            }
        }
    };

    let generated = match decoder.greedy_decode(
        &enc_hidden,
        t_enc,
        &prompt_ids,
        MAX_DECODE_TOKENS,
        WORKER_DECODER_THREADS,
    ) {
        Ok(ids) => ids,
        Err(_) => {
            return WorkerOutcome::Error {
                error: "Failed".into(),
                code: "decode_failed".into(),
            }
        }
    };

    let transcript = tokenizer.decode(&generated, true);
    let duration_ms = started.elapsed().as_millis() as u64;
    WorkerOutcome::Ok {
        transcript,
        language: args.language.clone(),
        duration_ms,
    }
}

fn run_hardware_encoder(
    accel_device: &str,
    anec_bytes: &[u8],
    mel_data: &[f32],
    _mel_frames: usize,
    enc_proj_size: usize,
) -> Result<(Vec<f32>, usize), (&'static str, &'static str)> {
    let dev = AneDevice::open(accel_device).map_err(|e| match e {
        AneError::Unavailable(c) => ("Unavailable", c),
        AneError::Failed(_) => ("Failed", "accel_open"),
    })?;
    let hdr = parse_anec_header(anec_bytes).map_err(|_| ("ModelInvalid", "anec_invalid"))?;
    let input_slot = hdr
        .bar_roles
        .iter()
        .position(|&r| r == BAR_ROLE_INPUT)
        .ok_or(("ModelInvalid", "anec_no_input"))? as u8;

    let mut input_fp16 = Vec::with_capacity(mel_data.len() * 2);
    for &v in mel_data {
        input_fp16.extend_from_slice(&f32_to_f16(v).to_le_bytes());
    }

    let outputs = dev
        .run_anec(anec_bytes, &[(input_slot, &input_fp16)])
        .map_err(|e| match e {
            AneError::Unavailable(c) => ("Unavailable", c),
            AneError::Failed(_) => ("Failed", "accel_submit"),
        })?;
    let (_, raw_out) = outputs
        .into_iter()
        .next()
        .ok_or(("Failed", "accel_no_output"))?;

    let mut hidden = Vec::with_capacity(raw_out.len() / 2);
    for pair in raw_out.chunks_exact(2) {
        hidden.push(f16_to_f32(u16::from_le_bytes([pair[0], pair[1]])));
    }
    if enc_proj_size == 0 || hidden.len() < enc_proj_size {
        return Err(("Failed", "accel_output_shape"));
    }
    let t_enc = hidden.len() / enc_proj_size;
    hidden.truncate(t_enc * enc_proj_size);
    Ok((hidden, t_enc))
}

fn parse_worker_cli(argv: &[String]) -> Result<WorkerArgs, &'static str> {
    let mut model_id = None;
    let mut language = None;
    let mut sample_rate = None;
    let mut sample_count = None;
    let mut keys_dir = PathBuf::from(DEFAULT_KEYS_DIR);
    let mut accel_device = DEFAULT_ACCEL_DEVICE.to_string();

    let mut i = 0;
    while i < argv.len() {
        match argv[i].as_str() {
            "--worker" => i += 1,
            "--model-id" => {
                model_id = argv.get(i + 1).cloned();
                i += 2;
            }
            "--language" => {
                language = argv.get(i + 1).cloned();
                i += 2;
            }
            "--sample-rate" => {
                sample_rate = argv.get(i + 1).and_then(|s| s.parse::<u32>().ok());
                i += 2;
            }
            "--sample-count" => {
                sample_count = argv.get(i + 1).and_then(|s| s.parse::<u32>().ok());
                i += 2;
            }
            "--keys-dir" => {
                if let Some(p) = argv.get(i + 1) {
                    keys_dir = PathBuf::from(p);
                }
                i += 2;
            }
            "--accel-device" => {
                if let Some(d) = argv.get(i + 1) {
                    accel_device = d.clone();
                }
                i += 2;
            }
            _ => return Err("unknown_arg"),
        }
    }

    Ok(WorkerArgs {
        model_id: model_id.ok_or("missing_model_id")?,
        language: language.ok_or("missing_language")?,
        sample_rate: sample_rate.ok_or("missing_sample_rate")?,
        sample_count: sample_count.ok_or("missing_sample_count")?,
        keys_dir,
        accel_device,
    })
}

/// Entry point when invoked as `rouge-dictation --worker ...`.
/// Never prints audio samples or transcript text to stdout or stderr.
pub fn run_worker_cli(argv: &[String]) -> i32 {
    // SAFETY: parent remaps validated FDs to 3, 4, 5 in pre_exec.
    let result_file = unsafe { File::from_raw_fd(WORKER_RESULT_FD) };
    let args = match parse_worker_cli(argv) {
        Ok(a) => a,
        Err(code) => {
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

    // SAFETY: parent passed audio on FD 3 and model dir on FD 4.
    let audio_fd = unsafe { OwnedFd::from_raw_fd(WORKER_AUDIO_FD) };
    let model_dir_fd = unsafe { OwnedFd::from_raw_fd(WORKER_MODEL_DIR_FD) };

    let accel_dev = args.accel_device.clone();
    let outcome = execute_worker_pipeline(&args, audio_fd, model_dir_fd, |anec, mel, frames, dim| {
        run_hardware_encoder(&accel_dev, anec, mel, frames, dim)
    });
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

    fn build_minimal_anec() -> Vec<u8> {
        let total = ANEC_HEADER_SIZE + 64;
        let mut buf = vec![0u8; total];
        buf[0..4].copy_from_slice(&ANEC_MAGIC);
        buf[4..8].copy_from_slice(&ANEC_VERSION.to_le_bytes());
        buf[8..16].copy_from_slice(&(total as u64).to_le_bytes());
        buf[16..20].copy_from_slice(&16u32.to_le_bytes());
        buf[20..24].copy_from_slice(&1u32.to_le_bytes());
        buf[24..32].copy_from_slice(&32u64.to_le_bytes());
        buf[32..40].copy_from_slice(&32u64.to_le_bytes());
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

        // Tied embed_tokens [vocab, hidden]: give token 10 ("▁hello") a strong positive row,
        // and token 3 (EOS) a strong negative row on dim 0 so decoding produces token 10 or EOS.
        for v in 0..vocab {
            for d in 0..hidden {
                let val = if v == 10 && d == 0 {
                    2.0f32
                } else if v == 3 && d == 1 {
                    1.0f32
                } else {
                    0.05f32
                };
                out.extend_from_slice(&f32_to_f16(val).to_le_bytes());
            }
        }
        // final_norm [hidden]
        for _ in 0..hidden {
            out.extend_from_slice(&1.0f32.to_le_bytes());
        }
        // 1 layer: 7 norms (3*hidden + 4*head_dim)
        for _ in 0..(3 * hidden + 4 * hidden) {
            out.extend_from_slice(&1.0f32.to_le_bytes());
        }
        // 11 FP16 weight matrices: 2*(h*ep) + 9*(h*h)
        let mat_elems = 2 * hidden * enc_dim + 9 * hidden * hidden;
        for _ in 0..mat_elems {
            out.extend_from_slice(&f32_to_f16(0.01).to_le_bytes());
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

        let anec = build_minimal_anec();
        let cad2 = build_minimal_cad2(12, 4, 4);
        let tok = build_minimal_tokenizer();
        fs::write(model_dir.join("encoder.anec"), &anec).unwrap();
        fs::write(model_dir.join("decoder.cad2"), &cad2).unwrap();
        fs::write(model_dir.join("tokenizer.json"), &tok).unwrap();

        let manifest = format!(
            r#"{{
  "format_version": 1,
  "model_id": "tiny-en",
  "accelerator": "apple-ane-h13",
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

        // Write 1600 samples (100 ms @ 16 kHz) of synthetic PCM16 sine wave.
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
        let outcome = execute_worker_pipeline(&args, audio_fd, mdir_fd, |_anec, mel, frames, dim| {
            assert_eq!(frames, 8);
            assert_eq!(mel.len(), 8 * 128);
            assert!(mel.iter().all(|v| v.is_finite()));
            mel_seen = true;
            // Deterministic encoder hidden states [t_enc=2, dim=4]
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
}
