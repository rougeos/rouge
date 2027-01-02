// SPDX-License-Identifier: GPL-3.0-only
//! `rouge-dictation` — confined on-device speech-to-text service (`T2621`).
//!
//! Serves `com.rougeos.Dictation` over a socket-activated Unix socket,
//! authenticating callers with `rouge-peer` and systemd-logind active-seat
//! verification (`seat0`), verifying signed AOT model bundles via
//! `openat2(RESOLVE_NO_SYMLINKS | RESOLVE_BENEATH)` + OpenSSL `libcrypto`,
//! dispatching inference through a maker-agnostic `AccelBackend` configured by
//! `/usr/share/rouge/variants/*/dictation/*.json`, and executing each job in a
//! 1-shot worker subprocess bounded by a strict wall-clock deadline.

/// Non-panicking logger (drops lines if stderr is closed; required by `os/tools/log-lines`).
#[macro_export]
macro_rules! log {
    ($($line:tt)*) => {{
        use ::std::io::Write as _;
        let mut text = ::std::format!($($line)*);
        text.push('\n');
        let _ = ::std::io::stderr().write_all(text.as_bytes());
    }};
}

pub mod accel;
pub mod backends;
pub mod crypto;
pub mod decoder;
pub mod ipc;
pub mod json;
pub mod math;
pub mod mel;
pub mod models;
pub mod policy;
pub mod safe_fs;
pub mod screen;
pub mod signed;
#[cfg(test)]
mod test_signing;
pub mod tokenizer;
pub mod worker;

use crate::accel::{resolve_backend, AccelBackend, DEFAULT_PROFILES_ROOT};
use crate::ipc::{
    error_reply, read_varlink_with_fds, status_reply, transcribe_reply, validate_audio_fd,
    write_varlink, CallableModel, FrameError, Request, RequestError, MAX_SAMPLE_COUNT,
    MESSAGE_MAX,
};
use crate::models::{
    list_verified_models, open_model_dir, ModelError, ModelManifest, DEFAULT_KEYS_DIR,
    DEFAULT_MODELS_ROOT,
};
use crate::policy::{CallerKind, VerifiedCaller};
use crate::screen::{at_screen, AtScreen};
use crate::worker::{spawn_worker_job, WorkerArgs, WorkerOutcome};

use std::fmt;
use std::os::fd::AsFd;
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Duration;

pub const READ_TIMEOUT: Duration = Duration::from_secs(10);
pub const WRITE_TIMEOUT: Duration = Duration::from_secs(5);
pub const DEFAULT_JOB_TIMEOUT: Duration = Duration::from_secs(30);

/// Strategy for determining the active session on `seat0`.
#[derive(Clone)]
pub enum ScreenLookup {
    /// Live `libsystemd.so.0` active-seat query (`seat0`).
    Live,
    /// Fixed deterministic seat state for unit and integration tests.
    Fixed(Option<AtScreen>),
    /// Dynamic callback for tests simulating seat/VT switches across queries.
    Dynamic(Arc<dyn Fn() -> Option<AtScreen> + Send + Sync>),
}

impl fmt::Debug for ScreenLookup {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ScreenLookup::Live => f.write_str("ScreenLookup::Live"),
            ScreenLookup::Fixed(s) => f.debug_tuple("ScreenLookup::Fixed").field(s).finish(),
            ScreenLookup::Dynamic(_) => f.write_str("ScreenLookup::Dynamic(..)"),
        }
    }
}

impl ScreenLookup {
    pub fn query(&self) -> Option<AtScreen> {
        match self {
            ScreenLookup::Live => at_screen(),
            ScreenLookup::Fixed(s) => s.clone(),
            ScreenLookup::Dynamic(cb) => cb(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct ServiceConfig {
    pub models_root: PathBuf,
    pub keys_dir: PathBuf,
    pub profiles_root: PathBuf,
    pub accel_device: Option<String>,
    pub screen_lookup: ScreenLookup,
    pub job_timeout: Duration,
    pub worker_exe: Option<PathBuf>,
}

impl Default for ServiceConfig {
    fn default() -> Self {
        Self {
            models_root: PathBuf::from(DEFAULT_MODELS_ROOT),
            keys_dir: PathBuf::from(DEFAULT_KEYS_DIR),
            profiles_root: PathBuf::from(DEFAULT_PROFILES_ROOT),
            accel_device: None,
            screen_lookup: ScreenLookup::Live,
            job_timeout: DEFAULT_JOB_TIMEOUT,
            worker_exe: None,
        }
    }
}

struct JobGuard<'a>(&'a AtomicBool);

impl Drop for JobGuard<'_> {
    fn drop(&mut self) {
        self.0.store(false, Ordering::Release);
    }
}

/// Format a worker error strictly according to `com.rougeos.Dictation.varlink`:
/// parameterless errors (`NotAllowed`, `BadRequest`, `ModelNotFound`, `Busy`,
/// `Timeout`) carry empty `{}` parameters; only errors declared with
/// `(code: string)` include `code`.
pub fn worker_error_reply(error: &str, code: &str) -> String {
    match error {
        "NotAllowed" | "BadRequest" | "ModelNotFound" | "Busy" | "Timeout" => {
            error_reply(error, None)
        }
        "InvalidParameter" | "ModelInvalid" | "Unavailable" | "Failed" => {
            error_reply(error, Some(code))
        }
        _ => error_reply("Failed", Some("worker_failed")),
    }
}

/// Of the installed models, those that this computer can run now, best first: the
/// one that takes the longest recording, then by ID. A manifest says no more to
/// rank them by.
fn callable_models(backend: &dyn AccelBackend, installed: Vec<ModelManifest>) -> Vec<CallableModel> {
    let mut models: Vec<CallableModel> = installed
        .into_iter()
        .filter(|m| backend.matches_accelerator(&m.accelerator))
        .map(|m| CallableModel {
            // The two limits that `Transcribe` holds a recording to.
            longest_samples: u32::try_from(mel::max_samples_for_frames(m.mel_frames))
                .map_or(MAX_SAMPLE_COUNT, |n| n.min(MAX_SAMPLE_COUNT)),
            // A manifest without the list takes what the tokenizer takes.
            languages: m.supported_languages.unwrap_or_else(|| {
                tokenizer::SUPPORTED_LANGUAGES.iter().map(|&l| l.into()).collect()
            }),
            id: m.model_id,
        })
        .collect();
    models.sort_by(|a, b| b.longest_samples.cmp(&a.longest_samples).then_with(|| a.id.cmp(&b.id)));
    models
}

pub struct DictationService {
    cfg: ServiceConfig,
    job_active: AtomicBool,
}

impl DictationService {
    pub fn new(cfg: ServiceConfig) -> Self {
        Self {
            cfg,
            job_active: AtomicBool::new(false),
        }
    }

    fn try_acquire_job(&self) -> Option<JobGuard<'_>> {
        if self
            .job_active
            .compare_exchange(false, true, Ordering::Acquire, Ordering::Relaxed)
            .is_ok()
        {
            Some(JobGuard(&self.job_active))
        } else {
            None
        }
    }

    fn is_caller_authorized(&self, caller: &VerifiedCaller) -> bool {
        let screen = match caller.kind {
            CallerKind::UserUnsandboxed => self.cfg.screen_lookup.query(),
            _ => None,
        };
        caller.is_authorized(screen.as_ref())
    }

    /// Handle one already-authenticated Varlink connection.
    /// Never logs audio samples, sample stats, or transcript content.
    pub fn handle_connection(&self, stream: UnixStream, caller: VerifiedCaller) {
        if !self.is_caller_authorized(&caller) {
            static REFUSED: AtomicU64 = AtomicU64::new(0);
            let n = REFUSED.fetch_add(1, Ordering::Relaxed);
            if n % 100 == 0 {
                log!(
                    "rouge-dictation: uid {} ({}) refused ({} so far)",
                    caller.uid,
                    caller.class(),
                    n + 1
                );
            }
            let reply = error_reply("NotAllowed", None);
            let _ = write_varlink(&stream, reply.as_bytes(), WRITE_TIMEOUT);
            return;
        }

        let (raw, mut fds) = match read_varlink_with_fds(&stream, MESSAGE_MAX, READ_TIMEOUT) {
            Ok(v) => v,
            Err(
                FrameError::TooLong
                | FrameError::TooManyFds
                | FrameError::Truncated
                | FrameError::ControlTruncated,
            ) => {
                let reply = error_reply("BadRequest", None);
                let _ = write_varlink(&stream, reply.as_bytes(), WRITE_TIMEOUT);
                return;
            }
            Err(FrameError::Closed | FrameError::Timeout | FrameError::Io(_)) => {
                static NO_MSG: AtomicU64 = AtomicU64::new(0);
                let n = NO_MSG.fetch_add(1, Ordering::Relaxed);
                if n % 1000 == 0 {
                    log!(
                        "rouge-dictation: uid {} ({}): no complete request ({} so far)",
                        caller.uid,
                        caller.class(),
                        n + 1
                    );
                }
                return;
            }
        };

        let request = match ipc::parse_request(&raw) {
            Ok(req) => req,
            Err(RequestError::BadRequest) => {
                let reply = error_reply("BadRequest", None);
                let _ = write_varlink(&stream, reply.as_bytes(), WRITE_TIMEOUT);
                return;
            }
            Err(RequestError::MethodNotFound(method)) => {
                let reply = ipc::method_not_found_reply(&method);
                let _ = write_varlink(&stream, reply.as_bytes(), WRITE_TIMEOUT);
                return;
            }
            Err(RequestError::InvalidParameter(code)) => {
                let reply = error_reply("InvalidParameter", Some(code));
                let _ = write_varlink(&stream, reply.as_bytes(), WRITE_TIMEOUT);
                return;
            }
        };

        let reply = match request {
            Request::GetStatus => {
                if !fds.is_empty() {
                    error_reply("InvalidParameter", Some("unexpected_fd"))
                } else {
                    let backend = resolve_backend(
                        &self.cfg.profiles_root,
                        self.cfg.accel_device.as_deref(),
                    );
                    let (available, accelerator) = backend.probe();
                    let installed =
                        list_verified_models(&self.cfg.models_root, &self.cfg.keys_dir);
                    let models = callable_models(backend.as_ref(), installed);
                    status_reply(available, accelerator.as_deref().unwrap_or("none"), &models)
                }
            }
            Request::Transcribe {
                model_id,
                language,
                sample_rate,
                sample_count,
            } => {
                // Re-verify active-seat authorization right before Transcribe dispatch
                // to close the accept-to-request VT-switch TOCTOU window.
                if !self.is_caller_authorized(&caller) {
                    error_reply("NotAllowed", None)
                } else if fds.len() != 1 {
                    error_reply("InvalidParameter", Some("audio_fd_count"))
                } else {
                    let audio_fd = fds.pop().unwrap();
                    let Some(expected_bytes) =
                        usize::try_from(sample_count).ok().and_then(|n| n.checked_mul(2))
                    else {
                        let reply = error_reply("InvalidParameter", Some("sample_count"));
                        let _ = write_varlink(&stream, reply.as_bytes(), WRITE_TIMEOUT);
                        return;
                    };
                    if let Err(code) = validate_audio_fd(audio_fd.as_fd(), expected_bytes) {
                        error_reply("InvalidParameter", Some(code))
                    } else {
                        let Some(_job_guard) = self.try_acquire_job() else {
                            let reply = error_reply("Busy", None);
                            let _ = write_varlink(&stream, reply.as_bytes(), WRITE_TIMEOUT);
                            return;
                        };
                        match open_model_dir(&self.cfg.models_root, &model_id) {
                            Err(ModelError::NotFound) => error_reply("ModelNotFound", None),
                            Err(ModelError::Invalid(code)) => {
                                error_reply("ModelInvalid", Some(code))
                            }
                            Ok(model_dir_fd) => {
                                let wargs = WorkerArgs {
                                    model_id,
                                    language,
                                    sample_rate,
                                    sample_count,
                                    keys_dir: self.cfg.keys_dir.clone(),
                                    profiles_root: self.cfg.profiles_root.clone(),
                                    accel_device: self.cfg.accel_device.clone(),
                                };
                                match spawn_worker_job(
                                    self.cfg.worker_exe.as_deref(),
                                    &wargs,
                                    audio_fd,
                                    model_dir_fd,
                                    self.cfg.job_timeout,
                                    Some(&stream),
                                ) {
                                    WorkerOutcome::Ok {
                                        transcript,
                                        language,
                                        duration_ms,
                                    } => transcribe_reply(&transcript, &language, duration_ms),
                                    WorkerOutcome::Error { error, code } => {
                                        worker_error_reply(&error, &code)
                                    }
                                    WorkerOutcome::Timeout => error_reply("Timeout", None),
                                    WorkerOutcome::ClientDisconnected => return,
                                }
                            }
                        }
                    }
                }
            }
        };

        let _ = write_varlink(&stream, reply.as_bytes(), WRITE_TIMEOUT);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::accel::{AccelError, EncoderOutput};
    use std::os::fd::BorrowedFd;

    struct Runs(&'static str);
    impl AccelBackend for Runs {
        fn probe(&self) -> (bool, Option<String>) {
            (true, Some(self.0.into()))
        }
        fn matches_accelerator(&self, model: &str) -> bool {
            model == self.0
        }
        fn run_encoder(
            &self,
            _: BorrowedFd<'_>,
            _: &ModelManifest,
            _: &[f32],
            _: usize,
        ) -> Result<EncoderOutput, AccelError> {
            Err(AccelError::Unavailable("test"))
        }
    }

    #[test]
    fn get_status_lists_what_can_be_called_best_first() {
        let model = |id: &str, accel: &str, mel_frames, languages: Option<&[&str]>| ModelManifest {
            format_version: 1,
            model_id: id.into(),
            accelerator: accel.into(),
            mel_frames,
            enc_frames: None,
            enc_dim: None,
            eos_token_id: None,
            supported_languages: languages.map(|l| l.iter().map(|&l| l.into()).collect()),
            encoder_subgraphs: Vec::new(),
            plan_json: None,
            host_consts_bin: None,
            decoder_cad2: "d".into(),
            tokenizer_json: "t".into(),
            files: Vec::new(),
        };
        let installed = vec![
            model("b-short", "here", 1536, Some(&["en", "fr"])),
            model("elsewhere", "other", 3520, None),
            model("long", "here", 3520, Some(&["en"])),
            model("a-short", "here", 1536, None),
            model("huge", "here", 16_384, Some(&["de"])),
        ];
        let listed = callable_models(&Runs("here"), installed.clone());
        let got: Vec<(&str, u32)> =
            listed.iter().map(|m| (m.id.as_str(), m.longest_samples)).collect();
        assert_eq!(
            got,
            [("huge", MAX_SAMPLE_COUNT), ("long", 563_200), ("a-short", 245_760), ("b-short", 245_760)]
        );
        assert_eq!(listed[3].languages, ["en", "fr"]);
        assert_eq!(listed[2].languages, tokenizer::SUPPORTED_LANGUAGES);
        assert!(callable_models(&accel::NoAccelBackend, installed).is_empty());
        assert_eq!(
            status_reply(true, "here", &listed[1..2]),
            r#"{"parameters":{"available":true,"accelerator":"here","models":[{"id":"long","languages":["en"],"longest_samples":563200}]}}"#
        );
    }
}
