//! The launcher's panel, shown at its key (T972; kit/docs/proposals/launcher.md).
//!
//! The panel is a layer surface of the shell that is always there and always
//! drawn. It is kept off the screen here, and shown here when the key is
//! pressed: nobody is asked, so the panel is on the screen at the next refresh
//! and has the keyboard before the next key, whatever the shell is doing.
//!
//! - **Which surface**: the one whose namespace the piece's file gives
//!   (`launcher = com.example.Shell.launcher`, pieces.rs), made by that piece's
//!   own process. No other client's surface is ever taken for it. The newest
//!   is the one, if there are two.
//! - **Kept off the screen** means out of the output's layer map: it is not
//!   drawn, hit, given the keyboard or counted as shown. It is still laid out,
//!   told its size, the scale and that it is on the output, and it gets its
//!   frame callbacks: a refresh apart at the most, and only for what it
//!   commits. So what it shows at the key is not old.
//! - **Its place** is the middle of the output, whatever edges it asks for and
//!   whatever space the bar keeps: who shows it places it.
//! - **Ready** is: it has a buffer and asks for the keyboard exclusively. The
//!   shell asks for none to have the panel taken away, and for it again once
//!   the panel is ready for the next time. Both are requests of the same
//!   connection as an activation token's, so their order holds.
//! - **It closes** at its key, at a press outside it (which does nothing
//!   else), when the shell says so, when its surface goes, and when another
//!   surface takes the keyboard exclusively.
//! - **The key is kept** while such a piece runs or is between two starts. It
//!   does nothing while another surface has the keyboard exclusively (a system
//!   prompt; the lock's, once there is one).
//! - **No panel is ready at the key**: the key is remembered, and the panel
//!   opens when it is, so that a key pressed while the process starts is not
//!   lost. Anything else pressed since, or the key again, takes it back, and
//!   after `GIVEN_UP` it opens nothing. After `PATIENCE`, counted from the key
//!   or from the first picture of anything its process drew, whichever is
//!   later, the key is dropped and that process is ended, to start again. That
//!   is done once, and not again until a panel has been on the screen; from
//!   then on the key writes a line in the log. A launcher that is broken for
//!   good must not take the bar away at every press.
//! - **The feed** (feed.rs) tells that piece, each once done:
//!   `{"launcher":"opened"}`, `{"launcher":"closed"}`, and
//!   `{"launcher":"wanted"}` at a key that found no panel ready.
//! - **It comes back** when the piece asks, `{"launcher":"open"}`, because an
//!   app that was started from it did not open: only while nobody has the
//!   keyboard for that app and nothing was typed (opening.rs). It comes with
//!   its next picture, which says why, or `PICTURE` later if it has that.

use std::{
    collections::VecDeque,
    time::{Duration, Instant},
};

use smithay::{
    backend::input::InputTime,
    desktop::{LayerSurface, PopupManager, layer_map_for_output},
    input::keyboard::{ModifiersState, keysyms},
    reexports::{
        calloop::{
            RegistrationToken,
            timer::{TimeoutAction, Timer},
        },
        wayland_server::{Resource, protocol::wl_surface::WlSurface},
    },
    utils::{IsAlive, Logical, Point, Size},
    wayland::{
        compositor::{SurfaceAttributes, get_parent, with_states},
        shell::wlr_layer::{Anchor, ExclusiveZone, KeyboardInteractivity, LayerSurface as WlrLayerSurface, LayerSurfaceCachedState, LayerSurfaceData, Margins},
    },
};

use crate::state::{ClientState, Comp, has_buffer};

/// How long a press of the key waits for a panel before its process is ended.
pub const PATIENCE: Duration = Duration::from_secs(2);
/// A key older than this opens nothing, however long the process took to start:
/// the person has given up.
const GIVEN_UP: Duration = Duration::from_secs(10);
/// How long the panel that is asked for waits for its next picture.
const PICTURE: Duration = Duration::from_millis(50);
/// The openings whose times are kept.
const SHOWN_MAX: usize = 64;

/// The launcher's key: Command-Space, until the owner has chosen it. `first` is
/// the key's first-level symbol, as for the system keys.
pub fn is_key(first: Option<u32>, held: &ModifiersState) -> bool {
    first == Some(keysyms::KEY_space) && held.logo && !(held.ctrl || held.alt || held.shift)
}

/// A press of the key that found no panel ready.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Waits {
    /// Which of the person's presses it was.
    press: Option<u64>,
    /// When it was made.
    since: Instant,
}

/// Until when a panel is waited for: `patience` after the key, and after the
/// first picture its process drew. None while it has drawn nothing: it is
/// starting.
fn deadline(since: Instant, drew: Option<Instant>, patience: Duration) -> Option<Instant> {
    drew.map(|d| d.max(since) + patience)
}

/// A layer surface had its first configure.
fn is_configured(surface: &WlSurface) -> bool {
    with_states(surface, |states| states.data_map.get::<LayerSurfaceData>().is_some_and(|d| d.lock().unwrap().initial_configure_sent))
}

/// The panel stands in the middle of the output: with no edge and no margin, a
/// layer surface is centered. Each commit brings back what it asked for.
fn in_the_middle(surface: &WlSurface) {
    with_states(surface, |states| {
        let mut state = states.cached_state.get::<LayerSurfaceCachedState>();
        let state = state.current();
        (state.anchor, state.margin, state.exclusive_zone) = (Anchor::empty(), Margins::default(), ExclusiveZone::DontCare);
    });
}

pub struct Launcher {
    /// The panel's surface, while the shell has one.
    surface: Option<LayerSurface>,
    /// It is on the screen, in the output's layer map.
    is_open: bool,
    /// The size it asked for when it was last laid out.
    laid: Option<Size<i32, Logical>>,
    /// When its last frame callbacks went out while it was kept, and the
    /// wake-up for the next.
    called: Option<Duration>,
    tick: Option<RegistrationToken>,
    waits: Option<Waits>,
    timer: Option<RegistrationToken>,
    /// The piece asked for its panel: it comes with its next picture.
    is_asked: bool,
    /// Its process was ended as it had no panel, and none was shown since.
    was_ended: bool,
    /// The time of the key that opened it, until a frame with it is on the
    /// screen; and whether such a frame is on its way.
    key_us: Option<u64>,
    is_queued: bool,
    /// From the key to the screen, in microseconds, the last ones.
    shown_us: VecDeque<u64>,
    /// `PATIENCE`, shorter for the check.
    pub patience: Duration,
}

impl Default for Launcher {
    fn default() -> Self {
        Self {
            surface: None,
            is_open: false,
            laid: None,
            called: None,
            tick: None,
            waits: None,
            timer: None,
            is_asked: false,
            was_ended: false,
            key_us: None,
            is_queued: false,
            shown_us: VecDeque::new(),
            patience: PATIENCE,
        }
    }
}

impl Launcher {
    /// Its surface, while it is kept off the screen: what goes to every
    /// surface of the output goes to it too.
    pub fn kept(&self) -> Option<&LayerSurface> {
        self.surface.as_ref().filter(|_| !self.is_open)
    }

    /// A frame is on its way to the screen: whether the open panel is in it.
    pub fn queued(&mut self) {
        self.is_queued = self.is_open;
    }

    /// The last frame queued is on the screen, since `at`.
    pub fn on_screen(&mut self, at: Duration) {
        if !self.is_queued {
            return;
        }
        self.was_ended = false;
        if let Some(key) = self.key_us.take() {
            if self.shown_us.len() == SHOWN_MAX {
                self.shown_us.pop_front();
            }
            self.shown_us.push_back((at.as_micros() as u64).saturating_sub(key));
        }
    }
}

impl Comp {
    /// The piece that has the launcher (pieces.rs: one).
    fn launcher_piece(&self) -> Option<usize> {
        self.shell.iter().position(|p| p.launcher.is_some())
    }

    /// Whether its key is kept from clients: its piece runs, or is between two
    /// starts. With none, or one left stopped, the key is any client's.
    pub fn launcher_key_kept(&self) -> bool {
        self.launcher_piece().is_some_and(|i| !self.shell[i].stopped)
    }

    /// The control socket's `launcher`.
    pub fn launcher_report(&self) -> serde_json::Value {
        let l = &self.launcher;
        serde_json::json!({
            "surface": l.surface.is_some(), "ready": self.launcher_is_ready(), "open": l.is_open, "waits": l.waits.is_some(),
            "ended": l.was_ended, "shown_us": l.shown_us,
        })
    }

    /// A layer surface was made: whether it is the launcher's, which is then
    /// not put on the screen.
    pub fn launcher_made(&mut self, layer: &LayerSurface) -> bool {
        let Some(i) = self.launcher_piece() else { return false };
        let of = layer.wl_surface().client().and_then(|c| c.get_data::<ClientState>().and_then(|d| d.shell));
        if of != Some(i) || self.shell[i].launcher.as_deref() != Some(layer.namespace()) {
            return false;
        }
        self.launcher_close("another surface takes its place");
        let l = &mut self.launcher;
        (l.surface, l.laid, l.called) = (Some(layer.clone()), None, None);
        true
    }

    /// A layer surface goes.
    pub fn launcher_gone(&mut self, surface: &WlrLayerSurface) {
        if self.launcher.surface.as_ref().is_some_and(|l| l.layer_surface() == surface) {
            self.launcher_close("its surface went");
            self.launcher.surface = None;
        }
    }

    /// Whether the panel could be shown now.
    fn launcher_is_ready(&self) -> bool {
        self.launcher
            .surface
            .as_ref()
            .is_some_and(|l| l.alive() && has_buffer(l.wl_surface()) && l.cached_state().keyboard_interactivity == KeyboardInteractivity::Exclusive)
    }

    /// A surface committed. True if it is the panel's and kept off the screen:
    /// nothing more is to be done for it.
    pub fn launcher_commit(&mut self, surface: &WlSurface) -> bool {
        let Some(l) = self.launcher.surface.clone() else { return false };
        if l.wl_surface() != surface {
            // One of its subsurfaces may have asked for a callback.
            if !self.launcher.is_open && self.launcher_has(surface) {
                self.launcher_call();
            }
            return false;
        }
        if self.launcher.is_open {
            if self.launcher_is_ready() {
                in_the_middle(surface);
                return false;
            }
            self.launcher_close("the shell");
        }
        let sent = is_configured(surface);
        if !sent || self.launcher.laid != Some(l.cached_state().size) {
            self.launcher_lay();
        }
        if let Some(i) = self.launcher_piece() {
            // No zone: a panel reserves nothing.
            crate::shell::layer_committed(self, i, !sent, has_buffer(surface), None);
        }
        if self.launcher_is_ready()
            && let Some(w) = self.launcher.waits.take()
            && self.launcher_is_wanted(&w)
        {
            tracing::info!("the launcher opens, ready {} ms after its key", w.since.elapsed().as_millis());
            self.launcher_open(None);
        } else if !(self.launcher.is_asked && self.launcher_comes_back()) {
            self.launcher_call();
        }
        true
    }

    /// The piece asks for its panel, as an app did not open.
    pub fn launcher_asked(&mut self) {
        if self.launcher.is_open || !self.is_opening_untouched() {
            tracing::debug!("the launcher does not come back: the person went on");
            return;
        }
        self.launcher.is_asked = true;
        let soon = Timer::from_duration(PICTURE);
        if let Err(e) = self.handle.insert_source(soon, |_, _, state| {
            state.launcher_comes_back();
            TimeoutAction::Drop
        }) {
            tracing::warn!("the launcher comes back with its next picture only: no timer ({e})");
        }
    }

    /// The panel that was asked for opens, if it is ready and the person has
    /// not gone on. Whether it did.
    fn launcher_comes_back(&mut self) -> bool {
        let is_asked = self.launcher.is_asked && self.is_opening_untouched();
        self.launcher.is_asked = is_asked;
        if is_asked && self.launcher_is_ready() {
            self.launcher_open(None);
        }
        self.launcher.is_open
    }

    /// Whether a surface is the panel's, a subsurface's or a menu's of it.
    fn launcher_has(&self, surface: &WlSurface) -> bool {
        let Some(l) = &self.launcher.surface else { return false };
        let mut root = surface.clone();
        while let Some(parent) = get_parent(&root) {
            root = parent;
        }
        root == *l.wl_surface() || PopupManager::popups_for_surface(l.wl_surface()).any(|(p, _)| *p.wl_surface() == root)
    }

    /// The panel laid out while it is kept: it is told its size, for the first
    /// time or as it changed (it asked for another, or the output did). In the
    /// layer map for that long only, which draws nothing.
    pub fn launcher_lay(&mut self) {
        let Some(l) = self.launcher.kept().filter(|l| l.alive()).cloned() else { return };
        in_the_middle(l.wl_surface());
        let output = self.output.clone();
        let mut map = layer_map_for_output(&output);
        // (Arranged as it is mapped: a surface that had its first configure is
        // sent the next one there.)
        if let Err(e) = map.map_layer(&l) {
            tracing::warn!("the launcher is not laid out: {e}");
            return;
        }
        if !is_configured(l.wl_surface()) {
            l.layer_surface().send_configure();
        }
        map.unmap_layer(&l);
        drop(map);
        self.launcher_stays(&l);
        self.launcher.laid = Some(l.cached_state().size);
    }

    /// Taken out of the layer map, it was told that it left the output. It is
    /// told that it is on it: it is drawn for that output still.
    fn launcher_stays(&self, l: &LayerSurface) {
        l.with_surfaces(|s, _| self.output.enter(s));
    }

    /// The frame callbacks of the kept panel: at once, or a refresh after the
    /// last ones. There is one only for what it committed.
    fn launcher_call(&mut self) {
        let Some(l) = self.launcher.kept().cloned() else { return };
        let time = self.start.elapsed();
        let due = self.launcher.called.map_or(Duration::ZERO, |c| c + self.frame_duration());
        let (mut sent, mut owed) = (false, false);
        l.with_surfaces(|_, states| {
            let mut attrs = states.cached_state.get::<SurfaceAttributes>();
            let pending = &mut attrs.current().frame_callbacks;
            if pending.is_empty() {
                return;
            }
            if time >= due {
                pending.drain(..).for_each(|cb| cb.done(time.as_millis() as u32));
                sent = true;
            } else {
                owed = true;
            }
        });
        if sent {
            self.launcher.called = Some(time);
        }
        if owed && self.launcher.tick.is_none() {
            let timer = self.handle.insert_source(Timer::from_duration(due.saturating_sub(time)), |_, _, state| {
                state.launcher.tick = None;
                state.launcher_call();
                TimeoutAction::Drop
            });
            match timer {
                Ok(t) => self.launcher.tick = Some(t),
                Err(e) => tracing::warn!("the launcher's frame callbacks wait for its next commit: no timer ({e})"),
            }
        }
    }

    /// Its key, once the keyboard is done with it (state.rs, `key_input`).
    pub fn launcher_key(&mut self, time: InputTime) {
        if self.launcher.is_open {
            return self.launcher_close("its key");
        }
        if self.exclusive_layer().is_some() {
            tracing::debug!("the launcher's key does nothing: another surface has the keyboard");
            return;
        }
        if self.launcher_is_ready() {
            return self.launcher_open(Some(time.micros()));
        }
        let press = self.activation.presses.number();
        self.launcher_unwatch();
        // Pressed again with nothing in between, it is taken back.
        if self.launcher.waits.take().is_some_and(|w| w.press.map(|n| n + 1) == press) {
            return;
        }
        self.launcher.waits = Some(Waits { press, since: Instant::now() });
        self.feed_launcher("wanted");
        self.launcher_watch();
    }

    /// Nothing was pressed since that key, which is not old, and nothing else
    /// has the keyboard.
    fn launcher_is_wanted(&self, w: &Waits) -> bool {
        w.press.is_some() && self.activation.presses.number() == w.press && w.since.elapsed() < GIVEN_UP && self.exclusive_layer().is_none()
    }

    /// The panel, ready, on the screen from the next frame on. `key_us`: the
    /// time of the key, if that is what opens it.
    fn launcher_open(&mut self, key_us: Option<u64>) {
        let Some(l) = self.launcher.surface.clone() else { return };
        in_the_middle(l.wl_surface());
        let output = self.output.clone();
        if let Err(e) = layer_map_for_output(&output).map_layer(&l) {
            tracing::warn!("the launcher does not open: {e}");
            return;
        }
        let s = &mut self.launcher;
        (s.is_open, s.waits, s.key_us, s.is_queued, s.is_asked) = (true, None, key_us, false, false);
        self.launcher_unwatch();
        self.feed_launcher("opened");
        self.layers_changed();
    }

    /// The panel off the screen, if it is on it: its menus go, and the keyboard
    /// goes back to the window that had it.
    pub fn launcher_close(&mut self, by: &str) {
        let Some(l) = self.launcher.surface.clone().filter(|_| self.launcher.is_open) else { return };
        tracing::debug!("the launcher closes: {by}");
        let s = &mut self.launcher;
        (s.is_open, s.key_us, s.is_queued) = (false, None, false);
        self.end_menus_of(l.wl_surface());
        let output = self.output.clone();
        layer_map_for_output(&output).unmap_layer(&l);
        if l.alive() {
            self.launcher_stays(&l);
        }
        self.feed_launcher("closed");
        self.layers_changed();
        self.launcher_call();
    }

    /// A press at `pos`: whether it is outside the open panel, which it closes.
    /// It is then no client's.
    pub fn launcher_press_outside(&mut self, pos: Point<f64, Logical>) -> bool {
        if !self.launcher.is_open || self.surface_under(pos).is_some_and(|(s, _)| self.launcher_has(&s)) {
            return false;
        }
        self.launcher_close("a press outside");
        true
    }

    /// Another surface has the keyboard over the open panel.
    pub fn launcher_is_covered(&self) -> bool {
        self.launcher.is_open && self.exclusive_layer().is_some_and(|s| self.launcher.surface.as_ref().is_none_or(|l| *l.wl_surface() != s))
    }

    // -----------------------------------------------------------------------
    // No panel at the key

    /// Shell process `i` drew its first picture of anything.
    pub fn launcher_drew(&mut self, i: usize) {
        if self.launcher_piece() == Some(i) {
            self.launcher_unwatch();
            self.launcher_watch();
        }
    }

    /// Its piece is left stopped: nothing is waited for.
    pub fn launcher_stopped(&mut self) {
        self.launcher.waits = None;
        self.launcher_unwatch();
    }

    fn launcher_unwatch(&mut self) {
        if let Some(t) = self.launcher.timer.take() {
            self.handle.remove(t);
        }
    }

    /// Wake when the panel that a key waits for is overdue. A process that has
    /// drawn nothing is starting: its first picture calls this again.
    fn launcher_watch(&mut self) {
        let (Some(w), Some(i)) = (self.launcher.waits, self.launcher_piece()) else { return };
        let Some(at) = deadline(w.since, self.shell[i].drew, self.launcher.patience) else { return };
        if self.launcher.timer.is_some() {
            return;
        }
        let timer = self.handle.insert_source(Timer::from_deadline(at), |_, _, state| {
            state.launcher.timer = None;
            state.launcher_overdue();
            TimeoutAction::Drop
        });
        match timer {
            Ok(t) => self.launcher.timer = Some(t),
            Err(e) => tracing::warn!("the launcher's key: no timer for a panel that does not come ({e})"),
        }
    }

    fn launcher_overdue(&mut self) {
        let Some(i) = self.launcher_piece() else { return };
        // Its process ended by itself meanwhile: it starts again.
        if self.shell[i].drew.is_none() {
            return;
        }
        // Whatever is done now, that key opens nothing any more.
        if !self.launcher.waits.take().is_some_and(|w| self.launcher_is_wanted(&w)) {
            return;
        }
        let (name, ms) = (self.shell[i].name().to_string(), self.launcher.patience.as_millis());
        if self.launcher.was_ended {
            tracing::warn!("the launcher's key: shell process `{name}` still has no panel. It was ended once for that, and is not again until one was shown");
            return;
        }
        self.launcher.was_ended = true;
        tracing::warn!("the launcher's key: shell process `{name}` has no panel {ms} ms after it: ended, to start again");
        crate::shell::end(self, i);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_key_is_command_space_alone() {
        let space = Some(keysyms::KEY_space);
        let logo = ModifiersState { logo: true, ..Default::default() };
        assert!(is_key(space, &logo));
        // Caps Lock changes nothing.
        assert!(is_key(space, &ModifiersState { caps_lock: true, ..logo }));
        assert!(!is_key(space, &ModifiersState::default()));
        assert!(!is_key(Some(keysyms::KEY_a), &logo));
        assert!(!is_key(None, &logo));
        for held in [ModifiersState { ctrl: true, ..logo }, ModifiersState { alt: true, ..logo }, ModifiersState { shift: true, ..logo }] {
            assert!(!is_key(space, &held), "{held:?}");
        }
    }

    #[test]
    fn a_panel_is_waited_for_from_the_key_or_the_first_picture() {
        let (key, patience) = (Instant::now(), Duration::from_secs(2));
        let later = key + Duration::from_secs(5);
        // Starting: it has drawn nothing yet.
        assert_eq!(deadline(key, None, patience), None);
        // It ran already.
        assert_eq!(deadline(later, Some(key), patience), Some(later + patience));
        // It came back after the key.
        assert_eq!(deadline(key, Some(later), patience), Some(later + patience));
    }
}
