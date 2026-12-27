//! What a first install of an app puts in the app's settings (D446): lines of
//! the image's list, for this computer's graphics card, in a file that is not
//! there yet. A file that is there is the person's and is never touched.
//!
//! The list has one line each: `<app id> <card> <file> <unless> <line>`. The
//! card is `any` or `nvidia`. The file is named from the app's `config`
//! folder. `unless` is a file beside it that stops the write (an older name
//! the app moves to the new one), or `-`.
//!
//! The app can write its own folder, so no link in it is followed. Nothing
//! here fails an install: what cannot be written is a line in the journal.

use std::collections::BTreeMap;
use std::ffi::CString;
use std::io::{ErrorKind, Write};
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use std::path::Path;

pub const LIST: &str = "/usr/share/rouge/flatpak/settings";
pub const CARDS: &str = "/sys/class/drm";

const NOTE: &str = "# Written when this app was installed. Each line may be removed.\n";
const NVIDIA: &str = "0x10de";

/// Writes what the list has for `id`, in `home`/apps/`id`/config.
pub fn write(list: &Path, cards: &Path, home: &Path, id: &str) {
    let text = match std::fs::read_to_string(list) {
        Ok(text) => text,
        Err(e) if e.kind() == ErrorKind::NotFound => return,
        Err(e) => return rouge_peer::log!("rouge-apps: {}: {e}", list.display()),
    };
    let mut is_nvidia = None;
    let mut files: BTreeMap<(&str, &str), String> = BTreeMap::new();
    for entry in text.lines().filter(|l| !l.is_empty() && !l.starts_with('#')) {
        let mut fields = entry.splitn(5, ' ');
        let [Some(app), Some(card), Some(file), Some(unless), Some(line)] = std::array::from_fn(|_| fields.next()) else {
            rouge_peer::log!("rouge-apps: {}: not a line of it: {entry}", list.display());
            continue;
        };
        let is_for_here = match card {
            "any" => true,
            "nvidia" => *is_nvidia.get_or_insert_with(|| has_nvidia(cards)),
            _ => false,
        };
        if app == id && is_for_here {
            let lines = files.entry((file, unless)).or_insert_with(|| NOTE.into());
            lines.push_str(line);
            lines.push('\n');
        }
    }
    for ((file, unless), lines) in files {
        match make(home, id, file, unless, &lines) {
            Err(e) if e.kind() != ErrorKind::AlreadyExists => rouge_peer::log!("rouge-apps: {file} of {id} is not written: {e}"),
            _ => {}
        }
    }
}

fn has_nvidia(cards: &Path) -> bool {
    let all = std::fs::read_dir(cards).into_iter().flatten().flatten();
    all.into_iter().any(|card| std::fs::read_to_string(card.path().join("device/vendor")).is_ok_and(|v| v.trim() == NVIDIA))
}

fn make(home: &Path, id: &str, file: &str, unless: &str, lines: &str) -> std::io::Result<()> {
    let mut names: Vec<&str> = ["apps", id, "config"].into_iter().chain(file.split('/')).collect();
    if names.iter().chain([&unless]).any(|n| matches!(*n, "" | "." | "..")) || unless.contains('/') {
        return Err(ErrorKind::InvalidInput.into());
    }
    let name = names.pop().unwrap_or_default();
    let mut folder = OwnedFd::from(std::fs::File::open(home)?);
    for part in names {
        let part = CString::new(part)?;
        // SAFETY: an open folder and a name that ends in a zero byte.
        if unsafe { libc::mkdirat(folder.as_raw_fd(), part.as_ptr(), 0o700) } != 0 {
            let e = std::io::Error::last_os_error();
            if e.kind() != ErrorKind::AlreadyExists {
                return Err(e);
            }
        }
        folder = open_at(&folder, &part, libc::O_RDONLY | libc::O_DIRECTORY)?;
    }
    if unless != "-" {
        match open_at(&folder, &CString::new(unless)?, libc::O_PATH) {
            Ok(_) => return Err(ErrorKind::AlreadyExists.into()),
            Err(e) if e.kind() != ErrorKind::NotFound => return Err(e),
            Err(_) => {}
        }
    }
    let new = open_at(&folder, &CString::new(name)?, libc::O_WRONLY | libc::O_CREAT | libc::O_EXCL)?;
    std::fs::File::from(new).write_all(lines.as_bytes())
}

/// Opens a name in a folder. A link is not followed.
fn open_at(folder: &OwnedFd, name: &CString, flags: libc::c_int) -> std::io::Result<OwnedFd> {
    // SAFETY: an open folder and a name that ends in a zero byte; what it gives
    // is a new descriptor, which is ours alone.
    let fd = unsafe { libc::openat(folder.as_raw_fd(), name.as_ptr(), flags | libc::O_NOFOLLOW | libc::O_CLOEXEC, 0o600 as libc::c_uint) };
    if fd < 0 {
        return Err(std::io::Error::last_os_error());
    }
    // SAFETY: as above.
    Ok(unsafe { OwnedFd::from_raw_fd(fd) })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::os::unix::fs::symlink;
    use std::path::PathBuf;

    const LINES: &str = "# a comment\na.b.Player any player/player.conf - hw=auto\na.b.Web nvidia web-flags.conf old-flags.conf one\na.b.Web nvidia web-flags.conf old-flags.conf --two\n";

    /// A list, a card of `vendor` with a connector, and a home.
    fn here(what: &str, vendor: &str) -> (PathBuf, PathBuf, PathBuf) {
        let dir = std::env::temp_dir().join(format!("rouge-apps-settings-{what}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let (list, cards, home) = (dir.join("settings"), dir.join("drm"), dir.join("home"));
        fs::create_dir_all(cards.join("card1/device")).unwrap();
        fs::create_dir_all(cards.join("card1-DP-1")).unwrap();
        fs::create_dir_all(&home).unwrap();
        fs::write(cards.join("card1/device/vendor"), format!("{vendor}\n")).unwrap();
        fs::write(&list, LINES).unwrap();
        (list, cards, home)
    }

    fn config(home: &Path, id: &str) -> PathBuf {
        home.join("apps").join(id).join("config")
    }

    #[test]
    fn an_apps_lines_are_written_for_the_card_that_is_here() {
        let (list, cards, home) = here("written", NVIDIA);
        write(&list, &cards, &home, "a.b.Player");
        write(&list, &cards, &home, "a.b.Web");
        write(&list, &cards, &home, "a.b.Other");
        assert_eq!(fs::read_to_string(config(&home, "a.b.Player").join("player/player.conf")).unwrap(), format!("{NOTE}hw=auto\n"));
        assert_eq!(fs::read_to_string(config(&home, "a.b.Web").join("web-flags.conf")).unwrap(), format!("{NOTE}one\n--two\n"));
        assert!(!home.join("apps/a.b.Other").exists());
    }

    #[test]
    fn a_computer_without_the_card_gets_only_what_is_for_any() {
        let (list, cards, home) = here("no-card", "0x8086");
        write(&list, &cards, &home, "a.b.Player");
        write(&list, &cards, &home, "a.b.Web");
        assert!(config(&home, "a.b.Player").join("player/player.conf").exists());
        assert!(!home.join("apps/a.b.Web").exists());
    }

    #[test]
    fn a_file_that_is_there_stays_as_it_is() {
        let (list, cards, home) = here("theirs", NVIDIA);
        let web = config(&home, "a.b.Web");
        fs::create_dir_all(&web).unwrap();
        fs::write(web.join("web-flags.conf"), "mine").unwrap();
        write(&list, &cards, &home, "a.b.Web");
        assert_eq!(fs::read_to_string(web.join("web-flags.conf")).unwrap(), "mine");
        fs::rename(web.join("web-flags.conf"), web.join("old-flags.conf")).unwrap();
        write(&list, &cards, &home, "a.b.Web");
        assert!(!web.join("web-flags.conf").exists(), "the app moves the old file to this name");
    }

    #[test]
    fn nothing_is_written_through_a_link() {
        let (list, cards, home) = here("link", NVIDIA);
        let elsewhere = home.join("elsewhere");
        fs::create_dir_all(&elsewhere).unwrap();
        // The folder of the settings is one, and so is the file itself.
        fs::create_dir_all(home.join("apps/a.b.Player")).unwrap();
        symlink(&elsewhere, config(&home, "a.b.Player")).unwrap();
        fs::create_dir_all(config(&home, "a.b.Web")).unwrap();
        symlink(elsewhere.join("made"), config(&home, "a.b.Web").join("web-flags.conf")).unwrap();
        write(&list, &cards, &home, "a.b.Player");
        write(&list, &cards, &home, "a.b.Web");
        assert_eq!(fs::read_dir(&elsewhere).unwrap().count(), 0);
    }
}
