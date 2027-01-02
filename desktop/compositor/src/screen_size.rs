//! The exact size in points asked of a screen (scale.rs, T2901), kept for the next start:
//! `~/config/desktop/screen-size.json`, the size under each output's name,
//! `{"eDP-1": [1440, 900]}`.
//!
//! - **Kept** while the screen is at it. A scale asked, or the exact way, takes it out: the next
//!   start is then as it always was. The screen's default size (sizes.rs) is not kept: a person
//!   who goes back to it has chosen nothing.
//! - **Read once**, before the loop runs, so that the first frame is at it. `--scale` at the start
//!   goes before it. A screen that it cannot be of (another panel) keeps its default, and the log
//!   says why.
//! - **With none kept** a screen that has a default size is made that (D285), in every account and
//!   at the sign-in window, which keeps nothing: not where `--scale` or `--scale-way exact` is
//!   given. Where the shrink way cannot draw it, the screen stays at its default scale.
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
    /// Whether a screen's default size is: nor where the exact way was.
    is_default_applied: bool,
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

/// What was asked at the start.
#[derive(Clone, Copy)]
pub struct Asked {
    pub is_scale: bool,
    pub is_exact: bool,
    /// The sign-in window: nothing of a person's is read or written.
    pub is_greeter: bool,
}

/// Reads what is kept, and gives the main screen its size: the one kept, or else its default one.
/// `folder`: instead of the person's (the check's).
pub fn start(state: &mut Comp, folder: Option<OsString>, asked: Asked) {
    let folder = folder.map(PathBuf::from).or_else(|| Some(PathBuf::from(std::env::var_os("HOME")?).join("config/desktop")));
    let mut kept = Kept { is_applied: !asked.is_scale, is_default_applied: !asked.is_scale && !asked.is_exact, ..Kept::default() };
    if let Some(folder) = folder.filter(|_| !asked.is_greeter) {
        let (tell, told) = mpsc::channel::<String>();
        kept.sizes = read(&folder);
        kept.write = Some(tell);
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
    }
    state.screen_sizes = kept;
    state.apply_chosen_size(state.main_screen());
}

impl Comp {
    /// The size that the screen starts at with nothing chosen, if it is not its scale's and the
    /// shrink way can draw it.
    pub fn default_size(&self, screen: ScreenId) -> Option<(i32, i32)> {
        let output = &self.screens[screen].output;
        let size = output.user_data().get::<crate::scale::Defaults>()?.size?;
        let max = i64::from(self.max_texture).min(crate::scale::SHRINK_MAX_SIDE);
        crate::scale::sized_plan(crate::scale::mode_px(output)?, size, max).map(|_| size)
    }

    /// A screen that comes is made the size kept for it, if one is, or else its default size.
    pub fn apply_chosen_size(&mut self, screen: ScreenId) {
        if !self.screen_sizes.is_applied {
            return;
        }
        let name = self.screens[screen].output.name();
        if let Some(&size) = self.screen_sizes.sizes.get(&name) {
            match self.set_size(screen, size, Some(Way::Shrink)) {
                Ok(_) => {
                    tracing::info!("{name}: the kept size, {}x{} points", size.0, size.1);
                    return;
                }
                Err(e) => tracing::warn!("{name}: the kept size is not taken: {e}"),
            }
        }
        if let Some(size) = self.default_size(screen).filter(|_| self.screen_sizes.is_default_applied) {
            match self.set_size(screen, size, Some(Way::Shrink)) {
                Ok(_) => tracing::info!("{name}: the default size, {}x{} points", size.0, size.1),
                Err(e) => tracing::warn!("{name}: the default size is not taken: {e}"),
            }
        }
    }

    /// After the screen's scale or way was asked: its exact size is kept while it is at it, unless
    /// it is the default one.
    pub fn keep_size(&mut self, screen: ScreenId) {
        let name = self.screens[screen].output.name();
        let default = self.default_size(screen);
        let is_changed = match self.exact_size(screen).filter(|s| Some(*s) != default) {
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
