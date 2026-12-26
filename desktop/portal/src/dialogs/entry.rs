//! What an app's installed desktop entry says of its right to save: that the app only shows files
//! (D239), and whether Flatpak runs it. It is read on a thread of its own, since the folders it is
//! in may be on any disk.
use std::fs::File;
use std::io::{self, Read};
use std::path::{Path, PathBuf};

use rustix::fs::{Mode, OFlags};

const WORD: &str = "X-Rouge-OpensReadOnly";
/// Flatpak writes it, with the app's id, into each entry that it installs.
const FLATPAK: &str = "X-Flatpak";
/// An entry with every language's texts is some 30 KB.
const MAX: u64 = 256 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Entry {
    /// The app only shows files.
    Shows,
    /// It runs in a sandbox, which holds it to the right it is given with a file.
    Sandboxed,
    /// It runs outside of one, or has no entry. Nothing would hold it to reading only.
    Free,
    /// Nobody knows what it says.
    Unreadable,
}

/// The folders that entries are installed in, the person's own first.
pub fn folders() -> Vec<PathBuf> {
    let of = |name: &str, default: &str| std::env::var_os(name).filter(|value| !value.is_empty()).unwrap_or_else(|| default.into());
    let home = PathBuf::from(of("HOME", "/nowhere"));
    let own = match std::env::var_os("XDG_DATA_HOME") {
        Some(folder) if !folder.is_empty() => folder.into(),
        _ => home.join(".local/share"),
    };
    let mut folders = vec![own.clone(), own.join("flatpak/exports/share")];
    folders.extend(std::env::split_paths(&of("XDG_DATA_DIRS", "/usr/local/share:/usr/share")));
    folders.push("/var/lib/flatpak/exports/share".into());
    folders
}

/// The first entry found is the app's.
pub fn read(app: &str, folders: &[PathBuf]) -> Entry {
    for folder in folders {
        match text(&folder.join("applications").join(format!("{app}.desktop"))) {
            Ok(text) if has(&text, WORD, |value| value == "true") => return Entry::Shows,
            Ok(text) if has(&text, FLATPAK, |value| !value.is_empty()) => return Entry::Sandboxed,
            Ok(_) => return Entry::Free,
            Err(error) if matches!(error.kind(), io::ErrorKind::NotFound | io::ErrorKind::NotADirectory) => {}
            Err(_) => return Entry::Unreadable,
        }
    }
    Entry::Free
}

fn text(path: &Path) -> io::Result<String> {
    // Links are followed: Flatpak's folder holds nothing else. A pipe is not waited for.
    let flags = OFlags::RDONLY | OFlags::NONBLOCK | OFlags::NOCTTY | OFlags::CLOEXEC;
    let file = File::from(rustix::fs::open(path, flags, Mode::empty())?);
    if !file.metadata()?.is_file() {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    let mut text = String::new();
    file.take(MAX.saturating_add(1)).read_to_string(&mut text)?;
    if text.len() as u64 > MAX { Err(io::ErrorKind::FileTooLarge.into()) } else { Ok(text) }
}

/// Whether the entry has the key with such a value. It counts in the entry's own part alone, not under
/// one of its actions.
fn has(text: &str, key: &str, is_meant: impl Fn(&str) -> bool) -> bool {
    let own = text.lines().skip_while(|line| line.trim_end() != "[Desktop Entry]").skip(1).take_while(|line| !line.starts_with('['));
    own.filter_map(|line| line.split_once('=')).any(|(found, value)| found.trim_end() == key && is_meant(value.trim()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn has_word(text: &str) -> bool {
        has(text, WORD, |value| value == "true")
    }

    #[test]
    fn the_word_is_read_in_its_own_part() {
        for yes in ["[Desktop Entry]\nX-Rouge-OpensReadOnly=true\n", "# a\n[Desktop Entry]\nName=a\nX-Rouge-OpensReadOnly = true \n[Desktop Action a]"] {
            assert!(has_word(yes), "{yes}");
        }
        for no in [
            "",
            "X-Rouge-OpensReadOnly=true",
            "[Desktop Entry]\nX-Rouge-OpensReadOnly=false",
            "[Desktop Entry]\n#X-Rouge-OpensReadOnly=true",
            "[Desktop Entry]\nName=a\n[Desktop Action a]\nX-Rouge-OpensReadOnly=true",
        ] {
            assert!(!has_word(no), "{no}");
        }
    }

    #[test]
    fn the_first_entry_counts_and_a_damaged_one_says_nothing() {
        let root = std::env::temp_dir().join(format!("rouge-portal-{}-entries", std::process::id()));
        let folders = ["own", "system"].map(|name| root.join(name));
        for folder in &folders {
            std::fs::create_dir_all(folder.join("applications")).expect("a folder");
        }
        let put = |folder: usize, app: &str, text: &[u8]| std::fs::write(folders[folder].join(format!("applications/{app}.desktop")), text).expect("an entry");
        put(1, "viewer", b"[Desktop Entry]\nX-Rouge-OpensReadOnly=true\n");
        put(1, "both", b"[Desktop Entry]\nX-Rouge-OpensReadOnly=true\n");
        put(0, "both", b"[Desktop Entry]\n");
        put(1, "flatpak", b"[Desktop Entry]\nX-Flatpak=flatpak\n");
        put(1, "flatpak-viewer", b"[Desktop Entry]\nX-Flatpak=flatpak-viewer\nX-Rouge-OpensReadOnly=true\n");
        put(1, "empty", b"[Desktop Entry]\nX-Flatpak=\nX-Flatpak-Tags=proprietary\n");
        put(0, "bytes", b"[Desktop Entry]\n\xff");
        put(0, "huge", &vec![b'\n'; 300_000]);
        std::fs::create_dir(folders[0].join("applications/folder.desktop")).expect("a folder");
        for (app, expected) in [
            ("viewer", Entry::Shows),
            ("both", Entry::Free),
            ("none", Entry::Free),
            ("flatpak", Entry::Sandboxed),
            ("flatpak-viewer", Entry::Shows),
            ("empty", Entry::Free),
            ("bytes", Entry::Unreadable),
            ("huge", Entry::Unreadable),
            ("folder", Entry::Unreadable),
        ] {
            assert_eq!(read(app, &folders), expected, "{app}");
        }
        std::fs::remove_dir_all(&root).expect("taken away");
    }
}
