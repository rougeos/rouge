// SPDX-License-Identifier: MIT
//! Strict persistence of user preferences and remembered manual brightness levels
//! in `$XDG_STATE_HOME/rouge-power/state.json` using `rouge_peer::state::{load, save}`.
//!
//! Rules (`os/docs/service.md`):
//! - Bounded at `STATE_MAX` (4 KiB) for both writer and reader.
//! - Strict schema parsing: rejects unknown fields, missing fields, duplicate
//!   keys, non-object JSON, out-of-range values, and unknown schema versions.
//! - Memory is updated ONLY after `save` succeeds.
//! - `SaveError::NotSaved` keeps prior in-memory state intact.
//! - `SaveError::Unsure` marks the store broken so nothing more is ever saved,
//!   and the service exits cleanly so the compositor restarts it from disk.

use std::ffi::OsString;
use std::fs::{self, DirBuilder};
use std::io;
use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
use std::path::{Path, PathBuf};

use rouge_peer::state::{self, SaveError};
use serde::de::{self, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};

use crate::policy::{MAX_IDLE_TIMEOUT_SEC, Preferences};
use crate::profiles::BPS_MAX;

pub const STATE_FILE: &str = "state.json";
pub const STATE_MAX: usize = 4096;
pub const STATE_VERSION: u32 = 1;

/// On-disk state schema (`$XDG_STATE_HOME/rouge-power/state.json`).
/// Deliberately excludes transient idle/override state and excludes any
/// `manual_mode` or `offset_bps` fields.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct PersistedState {
    pub version: u32,
    pub display_auto: bool,
    pub keyboard_auto: bool,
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
            display_auto: prefs.display_auto,
            keyboard_auto: prefs.keyboard_auto,
            keyboard_idle_timeout_sec: prefs.keyboard_idle_timeout_sec,
            display_manual_bps: display_manual_bps.min(BPS_MAX),
            keyboard_manual_bps: keyboard_manual_bps.min(BPS_MAX),
        }
    }

    pub fn preferences(&self) -> Preferences {
        Preferences {
            display_auto: self.display_auto,
            keyboard_auto: self.keyboard_auto,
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
                    "display_auto",
                    "keyboard_auto",
                    "keyboard_idle_timeout_sec",
                    "display_manual_bps",
                    "keyboard_manual_bps",
                ];
                let mut version = None;
                let mut display_auto = None;
                let mut keyboard_auto = None;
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
                        "display_auto" => {
                            if display_auto.is_some() {
                                return Err(de::Error::duplicate_field("display_auto"));
                            }
                            display_auto = Some(map.next_value::<bool>()?);
                        }
                        "keyboard_auto" => {
                            if keyboard_auto.is_some() {
                                return Err(de::Error::duplicate_field("keyboard_auto"));
                            }
                            keyboard_auto = Some(map.next_value::<bool>()?);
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
                    display_auto: display_auto
                        .ok_or_else(|| de::Error::missing_field("display_auto"))?,
                    keyboard_auto: keyboard_auto
                        .ok_or_else(|| de::Error::missing_field("keyboard_auto"))?,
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
    /// Load `state.json` strictly from `dir`, or initialize in-memory with
    /// `default_state` if no file exists yet. Never silently resets corrupt,
    /// unknown-version, symlinked, or oversized state files.
    pub fn load_or_init(dir: PathBuf, default_state: PersistedState) -> Result<Self, String> {
        default_state.validate()?;
        ensure_state_dir(&dir).map_err(|e| format!("state dir {}: {e}", dir.display()))?;
        let current = match state::load(&dir, STATE_FILE, STATE_MAX) {
            Ok(None) => default_state,
            Ok(Some(bytes)) => parse_state(&bytes)?,
            Err(e) => return Err(format!("load {STATE_FILE}: {e}")),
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
