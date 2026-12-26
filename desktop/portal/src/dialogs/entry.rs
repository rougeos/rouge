//! Whether an app only shows files, by the word in its installed desktop entry (D239). It is read
//! on a thread of its own, since the folders it is in may be on any disk.
use std::fs::File;
use std::io::{self, Read};
use std::path::{Path, PathBuf};

use rustix::fs::{Mode, OFlags};

const WORD: &str = "X-Rouge-OpensReadOnly";
/// An entry with every language's texts is some 30 KB.
const MAX: u64 = 256 * 1024;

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

/// The first entry found is the app's. One that cannot be read is taken as if it had the word: the
/// app then gets less. With no entry, nobody has said it.
pub fn only_shows(app: &str, folders: &[PathBuf]) -> bool {
    for folder in folders {
        match read(&folder.join("applications").join(format!("{app}.desktop"))) {
            Ok(text) => return has_word(&text),
            Err(error) if matches!(error.kind(), io::ErrorKind::NotFound | io::ErrorKind::NotADirectory) => {}
            Err(_) => return true,
        }
    }
    false
}

fn read(path: &Path) -> io::Result<String> {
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

/// The word counts in the entry's own part alone, not under one of its actions.
fn has_word(text: &str) -> bool {
    let own = text.lines().skip_while(|line| line.trim_end() != "[Desktop Entry]").skip(1).take_while(|line| !line.starts_with('['));
    own.filter_map(|line| line.split_once('=')).any(|(key, value)| key.trim_end() == WORD && value.trim() == "true")
}

#[cfg(test)]
mod tests {
    use super::*;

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
    fn the_first_entry_counts_and_a_damaged_one_gives_less() {
        let root = std::env::temp_dir().join(format!("rouge-portal-{}-entries", std::process::id()));
        let folders = ["own", "system"].map(|name| root.join(name));
        for folder in &folders {
            std::fs::create_dir_all(folder.join("applications")).expect("a folder");
        }
        let put = |folder: usize, app: &str, text: &[u8]| std::fs::write(folders[folder].join(format!("applications/{app}.desktop")), text).expect("an entry");
        put(1, "viewer", b"[Desktop Entry]\nX-Rouge-OpensReadOnly=true\n");
        put(1, "both", b"[Desktop Entry]\nX-Rouge-OpensReadOnly=true\n");
        put(0, "both", b"[Desktop Entry]\n");
        put(0, "bytes", b"[Desktop Entry]\n\xff");
        put(0, "huge", &vec![b'\n'; 300_000]);
        std::fs::create_dir(folders[0].join("applications/folder.desktop")).expect("a folder");
        for (app, expected) in [("viewer", true), ("both", false), ("none", false), ("bytes", true), ("huge", true), ("folder", true)] {
            assert_eq!(only_shows(app, &folders), expected, "{app}");
        }
        std::fs::remove_dir_all(&root).expect("taken away");
    }
}
