//! What is known of an app's right to save: by its installed desktop entry, whether it only shows
//! files (D239) and whether Flatpak runs it, and by Flatpak, whether it has the person's folder
//! anyway. It is asked on a thread of its own, since the answers may be on any disk.
use std::ffi::OsString;
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Instant;

use rustix::event::{PollFd, PollFlags, Timespec};
use rustix::fs::OFlags;
use rustix::io::Errno;
use rustix::process::{Pid, PidfdFlags};

const WORD: &str = "X-Rouge-OpensReadOnly";
/// Flatpak writes it, with the app's id, into each entry that it installs.
const FLATPAK: &str = "X-Flatpak";
/// An entry with every language's texts is some 30 KB.
const MAX: u64 = 256 * 1024;
/// Flatpak answers with one word or two.
const MAX_ANSWER: usize = 64;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Entry {
    /// The app only shows files.
    Shows,
    /// It runs in a sandbox, which holds it to the right it is given with a file.
    Sandboxed,
    /// Nothing would hold it to reading only: it runs outside of one, has no entry, or reaches all of
    /// the person's Home by itself.
    Free,
    /// Nobody knows.
    Unreadable,
}

/// The image's folder of data.
const IMAGE: &str = "/usr/share";

/// The folder of data of the installation that the image carries (`IMAGE_APPS` in app_folders.rs).
const IMAGE_APPS: &str = "/usr/share/rouge/flatpak/core/exports/share";

/// The folders that entries are installed in. An id may have an entry in several: the image's counts
/// first, then an installed app's, then one of the person's own folder, as in what lists and starts
/// apps (`kit/crates/core/src/app_folders.rs`, T2164).
pub fn folders() -> Vec<PathBuf> {
    folders_of(Path::new(IMAGE), |name| std::env::var_os(name))
}

fn folders_of(image: &Path, variable: impl Fn(&str) -> Option<OsString>) -> Vec<PathBuf> {
    let said = |name: &str| filled(variable(name));
    let own = said("XDG_DATA_HOME").map_or_else(|| account().join(".local/share"), PathBuf::from);
    let system = said("XDG_DATA_DIRS").unwrap_or_else(|| "/usr/local/share:/usr/share".into());
    let flatpaks = [own.join("flatpak/exports/share"), "/var/lib/flatpak/exports/share".into()];
    let mut folders = vec![image.to_path_buf(), IMAGE_APPS.into()];
    for folder in std::env::split_paths(&system).chain(flatpaks) {
        // The person's own may be in the session's list too, and is the last wherever it stands.
        if folder != own && !folders.contains(&folder) {
            folders.push(folder);
        }
    }
    folders.push(own);
    folders
}

/// The account's folder. With none, one that is not there.
pub fn account() -> PathBuf {
    filled(std::env::var_os("HOME")).map_or_else(|| "/nowhere".into(), PathBuf::from)
}

/// A variable that is empty says nothing.
fn filled(variable: Option<OsString>) -> Option<OsString> {
    variable.filter(|value| !value.is_empty())
}

/// The id of the Flatpak app that the entry named `name` is of, as an app may export entries with
/// longer names than its id. It is read from the file that the front end starts, and believed only
/// where Flatpak or the image wrote it. None for anything else.
pub fn app_of(name: &str) -> Option<String> {
    app_in(Path::new(IMAGE), |of| std::env::var_os(of), name)
}

/// `app_of` over an image's folder and variables that are given. The file is looked for as GLib does,
/// which the front end starts an app by: the person's folder of data, then the session's in their order.
fn app_in(image: &Path, variable: impl Fn(&str) -> Option<OsString>, name: &str) -> Option<String> {
    let said = |of: &str| filled(variable(of));
    let own = said("XDG_DATA_HOME").map(PathBuf::from).filter(|path| path.is_absolute()).or_else(|| Some(PathBuf::from(said("HOME")?).join(".local/share")));
    let system = said("XDG_DATA_DIRS").unwrap_or_else(|| "/usr/local/share:/usr/share".into());
    let written = kit_core::app_folders::app_folders(&variable).flatpaks;
    for folder in own.into_iter().chain(std::env::split_paths(&system).filter(|path| path.is_absolute())) {
        let entries = folder.join("applications");
        match text(&entries.join(format!("{name}.desktop"))) {
            Ok(text) if folder == image || written.contains(&folder) => return own_value(&text, FLATPAK),
            Ok(_) => return None,
            Err(error) if matches!(error.kind(), io::ErrorKind::NotFound | io::ErrorKind::NotADirectory) && !is_below(&entries, name) => {}
            Err(_) => return None,
        }
    }
    None
}

/// Whether the folder has the name in a folder of its own: GLib takes `a/b.desktop` for `a-b` too.
fn is_below(entries: &Path, name: &str) -> bool {
    name.match_indices('-').any(|(at, _)| {
        let (folder, rest) = name.split_at(at);
        let (below, rest) = (entries.join(folder), rest.trim_start_matches('-'));
        !folder.is_empty() && below.is_dir() && (below.join(format!("{rest}.desktop")).exists() || is_below(&below, rest))
    })
}

fn own_value(text: &str, key: &str) -> Option<String> {
    own(text).find(|(found, value)| *found == key && !value.is_empty()).map(|(_, value)| value.to_owned())
}

/// The first entry found is the app's. `home` is the folder that the person sees as Home. Flatpak is
/// waited for `until` then.
pub fn read(app: &str, folders: &[PathBuf], home: &Path, until: Instant) -> Entry {
    for folder in folders {
        match text(&folder.join("applications").join(format!("{app}.desktop"))) {
            Ok(text) if has(&text, WORD, |value| value == "true") => return Entry::Shows,
            Ok(text) if has(&text, FLATPAK, |value| !value.is_empty()) => {
                return match has_folder(app, &text, home, until) {
                    Some(true) => Entry::Free,
                    Some(false) => Entry::Sandboxed,
                    None => Entry::Unreadable,
                };
            }
            Ok(_) => return Entry::Free,
            Err(error) if matches!(error.kind(), io::ErrorKind::NotFound | io::ErrorKind::NotADirectory) => {}
            Err(_) => return Entry::Unreadable,
        }
    }
    Entry::Free
}

/// Whether an app of Flatpak's can write in the folder without being given it. The front end asks the
/// same of what is chosen, and gives such an app the plain path. None: Flatpak does not say.
fn has_folder(app: &str, entry: &str, folder: &Path, until: Instant) -> Option<bool> {
    let mut access = OsString::from("--file-access=");
    access.push(folder);
    let mut question = Command::new("flatpak");
    question.arg("info").arg(access);
    // The app that this entry starts, where Flatpak has more than one of its id.
    question.args(started_with(entry, "--arch=").map(|arch| format!("--arch={arch}")));
    question.arg("--").arg(app).args(started_with(entry, "--branch="));
    match answer(question, until)?.trim_ascii() {
        b"read-write" => Some(true),
        b"read-only" | b"hidden" => Some(false),
        _ => None,
    }
}

/// What a program says in a few words, if it ends well and in time. One that does not end is ended.
/// Where the kernel does not let go of it, this waits on.
fn answer(mut question: Command, until: Instant) -> Option<Vec<u8>> {
    let mut asked = question.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().ok()?;
    let has_ended = rustix::process::pidfd_open(Pid::from_child(&asked), PidfdFlags::empty()).and_then(|process| {
        rustix::io::retry_on_intr(|| {
            let left = Timespec::try_from(until.saturating_duration_since(Instant::now())).map_err(|_| Errno::INVAL)?;
            rustix::event::poll(&mut [PollFd::new(&process, PollFlags::IN)], Some(&left))
        })
    });
    if has_ended.unwrap_or(0) == 0 {
        let _ = asked.kill();
    }
    let is_well = asked.wait().ok()?.success();
    let mut said = asked.stdout.take()?;
    // It is all there by now. One that it started may hold the pipe, and is not waited for.
    rustix::fs::fcntl_setfl(&said, OFlags::NONBLOCK).ok()?;
    let mut words = vec![0; MAX_ANSWER];
    let count = said.read(&mut words).ok()?;
    words.truncate(count);
    is_well.then_some(words)
}

fn text(path: &Path) -> io::Result<String> {
    rouge_portal::files::text(path, MAX)
}

/// Whether the entry has the key with such a value.
fn has(text: &str, key: &str, is_meant: impl Fn(&str) -> bool) -> bool {
    own(text).any(|(found, value)| found == key && is_meant(value))
}

/// The word behind an option in the line that starts the app, as Flatpak writes that line.
fn started_with<'a>(text: &'a str, option: &str) -> Option<&'a str> {
    let (_, line) = own(text).find(|(key, _)| *key == "Exec")?;
    line.split_whitespace().find_map(|word| word.strip_prefix(option)).filter(|word| !word.is_empty())
}

/// The keys and values of the entry's own part, without those of its actions.
fn own(text: &str) -> impl Iterator<Item = (&str, &str)> {
    let own = text.lines().skip_while(|line| line.trim_end() != "[Desktop Entry]").skip(1).take_while(|line| !line.starts_with('['));
    own.filter_map(|line| line.split_once('=')).map(|(key, value)| (key.trim_end(), value.trim()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    fn soon() -> Instant {
        Instant::now().checked_add(Duration::from_secs(5)).expect("a time")
    }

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
    fn an_entry_is_of_the_app_that_flatpak_says_in_the_file_that_is_started() {
        let root = std::env::temp_dir().join(format!("rouge-portal-{}-entry-apps", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let [image, own, system, exports] = ["image", "own", "system", "own/flatpak/exports/share"].map(|name| root.join(name));
        let put = |folder: &Path, name: &str, more: &str| {
            let file = folder.join(format!("applications/{name}.desktop"));
            std::fs::create_dir_all(file.parent().expect("a folder")).expect("a folder");
            std::fs::write(file, format!("[Desktop Entry]\n{more}")).expect("an entry");
        };
        let of = |id: &str| format!("X-Flatpak={id}\n");
        put(&exports, "org.example.Suite.Browser", &of("org.example.Suite"));
        put(&exports, "org.telegram.desktop", &of("org.telegram.desktop"));
        put(&exports, "org.example.Plain", "");
        put(&image, "org.example.Ours", &of("org.example.Ours"));
        // The person's own stands before what Flatpak exports, and nothing written there is believed.
        put(&exports, "org.example.Over", &of("org.example.Over"));
        put(&own, "org.example.Over", "");
        put(&own, "org.example.Own", &of("org.example.Suite"));
        // So does a folder of the session's before them, also with the name in a folder of its own.
        put(&system, "org.example.Both", "");
        put(&exports, "org.example.Both", &of("org.example.Both"));
        put(&system, "org/example.Deep", "");
        put(&exports, "org-example.Deep", &of("org.example.Deep"));
        let dirs = std::env::join_paths([&system, &exports, &image]).expect("a list");
        let app = |name: &str| {
            app_in(&image, |of| match of {
                "XDG_DATA_HOME" => Some(own.clone().into_os_string()),
                "XDG_DATA_DIRS" => Some(dirs.clone()),
                "HOME" => Some(root.clone().into_os_string()),
                _ => None,
            }, name)
        };
        for (name, id) in [
            ("org.example.Suite.Browser", Some("org.example.Suite")),
            ("org.telegram.desktop", Some("org.telegram.desktop")),
            ("org.example.Ours", Some("org.example.Ours")),
            ("org.example.Plain", None),
            ("org.example.Over", None),
            ("org.example.Own", None),
            ("org.example.Both", None),
            ("org-example.Deep", None),
            ("org.example.Gone", None),
        ] {
            assert_eq!(app(name).as_deref(), id, "{name}");
        }
        let _ = std::fs::remove_dir_all(root);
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
            // A program of that name does not know this app, or is not there at all.
            ("flatpak", Entry::Unreadable),
            ("flatpak-viewer", Entry::Shows),
            ("empty", Entry::Free),
            ("bytes", Entry::Unreadable),
            ("huge", Entry::Unreadable),
            ("folder", Entry::Unreadable),
        ] {
            assert_eq!(read(app, &folders, &root, soon()), expected, "{app}");
        }
        std::fs::remove_dir_all(&root).expect("taken away");
    }

    /// The answer for `viewer`, which has an entry that only shows files in the first folder named and
    /// a plain one in the second, with the folders that a session with these variables has.
    fn which_counts(name: &str, shows: &str, plain: &str) -> Entry {
        let root = std::env::temp_dir().join(format!("rouge-portal-{}-{name}", std::process::id()));
        let put = |folder: &str, text: &str| {
            let at = root.join(folder).join("applications");
            std::fs::create_dir_all(&at).expect("a folder");
            std::fs::write(at.join("viewer.desktop"), text).expect("an entry");
        };
        put(shows, "[Desktop Entry]\nX-Rouge-OpensReadOnly=true\n");
        put(plain, "[Desktop Entry]\n");
        let variables = |name: &str| match name {
            "XDG_DATA_HOME" => Some(root.join("own").into_os_string()),
            // The image's folder is named after the installed apps', and the person's own is in the list too.
            "XDG_DATA_DIRS" => std::env::join_paths(["own", "installed", "image"].map(|folder| root.join(folder))).ok(),
            _ => None,
        };
        let answer = read("viewer", &folders_of(&root.join("image"), variables), &root, soon());
        std::fs::remove_dir_all(&root).expect("taken away");
        answer
    }

    #[test]
    fn an_installed_apps_entry_counts_over_the_persons_own() {
        assert_eq!(which_counts("installed-over-own", "installed", "own"), Entry::Shows);
    }

    #[test]
    fn the_images_entry_counts_over_an_installed_one_wherever_the_list_names_it() {
        assert_eq!(which_counts("image-over-installed", "image", "installed"), Entry::Shows);
    }

    #[test]
    fn the_images_installation_counts_after_its_folder_of_data_and_before_any_other() {
        let folders = folders_of(Path::new("/image"), |name| (name == "XDG_DATA_HOME").then(|| "/own".into()));
        assert_eq!(folders[..2], [PathBuf::from("/image"), PathBuf::from(IMAGE_APPS)]);
        assert_eq!(folders.last(), Some(&PathBuf::from("/own")));
    }

    #[test]
    fn what_starts_the_app_names_which_one_it_is() {
        let entry = "[Desktop Entry]\nName=a\nExec=/usr/bin/flatpak run --branch=beta --arch=x86_64 --command=a --file-forwarding org.example.App @@u %U @@\n[Desktop Action b]\nExec=/usr/bin/flatpak run --branch=stable org.example.App\n";
        assert_eq!((started_with(entry, "--branch="), started_with(entry, "--arch=")), (Some("beta"), Some("x86_64")));
        for none in ["", "[Desktop Entry]\nExec=/usr/bin/a", "[Desktop Entry]\nExec=/usr/bin/flatpak run --branch= a", "[Desktop Entry]\nName=--branch=beta", "[Desktop Action b]\nExec=a --branch=beta"] {
            assert_eq!(started_with(none, "--branch="), None, "{none}");
        }
    }

    #[test]
    fn a_program_has_so_long_for_a_few_words() {
        let ask = |line: &str, until| {
            let mut shell = Command::new("/bin/sh");
            shell.args(["-c", line]);
            answer(shell, until)
        };
        assert_eq!(ask("echo read-write", soon()).as_deref(), Some(b"read-write\n".as_slice()));
        assert_eq!(ask("echo read-write; exit 1", soon()), None, "it did not end well");
        assert_eq!(ask("yes read-write | head -n 100", soon()).map(|said| said.len()), Some(MAX_ANSWER));
        let begun = Instant::now();
        assert_eq!(ask("echo read-write; sleep 60 & exit 0", soon()).as_deref(), Some(b"read-write\n".as_slice()), "what it leaves behind is not waited for");
        assert_eq!(ask("sleep 60 & exit 0", soon()), None, "nor when it has said nothing");
        for endless in ["echo read-write; exec sleep 60", "exec yes read-write"] {
            let until = Instant::now().checked_add(Duration::from_millis(200)).expect("a time");
            assert_eq!(ask(endless, until), None, "{endless}");
        }
        assert!(begun.elapsed() < Duration::from_secs(5), "{:?}", begun.elapsed());
    }

    #[test]
    fn a_variable_that_is_empty_says_nothing() {
        assert_eq!([None, Some(""), Some("/home/anna")].map(|value| filled(value.map(OsString::from))), [None, None, Some("/home/anna".into())]);
    }
}
