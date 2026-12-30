//! Command in apps of other makers (T1796, D257; kit/docs/proposals/command-key.md, "Apps of
//! other makers"). With Command chosen, a Flatpak app that does not follow the choice itself is
//! told Control where Command is held, so that its own shortcuts answer.
//!
//! - **Who:** an app that came through Flatpak's sandbox, whose installed metadata was read and
//!   does not say that it follows the choice (`[X-Rouge] follows-shortcut-key=true`). In any
//!   doubt, and for every other client, the keys are as they are typed.
//! - **What:** only the modifiers the client is told (`wl_keyboard.modifiers`) change. The keys
//!   are the keys. Before a key that stays as typed, the client is told the true modifiers. A
//!   terminal (`Categories=TerminalEmulator`) is told them always, but for C and V.
//! - **The desktop's own keys** are taken before any of this.
//! - The metadata is read on a thread of its own, once for each instance of an app: the person's
//!   disk is never read on the compositor's loop.

use std::{
    collections::HashMap,
    ffi::OsString,
    fs::File,
    io::{self, Read},
    os::unix::fs::OpenOptionsExt,
    path::{Path, PathBuf},
    sync::mpsc,
    thread,
};

use smithay::{
    input::keyboard::{Keycode, ModifiersState},
    reexports::{
        calloop::channel::{Event, channel},
        wayland_server::{Client, Resource},
    },
    utils::SERIAL_COUNTER,
};

use crate::{clients, sandbox::App, shortcut_key::ShortcutKey, state::Comp};

/// The engine whose apps have metadata that is read.
pub(crate) const FLATPAK: &str = "org.flatpak";
/// The group and the key of an app's metadata that say that it follows the choice itself.
const GROUP: &str = "X-Rouge";
const KEY: &str = "follows-shortcut-key";
/// Flatpak's metadata and desktop entries are a few KB; no larger file is taken.
const FILE_MOST: u64 = 256 * 1024;
/// The answers kept: one for each instance that ran. The oldest go first.
const KEPT: usize = 4096;

// The modifiers as xkb writes them in a mask: the same places in every keymap.
const SHIFT: u32 = 1;
const CONTROL: u32 = 1 << 2;
const COMMAND: u32 = 1 << 6;
/// The real modifiers, without the virtual ones some versions of the library add above them.
const REAL: u32 = 0xff;

// The kernel's numbers of the keys that are translated beside the letters: the digits' row,
// minus and equal, the brackets, comma, period and slash, Return and the keypad's.
const OTHERS: [u32; 19] = [2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 26, 27, 51, 52, 53, 28, 96];

/// What an app's installation says of it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Verdict {
    pub is_translated: bool,
    pub is_terminal: bool,
    /// For game mode (game.rs), whichever keys it is told.
    pub is_game: bool,
    /// For the pictures kept over a restart (restart_pictures.rs): the entry was read and
    /// is neither a web browser's nor one of security. False in any doubt.
    pub is_pictured: bool,
}

/// The modifiers a client is told with a key held.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape {
    /// As they are.
    Typed,
    /// Control where Command is.
    Control,
    /// Control and Shift where Command is: copy and paste in a terminal.
    ControlShift,
}

/// What a key asks of an app that is translated: `letter` is its Latin letter, `number` the
/// kernel's number of it.
pub fn shape(letter: Option<char>, number: u32, is_terminal: bool) -> Shape {
    if is_terminal {
        return match letter {
            Some('c' | 'v') => Shape::ControlShift,
            _ => Shape::Typed,
        };
    }
    match letter {
        Some(letter) if letter.is_ascii_lowercase() => Shape::Control,
        _ if OTHERS.contains(&number) => Shape::Control,
        _ => Shape::Typed,
    }
}

/// The mask of `typed` as it is told in `shape`. Only with Command held and no Control: with both,
/// the person typed something of their own.
pub fn mask(typed: u32, shape: Shape) -> u32 {
    if typed & COMMAND == 0 || typed & CONTROL != 0 || shape == Shape::Typed {
        return typed;
    }
    let shift = if shape == Shape::ControlShift { SHIFT } else { 0 };
    (typed & REAL & !COMMAND) | CONTROL | shift
}

#[derive(Default)]
pub struct Translate {
    /// None: nothing is read, and nobody is translated.
    ask: Option<mpsc::Sender<(String, String)>>,
    /// By an app's instance (`key_of`): what is known of it.
    known: HashMap<String, (u64, Verdict)>,
    /// The keys held that asked for another shape than the app's own.
    held: HashMap<Keycode, Shape>,
    /// What the keyboard's modifiers were at the last key.
    typed: ModifiersState,
    /// The client with the keyboard was told something else than what is typed.
    is_told: bool,
}

impl Translate {
    /// Whether the installed entry of a Flatpak app says that it is a game.
    pub fn is_game(&self, app: &App) -> bool {
        app.engine.as_deref() == Some(FLATPAK) && key_of(app).and_then(|key| self.known.get(&key)).is_some_and(|(_, said)| said.is_game)
    }

    /// Whether what its launcher file says lets an app be pictured. None: not known.
    pub fn is_kind_pictured(&self, app: &App) -> Option<bool> {
        let key = key_of(app).filter(|_| app.engine.as_deref() == Some(FLATPAK))?;
        self.known.get(&key).map(|(_, said)| said.is_pictured)
    }
}

fn key_of(app: &App) -> Option<String> {
    let id = app.id.as_deref()?;
    Some(match &app.instance {
        Some(instance) => format!("{id}/{instance}"),
        None => format!("{id}/#{}", app.context),
    })
}

/// Whether `id` may be a part of a path: what Flatpak's ids are made of.
fn is_id(id: &str) -> bool {
    !id.starts_with('.') && !id.is_empty() && id.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b'_'))
}

/// The installation that the image carries, for our apps that are Flatpaks (T515).
const IMAGE_APPS: &str = "/usr/share/rouge/flatpak/core";

/// Flatpak's installations, the image's, then the person's before the system's (as app_folders.rs has them).
pub(crate) fn installations(variable: impl Fn(&str) -> Option<OsString>) -> Vec<PathBuf> {
    let path = |name: &str| variable(name).map(PathBuf::from).filter(|p| p.is_absolute());
    let home = path("HOME");
    let persons = match path("FLATPAK_USER_DIR") {
        Some(folder) => vec![folder],
        None => {
            let data = path("XDG_DATA_HOME").or_else(|| Some(home.as_ref()?.join(".local/share")));
            [home.as_ref().map(|h| h.join("config")), data].into_iter().flatten().map(|p| p.join("flatpak")).collect()
        }
    };
    let system = path("FLATPAK_SYSTEM_DIR").unwrap_or_else(|| "/var/lib/flatpak".into());
    [IMAGE_APPS.into()].into_iter().chain(persons).chain([system]).collect()
}

/// The text of a regular file that is not too large. None: there is no file.
fn text(path: &Path) -> io::Result<Option<String>> {
    // Links are followed: Flatpak's `current` and `active` are links. A pipe is not waited for.
    let file = match File::options().read(true).custom_flags(libc::O_NONBLOCK | libc::O_NOCTTY).open(path) {
        Ok(file) => file,
        Err(e) if matches!(e.kind(), io::ErrorKind::NotFound | io::ErrorKind::NotADirectory) => return Ok(None),
        Err(e) => return Err(e),
    };
    if !file.metadata()?.is_file() {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    let mut text = String::new();
    file.take(FILE_MOST + 1).read_to_string(&mut text)?;
    if text.len() as u64 > FILE_MOST { Err(io::ErrorKind::FileTooLarge.into()) } else { Ok(Some(text)) }
}

/// The value of `key` in the group `group` of a key file.
fn value<'a>(text: &'a str, group: &str, key: &str) -> Option<&'a str> {
    let mut is_in = false;
    for line in text.lines().map(str::trim) {
        if let Some(name) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            is_in = name == group;
        } else if is_in && let Some((found, value)) = line.split_once('=')
            && found.trim_end() == key
        {
            return Some(value.trim_start());
        }
    }
    None
}

/// What the installation that has the app `id` says. Nothing is translated if none has it, or
/// what it has cannot be taken.
fn verdict(installations: &[PathBuf], id: &str) -> Verdict {
    if !is_id(id) {
        return Verdict::default();
    }
    for installation in installations {
        let active = installation.join("app").join(id).join("current/active");
        let metadata = match text(&active.join("metadata")) {
            Ok(Some(text)) => text,
            Ok(None) => continue,
            Err(_) => return Verdict::default(),
        };
        // Without its entry nothing says that it is no terminal.
        let Ok(Some(entry)) = text(&active.join(format!("export/share/applications/{id}.desktop"))) else {
            return Verdict::default();
        };
        let categories = value(&entry, "Desktop Entry", "Categories").unwrap_or_default();
        let is_in = |category| categories.split(';').any(|c| c == category);
        let is_translated = value(&metadata, GROUP, KEY) != Some("true");
        let types = value(&entry, "Desktop Entry", "MimeType").unwrap_or_default();
        let is_pictured = crate::restart_pictures::is_kind_pictured(categories, types);
        return Verdict { is_translated, is_terminal: is_translated && is_in("TerminalEmulator"), is_game: is_in("Game"), is_pictured };
    }
    Verdict::default()
}

/// Starts the thread that reads what is installed.
pub fn start(state: &mut Comp) -> io::Result<()> {
    let folders = installations(|name| std::env::var_os(name));
    let (ask, asked) = mpsc::channel::<(String, String)>();
    let (tell, told) = channel();
    state
        .handle
        .insert_source(told, |event, _, state| {
            if let Event::Msg((key, said)) = event {
                state.translate_learned(key, said);
            }
        })
        .map_err(|e| io::Error::other(e.to_string()))?;
    thread::Builder::new().name("translate".into()).spawn(move || {
        for (key, id) in asked {
            if tell.send((key, verdict(&folders, &id))).is_err() {
                return;
            }
        }
    })?;
    state.translate.ask = Some(ask);
    Ok(())
}

impl Comp {
    /// A sandbox was taken: what its app is, is asked, once for each instance of it.
    pub fn translate_ask(&mut self, app: &App) {
        if app.engine.as_deref() != Some(FLATPAK) {
            return;
        }
        let (Some(key), Some(id)) = (key_of(app), &app.id) else { return };
        if !self.translate.known.contains_key(&key)
            && let Some(ask) = &self.translate.ask
        {
            let _ = ask.send((key, id.clone()));
        }
    }

    fn translate_learned(&mut self, key: String, said: Verdict) {
        let known = &mut self.translate.known;
        if known.len() >= KEPT {
            let oldest = known.iter().min_by_key(|(_, (n, _))| *n).map(|(k, _)| k.clone());
            oldest.and_then(|k| known.remove(&k));
        }
        let n = known.values().map(|(n, _)| *n + 1).max().unwrap_or(0);
        // The answer of an instance stays: an app updated while it runs is as it was.
        known.entry(key).or_insert((n, said));
        self.translate_sync();
        // (Its window may be in front and full screen by now.)
        self.keep_awake_look();
    }

    /// What is known of `client`, if it is translated now.
    fn translated(&self, client: &Client) -> Option<Verdict> {
        if self.shortcut_key != ShortcutKey::Command || self.keys_are_taken() {
            return None;
        }
        let app = clients::app_of(client).filter(|app| app.engine.as_deref() == Some(FLATPAK))?;
        let (_, said) = self.translate.known.get(&key_of(app)?)?;
        said.is_translated.then_some(*said)
    }

    /// Tells `client`'s keyboards the modifiers typed, in `shape`.
    fn translate_tell(&mut self, client: &Client, shape: Shape) {
        let typed = self.translate.typed.serialized;
        let Some(keyboard) = self.seat.get_keyboard() else { return };
        let depressed = mask(typed.depressed, shape);
        let latched = mask(typed.latched, shape);
        let is_told = depressed != typed.depressed || latched != typed.latched;
        if !is_told && !self.translate.is_told {
            return;
        }
        let serial = SERIAL_COUNTER.next_serial().into();
        for kbd in keyboard.client_keyboards(client) {
            kbd.modifiers(serial, depressed, latched, typed.locked, typed.layout_effective);
        }
        self.translate.is_told = is_told;
    }

    /// The shape for `client` with the keys that are held.
    fn translate_shape(&self, said: Verdict) -> Shape {
        let held = &self.translate.held;
        let all = |shape| held.values().any(|s| *s == shape);
        if all(Shape::Typed) {
            Shape::Typed
        } else if all(Shape::ControlShift) {
            Shape::ControlShift
        } else if said.is_terminal {
            Shape::Typed
        } else {
            Shape::Control
        }
    }

    /// Before a key that goes to `client` is sent: the modifiers it is to be read with.
    pub fn translate_key(&mut self, client: &Client, code: Keycode, letter: Option<char>, typed: ModifiersState) {
        self.translate.typed = typed;
        let Some(said) = self.translated(client) else { return };
        if !typed.logo {
            return;
        }
        let number = code.raw().saturating_sub(8);
        let shape = shape(letter, number, said.is_terminal);
        let own = if said.is_terminal { Shape::Typed } else { Shape::Control };
        if shape != own || shape == Shape::Typed {
            self.translate.held.insert(code, shape);
        }
        let shape = self.translate_shape(said);
        self.translate_tell(client, shape);
    }

    /// After a key, or a change of what decides: the client with the keyboard is told anew.
    pub fn translate_sync(&mut self) {
        let Some(keyboard) = self.seat.get_keyboard() else { return };
        self.translate.typed = keyboard.modifier_state();
        let pressed = keyboard.pressed_keys();
        self.translate.held.retain(|code, _| pressed.contains(code));
        let focus = keyboard.current_focus().and_then(|f| f.client());
        if let Some(client) = focus {
            self.translate_to(&client);
        }
    }

    fn translate_to(&mut self, client: &Client) {
        let shape = self.translated(client).map_or(Shape::Typed, |said| self.translate_shape(said));
        self.translate_tell(client, shape);
    }

    /// The keyboard went to `client`, which was told what is typed. (Called with the keyboard's
    /// own lock held: it is not asked here.)
    pub fn translate_focus(&mut self, client: Option<&Client>) {
        self.translate.is_told = false;
        self.translate.held.clear();
        if let Some(client) = client {
            self.translate_to(client);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn letters_digits_and_a_few_signs_are_translated_and_no_other_key() {
        // The kernel's numbers: A, 1, comma, Return; Tab, grave, space, left, Backspace, F1, Escape.
        for (letter, number) in [(Some('a'), 30), (None, 2), (None, 51), (None, 28)] {
            assert_eq!(shape(letter, number, false), Shape::Control, "{number}");
        }
        for number in [15, 41, 57, 105, 14, 59, 1, 111, 102] {
            assert_eq!(shape(None, number, false), Shape::Typed, "{number}");
        }
        assert_eq!(shape(Some('c'), 46, true), Shape::ControlShift);
        assert_eq!(shape(Some('v'), 47, true), Shape::ControlShift);
        for letter in ['x', 'a', 'd', 'z'] {
            assert_eq!(shape(Some(letter), 30, true), Shape::Typed, "{letter}");
        }
        assert_eq!(shape(None, 2, true), Shape::Typed);
    }

    #[test]
    fn command_alone_becomes_control() {
        assert_eq!(mask(COMMAND, Shape::Control), CONTROL);
        assert_eq!(mask(COMMAND | SHIFT | 8, Shape::Control), CONTROL | SHIFT | 8);
        assert_eq!(mask(COMMAND, Shape::ControlShift), CONTROL | SHIFT);
        assert_eq!(mask(COMMAND | 1 << 26, Shape::Control), CONTROL, "a virtual one that says Command goes too");
        assert_eq!(mask(COMMAND, Shape::Typed), COMMAND);
        assert_eq!(mask(COMMAND | CONTROL, Shape::Control), COMMAND | CONTROL);
        assert_eq!(mask(CONTROL | SHIFT, Shape::Control), CONTROL | SHIFT);
        assert_eq!(mask(0, Shape::Control), 0);
    }

    #[test]
    fn the_images_installation_is_read_first() {
        let set = |name: &str| match name {
            "FLATPAK_USER_DIR" => Some("/person".into()),
            "FLATPAK_SYSTEM_DIR" => Some("/computer".into()),
            _ => None,
        };
        assert_eq!(installations(set), ["/usr/share/rouge/flatpak/core", "/person", "/computer"].map(PathBuf::from));
    }

    #[test]
    fn only_a_read_app_without_the_flag_is_translated() {
        let root = std::env::temp_dir().join(format!("rouge-translate-{}", std::process::id()));
        let [person, system] = ["person", "system"].map(|name| root.join(name));
        let put = |installation: &Path, id: &str, name: &str, text: &str| {
            let at = installation.join("app").join(id).join("current/active").join(name);
            std::fs::create_dir_all(at.parent().unwrap()).unwrap();
            std::fs::write(at, text).unwrap();
        };
        let app = |installation: &Path, id: &str, metadata: &str, categories: &str| {
            put(installation, id, "metadata", metadata);
            put(installation, id, &format!("export/share/applications/{id}.desktop"), &format!("[Desktop Entry]\nCategories={categories}\n"));
        };
        app(&system, "org.a.Plain", "[Application]\nname=org.a.Plain\n", "Utility;");
        app(&system, "org.a.Follows", "[Application]\n[X-Rouge]\nfollows-shortcut-key=true\n", "Utility;");
        app(&system, "org.a.Other", "[Application]\nfollows-shortcut-key=true\n[X-Rouge]\nfollows-shortcut-key=false\n", "");
        app(&system, "org.a.Terminal", "[Application]\n", "System;TerminalEmulator;");
        app(&system, "org.a.Game", "[Application]\n", "Game;ArcadeGame;");
        app(&system, "org.a.GameFollows", "[X-Rouge]\nfollows-shortcut-key=true\n", "Emulator;Game;");
        app(&system, "org.a.GameTool", "[Application]\n", "Development;GameTool;");
        put(&system, "org.a.NoEntry", "metadata", "[Application]\n");
        app(&system, "org.a.Huge", &"#\n".repeat(200_000), "");
        // The person's installation comes first.
        app(&person, "org.a.Twice", "[X-Rouge]\nfollows-shortcut-key=true\n", "");
        app(&system, "org.a.Twice", "[Application]\n", "");
        let folders = [person, system];
        // (A web browser has no kept picture, nor one whose entry was not read.)
        app(&system, "org.a.Web", "[Application]\n", "Network;WebBrowser;");
        let read = Verdict { is_pictured: true, ..Verdict::default() };
        let translated = Verdict { is_translated: true, ..read };
        for (id, want) in [
            ("org.a.Plain", translated),
            ("org.a.Follows", read),
            ("org.a.Web", Verdict { is_pictured: false, ..translated }),
            ("org.a.Other", translated),
            ("org.a.Terminal", Verdict { is_terminal: true, ..translated }),
            ("org.a.Game", Verdict { is_game: true, ..translated }),
            ("org.a.GameFollows", Verdict { is_game: true, ..read }),
            ("org.a.GameTool", translated),
            ("org.a.NoEntry", Verdict::default()),
            ("org.a.Huge", Verdict::default()),
            ("org.a.Twice", read),
            ("org.a.Absent", Verdict::default()),
            ("../system/app/org.a.Plain", Verdict::default()),
            ("..", Verdict::default()),
        ] {
            assert_eq!(verdict(&folders, id), want, "{id}");
        }
        std::fs::remove_dir_all(&root).unwrap();
    }
}
