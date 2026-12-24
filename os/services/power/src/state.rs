// SPDX-License-Identifier: MIT
//! Strict persistence of user preferences and remembered manual brightness levels
//! in `$XDG_STATE_HOME/rouge-power/state.json` using `rouge_peer::state::{load, save}`.
//!
//! Rules (`os/docs/service.md`):
//! - Bounded at `STATE_MAX` (4 KiB) for both writer and reader.
//! - Strict schema parsing: rejects unknown fields, missing fields, duplicate
//!   keys, non-object JSON, out-of-range values, and unknown schema versions.
//! - Unreadable `state.json` (corrupt JSON, unknown version, unknown fields,
//!   oversized, symlink) is moved atomically to `state.json.unreadable` with
//!   one log line and defaults are used so the service still starts cleanly.
//! - `SetPreferences` is save-then-reply (memory updated only after save succeeds).
//! - `SetBrightness` / `StepBrightness` apply immediately and flush to disk
//!   after `SAVE_DEBOUNCE` (1 s) of rest via `spawn_blocking`, serialized with
//!   at most one save in flight and flushed synchronously on clean shutdown.
//! - `SaveError::NotSaved` keeps prior on-disk state intact.
//! - `SaveError::Unsure` marks the store broken so nothing more is ever saved,
//!   and the service exits cleanly so the compositor restarts it from disk.

use std::ffi::OsString;
use std::fs::{self, DirBuilder};
use std::io;
use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::time::Duration;

use rouge_peer::state::{self, SaveError};
use serde::de::{self, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use tokio::task::JoinHandle;
use tokio::time::Instant;

use crate::policy::{MAX_IDLE_TIMEOUT_SEC, Preferences};
use crate::profiles::BPS_MAX;

pub const STATE_FILE: &str = "state.json";
pub const STATE_UNREADABLE_FILE: &str = "state.json.unreadable";
pub const STATE_MAX: usize = 4096;
pub const STATE_VERSION: u32 = 1;
pub const SAVE_DEBOUNCE: Duration = Duration::from_secs(1);

/// On-disk state schema (`$XDG_STATE_HOME/rouge-power/state.json`).
/// Deliberately excludes transient idle/override state and excludes any
/// `manual_mode` or `offset_bps` fields.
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

/// Resolve `$XDG_STATE_HOME/rouge-power` (or `$STATE_DIRECTORY` if set as a
/// systemd user unit). Rejects empty, relative, or colon-separated values.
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
pub fn ensure_state_dir(dir: &Path) -> io::Result<()> {
    match fs::symlink_metadata(dir) {
        Ok(m) => {
            if m.file_type().is_symlink() || !m.file_type().is_dir() {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    format!("state path {} is not a real directory", dir.display()),
                ));
            }
            fs::set_permissions(dir, fs::Permissions::from_mode(0o700))?;
            Ok(())
        }
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            DirBuilder::new().recursive(true).mode(0o700).create(dir)?;
            fs::set_permissions(dir, fs::Permissions::from_mode(0o700))?;
            Ok(())
        }
        Err(e) => Err(e),
    }
}

fn quarantine_unreadable_state(dir: &Path, reason: &str) -> Result<(), String> {
    let src = dir.join(STATE_FILE);
    let dst = dir.join(STATE_UNREADABLE_FILE);
    // Atomic rename replaces any previous .unreadable and moves a symlink
    // itself without following it.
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
    broken: Option<String>,
    save_fn: SaveFn,
}

impl StateStore {
    /// Load `state.json` from `dir`, or initialize in-memory with
    /// `default_state` if no file exists yet. If `state.json` is unreadable
    /// (corrupt JSON, unknown version, unknown fields, oversized, or symlink),
    /// atomically renames it to `state.json.unreadable`, logs ONE line to
    /// stderr, and starts cleanly with `default_state`.
    pub fn load_or_init(dir: PathBuf, default_state: PersistedState) -> Result<Self, String> {
        default_state.validate()?;
        ensure_state_dir(&dir).map_err(|e| format!("state dir {}: {e}", dir.display()))?;
        let current = match state::load(&dir, STATE_FILE, STATE_MAX) {
            Ok(None) => default_state,
            Ok(Some(bytes)) => match parse_state(&bytes) {
                Ok(parsed) => parsed,
                Err(reason) => {
                    quarantine_unreadable_state(&dir, &reason)?;
                    default_state
                }
            },
            Err(e) => {
                quarantine_unreadable_state(&dir, &e.to_string())?;
                default_state
            }
        };
        Ok(Self {
            dir,
            current,
            broken: None,
            save_fn: state::save,
        })
    }

    /// Test constructor with injectable save function.
    pub fn with_save_fn(dir: PathBuf, initial: PersistedState, save_fn: SaveFn) -> Self {
        Self {
            dir,
            current: initial,
            broken: None,
            save_fn,
        }
    }

    pub fn current(&self) -> PersistedState {
        self.current
    }

    pub fn is_broken(&self) -> bool {
        self.broken.is_some()
    }

    /// Convert into an async debounced persistence coordinator.
    pub fn into_debounced(self) -> DebouncedStateSaver {
        self.into_debounced_with_debounce(SAVE_DEBOUNCE)
    }

    /// Convert into an async debounced persistence coordinator with a custom
    /// debounce interval (useful for deterministic tests).
    pub fn into_debounced_with_debounce(self, debounce: Duration) -> DebouncedStateSaver {
        DebouncedStateSaver {
            dir: self.dir,
            save_fn: self.save_fn,
            debounce,
            last_saved: self.current,
            desired: self.current,
            debounce_deadline: None,
            in_flight: None,
            broken: self.broken,
        }
    }

    /// Persist `next` to disk before updating memory.
    /// - `Ok(())`: memory updated to `next`.
    /// - `Err(CommitError::NotSaved(_))`: memory stays at prior `self.current`.
    /// - `Err(CommitError::Unsure(_))`: store permanently marked broken;
    ///   subsequent commits refuse to touch disk and caller must exit cleanly.
    pub fn commit(&mut self, next: PersistedState) -> Result<(), CommitError> {
        if let Some(ref why) = self.broken {
            return Err(CommitError::Unsure(why.clone()));
        }
        if next == self.current {
            return Ok(());
        }
        let bytes = format_state(&next).map_err(CommitError::NotSaved)?;
        match (self.save_fn)(&self.dir, STATE_FILE, &bytes, STATE_MAX) {
            Ok(()) => {
                self.current = next;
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

type BackgroundSaveResult = (PersistedState, Result<(), SaveError>);

/// Async serialized persistence coordinator:
/// - `SetBrightness` / `StepBrightness` schedule a non-blocking debounced save
///   (`SAVE_DEBOUNCE`, default 1 s) executed via `tokio::task::spawn_blocking`,
///   with at most ONE save in flight at a time.
/// - `SetPreferences` awaits any in-flight save first (so disk never moves
///   backward) and then saves before returning (`save-then-reply`).
/// - `flush_on_shutdown` waits for any in-flight save and synchronously flushes
///   any remaining dirty brightness state before process exit.
pub struct DebouncedStateSaver {
    dir: PathBuf,
    save_fn: SaveFn,
    debounce: Duration,
    last_saved: PersistedState,
    desired: PersistedState,
    debounce_deadline: Option<Instant>,
    in_flight: Option<JoinHandle<BackgroundSaveResult>>,
    broken: Option<String>,
}

impl DebouncedStateSaver {
    pub fn last_saved(&self) -> PersistedState {
        self.last_saved
    }

    pub fn desired(&self) -> PersistedState {
        self.desired
    }

    pub fn is_broken(&self) -> bool {
        self.broken.is_some()
    }

    pub fn has_in_flight(&self) -> bool {
        self.in_flight.is_some()
    }

    /// Returns the next debounce wakeup instant ONLY when idle (no save in
    /// flight and not broken). Returns `None` at rest for zero wakeups.
    pub fn debounce_deadline(&self) -> Option<Instant> {
        if self.in_flight.is_none() && self.broken.is_none() {
            self.debounce_deadline
        } else {
            None
        }
    }

    /// Record a new manual brightness target and (re)arm the debounce timer
    /// without blocking the caller.
    pub fn schedule_brightness(&mut self, next: PersistedState) {
        if self.broken.is_some() {
            return;
        }
        self.desired = next;
        if self.desired == self.last_saved && self.in_flight.is_none() {
            self.debounce_deadline = None;
        } else {
            self.debounce_deadline = Some(Instant::now() + self.debounce);
        }
    }

    /// Called when `debounce_deadline()` fires: starts a single background
    /// `spawn_blocking` save if `desired != last_saved` and no save is in flight.
    pub fn start_save_if_due(&mut self) {
        if self.broken.is_some() || self.in_flight.is_some() {
            return;
        }
        self.debounce_deadline = None;
        if self.desired == self.last_saved {
            return;
        }
        self.launch_background_save(self.desired);
    }

    /// Cancel-safe await for the currently in-flight background save.
    /// Call only when `has_in_flight()` is true (e.g. guarded in `tokio::select!`).
    pub async fn wait_in_flight(&mut self) -> Result<(), CommitError> {
        let join_res = match self.in_flight.as_mut() {
            Some(handle) => handle.await,
            None => return Ok(()),
        };
        self.in_flight = None;
        self.handle_completed_save(join_res, true)
    }

    /// Save-then-reply persistence for `SetPreferences`, cleanly serialized
    /// after any in-flight debounced brightness save so disk never moves
    /// backward.
    pub async fn commit_preferences(&mut self, candidate: PersistedState) -> Result<(), CommitError> {
        if let Some(ref why) = self.broken {
            return Err(CommitError::Unsure(why.clone()));
        }
        if let Some(handle) = self.in_flight.take() {
            let join_res = handle.await;
            if let Err(CommitError::Unsure(e)) = self.handle_completed_save(join_res, false) {
                return Err(CommitError::Unsure(e));
            }
        }
        if candidate == self.last_saved {
            self.desired = candidate;
            self.debounce_deadline = None;
            return Ok(());
        }
        let bytes = format_state(&candidate).map_err(CommitError::NotSaved)?;
        let dir = self.dir.clone();
        let save_fn = self.save_fn;
        let res = tokio::task::spawn_blocking(move || save_fn(&dir, STATE_FILE, &bytes, STATE_MAX))
            .await
            .map_err(|e| {
                let msg = format!("state save task failed: {e}");
                self.broken = Some(msg.clone());
                CommitError::Unsure(msg)
            })?;
        match res {
            Ok(()) => {
                self.last_saved = candidate;
                self.desired = candidate;
                self.debounce_deadline = None;
                Ok(())
            }
            Err(SaveError::NotSaved(e)) => Err(CommitError::NotSaved(e.to_string())),
            Err(SaveError::Unsure(e)) => {
                let msg = e.to_string();
                self.broken = Some(msg.clone());
                self.debounce_deadline = None;
                Err(CommitError::Unsure(msg))
            }
        }
    }

    /// Flush any in-flight or dirty pending brightness state synchronously
    /// before clean shutdown (`SIGTERM` / `SIGINT`).
    pub async fn flush_on_shutdown(&mut self) -> Result<(), CommitError> {
        if let Some(handle) = self.in_flight.take() {
            let join_res = handle.await;
            if let Err(CommitError::Unsure(e)) = self.handle_completed_save(join_res, false) {
                return Err(CommitError::Unsure(e));
            }
        }
        if let Some(ref why) = self.broken {
            return Err(CommitError::Unsure(why.clone()));
        }
        self.debounce_deadline = None;
        if self.desired == self.last_saved {
            return Ok(());
        }
        let target = self.desired;
        let bytes = format_state(&target).map_err(CommitError::NotSaved)?;
        match (self.save_fn)(&self.dir, STATE_FILE, &bytes, STATE_MAX) {
            Ok(()) => {
                self.last_saved = target;
                Ok(())
            }
            Err(SaveError::NotSaved(e)) => Err(CommitError::NotSaved(e.to_string())),
            Err(SaveError::Unsure(e)) => {
                let msg = e.to_string();
                self.broken = Some(msg.clone());
                Err(CommitError::Unsure(msg))
            }
        }
    }

    fn launch_background_save(&mut self, target: PersistedState) {
        let bytes = match format_state(&target) {
            Ok(b) => b,
            Err(e) => {
                eprintln!("rouge-power: failed to serialize state.json: {e}");
                return;
            }
        };
        let dir = self.dir.clone();
        let save_fn = self.save_fn;
        self.in_flight = Some(tokio::task::spawn_blocking(move || {
            let res = save_fn(&dir, STATE_FILE, &bytes, STATE_MAX);
            (target, res)
        }));
    }

    fn handle_completed_save(
        &mut self,
        join_res: Result<BackgroundSaveResult, tokio::task::JoinError>,
        allow_followup: bool,
    ) -> Result<(), CommitError> {
        let (saved_target, save_res) = match join_res {
            Ok(pair) => pair,
            Err(e) => {
                let msg = format!("state save task failed: {e}");
                self.broken = Some(msg.clone());
                self.debounce_deadline = None;
                return Err(CommitError::Unsure(msg));
            }
        };
        match save_res {
            Ok(()) => {
                self.last_saved = saved_target;
                if self.desired == self.last_saved {
                    self.debounce_deadline = None;
                } else if allow_followup {
                    // If a newer target arrived while saving and its debounce
                    // already elapsed (or was cleared), save once more now.
                    let due_now = match self.debounce_deadline {
                        None => true,
                        Some(dl) => dl <= Instant::now(),
                    };
                    if due_now {
                        self.debounce_deadline = None;
                        self.launch_background_save(self.desired);
                    }
                }
                Ok(())
            }
            Err(SaveError::NotSaved(e)) => {
                self.debounce_deadline = None;
                Err(CommitError::NotSaved(e.to_string()))
            }
            Err(SaveError::Unsure(e)) => {
                let msg = e.to_string();
                self.broken = Some(msg.clone());
                self.debounce_deadline = None;
                Err(CommitError::Unsure(msg))
            }
        }
    }
}
