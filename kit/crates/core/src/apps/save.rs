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

use std::process::{Command as Process, Stdio};

use super::kinds::{self, Unavailable, WEB};
use super::*;

/// No variable moves it.
const TOOL: &str = "/usr/bin/gio";
/// How long the tool may take, for all that one choice writes. Usually well under a tenth of a second.
const WRITTEN_WITHIN: Duration = Duration::from_secs(10);
/// Written with [`WEB`], and before it: the choice that is shown is `WEB`'s, so one that failed between the two is
/// shown as it was, and saving it again writes both.
const PLAIN_WEB: &str = "x-scheme-handler/http";

/// What became of a choice.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Saved {
    /// The list has it.
    Saved,
    /// No file or link here is of that kind.
    UnknownKind,
    /// The app is not installed any more, or does not open the kind.
    AppUnavailable,
    /// The list is there, and cannot be read or has something the tool would lose. It is as it was.
    ChoicesUnreadable,
    /// `TimedOut`: it may still be written.
    Unavailable(Unavailable),
    /// The tool did not write it.
    Failed,
}

/// Saves `app`, an installed app's id, as the one that opens `kind`, by any of its names and not trusted. The web
/// is one choice, for http too.
pub fn save(kind: &str, app: &str, places: &Places, disks: &Disks) -> Saved {
    save_by(Path::new(TOOL), WRITTEN_WITHIN, kind, app, places, disks)
}

fn save_by(tool: &Path, within: Duration, kind: &str, app: &str, places: &Places, disks: &Disks) -> Saved {
    // The tool reads the whole list and writes it again: of two at the same time, one would be lost.
    static ONE_AT_A_TIME: Mutex<()> = Mutex::new(());
    let _turn = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
    let found = match kinds::for_kind(kind, places, disks) {
        Ok(Some(row)) => row.found,
        Ok(None) => return Saved::UnknownKind,
        Err(why) => return Saved::Unavailable(why),
    };
    if found.apps.iter().all(|a| a.id != app) {
        return Saved::AppUnavailable;
    }
    let kinds = if found.kind == WEB { vec![PLAIN_WEB.to_string(), found.kind] } else { vec![found.kind] };
    let (tool, file, places) = (tool.to_path_buf(), format!("{app}.desktop"), places.clone());
    let write = move || {
        let list = &places.saved;
        if !is_found_by_tool(list) || !entries::read_list(list).is_ok_and(|bytes| is_whole(&bytes.unwrap_or_default())) {
            return Saved::ChoicesUnreadable;
        }
        let deadline = Instant::now() + within;
        for kind in &kinds {
            if let Err(why) = run(&tool, kind, &file, &places, deadline) {
                eprintln!("kit: the app for {kind} was not saved: {}", launch::printable(&why));
                break;
            }
        }
        let now = Defaults::read(list);
        if kinds.iter().all(|kind| now.for_kind(kind).first() == Some(&file)) { Saved::Saved } else { Saved::Failed }
    };
    // The tool is ended at its bound: past this one, a disk does not answer.
    disks.system.run("kit-save-app", within + LOOK_WITHIN, write).unwrap_or(Saved::Unavailable(Unavailable::TimedOut))
}

/// Has the tool write the app of `file`, its entry's name, for `kind`. The error is why it may not have.
fn run(tool: &Path, kind: &str, file: &str, places: &Places, deadline: Instant) -> Result<(), String> {
    let folder = places.saved.parent().unwrap_or(Path::new("/"));
    let mut process = Process::new(tool);
    process.args(["mime", kind, file]).env_clear().envs(places.env.iter().map(|(k, v)| (k, v)));
    // The list that was looked at, also where the session's own variable is none or not a whole path.
    process.env("XDG_CONFIG_HOME", folder);
    // See `is_found_by_tool`. A folder that is not there yet is made by the tool.
    process.current_dir(if folder.is_dir() { folder } else { Path::new("/") });
    // A copy of our output for errors, which Node marks as closed when a program begins: the tool's own first
    // file would then take its number, and be written into.
    let errors = std::os::fd::AsFd::as_fd(&std::io::stderr()).try_clone_to_owned().map_or_else(|_| Stdio::null(), Stdio::from);
    process.stdin(Stdio::null()).stdout(Stdio::null()).stderr(errors);
    let mut child = process.spawn().map_err(|e| format!("{}: {e}", tool.display()))?;
    loop {
        match child.try_wait() {
            Ok(Some(status)) if status.success() => return Ok(()),
            Ok(Some(status)) => return Err(format!("{}: {status}", tool.display())),
            Ok(None) if Instant::now() < deadline => std::thread::sleep(Duration::from_millis(2)),
            ended => {
                // It puts a new list in the old one's place in one step: ended here, it leaves one or the other.
                let _ = child.kill().and_then(|()| child.wait());
                return Err(ended.map_or_else(|e| e.to_string(), |_| format!("{} did not end in time", tool.display())));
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
    use std::collections::BTreeMap;
    use std::fs;
    use std::os::unix::fs::symlink;

    use super::super::tests::World;
    use super::*;

    const LIST: &str = "config/mimeapps.list";
    const SAID: &str = "[Default Applications]\na/one=org.one.desktop\ntext/plain=org.edit.desktop;org.view.desktop\n\n[Added Associations]\na/one=org.one.desktop;\n";

    fn world(name: &str) -> World {
        let w = World::new(name);
        w.app("home", "org.view", "image/png;");
        w.app("flatpak", "org.edit", "text/plain;");
        w.app("flatpak", "org.browser", "x-scheme-handler/http;x-scheme-handler/https;");
        w
    }

    /// The tool looks for the entries and for their programs by the session's variables.
    fn places(w: &World) -> Places {
        let at = |folder: &str| w.0.join(folder).into_os_string();
        let env = [("LC_ALL", "C".into()), ("HOME", at("home")), ("XDG_DATA_HOME", at("home")), ("XDG_DATA_DIRS", at("flatpak")), ("PATH", at("bin"))];
        Places { env: env.map(|(k, v)| (k.into(), v)).to_vec(), ..w.places() }
    }

    /// By the platform's tool, which these checks need.
    fn save_in(w: &World, kind: &str, app: &str) -> Saved {
        assert!(Path::new(TOOL).exists(), "{TOOL} is not here (the package glib2)");
        save(kind, app, &places(w), &Disks::default())
    }

    /// By a shell in the tool's place: `mime`, its first argument, is then the script that it runs, in the list's
    /// folder.
    fn save_with(w: &World, script: &str, kind: &str, app: &str) -> Saved {
        w.put("config/mime", script);
        save_by(Path::new("/bin/sh"), Duration::from_millis(700), kind, app, &places(w), &Disks::default())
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
        assert_eq!(save_in(&w, "image/png", "org.view"), Saved::Saved);
        w.app("flatpak", "org.second", "image/png;");
        assert_eq!(default(&w, "image/png"), Ok(("org.view".into(), DefaultFrom::Person)));
        // By another of the kind's names, over the first choice.
        assert_eq!(save_in(&w, "image/x-png", "org.second"), Saved::Saved);
        assert_eq!(default(&w, "image/png"), Ok(("org.second".into(), DefaultFrom::Person)));
        assert!(!list(&w).contains("x-png"));
        assert_eq!(save_in(&w, "text/plain", "org.edit"), Saved::Saved);
        assert_eq!(default(&w, "image/png"), Ok(("org.second".into(), DefaultFrom::Person)));
    }

    #[test]
    fn the_web_is_one_choice() {
        let w = world("save-web");
        assert_eq!(save_in(&w, WEB, "org.browser"), Saved::Saved);
        let saved = Defaults::parse(list(&w).as_bytes());
        for kind in [PLAIN_WEB, WEB] {
            assert_eq!(saved.for_kind(kind), ["org.browser.desktop"], "{kind}");
        }
        assert_eq!(save_in(&w, PLAIN_WEB, "org.browser"), Saved::UnknownKind);
        // One that fails between the two shows the choice as it was.
        w.remove(LIST);
        let once = r#"[ -e mimeapps.list ] && exit 1; printf '[Default Applications]\n%s=%s\n' "$1" "$2" > mimeapps.list"#;
        assert_eq!(save_with(&w, once, WEB, "org.browser"), Saved::Failed);
        assert_eq!((list(&w).contains(PLAIN_WEB), default(&w, WEB)), (true, Ok(("org.browser".into(), DefaultFrom::OnlyApp))));
    }

    #[test]
    fn choices_saved_at_the_same_time_are_all_there() {
        let w = world("save-together");
        let kinds = ["image/png", "text/plain", "text/x-python", "a/one", "a/two", "application/x-desktop"];
        w.app("flatpak", "org.all", &format!("{};", kinds.join(";")));
        let one = |kind: &str| assert_eq!(save_in(&w, kind, "org.all"), Saved::Saved, "{kind}");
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
        let ran = format!("touch '{}'", w.0.join("ran").display());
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
            assert_eq!(save_with(&w, &ran, kind, app), answer, "{kind} {app}");
        }
        let places = Places { is_sandboxed: true, ..places(&w) };
        assert_eq!(save("image/png", "org.view", &places, &Disks::default()), Saved::Unavailable(Unavailable::Sandboxed));
        assert_eq!((w.0.join("ran").exists(), list(&w).as_str()), (false, SAID));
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
            assert_eq!(save_in(&w, "image/png", "org.view"), Saved::Saved, "{text:?}");
        }
    }

    #[test]
    fn a_list_that_is_a_link_is_written_where_it_is() {
        let w = world("save-link");
        w.put("dotfiles/apps.list", SAID);
        fs::create_dir_all(w.0.join("config")).unwrap();
        symlink("../dotfiles/apps.list", w.0.join(LIST)).unwrap();
        assert_eq!(save_in(&w, "image/png", "org.view"), Saved::Saved);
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
        for (what, script) in [("it fails", "exit 1"), ("it says it did", "exit 0"), ("it does not end", "exec /bin/sleep 60"), ("it writes another", "echo '[Default Applications]\nimage/png=org.edit.desktop' > mimeapps.list")] {
            let began = Instant::now();
            assert_eq!(save_with(&w, script, "image/png", "org.view"), Saved::Failed, "{what}");
            assert!(began.elapsed() < Duration::from_secs(20), "{what}");
        }
        assert_eq!(save_by(&w.0.join("no-tool"), WRITTEN_WITHIN, "image/png", "org.view", &places(&w), &Disks::default()), Saved::Failed);
        // What it is given: its arguments, the list's folder, and the session's variables alone.
        let asks = r#"printf '%s\n' "$0" "$@" "$PWD" "$XDG_CONFIG_HOME" "$HOME" "${CARGO_PKG_NAME-none}" > ../asked"#;
        save_with(&w, asks, "image/png", "org.view");
        let config = w.0.join("config").display().to_string();
        let asked = fs::read_to_string(w.0.join("asked")).unwrap();
        assert_eq!(asked.lines().collect::<Vec<_>>(), ["mime", "image/png", "org.view.desktop", &config, &config, &w.0.join("home").display().to_string(), "none"]);
    }

    /// The choices in a list, but the one for `but`.
    fn choices(list: &[u8], but: &str) -> BTreeMap<String, Vec<String>> {
        let read = Defaults::parse(list);
        read.kinds().filter(|kind| *kind != but).map(|kind| (kind.to_string(), read.for_kind(kind).to_vec())).collect()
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
            let before = &lists[i];
            fs::create_dir(w.0.join("config")).unwrap();
            fs::write(w.0.join(LIST), before).unwrap();
            run(Path::new(TOOL), "image/png", "org.view.desktop", &places(&w), Instant::now() + WRITTEN_WITHIN).unwrap();
            let after = fs::read(w.0.join(LIST)).unwrap();
            assert_eq!(Defaults::parse(&after).for_kind("image/png"), ["org.view.desktop"]);
            choices(before, "image/png") != choices(&after, "image/png")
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
