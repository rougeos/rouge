//! The display family (T3209): `display.settings`, the screens connected now with the sizes each is
//! offered, and the choice of one.
//!
//! - **What is told** is the `screens` of the compositor's file,
//!   `$XDG_RUNTIME_DIR/rouge-compositor/displays.json` (desktop/compositor/src/displays.rs). Not
//!   there, or not to be taken: not known. That is not an empty list of sizes, which is a screen with
//!   one size alone.
//! - **What is written** is the person's file, `~/config/desktop/screen-size.json`, the size under
//!   the monitor's id. This program alone writes it; the compositor reads it.
//! - **Shown first, kept second.** For a screen that is there, the size is asked of the compositor
//!   (`wish.json`, beside its file; desktop/compositor/src/wish.rs) and kept only once it says that
//!   the screen shows it. So `done` is both. A size that fails ends `refused` with the word for why,
//!   and one with no word in time `unknown`; neither is kept. A screen that is not there has its
//!   choice kept unshown. No file of screens to read: `unavailable`, and nothing is kept.
//! - A write is `{"screen":ID,"size":{"width":W,"height":H}}`, or `{"screen":ID,"isDefault":true}`,
//!   which keeps nothing.
//! - (`screen.settings` is another thing, the time until the screen locks, in `screen.json`.)
use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::thread::sleep;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use rustix::fs::{Mode, OFlags, open};
use rustix::io::Errno;
use rustix::time::{TimerfdClockId, TimerfdFlags, timerfd_create};
use serde_json::{Map, Value as Json, json};

use crate::settings_file::{self, DISPLAY, Failure, Found};
use crate::storage::Watch;
use crate::{input, lines};

/// More than eight screens' worth.
const MAX: u64 = 64 * 1024;
/// The largest side of a size, in points.
const SIDE_MAX: u64 = 16384;
/// The shortest time between two reads.
const PAUSE: Duration = Duration::from_millis(100);
/// How long the compositor's word is waited for: longer than it waits for a frame.
const WORD_WITHIN: Duration = Duration::from_secs(5);
const WORD_PAUSE: Duration = Duration::from_millis(50);

pub fn run() -> ExitCode {
    let file = std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from).filter(|dir| dir.is_absolute()).map(|dir| dir.join("rouge-compositor/displays.json"));
    let folder = settings_file::folder();
    let told_by = file.clone();
    input::spawn(
        move |line| {
            write_line(folder.as_deref(), told_by.as_deref(), &line);
            true
        },
        || std::process::exit(0),
    );
    let Some(file) = file else {
        lines::send(&json!({ "source": DISPLAY.source(), "state": "noService" }));
        loop {
            std::thread::park();
        }
    };
    let Err(e) = follow(&file);
    eprintln!("kit-system: display: cannot watch {}: {e}", file.display());
    ExitCode::FAILURE
}

/// What the compositor says, if it can be taken.
fn screens(file: &Path) -> Option<Json> {
    // No link is followed, and a pipe is opened without waiting for a writer.
    let flags = OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::NOCTTY | OFlags::CLOEXEC;
    let opened = File::from(open(file, flags, Mode::empty()).ok()?);
    if !opened.metadata().ok()?.is_file() {
        return None;
    }
    let mut text = Vec::new();
    opened.take(MAX + 1).read_to_end(&mut text).ok()?;
    if text.len() as u64 > MAX {
        return None;
    }
    let said: Json = serde_json::from_slice(&text).ok()?;
    said["screens"].is_array().then_some(said)
}

fn follow(file: &Path) -> Result<std::convert::Infallible, Errno> {
    // Never armed: the watch is the storage family's, which also waits for a time.
    let timer = timerfd_create(TimerfdClockId::Boottime, TimerfdFlags::CLOEXEC)?;
    let mut last = String::new();
    loop {
        // Watched first and read second: a change between the two is an event already waiting.
        let watch = Watch::new(file)?;
        let started = Instant::now();
        let line = match screens(file) {
            Some(said) => json!({ "source": DISPLAY.source(), "state": "value", "value": { "screens": said["screens"] } }),
            None => json!({ "source": DISPLAY.source(), "state": "unknown" }),
        };
        let text = line.to_string();
        if text != last {
            lines::send(&line);
            last = text;
        }
        watch.wait(&timer)?;
        sleep(PAUSE.saturating_sub(started.elapsed()));
    }
}

/// A monitor's id (the compositor's displays.rs): 16 lower-case hex digits.
pub fn is_monitor(id: &str) -> bool {
    id.len() == 16 && id.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

/// The key that the choice for the screen `id` is kept under: two monitors that say the same share
/// it, the second's id ending in `-2`.
fn monitor_of(id: &str) -> Option<&str> {
    let (monitor, which) = id.split_once('-').map_or((id, None), |(monitor, which)| (monitor, Some(which)));
    let is_which = which.is_none_or(|n| matches!(n.as_bytes(), [b'2'..=b'8']));
    (is_monitor(monitor) && is_which).then_some(monitor)
}

/// The size as it is kept.
fn size(value: &Json) -> Option<Json> {
    let value = value.as_object().filter(|v| v.len() == 2)?;
    let side = |name: &str| value.get(name)?.as_u64().filter(|n| (1..=SIDE_MAX).contains(n));
    Some(json!([side("width")?, side("height")?]))
}

struct Change<'a> {
    screen: &'a str,
    monitor: &'a str,
    /// What is kept (null: nothing).
    kept: Json,
}

/// What a write's value asks.
fn change(value: &Json) -> Option<Change<'_>> {
    let value = value.as_object().filter(|v| v.len() == 2)?;
    let screen = value.get("screen")?.as_str()?;
    let kept = match (value.get("size"), value.get("isDefault")) {
        (Some(asked), None) => size(asked)?,
        (None, Some(Json::Bool(true))) => Json::Null,
        _ => return None,
    };
    Some(Change { screen, monitor: monitor_of(screen)?, kept })
}

/// The wish in its place, whole.
fn put(wish: &Path, token: &str, change: &Change) -> io::Result<()> {
    let temporary = wish.with_extension(token);
    let text = json!({ "wish": token, "screen": change.screen, "size": change.kept }).to_string();
    let written = fs::File::create_new(&temporary).and_then(|mut file| file.write_all(text.as_bytes())).and_then(|()| fs::rename(&temporary, wish));
    if written.is_err() {
        let _ = fs::remove_file(&temporary);
    }
    written
}

/// Has the screen shown the size before it is kept. A failure: it is not to be kept.
fn show(told_by: &Path, change: &Change) -> Result<(), Failure> {
    let wish = told_by.with_file_name("wish.json");
    let since = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos();
    let token = format!("{}-{since}", std::process::id());
    put(&wish, &token, change).map_err(settings_file::unavailable)?;
    let end = Instant::now() + WORD_WITHIN;
    while Instant::now() < end {
        sleep(WORD_PAUSE);
        let said = screens(told_by);
        let answers = said.as_ref().and_then(|said| said["answers"].as_array());
        let Some(result) = answers.into_iter().flatten().find(|a| a["wish"] == token.as_str()).and_then(|a| a["result"].as_str()) else { continue };
        return match result {
            "applied" => Ok(()),
            "superseded" => Err(("superseded", String::new())),
            "not_offered" | "too_large" | "failed" => Err(("refused", result.to_string())),
            // Unplugged while it was tried, or a word of a later compositor's.
            _ => Err(("unknown", String::new())),
        };
    }
    // Another's wish in its place, before ours was read.
    let is_replaced = fs::read(&wish).ok().and_then(|text| serde_json::from_slice::<Json>(&text).ok()).is_some_and(|said| said["wish"] != token.as_str());
    Err((if is_replaced { "superseded" } else { "unknown" }, String::new()))
}

fn keep(folder: Option<&Path>, change: Change, is_built_in: bool) -> Result<(), Failure> {
    let folder = folder.ok_or_else(|| settings_file::unavailable("no HOME, so no file to write"))?;
    // A size kept by a connector's name, as it was before, is the built-in screen's: with a choice
    // made for that screen, it goes.
    let old: Map<String, Json> = match DISPLAY.read(folder) {
        Found::File(object) if is_built_in => object,
        _ => Map::new(),
    };
    let mut changes: Vec<(&str, Json)> = old.keys().filter(|key| !is_monitor(key)).map(|key| (key.as_str(), Json::Null)).collect();
    changes.push((change.monitor, change.kept));
    settings_file::write(&DISPLAY, folder, &changes)
}

fn choose(folder: Option<&Path>, told_by: Option<&Path>, change: Change) -> Result<(), Failure> {
    let not_known = || settings_file::unavailable("the screens are not known");
    let told_by = told_by.ok_or_else(not_known)?;
    let said = screens(told_by).ok_or_else(not_known)?;
    let all = || said["screens"].as_array().into_iter().flatten();
    let is_built_in = all().any(|s| s["isBuiltIn"] == true && s["id"].as_str().and_then(monitor_of) == Some(change.monitor));
    if all().any(|s| s["id"] == change.screen) {
        show(told_by, &change)?;
    }
    keep(folder, change, is_built_in)
}

fn write_line(folder: Option<&Path>, told_by: Option<&Path>, line: &[u8]) {
    let Ok(message) = serde_json::from_slice::<Json>(line) else { return };
    let Some(id) = message["id"].as_u64() else { return };
    if message["write"] != DISPLAY.source() {
        return;
    }
    let end = change(&message["value"]).map(|change| choose(folder, told_by, change));
    settings_file::answer(&DISPLAY, id, end);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_write_names_one_screen_and_one_size_or_the_default() {
        let monitor = "0a1b2c3d4e5f6071";
        let asked = |value: &Json| change(value).map(|c| (c.monitor.to_string(), c.kept));
        let size = json!({"width": 1440, "height": 900});
        assert_eq!(asked(&json!({"screen": monitor, "size": size})), Some((monitor.to_string(), json!([1440, 900]))));
        assert_eq!(asked(&json!({"screen": "0a1b2c3d4e5f6071-2", "isDefault": true})), Some((monitor.to_string(), Json::Null)));
        for bad in [
            json!({"screen": "eDP-1", "isDefault": true}),
            json!({"screen": "0A1B2C3D4E5F6071", "isDefault": true}),
            json!({"screen": "0a1b2c3d4e5f6071-1", "isDefault": true}),
            json!({"screen": monitor}),
            json!({"screen": monitor, "isDefault": false}),
            json!({"screen": monitor, "size": size, "isDefault": true}),
            json!({"screen": monitor, "size": null}),
            json!({"screen": monitor, "size": {"width": 0, "height": 900}}),
            json!({"screen": monitor, "size": {"width": 1440.5, "height": 900}}),
            json!({"screen": monitor, "size": {"width": 20000, "height": 900}}),
            json!({"screen": monitor, "size": [1440, 900]}),
        ] {
            assert_eq!(asked(&bad), None, "{bad}");
        }
    }
}
