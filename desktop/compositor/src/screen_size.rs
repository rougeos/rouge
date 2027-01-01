//! The exact size in points asked of a screen (scale.rs, T2901), kept for the next start:
//! `~/config/desktop/screen-size.json`, the size under each output's name,
//! `{"eDP-1": [1440, 900]}`.
//!
//! - **Kept** while the screen is at it. A scale asked, or the exact way, takes it out: the next
//!   start is then as it always was.
//! - **Read once**, before the loop runs, so that the first frame is at it. `--scale` at the start
//!   goes before it. A screen that it cannot be of (another panel) keeps its default, and the log
//!   says why.
//! - **A compositor without this** never looks for the file, and starts at its default.
//! - **Written** by a thread of its own, whole and then named: the person's disk is never waited
//!   for on the compositor's loop.

use std::{
    collections::BTreeMap,
    ffi::OsString,
    fs::File,
    io::{self, Write},
    path::{Path, PathBuf},
    sync::mpsc,
    thread,
};

use crate::{scale::Way, screens::ScreenId, state::Comp};

const NAME: &str = "screen-size.json";

#[derive(Default)]
pub struct Kept {
    sizes: BTreeMap<String, (i32, i32)>,
    /// Whether what was kept is applied: not where a scale was asked at the start.
    is_applied: bool,
    write: Option<mpsc::Sender<String>>,
}

fn read(folder: &Path) -> BTreeMap<String, (i32, i32)> {
    match crate::shortcut_key::object(&folder.join(NAME)) {
        Ok(said) => said.into_iter().flatten().filter_map(|(name, size)| Some((name, serde_json::from_value(size).ok()?))).collect(),
        Err(()) => {
            tracing::warn!("{NAME} cannot be taken: no size is kept");
            BTreeMap::new()
        }
    }
}

fn write(folder: &Path, text: &str) -> io::Result<()> {
    // (`~/config` is the base system's to make.)
    match std::fs::create_dir(folder) {
        Err(e) if e.kind() != io::ErrorKind::AlreadyExists => return Err(e),
        _ => {}
    }
    let new = folder.join(format!(".{NAME}.new"));
    let _ = std::fs::remove_file(&new);
    let written = File::create_new(&new).and_then(|mut to| {
        writeln!(to, "{text}")?;
        to.sync_all()
    });
    written.and_then(|()| std::fs::rename(&new, folder.join(NAME))).inspect_err(|_| _ = std::fs::remove_file(&new))
}

/// Reads what is kept, and gives the main screen its own if `is_applied`. `folder`: instead of
/// the person's (the check's).
pub fn start(state: &mut Comp, folder: Option<OsString>, is_applied: bool) {
    let Some(folder) = folder.map(PathBuf::from).or_else(|| Some(PathBuf::from(std::env::var_os("HOME")?).join("config/desktop"))) else {
        return;
    };
    let (tell, told) = mpsc::channel::<String>();
    state.screen_sizes = Kept { sizes: read(&folder), is_applied, write: Some(tell) };
    let writer = thread::Builder::new().name("screen-size".into()).spawn(move || {
        for text in told {
            if let Err(e) = write(&folder, &text) {
                tracing::warn!("{NAME} is not written: {e}");
            }
        }
    });
    if let Err(e) = writer {
        tracing::warn!("{NAME} will not be written: {e}");
    }
    state.apply_kept_size(state.main_screen());
}

impl Comp {
    /// A screen that comes is made the size kept for it, if one is.
    pub fn apply_kept_size(&mut self, screen: ScreenId) {
        if !self.screen_sizes.is_applied {
            return;
        }
        let name = self.screens[screen].output.name();
        let Some(&size) = self.screen_sizes.sizes.get(&name) else { return };
        match self.set_size(screen, size, Some(Way::Shrink)) {
            Ok(_) => tracing::info!("{name}: the kept size, {}x{} points", size.0, size.1),
            Err(e) => tracing::warn!("{name}: the kept size is not taken: {e}"),
        }
    }

    /// After the screen's scale or way was asked: its exact size is kept while it is at it.
    pub fn keep_size(&mut self, screen: ScreenId) {
        let name = self.screens[screen].output.name();
        let is_changed = match self.exact_size(screen) {
            Some(size) => self.screen_sizes.sizes.insert(name, size) != Some(size),
            None => self.screen_sizes.sizes.remove(&name).is_some(),
        };
        if is_changed
            && let Some(write) = &self.screen_sizes.write
            && let Ok(text) = serde_json::to_string(&self.screen_sizes.sizes)
        {
            let _ = write.send(text);
        }
    }
}
