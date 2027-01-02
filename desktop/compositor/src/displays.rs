//! The screens there are and their sizes, as the desktop's settings are told them (T3209):
//! `$XDG_RUNTIME_DIR/rouge-compositor/displays.json`, which the system helper reads
//! (desktop/system, `display.settings`).
//!
//! ```json
//! {"screens": [{"id": "0a1b2c3d4e5f6071", "name": "Screen", "isBuiltIn": true,
//!   "sizes": [{"width": 1280, "height": 800}, {"width": 1440, "height": 900}],
//!   "default": {"width": 1440, "height": 900}, "now": {"width": 1440, "height": 900},
//!   "chosen": {"width": 1680, "height": 1050}, "problem": "failed"}]}
//! ```
//!
//! - **A screen** is each that is lit, the main one first.
//! - **`id`** is the monitor's, not the plug's: made from its maker, model and serial number, which
//!   are not themselves in the file. Two that say the same (no serial number) share what is chosen:
//!   the second's id ends in `-2`.
//! - **`sizes`** are those offered (sizes.rs), in points; none where there is one alone.
//! - **`answers`**, beside `screens`: what came of the last sizes asked (wish.rs).
//! - **`now`** is what the screen is at. **`chosen`** is what the person chose
//!   (screen_size.rs), left out where nothing is; `problem` says why `now` is not that:
//!   `too_large` (it cannot be composed on this card), `not_offered` or `failed`.
//! - **Written** whole and then named, when something in it changes, into a folder of the
//!   session's own (in memory, so the loop does not wait for a disk). No file, and nothing is
//!   known: a compositor without this never writes it.

use std::{
    fs::File,
    io::{self, Write},
    path::{Path, PathBuf},
};

use serde::Serialize;

use crate::{
    places::Screen,
    scale::{Defaults, Panel},
    screens::{SCREENS_MAX, ScreenId},
    state::Comp,
};

const NAME: &str = "displays.json";

/// Which monitor it is, for what is kept for it and what Settings is told.
#[derive(Clone, Debug, PartialEq)]
pub struct Identity {
    /// Opaque: 16 lower-case hex digits.
    pub id: String,
    /// What the monitor calls itself.
    pub name: Option<String>,
}

/// (FNV-1a: it must be the same in every build.)
fn hash(text: &str) -> u64 {
    text.bytes().fold(0xcbf2_9ce4_8422_2325, |h, b| (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3))
}

pub fn identity(screen: &Screen, panel: &Panel) -> Identity {
    let Screen { maker, model, serial, .. } = screen;
    // (A monitor that says nothing is told by what is left: two alike share.)
    let said = if !(maker.is_empty() && model.is_empty() && serial.is_empty()) {
        format!("{maker}\0{model}\0{serial}")
    } else if panel.internal {
        "built-in".into()
    } else {
        format!("\0{:?}", panel.mm)
    };
    // (A monitor with no name has its product's number for a model: no name for a person.)
    let is_number = model.len() == 4 && model.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'));
    Identity { id: format!("{:016x}", hash(&said)), name: Some(model.clone()).filter(|m| !m.is_empty() && !is_number) }
}

#[derive(Serialize)]
struct Size {
    width: i32,
    height: i32,
}

impl From<(i32, i32)> for Size {
    fn from((width, height): (i32, i32)) -> Size {
        Size { width, height }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Display {
    id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    name: Option<String>,
    is_built_in: bool,
    sizes: Vec<Size>,
    default: Size,
    now: Size,
    #[serde(skip_serializing_if = "Option::is_none")]
    chosen: Option<Size>,
    #[serde(skip_serializing_if = "Option::is_none")]
    problem: Option<&'static str>,
}

/// What of a screen changes what is told of it.
#[derive(Clone, Copy, PartialEq)]
struct Mark {
    screen: ScreenId,
    pixels: Option<(i32, i32)>,
    now: (i32, i32),
    asked: Option<(i32, i32)>,
    is_dark: bool,
}

#[derive(Default)]
pub struct Published {
    /// None: nothing is published.
    file: Option<PathBuf>,
    marks: [Option<Mark>; SCREENS_MAX],
    /// The count of what is chosen that was told last (screen_size.rs).
    choices: u64,
}

fn write(file: &Path, text: &str) -> io::Result<()> {
    let new = file.with_file_name(format!(".{NAME}.new"));
    let _ = std::fs::remove_file(&new);
    let written = File::create_new(&new).and_then(|mut to| writeln!(to, "{text}"));
    written.and_then(|()| std::fs::rename(&new, file)).inspect_err(|_| _ = std::fs::remove_file(&new))
}

impl Comp {
    /// From now on the screens are told in `runtime`. What an earlier run left is taken away.
    pub fn publish_displays(&mut self, runtime: &Path) -> Result<(), String> {
        // SAFETY: it cannot fail.
        let file = crate::record::own(runtime, unsafe { libc::getuid() })?.join(NAME);
        let _ = std::fs::remove_file(&file);
        let wish = file.with_file_name(crate::wish::NAME);
        let _ = std::fs::remove_file(&wish);
        if let Some(folder) = file.parent()
            && let Err(e) = crate::wish::follow(self, folder)
        {
            tracing::warn!("no size can be tried: {e}");
        }
        self.displays.file = Some(file);
        Ok(())
    }

    /// The screens that are told, each with its id: the lit ones, the main one first.
    pub fn listed_screens(&self) -> Vec<(ScreenId, String)> {
        let mut list: Vec<(ScreenId, String)> = Vec::new();
        // How many of each monitor there are so far.
        let mut seen: Vec<&str> = Vec::new();
        for screen in self.screens.ids().filter(|s| !self.screens[*s].is_dark) {
            let Some(d) = self.screens[screen].output.user_data().get::<Defaults>() else { continue };
            seen.push(&d.monitor.id);
            let n = seen.iter().filter(|id| **id == d.monitor.id).count();
            list.push((screen, if n == 1 { d.monitor.id.clone() } else { format!("{}-{n}", d.monitor.id) }));
        }
        list
    }

    /// Writes the screens anew where something of them has changed.
    pub fn displays_turn(&mut self) {
        if self.displays.file.is_none() {
            return;
        }
        let mut marks = [None; SCREENS_MAX];
        for (to, screen) in marks.iter_mut().zip(self.screens.ids()) {
            let output = &self.screens[screen].output;
            let now = self.exact_size(screen).unwrap_or_else(|| self.output_rect(screen).size.into());
            *to = Some(Mark { screen, pixels: crate::scale::mode_px(output), now, asked: self.asked_size(screen), is_dark: self.screens[screen].is_dark });
        }
        let choices = self.screen_sizes.count();
        if marks == self.displays.marks && choices == self.displays.choices {
            return;
        }
        (self.displays.marks, self.displays.choices) = (marks, choices);
        let mut list: Vec<Display> = Vec::new();
        for (screen, id) in self.listed_screens() {
            let Some(d) = self.screens[screen].output.user_data().get::<Defaults>() else { continue };
            let Some((default, offered)) = self.offered_sizes(screen) else { continue };
            let Some(mark) = marks.into_iter().flatten().find(|m| m.screen == screen) else { continue };
            let chosen = self.chosen_size(screen);
            list.push(Display {
                id,
                name: d.monitor.name.clone(),
                is_built_in: d.panel.internal,
                sizes: if offered.len() < 2 { Vec::new() } else { offered.iter().map(|o| o.size.into()).collect() },
                default: default.into(),
                now: mark.now.into(),
                chosen: chosen.map(Size::from),
                problem: chosen.and_then(|c| self.size_problem(screen, c)),
            });
        }
        let Some(file) = &self.displays.file else { return };
        if let Ok(text) = serde_json::to_string(&serde_json::json!({ "screens": list, "answers": self.screen_sizes.wishes.answers }))
            && let Err(e) = write(file, &text)
        {
            tracing::warn!("{NAME} is not written: {e}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn monitor(maker: &str, model: &str, serial: &str, connector: &str) -> Screen {
        Screen { connector: connector.into(), maker: maker.into(), model: model.into(), serial: serial.into() }
    }

    #[test]
    fn a_monitor_is_known_by_what_it_says_and_not_by_its_plug() {
        let panel = Panel { px: (3840, 2160), mm: Some((600, 340)), internal: false };
        let id = |screen: &Screen| identity(screen, &panel).id;
        let first = monitor("DEL", "DELL U2720Q", "ABC123", "DP-1");
        assert_eq!(id(&first), id(&monitor("DEL", "DELL U2720Q", "ABC123", "HDMI-A-1")));
        assert_ne!(id(&first), id(&monitor("DEL", "DELL U2720Q", "ABC124", "DP-1")));
        // (The same in every build: what is kept is found again.)
        assert_eq!(id(&first), format!("{:016x}", hash("DEL\0DELL U2720Q\0ABC123")));
        assert!(!id(&first).contains("ABC123") && id(&first).len() == 16);
        // Nothing said: a built-in screen is one of its own, and others go by their size.
        let nothing = monitor("", "", "", "eDP-1");
        let built_in = identity(&nothing, &Panel { internal: true, ..panel }).id;
        assert_ne!(built_in, id(&nothing));
        assert_ne!(id(&nothing), identity(&nothing, &Panel { mm: Some((700, 390)), ..panel }).id);
    }

    #[test]
    fn a_name_is_the_monitors_and_no_number() {
        let panel = Panel { px: (1920, 1080), mm: None, internal: true };
        let name = |model: &str| identity(&monitor("APP", model, "", "eDP-1"), &panel).name;
        assert_eq!(name("Color LCD").as_deref(), Some("Color LCD"));
        assert_eq!((name("a050"), name("")), (None, None));
    }
}
