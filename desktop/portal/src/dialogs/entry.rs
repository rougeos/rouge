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
/// longer names than its id. It is read from the file that the front end starts. It is believed in the
/// image's folders and the system installation as it stands there; in the person's installation only
/// where it is a link into the installed copy of the app that it names and Flatpak says that this app
/// cannot write there. None for anything else. Flatpak is waited for `until` then.
///
/// A program outside any sandbox is the person (D183, D413): what such a program writes here is not
/// guarded against.
pub fn app_of(name: &str, until: Instant) -> Option<String> {
    app_in(Path::new(IMAGE), |of| std::env::var_os(of), name, |app, entry, path| has_folder(app, entry, path, until))
}

/// `app_of` over an image's folder, variables and Flatpak's answer that are given. The file is looked
/// for as GLib does, which the front end starts an app by: the person's folder of data, then the
/// session's in their order.
fn app_in(image: &Path, variable: impl Fn(&str) -> Option<OsString>, name: &str, can_write: impl Fn(&str, &str, &Path) -> Option<bool>) -> Option<String> {
    // A name is one file's: nothing that leaves the folder. And `--` stands for more than one file.
    if name.is_empty() || name == "." || name == ".." || name.contains(['/', '\0']) || name.contains("--") {
        return None;
    }
    let said = |of: &str| filled(variable(of));
    let own = said("XDG_DATA_HOME").map(PathBuf::from).filter(|path| path.is_absolute()).or_else(|| Some(PathBuf::from(said("HOME")?).join(".local/share")));
    let system = said("XDG_DATA_DIRS").unwrap_or_else(|| "/usr/local/share:/usr/share".into());
    let installed = kit_core::app_folders::app_folders(&variable).flatpaks;
    let systems = said("FLATPAK_SYSTEM_DIR").map(PathBuf::from).filter(|path| path.is_absolute()).unwrap_or_else(|| "/var/lib/flatpak".into());
    let as_they_are = [image.to_path_buf(), IMAGE_APPS.into(), systems.join("exports/share")];
    for folder in own.into_iter().chain(std::env::split_paths(&system).filter(|path| path.is_absolute())) {
        let entries = folder.join("applications");
        let entry = entries.join(format!("{name}.desktop"));
        // GLib takes `a/b.desktop` for `a-b` too: which of the two it takes is its own.
        if is_below(&entries, name) {
            return None;
        }
        match text(&entry) {
            // GLib may pass over it, and start a later one.
            Ok(text) if !is_loaded(&text) => return None,
            Ok(text) if as_they_are.contains(&folder) => return own_value(&text, FLATPAK),
            Ok(_) if installed.contains(&folder) => return installed_app(&folder, &entry, can_write),
            Ok(_) => return None,
            Err(error) if matches!(error.kind(), io::ErrorKind::NotFound | io::ErrorKind::NotADirectory) => {}
            Err(_) => return None,
        }
    }
    None
}

/// The app of an entry that the person's installation exports, in the folder of data `exports`
/// (`<installation>/exports/share`): a link into the installed copy of the app that it names, which
/// that app cannot write. Asked are the folder of the link, the file that it leads to and the objects
/// that the installed files are made of.
fn installed_app(exports: &Path, entry: &Path, can_write: impl Fn(&str, &str, &Path) -> Option<bool>) -> Option<String> {
    let installation = exports.parent()?.parent()?;
    if !std::fs::symlink_metadata(entry).ok()?.file_type().is_symlink() {
        return None;
    }
    let file = std::fs::canonicalize(entry).ok()?;
    let text = text(&file).ok()?;
    let app = own_value(&text, FLATPAK).filter(|app| rouge_portal::app::is_app_id(app))?;
    let copy = std::fs::canonicalize(installation).ok()?.join("app").join(&app);
    let asked = [entry.parent()?, &file, &installation.join("repo")];
    (file.starts_with(copy) && asked.iter().all(|path| can_write(&app, &text, path) == Some(false))).then_some(app)
}

/// Whether GLib surely loads such an entry: a file of lines it can read, an application's, which
/// neither hides itself nor hangs on another program's being there.
fn is_loaded(text: &str) -> bool {
    let is_note = |line: &str| line.trim().is_empty() || line.starts_with('#');
    text.lines().find(|line| !is_note(line)).is_some_and(|line| line.starts_with('['))
        && text.lines().all(|line| is_note(line) || line.starts_with('[') || line.contains('='))
        && has(text, "Type", |value| value == "Application")
        && !has(text, "TryExec", |_| true)
        && !has(text, "Hidden", |value| value == "true")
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
        let [image, own, system, installation, central] = ["image", "own", "system", "own/flatpak", "central"].map(|name| root.join(name));
        let [exports, shared] = [&installation, &central].map(|folder| folder.join("exports/share"));
        let write = |file: PathBuf, more: &str| {
            std::fs::create_dir_all(file.parent().expect("a folder")).expect("a folder");
            std::fs::write(file, format!("[Desktop Entry]\nType=Application\n{more}")).expect("an entry");
        };
        let put = |folder: &Path, name: &str, more: &str| write(folder.join(format!("applications/{name}.desktop")), more);
        let of = |id: &str| format!("X-Flatpak={id}\n");
        // As Flatpak lays one out: the file in the app's installed copy, and a link to it.
        let link = |name: &str, copy: &str, more: &str| {
            let file = format!("app/{copy}/current/active/export/share/applications/{name}.desktop");
            write(installation.join(&file), more);
            std::fs::create_dir_all(exports.join("applications")).expect("a folder");
            std::os::unix::fs::symlink(Path::new("../../..").join(file), exports.join(format!("applications/{name}.desktop"))).expect("a link");
        };
        link("org.example.Suite.Browser", "org.example.Suite", &of("org.example.Suite"));
        link("org.telegram.desktop", "org.telegram.desktop", &of("org.telegram.desktop"));
        link("org.example.Plain", "org.example.Plain", "");
        // Not as Flatpak lays one out: a file, a link to elsewhere, and a link into another app's copy.
        put(&exports, "org.example.File", &of("org.example.File"));
        write(root.join("elsewhere/org.example.Away.desktop"), &of("org.example.Away"));
        std::os::unix::fs::symlink(root.join("elsewhere/org.example.Away.desktop"), exports.join("applications/org.example.Away.desktop")).expect("a link");
        link("org.example.Other", "org.example.Suite", &of("org.example.Other"));
        // What Flatpak says of each folder and file that is asked about.
        for name in ["Folder", "File2", "Objects", "Unsaid"] {
            link(&format!("org.example.{name}"), &format!("org.example.{name}"), &of(&format!("org.example.{name}")));
        }
        put(&image, "org.example.Ours", &of("org.example.Ours"));
        put(&shared, "org.example.Shared", &of("org.example.Shared"));
        // The person's own stands before what Flatpak exports, and nothing written there is believed.
        link("org.example.Over", "org.example.Over", &of("org.example.Over"));
        put(&own, "org.example.Over", "");
        put(&own, "org.example.Own", &of("org.example.Suite"));
        // So does a folder of the session's before them, also with the name in a folder of its own.
        put(&system, "org.example.Both", "");
        link("org.example.Both", "org.example.Both", &of("org.example.Both"));
        put(&system, "org/example.Deep", "");
        link("org-example.Deep", "org.example.Deep", &of("org.example.Deep"));
        // Where it is not sure which file GLib takes, no app: one before that it may pass over, two
        // that the name stands for, and a name that is not one file's.
        for (name, first) in [("Link", "Type=Link"), ("Try", "Type=Application\nTryExec=/nowhere"), ("Hidden", "Type=Application\nHidden=true"), ("Bad", "Type=Application\nno line")] {
            let name = format!("org.example.{name}");
            let file = shared.join(format!("applications/{name}.desktop"));
            std::fs::write(file, format!("[Desktop Entry]\n{first}\n{}", of(&name))).expect("an entry");
            put(&image, &name, &of(&name));
        }
        put(&image, "org.example--Twice", &of("org.example.Ours"));
        put(&image, "org.example-Two", &of("org.example.Ours"));
        put(&image, "org.example/Two", &of("org.example.Ours"));
        put(&image, "", &of("org.example.Ours"));
        let dirs = std::env::join_paths([&system, &exports, &shared, &image]).expect("a list");
        let app = |name: &str| {
            app_in(
                &image,
                |of| match of {
                    "XDG_DATA_HOME" => Some(own.clone().into_os_string()),
                    "XDG_DATA_DIRS" => Some(dirs.clone()),
                    "FLATPAK_SYSTEM_DIR" => Some(central.clone().into_os_string()),
                    "HOME" => Some(root.clone().into_os_string()),
                    _ => None,
                },
                name,
                |app, _, path| match app {
                    "org.example.Folder" => Some(path.ends_with("exports/share/applications")),
                    "org.example.File2" => Some(path.ends_with("org.example.File2.desktop")),
                    "org.example.Objects" => Some(path.ends_with("repo")),
                    "org.example.Unsaid" => None,
                    // Those of the folders that need no question.
                    "org.example.Ours" | "org.example.Shared" => Some(true),
                    _ => Some(false),
                },
            )
        };
        for (name, id) in [
            ("org.example.Suite.Browser", Some("org.example.Suite")),
            ("org.telegram.desktop", Some("org.telegram.desktop")),
            ("org.example.Ours", Some("org.example.Ours")),
            ("org.example.Shared", Some("org.example.Shared")),
            ("org.example.Plain", None),
            ("org.example.File", None),
            ("org.example.Away", None),
            ("org.example.Other", None),
            ("org.example.Folder", None),
            ("org.example.File2", None),
            ("org.example.Objects", None),
            ("org.example.Unsaid", None),
            ("org.example.Over", None),
            ("org.example.Own", None),
            ("org.example.Both", None),
            ("org-example.Deep", None),
            ("org.example.Gone", None),
            ("org.example.Link", None),
            ("org.example.Try", None),
            ("org.example.Hidden", None),
            ("org.example.Bad", None),
            ("org.example--Twice", None),
            ("org.example-Two", None),
            ("../applications/org.example.Ours", None),
            ("org.example.Ours\0", None),
            ("", None),
            (".", None),
            ("..", None),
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
