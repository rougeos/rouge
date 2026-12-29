//! An app's own kind of link, such as `example://` (D473): which names are
//! one, and which desktop entries of an installed app declare one. The service
//! says who declares; who gets a link, and whether a press was there, is the
//! desktop's to judge (os/docs/apps-service.md, "Links()").

use crate::flatpak::KeyFile;
use std::io::Read;
use std::os::unix::fs::OpenOptionsExt;
use std::path::Path;

/// The kinds that are the system's own: no app is named for one. The portal's
/// front end refuses the same ones (os/patches/xdg-desktop-portal), and
/// os/tests/test_portal_links.py holds the two lists equal. `http` and `https`
/// are the web's, mail, telephone and the other common ones are not decided yet
/// (D473), and the rest name files, pages' own content or parts of a system.
pub const SYSTEM: &[&str] = &[
    "about", "admin", "afc", "afp", "appstream", "apt", "archive", "blob", "burn", "callto", "cdda", "chrome", "chrome-extension",
    "chrome-untrusted", "cid", "computer", "content", "cups", "data", "dav", "davs", "devtools", "dns", "edge", "fax", "feed", "file",
    "filesystem", "flatpak", "ftp", "ftps", "geo", "ghelp", "git", "gopher", "gphoto2", "help", "http", "https", "im", "info", "intent",
    "ipp", "ipps", "irc", "ircs", "jar", "javascript", "ldap", "ldaps", "magnet", "mailto", "man", "mid", "mms", "moz-extension", "mtp",
    "network", "news", "nfs", "nntp", "rdp", "recent", "res", "resource", "rtmp", "rtsp", "sftp", "sip", "sips", "sms", "smb", "smsto",
    "snap", "snews", "spice", "ssh", "svn", "tel", "telnet", "trash", "urn", "vbscript", "view-source", "vnc", "webcal", "webcals",
    "ws", "wss", "xmpp",
];
/// The longest name of a kind.
const SCHEME_MAX: usize = 255;
/// The most an app's desktop entry may be, and the most of an app's entries
/// that are read.
const ENTRY_MAX: u64 = 256 * 1024;
const ENTRIES_MAX: usize = 64;
/// The most apps that one answer names, the first by id: with the bounds of
/// each app's fields this keeps the largest answer under `wire::ANSWER_MAX`.
pub const APPS_MAX: usize = 50;
/// The most of a source's name that is given on, in characters.
pub const SOURCE_MAX: usize = 255;

/// A scheme as we take one: two characters or more, in small letters.
pub fn is_scheme(s: &str) -> bool {
    (2..=SCHEME_MAX).contains(&s.len())
        && s.starts_with(|c: char| c.is_ascii_lowercase())
        && s.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'+' | b'-' | b'.'))
}

/// Whether a kind is the system's own: one of the list, or a name of ours.
pub fn is_system(scheme: &str) -> bool {
    let is_ours = |rest: &str| rest.is_empty() || rest.starts_with(['+', '-', '.']);
    SYSTEM.contains(&scheme) || scheme.strip_prefix("rouge").is_some_and(is_ours) || scheme.starts_with("com.rougeos.")
}

/// The desktop entries of the app `id` that declare this kind of link, by their
/// names without `.desktop`, in order. `folder`: where the installed build has
/// what it exports, as Flatpak rewrote it. Only a plain file that is named for
/// the app counts, its name of letters, digits, `.`, `_` and `-`, and nothing
/// the app says while it runs. At most ENTRIES_MAX of them are read.
pub fn declaring(folder: &Path, id: &str, scheme: &str) -> Vec<String> {
    let kind = format!("x-scheme-handler/{scheme}");
    let is_own = |name: &str| name.strip_prefix(id).is_some_and(|rest| rest.is_empty() || rest.starts_with('.'));
    let mut names: Vec<String> = std::fs::read_dir(folder)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|entry| entry.file_name().to_str()?.strip_suffix(".desktop").map(String::from))
        .filter(|name| is_own(name) && name.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-')))
        .collect();
    names.sort();
    names.truncate(ENTRIES_MAX);
    names.retain(|name| declares(&folder.join(format!("{name}.desktop")), &kind));
    names
}

fn declares(entry: &Path, kind: &str) -> bool {
    const GROUP: &str = "Desktop Entry";
    let read = || {
        let file = std::fs::OpenOptions::new().read(true).custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK).open(entry).ok()?;
        file.metadata().ok().filter(|m| m.is_file())?;
        let mut data = Vec::new();
        file.take(ENTRY_MAX + 1).read_to_end(&mut data).ok()?;
        KeyFile::read(&data).ok().filter(|_| data.len() as u64 <= ENTRY_MAX)
    };
    read().is_some_and(|file| {
        let is_hidden = file.value(GROUP, "Hidden").is_ok_and(|v| v == "true");
        !is_hidden && file.list(GROUP, "MimeType").is_ok_and(|all| all.iter().any(|k| k == kind))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_scheme_is_well_formed() {
        for good in ["example", "org.example.app", "com.googleusercontent.apps.123-abc", "web+tea", "x2"] {
            assert!(is_scheme(good) && !is_system(good), "{good}");
        }
        for bad in ["", "x", "Example", "exAmple", "1password", "-x", ".x", "a_b", "a b", "a/b", "a:b", "é", "a\n", &"a".repeat(256)] {
            assert!(!is_scheme(bad), "{bad:?}");
        }
    }

    #[test]
    fn the_systems_own_kinds_are_no_apps() {
        for kept in ["file", "http", "https", "mailto", "tel", "javascript", "data", "blob", "about", "rouge", "rouge-settings", "rouge.x", "com.rougeos.Files"] {
            assert!(is_system(kept), "{kept}");
        }
        assert!(!is_system("rougeline") && !is_system("com.rougeosx") && !is_system("filex"));
    }

    #[test]
    fn only_an_apps_own_plain_entries_count() {
        let folder = std::env::temp_dir().join(format!("rouge-apps-links-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(folder.join("org.example.A.dir.desktop")).unwrap();
        let entry = |name: &str, more: &str| std::fs::write(folder.join(name), format!("[Desktop Entry]\nType=Application\nName=x\n{more}")).unwrap();
        let takes = "MimeType=text/plain;x-scheme-handler/example;\n";
        entry("org.example.A.desktop", takes);
        entry("org.example.A.links.desktop", takes);
        entry("org.example.A.hidden.desktop", &format!("{takes}Hidden=true\n"));
        entry("org.example.A.other.desktop", "MimeType=x-scheme-handler/examples;\n");
        entry("org.example.A.action.desktop", &format!("[Desktop Action x]\n{takes}"));
        entry("org.example.Ab.desktop", takes);
        // Not a name of a desktop entry: it would grow sixfold in the answer.
        entry("org.example.A.\u{1}.desktop", takes);
        entry("org.example.A.large.desktop", &format!("{takes}#{}\n", "x".repeat(ENTRY_MAX as usize)));
        std::os::unix::fs::symlink("org.example.A.desktop", folder.join("org.example.A.link.desktop")).unwrap();
        assert_eq!(declaring(&folder, "org.example.A", "example"), ["org.example.A", "org.example.A.links"]);
        assert_eq!(declaring(&folder, "org.example.B", "example"), [""; 0]);
        assert_eq!(declaring(&folder.join("none"), "org.example.A", "example"), [""; 0]);
        std::fs::remove_dir_all(&folder).unwrap();
    }

    // One app cannot make the answer unreadable for the others: its entries and
    // its texts are cut, and as many apps as an answer names fit at their worst.
    #[test]
    fn the_largest_answer_fits() {
        use crate::wire::{answer, Claimant, KindOf, LinksAnswer, Place};
        let folder = std::env::temp_dir().join(format!("rouge-apps-links-many-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).unwrap();
        let id = format!("org.example.{}", "a".repeat(255 - 12));
        let short = "org.example.Many";
        for n in 0..=ENTRIES_MAX {
            std::fs::write(folder.join(format!("{short}.{n:03}.desktop")), "[Desktop Entry]\nMimeType=x-scheme-handler/example;\n").unwrap();
        }
        assert_eq!(declaring(&folder, short, "example").len(), ENTRIES_MAX, "of {} that declare it", ENTRIES_MAX + 1);
        let name = crate::names::clean(&"\u{1f600}".repeat(100_000)).unwrap();
        assert_eq!(name.chars().count(), 200);
        let claimant = || Claimant {
            id: id.clone(),
            name: Ok(name.clone()),
            source: "\u{1}".repeat(SOURCE_MAX),
            place: Place::Account,
            installation: Ok("f".repeat(64)),
            // A file's name is at most 255 bytes, `.desktop` with it.
            entries: vec!["a".repeat(255 - ".desktop".len()); ENTRIES_MAX],
        };
        let all = LinksAnswer { scheme: "a".repeat(SCHEME_MAX), kind: KindOf::App, apps: (0..APPS_MAX).map(|_| claimant()).collect() };
        answer(&all, false).unwrap();
        std::fs::remove_dir_all(&folder).unwrap();
    }
}
