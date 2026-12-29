//! Which key the person has chosen for shortcuts (D257): `~/config/desktop/keyboard.json`,
//! `{"shortcutKey": "command"}` or `"control"`, read by the same rules as the portal service reads
//! it (desktop/portal/README.md). Not there or not said is Command; a file that cannot be taken
//! changes nothing. The desktop's own keys are the same with either (lock.rs, launcher.rs,
//! desktops.rs): what this decides is what other apps are told of Command (translate.rs, switcher.rs),
//! and whether Alt-F4 closes a window (`closes`). The same file has the person's typing methods
//! (typing.rs, `Way::listed`), which are told with it.
//!
//! **A new account starts by its keyboard** (D257): in a session on a screen, when there is no
//! file, we write it once, with Command where a Mac's keyboard is there and Control else.
//!
//! **What the methods learned** is forgotten while the file says `"isForgettingWords": true`
//! (Settings), and then we take that out (`has_forgotten`). Nothing else is written by us in a file that is there.

use std::{
    ffi::OsString,
    fs::File,
    io::{self, Read, Write},
    os::{
        fd::{AsRawFd, FromRawFd, OwnedFd},
        unix::fs::{MetadataExt, OpenOptionsExt},
    },
    path::{Path, PathBuf},
    thread,
    time::Duration,
};

use smithay::{
    input::keyboard::{ModifiersState, keysyms},
    reexports::calloop::channel::{Event, Sender, channel},
};

use crate::{state::Comp, typing::Way};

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

type Object = serde_json::Map<String, serde_json::Value>;

/// Which file was read: its number and its time. One that is written anew is another.
pub type FileId = (u64, i64, i64);

/// The object in `file`. None: there is no file. Err: it cannot be taken.
pub fn object(file: &Path) -> Result<Option<Object>, ()> {
    Ok(object_and_id(file)?.map(|(said, _)| said))
}

pub(crate) fn object_and_id(file: &Path) -> Result<Option<(Object, FileId)>, ()> {
    // No link is followed, and a pipe is opened without waiting for a writer.
    let open = match File::options().read(true).custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK).open(file) {
        Ok(open) => open,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(_) => return Err(()),
    };
    let about = open.metadata().map_err(drop)?;
    if !about.is_file() {
        return Err(());
    }
    let mut text = Vec::new();
    open.take(FILE_MOST + 1).read_to_end(&mut text).map_err(drop)?;
    if text.len() as u64 > FILE_MOST {
        return Err(());
    }
    let said = serde_json::from_slice(&text).map_err(drop)?;
    Ok(Some((said, (about.ino(), about.mtime(), about.mtime_nsec()))))
}

#[derive(Debug, PartialEq)]
struct Chosen {
    key: ShortcutKey,
    /// None: it is no list, and the last one stays.
    methods: Option<Vec<Way>>,
    /// It asks to forget what the methods learned.
    forgets: Option<FileId>,
}

const FORGETTING: &str = "isForgettingWords";

/// What `file` says. None: it cannot be taken, and what was understood before stays.
fn chosen(file: &Path) -> Option<Chosen> {
    let (file, id) = object_and_id(file).ok()?.unwrap_or_default();
    let key = match file.get("shortcutKey").and_then(serde_json::Value::as_str) {
        Some("control") => ShortcutKey::Control,
        _ => ShortcutKey::Command,
    };
    Some(Chosen { key, methods: Way::listed(file.get("methods")), forgets: (file.get(FORGETTING) == Some(&true.into())).then_some(id) })
}

/// The methods have forgotten what they learned, and the file asks for it no more. The folder is locked
/// meanwhile, as by the helper that writes for Settings (desktop/system, settings_file.rs).
fn has_forgotten(folder: &Path) -> io::Result<()> {
    let held = File::open(folder)?;
    held.lock()?;
    let file = folder.join(NAME);
    let Ok(Some(mut said)) = object(&file) else { return Ok(()) };
    if said.remove(FORGETTING).is_none() {
        return Ok(());
    }
    let new = folder.join(format!(".{NAME}.new"));
    let _ = std::fs::remove_file(&new);
    let written = File::create_new(&new).and_then(|mut to| {
        writeln!(to, "{}", serde_json::Value::Object(said))?;
        to.sync_all()
    });
    written.and_then(|()| std::fs::rename(&new, &file)).inspect_err(|_| _ = std::fs::remove_file(&new))?;
    held.sync_all()
}

/// Whether the key pressed closes the window with the keyboard: Alt-F4, a habit from Windows,
/// with Control chosen only. `first` is the key's first-level symbol.
/// The keys by which an app quits or closes a window of its own, with the desktop's shortcut key.
pub fn quits_or_shuts(letter: Option<char>, held: &ModifiersState, chosen: ShortcutKey) -> bool {
    let is_held = match chosen {
        ShortcutKey::Command => held.logo && !held.ctrl,
        ShortcutKey::Control => held.ctrl && !held.logo,
    };
    is_held && matches!(letter, Some('q' | 'w'))
}

pub fn closes(first: Option<u32>, held: &ModifiersState, chosen: ShortcutKey) -> bool {
    chosen == ShortcutKey::Control && first == Some(keysyms::KEY_F4) && held.alt && !(held.ctrl || held.logo || held.shift)
}

/// The makers' numbers that a Mac's keyboard says: by cable or built in, and by radio.
const MAC_MAKERS: [&str; 2] = ["05ac", "004c"];

/// Whether one of the input devices listed in `devices` (the kernel's `/sys/class/input`) is a
/// Mac's keyboard: its maker, and that it has the A key, which a remote or a headset has not.
fn is_mac_keyboard_there(devices: &Path) -> bool {
    const KEY_A: u32 = 30;
    let Ok(list) = std::fs::read_dir(devices) else { return false };
    list.flatten().any(|entry| {
        let said = |name: &str| std::fs::read_to_string(entry.path().join(name)).unwrap_or_default();
        // Words of bits in hex, the highest first: A is in the last.
        let last = said("capabilities/key").split_whitespace().last().and_then(|w| u64::from_str_radix(w, 16).ok());
        MAC_MAKERS.contains(&said("id/vendor").trim()) && last.is_some_and(|w| w & (1 << KEY_A) != 0)
    })
}

/// Writes the file for an account that has none. It is made whole and then named, so that nobody
/// reads half of it, and naming it fails where a file has come meanwhile.
fn first_choice(folder: &Path, devices: &Path) -> io::Result<()> {
    let file = folder.join(NAME);
    if file.symlink_metadata().is_ok() {
        return Ok(());
    }
    let key = if is_mac_keyboard_there(devices) { "command" } else { "control" };
    // (`~/config` is the base system's to make.)
    match std::fs::create_dir(folder) {
        Err(e) if e.kind() != io::ErrorKind::AlreadyExists => return Err(e),
        _ => {}
    }
    let new = folder.join(format!("{NAME}.first-{}", std::process::id()));
    let written = File::options().write(true).create_new(true).open(&new).and_then(|mut new| writeln!(new, r#"{{"shortcutKey":"{key}"}}"#));
    let named = written.and_then(|()| std::fs::hard_link(&new, &file));
    let _ = std::fs::remove_file(&new);
    match named {
        Ok(()) => tracing::info!("the key for shortcuts starts as {key}, by the keyboard"),
        Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {}
        Err(e) => return Err(e),
    }
    Ok(())
}

/// Takes the file's word from the thread that reads it: the person's disk is never read on the
/// compositor's own loop (record.rs). Command until it is told. `folder`: instead of the person's,
/// and `wait`: how long a disk takes to be read (both the check's). `devices`: where the
/// keyboards are listed, when an account with no file is to be given one.
pub fn start(state: &mut Comp, folder: Option<OsString>, wait: Duration, devices: Option<PathBuf>) -> io::Result<()> {
    let folder = match folder {
        Some(folder) => PathBuf::from(folder),
        None => PathBuf::from(std::env::var_os("HOME").ok_or(io::ErrorKind::NotFound)?).join("config/desktop"),
    };
    let (tell, told) = channel();
    let ours = folder.clone();
    state
        .handle
        .insert_source(told, move |event, _, state| {
            let Event::Msg(Chosen { key, methods, forgets }) = event else { return };
            if key != state.shortcut_key {
                state.shortcut_key = key;
                tracing::info!("the key for shortcuts: {key:?}");
                state.translate_sync();
            }
            if let Some(methods) = methods {
                state.typing_lists(methods);
            }
            if let Some(id) = forgets {
                let folder = ours.clone();
                state.typing_unlearns(id, move || {
                    if let Err(e) = has_forgotten(&folder) {
                        tracing::warn!("{NAME} still asks to forget the learned words: {e}");
                    }
                });
            }
        })
        .map_err(|e| io::Error::other(e.to_string()))?;
    thread::Builder::new().name("shortcut-key".into()).spawn(move || {
        if let Some(devices) = devices
            && let Err(e) = first_choice(&folder, &devices)
        {
            tracing::warn!("{NAME} is not made: {e}");
        }
        follow(&folder, NAME, wait, &tell, chosen)
    })?;
    Ok(())
}

/// Reads the file `name`, and again after each change in its folder, until nobody is left to tell.
pub fn follow<T>(folder: &Path, name: &str, wait: Duration, tell: &Sender<T>, read: fn(&Path) -> Option<T>) {
    // SAFETY: a plain libc call, and a new descriptor of our own.
    let inotify = match unsafe { libc::inotify_init1(libc::IN_CLOEXEC) } {
        ..0 => Err(io::Error::last_os_error()),
        // SAFETY: it is open, and nobody else's.
        fd => Ok(unsafe { OwnedFd::from_raw_fd(fd) }),
    };
    let file = folder.join(name);
    let (mut above, mut was_broken, mut was_unwatched) = (Vec::new(), false, false);
    loop {
        // Watched first and read second: a change between the two is an event already waiting.
        let watched = inotify.as_ref().map_err(ToString::to_string).and_then(|inotify| {
            crate::layout::watch(inotify, folder, &mut above).map(|()| inotify).map_err(|e| e.to_string())
        });
        thread::sleep(wait);
        let found = read(&file);
        let is_broken = found.is_none();
        if let Some(said) = found
            && tell.send(said).is_err()
        {
            return;
        }
        // (Once, until it can be taken again.)
        if is_broken && !was_broken {
            tracing::warn!("{name} cannot be taken: what was understood stays");
        }
        was_broken = is_broken;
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
                    tracing::warn!("the folder of {name} is not watched: {e}");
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
    fn a_new_account_starts_by_its_keyboard() {
        let root = std::env::temp_dir().join(format!("rouge-first-key-{}", std::process::id()));
        let device = |list: &str, name: &str, maker: &str, keys: &str| {
            let device = root.join(list).join(name);
            std::fs::create_dir_all(device.join("id")).unwrap();
            std::fs::create_dir_all(device.join("capabilities")).unwrap();
            std::fs::write(device.join("id/vendor"), format!("{maker}\n")).unwrap();
            std::fs::write(device.join("capabilities/key"), format!("{keys}\n")).unwrap();
        };
        // A PC's keyboard, and of a Mac's maker a remote: no A key.
        device("pc", "input0", "046d", "1000000000007 ff9f207ac14057ff febeffdfffefffff fffffffffffffffe");
        device("pc", "input1", "05ac", "c000000000000 0");
        device("cable", "input0", "05ac", "10000 fffffffffffffffe");
        device("radio", "input0", "004c", "fffffffffffffffe");
        for (list, key) in [("pc", ShortcutKey::Control), ("cable", ShortcutKey::Command), ("radio", ShortcutKey::Command), ("none", ShortcutKey::Control)] {
            let folder = root.join(format!("{list}-config"));
            first_choice(&folder, &root.join(list)).unwrap();
            assert_eq!(chosen(&folder.join(NAME)), Some(Chosen { key, methods: Some(vec![]), forgets: None }), "{list}");
            assert_eq!(std::fs::read_dir(&folder).unwrap().count(), 1, "{list}: nothing else is left");
        }
        // What is there stays, whatever it says.
        let folder = root.join("pc-config");
        std::fs::write(folder.join(NAME), "{").unwrap();
        first_choice(&folder, &root.join("cable")).unwrap();
        assert_eq!(std::fs::read_to_string(folder.join(NAME)).unwrap(), "{");
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn the_file_says_the_key() {
        let file = std::env::temp_dir().join(format!("rouge-shortcut-key-{}", std::process::id()));
        let says = |key, methods| Some(Chosen { key, methods, forgets: None });
        let (none, korean) = (|| Some(vec![]), || Some(vec![Way::Typing(crate::typing::Method::Korean)]));
        for (text, said) in [
            (r#"{"shortcutKey":"control"}"#, says(ShortcutKey::Control, none())),
            (r#"{"shortcutKey":"command","later":1}"#, says(ShortcutKey::Command, none())),
            (r#"{"shortcutKey":"alt"}"#, says(ShortcutKey::Command, none())),
            ("{}", says(ShortcutKey::Command, none())),
            (r#"{"shortcutKey":"control","methods":[{"typing":"korean"}]}"#, says(ShortcutKey::Control, korean())),
            // What a later version knows, the check's own, and one that is there twice.
            (r#"{"methods":[{"later":"ru"},{"typing":"later"},{"typing":"small"},"korean",1,{"typing":"korean"},{"typing":"korean"}]}"#, says(ShortcutKey::Command, korean())),
            (r#"{"methods":[]}"#, says(ShortcutKey::Command, none())),
            // No list: the last one stays, and the key is the file's.
            (r#"{"shortcutKey":"control","methods":{"typing":"korean"}}"#, says(ShortcutKey::Control, None)),
            (r#"{"isForgettingWords":"true"}"#, says(ShortcutKey::Command, none())),
            ("{", None),
            ("[]", None),
        ] {
            std::fs::write(&file, text).unwrap();
            assert_eq!(chosen(&file), said, "{text}");
        }
        // Layouts, by their code and variant: none that is no layout, or no name of one, or there twice.
        std::fs::write(&file, r#"{"methods":[{"layout":"ch","variant":"fr"},{"typing":"korean"},{"layout":"none"},{"layout":"../de"},{"layout":"fr","variant":1},{"layout":"ch","variant":"fr"},{"layout":"ch"}]}"#).unwrap();
        let ways = chosen(&file).unwrap().methods.unwrap();
        let names: Vec<_> = ways.iter().map(|w| match w {
            Way::Layout(k) => (&*k.names.layout, &*k.names.variant, &*k.name),
            Way::Typing(_) => ("", "", "a method"),
        }).collect();
        assert_eq!(names, [("ch", "fr", "French (Switzerland)"), ("", "", "a method"), ("fr", "", "French"), ("ch", "", "German (Switzerland)")]);
        // One that asks to forget is known when it is read again, and is another once it is written anew.
        let asks = || chosen(&file).unwrap().forgets;
        let new = file.with_extension("new");
        let mut last = None;
        for _ in 0..2 {
            std::fs::write(&new, r#"{"isForgettingWords":true}"#).unwrap();
            std::fs::rename(&new, &file).unwrap();
            assert!(asks().is_some() && asks() != last);
            last = asks();
            assert_eq!(asks(), last);
        }
        std::fs::remove_file(&file).unwrap();
        assert_eq!(chosen(&file), says(ShortcutKey::Command, none()));
    }

    #[test]
    fn what_was_asked_once_is_taken_out_of_the_file_and_nothing_else() {
        let folder = std::env::temp_dir().join(format!("rouge-forgotten-{}", std::process::id()));
        std::fs::create_dir(&folder).unwrap();
        let file = folder.join(NAME);
        has_forgotten(&folder).unwrap();
        for (was, is) in [
            (r#"{"isForgettingWords":true,"methods":[{"typing":"later"}],"shortcutKey":"control"}"#, "{\"methods\":[{\"typing\":\"later\"}],\"shortcutKey\":\"control\"}\n"),
            // Nothing to take out, and what cannot be taken: as they were.
            ("{ }", "{ }"),
            ("{", "{"),
        ] {
            std::fs::write(&file, was).unwrap();
            has_forgotten(&folder).unwrap();
            assert_eq!(std::fs::read_to_string(&file).unwrap(), is);
            assert_eq!(std::fs::read_dir(&folder).unwrap().count(), 1);
        }
        std::fs::remove_dir_all(&folder).unwrap();
    }
}
