//! Saving the app that opens a kind of file from now on: the person's choice, for Settings and a chooser's
//! "always" (docs/proposals/default-apps.md, "How the person's choice is written"). What it changes is read by
//! [`super::kinds`] and by opening a file.
//!
//! - **The platform's own tool writes the list** (`gio mime`, started by its path with arguments, no shell). Its
//!   library is not linked here, and there is no second writer of ours beside it.
//! - **Nothing is written over a list that the tool would not read whole.** It starts from an empty list then, and
//!   every other choice would be lost: one line of no known form is enough. So the list is looked at first, by the
//!   tool's rules ([`is_whole`]) and not by our reader's, which passes over such a line.
//! - **Saved means read back.** The tool's word is not taken for it.
//! - **One save at a time for the person, over all processes** (T1051): the tool reads the whole list and writes it
//!   again, so of two at once one would be lost. A lock on a file in the session's run-time folder is held by what
//!   does the work, not by the caller, who may stop waiting: by the thread that reads and writes, and by the tool
//!   itself, which may outlive this process. The system lets it go when the last of them ends, however it ends.
//! - **Another maker's program takes no lock of ours.** What it changes meanwhile is seen in the choices for the other
//!   kinds, and said; nothing is put back.

use std::fs::{File, TryLockError};
use std::process::{Command as Process, Stdio};

use super::kinds::{self, Unavailable, WEB};
use super::*;

/// No variable moves it.
const TOOL: &str = "/usr/bin/gio";
/// Of all the person's processes that save a choice.
const LOCK: &str = "rouge-default-apps.lock";

/// How long a save may take.
struct Limits {
    /// For the lock and the tool. One that has no lock by then writes nothing, now or later: the person may have
    /// chosen again. A tool that still runs is ended. Usually all of it takes well under a tenth of a second.
    write: Duration,
    /// For the caller, longer: past it a disk does not answer, and the work is left to it with the lock.
    answer: Duration,
}

const LIMITS: Limits = Limits { write: Duration::from_secs(10), answer: Duration::from_secs(20) };

/// Written with [`WEB`], and before it: the choice that is shown is `WEB`'s, so one that failed between the two is
/// shown as it was, and saving it again writes both.
const PLAIN_WEB: &str = "x-scheme-handler/http";

/// What became of a choice.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Saved {
    /// The list has it. `did_others_change`, here and below: the choices for other kinds are not what they were just
    /// before. Another program wrote the list at the same time.
    Saved { did_others_change: bool },
    /// No file or link here is of that kind.
    UnknownKind,
    /// The app is not installed any more, or does not open the kind.
    AppUnavailable,
    /// The list is there, and cannot be read or has something the tool would lose. It is as it was.
    ChoicesUnreadable,
    /// `TimedOut`: not known.
    Unavailable(Unavailable),
    /// The tool did not write it.
    Failed { did_others_change: bool },
}

/// Saves `app`, an installed app's id, as the one that opens `kind`, by any of its names and not trusted. The web
/// is one choice, for http too.
pub fn save(kind: &str, app: &str, places: &Places, disks: &Disks) -> Saved {
    save_by(|run| run.by(Path::new(TOOL)), LIMITS, kind, app, places, disks)
}

fn save_by(tool: impl Fn(&Run) -> Result<(), String> + Send + 'static, limits: Limits, kind: &str, app: &str, places: &Places, disks: &Disks) -> Saved {
    let found = match kinds::for_kind(kind, places, disks) {
        Ok(Some(row)) => row.found,
        Ok(None) => return Saved::UnknownKind,
        Err(why) => return Saved::Unavailable(why),
    };
    if found.apps.iter().all(|a| a.id != app) {
        return Saved::AppUnavailable;
    }
    let kinds = if found.kind == WEB { vec![PLAIN_WEB.to_string(), found.kind] } else { vec![found.kind] };
    let (file, places, deadline) = (format!("{app}.desktop"), places.clone(), Instant::now() + limits.write);
    let write = move || {
        let lock = match lock(&places, deadline) {
            Ok(lock) => lock,
            Err(answer) => return answer,
        };
        let list = &places.saved;
        let bytes = entries::read_list(list).map(Option::unwrap_or_default);
        let before = match bytes {
            Ok(bytes) if is_found_by_tool(list) && is_whole(&bytes) => Defaults::parse(&bytes),
            _ => return Saved::ChoicesUnreadable,
        };
        for kind in &kinds {
            if let Err(why) = tool(&Run { kind, file: &file, places: &places, lock: &lock, deadline }) {
                eprintln!("kit: the app for {kind} was not saved: {}", launch::printable(&why));
                break;
            }
        }
        let now = Defaults::read(list);
        let is_saved = kinds.iter().all(|kind| now.for_kind(kind).first() == Some(&file));
        let did_others_change = now.without(&kinds) != before.without(&kinds);
        if is_saved { Saved::Saved { did_others_change } } else { Saved::Failed { did_others_change } }
    };
    disks.saves.run("kit-save-app", limits.answer, write).unwrap_or(Saved::Unavailable(Unavailable::TimedOut))
}

/// The person's lock, let go when every copy of the file is closed. The error is the answer without it.
fn lock(places: &Places, deadline: Instant) -> Result<File, Saved> {
    let failed = |why: &str| {
        eprintln!("kit: no default app was saved: {why}");
        Saved::Failed { did_others_change: false }
    };
    let folder = places.env.iter().find(|(k, _)| k == "XDG_RUNTIME_DIR").map(|(_, v)| Path::new(v)).filter(|f| f.is_absolute());
    let folder = folder.ok_or_else(|| failed("the session has no run-time folder"))?;
    let file = File::options().read(true).write(true).create(true).truncate(false).open(folder.join(LOCK));
    let file = file.map_err(|e| failed(&format!("no lock: {e}")))?;
    loop {
        if Instant::now() >= deadline {
            return Err(Saved::Unavailable(Unavailable::TimedOut));
        }
        match file.try_lock() {
            Ok(()) => return Ok(file),
            Err(TryLockError::WouldBlock) => std::thread::sleep(Duration::from_millis(2)),
            Err(TryLockError::Error(e)) => return Err(failed(&format!("no lock: {e}"))),
        }
    }
}

/// One run of the tool: `file`, the name of an app's entry, for `kind`.
struct Run<'a> {
    kind: &'a str,
    file: &'a str,
    places: &'a Places,
    lock: &'a File,
    deadline: Instant,
}

impl Run<'_> {
    /// The error is why it may not have written.
    fn by(&self, tool: &Path) -> Result<(), String> {
        let failed = |e: std::io::Error| format!("{}: {e}", tool.display());
        let folder = self.places.saved.parent().unwrap_or(Path::new("/"));
        let mut process = Process::new(tool);
        process.args(["mime", self.kind, self.file]).env_clear().envs(self.places.env.iter().map(|(k, v)| (k, v)));
        // The list that was looked at, also where the session's own variable is none or not a whole path.
        process.env("XDG_CONFIG_HOME", folder);
        // It writes no app that it does not find, and a program of the shell has no list of folders to give it.
        if let Ok(all) = std::env::join_paths(self.places.folders.iter().filter_map(|f| f.path.parent())) {
            process.env("XDG_DATA_DIRS", all);
        }
        // See `is_found_by_tool`. A folder that is not there yet is made by the tool.
        process.current_dir(if folder.is_dir() { folder } else { Path::new("/") });
        // It reads nothing there, and holds the lock by it for as long as it runs, also when this process ends first.
        process.stdin(self.lock.try_clone().map_err(failed)?);
        // A copy of our output for errors, which Node marks as closed when a program begins: the tool's own first
        // file would then take its number, and be written into.
        let errors = std::os::fd::AsFd::as_fd(&std::io::stderr()).try_clone_to_owned().map_or_else(|_| Stdio::null(), Stdio::from);
        process.stdout(Stdio::null()).stderr(errors);
        let mut child = process.spawn().map_err(failed)?;
        loop {
            match child.try_wait() {
                Ok(Some(status)) if status.success() => return Ok(()),
                Ok(Some(status)) => return Err(format!("{}: {status}", tool.display())),
                Ok(None) if Instant::now() < self.deadline => std::thread::sleep(Duration::from_millis(2)),
                ended => {
                    // It puts a new list in the old one's place in one step: ended here, it leaves one or the other.
                    let _ = child.kill().and_then(|()| child.wait());
                    return Err(ended.map_or_else(failed, |_| format!("{} did not end in time", tool.display())));
                }
            }
        }
    }
}

/// Whether the tool finds the same list as we do when `list` is a link. It follows each link by itself and takes a
/// path that is not whole from the folder it runs in, the list's: right for the first link, and for a second only if
/// it is in the same folder. Else it would write another file.
fn is_found_by_tool(list: &Path) -> bool {
    let folder = list.parent().unwrap_or(Path::new("/"));
    let mut at = list.to_path_buf();
    // As many as the system follows.
    for _ in 0..40 {
        let Ok(to) = std::fs::read_link(&at) else { break };
        at = folder.join(to);
    }
    at == list || matches!((at.canonicalize(), list.canonicalize()), (Ok(a), Ok(b)) if a == b)
}

/// Whether the tool reads these bytes as a list and keeps every choice in them: the rules of GLib's key files, read
/// in 2.88 and held against the tool itself by a check below. Something odd that no list has is refused here also
/// where the tool would take it.
fn is_whole(list: &[u8]) -> bool {
    let Ok(text) = std::str::from_utf8(list) else { return false };
    if text.contains('\0') {
        return false;
    }
    let mut groups = Vec::new();
    for line in text.split_inclusive('\n') {
        let line = line.strip_suffix("\r\n").or(line.strip_suffix('\n')).unwrap_or(line).trim_ascii_start();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let is_kept = if let Some(rest) = line.strip_prefix('[') {
            let name = rest.trim_end_matches([' ', '\t']).strip_suffix(']').unwrap_or_default();
            groups.push(name);
            !name.is_empty() && !name.contains(|c: char| matches!(c, '[' | ']') || c.is_ascii_control())
        } else {
            let (key, value) = line.split_once('=').unwrap_or_default();
            let key = key.trim_ascii_end();
            // The one key that the tool gives a meaning of its own.
            let is_encoding = key == "Encoding" && !value.trim_ascii_start().eq_ignore_ascii_case("UTF-8");
            !groups.is_empty() && !key.is_empty() && !key.contains(['[', ']']) && !is_encoding
        };
        if !is_kept {
            return false;
        }
    }
    // One with none of its own groups is no list to it, and it starts from an empty one.
    groups.is_empty() || groups.iter().any(|g| matches!(*g, "Default Applications" | "Added Associations" | "Removed Associations"))
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use std::fs;
    use std::mem::ManuallyDrop;
    use std::os::unix::fs::symlink;

    use super::super::tests::World;
    use super::*;

    const LIST: &str = "config/mimeapps.list";
    const SAID: &str = "[Default Applications]\na/one=org.one.desktop\ntext/plain=org.edit.desktop;org.view.desktop\n\n[Added Associations]\na/one=org.one.desktop;\n";

    const SAVED: Saved = Saved::Saved { did_others_change: false };
    const FAILED: Saved = Saved::Failed { did_others_change: false };

    fn world(name: &str) -> World {
        let w = World::new(name);
        fs::create_dir(w.0.join("run")).unwrap();
        w.app("home", "org.view", "image/png;");
        w.app("flatpak", "org.edit", "text/plain;");
        w.app("flatpak", "org.browser", "x-scheme-handler/http;x-scheme-handler/https;");
        w
    }

    /// The tool looks for the programs of the entries by the session's variables. As a program of the shell has
    /// them: no list of the folders of apps.
    fn places(w: &World) -> Places {
        let at = |folder: &str| w.0.join(folder).into_os_string();
        let env = [("LC_ALL", "C".into()), ("HOME", at("home")), ("XDG_DATA_HOME", at("home")), ("PATH", at("bin")), ("XDG_RUNTIME_DIR", at("run"))];
        Places { env: env.map(|(k, v)| (k.into(), v)).to_vec(), ..w.places() }
    }

    /// By the platform's tool, which these checks need.
    fn save_in(w: &World, kind: &str, app: &str) -> Saved {
        assert!(Path::new(TOOL).exists(), "{TOOL} is not here (the package glib2)");
        save(kind, app, &places(w), &Disks::default())
    }

    /// By a shell in the tool's place: `mime`, its first argument, is then the script that it runs, in the list's
    /// folder. It finds no program but the shell's own by its name.
    fn save_with(w: &World, script: &str, kind: &str, app: &str) -> Saved {
        // Another process may be reading the same one.
        if fs::read_to_string(w.0.join("config/mime")).ok().as_deref() != Some(script) {
            w.put("config/mime", script);
        }
        let limits = Limits { write: Duration::from_secs(5), ..LIMITS };
        save_by(|run| run.by(Path::new("/bin/sh")), limits, kind, app, &places(w), &Disks::default())
    }

    fn list(w: &World) -> String {
        fs::read_to_string(w.0.join(LIST)).unwrap_or_default()
    }

    fn default(w: &World, kind: &str) -> Result<(String, DefaultFrom), Reason> {
        kinds::for_kind(kind, &w.places(), &Disks::default()).unwrap().unwrap().found.default
    }

    #[test]
    fn a_saved_choice_is_the_persons_and_leaves_the_others() {
        let w = world("save");
        // The only app that opens it, saved all the same: a second one that is installed later changes nothing.
        assert_eq!(default(&w, "image/png"), Ok(("org.view".into(), DefaultFrom::OnlyApp)));
        assert_eq!(save_in(&w, "image/png", "org.view"), SAVED);
        w.app("flatpak", "org.second", "image/png;");
        assert_eq!(default(&w, "image/png"), Ok(("org.view".into(), DefaultFrom::Person)));
        // By another of the kind's names, over the first choice.
        assert_eq!(save_in(&w, "image/x-png", "org.second"), SAVED);
        assert_eq!(default(&w, "image/png"), Ok(("org.second".into(), DefaultFrom::Person)));
        assert!(!list(&w).contains("x-png"));
        assert_eq!(save_in(&w, "text/plain", "org.edit"), SAVED);
        assert_eq!(default(&w, "image/png"), Ok(("org.second".into(), DefaultFrom::Person)));
    }

    #[test]
    fn the_web_is_one_choice() {
        let w = world("save-web");
        assert_eq!(save_in(&w, WEB, "org.browser"), SAVED);
        let saved = Defaults::parse(list(&w).as_bytes());
        for kind in [PLAIN_WEB, WEB] {
            assert_eq!(saved.for_kind(kind), ["org.browser.desktop"], "{kind}");
        }
        assert_eq!(save_in(&w, PLAIN_WEB, "org.browser"), Saved::UnknownKind);
        // One that fails between the two shows the choice as it was.
        w.remove(LIST);
        let once = r#"[ -e mimeapps.list ] && exit 1; printf '[Default Applications]\n%s=%s\n' "$1" "$2" > mimeapps.list"#;
        assert_eq!(save_with(&w, once, WEB, "org.browser"), FAILED);
        assert_eq!((list(&w).contains(PLAIN_WEB), default(&w, WEB)), (true, Ok(("org.browser".into(), DefaultFrom::OnlyApp))));
    }

    #[test]
    fn choices_saved_at_the_same_time_are_all_there() {
        let w = world("save-together");
        let kinds = ["image/png", "text/plain", "text/x-python", "a/one", "a/two", "application/x-desktop"];
        w.app("flatpak", "org.all", &format!("{};", kinds.join(";")));
        let one = |kind: &str| assert_eq!(save_in(&w, kind, "org.all"), SAVED, "{kind}");
        std::thread::scope(|s| kinds.map(|kind| s.spawn(move || one(kind))).map(|t| t.join().unwrap()));
        for kind in kinds {
            assert_eq!(default(&w, kind), Ok(("org.all".into(), DefaultFrom::Person)), "{kind}");
        }
    }

    #[test]
    fn what_cannot_be_chosen_starts_nothing() {
        let w = world("save-refused");
        w.put(LIST, SAID);
        w.entry("flatpak", "org.gone", "Type=Application\nName=org.gone\nExec=not-there %f\nMimeType=image/png;\n");
        w.app("image", REFUSING, "image/png;");
        let ran = ": > ran";
        for (kind, app, answer) in [
            ("image/none", "org.view", Saved::UnknownKind),
            ("--help", "org.view", Saved::UnknownKind),
            ("x-scheme-handler/rouge-settings", "org.view", Saved::UnknownKind),
            ("image/png", "org.none", Saved::AppUnavailable),
            ("image/png", "org.gone", Saved::AppUnavailable),
            ("image/png", "org.edit", Saved::AppUnavailable),
            ("image/png", "org.view.desktop", Saved::AppUnavailable),
            ("image/png", REFUSING, Saved::AppUnavailable),
        ] {
            assert_eq!(save_with(&w, ran, kind, app), answer, "{kind} {app}");
        }
        let places = Places { is_sandboxed: true, ..places(&w) };
        assert_eq!(save("image/png", "org.view", &places, &Disks::default()), Saved::Unavailable(Unavailable::Sandboxed));
        assert_eq!((w.0.join("config/ran").exists(), list(&w).as_str()), (false, SAID));
    }

    #[test]
    fn a_list_that_the_tool_would_empty_is_left_as_it_is() {
        let w = world("save-unread");
        for bad in ["a line of no known form", "[Default Applications", "=org.x.desktop", "[]", "a/b[=org.x.desktop"] {
            let text = format!("{SAID}{bad}\n");
            w.put(LIST, &text);
            assert_eq!((save_in(&w, "image/png", "org.view"), list(&w)), (Saved::ChoicesUnreadable, text), "{bad}");
        }
        let long = format!("{SAID}#{}\n", "x".repeat(entries::MAX_FILE_BYTES as usize));
        for text in ["a/one=org.one.desktop\n", "[Another]\na/one=org.one.desktop\n", &long] {
            w.put(LIST, text);
            assert_eq!(save_in(&w, "image/png", "org.view"), Saved::ChoicesUnreadable, "{text:.40}");
            assert!(list(&w) == text);
        }
        w.remove(LIST);
        fs::create_dir(w.0.join(LIST)).unwrap();
        assert_eq!(save_in(&w, "image/png", "org.view"), Saved::ChoicesUnreadable);
        fs::remove_dir(w.0.join(LIST)).unwrap();
        symlink("not-there", w.0.join(LIST)).unwrap();
        assert_eq!(save_in(&w, "image/png", "org.view"), Saved::ChoicesUnreadable);
        assert!(!w.0.join("config/not-there").exists());
        // An empty one, or none, has nothing to lose.
        w.remove(LIST);
        for text in ["", "\n# mine\r\n"] {
            w.put(LIST, text);
            assert_eq!(save_in(&w, "image/png", "org.view"), SAVED, "{text:?}");
        }
    }

    #[test]
    fn a_list_that_is_a_link_is_written_where_it_is() {
        let w = world("save-link");
        w.put("dotfiles/apps.list", SAID);
        fs::create_dir_all(w.0.join("config")).unwrap();
        symlink("../dotfiles/apps.list", w.0.join(LIST)).unwrap();
        assert_eq!(save_in(&w, "image/png", "org.view"), SAVED);
        assert!(w.0.join(LIST).is_symlink());
        let written = fs::read_to_string(w.0.join("dotfiles/apps.list")).unwrap();
        assert!(written.contains("image/png=org.view.desktop") && written.contains("a/one=org.one.desktop"));
        // A second link, in another folder, which the tool would look for in the list's: there is one by that name.
        fs::rename(w.0.join("dotfiles/apps.list"), w.0.join("dotfiles/real.list")).unwrap();
        symlink("real.list", w.0.join("dotfiles/apps.list")).unwrap();
        w.put("config/real.list", "another program's\n");
        assert_eq!(save_in(&w, "text/plain", "org.edit"), Saved::ChoicesUnreadable);
        assert_eq!(fs::read_to_string(w.0.join("config/real.list")).unwrap(), "another program's\n");
        assert_eq!(fs::read_to_string(w.0.join("dotfiles/real.list")).unwrap(), written);
    }

    #[test]
    fn a_tool_that_does_not_write_has_not_saved() {
        let w = world("save-failed");
        w.put(LIST, SAID);
        for (what, script) in [("it fails", "exit 1"), ("it says it did", "exit 0"), ("it does not end", "exec /bin/sleep 60")] {
            let began = Instant::now();
            assert_eq!(save_with(&w, script, "image/png", "org.view"), FAILED, "{what}");
            assert!(began.elapsed() < Duration::from_secs(20), "{what}");
        }
        assert_eq!(save_by(|run| run.by(Path::new("/no-tool")), LIMITS, "image/png", "org.view", &places(&w), &Disks::default()), FAILED);
        assert_eq!(list(&w), SAID);
        // What it is given: its arguments, the list's folder, and the session's variables alone.
        let asks = r#"printf '%s\n' "$0" "$@" "$PWD" "$XDG_CONFIG_HOME" "$HOME" "${CARGO_PKG_NAME-none}" > ../asked"#;
        save_with(&w, asks, "image/png", "org.view");
        let config = w.0.join("config").display().to_string();
        let asked = fs::read_to_string(w.0.join("asked")).unwrap();
        assert_eq!(asked.lines().collect::<Vec<_>>(), ["mime", "image/png", "org.view.desktop", &config, &config, &w.0.join("home").display().to_string(), "none"]);
    }

    #[test]
    fn a_program_that_writes_meanwhile_is_seen_and_nothing_is_put_back() {
        let w = world("save-others");
        for (app, answer) in [("org.view", Saved::Saved { did_others_change: true }), ("org.other", Saved::Failed { did_others_change: true })] {
            w.put(LIST, SAID);
            let left = format!("[Default Applications]\nimage/png={app}.desktop\n");
            assert_eq!(save_with(&w, &format!("echo '{left}' > mimeapps.list"), "image/png", "org.view"), answer, "{app}");
            assert_eq!(list(&w).trim(), left.trim());
        }
    }

    #[test]
    fn nothing_is_written_without_the_lock() {
        let w = world("save-lock");
        w.put(LIST, SAID);
        fs::create_dir(w.0.join("run").join(LOCK)).unwrap();
        assert_eq!(save_in(&w, "image/png", "org.view"), FAILED);
        let mut places = places(&w);
        places.env.retain(|(k, _)| k != "XDG_RUNTIME_DIR");
        assert_eq!(save("image/png", "org.view", &places, &Disks::default()), FAILED);
        assert_eq!(list(&w), SAID);
    }

    /// Two apps for each of three kinds, and a choice for a fourth that nobody touches.
    fn world_of_two(name: &str) -> World {
        let w = world(name);
        for app in ["org.a", "org.b"] {
            w.app("flatpak", app, "image/png;text/plain;text/x-python;");
        }
        w.put(LIST, "[Default Applications]\na/one=org.one.desktop\n");
        w
    }

    /// As the tool on a slow disk: it reads the whole list, and after `wait` puts a new one in its place.
    fn slow(wait: &str) -> String {
        format!("PATH=/usr/bin:/bin; cat mimeapps.list > new.$$; : > started; {wait}; echo \"$1=$2\" >> new.$$; mv new.$$ mimeapps.list")
    }

    /// Longer for one kind than for the other: without the lock, a choice that was read back as saved is then lost to
    /// a list that was read before it.
    const OUT_OF_STEP: &str = "sleep 0.05; [ $1 = image/png ] && sleep 0.15";

    fn is_chosen(w: &World, kind: &str, app: &str) -> bool {
        default(w, kind) == Ok((app.into(), DefaultFrom::Person))
    }

    /// `test`, the one that runs, again in a process of its own, for `work` in `w`'s folders.
    fn in_a_process(w: &World, test: &str, work: &str) -> std::process::Child {
        let mut process = Process::new(std::env::current_exe().unwrap());
        process.args(["--exact", &format!("apps::save::tests::{test}"), "--test-threads=1", "--nocapture"]);
        process.env("KIT_SAVE_WORK", work).env("KIT_SAVE_WORLD", &w.0).stdout(Stdio::null()).spawn().unwrap()
    }

    /// In such a process: the folders, which are the other's to remove, and the work.
    fn work() -> Option<(ManuallyDrop<World>, String)> {
        let world = std::env::var_os("KIT_SAVE_WORLD")?;
        Some((ManuallyDrop::new(World(world.into())), std::env::var("KIT_SAVE_WORK").unwrap()))
    }

    /// Chooses the two apps in turn for `kind`, each time looking whether the last choice is still there.
    fn choose_in_turn(w: &World, tool: &str, kind: &str) {
        let (rounds, script) = if tool == "slow" { (10, slow(OUT_OF_STEP)) } else { (40, String::new()) };
        let mut changed = 0;
        for round in 0..rounds {
            let [last, next] = if round % 2 == 0 { ["org.b", "org.a"] } else { ["org.a", "org.b"] };
            assert!(round == 0 || is_chosen(w, kind, last), "the {tool} tool lost the choice for {kind} in round {round}");
            match if tool == "slow" { save_with(w, &script, kind, next) } else { save_in(w, kind, next) } {
                Saved::Saved { did_others_change } => changed += usize::from(did_others_change),
                other => panic!("{tool} {kind} {round}: {other:?}"),
            }
        }
        assert_eq!(changed, 0, "the {tool} tool: other choices changed while one was saved");
    }

    #[test]
    fn two_processes_that_save_at_once_lose_no_choice() {
        if let Some((w, tool)) = work() {
            return choose_in_turn(&w, &tool, "image/png");
        }
        for tool in ["slow", "real"] {
            let w = world_of_two(&format!("save-two-{tool}"));
            // Here before the other process looks for it.
            w.put("config/mime", &slow(OUT_OF_STEP));
            let mut other = in_a_process(&w, "two_processes_that_save_at_once_lose_no_choice", tool);
            choose_in_turn(&w, tool, "text/plain");
            assert!(other.wait().unwrap().success(), "{tool}");
            assert!(is_chosen(&w, "image/png", "org.b") && is_chosen(&w, "text/plain", "org.b"), "{tool}: {}", list(&w));
            assert_eq!(Defaults::parse(list(&w).as_bytes()).for_kind("a/one"), ["org.one.desktop"]);
        }
    }

    #[test]
    fn a_save_that_nobody_waits_for_any_more_keeps_the_next_from_the_list() {
        /// Its disk holds it, longer than its caller waits.
        fn held(run: &Run) -> Result<(), String> {
            let read = fs::read_to_string(&run.places.saved).unwrap();
            std::thread::sleep(Duration::from_millis(1500));
            fs::write(&run.places.saved, format!("{read}{}={}\n", run.kind, run.file)).unwrap();
            Ok(())
        }
        let w = world_of_two("save-late");
        let not_known = Saved::Unavailable(Unavailable::TimedOut);
        let first = Limits { answer: Duration::from_millis(300), ..LIMITS };
        assert_eq!(save_by(held, first, "image/png", "org.a", &places(&w), &Disks::default()), not_known);
        // No lock within its time: not written then, nor when there is one.
        let short = Limits { write: Duration::from_millis(200), ..LIMITS };
        assert_eq!(save_by(|run| run.by(Path::new(TOOL)), short, "text/x-python", "org.a", &places(&w), &Disks::default()), not_known);
        assert_eq!(save_in(&w, "text/plain", "org.b"), SAVED);
        assert!(is_chosen(&w, "image/png", "org.a") && is_chosen(&w, "text/plain", "org.b"), "a choice was lost: {}", list(&w));
        assert!(!is_chosen(&w, "text/x-python", "org.a"));
    }

    #[test]
    fn a_process_that_ends_leaves_the_lock_to_its_tool() {
        if let Some((w, _)) = work() {
            save_with(&w, &slow("sleep 1.5"), "image/png", "org.a");
            return;
        }
        let w = world_of_two("save-ends");
        let mut other = in_a_process(&w, "a_process_that_ends_leaves_the_lock_to_its_tool", "");
        let began = Instant::now();
        while !w.0.join("config/started").exists() {
            assert!(began.elapsed() < Duration::from_secs(20), "the other process did not begin");
            std::thread::sleep(Duration::from_millis(5));
        }
        other.kill().unwrap();
        other.wait().unwrap();
        assert!(!is_chosen(&w, "image/png", "org.a"), "its tool had ended already");
        assert_eq!(save_in(&w, "text/plain", "org.b"), SAVED);
        assert!(is_chosen(&w, "image/png", "org.a") && is_chosen(&w, "text/plain", "org.b"), "a choice was lost: {}", list(&w));
    }

    /// Every change of one byte in a list, given to the tool itself: where we say that the list is whole, no
    /// choice is lost.
    #[test]
    fn a_list_that_is_said_to_be_whole_loses_nothing_to_the_tool() {
        assert!(Path::new(TOOL).exists(), "{TOOL} is not here (the package glib2)");
        let base = "#c\n[Default Applications]\r\na/b=x.desktop\n [Q] \nk = v\n[Added Associations]\na/b=x;\n";
        let mut lists: Vec<Vec<u8>> = vec![base.into()];
        for at in 0..base.len() {
            for byte in [&b"["[..], b"]", b"=", b"#", b"\n", b"\r", b" ", b"\t", b"\x0b", b"\0", b"\xff", b""] {
                let bytes = base.as_bytes();
                lists.push([&bytes[..at], byte, &bytes[at + 1..]].concat());
                lists.push([&bytes[..at], byte, &bytes[at..]].concat());
            }
        }
        // The one key with a meaning, and a last line that has no end.
        for end in ["Encoding=UTF-8", "Encoding=utf-8", "Encoding=UTF-8 ", "Encoding=latin1", "[Z]\r", "[Z]", "a\r", "a=b\r", "\u{feff}[Z]"] {
            lists.push(format!("[Default Applications]\na/b=x.desktop\n{end}").into());
            lists.push(format!("{end}\n[Default Applications]\na/b=x.desktop\n").into());
        }
        lists.sort();
        lists.dedup();
        let lost = a_few_at_a_time(lists.len(), |i| {
            let w = World::new(&format!("save-whole-{i}"));
            w.app("home", "org.view", "image/png;");
            fs::create_dir(w.0.join("config")).unwrap();
            fs::write(w.0.join(LIST), &lists[i]).unwrap();
            let lock = File::create(w.0.join("lock")).unwrap();
            Run { kind: "image/png", file: "org.view.desktop", places: &places(&w), lock: &lock, deadline: Instant::now() + LIMITS.write }.by(Path::new(TOOL)).unwrap();
            let after = Defaults::read(&w.0.join(LIST));
            assert_eq!(after.for_kind("image/png"), ["org.view.desktop"]);
            let but = ["image/png".to_string()];
            Defaults::parse(&lists[i]).without(&but) != after.without(&but)
        });
        let said: Vec<bool> = lists.iter().map(|l| is_whole(l)).collect();
        for (i, list) in lists.iter().enumerate() {
            assert!(!(said[i] && lost[i]), "said to be whole, and it loses a choice: {:?}", String::from_utf8_lossy(list));
        }
        let count = |of: &dyn Fn(usize) -> bool| (0..lists.len()).filter(|&i| of(i)).count();
        let (whole, emptied) = (count(&|i| said[i]), count(&|i| lost[i]));
        println!("{} lists: {whole} said to be whole, {emptied} lose a choice, {} refused though they lose none", lists.len(), count(&|i| !said[i] && !lost[i]));
        assert!(is_whole(base.as_bytes()) && whole > 500 && emptied > 100);
    }
}
