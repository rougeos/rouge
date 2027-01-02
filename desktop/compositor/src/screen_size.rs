//! The size in points that the person has chosen for a screen (D285, T3209):
//! `~/config/desktop/screen-size.json`, by the monitor's id (displays.rs),
//! `{"0a1b2c3d4e5f6071": [1440, 900]}`.
//!
//! - **Written** by the system helper alone, for Settings (desktop/system, `display.settings`). We
//!   only read it. It is not `screen.json`, which has the time until the screen locks
//!   (`screen.settings`).
//! - **Read** once before the loop runs, so that the first frame is at it, and again at each change:
//!   a screen whose choice changed takes it at once, and one whose choice is taken away goes back
//!   to its default. `--scale` at the start goes before what is there then.
//! - **While running** a change is on trial, and a size that fails leaves the screen as it is
//!   (wish.rs).
//! - **Taken** only where the screen is offered that size now (sizes.rs). Anything else: at a
//!   screen's start the default, later what it is at; the file stays as it is.
//! - **By connector** is how it was kept before (`{"eDP-1": [1440, 900]}`): that is read for a
//!   built-in screen that has nothing under its id. The helper takes it out at the next choice.
//! - **With none kept** a screen that has a default size is made that (D285), in every account and
//!   at the sign-in window, which reads nothing: not where `--scale` or `--scale-way exact` is
//!   given. Where the shrink way cannot draw it, the screen stays at its default scale.

use std::{collections::BTreeMap, ffi::OsString, path::Path, path::PathBuf, thread, time::Duration};

use smithay::reexports::calloop::channel::{Event, channel};

use crate::{
    scale::{Defaults, Panel, Way},
    screens::ScreenId,
    sizes::Offered,
    state::Comp,
};

const NAME: &str = "screen-size.json";

type Sizes = BTreeMap<String, (i32, i32)>;

#[derive(Default)]
pub struct Kept {
    sizes: Sizes,
    /// Whether what was kept is applied at a screen's start: not where a scale was asked then.
    is_applied: bool,
    /// Whether a screen's default size is: nor where the exact way was.
    is_default_applied: bool,
    /// The way asked at the start: a default that is a scale is drawn that way again.
    way: Way,
    /// What was last acted on for each screen, so that only a change of its choice moves it.
    acted: Vec<(ScreenId, Option<(i32, i32)>)>,
    /// The screens that would not take their choice.
    failed: Vec<ScreenId>,
    /// The sizes tried before they are kept (wish.rs).
    pub wishes: crate::wish::Wishes,
    /// Goes up as `sizes`, `failed` or the answers change (displays.rs).
    count: u64,
}

impl Kept {
    pub fn count(&self) -> u64 {
        self.count
    }

    pub fn count_up(&mut self) {
        self.count += 1;
    }

    /// Not where the way asked at the start has no size by default.
    pub fn default_size_applies(&self) -> bool {
        self.is_default_applied
    }

    /// The way asked at the start.
    pub fn way(&self) -> Way {
        self.way
    }

    pub fn clear_failed(&mut self, screen: ScreenId) {
        self.failed.retain(|s| *s != screen);
        self.count += 1;
    }

    pub fn set_failed(&mut self, screen: ScreenId) {
        self.clear_failed(screen);
        self.failed.push(screen);
    }

    fn note(&mut self, screen: ScreenId, choice: Option<(i32, i32)>) {
        self.forget(screen);
        self.acted.push((screen, choice));
    }

    /// A screen is gone, or is to be looked at anew.
    pub fn forget(&mut self, screen: ScreenId) {
        self.acted.retain(|(s, _)| *s != screen);
        self.failed.retain(|s| *s != screen);
        self.count += 1;
    }
}

/// What `file` says; none of it where there is no file. None: it cannot be taken, and what was
/// understood before stays.
fn read(file: &Path) -> Option<Sizes> {
    let said = crate::shortcut_key::object(file).ok()?;
    Some(said.into_iter().flatten().filter_map(|(name, size)| Some((name, serde_json::from_value(size).ok()?))).collect())
}

/// The choice for a monitor of `id`, plugged in at `connector`.
fn choice(sizes: &Sizes, id: &str, connector: &str, is_built_in: bool) -> Option<(i32, i32)> {
    sizes.get(id).or_else(|| sizes.get(connector).filter(|_| is_built_in)).copied()
}

/// Why a size is not one a screen of `px` pixels is offered: one that it could be, but is too
/// large to be composed here, or any other.
fn why_not_offered(px: (i32, i32), size: (i32, i32), max_side: i64) -> &'static str {
    let (w, h) = (i64::from(px.0), i64::from(px.1));
    let is_of_the_screen = w * i64::from(size.1) == h * i64::from(size.0) && size.0 > 0 && size.0 <= px.0;
    if is_of_the_screen && crate::scale::sized_plan(px, size, max_side).is_none() { "too_large" } else { "not_offered" }
}

/// What was asked at the start.
#[derive(Clone, Copy)]
pub struct Asked {
    pub is_scale: bool,
    pub way: Option<Way>,
    /// The sign-in window: nothing of a person's is read.
    pub is_greeter: bool,
}

/// Reads what is kept, gives the main screen its size (the one kept, or else its default one), and
/// follows the file from then on. `folder`: instead of the person's (the check's).
pub fn start(state: &mut Comp, folder: Option<OsString>, asked: Asked) {
    let folder = folder.map(PathBuf::from).or_else(|| Some(PathBuf::from(std::env::var_os("HOME")?).join("config/desktop")));
    let is_default_applied = !asked.is_scale && asked.way != Some(Way::Exact);
    let way = asked.way.unwrap_or_default();
    state.screen_sizes = Kept { is_applied: !asked.is_scale, is_default_applied, way, ..Kept::default() };
    let folder = folder.filter(|_| !asked.is_greeter);
    if let Some(folder) = &folder {
        match read(&folder.join(NAME)) {
            Some(sizes) => state.screen_sizes.sizes = sizes,
            None => tracing::warn!("{NAME} cannot be taken: no size is kept"),
        }
    }
    state.apply_chosen_size(state.main_screen());
    if let Some(folder) = folder
        && let Err(e) = follow(state, folder)
    {
        tracing::warn!("{NAME} is not followed: a size chosen is there at the next start: {e}");
    }
}

fn follow(state: &mut Comp, folder: PathBuf) -> std::io::Result<()> {
    let (tell, told) = channel::<Sizes>();
    state
        .handle
        .insert_source(told, |event, _, state| {
            if let Event::Msg(sizes) = event {
                state.sizes_chosen(sizes);
            }
        })
        .map_err(|e| std::io::Error::other(e.to_string()))?;
    thread::Builder::new().name("screen-size".into()).spawn(move || crate::shortcut_key::follow(&folder, NAME, Duration::ZERO, &tell, read))?;
    Ok(())
}

impl Comp {
    /// The size that the screen starts at with nothing chosen, if it is not its scale's and the
    /// shrink way can draw it.
    pub fn default_size(&self, screen: ScreenId) -> Option<(i32, i32)> {
        let output = &self.screens[screen].output;
        let size = output.user_data().get::<Defaults>()?.size?;
        let max = i64::from(self.max_texture).min(crate::scale::SHRINK_MAX_SIDE);
        crate::scale::sized_plan(crate::scale::mode_px(output)?, size, max).map(|_| size)
    }

    /// The screen's default in points, and the sizes it is offered (sizes.rs).
    pub fn offered_sizes(&self, screen: ScreenId) -> Option<((i32, i32), Vec<Offered>)> {
        let output = &self.screens[screen].output;
        let d = output.user_data().get::<Defaults>()?;
        let px = output.current_mode().map(|m| (m.size.w, m.size.h))?;
        let of_scale = ((f64::from(px.0) / d.default).ceil() as i32, (f64::from(px.1) / d.default).ceil() as i32);
        let default = self.default_size(screen).unwrap_or(of_scale);
        let max = i64::from(self.max_texture).min(crate::scale::SHRINK_MAX_SIDE);
        Some((default, crate::sizes::offered(&Panel { px, ..d.panel }, default, max)))
    }

    /// What the person chose for the monitor of this screen.
    pub fn chosen_size(&self, screen: ScreenId) -> Option<(i32, i32)> {
        let output = &self.screens[screen].output;
        let d = output.user_data().get::<Defaults>()?;
        choice(&self.screen_sizes.sizes, &d.monitor.id, &output.name(), d.panel.internal)
    }

    fn is_offered(&self, screen: ScreenId, size: (i32, i32)) -> bool {
        self.offered_sizes(screen).is_some_and(|(_, sizes)| sizes.iter().any(|o| o.size == size))
    }

    /// Why the screen is not at the size chosen for it.
    pub fn size_problem(&self, screen: ScreenId, chosen: (i32, i32)) -> Option<&'static str> {
        let now = self.exact_size(screen).unwrap_or_else(|| self.output_rect(screen).size.into());
        if now == chosen {
            return None;
        }
        if let Some(why) = self.why_not_offered(screen, chosen) {
            return Some(why);
        }
        // Asked of the screen and not what it is at: the picture could not be made. (One asked of
        // another way at the start is no fault.)
        let is_failed = self.screen_sizes.failed.contains(&screen) || self.asked_size(screen) == Some(chosen);
        is_failed.then_some("failed")
    }

    /// Makes the screen the size chosen. Not where it is not offered, or cannot be taken.
    fn take_size(&mut self, screen: ScreenId, size: (i32, i32)) -> bool {
        let name = self.screens[screen].output.name();
        if !self.is_offered(screen, size) {
            tracing::warn!("{name}: the chosen size {}x{} is not offered for this screen", size.0, size.1);
            return false;
        }
        match self.set_size(screen, size, Some(Way::Shrink)) {
            Ok(_) => {
                tracing::info!("{name}: the chosen size, {}x{} points", size.0, size.1);
                true
            }
            Err(e) => {
                tracing::warn!("{name}: the chosen size is not taken: {e}");
                self.screen_sizes.failed.push(screen);
                self.screen_sizes.count += 1;
                false
            }
        }
    }

    fn take_default_size(&mut self, screen: ScreenId) -> bool {
        let Some(size) = self.default_size(screen) else { return false };
        let name = self.screens[screen].output.name();
        match self.set_size(screen, size, Some(Way::Shrink)) {
            Ok(_) => {
                tracing::info!("{name}: the default size, {}x{} points", size.0, size.1);
                true
            }
            Err(e) => {
                tracing::warn!("{name}: the default size is not taken: {e}");
                false
            }
        }
    }

    /// A screen that comes is made the size kept for it, if one is, or else its default size.
    pub fn apply_chosen_size(&mut self, screen: ScreenId) {
        let chosen = self.chosen_size(screen);
        self.screen_sizes.note(screen, chosen);
        if !self.screen_sizes.is_applied || chosen.is_some_and(|size| self.take_size(screen, size)) {
            return;
        }
        if self.screen_sizes.is_default_applied {
            self.take_default_size(screen);
        }
    }

    /// Why the screen is not offered `size` now, if it is not.
    pub fn why_not_offered(&self, screen: ScreenId, size: (i32, i32)) -> Option<&'static str> {
        if self.is_offered(screen, size) {
            return None;
        }
        let px = crate::scale::mode_px(&self.screens[screen].output)?;
        Some(why_not_offered(px, size, i64::from(self.max_texture).min(crate::scale::SHRINK_MAX_SIDE)))
    }

    /// Where the choice for the screen is another than the one last acted on, it is taken now: on
    /// trial (wish.rs), so that one that fails leaves the screen as it is.
    pub fn follow_choice(&mut self, screen: ScreenId) {
        let chosen = self.chosen_size(screen);
        if self.screen_sizes.acted.contains(&(screen, chosen)) {
            return;
        }
        self.screen_sizes.note(screen, chosen);
        if chosen.is_some_and(|size| self.why_not_offered(screen, size).is_some()) {
            return;
        }
        self.try_size(screen, chosen, None);
    }

    /// The file says something new. (A dark screen is looked at as it is lit again.)
    fn sizes_chosen(&mut self, sizes: Sizes) {
        if sizes == self.screen_sizes.sizes {
            return;
        }
        self.screen_sizes.sizes = sizes;
        self.screen_sizes.count += 1;
        for screen in self.screens.ids() {
            if !self.screens[screen].is_dark {
                self.follow_choice(screen);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_size_kept_by_connector_is_the_built_in_screens_alone() {
        let sizes = Sizes::from([("eDP-1".into(), (1440, 900)), ("DP-1".into(), (1600, 900)), ("00000000000000aa".into(), (1920, 1200))]);
        assert_eq!(choice(&sizes, "00000000000000bb", "eDP-1", true), Some((1440, 900)));
        // The monitor's own goes first.
        assert_eq!(choice(&sizes, "00000000000000aa", "eDP-1", true), Some((1920, 1200)));
        // Another monitor on a plug does not get what was kept by the plug's name.
        assert_eq!(choice(&sizes, "00000000000000bb", "DP-1", false), None);
        assert_eq!(choice(&sizes, "00000000000000aa", "DP-1", false), Some((1920, 1200)));
    }

    #[test]
    fn a_size_not_offered_says_whether_it_is_too_large() {
        // 1920x1200 of 2560x1600 is composed at 3840 a side.
        assert_eq!(why_not_offered((2560, 1600), (1920, 1200), 2880), "too_large");
        assert_eq!(why_not_offered((2560, 1600), (1920, 1200), 16384), "not_offered");
        // Not the screen's shape, or larger than it: not a matter of the card.
        assert_eq!(why_not_offered((2560, 1600), (1920, 1080), 2880), "not_offered");
        assert_eq!(why_not_offered((2560, 1600), (2880, 1800), 2880), "not_offered");
    }

    #[test]
    fn a_file_that_cannot_be_taken_changes_nothing() {
        let file = std::env::temp_dir().join(format!("rouge-screen-size-{}", std::process::id()));
        assert_eq!(read(&file), Some(Sizes::new()));
        std::fs::write(&file, r#"{"a":[1440,900],"b":[1],"c":"1440x900"}"#).unwrap();
        assert_eq!(read(&file), Some(Sizes::from([("a".into(), (1440, 900))])));
        std::fs::write(&file, "{").unwrap();
        assert_eq!(read(&file), None);
        std::fs::remove_file(&file).unwrap();
    }
}
