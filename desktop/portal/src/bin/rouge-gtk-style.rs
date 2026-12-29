//! `rouge-gtk-style on|off`: the text size of GTK apps (T761, D235; docs/gtk-style.md). The compositor
//! shows these apps at three quarters of their size, so their text is raised by a third first. GTK takes
//! that from one style file of the account for each of its versions. GTK 4's also holds our colors for
//! the apps built on libadwaita, while the person has asked for them (T482, D223).
//!
//! And it writes our font and colors for Qt's and KDE's apps (T2534): a `kdeglobals` of ours in the
//! account's icons folder, which every sandbox sees, and nothing of the person's own.
//!
//! It is run at the session's start, before the session's apps, and again when the person changes how the
//! system looks. It ends each time. Nobody can call it.
//!
//! - **What is not ours stays**: a person's own text in such a file, below our block, where it wins over
//!   ours. A file that is a link, or whose block is damaged, is left as it is.
//! - **A file is whole at every moment**: a new one is written beside it and renamed.
//! - **The switch** is a file in the session's runtime folder. It names the versions whose style file is
//!   in place, and the compositor scales their apps alone. It is written after the style files and taken
//!   away before our text leaves them, so no app is scaled without the raised text.
#![cfg_attr(test, allow(clippy::arithmetic_side_effects, clippy::expect_used, clippy::indexing_slicing))]

use std::fmt::Display;
use std::fs::File;
use std::io::{self, Read, Write};
use std::os::fd::{AsFd, BorrowedFd, OwnedFd};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use rustix::fs::{AtFlags, Mode, OFlags, fchmod, mkdirat, open, openat, renameat, statat, unlinkat};
use rustix::io::Errno;
use rouge_portal::appearance::{ACCENT, Appearance, MAX as MAX_APPEARANCE};

/// 13 points are 17.3 px, which three quarters make our 13 px. A window's own size goes to all that is in
/// it, and what an app sets for a part of it is in parts of that.
const RAISED: &str = "window, popover, tooltip { font-size: 13pt; }\n";
/// Some apps hold their drop-down lists at a fixed height that has no room for 13 points: the words may use
/// 3 px of the empty space above and below them. More would squeeze the lists of apps that leave little of
/// it. (Without `button` the rule would also reach the rows of an opened list, which have their room.)
const LISTS: &str = "combobox button cellview { margin-top: -3px; margin-bottom: -3px; }\n";
/// Firefox takes the fonts of its tabs and address bar from a GTK 3 window of this name, and is not scaled.
const FIREFOX: &str = "#MozillaGtkWidget { font-size: 9.75pt; }\n";
/// Our colors, made from the design's tokens (kit/packages/components/test/gtk-colors.test.mjs), under the
/// names that libadwaita gives its own. They hold for light and for dark, and give way to high contrast: an
/// app that runs follows each of these by itself. GTK before 4.20 passes over them, and GTK's own look has
/// no such names.
const COLORS: &str = include_str!("../gtk-colors.css");
/// The lines of it that a person's own accent takes out: libadwaita has that accent from the settings portal.
const ACCENT_LINES: &str = "@define-color accent_";
/// Each version's folder in the account's settings, with our rules for it.
const VERSIONS: [(&str, &[&str]); 2] = [("gtk-3.0", &[RAISED, LISTS, FIREFOX]), (GTK_4, &[RAISED])];
const GTK_4: &str = "gtk-4.0";

/// What the person has set for how the system looks, the file that the settings portal reads (README.md).
const APPEARANCE: &str = "appearance.json";

const FILE: &str = "gtk.css";
/// Our folder among the account's icons, and KDE's file in it.
const LOOK: [&str; 2] = ["icons", "rouge-look"];
const KDE: &str = "kdeglobals";
const NEW_KDE: &str = ".kdeglobals.rouge";
/// Beside it, until it is renamed.
const NEW: &str = ".gtk.css.rouge";
const SWITCH: &str = "rouge-gtk-style";
const NEW_SWITCH: &str = ".rouge-gtk-style";

/// Our block's first line begins so, whatever a later version writes after it.
const BEGIN: &str = "/* rouge: begin";
const BEGUN: &str = ": the desktop writes this part at each sign-in. Yours goes after its end, and wins. */\n";
const END: &str = "/* rouge: end */\n";

/// A longer file is no style sheet of a person's.
const MAX: u64 = 1024 * 1024;

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let is_on = match arguments.iter().map(String::as_str).collect::<Vec<_>>().as_slice() {
        ["on"] => true,
        ["off"] => false,
        _ => {
            say("usage: rouge-gtk-style on|off");
            return ExitCode::from(2);
        }
    };
    let folder = |name: &str| std::env::var_os(name).map(PathBuf::from).filter(|path| path.is_absolute());
    let (Some(settings), Some(runtime)) = (folder("XDG_CONFIG_HOME"), folder("XDG_RUNTIME_DIR")) else {
        say("the session has no XDG_CONFIG_HOME or no XDG_RUNTIME_DIR");
        return ExitCode::FAILURE;
    };
    let home = folder("HOME");
    let desktop = home.as_ref().map(|home| home.join("config/desktop"));
    let data = folder("XDG_DATA_HOME").or_else(|| home.as_ref().map(|home| home.join(".local/share")));
    let read = || desktop.as_deref().map_or_else(|| Err("the session has no HOME".to_owned()), chosen);
    let failures = settled(read, |chosen| {
        let appearance = understood(chosen);
        apply(is_on, appearance.as_ref(), data.as_deref(), &settings, &runtime)
    });
    let code = if failures.is_empty() { ExitCode::SUCCESS } else { ExitCode::FAILURE };
    failures.into_iter().for_each(say);
    code
}

/// Both kinds of apps, each done whether or not the other could be. What failed. On and off are GTK's text
/// size alone: Qt's colors have no switch, and an app that found no file of ours would be hard to read.
fn apply(is_on: bool, appearance: Option<&Appearance>, data: Option<&Path>, settings: &Path, runtime: &Path) -> Vec<String> {
    let kde = match data {
        Some(data) => look(appearance, data).map_err(|reason| format!("Qt's apps keep what they had: {reason}")),
        None => Err("the session has no HOME".into()),
    };
    let colors = appearance.map(colors);
    let gtk = turn(is_on, colors.as_deref(), settings, runtime).map(drop);
    [kde, gtk].into_iter().filter_map(Result::err).collect()
}

/// Writes for what was read, and again while that has changed since: the unit's watch sees nothing while
/// this program runs. Three times at most.
fn settled<T: PartialEq, R>(mut read: impl FnMut() -> T, mut write: impl FnMut(&T) -> R) -> R {
    let mut seen = read();
    let mut done = write(&seen);
    for _ in 1..3 {
        let now = read();
        if now == seen {
            break;
        }
        seen = now;
        done = write(&seen);
    }
    done
}

/// What the person's file holds now, or None when it is not there.
fn chosen(desktop: &Path) -> Result<Option<String>, String> {
    let folder = match open(desktop, FOLDER, Mode::empty()) {
        Ok(folder) => folder,
        Err(Errno::NOENT) => return Ok(None),
        Err(error) => return Err(error.to_string()),
    };
    if statat(&folder, APPEARANCE, AtFlags::SYMLINK_NOFOLLOW).is_err_and(|error| error == Errno::NOENT) {
        return Ok(None);
    }
    let (text, _) = read(&folder, APPEARANCE)?;
    if text.len() as u64 > MAX_APPEARANCE {
        return Err(format!("it is over {MAX_APPEARANCE} bytes"));
    }
    Ok(Some(text))
}

/// The look to write: ours when there is no file, and None, which leaves what is there, for one that
/// cannot be read or understood, as the portal does.
fn understood(chosen: &Result<Option<String>, String>) -> Option<Appearance> {
    let read = match chosen {
        Ok(None) => return Some(Appearance::default()),
        Ok(Some(text)) => Appearance::parse(text.as_bytes()).map(|(appearance, _)| appearance).map_err(str::to_owned),
        Err(reason) => Err(reason.clone()),
    };
    read.map_err(|reason| say(format_args!("{APPEARANCE} is not taken, so other apps keep what they had: {reason}"))).ok()
}

/// Our `kdeglobals` for this look, or what is there for none.
fn look(appearance: Option<&Appearance>, data: &Path) -> Result<(), String> {
    let failed = |error: Errno| error.to_string();
    // Flatpak gives a sandbox the icons only if their folder is there as the app starts, so it is made
    // here, before the session's apps.
    let mut folder = open(data, FOLDER, Mode::empty()).map_err(failed)?;
    for (name, follows) in LOOK.into_iter().zip([true, false]) {
        match mkdirat(&folder, name, Mode::RWXU | Mode::RGRP | Mode::XGRP | Mode::ROTH | Mode::XOTH) {
            Ok(()) | Err(Errno::EXIST) => {}
            Err(error) => return Err(failed(error)),
        }
        let flags = if follows { FOLDER } else { FOLDER | OFlags::NOFOLLOW };
        folder = openat(&folder, name, flags, Mode::empty()).map_err(failed)?;
    }
    let Some(appearance) = appearance else { return Ok(()) };
    let new = rouge_portal::appearance::kde_file(appearance);
    // A link, or what cannot be read, is replaced: the folder is ours alone.
    if read(&folder, KDE).is_ok_and(|(old, _)| old == new) {
        return Ok(());
    }
    replace(folder.as_fd(), NEW_KDE, KDE, &new, Mode::RUSR | Mode::WUSR | Mode::RGRP | Mode::ROTH).map_err(|error| error.to_string())
}

/// A line for the journal. When it cannot be written there is nobody to tell.
fn say(line: impl Display) {
    let _ = io::stderr().write_all(format!("rouge-gtk-style: {line}\n").as_bytes());
}

/// Our colors as the person wants them, or none.
fn colors(appearance: &Appearance) -> String {
    if !appearance.is_coloring_other_apps {
        return String::new();
    }
    if appearance.accent == ACCENT {
        return COLORS.to_owned();
    }
    COLORS.split_inclusive('\n').filter(|line| !line.contains(ACCENT_LINES)).collect()
}

/// The versions whose file is as asked. A file that is left alone is said, and is no failure. An error is
/// the switch's.
fn turn(is_on: bool, colors: Option<&str>, settings: &Path, runtime: &Path) -> Result<Vec<&'static str>, String> {
    if !is_on {
        // While it is there apps are scaled, so their text stays as it is too.
        switch_off(runtime).map_err(|error| format!("nothing is changed: the switch cannot be taken away: {error}"))?;
    }
    let mut placed = Vec::new();
    for (folder, rules) in VERSIONS {
        // Colors that are not known are left as our part has them.
        let keeps = folder == GTK_4 && colors.is_none();
        let colors = if folder == GTK_4 { colors.unwrap_or_default() } else { "" };
        match put(settings, folder, is_on.then(|| rules.concat() + colors).as_deref(), keeps) {
            Ok(()) => placed.push(folder),
            Err(reason) => say(format_args!("{folder}/{FILE} is left as it is, and its apps at their own size: {reason}")),
        }
    }
    if is_on {
        switch_on(runtime, &placed).map_err(|error| format!("GTK apps have larger text and are not scaled: the switch cannot be written: {error}"))?;
    }
    Ok(placed)
}

const FOLDER: OFlags = OFlags::RDONLY.union(OFlags::DIRECTORY).union(OFlags::CLOEXEC);

fn switch_off(runtime: &Path) -> rustix::io::Result<()> {
    let runtime = open(runtime, FOLDER, Mode::empty())?;
    gone(unlinkat(&runtime, SWITCH, AtFlags::empty()))
}

/// It names these. One that was there says so until this one is in its place, for our text stays in the
/// files.
fn switch_on(runtime: &Path, placed: &[&str]) -> io::Result<()> {
    if placed.is_empty() {
        return Ok(switch_off(runtime)?);
    }
    let runtime = open(runtime, FOLDER, Mode::empty())?;
    let text: String = placed.iter().flat_map(|folder| [folder, "\n"]).collect();
    replace(runtime.as_fd(), NEW_SWITCH, SWITCH, &text, Mode::RUSR | Mode::WUSR)
}

/// It is well when it was not there.
fn gone(done: rustix::io::Result<()>) -> rustix::io::Result<()> {
    if done == Err(Errno::NOENT) { Ok(()) } else { done }
}

/// This version's file has our block with these rules, or none of ours. An error says why nothing was
/// changed.
fn put(settings: &Path, name: &str, rules: Option<&str>, keeps: bool) -> Result<(), String> {
    let failed = |error: Errno| error.to_string();
    let settings = open(settings, FOLDER, Mode::empty()).map_err(failed)?;
    if rules.is_some() {
        match mkdirat(&settings, name, Mode::RWXU) {
            Ok(()) | Err(Errno::EXIST) => {}
            Err(error) => return Err(failed(error)),
        }
    }
    // No link is followed, for the folder nor for the file: sandboxed apps would get nothing through one.
    let folder = match openat(&settings, name, FOLDER | OFlags::NOFOLLOW, Mode::empty()) {
        Ok(folder) => folder,
        Err(Errno::NOENT) if rules.is_none() => return Ok(()),
        // (A link is no folder, to a call that asks for one and follows none.)
        Err(Errno::NOTDIR | Errno::LOOP) => return Err("its folder is a link, or no folder".into()),
        Err(error) => return Err(failed(error)),
    };
    let (old, mode) = read(&folder, FILE)?;
    let new = with_rules(&old, rules)?;
    if new == old || (keeps && rules.is_some() && old.contains(BEGIN)) {
        return Ok(());
    }
    let done = if new.is_empty() { gone(unlinkat(&folder, FILE, AtFlags::empty())).map_err(Into::into) } else { replace(folder.as_fd(), NEW, FILE, &new, mode) };
    done.map_err(|error| error.to_string())
}

/// The file's text, empty when there is none, and who may read it.
fn read(folder: &OwnedFd, name: &str) -> Result<(String, Mode), String> {
    let flags = OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::NOCTTY | OFlags::CLOEXEC;
    let file = match openat(folder, name, flags, Mode::empty()) {
        Ok(file) => File::from(file),
        Err(Errno::NOENT) => return Ok((String::new(), Mode::RUSR | Mode::WUSR)),
        Err(Errno::LOOP) => return Err("it is a link".into()),
        Err(error) => return Err(error.to_string()),
    };
    let stat = rustix::fs::fstat(&file).map_err(|error| error.to_string())?;
    if !file.metadata().is_ok_and(|file| file.is_file()) {
        return Err("it is not a plain file".into());
    }
    let mut text = Vec::new();
    file.take(MAX.saturating_add(1)).read_to_end(&mut text).map_err(|error| error.to_string())?;
    if text.len() as u64 > MAX {
        return Err(format!("it is over {MAX} bytes"));
    }
    let text = String::from_utf8(text).map_err(|_| "it is not text")?;
    Ok((text, Mode::from_raw_mode(stat.st_mode)))
}

/// The text with these rules of ours at its top, or without any. The rest of it is a person's.
fn with_rules(text: &str, rules: Option<&str>) -> Result<String, &'static str> {
    let theirs = match (text.split_once(BEGIN), text.contains(END)) {
        (None, false) => text.to_owned(),
        (Some((before, rest)), true) => {
            let (_, after) = rest.split_once(END).ok_or("our part in it ends before it begins")?;
            if after.contains(BEGIN) || after.contains(END) {
                return Err("our part is in it more than once");
            }
            [before, after].concat()
        }
        _ => return Err("our part in it has lost its first or its last line"),
    };
    Ok(rules.map_or_else(|| theirs.clone(), |rules| [BEGIN, BEGUN, rules, END, &theirs].concat()))
}

/// The file is this text, whole, or as it was.
fn replace(folder: BorrowedFd<'_>, new: &str, name: &str, text: &str, mode: Mode) -> io::Result<()> {
    // One that was left by a run that was cut off.
    gone(unlinkat(folder, new, AtFlags::empty()))?;
    let flags = OFlags::WRONLY | OFlags::CREATE | OFlags::EXCL | OFlags::NOFOLLOW | OFlags::CLOEXEC;
    let mut file = File::from(openat(folder, new, flags, Mode::RUSR | Mode::WUSR)?);
    let written = file.write_all(text.as_bytes()).and_then(|()| Ok(fchmod(&file, mode)?)).and_then(|()| file.sync_all()).and_then(|()| Ok(renameat(folder, new, folder, name)?));
    if written.is_err() {
        let _ = unlinkat(folder, new, AtFlags::empty());
    }
    written
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::os::unix::fs::{MetadataExt, PermissionsExt, symlink};

    /// An account's two folders, taken away at the end.
    struct Account(PathBuf);

    impl Account {
        fn new(name: &str) -> Self {
            let folder = std::env::temp_dir().join(format!("rouge-gtk-style-{}-{name}", std::process::id()));
            fs::create_dir_all(folder.join("settings")).expect("a folder");
            fs::create_dir_all(folder.join("runtime")).expect("a folder");
            Self(folder)
        }

        fn turn(&self, is_on: bool) -> Result<Vec<&'static str>, String> {
            let colors = understood(&chosen(&self.0.join("desktop"))).as_ref().map(colors);
            turn(is_on, colors.as_deref(), &self.0.join("settings"), &self.0.join("runtime"))
        }

        fn choose(&self, appearance: impl AsRef<[u8]>) {
            fs::create_dir_all(self.0.join("desktop")).expect("a folder");
            fs::write(self.0.join("desktop").join(APPEARANCE), appearance).expect("a file");
        }

        fn file(&self, version: &str) -> PathBuf {
            self.0.join("settings").join(version).join(FILE)
        }

        fn text(&self, version: &str) -> Option<String> {
            fs::read_to_string(self.file(version)).ok()
        }

        fn write(&self, version: &str, text: impl AsRef<[u8]>) {
            fs::create_dir_all(self.file(version).parent().expect("a folder")).expect("a folder");
            fs::write(self.file(version), text).expect("a file");
        }

        fn switch(&self) -> Option<String> {
            fs::read_to_string(self.0.join("runtime").join(SWITCH)).ok()
        }

        fn names(&self, folder: &str) -> Vec<String> {
            let mut names: Vec<_> = fs::read_dir(self.0.join(folder)).expect("a folder").map(|entry| entry.expect("an entry").file_name().into_string().expect("a name")).collect();
            names.sort();
            names
        }
    }

    impl Drop for Account {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    const BOTH: &str = "gtk-3.0\ngtk-4.0\n";
    const PLACED: [&str; 2] = ["gtk-3.0", "gtk-4.0"];

    #[test]
    fn a_new_account_gets_both_files_and_the_switch() {
        let account = Account::new("new");
        assert_eq!(account.turn(true).as_deref(), Ok(&PLACED[..]));
        let (three, four) = (account.text("gtk-3.0").expect("a file"), account.text("gtk-4.0").expect("a file"));
        assert!([RAISED, LISTS, FIREFOX].iter().all(|rule| three.contains(rule)), "{three}");
        assert!(four.contains(RAISED) && !four.contains(LISTS) && !four.contains(FIREFOX), "{four}");
        assert_eq!(account.switch().as_deref(), Some(BOTH));
        assert_eq!((account.names("settings/gtk-4.0"), account.names("runtime")), (vec![FILE.to_owned()], vec![SWITCH.to_owned()]), "and nothing beside them");
        assert_eq!(account.turn(false).as_deref(), Ok(&PLACED[..]));
        assert_eq!((account.text("gtk-3.0"), account.text("gtk-4.0"), account.switch()), (None, None, None));
        assert_eq!(account.turn(false).as_deref(), Ok(&PLACED[..]), "off again changes nothing");
    }

    #[test]
    fn off_makes_nothing() {
        let account = Account::new("off");
        assert_eq!(account.turn(false).as_deref(), Ok(&PLACED[..]));
        assert!(account.names("settings").is_empty() && account.names("runtime").is_empty());
    }

    #[test]
    fn a_file_that_is_right_is_not_written_again() {
        let account = Account::new("right");
        assert_eq!(account.turn(true).as_deref(), Ok(&PLACED[..]));
        let number = |account: &Account| fs::metadata(account.file("gtk-4.0")).expect("a file").ino();
        let first = number(&account);
        assert_eq!(account.turn(true).as_deref(), Ok(&PLACED[..]));
        assert_eq!((number(&account), account.switch().as_deref()), (first, Some(BOTH)));
    }

    #[test]
    fn a_persons_own_text_stays_and_comes_after_ours() {
        let account = Account::new("own");
        let own = "@import url(\"mine.css\");\nlabel { color: red; } /* é */";
        account.write("gtk-4.0", own);
        fs::set_permissions(account.file("gtk-4.0"), fs::Permissions::from_mode(0o644)).expect("a mode");
        assert_eq!(account.turn(true).as_deref(), Ok(&PLACED[..]));
        let text = account.text("gtk-4.0").expect("a file");
        assert!(text.starts_with(BEGIN) && text.ends_with(&format!("{END}{own}")), "{text}");
        assert_eq!(fs::metadata(account.file("gtk-4.0")).expect("a file").permissions().mode() & 0o777, 0o644);
        // What an earlier image wrote is replaced, and so is what stands before it, which would lose to ours.
        account.write("gtk-4.0", format!("a {{}}\n{BEGIN}, as it was once */\nold {{}}\n{END}{own}"));
        assert_eq!(account.turn(true).as_deref(), Ok(&PLACED[..]));
        assert_eq!(account.text("gtk-4.0").expect("a file"), text.replace(own, &format!("a {{}}\n{own}")));
        assert_eq!(account.turn(false).as_deref(), Ok(&PLACED[..]));
        assert_eq!(account.text("gtk-4.0").expect("a file"), format!("a {{}}\n{own}"));
    }

    #[test]
    fn what_is_not_as_expected_is_left_and_its_apps_are_not_scaled() {
        let account = Account::new("odd");
        for (what, text) in [
            ("no end", format!("{BEGIN} */\nmine {{}}\n").into_bytes()),
            ("no beginning", format!("mine {{}}\n{END}").into_bytes()),
            ("an end before the beginning", format!("{END}{BEGIN} */\nmine {{}}\n").into_bytes()),
            ("two of them", format!("{BEGIN} */\n{END}{BEGIN} */\n{END}").into_bytes()),
            ("no text", b"a { } \xff".to_vec()),
            ("too much", vec![b' '; 1024 * 1024 + 1]),
        ] {
            for is_on in [true, false] {
                account.write("gtk-3.0", &text);
                assert_eq!(account.turn(is_on).as_deref(), Ok(&["gtk-4.0"][..]), "{what}");
                assert_eq!(fs::read(account.file("gtk-3.0")).expect("a file"), text, "{what}");
                assert_eq!(account.switch().as_deref(), is_on.then_some("gtk-4.0\n"), "{what}: the other one goes on");
            }
        }
    }

    #[test]
    fn no_link_is_followed_nor_replaced() {
        let account = Account::new("link");
        let elsewhere = account.0.join("elsewhere");
        fs::create_dir(&elsewhere).expect("a folder");
        fs::write(elsewhere.join(FILE), "mine {}").expect("a file");
        symlink(&elsewhere, account.0.join("settings/gtk-3.0")).expect("a link");
        fs::create_dir(account.0.join("settings/gtk-4.0")).expect("a folder");
        symlink(elsewhere.join(FILE), account.file("gtk-4.0")).expect("a link");
        for is_on in [true, false] {
            assert_eq!(account.turn(is_on), Ok(Vec::new()));
            assert_eq!(fs::read_to_string(elsewhere.join(FILE)).expect("a file"), "mine {}");
            assert!(fs::symlink_metadata(account.file("gtk-4.0")).expect("a link").is_symlink());
            assert_eq!((account.names("elsewhere"), account.switch()), (vec![FILE.to_owned()], None));
        }
    }

    #[test]
    fn the_switch_goes_first_and_comes_last() {
        let account = Account::new("order");
        // It cannot be written: the files are in place by then.
        fs::create_dir_all(account.0.join("runtime").join(NEW_SWITCH).join("full")).expect("a folder");
        assert!(account.turn(true).is_err());
        assert!(account.text("gtk-3.0").is_some() && account.text("gtk-4.0").is_some() && account.switch().is_none());
        // It cannot be taken away: the files stay.
        fs::create_dir_all(account.0.join("runtime").join(SWITCH).join("full")).expect("a folder");
        assert!(account.turn(false).is_err());
        assert!(account.text("gtk-3.0").is_some() && account.text("gtk-4.0").is_some());
    }

    #[test]
    fn our_colors_are_there_while_the_person_wants_them() {
        let account = Account::new("colors");
        let colored = |account: &Account| account.text("gtk-4.0").is_some_and(|text| text.contains(COLORS));
        assert!(COLORS.contains("accent_bg_color"));
        account.write("gtk-4.0", "mine {}");
        for (appearance, is_there) in [
            (r#"{"colorScheme":"dark"}"#, false),
            (r#"{"colorScheme":"dark","isColoringOtherApps":true}"#, true),
            (r#"{"isColoringOtherApps":"true"}"#, false),
            (r#"{"isColoringOtherApps":true,"later":[1]}"#, true),
            // Cut short, or empty: what was there stays.
            (r#"{"isColoringOtherApps":true"#, true),
            ("", true),
            (r#"{"isColoringOtherApps":false}"#, false),
        ] {
            account.choose(appearance);
            assert_eq!(account.turn(true).as_deref(), Ok(&PLACED[..]));
            assert_eq!(colored(&account), is_there, "{appearance}");
            assert!(account.text("gtk-4.0").is_some_and(|text| text.contains(RAISED) && text.ends_with("mine {}")), "{appearance}");
            assert!(account.text("gtk-3.0").is_some_and(|text| !text.contains("@media")), "{appearance}: GTK 3 has no such colors");
        }
        // An accent of their own is libadwaita's to give, from the portal. The rest is still ours.
        for (accent, is_ours) in [("#f0b100", true), ("#F0B100", true), ("#2b7fff", false), ("#d08700", false)] {
            account.choose(format!(r#"{{"isColoringOtherApps":true,"accentColor":"{accent}"}}"#));
            assert_eq!(account.turn(true).as_deref(), Ok(&PLACED[..]));
            let text = account.text("gtk-4.0").expect("a file");
            assert_eq!((text.matches("accent_").count(), text.matches("window_bg_color").count()), (if is_ours { 4 } else { 0 }, 2), "{accent}");
        }
        assert_eq!(account.turn(false).as_deref(), Ok(&PLACED[..]));
        assert_eq!(account.text("gtk-4.0").as_deref(), Some("mine {}"), "off takes them out too");
    }

    #[test]
    fn a_run_that_changes_the_colors_leaves_the_switch() {
        let account = Account::new("again");
        assert_eq!(account.turn(true).as_deref(), Ok(&PLACED[..]));
        // It cannot be written again: were it taken away first, it would be gone.
        fs::create_dir_all(account.0.join("runtime").join(NEW_SWITCH).join("full")).expect("a folder");
        account.choose(r#"{"isColoringOtherApps":true}"#);
        assert!(account.turn(true).is_err());
        assert!(account.text("gtk-4.0").is_some_and(|text| text.contains(COLORS)));
        assert_eq!(account.switch().as_deref(), Some(BOTH));
        fs::remove_dir_all(account.0.join("runtime").join(NEW_SWITCH)).expect("a folder");
        // A file that has become no file of ours since is named no more.
        account.write("gtk-3.0", b"a { } \xff");
        assert_eq!(account.turn(true).as_deref(), Ok(&["gtk-4.0"][..]));
        assert_eq!(account.switch().as_deref(), Some("gtk-4.0\n"));
        account.write("gtk-4.0", b"a { } \xff");
        assert_eq!(account.turn(true), Ok(Vec::new()));
        assert_eq!(account.switch(), None);
    }

    #[test]
    fn kde_s_file_is_written_at_each_change_and_the_person_s_is_not_touched() {
        let account = Account::new("kde");
        let own = account.0.join("settings").join(KDE);
        fs::write(&own, "[Private]\nsecret=person-only-marker\n").expect("a file");
        let data = account.0.join("data");
        fs::create_dir(&data).expect("a folder");
        let ours = data.join("icons/rouge-look").join(KDE);
        let run = || look(understood(&chosen(&account.0.join("desktop"))).as_ref(), &data);
        // A new account: no icons folder and no file of how the system looks.
        assert_eq!(run(), Ok(()));
        assert_eq!(fs::read_to_string(&ours).expect("a file"), rouge_portal::appearance::kde_file(&Appearance::default()));
        let number = || fs::metadata(&ours).expect("a file").ino();
        let first = number();
        assert_eq!((run(), number()), (Ok(()), first), "a file that is right is not written again");
        for (appearance, name) in [
            (r#"{"colorScheme":"dark"}"#, "RougeDark-f0b100"),
            (r##"{"colorScheme":"dark","accentColor":"#9141ac"}"##, "RougeDark-9141ac"),
            (r##"{"colorScheme":"light","accentColor":"#2ec27e","contrast":"high"}"##, "RougeLight-2ec27e-high"),
        ] {
            account.choose(appearance);
            assert_eq!(run(), Ok(()));
            let text = fs::read_to_string(&ours).expect("a file");
            assert!(text.contains(&format!("ColorScheme={name}\n")) && !text.contains("person-only"), "{appearance}: {text}");
        }
        let last = fs::read_to_string(&ours).expect("a file");
        let too_long = format!(r#"{{"colorScheme":"dark","later":"{}"}}"#, "a".repeat(16 * 1024));
        for appearance in ["half a", "", &too_long] {
            account.choose(appearance);
            assert_eq!(run(), Ok(()));
            assert_eq!(fs::read_to_string(&ours).expect("a file"), last, "what was last understood stays");
        }
        fs::remove_file(account.0.join("desktop").join(APPEARANCE)).expect("a file");
        assert_eq!(run(), Ok(()));
        assert_eq!(fs::read_to_string(&ours).expect("a file"), rouge_portal::appearance::kde_file(&Appearance::default()), "not there is our own look");
        account.choose("half a");
        assert_eq!(account.names("data/icons/rouge-look"), [KDE]);
        assert_eq!(fs::read_to_string(&own).expect("a file"), "[Private]\nsecret=person-only-marker\n");
        // Off is for GTK's text alone: Qt's file is written all the same, and stays.
        let failures = |is_on| apply(is_on, Some(&Appearance::default()), Some(&data), &account.0.join("settings"), &account.0.join("runtime"));
        assert_eq!((failures(true), failures(false)), (Vec::new(), Vec::new()));
        assert!(ours.is_file() && own.exists() && account.text("gtk-4.0").is_none());
        fs::remove_file(&ours).expect("a file");
        assert_eq!(failures(false), Vec::<String>::new());
        assert!(ours.is_file());
    }

    #[test]
    fn a_change_while_it_writes_is_written_too() {
        // What the file holds, what it is changed to during each writing, and what is written.
        for (changes, written) in [(&[][..], &["a"][..]), (&["b"], &["a", "b"]), (&["b", "c", "d"], &["a", "b", "c"])] {
            let (file, mut changes, mut wrote) = (std::cell::Cell::new("a"), changes.iter(), Vec::new());
            settled(|| file.get(), |&seen| {
                wrote.push(seen);
                changes.next().inspect(|&&next| file.set(next));
            });
            assert_eq!(wrote, written);
        }
    }

    #[test]
    fn a_link_in_our_folder_s_place_is_not_followed() {
        let account = Account::new("kde-link");
        let (data, elsewhere) = (account.0.join("data"), account.0.join("elsewhere"));
        fs::create_dir_all(data.join("icons")).expect("a folder");
        fs::create_dir(&elsewhere).expect("a folder");
        symlink(&elsewhere, data.join("icons/rouge-look")).expect("a link");
        assert!(look(Some(&Appearance::default()), &data).is_err());
        assert!(account.names("elsewhere").is_empty());
    }

    #[test]
    fn what_a_cut_off_run_left_is_no_trouble() {
        let account = Account::new("cut");
        account.write("gtk-4.0", "mine {}");
        fs::write(account.0.join("settings/gtk-4.0").join(NEW), "half").expect("a file");
        assert_eq!(account.turn(true).as_deref(), Ok(&PLACED[..]));
        assert_eq!(account.names("settings/gtk-4.0"), [FILE]);
        assert!(account.text("gtk-4.0").is_some_and(|text| text.ends_with("mine {}")));
    }
}
