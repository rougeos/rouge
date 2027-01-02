//! An app's own kind of link, such as `example://` (D473): which names are
//! one, and which desktop entries of an installed app declare one. The service
//! says who declares; who gets a link, and whether a press was there, is the
//! desktop's to judge (os/docs/apps-service.md, "Links()").

use crate::flatpak::KeyFile;
use crate::wire::{Claimant, Or, Place, Reason};
use std::collections::HashSet;
use std::io::{ErrorKind, Read};
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};

/// The kinds that are the system's own: no app is named for one. The portal's
/// front end refuses the same ones (os/patches/xdg-desktop-portal), and
/// os/tests/test_portal_links.py holds the two lists equal. `http` and `https`
/// are the web's, mail, telephone and the other common ones are not decided yet
/// (D473), and the rest name files, pages' own content or parts of a system.
pub const SYSTEM: &[&str] = &[
    "about", "admin", "afc", "afp", "appstream", "apt", "archive", "blob", "burn", "calendar", "callto", "cdda", "chrome", "chrome-devtools",
    "chrome-extension", "chrome-search", "chrome-untrusted", "cid", "computer", "content", "cups", "data", "dav", "dav+sd", "davs", "davs+sd",
    "devtools", "dns", "dns-sd", "edge", "fax", "feed", "file", "filesystem", "flatpak", "flatpak+http", "flatpak+https", "ftp", "ftpes",
    "ftpis", "ftps", "geo", "ghelp", "git", "google-drive", "gopher", "gphoto2", "help", "http", "https", "im", "info", "intent", "ipp",
    "ipps", "irc", "ircs", "jar", "javascript", "ldap", "ldaps", "magnet", "mailto", "man", "mid", "mms", "moz-extension", "moz-icon",
    "mtp", "network", "news", "nfs", "nntp", "onedrive", "rdp", "recent", "res", "resource", "rtmp", "rtsp", "sftp", "sip", "sips", "sms",
    "smb", "smsto", "snap", "snews", "spice", "ssh", "svn", "tel", "telnet", "trash", "urn", "vbscript", "view-source", "vnc", "webcal",
    "webcals", "ws", "wss", "xmpp",
];
/// The longest name of a kind.
const SCHEME_MAX: usize = 255;
/// The most an app's desktop entry may be, and the most of an app's entries
/// that are read.
const ENTRY_MAX: u64 = 256 * 1024;
const ENTRIES_MAX: usize = 64;
/// The most names of an app's folder that are looked at: what an app has
/// beyond that is its own loss, and no other's.
const NAMES_MAX: usize = 1024;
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

/// The folders whose `applications` the portal's front end searches for an
/// entry, in its order: the session's `XDG_DATA_DIRS`, GLib's own where it is
/// not set. The person's own folder, which GLib searches first, is not among
/// them: no sandboxed app can write there (integrity F16), and the service
/// does not see it.
pub fn data_folders(set: Option<std::ffi::OsString>) -> Vec<PathBuf> {
    let set = set.filter(|v| !v.is_empty()).unwrap_or_else(|| "/usr/local/share:/usr/share".into());
    std::env::split_paths(&set).filter(|p| p.is_absolute()).collect()
}

/// An app of the answer, its texts cut to what one answer can carry.
pub fn claimant(id: &str, name: Option<&str>, source: &str, place: Place, installation: Or<String>, entries: Vec<String>) -> Claimant {
    let name = name.and_then(crate::names::clean).ok_or("not-given");
    Claimant { id: id.into(), name, source: source.chars().take(SOURCE_MAX).collect(), place, installation, entries }
}

/// The apps of the answer, of these ids in their order: those that `of` names,
/// at most APPS_MAX of them.
pub fn gather<'a>(ids: impl IntoIterator<Item = &'a str>, of: impl Fn(&str) -> Result<Option<Claimant>, Reason>) -> Result<Vec<Claimant>, Reason> {
    let mut apps = Vec::new();
    for id in ids {
        if apps.len() == APPS_MAX {
            break;
        }
        apps.extend(of(id)?);
    }
    Ok(apps)
}

/// The desktop entries of the app `id` that declare this kind of link, by their
/// names without `.desktop`: the one named as the app first, then the others
/// in order. `build`: the folder of the installed build, whose exports Flatpak
/// rewrote; `data`: `data_folders`. Only a plain file that is named for the app
/// counts, reached with no link, its name of letters, digits, `.`, `_` and `-`,
/// and only when a search by that name ends at this very file. At most
/// ENTRIES_MAX of them are read. Anything that cannot be read, but for what is
/// not there, fails: an app that declares the kind is never left out silently.
pub fn declaring(build: &Path, id: &str, scheme: &str, data: &[PathBuf]) -> Result<Vec<String>, Reason> {
    let (folder, names) = entries(build, id).map_err(|e| unread(&e))?;
    let kind = format!("x-scheme-handler/{scheme}");
    let mut declaring = Vec::new();
    for name in names {
        let file = format!("{name}.desktop");
        let own = folder.join(&file);
        if declares(&own, &kind)? && is_started(data, &file, &own)? {
            declaring.push(name);
        }
    }
    Ok(declaring)
}

/// The kinds that the app's own entries name in `MimeType=`, in lower case,
/// and whether that is all there is to know. An entry that cannot be read
/// names none, which the log says: the others count. False: a reading failed
/// in a way that can pass.
pub fn opened(build: &Path, id: &str) -> (HashSet<String>, bool) {
    let mut is_whole = true;
    let mut failed = |e: std::io::Error| {
        unread(&e);
        is_whole &= !can_pass(&e);
    };
    let mut opened = HashSet::new();
    match entries(build, id) {
        Ok((folder, names)) => {
            for name in names {
                match kinds_of(&folder.join(format!("{name}.desktop"))) {
                    Ok(kinds) => opened.extend(kinds.iter().filter(|k| !k.is_empty()).map(|k| k.to_ascii_lowercase())),
                    Err(e) => failed(e),
                }
            }
        }
        Err(e) => failed(e),
    }
    (opened, is_whole)
}

/// The folder of the build's exported entries and the names of the app's own
/// ones in it, without `.desktop`, in order and at most ENTRIES_MAX.
fn entries(build: &Path, id: &str) -> std::io::Result<(PathBuf, Vec<String>)> {
    let mut folder = build.to_path_buf();
    for part in ["export", "share", "applications"] {
        folder.push(part);
        match std::fs::symlink_metadata(&folder) {
            Ok(m) if m.is_dir() => {}
            Err(e) if !is_absent(&e) => return Err(e),
            _ => return Ok((folder, Vec::new())),
        }
    }
    let is_own = |name: &str| name.strip_prefix(id).is_some_and(|rest| rest.is_empty() || rest.starts_with('.'));
    let mut names = Vec::new();
    for entry in std::fs::read_dir(&folder)?.take(NAMES_MAX) {
        let file = entry?.file_name();
        let name = file.to_str().and_then(|f| f.strip_suffix(".desktop"));
        let is_plain = |n: &&str| n.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'));
        names.extend(name.filter(|n| is_own(n) && is_plain(n)).map(String::from));
    }
    // In this order the one named as the app is first, where there is one.
    names.sort();
    names.truncate(ENTRIES_MAX);
    Ok((folder, names))
}

fn unread(e: &std::io::Error) -> Reason {
    rouge_peer::log!("rouge-apps: an app's entry cannot be read: {e}");
    Reason::Failed
}

/// Not there, as a link that leads nowhere is not.
fn is_absent(e: &std::io::Error) -> bool {
    matches!(e.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory) || e.raw_os_error() == Some(libc::ELOOP)
}

/// Whether a reading that failed so may work another time: not where nothing
/// is there, where it is a link or no file to be opened, or where the file may
/// not be read.
pub fn can_pass(e: &std::io::Error) -> bool {
    !is_absent(e) && e.kind() != ErrorKind::PermissionDenied && !matches!(e.raw_os_error(), Some(libc::ENXIO | libc::ENAMETOOLONG))
}

/// None: it is not there (nor is a link that leads nowhere).
fn there<T>(read: std::io::Result<T>) -> Result<Option<T>, Reason> {
    match read {
        Ok(value) => Ok(Some(value)),
        Err(e) if is_absent(&e) => Ok(None),
        Err(e) => Err(unread(&e)),
    }
}

/// Whether the search that starts an entry by its name, as GLib makes it, ends
/// at `own`: the first of the `data` folders that has the name has this file,
/// under it and under no other. Flatpak exports the entries of all apps into
/// one folder, where the last app that was installed or updated has a name that
/// two of them export.
fn is_started(data: &[PathBuf], file: &str, own: &Path) -> Result<bool, Reason> {
    let Some(own) = there(std::fs::canonicalize(own))? else { return Ok(false) };
    for folder in data {
        let mut found = Vec::new();
        named(&folder.join("applications"), file, &mut found)?;
        if found.is_empty() {
            continue;
        }
        for path in found {
            if there(std::fs::canonicalize(path))?.as_ref() != Some(&own) {
                return Ok(false);
            }
        }
        return Ok(true);
    }
    Ok(false)
}

/// What a folder of entries has under this name: GLib takes `a/b.desktop` for
/// `a-b.desktop` too.
fn named(folder: &Path, file: &str, found: &mut Vec<PathBuf>) -> Result<(), Reason> {
    let direct = folder.join(file);
    if there(std::fs::symlink_metadata(&direct))?.is_some() {
        found.push(direct);
    }
    for (at, _) in file.strip_suffix(".desktop").unwrap_or(file).match_indices('-') {
        let below = folder.join(&file[..at]);
        if at > 0 && there(std::fs::metadata(&below))?.is_some_and(|m| m.is_dir()) {
            named(&below, &file[at + 1..], found)?;
        }
    }
    Ok(())
}

/// Whether this file is an entry that GLib loads and shows as there, and that
/// names the kind.
fn declares(entry: &Path, kind: &str) -> Result<bool, Reason> {
    Ok(kinds_of(entry).map_err(|e| unread(&e))?.iter().any(|k| k == kind))
}

/// The kinds that this file names, if it is such an entry; else none.
fn kinds_of(entry: &Path) -> std::io::Result<Vec<String>> {
    const GROUP: &str = "Desktop Entry";
    let open = std::fs::OpenOptions::new().read(true).custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK).open(entry);
    let file = match open {
        Ok(file) => file,
        Err(e) if is_absent(&e) => return Ok(Vec::new()),
        Err(e) => return Err(e),
    };
    if !file.metadata()?.is_file() {
        return Ok(Vec::new());
    }
    let mut data = Vec::new();
    file.take(ENTRY_MAX + 1).read_to_end(&mut data)?;
    if data.len() as u64 > ENTRY_MAX {
        return Ok(Vec::new());
    }
    // GLib loads no entry whose first group is another.
    let first = data.split(|b| *b == b'\n').map(<[u8]>::trim_ascii).find(|l| !l.is_empty() && !l.starts_with(b"#"));
    let Some(file) = KeyFile::read(&data).ok().filter(|_| first == Some(b"[Desktop Entry]")) else { return Ok(Vec::new()) };
    let is_application = file.value(GROUP, "Type").is_ok_and(|v| v == "Application");
    let is_hidden = file.value(GROUP, "Hidden").is_ok_and(|v| matches!(v.trim_end(), "true" | "1"));
    let kinds = (is_application && !is_hidden).then(|| file.list(GROUP, "MimeType").ok()).flatten();
    Ok(kinds.unwrap_or_default())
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
        for kept in ["file", "http", "https", "mailto", "tel", "javascript", "data", "blob", "about", "rouge", "rouge-settings", "rouge.x", "rouge+tea", "com.rougeos.files", "com.rougeos.", "calendar", "flatpak+https"] {
            assert!(is_system(kept), "{kept}");
        }
        assert!(!is_system("rougeline") && !is_system("com.rougeosx") && !is_system("filex"));
    }

    const TAKES: &str = "MimeType=text/plain;x-scheme-handler/example;\n";

    /// A folder of a test's own, empty.
    fn scratch(what: &str) -> PathBuf {
        let folder = std::env::temp_dir().join(format!("rouge-apps-links-{what}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).unwrap();
        folder
    }

    /// Puts an entry into a build, and into the folder of exports as Flatpak
    /// does: a link to it, over whatever had the name.
    fn entry(build: &Path, data: &Path, name: &str, text: &str) {
        let (folder, exports) = (build.join("export/share/applications"), data.join("applications"));
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::create_dir_all(&exports).unwrap();
        std::fs::write(folder.join(name), text).unwrap();
        let _ = std::fs::remove_file(exports.join(name));
        std::os::unix::fs::symlink(folder.join(name), exports.join(name)).unwrap();
    }

    fn plain(more: &str) -> String {
        format!("[Desktop Entry]\nType=Application\nName=x\n{more}")
    }

    #[test]
    fn only_an_apps_own_plain_entries_count() {
        let root = scratch("plain");
        let (build, data) = (root.join("build"), root.join("data"));
        let folder = build.join("export/share/applications");
        std::fs::create_dir_all(folder.join("org.example.A.dir.desktop")).unwrap();
        let put = |name: &str, text: &str| entry(&build, &data, name, text);
        put("org.example.A.about.desktop", &plain(TAKES));
        put("org.example.A.desktop", &format!("# first\n\n{}", plain(TAKES)));
        for (name, more) in [("hidden", "Hidden=true\n"), ("one", "Hidden=1\n"), ("spaced", "Hidden=true \n")] {
            put(&format!("org.example.A.{name}.desktop"), &plain(&format!("{TAKES}{more}")));
        }
        put("org.example.A.service.desktop", &format!("[Desktop Entry]\nType=Service\n{TAKES}"));
        put("org.example.A.second.desktop", &format!("[X]\na=1\n{}", plain(TAKES)));
        put("org.example.A.other.desktop", &plain("MimeType=x-scheme-handler/examples;\n"));
        put("org.example.A.action.desktop", &plain(&format!("[Desktop Action x]\n{TAKES}")));
        put("org.example.Ab.desktop", &plain(TAKES));
        // Not a name of a desktop entry: it would grow sixfold in the answer.
        put("org.example.A.\u{1}.desktop", &plain(TAKES));
        put("org.example.A.large.desktop", &plain(&format!("{TAKES}#{}\n", "x".repeat(ENTRY_MAX as usize))));
        std::os::unix::fs::symlink("org.example.A.desktop", folder.join("org.example.A.link.desktop")).unwrap();
        std::os::unix::fs::symlink(folder.join("org.example.A.link.desktop"), data.join("applications/org.example.A.link.desktop")).unwrap();
        let data = [data];
        let of = |build: &Path, id: &str| declaring(build, id, "example", &data).unwrap();
        assert_eq!(of(&build, "org.example.A"), ["org.example.A", "org.example.A.about"], "the one named as the app first");
        assert_eq!(of(&build, "org.example.B"), [""; 0]);
        assert_eq!(of(&root.join("none"), "org.example.A"), [""; 0]);
        // No link is followed on the way to the entries.
        for (linked, to) in [("export", "export"), ("export/share", "export/share"), ("export/share/applications", "export/share/applications")] {
            let other = root.join(format!("linked-{}", linked.len()));
            std::fs::create_dir_all(other.join(linked).parent().unwrap()).unwrap();
            std::os::unix::fs::symlink(build.join(to), other.join(linked)).unwrap();
            assert_eq!(of(&other, "org.example.A"), [""; 0], "{linked}");
        }
        // What is there and cannot be read fails the whole answer.
        let _socket = std::os::unix::net::UnixListener::bind(folder.join("org.example.A.s.desktop")).unwrap();
        assert_eq!(declaring(&build, "org.example.A", "example", &data), Err(Reason::Failed));
        std::fs::remove_dir_all(&root).unwrap();
    }

    // An entry counts only when a search by its name ends at this very file.
    #[test]
    fn an_entry_that_another_would_be_started_for_does_not_count() {
        let root = scratch("search");
        let (ours, theirs, first, last) = (root.join("ours"), root.join("theirs"), root.join("first"), root.join("last"));
        let data = [first.clone(), last.clone()];
        let name = "org.example-x.A.desktop";
        let of = |build: &Path| declaring(build, "org.example-x.A", "example", &data).unwrap().len();
        entry(&ours, &last, name, &plain(TAKES));
        assert_eq!(of(&ours), 1);
        // The same name in an earlier folder comes first, whatever it is.
        entry(&theirs, &first, name, &plain(""));
        assert_eq!((of(&ours), of(&theirs)), (0, 0));
        std::fs::remove_file(first.join("applications").join(name)).unwrap();
        std::fs::write(first.join("applications").join(name), "not an entry").unwrap();
        assert_eq!(of(&ours), 0);
        std::fs::remove_file(first.join("applications").join(name)).unwrap();
        assert_eq!(of(&ours), 1);
        // GLib takes org.example/x.A.desktop for the same name.
        std::fs::create_dir_all(first.join("applications/org.example")).unwrap();
        std::fs::write(first.join("applications/org.example/x.A.desktop"), plain("")).unwrap();
        assert_eq!(of(&ours), 0);
        std::fs::remove_dir_all(first.join("applications/org.example")).unwrap();
        // Another app's export over the name, in the same folder.
        entry(&theirs, &last, name, &plain(""));
        assert_eq!(of(&ours), 0);
        // With no export at all nothing would be started.
        std::fs::remove_file(last.join("applications").join(name)).unwrap();
        assert_eq!(of(&ours), 0);
        std::fs::remove_dir_all(&root).unwrap();
    }

    // One app cannot make the answer unreadable for the others: its entries and
    // its texts are cut, and as many apps as an answer names fit at their worst.
    #[test]
    fn the_largest_answer_fits() {
        use crate::wire::{answer, KindOf, LinksAnswer};
        let root = scratch("many");
        let (build, data) = (root.join("build"), root.join("data"));
        // A file's name is at most 255 bytes, `.desktop` with it.
        let short = "org.example.Many";
        let longest = "a".repeat(255 - ".desktop".len() - short.len() - ".000.".len());
        for n in 0..=ENTRIES_MAX {
            entry(&build, &data, &format!("{short}.{n:03}.{longest}.desktop"), &plain(TAKES));
        }
        let entries = declaring(&build, short, "example", &[data]).unwrap();
        assert_eq!((entries.len(), entries[0].len()), (ENTRIES_MAX, 255 - ".desktop".len()), "of {} that declare it", ENTRIES_MAX + 1);
        let ids: Vec<String> = (0..=APPS_MAX).map(|n| format!("org.example.{n:03}{}", "a".repeat(255 - 15))).collect();
        let (name, source) = ("\u{1f600}".repeat(100_000), "\u{1}".repeat(100_000));
        let apps = gather(ids.iter().map(String::as_str), |id| Ok(Some(claimant(id, Some(&name), &source, Place::Account, Ok("f".repeat(64)), entries.clone())))).unwrap();
        assert_eq!(apps.len(), APPS_MAX);
        assert_eq!((apps[0].name.as_ref().unwrap().chars().count(), apps[0].source.chars().count()), (200, SOURCE_MAX));
        answer(&LinksAnswer { scheme: "a".repeat(SCHEME_MAX), kind: KindOf::App, apps }, false).unwrap();
        std::fs::remove_dir_all(&root).unwrap();
    }
}
