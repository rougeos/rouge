// SPDX-License-Identifier: MIT
//! Strict persistence of user preferences and remembered manual brightness levels
//! in `$XDG_STATE_HOME/rouge-power/state.json` using `rouge_peer::state::{load, save}`.
//!
//! Architecture & rules (`os/docs/service.md`):
//! - Bounded at `STATE_MAX` (4 KiB) for both writer and reader.
//! - Strict schema parsing: rejects unknown fields, missing fields, duplicate
//!   keys, non-object JSON, out-of-range values, and unknown schema versions.
//! - Quarantines `state.json` to `state.json.unreadable` ONLY on content/type
//!   errors (corrupt JSON, validation error, oversized `> 4 KiB`, `InvalidData`,
//!   or symlink/`ELOOP`). On `PermissionDenied`, read-only filesystem, I/O
//!   errors, or if renaming itself fails: leaves `state.json` untouched, logs
//!   once, runs in memory with defaults, and disables disk saves
//!   (`read_only_memory_mode = true`).
//! - Tracks `last_saved: Option<PersistedState>` (`None` before `state.json`
//!   exists on disk) so a first user choice matching startup sysfs still writes.
//! - Dedicated plain `std::thread` saver executes ONE save at a time (never
//!   `spawn_blocking`, never blocks the Tokio main loop):
//!   - `SetBrightness` / `StepBrightness` apply immediately and debounce-save
//!     after `SAVE_DEBOUNCE` (1 s). Failed `NotSaved` never clears a newer
//!     waiting debounce deadline.
//!   - `SetPreferences` hands the preference intent + reply channel to the
//!     saver so the main loop stays responsive to keys/events while saving,
//!     replies only after save succeeds/fails, and keeps any concurrent
//!     brightness edits in memory.
//!   - `SaveError::Unsure` marks the store permanently broken and returns
//!     `CommitError::Unsure` so the caller gets `Failed` and the service exits
//!     non-zero to restart cleanly from disk.

use std::collections::VecDeque;
use std::ffi::OsString;
use std::fs::{self, DirBuilder};
use std::io;
use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::sync::mpsc as std_mpsc;
use std::time::Duration;

use rouge_peer::state::{self, SaveError};
use serde::de::{self, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use tokio::sync::{mpsc, oneshot};
use tokio::time::Instant;

use crate::policy::{MAX_IDLE_TIMEOUT_SEC, Preferences};
use crate::profiles::BPS_MAX;
use crate::varlink::{SetPreferencesParams, VarlinkReply};

pub const STATE_FILE: &str = "state.json";
pub const STATE_UNREADABLE_FILE: &str = "state.json.unreadable";
pub const STATE_MAX: usize = 4096;
pub const STATE_VERSION: u32 = 1;
pub const SAVE_DEBOUNCE: Duration = Duration::from_secs(1);

/// On-disk state schema (`$XDG_STATE_HOME/rouge-power/state.json`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct PersistedState {
    pub version: u32,
    pub auto_brightness: bool,
    pub keyboard_idle_timeout_sec: u32,
    pub display_manual_bps: u16,
    pub keyboard_manual_bps: u16,
}

impl PersistedState {
    pub fn from_parts(
        prefs: Preferences,
        display_manual_bps: u16,
        keyboard_manual_bps: u16,
    ) -> Self {
        let prefs = prefs.sanitized();
        Self {
            version: STATE_VERSION,
            auto_brightness: prefs.auto_brightness,
            keyboard_idle_timeout_sec: prefs.keyboard_idle_timeout_sec,
            display_manual_bps: display_manual_bps.min(BPS_MAX),
            keyboard_manual_bps: keyboard_manual_bps.min(BPS_MAX),
        }
    }

    pub fn preferences(&self) -> Preferences {
        Preferences {
            auto_brightness: self.auto_brightness,
            keyboard_idle_timeout_sec: self.keyboard_idle_timeout_sec,
        }
    }

    pub fn with_preferences(mut self, p: SetPreferencesParams) -> Self {
        if let Some(v) = p.auto_brightness {
            self.auto_brightness = v;
        }
        if let Some(v) = p.keyboard_idle_timeout_sec {
            self.keyboard_idle_timeout_sec = v.min(MAX_IDLE_TIMEOUT_SEC);
        }
        self
    }

    pub fn validate(&self) -> Result<(), String> {
        if self.version != STATE_VERSION {
            return Err(format!("unsupported state version {}", self.version));
        }
        if self.keyboard_idle_timeout_sec > MAX_IDLE_TIMEOUT_SEC {
            return Err(format!(
                "keyboard_idle_timeout_sec {} exceeds {MAX_IDLE_TIMEOUT_SEC}",
                self.keyboard_idle_timeout_sec
            ));
        }
        if self.display_manual_bps > BPS_MAX {
            return Err(format!(
                "display_manual_bps {} exceeds {BPS_MAX}",
                self.display_manual_bps
            ));
        }
        if self.keyboard_manual_bps > BPS_MAX {
            return Err(format!(
                "keyboard_manual_bps {} exceeds {BPS_MAX}",
                self.keyboard_manual_bps
            ));
        }
        Ok(())
    }
}

/// Strict object-only deserializer that rejects unknown fields, duplicate keys,
/// array-form structs, null values, and missing required fields.
impl<'de> Deserialize<'de> for PersistedState {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        struct V;
        impl<'de> Visitor<'de> for V {
            type Value = PersistedState;

            fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                f.write_str("a persisted rouge-power state JSON object")
            }

            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<PersistedState, A::Error> {
                const FIELDS: &[&str] = &[
                    "version",
                    "auto_brightness",
                    "keyboard_idle_timeout_sec",
                    "display_manual_bps",
                    "keyboard_manual_bps",
                ];
                let mut version = None;
                let mut auto_brightness = None;
                let mut keyboard_idle_timeout_sec = None;
                let mut display_manual_bps = None;
                let mut keyboard_manual_bps = None;

                while let Some(key) = map.next_key::<String>()? {
                    match key.as_str() {
                        "version" => {
                            if version.is_some() {
                                return Err(de::Error::duplicate_field("version"));
                            }
                            version = Some(map.next_value::<u32>()?);
                        }
                        "auto_brightness" => {
                            if auto_brightness.is_some() {
                                return Err(de::Error::duplicate_field("auto_brightness"));
                            }
                            auto_brightness = Some(map.next_value::<bool>()?);
                        }
                        "keyboard_idle_timeout_sec" => {
                            if keyboard_idle_timeout_sec.is_some() {
                                return Err(de::Error::duplicate_field("keyboard_idle_timeout_sec"));
                            }
                            keyboard_idle_timeout_sec = Some(map.next_value::<u32>()?);
                        }
                        "display_manual_bps" => {
                            if display_manual_bps.is_some() {
                                return Err(de::Error::duplicate_field("display_manual_bps"));
                            }
                            display_manual_bps = Some(map.next_value::<u16>()?);
                        }
                        "keyboard_manual_bps" => {
                            if keyboard_manual_bps.is_some() {
                                return Err(de::Error::duplicate_field("keyboard_manual_bps"));
                            }
                            keyboard_manual_bps = Some(map.next_value::<u16>()?);
                        }
                        _ => return Err(de::Error::unknown_field(&key, FIELDS)),
                    }
                }

                let state = PersistedState {
                    version: version.ok_or_else(|| de::Error::missing_field("version"))?,
                    auto_brightness: auto_brightness
                        .ok_or_else(|| de::Error::missing_field("auto_brightness"))?,
                    keyboard_idle_timeout_sec: keyboard_idle_timeout_sec
                        .ok_or_else(|| de::Error::missing_field("keyboard_idle_timeout_sec"))?,
                    display_manual_bps: display_manual_bps
                        .ok_or_else(|| de::Error::missing_field("display_manual_bps"))?,
                    keyboard_manual_bps: keyboard_manual_bps
                        .ok_or_else(|| de::Error::missing_field("keyboard_manual_bps"))?,
                };
                state.validate().map_err(de::Error::custom)?;
                Ok(state)
            }
        }
        d.deserialize_map(V)
    }
}

pub fn parse_state(bytes: &[u8]) -> Result<PersistedState, String> {
    if bytes.len() > STATE_MAX {
        return Err(format!("state.json exceeds {STATE_MAX} bytes"));
    }
    let state: PersistedState =
        serde_json::from_slice(bytes).map_err(|e| format!("invalid state.json: {e}"))?;
    state.validate()?;
    Ok(state)
}

pub fn format_state(state: &PersistedState) -> Result<Vec<u8>, String> {
    state.validate()?;
    let bytes = serde_json::to_vec(state).map_err(|e| format!("serialize state: {e}"))?;
    if bytes.len() > STATE_MAX {
        return Err(format!("serialized state exceeds {STATE_MAX} bytes"));
    }
    Ok(bytes)
}

/// Resolve `$XDG_STATE_HOME/rouge-power` (or `$STATE_DIRECTORY` if set).
pub fn resolve_state_dir() -> io::Result<PathBuf> {
    resolve_state_dir_from(
        std::env::var_os("XDG_STATE_HOME"),
        std::env::var_os("STATE_DIRECTORY"),
    )
}

pub fn resolve_state_dir_from(
    xdg_state_home: Option<OsString>,
    state_directory: Option<OsString>,
) -> io::Result<PathBuf> {
    if let Some(raw) = xdg_state_home {
        let base = validate_single_abs_dir("XDG_STATE_HOME", raw)?;
        return Ok(base.join("rouge-power"));
    }
    if let Some(raw) = state_directory {
        return validate_single_abs_dir("STATE_DIRECTORY", raw);
    }
    Err(io::Error::new(
        io::ErrorKind::InvalidInput,
        "neither XDG_STATE_HOME nor STATE_DIRECTORY is set",
    ))
}

fn validate_single_abs_dir(var_name: &str, v: OsString) -> io::Result<PathBuf> {
    if v.is_empty() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("{var_name} is empty"),
        ));
    }
    if v.as_encoded_bytes().contains(&b':') {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("{var_name} names more than one directory"),
        ));
    }
    let p = PathBuf::from(&v);
    if !p.is_absolute() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("{var_name} is not an absolute path"),
        ));
    }
    Ok(p)
}

/// Ensure the state directory exists, is not a symlink, and has mode `0700`.
/// Returns `Ok(true)` when the directory is writable, or `Ok(false)` when it
/// exists as a real directory but cannot be chmodded (read-only/permission).
pub fn ensure_state_dir(dir: &Path) -> io::Result<bool> {
    match fs::symlink_metadata(dir) {
        Ok(m) => {
            if m.file_type().is_symlink() || !m.file_type().is_dir() {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    format!("state path {} is not a real directory", dir.display()),
                ));
            }
            match fs::set_permissions(dir, fs::Permissions::from_mode(0o700)) {
                Ok(()) => Ok(true),
                Err(e)
                    if matches!(
                        e.kind(),
                        io::ErrorKind::PermissionDenied | io::ErrorKind::ReadOnlyFilesystem
                    ) =>
                {
                    Ok(false)
                }
                Err(e) => Err(e),
            }
        }
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            DirBuilder::new().recursive(true).mode(0o700).create(dir)?;
            fs::set_permissions(dir, fs::Permissions::from_mode(0o700))?;
            Ok(true)
        }
        Err(e) => Err(e),
    }
}

/// Returns `true` ONLY when an I/O error from `rouge_peer::state::load` means
/// the file itself is bad by content or type (oversized/non-regular `InvalidData`,
/// or symlink `ELOOP` / `is_symlink`). Transient I/O, `PermissionDenied`, and
/// read-only filesystem errors return `false`.
fn is_content_or_type_error(dir: &Path, err: &io::Error) -> bool {
    if err.kind() == io::ErrorKind::InvalidData {
        return true;
    }
    if err.raw_os_error() == Some(rustix::io::Errno::LOOP.raw_os_error()) {
        return true;
    }
    fs::symlink_metadata(dir.join(STATE_FILE))
        .is_ok_and(|m| m.file_type().is_symlink() || !m.file_type().is_file())
}

fn try_quarantine_unreadable_state(dir: &Path, reason: &str) -> Result<(), String> {
    let src = dir.join(STATE_FILE);
    let dst = dir.join(STATE_UNREADABLE_FILE);
    if let Err(e) = fs::rename(&src, &dst)
        && e.kind() != io::ErrorKind::NotFound
    {
        return Err(format!(
            "failed to move unreadable {} to {}: {e}",
            src.display(),
            dst.display()
        ));
    }
    eprintln!(
        "rouge-power: moved unreadable {STATE_FILE} to {STATE_UNREADABLE_FILE} ({reason}); starting with defaults"
    );
    Ok(())
}

#[derive(Debug)]
pub enum CommitError {
    /// Save failed before replacing `state.json`; prior in-memory and on-disk
    /// state remain unchanged.
    NotSaved(String),
    /// Save failed after rename (e.g. dir sync failed) or store is already
    /// broken; the service must stop and restart from disk.
    Unsure(String),
}

impl std::fmt::Display for CommitError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CommitError::NotSaved(e) => write!(f, "state not saved: {e}"),
            CommitError::Unsure(e) => write!(f, "state unsure (restart required): {e}"),
        }
    }
}

impl std::error::Error for CommitError {}

pub type SaveFn = fn(&Path, &str, &[u8], usize) -> Result<(), SaveError>;

pub struct StateStore {
    dir: PathBuf,
    current: PersistedState,
    last_saved: Option<PersistedState>,
    read_only_memory_mode: bool,
    broken: Option<String>,
    save_fn: SaveFn,
}

impl StateStore {
    /// Load `state.json` from `dir`, or initialize in memory with
    /// `default_state` if absent (`last_saved = None`).
    ///
    /// Quarantines `state.json` to `state.json.unreadable` ONLY on content or
    /// type errors (corrupt JSON, validation error, oversized, `InvalidData`,
    /// or symlink). On `PermissionDenied`, read-only filesystem, I/O errors,
    /// or rename failure: leaves `state.json` untouched, logs once, runs in
    /// memory with defaults, and disables disk saves (`read_only_memory_mode = true`).
    pub fn load_or_init(dir: PathBuf, default_state: PersistedState) -> Result<Self, String> {
        default_state.validate()?;
        let dir_writable = match ensure_state_dir(&dir) {
            Ok(w) => w,
            Err(e)
                if matches!(
                    e.kind(),
                    io::ErrorKind::PermissionDenied | io::ErrorKind::ReadOnlyFilesystem
                ) =>
            {
                eprintln!(
                    "rouge-power: cannot access state dir {} ({e}); running in memory without saving",
                    dir.display()
                );
                return Ok(Self {
                    dir,
                    current: default_state,
                    last_saved: None,
                    read_only_memory_mode: true,
                    broken: None,
                    save_fn: state::save,
                });
            }
            Err(e) => return Err(format!("state dir {}: {e}", dir.display())),
        };

        let (current, last_saved, mut read_only_memory_mode) =
            match state::load(&dir, STATE_FILE, STATE_MAX) {
                Ok(None) => (default_state, None, !dir_writable),
                Ok(Some(bytes)) => match parse_state(&bytes) {
                    Ok(parsed) => (parsed, Some(parsed), !dir_writable),
                    Err(reason) => match try_quarantine_unreadable_state(&dir, &reason) {
                        Ok(()) => (default_state, None, !dir_writable),
                        Err(rename_err) => {
                            eprintln!(
                                "rouge-power: {rename_err}; leaving {STATE_FILE} untouched and running in memory without saving"
                            );
                            (default_state, None, true)
                        }
                    },
                },
                Err(e) if is_content_or_type_error(&dir, &e) => {
                    match try_quarantine_unreadable_state(&dir, &e.to_string()) {
                        Ok(()) => (default_state, None, !dir_writable),
                        Err(rename_err) => {
                            eprintln!(
                                "rouge-power: {rename_err}; leaving {STATE_FILE} untouched and running in memory without saving"
                            );
                            (default_state, None, true)
                        }
                    }
                }
                Err(e) => {
                    eprintln!(
                        "rouge-power: cannot read {STATE_FILE} ({e}); leaving it untouched and running in memory without saving"
                    );
                    (default_state, None, true)
                }
            };

        if !dir_writable && !read_only_memory_mode {
            eprintln!(
                "rouge-power: state dir {} is read-only; running in memory without saving",
                dir.display()
            );
            read_only_memory_mode = true;
        }

        Ok(Self {
            dir,
            current,
            last_saved,
            read_only_memory_mode,
            broken: None,
            save_fn: state::save,
        })
    }

    /// Test constructor with injectable save function (`last_saved = Some(initial)`).
    pub fn with_save_fn(dir: PathBuf, initial: PersistedState, save_fn: SaveFn) -> Self {
        Self {
            dir,
            current: initial,
            last_saved: Some(initial),
            read_only_memory_mode: false,
            broken: None,
            save_fn,
        }
    }

    /// Test constructor simulating first sign-in where `state.json` does not yet
    /// exist on disk (`last_saved = None`).
    pub fn with_save_fn_unsaved(dir: PathBuf, initial: PersistedState, save_fn: SaveFn) -> Self {
        Self {
            dir,
            current: initial,
            last_saved: None,
            read_only_memory_mode: false,
            broken: None,
            save_fn,
        }
    }

    pub fn current(&self) -> PersistedState {
        self.current
    }

    pub fn last_saved(&self) -> Option<PersistedState> {
        self.last_saved
    }

    pub fn is_read_only(&self) -> bool {
        self.read_only_memory_mode
    }

    pub fn is_broken(&self) -> bool {
        self.broken.is_some()
    }

    /// Spawn the dedicated `std::thread` saver coordinator with default 1 s debounce.
    pub fn into_saver(self) -> StateSaver {
        self.into_saver_with_debounce(SAVE_DEBOUNCE)
    }

    /// Spawn the dedicated `std::thread` saver coordinator with custom debounce.
    pub fn into_saver_with_debounce(self, debounce: Duration) -> StateSaver {
        StateSaver::spawn(self, debounce)
    }

    /// Synchronous save used by unit tests (no-op in `read_only_memory_mode`).
    pub fn commit(&mut self, next: PersistedState) -> Result<(), CommitError> {
        if let Some(ref why) = self.broken {
            return Err(CommitError::Unsure(why.clone()));
        }
        if self.read_only_memory_mode {
            self.current = next;
            return Ok(());
        }
        if self.last_saved == Some(next) {
            self.current = next;
            return Ok(());
        }
        let bytes = format_state(&next).map_err(CommitError::NotSaved)?;
        match (self.save_fn)(&self.dir, STATE_FILE, &bytes, STATE_MAX) {
            Ok(()) => {
                self.current = next;
                self.last_saved = Some(next);
                Ok(())
            }
            Err(SaveError::NotSaved(e)) => Err(CommitError::NotSaved(e.to_string())),
            Err(e @ SaveError::Unsure(_)) => {
                let msg = e.to_string();
                self.broken = Some(msg.clone());
                Err(CommitError::Unsure(msg))
            }
        }
    }
}

/// A pending `SetPreferences` request handed to the saver so the main loop
/// stays responsive while disk I/O runs on the dedicated saver `std::thread`.
pub struct PendingPrefRequest {
    pub params: SetPreferencesParams,
    pub reply_tx: oneshot::Sender<VarlinkReply>,
}

/// Completed `SetPreferences` outcome returned to the main loop.
pub struct PrefCompletion {
    pub params: SetPreferencesParams,
    pub reply_tx: oneshot::Sender<VarlinkReply>,
    pub result: Result<(), CommitError>,
}

/// High-level saver events returned to the main loop.
pub enum SaverEvent {
    BrightnessSaved,
    BrightnessFailed(CommitError),
    PreferencesDone(PrefCompletion),
}

enum SaverJob {
    Save {
        target: PersistedState,
        bytes: Vec<u8>,
    },
    Flush {
        bytes: Vec<u8>,
        reply: oneshot::Sender<Result<(), SaveError>>,
    },
    Stop,
}

/// Raw result sent from the dedicated saver `std::thread` back to Tokio.
pub struct RawSaveDone {
    saved_target: PersistedState,
    result: Result<(), SaveError>,
}

enum InFlight {
    Brightness,
    Preferences(PendingPrefRequest),
}

/// Non-blocking persistence coordinator backed by ONE plain `std::thread`.
///
/// Guarantees:
/// - Never calls `tokio::task::spawn_blocking` (never holds up Tokio shutdown).
/// - Executes at most one disk save at a time so disk never moves backward.
/// - `SetPreferences` never blocks the main loop: keys/events continue while
///   disk saves, and brightness edits made during save are never overwritten.
/// - `last_saved: Option<PersistedState>` ensures a first user choice matching
///   the initial sysfs/default level still writes `state.json`.
/// - Failed `NotSaved` never clears a newer waiting brightness debounce.
pub struct StateSaver {
    job_tx: std_mpsc::Sender<SaverJob>,
    done_rx: mpsc::UnboundedReceiver<RawSaveDone>,
    debounce: Duration,
    last_saved: Option<PersistedState>,
    desired: PersistedState,
    debounce_deadline: Option<Instant>,
    in_flight: Option<InFlight>,
    queued_prefs: VecDeque<PendingPrefRequest>,
    read_only_memory_mode: bool,
    broken: Option<String>,
}

impl StateSaver {
    fn spawn(store: StateStore, debounce: Duration) -> Self {
        let (job_tx, job_rx) = std_mpsc::channel::<SaverJob>();
        let (done_tx, done_rx) = mpsc::unbounded_channel::<RawSaveDone>();
        let dir = store.dir;
        let save_fn = store.save_fn;

        let _ = std::thread::Builder::new()
            .name("rouge-power-saver".into())
            .spawn(move || {
                while let Ok(job) = job_rx.recv() {
                    match job {
                        SaverJob::Save { target, bytes } => {
                            let result = save_fn(&dir, STATE_FILE, &bytes, STATE_MAX);
                            let _ = done_tx.send(RawSaveDone {
                                saved_target: target,
                                result,
                            });
                        }
                        SaverJob::Flush { bytes, reply } => {
                            let result = save_fn(&dir, STATE_FILE, &bytes, STATE_MAX);
                            let _ = reply.send(result);
                        }
                        SaverJob::Stop => break,
                    }
                }
            });

        Self {
            job_tx,
            done_rx,
            debounce,
            last_saved: store.last_saved,
            desired: store.current,
            debounce_deadline: None,
            in_flight: None,
            queued_prefs: VecDeque::new(),
            read_only_memory_mode: store.read_only_memory_mode,
            broken: store.broken,
        }
    }

    pub fn last_saved(&self) -> Option<PersistedState> {
        self.last_saved
    }

    pub fn desired(&self) -> PersistedState {
        self.desired
    }

    pub fn is_read_only(&self) -> bool {
        self.read_only_memory_mode
    }

    pub fn is_broken(&self) -> bool {
        self.broken.is_some()
    }

    pub fn has_in_flight(&self) -> bool {
        self.in_flight.is_some()
    }

    /// Next debounce wakeup instant ONLY when idle (no save in flight, not
    /// broken, not read-only). `None` at rest for zero wakeups.
    pub fn debounce_deadline(&self) -> Option<Instant> {
        if self.in_flight.is_none()
            && self.broken.is_none()
            && !self.read_only_memory_mode
            && self.queued_prefs.is_empty()
        {
            self.debounce_deadline
        } else {
            None
        }
    }

    /// Record a new manual brightness target and arm the 1 s debounce timer
    /// without blocking the caller.
    pub fn schedule_brightness(&mut self, next: PersistedState) {
        self.desired = next;
        if self.broken.is_some() || self.read_only_memory_mode {
            self.debounce_deadline = None;
            return;
        }
        if self.last_saved == Some(self.desired) && self.in_flight.is_none() {
            self.debounce_deadline = None;
        } else {
            self.debounce_deadline = Some(Instant::now() + self.debounce);
        }
    }

    /// Launch a debounced brightness save if due and idle.
    pub fn start_brightness_save_if_due(&mut self) {
        if self.broken.is_some()
            || self.read_only_memory_mode
            || self.in_flight.is_some()
            || !self.queued_prefs.is_empty()
        {
            return;
        }
        self.debounce_deadline = None;
        if self.last_saved == Some(self.desired) {
            return;
        }
        self.launch_brightness_save(self.desired);
    }

    /// Submit a non-blocking `SetPreferences` save request.
    ///
    /// Returns `Some(PrefCompletion)` immediately ONLY when no disk save is
    /// needed (broken store, `read_only_memory_mode`, or exact state already
    /// on disk and idle); otherwise enqueues/starts the save on the dedicated
    /// `std::thread` and returns `None` immediately so the main loop stays free.
    pub fn submit_preferences(
        &mut self,
        params: SetPreferencesParams,
        current_engine_state: PersistedState,
        reply_tx: oneshot::Sender<VarlinkReply>,
    ) -> Option<PrefCompletion> {
        if let Some(ref why) = self.broken {
            return Some(PrefCompletion {
                params,
                reply_tx,
                result: Err(CommitError::Unsure(why.clone())),
            });
        }
        if self.read_only_memory_mode {
            return Some(PrefCompletion {
                params,
                reply_tx,
                result: Ok(()),
            });
        }
        let candidate = current_engine_state.with_preferences(params);
        if self.in_flight.is_none()
            && self.queued_prefs.is_empty()
            && self.last_saved == Some(candidate)
        {
            self.desired = candidate;
            self.debounce_deadline = None;
            return Some(PrefCompletion {
                params,
                reply_tx,
                result: Ok(()),
            });
        }
        self.queued_prefs
            .push_back(PendingPrefRequest { params, reply_tx });
        if self.in_flight.is_none() {
            return self.try_launch_next_pref(current_engine_state);
        }
        None
    }

    /// Cancel-safe wait for the saver thread to report completion of the
    /// currently in-flight save. Call only when `has_in_flight()` is true.
    pub async fn wait_raw(&mut self) -> Option<RawSaveDone> {
        self.done_rx.recv().await
    }

    /// Process a completed save reported by `wait_raw`.
    pub fn finish_raw(
        &mut self,
        raw: Option<RawSaveDone>,
        current_engine_state: PersistedState,
    ) -> SaverEvent {
        let kind = self.in_flight.take();
        let Some(done) = raw else {
            let msg = "saver thread exited unexpectedly".to_string();
            self.broken = Some(msg.clone());
            self.debounce_deadline = None;
            return match kind {
                Some(InFlight::Preferences(req)) => SaverEvent::PreferencesDone(PrefCompletion {
                    params: req.params,
                    reply_tx: req.reply_tx,
                    result: Err(CommitError::Unsure(msg)),
                }),
                _ => SaverEvent::BrightnessFailed(CommitError::Unsure(msg)),
            };
        };

        match kind {
            Some(InFlight::Preferences(req)) => match done.result {
                Ok(()) => {
                    self.last_saved = Some(done.saved_target);
                    SaverEvent::PreferencesDone(PrefCompletion {
                        params: req.params,
                        reply_tx: req.reply_tx,
                        result: Ok(()),
                    })
                }
                Err(SaveError::NotSaved(e)) => SaverEvent::PreferencesDone(PrefCompletion {
                    params: req.params,
                    reply_tx: req.reply_tx,
                    result: Err(CommitError::NotSaved(e.to_string())),
                }),
                Err(SaveError::Unsure(e)) => {
                    let msg = e.to_string();
                    self.broken = Some(msg.clone());
                    self.debounce_deadline = None;
                    SaverEvent::PreferencesDone(PrefCompletion {
                        params: req.params,
                        reply_tx: req.reply_tx,
                        result: Err(CommitError::Unsure(msg)),
                    })
                }
            },
            Some(InFlight::Brightness) | None => match done.result {
                Ok(()) => {
                    self.last_saved = Some(done.saved_target);
                    if self.last_saved == Some(self.desired) {
                        self.debounce_deadline = None;
                    } else if self.queued_prefs.is_empty() {
                        // A newer brightness change arrived while saving: if its
                        // debounce already elapsed, launch one follow-up save now;
                        // otherwise keep the armed debounce deadline!
                        let due_now = self
                            .debounce_deadline
                            .is_none_or(|dl| dl <= Instant::now());
                        if due_now {
                            self.debounce_deadline = None;
                            self.launch_brightness_save(self.desired);
                        }
                    }
                    // If a preference save was waiting behind this brightness save,
                    // start it right now (if no brightness follow-up took the slot).
                    let _ = current_engine_state;
                    SaverEvent::BrightnessSaved
                }
                Err(SaveError::NotSaved(e)) => {
                    // Point 23: keep `last_saved` unchanged AND NEVER clear a
                    // newer waiting `debounce_deadline`!
                    SaverEvent::BrightnessFailed(CommitError::NotSaved(e.to_string()))
                }
                Err(SaveError::Unsure(e)) => {
                    let msg = e.to_string();
                    self.broken = Some(msg.clone());
                    self.debounce_deadline = None;
                    SaverEvent::BrightnessFailed(CommitError::Unsure(msg))
                }
            },
        }
    }

    /// Called by the main loop right after handling a `SaverEvent` (and
    /// applying any succeeded preferences to `engine`) so any queued
    /// `SetPreferences` starts immediately and any concurrent brightness edits
    /// stay scheduled for persistence.
    pub fn pump_after_event(
        &mut self,
        latest_engine_state: PersistedState,
    ) -> Vec<PrefCompletion> {
        self.desired = latest_engine_state;
        let mut immediate = Vec::new();
        while self.in_flight.is_none() && !self.queued_prefs.is_empty() {
            if let Some(done) = self.try_launch_next_pref(latest_engine_state) {
                immediate.push(done);
            } else {
                break;
            }
        }
        if !self.read_only_memory_mode
            && self.broken.is_none()
            && self.last_saved != Some(self.desired)
            && self.debounce_deadline.is_none()
            && self.in_flight.is_none()
            && self.queued_prefs.is_empty()
        {
            self.debounce_deadline = Some(Instant::now() + self.debounce);
        }
        immediate
    }

    /// Flush any in-flight or pending dirty state on shutdown within `timeout`.
    pub async fn flush_on_shutdown(
        &mut self,
        latest_desired: PersistedState,
        timeout: Duration,
    ) -> Result<(), CommitError> {
        self.desired = latest_desired;
        if self.read_only_memory_mode {
            let _ = self.job_tx.send(SaverJob::Stop);
            return Ok(());
        }
        if let Some(ref why) = self.broken {
            let _ = self.job_tx.send(SaverJob::Stop);
            return Err(CommitError::Unsure(why.clone()));
        }

        let deadline = Instant::now() + timeout;
        if self.in_flight.is_some() {
            match tokio::time::timeout_at(deadline, self.done_rx.recv()).await {
                Ok(Some(done)) => {
                    self.in_flight = None;
                    match done.result {
                        Ok(()) => self.last_saved = Some(done.saved_target),
                        Err(SaveError::NotSaved(_)) => {}
                        Err(SaveError::Unsure(e)) => {
                            let msg = e.to_string();
                            self.broken = Some(msg.clone());
                            let _ = self.job_tx.send(SaverJob::Stop);
                            return Err(CommitError::Unsure(msg));
                        }
                    }
                }
                Ok(None) | Err(_) => {
                    let _ = self.job_tx.send(SaverJob::Stop);
                    return Err(CommitError::NotSaved("shutdown wait for in-flight save timed out".into()));
                }
            }
        }

        self.debounce_deadline = None;
        if self.last_saved == Some(self.desired) {
            let _ = self.job_tx.send(SaverJob::Stop);
            return Ok(());
        }

        let target = self.desired;
        let bytes = format_state(&target).map_err(CommitError::NotSaved)?;
        let (reply_tx, reply_rx) = oneshot::channel();
        if self
            .job_tx
            .send(SaverJob::Flush {
                bytes,
                reply: reply_tx,
            })
            .is_err()
        {
            return Err(CommitError::NotSaved("saver thread unavailable".into()));
        }
        let res = match tokio::time::timeout_at(deadline, reply_rx).await {
            Ok(Ok(Ok(()))) => {
                self.last_saved = Some(target);
                Ok(())
            }
            Ok(Ok(Err(SaveError::NotSaved(e)))) => Err(CommitError::NotSaved(e.to_string())),
            Ok(Ok(Err(SaveError::Unsure(e)))) => {
                let msg = e.to_string();
                self.broken = Some(msg.clone());
                Err(CommitError::Unsure(msg))
            }
            Ok(Err(_)) | Err(_) => Err(CommitError::NotSaved("shutdown flush timed out".into())),
        };
        let _ = self.job_tx.send(SaverJob::Stop);
        res
    }

    fn launch_brightness_save(&mut self, target: PersistedState) {
        let bytes = match format_state(&target) {
            Ok(b) => b,
            Err(e) => {
                eprintln!("rouge-power: failed to serialize state.json: {e}");
                return;
            }
        };
        if self.job_tx.send(SaverJob::Save { target, bytes }).is_ok() {
            self.in_flight = Some(InFlight::Brightness);
        }
    }

    fn try_launch_next_pref(
        &mut self,
        current_engine_state: PersistedState,
    ) -> Option<PrefCompletion> {
        let req = self.queued_prefs.pop_front()?;
        if let Some(ref why) = self.broken {
            return Some(PrefCompletion {
                params: req.params,
                reply_tx: req.reply_tx,
                result: Err(CommitError::Unsure(why.clone())),
            });
        }
        let candidate = current_engine_state.with_preferences(req.params);
        if self.last_saved == Some(candidate) {
            return Some(PrefCompletion {
                params: req.params,
                reply_tx: req.reply_tx,
                result: Ok(()),
            });
        }
        let bytes = match format_state(&candidate) {
            Ok(b) => b,
            Err(e) => {
                return Some(PrefCompletion {
                    params: req.params,
                    reply_tx: req.reply_tx,
                    result: Err(CommitError::NotSaved(e)),
                });
            }
        };
        if self
            .job_tx
            .send(SaverJob::Save {
                target: candidate,
                bytes,
            })
            .is_err()
        {
            return Some(PrefCompletion {
                params: req.params,
                reply_tx: req.reply_tx,
                result: Err(CommitError::NotSaved("saver thread stopped".into())),
            });
        }
        self.in_flight = Some(InFlight::Preferences(req));
        None
    }
}
