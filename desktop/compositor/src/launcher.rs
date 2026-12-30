//! The launcher's panel, shown at its key (T972; kit/docs/proposals/launcher.md).
//!
//! The panel is a layer surface of the shell that is always there and always
//! drawn. It is kept off the screen here, and shown here when the key is
//! pressed: nobody is asked, so the panel is on the screen at the next refresh
//! and has the keyboard before the next key, whatever the shell is doing.
//!
//! - **Which surface**: the one whose namespace the piece's file gives
//!   (`launcher = com.example.Shell.launcher`, pieces.rs), made by that piece's
//!   process that runs now. No other client's surface is ever taken for it, nor
//!   one of a process that ended: its panel is let go with it. The newest is
//!   the one, if there are two; the other is told `closed`.
//! - **Kept off the screen** means out of the output's layer map: it is not
//!   drawn, hit, given the keyboard or counted as shown. It is still told its
//!   size and the scale, and it gets its frame callbacks: a refresh apart at the
//!   most, and only for what it commits. So what it shows at the key is not old.
//!   Its program is told which output that is for, and that the panel is not on
//!   it (`tell_drawn_for`): a screen reader hears of what is in the panel that it
//!   is there and not showing (T2524). Presentation feedback is answered
//!   `discarded`, and a popup is dismissed at once.
//! - **Its place** is the middle of the output, whatever edges it asks for and
//!   whatever space the bar keeps: who shows it places it. Its size is what it
//!   asks for, or the output's where it asks for 0.
//!   Each size it asks for is answered, also one it may not have: it draws
//!   nothing until it is.
//! - **Ready** is: it has a buffer, asks for the keyboard exclusively and is on
//!   the top or the overlay layer, where that is given. The shell asks for no
//!   keyboard to have the panel taken away, and for it again once the panel is
//!   ready for the next time. Both are requests of the same connection as an
//!   activation token's, so their order holds.
//! - **It closes** at its key, at a press outside it (which does nothing
//!   else), when it is no longer ready, when its surface or its process goes,
//!   and when another surface takes the keyboard exclusively. Its popups go
//!   with it. A button held then stays with who has it, until its release.
//! - **The key is kept** while such a piece runs or is between two starts. It
//!   does nothing while another surface has the keyboard exclusively (a system
//!   prompt; the lock's, once there is one).
//! - **The key waits** while no panel is ready, so that one pressed while the
//!   process starts is not lost, and while a mouse button is held: a drag, a
//!   first click and a press each end where they began, and the panel opens at
//!   the release. A key, a button, the way out or the launcher's key again end
//!   the wait, and so does `GIVEN_UP`. (`launcher_forget`, the one way it
//!   ends.) A modifier or a system key does not.
//! - **A panel that does not come:** `PATIENCE` after the key, the last release
//!   or the first picture of anything its process drew, whichever is latest,
//!   the wait ends and so is that process, to start again. That is done once,
//!   and not again until a panel was handed to the screen; from then on the key
//!   writes a line in the log. A launcher that is broken for good must not take
//!   the bar away at every press.
//! - **The feed** (feed.rs) tells that piece whether its panel is `opened` or
//!   `closed` and how often it was opened, in its state line, and
//!   `{"launcher":"wanted"}` at a key that found no panel ready.
//! - **The piece's own button** opens it as the key does: `{"launcher":"open"}` on
//!   the feed, which counts once for a press on that piece (feed.rs).
//! - **It comes back** when the piece asks, `{"launcher":"open","opening":N}`,
//!   because an app that was started from it did not open: only for the app that
//!   was started at that opening of it, while nobody has the keyboard for that
//!   app and nothing was typed (opening.rs). It comes with its next picture,
//!   which says why, or `PICTURE` later if it has that. The piece asks once it
//!   has read that the panel is `closed`: the feed and the display's connection
//!   are two, and which is read first is not said.
//! - **It shows one of two** (`View`, T741): the apps at Command-Space, and the list of
//!   shortcuts at Command-?. The feed says which (`"launcherView"`), and the piece
//!   draws it. Each key goes to its own from the other one, and puts its own away;
//!   the piece's button goes to the other: `{"launcher":"open","view":"shortcuts"}`.
//!   Kept, the panel is always drawn with the apps. So at Command-? it is shown once
//!   the piece has drawn the list, or `PICTURE` later as it is. A key meanwhile is the
//!   panel's: it is shown before the key goes on. The piece says which picture is there,
//!   `{"launcher":"drawn","n":4}` with the number (`"launcherViews"`) that it was told with
//!   the view: another picture may come before, as the caret goes with the keyboard.
//! - **A timer that cannot be set:** the key does not wait then, and the kept
//!   panel's callbacks come with its next commit. Both are said in the log.

use std::{
    cell::RefCell,
    collections::VecDeque,
    time::{Duration, Instant},
};

use smithay::{
    backend::{input::InputTime, renderer::element::RenderElementStates},
    desktop::{LayerSurface, PopupManager, layer_map_for_output},
    output::{Output, WeakOutput},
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
        presentation::PresentationFeedbackCachedState,
        shell::wlr_layer::{
            Anchor, ExclusiveZone, KeyboardInteractivity, Layer, LayerSurface as WlrLayerSurface, LayerSurfaceCachedState, LayerSurfaceData, Margins,
        },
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

/// What the panel shows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum View {
    #[default]
    Apps,
    Shortcuts,
}

/// What a key asks the panel for: Command-Space, until the owner has chosen it, the
/// apps, and Command-? the list of shortcuts. `first` is the key's first-level symbol,
/// as for the system keys, and `typed` the one it types: the question mark has another
/// place on each layout, with Shift on most.
pub fn view_of_key(first: Option<u32>, typed: u32, held: &ModifiersState) -> Option<View> {
    if !held.logo || held.ctrl || held.alt {
        None
    } else if first == Some(keysyms::KEY_space) && !held.shift {
        Some(View::Apps)
    } else {
        (typed == keysyms::KEY_question).then_some(View::Shortcuts)
    }
}

/// A press of the key that waits for the panel.
#[derive(Debug)]
pub struct Waits {
    /// Its time, as the input has it.
    key_us: u64,
    /// When it was made.
    since: Instant,
    /// When a panel is waited for: from then, or from the last release of the
    /// buttons that were held.
    from: Instant,
    /// Wakes when the wait is over, one way or the other.
    timer: RegistrationToken,
}

/// The key found the panel ready and with the other view: shown with its next picture.
#[derive(Debug)]
struct Turns {
    key_us: u64,
    /// Wakes when that is waited for no longer.
    timer: RegistrationToken,
}

/// Until when a panel is waited for: `patience` after the key (`from`), and
/// after the first picture its process drew. None while it has drawn nothing:
/// it is starting.
fn deadline(from: Instant, drew: Option<Instant>, patience: Duration) -> Option<Instant> {
    drew.map(|d| d.max(from) + patience)
}

/// Whether a layer surface can be shown with the keyboard: it has a buffer, asks
/// for the keyboard exclusively and is on the top or the overlay layer.
pub fn takes_the_keyboard(l: &LayerSurface) -> bool {
    if !l.alive() || !has_buffer(l.wl_surface()) {
        return false;
    }
    let state = l.cached_state();
    state.keyboard_interactivity == KeyboardInteractivity::Exclusive && matches!(state.layer, Layer::Top | Layer::Overlay)
}

/// Whether a layer surface that was made is the one shell process `i` names in
/// its file, by its `namespace`: Some(false) of a process that ended.
pub fn is_of(state: &Comp, layer: &LayerSurface, i: usize, namespace: Option<&str>) -> Option<bool> {
    let client = layer.wl_surface().client()?;
    let of = client.get_data::<ClientState>().and_then(|d| d.shell);
    (of == Some(i) && namespace == Some(layer.namespace())).then(|| crate::shell::running(state, &client) == Some(i))
}

/// A layer surface had its first configure.
pub fn is_configured(surface: &WlSurface) -> bool {
    with_states(surface, |states| states.data_map.get::<LayerSurfaceData>().is_some_and(|d| d.lock().unwrap().initial_configure_sent))
}

/// A layer surface that is kept out of the output's layer map is told its size,
/// if that is another or it has none yet, and in any case where it `answers` a
/// size it asked for.
pub fn tell_size(l: &LayerSurface, size: Size<i32, Logical>, answers: bool) {
    l.layer_surface().with_pending_state(|s| s.size = Some(size));
    if answers {
        l.layer_surface().send_configure();
    } else {
        l.layer_surface().send_pending_configure();
    }
}

/// The panel stands in the middle of the output: with no edge and no margin, a
/// layer surface is centered, at the size given here. Each commit brings back
/// what it asked for.
pub fn in_the_middle(surface: &WlSurface, size: Size<i32, Logical>) {
    with_states(surface, |states| {
        let mut state = states.cached_state.get::<LayerSurfaceCachedState>();
        let state = state.current();
        (state.anchor, state.margin, state.exclusive_zone, state.size) = (Anchor::empty(), Margins::default(), ExclusiveZone::DontCare, size);
    });
}

/// The output that a surface which is off the screen was on or told of last.
#[derive(Default)]
struct DrawnFor(RefCell<WeakOutput>);

/// The surfaces of `l`, which is off the screen, are told that they came on `output` and left it, once until it is
/// another one. A program goes by the last output that a surface was on, and closes the surface as that one is gone.
/// `was_on`: they are off the screen since now, and were told so as they left it.
pub fn tell_drawn_for(l: &LayerSurface, output: &Output, was_on: bool) {
    l.with_surfaces(|s, states| {
        states.data_map.insert_if_missing(DrawnFor::default);
        let last = states.data_map.get::<DrawnFor>().unwrap().0.replace(output.downgrade());
        if !was_on && last != *output {
            output.enter(s);
            output.leave(s);
        }
    });
}

/// What a layer surface that is off the screen is owed: (frame callbacks went out, some wait for
/// `due`). Its surfaces are told which output they are drawn for, and feedback is `discarded`.
pub fn call_off_screen(l: &LayerSurface, output: &Output, time: Duration, due: Duration) -> (bool, bool) {
    tell_drawn_for(l, output, false);
    let (mut sent, mut owed) = (false, false);
    l.with_surfaces(|_, states| {
        let mut feedback = states.cached_state.get::<PresentationFeedbackCachedState>();
        feedback.current().callbacks.drain(..).for_each(|f| f.discarded());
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
    (sent, owed)
}

/// The panel's size: what it asked for, as far as the output has it, and the
/// output's where it asked for 0.
pub fn fitted(asked: Size<i32, Logical>, output: Size<i32, Logical>) -> Size<i32, Logical> {
    let one = |asked: i32, all: i32| if asked == 0 { all } else { asked.min(all) };
    (one(asked.w, output.w), one(asked.h, output.h)).into()
}

pub struct Launcher {
    /// The panel's surface, while the shell has one.
    surface: Option<LayerSurface>,
    /// It is on the screen, in the output's layer map.
    is_open: bool,
    /// How often it was, since the compositor started.
    openings: u64,
    /// What it shows or is to show: the apps, while it is kept and no key waits.
    view: View,
    /// How often that became another; the newest of these the piece says it has drawn, and the
    /// newest that counts, as its picture is here or was seen without.
    views: u64,
    said: u64,
    drew: u64,
    turns: Option<Turns>,
    /// What its last commit asked for and had.
    asked: Size<i32, Logical>,
    had_buffer: bool,
    /// When its last frame callbacks went out while it was kept, and the
    /// wake-up for the next.
    called: Option<Duration>,
    tick: Option<RegistrationToken>,
    waits: Option<Waits>,
    /// Its process was ended as it had no panel, and none was shown since.
    was_ended: bool,
    /// The time of the key that opened it, until a frame with it is on the
    /// screen; and whether such a frame is on its way.
    key_us: Option<u64>,
    is_queued: bool,
    /// How many frames with it were drawn since it opened, for the checks: 1
    /// is its first picture.
    frames: u64,
    /// From the key to the screen, in microseconds, the last ones.
    shown_us: VecDeque<u64>,
    /// `PATIENCE` and `GIVEN_UP`, shorter for the check.
    pub patience: Duration,
    pub given_up: Duration,
    /// `PICTURE`, longer for the check.
    pub picture: Duration,
}

impl Default for Launcher {
    fn default() -> Self {
        Self {
            surface: None,
            is_open: false,
            openings: 0,
            view: View::Apps,
            views: 0,
            said: 0,
            drew: 0,
            turns: None,
            asked: Size::default(),
            had_buffer: false,
            called: None,
            tick: None,
            waits: None,
            was_ended: false,
            key_us: None,
            is_queued: false,
            frames: 0,
            shown_us: VecDeque::new(),
            patience: PATIENCE,
            given_up: GIVEN_UP,
            picture: PICTURE,
        }
    }
}

impl Launcher {
    /// Its surface, while it is kept off the screen: what goes to every
    /// surface of the output goes to it too.
    pub fn kept(&self) -> Option<&LayerSurface> {
        self.surface.as_ref().filter(|_| !self.is_open)
    }

    /// Whether a layer surface is the panel's, kept off the screen.
    pub fn is_kept(&self, surface: &WlrLayerSurface) -> bool {
        self.kept().is_some_and(|l| l.layer_surface() == surface)
    }

    /// How the feed says it: whether the panel is on the screen, how often it
    /// came there, what it is to show and the number of that. (A state that was over
    /// before its line was sent is seen in the count.)
    pub fn told(&self) -> (&'static str, u64, View, u64) {
        (if self.is_open { "opened" } else { "closed" }, self.openings, self.view, self.views)
    }

    /// The piece has not drawn what it is to show.
    fn is_stale(&self) -> bool {
        self.drew < self.views
    }

    fn is_to_show(&mut self, view: View) -> bool {
        let is_another = std::mem::replace(&mut self.view, view) != view;
        self.views += u64::from(is_another);
        is_another
    }

    /// Which opening of the panel this is, while it is on the screen.
    pub fn opening(&self) -> Option<u64> {
        self.is_open.then_some(self.openings)
    }

    /// How many frames with the open panel were drawn since it opened.
    pub fn frames(&self) -> u64 {
        self.frames
    }

    /// A frame was handed to the screen, with what `states` say: whether the
    /// open panel is in it.
    pub fn queued(&mut self, states: &RenderElementStates) {
        let mut is_in = false;
        if let Some(l) = self.surface.as_ref().filter(|_| self.is_open) {
            l.with_surfaces(|s, _| is_in |= states.element_was_presented(s));
        }
        self.is_queued = is_in;
        if is_in {
            self.frames += 1;
            self.was_ended = false;
        }
    }

    /// The last frame queued is on the screen, since `at`.
    pub fn on_screen(&mut self, at: Duration) {
        if std::mem::take(&mut self.is_queued)
            && let Some(key) = self.key_us.take()
        {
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
            "ended": l.was_ended, "shown_us": l.shown_us, "openings": l.openings, "view": l.view, "turns": l.turns.is_some(),
        })
    }

    /// A layer surface was made: whether it is the launcher's, which is then
    /// not put on the screen.
    pub fn launcher_made(&mut self, layer: &LayerSurface) -> bool {
        let Some(i) = self.launcher_piece() else { return false };
        match is_of(self, layer, i, self.shell[i].launcher.as_deref()) {
            None => return false,
            Some(false) => {
                tracing::debug!("a launcher's surface of a process that ended: not taken");
                return true;
            }
            Some(true) => {}
        }
        if let Some(before) = self.launcher_let_go("another surface takes its place") {
            before.layer_surface().send_close();
        }
        let l = &mut self.launcher;
        (l.surface, l.asked, l.had_buffer, l.called) = (Some(layer.clone()), Size::default(), false, None);
        true
    }

    /// The panel's surface is the launcher's no more: off the screen, if it was
    /// on it.
    fn launcher_let_go(&mut self, by: &str) -> Option<LayerSurface> {
        let l = self.launcher.surface.take()?;
        if self.launcher.is_open {
            self.launcher_shut(&l, by);
        }
        Some(l)
    }

    /// A layer surface goes, or the surface under one.
    pub fn launcher_gone(&mut self, is_it: impl FnOnce(&LayerSurface) -> bool) {
        if self.launcher.surface.as_ref().is_some_and(is_it) {
            self.launcher_let_go("its surface went");
        }
    }

    /// Shell process `i` ended: its panel with it.
    pub fn launcher_died(&mut self, i: usize) {
        if self.launcher_piece() == Some(i) {
            self.launcher_let_go("its process ended");
            self.opening_unasked();
        }
    }

    /// Whether the panel could be shown now, with the keyboard.
    fn launcher_is_ready(&self) -> bool {
        self.launcher.surface.as_ref().is_some_and(takes_the_keyboard)
    }

    /// Whether nobody may be given the keyboard but who has it. The surface beside
    /// the desktop's area (edge.rs) makes way for the panel.
    fn launcher_is_kept_out(&self) -> bool {
        self.input_is_taken() || self.exclusive_over_edge().is_some()
    }

    /// A surface committed. True if it is the panel's and kept off the screen:
    /// nothing more is to be done for it.
    pub fn launcher_commit(&mut self, surface: &WlSurface) -> bool {
        let Some(l) = self.launcher.surface.clone() else { return false };
        if l.wl_surface() != surface {
            // One of its subsurfaces: it may be new, or have asked for a callback.
            if !self.launcher.is_open && self.launcher_has(surface) {
                self.launcher_call();
            }
            return false;
        }
        let has = has_buffer(surface);
        let had = std::mem::replace(&mut self.launcher.had_buffer, has);
        self.launcher.asked = l.cached_state().size;
        if self.launcher.is_open {
            if self.launcher_is_ready() {
                in_the_middle(surface, self.launcher_size());
                return false;
            }
            self.launcher_close("the shell");
        }
        // The commit that takes its picture away begins it anew (the library
        // forgets the first configure with it), and asks for nothing: the next
        // one does.
        let is_unmapped = had && !has;
        let first = !is_unmapped && !is_configured(surface);
        if !is_unmapped {
            let answers = self.take_size_asked(l.layer_surface());
            tell_size(&l, self.launcher_size(), answers);
        }
        if let Some(i) = self.launcher_piece() {
            // No zone: a panel reserves nothing.
            crate::shell::layer_committed(self, i, l.namespace(), first, has, None);
        }
        self.opening_pictured();
        if !self.launcher_answer() && !self.launcher_comes_back() {
            self.launcher_call();
        }
        true
    }

    /// The key that waits opens the panel, if it may now. Whether it did.
    fn launcher_answer(&mut self) -> bool {
        if !self.buttons_down.is_empty() || !self.launcher_is_ready() {
            return false;
        }
        let Some(w) = self.launcher_waits_no_more() else { return false };
        if self.launcher_is_kept_out() {
            self.launcher_is_to_show(View::Apps);
            return false;
        }
        if self.launcher.is_stale() {
            self.launcher_turns(w.key_us);
            return false;
        }
        tracing::info!("the launcher opens {} ms after its key", w.since.elapsed().as_millis());
        self.launcher_open(Some(w.key_us));
        true
    }

    /// The piece asks for its panel, as an app that was started from it at that
    /// `opening` did not open.
    pub fn launcher_asked(&mut self, opening: u64) {
        if self.launcher.is_open || !self.opening_ask(opening) {
            tracing::debug!("the launcher does not come back: the person went on, or it was asked for already");
            return;
        }
        self.opening_picture_within(self.launcher.picture);
    }

    /// The panel that was asked for opens, if it is ready, no button is held and
    /// the person has not gone on. Whether it did.
    pub fn launcher_comes_back(&mut self) -> bool {
        let comes = !self.launcher.is_open && self.is_opening_asked() && self.buttons_down.is_empty() && self.launcher_is_ready();
        if comes {
            self.launcher_open(None);
        }
        comes
    }

    /// Whether the keyboard, on `focus`, is the open panel's or a menu's of it.
    pub fn launcher_holds(&self, focus: &WlSurface) -> bool {
        self.launcher.is_open && self.launcher_has(focus)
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

    /// The panel's size on the output as it is now.
    fn launcher_size(&self) -> Size<i32, Logical> {
        fitted(self.launcher.asked, self.output_rect(self.main_screen()).size)
    }

    /// The output changed, or is another one: the kept panel is told its size on
    /// it, once it has had its first, and which one it is while the old one is
    /// there still; the open one has its own when the layer map is arranged,
    /// which is next.
    pub fn launcher_lay(&mut self) {
        let Some(l) = self.launcher.surface.clone().filter(IsAlive::alive) else { return };
        if self.launcher.is_open {
            in_the_middle(l.wl_surface(), self.launcher_size());
        } else if is_configured(l.wl_surface()) {
            tell_size(&l, self.launcher_size(), false);
            tell_drawn_for(&l, &self.screens[self.main_screen()].output, false);
        }
    }

    /// What the kept panel is owed. Its surfaces are told which output they are
    /// drawn for. The feedback of a picture that is not on the screen is
    /// `discarded`. The frame callbacks go at once, or a refresh after the last
    /// ones: there is one only for what it committed.
    fn launcher_call(&mut self) {
        let Some(l) = self.launcher.kept().cloned() else { return };
        let time = self.start.elapsed();
        let due = self.launcher.called.map_or(Duration::ZERO, |c| c + self.frame_duration(self.main_screen()));
        let output = self.screens[self.main_screen()].output.clone();
        let (sent, owed) = call_off_screen(&l, &output, time, due);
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

    /// What the panel shows, or is to show: the piece is told, and draws it.
    fn launcher_is_to_show(&mut self, view: View) {
        if self.launcher.is_to_show(view) {
            self.feed_launcher();
        }
    }

    /// The piece says that it has drawn the view it was told with this number.
    pub fn launcher_says_drawn(&mut self, n: u64) {
        if n <= self.launcher.views {
            self.launcher.said = n;
        }
    }

    /// Once a turn of the loop, after all that came in it: what the piece says counts once its
    /// picture is here, and a panel that waits for it opens.
    pub fn launcher_turn(&mut self) {
        if self.launcher.said <= self.launcher.drew {
            return;
        }
        let client = self.launcher_piece().and_then(|i| self.shell[i].client.as_ref());
        if client.is_some_and(|c| self.held.has(c)) {
            return;
        }
        self.launcher.drew = self.launcher.said;
        if !self.launcher.is_stale() {
            self.launcher_turned();
        }
    }

    /// The panel's own button for `view`: the open panel stays, whatever it shows.
    pub fn launcher_goes_to(&mut self, view: View, time: InputTime) {
        if self.launcher.is_open {
            self.launcher_is_to_show(view);
        } else {
            self.launcher_key(view, time);
        }
    }

    /// The key of a view, once the keyboard is done with it (state.rs, `key_input`), or a
    /// press on the piece's own button for the panel (feed.rs).
    pub fn launcher_key(&mut self, view: View, time: InputTime) {
        let is_its = self.launcher.view == view;
        if self.launcher.is_open {
            if !is_its {
                return self.launcher_is_to_show(view);
            }
            self.opening_ends();
            return self.launcher_close("its key");
        }
        // Pressed again while it waits, it is taken back.
        let was_waiting = self.launcher_forget().is_some() && is_its;
        if self.launcher_is_kept_out() {
            tracing::debug!("the launcher's key does nothing: another surface has the keyboard");
            return;
        }
        let (now, is_ready) = (Instant::now(), self.launcher_is_ready());
        // Before the keyboard is given back: it is the panel's next.
        if !was_waiting && is_ready && self.buttons_down.is_empty() {
            self.launcher_is_to_show(view);
            return if self.launcher.is_stale() { self.launcher_turns(time.micros()) } else { self.launcher_open(Some(time.micros())) };
        }
        self.opening_over("the launcher's key");
        if was_waiting {
            return;
        }
        self.launcher_is_to_show(view);
        self.launcher_wait(time.micros(), now, now);
        if !is_ready {
            self.feed_launcher_wanted();
        }
    }

    /// The panel is shown once the piece has drawn its view, or `PICTURE` later as it is.
    fn launcher_turns(&mut self, key_us: u64) {
        let timer = self.handle.insert_source(Timer::from_duration(self.launcher.picture), |_, _, state| {
            // (This timer ends by itself.)
            if let Some(t) = state.launcher.turns.take() {
                state.launcher_open_turned(t.key_us);
            }
            TimeoutAction::Drop
        });
        match timer {
            Ok(timer) => self.launcher.turns = Some(Turns { key_us, timer }),
            Err(e) => {
                tracing::warn!("the launcher does not wait for its picture: no timer ({e})");
                self.launcher_open(Some(key_us));
            }
        }
    }

    /// Its picture is there, or a key comes that is the panel's: a panel that waited for it opens.
    pub fn launcher_turned(&mut self) {
        if let Some(t) = self.launcher.turns.take() {
            self.handle.remove(t.timer);
            self.launcher_open_turned(t.key_us);
        }
    }

    fn launcher_open_turned(&mut self, key_us: u64) {
        if self.launcher_is_ready() && !self.launcher_is_kept_out() {
            self.launcher_open(Some(key_us));
        } else {
            self.launcher_is_to_show(View::Apps);
        }
    }

    /// The panel, ready, on the screen from the next frame on. `key_us`: the
    /// time of the key that opens it.
    fn launcher_open(&mut self, key_us: Option<u64>) {
        let Some(l) = self.launcher.surface.clone() else { return };
        in_the_middle(l.wl_surface(), self.launcher_size());
        let output = self.screens[self.main_screen()].output.clone();
        if let Err(e) = layer_map_for_output(&output).map_layer(&l) {
            tracing::warn!("the launcher does not open: {e}");
            return;
        }
        let s = &mut self.launcher;
        (s.is_open, s.key_us, s.is_queued, s.frames) = (true, key_us, false, 0);
        s.openings += 1;
        s.drew = s.views;
        self.feed_launcher();
        self.layers_changed();
    }

    /// The panel off the screen, if it is on it, and kept for the next time.
    pub fn launcher_close(&mut self, by: &str) {
        let Some(l) = self.launcher.surface.clone().filter(|_| self.launcher.is_open) else { return };
        self.launcher_shut(&l, by);
        self.launcher_call();
    }

    /// The open panel off the screen: its popups go, and the keyboard goes back
    /// to the window that had it.
    fn launcher_shut(&mut self, l: &LayerSurface, by: &str) {
        tracing::debug!("the launcher closes: {by}");
        let s = &mut self.launcher;
        (s.is_open, s.key_us, s.is_queued, s.frames) = (false, None, false, 0);
        // (Told with the rest, below.)
        s.is_to_show(View::Apps);
        self.end_menus_of(l.wl_surface());
        // The ones with no grab: nothing else ends them.
        let popups: Vec<_> = PopupManager::popups_for_surface(l.wl_surface()).map(|(p, _)| p).collect();
        for p in &popups {
            let _ = PopupManager::dismiss_popup(l.wl_surface(), p);
        }
        let output = self.screens[self.main_screen()].output.clone();
        layer_map_for_output(&output).unmap_layer(l);
        tell_drawn_for(l, &output, true);
        self.feed_launcher();
        self.layers_changed();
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
    // The key that waits

    /// The key waits, from `from` on for a panel. Nothing waits without its
    /// timer: a key that opened something long after would be a surprise.
    fn launcher_wait(&mut self, key_us: u64, since: Instant, from: Instant) {
        self.launcher_waits_no_more();
        let over = since + self.launcher.given_up;
        // Not while a button is held: the panel may be ready, and is not looked at.
        let drew = self.launcher_piece().and_then(|i| self.shell[i].drew).filter(|_| self.buttons_down.is_empty());
        let at = deadline(from, drew, self.launcher.patience).map_or(over, |d| d.min(over));
        let timer = self.handle.insert_source(Timer::from_deadline(at), |_, _, state| {
            // Once what came in the same turn is done: the panel may be in it,
            // or a press.
            state.handle.insert_idle(|state| state.launcher_overdue());
            TimeoutAction::Drop
        });
        match timer {
            Ok(timer) => self.launcher.waits = Some(Waits { key_us, since, from, timer }),
            Err(e) => tracing::warn!("the launcher's key does not wait for the panel: no timer ({e})"),
        }
    }

    /// The wait is over, whatever became of it.
    fn launcher_waits_no_more(&mut self) -> Option<Waits> {
        let w = self.launcher.waits.take()?;
        self.handle.remove(w.timer);
        Some(w)
    }

    /// The key that waits, for a panel or its picture, opens nothing any more.
    pub fn launcher_forget(&mut self) -> Option<Waits> {
        if let Some(t) = self.launcher.turns.take() {
            self.handle.remove(t.timer);
        }
        let w = self.launcher_waits_no_more();
        if !self.launcher.is_open {
            self.launcher_is_to_show(View::Apps);
        }
        w
    }

    /// The wait goes on, with its times looked at again.
    fn launcher_wait_on(&mut self, from: Option<Instant>) {
        if let Some(w) = self.launcher_waits_no_more() {
            self.launcher_wait(w.key_us, w.since, from.unwrap_or(w.from));
        }
    }

    /// The last button that was held is up, and what its release did is done.
    pub fn launcher_released(&mut self) {
        if !self.launcher_answer() && !self.launcher_comes_back() {
            self.launcher_wait_on(Some(Instant::now()));
        }
    }

    /// Shell process `i` drew its first picture of anything.
    pub fn launcher_drew(&mut self, i: usize) {
        if self.launcher_piece() == Some(i) {
            self.launcher_wait_on(None);
        }
    }

    fn launcher_overdue(&mut self) {
        let (Some(w), Some(i)) = (&self.launcher.waits, self.launcher_piece()) else { return };
        let (now, patience) = (Instant::now(), self.launcher.patience);
        if now >= w.since + self.launcher.given_up {
            tracing::debug!("the launcher's key is given up");
            self.launcher_forget();
            return;
        }
        // Another wait by now; or its process ended by itself meanwhile, and
        // starts again; or a button is held.
        let is_due = deadline(w.from, self.shell[i].drew, patience).is_some_and(|d| now >= d);
        if !is_due || !self.buttons_down.is_empty() {
            return self.launcher_wait_on(None);
        }
        // Whatever is done now, that key opens nothing any more.
        self.launcher_forget();
        if self.launcher_is_kept_out() {
            return;
        }
        let (name, ms) = (self.shell[i].name().to_string(), patience.as_millis());
        if self.launcher.was_ended {
            tracing::warn!("the launcher's key: shell process `{name}` still has no panel. It was ended once for that, and is not again until one was shown");
            return;
        }
        tracing::warn!("the launcher's key: shell process `{name}` has no panel {ms} ms after it: ended, to start again");
        self.launcher.was_ended = crate::shell::end(self, i);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_keys_are_command_space_alone_and_command_question_mark() {
        const SPACE: (Option<u32>, u32) = (Some(keysyms::KEY_space), keysyms::KEY_space);
        const QUESTION: (Option<u32>, u32) = (Some(keysyms::KEY_slash), keysyms::KEY_question);
        let of = |(first, typed), held: &ModifiersState| view_of_key(first, typed, held);
        let logo = ModifiersState { logo: true, ..Default::default() };
        let shifted = ModifiersState { shift: true, ..logo };
        assert_eq!(of(SPACE, &logo), Some(View::Apps));
        assert_eq!(of(QUESTION, &shifted), Some(View::Shortcuts));
        // A layout that has it without Shift.
        assert_eq!(of((Some(keysyms::KEY_question), keysyms::KEY_question), &logo), Some(View::Shortcuts));
        // Caps Lock changes nothing.
        assert_eq!(of(SPACE, &ModifiersState { caps_lock: true, ..logo }), Some(View::Apps));
        assert_eq!(of(QUESTION, &ModifiersState { caps_lock: true, ..shifted }), Some(View::Shortcuts));
        for (key, held) in [
            (SPACE, ModifiersState::default()),
            (SPACE, shifted),
            ((Some(keysyms::KEY_a), keysyms::KEY_a), logo),
            ((Some(keysyms::KEY_slash), keysyms::KEY_slash), logo),
            ((None, keysyms::KEY_NoSymbol), logo),
            (QUESTION, ModifiersState { shift: true, ..Default::default() }),
        ] {
            assert_eq!(of(key, &held), None, "{key:?} {held:?}");
        }
        for held in [ModifiersState { ctrl: true, ..logo }, ModifiersState { alt: true, ..logo }] {
            assert_eq!((of(SPACE, &held), of(QUESTION, &ModifiersState { shift: true, ..held })), (None, None), "{held:?}");
        }
    }

    #[test]
    fn the_panel_has_the_size_it_asks_for_within_the_output() {
        let all = Size::from((1200, 800));
        assert_eq!(fitted((640, 480).into(), all), (640, 480).into());
        assert_eq!(fitted((0, 0).into(), all), all);
        assert_eq!(fitted((0, 480).into(), all), (1200, 480).into());
        assert_eq!(fitted((2000, 900).into(), all), all);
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
