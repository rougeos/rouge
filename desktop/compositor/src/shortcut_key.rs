//! Which key the person has chosen for shortcuts (D257): `~/config/desktop/keyboard.json`,
//! `{"shortcutKey": "command"}` or `"control"`, read by the same rules as the portal service reads
//! it (desktop/portal/README.md). Not there or not said is Command; a file that cannot be taken
//! changes nothing. The desktop's own keys are the same with either (lock.rs, launcher.rs,
//! desktops.rs): what this decides is how other apps' keys are translated, which is not built.

use std::{
    ffi::OsString,
    fs::File,
    io::{self, Read},
    os::{
        fd::{AsRawFd, FromRawFd, OwnedFd},
        unix::fs::OpenOptionsExt,
    },
    path::{Path, PathBuf},
};

use smithay::reexports::calloop::{Interest, Mode, PostAction, generic::Generic};

use crate::state::Comp;

const NAME: &str = "keyboard.json";
/// The portal service takes no larger file.
const FILE_MOST: u64 = 16 * 1024;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ShortcutKey {
    #[default]
    Command,
    Control,
}

/// What `file` says. None: it cannot be taken, and what was understood before stays.
fn chosen(file: &Path) -> Option<ShortcutKey> {
    // No link is followed, and a pipe is opened without waiting for a writer.
    let open = match File::options().read(true).custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK).open(file) {
        Ok(open) => open,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Some(ShortcutKey::Command),
        Err(_) => return None,
    };
    if !open.metadata().ok()?.is_file() {
        return None;
    }
    let mut text = Vec::new();
    open.take(FILE_MOST + 1).read_to_end(&mut text).ok()?;
    if text.len() as u64 > FILE_MOST {
        return None;
    }
    let file: serde_json::Map<String, serde_json::Value> = serde_json::from_slice(&text).ok()?;
    Some(match file.get("shortcutKey").and_then(serde_json::Value::as_str) {
        Some("control") => ShortcutKey::Control,
        _ => ShortcutKey::Command,
    })
}

fn look(state: &mut Comp, file: &Path) {
    if let Some(key) = chosen(file).filter(|key| *key != state.shortcut_key) {
        state.shortcut_key = key;
        tracing::info!("the key for shortcuts: {key:?}");
    }
}

/// Reads the file now and from then on as its folder changes. `folder`: instead of the person's
/// (the check's).
pub fn start(state: &mut Comp, folder: Option<OsString>) -> io::Result<()> {
    let folder = match folder {
        Some(folder) => PathBuf::from(folder),
        None => PathBuf::from(std::env::var_os("HOME").ok_or(io::ErrorKind::NotFound)?).join("config/desktop"),
    };
    let file = folder.join(NAME);
    let mut above = Vec::new();
    // SAFETY: a plain libc call, and a new descriptor of our own.
    let watched = match unsafe { libc::inotify_init1(libc::IN_NONBLOCK | libc::IN_CLOEXEC) } {
        ..0 => Err(io::Error::last_os_error()),
        fd => {
            // SAFETY: it is open, and nobody else's.
            let inotify = unsafe { OwnedFd::from_raw_fd(fd) };
            crate::layout::watch(&inotify, &folder, &mut above).map(|()| inotify)
        }
    };
    // Read once it is watched, so that no change is missed; and where it cannot be, too.
    look(state, &file);
    let inotify = watched?;
    state
        .handle
        .insert_source(Generic::new(inotify, Interest::READ, Mode::Level), move |_, inotify, state| {
            let mut buf = [0u8; 4096];
            // SAFETY: reading into a local buffer of its size; the events are not parsed.
            while unsafe { libc::read(inotify.as_raw_fd(), buf.as_mut_ptr().cast(), buf.len()) } > 0 {}
            if let Err(e) = crate::layout::watch(inotify, &folder, &mut above) {
                tracing::warn!("the folder of the key for shortcuts is not watched: {e}");
            }
            look(state, &file);
            Ok(PostAction::Continue)
        })
        .map(drop)
        .map_err(|e| io::Error::other(e.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_file_says_the_key() {
        let file = std::env::temp_dir().join(format!("rouge-shortcut-key-{}", std::process::id()));
        for (text, key) in [
            (r#"{"shortcutKey":"control"}"#, Some(ShortcutKey::Control)),
            (r#"{"shortcutKey":"command","later":1}"#, Some(ShortcutKey::Command)),
            (r#"{"shortcutKey":"alt"}"#, Some(ShortcutKey::Command)),
            ("{}", Some(ShortcutKey::Command)),
            ("{", None),
            ("[]", None),
        ] {
            std::fs::write(&file, text).unwrap();
            assert_eq!(chosen(&file), key, "{text}");
        }
        std::fs::remove_file(&file).unwrap();
        assert_eq!(chosen(&file), Some(ShortcutKey::Command));
    }
}
