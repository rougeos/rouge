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
    thread,
    time::Duration,
};

use smithay::reexports::calloop::channel::{Event, Sender, channel};

use crate::state::Comp;

const NAME: &str = "keyboard.json";
/// The portal service takes no larger file.
const FILE_MOST: u64 = 16 * 1024;
/// The shortest time between two reads, however often the file is written.
const PAUSE: Duration = Duration::from_millis(100);
/// How often to try again when nothing can be watched.
const RETRY: Duration = Duration::from_secs(30);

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

/// Takes the file's word from the thread that reads it: the person's disk is never read on the
/// compositor's own loop (record.rs). Command until it is told. `folder`: instead of the person's,
/// and `wait`: how long a disk takes to be read (both the check's).
pub fn start(state: &mut Comp, folder: Option<OsString>, wait: Duration) -> io::Result<()> {
    let folder = match folder {
        Some(folder) => PathBuf::from(folder),
        None => PathBuf::from(std::env::var_os("HOME").ok_or(io::ErrorKind::NotFound)?).join("config/desktop"),
    };
    let (tell, told) = channel();
    state
        .handle
        .insert_source(told, |event, _, state| {
            if let Event::Msg(key) = event
                && key != state.shortcut_key
            {
                state.shortcut_key = key;
                tracing::info!("the key for shortcuts: {key:?}");
            }
        })
        .map_err(|e| io::Error::other(e.to_string()))?;
    thread::Builder::new().name("shortcut-key".into()).spawn(move || follow(&folder, wait, &tell))?;
    Ok(())
}

/// Reads the file, and again after each change in its folder, until nobody is left to tell.
fn follow(folder: &Path, wait: Duration, tell: &Sender<ShortcutKey>) {
    // SAFETY: a plain libc call, and a new descriptor of our own.
    let inotify = match unsafe { libc::inotify_init1(libc::IN_CLOEXEC) } {
        ..0 => Err(io::Error::last_os_error()),
        // SAFETY: it is open, and nobody else's.
        fd => Ok(unsafe { OwnedFd::from_raw_fd(fd) }),
    };
    let file = folder.join(NAME);
    let (mut above, mut was_broken, mut was_unwatched) = (Vec::new(), false, false);
    loop {
        // Watched first and read second: a change between the two is an event already waiting.
        let watched = inotify.as_ref().map_err(ToString::to_string).and_then(|inotify| {
            crate::layout::watch(inotify, folder, &mut above).map(|()| inotify).map_err(|e| e.to_string())
        });
        thread::sleep(wait);
        let found = chosen(&file);
        if let Some(key) = found
            && tell.send(key).is_err()
        {
            return;
        }
        // (Once, until it can be taken again.)
        if found.is_none() && !was_broken {
            tracing::warn!("the key for shortcuts: {NAME} cannot be taken: what was understood stays");
        }
        was_broken = found.is_none();
        match watched {
            Ok(inotify) => {
                was_unwatched = false;
                let mut buf = [0u8; 4096];
                // SAFETY: reading into a local buffer of its size; the events are not parsed.
                unsafe { libc::read(inotify.as_raw_fd(), buf.as_mut_ptr().cast(), buf.len()) };
                thread::sleep(PAUSE);
            }
            Err(e) => {
                if !was_unwatched {
                    tracing::warn!("the folder of the key for shortcuts is not watched: {e}");
                }
                was_unwatched = true;
                thread::sleep(RETRY);
            }
        }
    }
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
