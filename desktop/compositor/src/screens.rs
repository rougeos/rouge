//! The screens, what is kept for each, and which windows each shows (docs/proposals/several-screens.md,
//! T985). One is made at the start; a headless compositor can add more. Whoever needs windows asks one of three questions, by its name:
//! - **every window there is** ([`Comp::windows`]): a change of scale, the room, a window found by its
//!   number or its surface, what is known of an app;
//! - **the windows in sight** ([`Comp::windows_in_sight`]): the pointer, who gets the keyboard next, what
//!   is over what. They are not all there is once there are several desktops
//!   (docs/proposals/several-desktops.md);
//! - **the windows of a screen's pass** ([`Comp::windows_shown`]): what is drawn there and told of its
//!   frames. A window is in the pass of each screen that any of it reaches ([`Comp::window_reach`]).

use std::{
    cell::RefCell,
    collections::HashMap,
    ops::{Index, IndexMut},
    time::{Duration, Instant},
};

use smithay::{
    backend::renderer::element::memory::MemoryRenderBuffer,
    desktop::{Window, WindowSurfaceType, find_popup_root_surface, layer_map_for_output},
    output::Output,
    reexports::{
        calloop::RegistrationToken,
        wayland_server::{Resource, backend::{GlobalId, ObjectId}, protocol::wl_surface::WlSurface},
    },
    utils::{Logical, Monotonic, Point, Rectangle, Time},
    wayland::compositor::get_parent,
};

use crate::{
    render::FrameLog,
    state::{Comp, WinData, Zone},
};

/// Which screen is meant: its place among the `SCREENS_MAX`, which another takes once it has gone,
/// and a count that is never given again, so that what still holds a gone screen's finds nothing.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ScreenId {
    slot: u8,
    born: u32,
}

impl ScreenId {
    /// The screen the compositor starts with.
    pub const FIRST: ScreenId = ScreenId { slot: 0, born: 0 };
    #[cfg(test)]
    pub const SECOND: ScreenId = ScreenId { slot: 1, born: 1 };

    /// The number a headless screen is named by (HEADLESS-1 is the first).
    pub fn number(self) -> u8 {
        self.slot + 1
    }

    /// Its bit, in a set of screens kept as one number (`SCREENS_MAX` fit).
    pub fn bit(self) -> u8 {
        1 << self.slot
    }
}

/// At most this many screens at once.
pub const SCREENS_MAX: usize = 8;

/// What is kept once for each screen.
pub struct ScreenState {
    /// The output as clients find it (`wl_output`).
    pub global: Option<GlobalId>,
    /// The last screen, gone: kept, with its place and its output, so that apps are never
    /// without one. Nothing is drawn until the next comes and takes it over.
    pub is_dark: bool,
    /// Its clock while it is dark, for the frames clients ask for.
    pub dark_timer: Option<RegistrationToken>,
    /// The library's output for it: its mode, its scale, its place among the others and its layer
    /// surfaces.
    pub output: Output,
    pub frames: FrameLog,
    /// Something changed on screen since the last frame.
    pub dirty: bool,
    /// A render is queued as an idle callback or a timer.
    pub render_queued: bool,
    /// Renders that failed in a row: the retry waits longer each time.
    pub render_failures: u32,
    /// When the last pass that drew nothing ran (a flood of commits
    /// without damage gets one pass a refresh interval).
    pub last_empty_pass: Option<Instant>,
    /// A surface shown here has committed a new picture with damage since the last pass began.
    pub is_damaged: bool,
    /// The pass under way, or the last one, began with such a commit.
    pub was_damaged: bool,
    /// The last pass that drew nothing had one all the same: its damage came to nothing here,
    /// and the next such commit waits as any other.
    pub was_empty_for_damage: bool,
    /// A pass is put off after one that drew nothing.
    pub empty_timer: bool,
    /// When the last pass began: what clients are told of a frame's time
    /// where the hardware does not say.
    pub pass_began: Time<Monotonic>,
    /// Frame callbacks of surfaces shown nowhere (covered), sent when
    /// overdue even if nothing is drawn meanwhile (render.rs).
    pub overdue_timer: Option<(RegistrationToken, Duration)>,
    /// When, within a refresh, a pass draws (pace.rs), and whether a wake-up for one is set.
    pub pace: crate::pace::Pace,
    pub pace_timer: bool,
    /// Whether a wake-up is set for the frame that tries the blur again while it is off, or lets a
    /// wide picture go (blur.rs, `Cache::wakes_in`).
    pub material_timer: bool,
    /// A timer answers its frames while nothing is drawn for a sleep (render.rs).
    pub asleep_timer: bool,
    /// The screen's time of its last refresh, in microseconds, where it gives
    /// one.
    pub last_refresh_us: Option<u64>,
    /// The exclusive zones of the shell's mapped layer surfaces, as last
    /// committed, by surface: what to hold if the surface goes with its
    /// process.
    pub layer_zones: HashMap<ObjectId, Zone>,
    /// Zones held for shell processes that are away (shell.rs).
    pub held_zones: Vec<Zone>,
    /// The usable area last written to the log (T351: a session's start is
    /// read from these lines).
    pub usable_logged: Option<Rectangle<i32, Logical>>,
    /// The desktop's rounded corners (corners.rs): on until set otherwise. The pictures are this
    /// screen's; the setting in it is the desktop's, so one set is owed to every screen.
    pub desktop_corners: crate::corners::DesktopCorners,
    /// The arrow drawn where the theme gives none, at this screen's whole scale (cursor.rs).
    pub cursor_arrow: MemoryRenderBuffer,
    /// How much damage each app has sent since the last frame (damage.rs).
    pub redrawn: crate::damage::Shares,
    /// The grips' tints over its windows, while they are shown (grips_show.rs).
    pub grip_tints: crate::grips_show::Tints,
    /// How each window was cut in its last frame, by the window's number (frames.rs).
    pub round_shown: HashMap<u64, crate::frames::Cut>,
    /// The painter's pieces its last frame wanted (painter.rs).
    pub wanted: Vec<crate::painter::Key>,
    /// Its pass is due, and drawn with the others that are (render.rs, `draw_due`).
    pub is_due: bool,
    /// The pass under way has found its windows (`mark_windows`) with its callbacks, and nothing
    /// has happened since: its frames are prepared with those.
    pub is_marked: bool,
    /// Its desktops (desktops.rs).
    pub row: crate::desktops::Row,
}

impl ScreenState {
    /// A screen that has drawn nothing yet, so is owed its first frame.
    pub fn new(output: Output, now: Time<Monotonic>) -> ScreenState {
        let scale = output.current_scale().fractional_scale().ceil() as i32;
        ScreenState {
            global: None,
            is_dark: false,
            dark_timer: None,
            output,
            frames: FrameLog::default(),
            dirty: true,
            render_queued: false,
            render_failures: 0,
            last_empty_pass: None,
            is_damaged: false,
            was_damaged: false,
            was_empty_for_damage: false,
            empty_timer: false,
            pass_began: now,
            overdue_timer: None,
            pace: crate::pace::Pace::new(),
            pace_timer: false,
            material_timer: false,
            asleep_timer: false,
            last_refresh_us: None,
            layer_zones: HashMap::new(),
            held_zones: Vec::new(),
            usable_logged: None,
            desktop_corners: Default::default(),
            cursor_arrow: crate::cursor::arrow(scale),
            redrawn: Default::default(),
            grip_tints: Default::default(),
            round_shown: HashMap::new(),
            wanted: Vec::new(),
            is_due: false,
            is_marked: false,
            row: Default::default(),
        }
    }
}

/// Every screen's own state, by its `ScreenId`. A field of `Comp` of its own, so that one screen's
/// can be written while the rest of the compositor is read.
pub struct Screens {
    /// The main one first.
    list: Vec<(ScreenId, ScreenState)>,
    /// The newest one, which the next takes its place and count after.
    last: ScreenId,
}

impl Screens {
    pub fn new(first: ScreenState) -> Screens {
        Screens { list: vec![(ScreenId::FIRST, first)], last: ScreenId::FIRST }
    }

    /// Whether there is one screen alone, so that nothing need be looked for.
    pub fn is_one(&self) -> bool {
        self.list.len() == 1
    }

    /// The next screen's: the first free place after the newest one's, so that a name just given
    /// up does not come back at once. None when there are `SCREENS_MAX`.
    pub fn free_id(&self) -> Option<ScreenId> {
        let max = SCREENS_MAX as u8;
        let slot = (1..=max).map(|n| (self.last.slot + n) % max).find(|&slot| self.list.iter().all(|(taken, _)| taken.slot != slot))?;
        Some(ScreenId { slot, born: self.last.born + 1 })
    }

    pub fn add(&mut self, id: ScreenId, state: ScreenState) {
        self.last = id;
        self.list.push((id, state));
    }

    /// Never the last one (`ScreenState::is_dark`).
    pub fn remove(&mut self, screen: ScreenId) -> Option<ScreenState> {
        let at = self.list.iter().position(|(id, _)| *id == screen).filter(|_| self.list.len() > 1)?;
        Some(self.list.remove(at).1)
    }

    /// Whether it is still there: asked by what was set to run later.
    pub fn has(&self, screen: ScreenId) -> bool {
        self.list.iter().any(|(id, _)| *id == screen)
    }

    /// Every screen there is, the main one first. (A copy, so that each can be written meanwhile.)
    pub fn ids(&self) -> impl Iterator<Item = ScreenId> + use<> {
        let mut ids = [None; SCREENS_MAX];
        for (to, (id, _)) in ids.iter_mut().zip(&self.list) {
            *to = Some(*id);
        }
        ids.into_iter().flatten()
    }
}

impl Index<ScreenId> for Screens {
    type Output = ScreenState;

    fn index(&self, screen: ScreenId) -> &ScreenState {
        &self.list.iter().find(|(id, _)| *id == screen).expect("a screen that is there").1
    }
}

impl IndexMut<ScreenId> for Screens {
    fn index_mut(&mut self, screen: ScreenId) -> &mut ScreenState {
        &mut self.list.iter_mut().find(|(id, _)| *id == screen).expect("a screen that is there").1
    }
}

impl Comp {
    /// The screen with the menu bar and the dock, where what belongs to no window is.
    pub fn main_screen(&self) -> ScreenId {
        self.screens.ids().next().unwrap_or(ScreenId::FIRST)
    }

    /// The screen of that name (its output's).
    pub fn screen_named(&self, name: &str) -> Option<ScreenId> {
        self.screens.ids().find(|s| self.screens[*s].output.name() == name)
    }

    /// The screen a window is on: its room, its scale and its full screen are that one's. The one
    /// that shows most of it; for one not placed yet, its parent's, else that of its app's front
    /// window, else the main one.
    pub fn window_screen(&self, window: &Window) -> ScreenId {
        if self.screens.is_one() {
            return self.main_screen();
        }
        if let Some(loc) = self.space.element_location(window) {
            return self.screen_of(Rectangle::new(loc, crate::shape::geometry(window).size));
        }
        if let Some(parent) = crate::dialogs::parent_of(window) {
            return self.window_screen(&parent);
        }
        let client = window.toplevel().and_then(|t| t.wl_surface().client());
        let of_app = self.windows().rev().find(|w| w.toplevel().and_then(|t| t.wl_surface().client()) == client);
        of_app.map_or_else(|| self.main_screen(), |w| self.window_screen(w))
    }

    /// The screen that shows most of `at`.
    pub fn screen_of(&self, at: Rectangle<i32, Logical>) -> ScreenId {
        let shown = |s: &ScreenId| self.output_rect(*s).intersection(at).map_or(0, |r| i64::from(r.size.w) * i64::from(r.size.h));
        // (`rev`: of two that show as much, the first one.)
        self.screens.ids().collect::<Vec<_>>().into_iter().rev().max_by_key(shown).unwrap_or(ScreenId::FIRST)
    }

    /// The screen any surface is on: a window's, a layer surface's, a popup's of either.
    pub fn surface_screen(&self, surface: &WlSurface) -> ScreenId {
        if self.screens.is_one() {
            return self.main_screen();
        }
        let mut root = surface.clone();
        while let Some(parent) = get_parent(&root) {
            root = parent;
        }
        if let Some(popup) = self.popups.find_popup(&root)
            && let Ok(r) = find_popup_root_surface(&popup)
        {
            root = r;
        }
        if let Some(output) = self.lock_program.output_of(&root) {
            return self.screens.ids().find(|s| self.screens[*s].output == *output).unwrap_or_else(|| self.main_screen());
        }
        let is_of = |w: &&Window| w.toplevel().is_some_and(|t| *t.wl_surface() == root);
        if let Some(window) = self.windows().chain(self.unmapped.iter()).find(is_of) {
            return self.window_screen(window);
        }
        let holds = |s: &ScreenId| layer_map_for_output(&self.screens[*s].output).layer_for_surface(&root, WindowSurfaceType::TOPLEVEL).is_some();
        self.screens.ids().find(holds).unwrap_or_else(|| self.pointer_screen())
    }

    /// The screen a point of the plane lies on; off every one, the main one.
    pub fn screen_at(&self, point: Point<f64, Logical>) -> ScreenId {
        self.screens.ids().find(|s| self.output_rect(*s).to_f64().contains(point)).unwrap_or_else(|| self.main_screen())
    }

    /// The point of a screen nearest to `point`: where the pointer may be.
    pub fn in_screens(&self, point: Point<f64, Logical>) -> Point<f64, Logical> {
        let near = |s: ScreenId| {
            let r = self.output_rect(s).to_f64();
            let x = point.x.clamp(r.loc.x, r.loc.x + (r.size.w - 1.0).max(0.0));
            let y = point.y.clamp(r.loc.y, r.loc.y + (r.size.h - 1.0).max(0.0));
            Point::from((x, y))
        };
        let far = |p: &Point<f64, Logical>| (p.x - point.x).hypot(p.y - point.y);
        self.screens.ids().map(near).min_by(|a, b| far(a).total_cmp(&far(b))).unwrap_or(point)
    }

    /// The screen the pointer is on.
    pub fn pointer_screen(&self) -> ScreenId {
        self.seat.get_pointer().map_or_else(|| self.main_screen(), |p| self.screen_at(p.current_location()))
    }

    /// Every window there is, but those yet to show their first picture (`unmapped`): on any
    /// desktop, those out of sight first, and of each desktop back to front. What is counted or
    /// listed for a person goes by these.
    pub fn windows(&self) -> impl DoubleEndedIterator<Item = &Window> {
        self.space.all()
    }

    /// The windows of the desktops in sight, back to front, covered or not (desktops.rs).
    pub fn windows_in_sight(&self) -> impl DoubleEndedIterator<Item = &Window> {
        self.space.elements()
    }

    /// The windows of `screen`'s pass, back to front. With one screen that is every window in sight,
    /// those dragged past its edge too. With more, those that `mark_windows`
    /// found to reach it, and those its last frame still had: a window that has left a screen is in
    /// one more of its passes, which lets go of what that screen holds of it (its output above all,
    /// without which it would hear of the other's frames only once a second). And while the
    /// screen's row moves, those of the desktops that are seen (row.rs).
    pub fn windows_shown(&self, screen: ScreenId) -> impl DoubleEndedIterator<Item = &Window> {
        let only = self.pass_of(screen);
        self.windows_seen(screen).filter(move |w| only.is_none_or(|s| in_pass(w, s)))
    }

    /// The screen whose windows a pass of `screen` asks for; none with one screen, which has all.
    pub fn pass_of(&self, screen: ScreenId) -> Option<ScreenId> {
        (!self.screens.is_one()).then_some(screen)
    }

    /// Before anything of a pass: which windows reach `screen`, as they are now.
    pub fn mark_windows(&self, screen: ScreenId) {
        if self.screens.is_one() {
            return;
        }
        for w in self.windows_seen(screen) {
            let reaches = self.window_screens(w) & screen.bit();
            if let Some(d) = w.user_data().get::<RefCell<WinData>>() {
                let passes = &mut d.borrow_mut().passes;
                passes.reaches = (passes.reaches & !screen.bit()) | reaches;
            }
        }
    }

    /// After a frame of `screen`: a window that no longer reaches it is in no further pass of it.
    pub fn windows_passed(&self, screen: ScreenId) {
        for w in self.windows_seen(screen) {
            if let Some(d) = w.user_data().get::<RefCell<WinData>>() {
                let passes = &mut d.borrow_mut().passes;
                passes.showed = (passes.showed & !screen.bit()) | (passes.reaches & screen.bit());
            }
        }
    }

    /// The screens that any of a window reaches, a bit each (`ScreenId::bit`): the main one for a
    /// window that reaches none, so that every window is some screen's.
    pub fn window_screens(&self, window: &Window) -> u8 {
        let Some(reach) = self.window_reach(window) else { return self.screens.ids().fold(0, |all, s| all | s.bit()) };
        let on = self.screens.ids().filter(|&s| self.output_rect(s).overlaps(reach)).fold(0, |on, s| on | s.bit());
        if on == 0 { self.main_screen().bit() } else { on }
    }

    /// The box of all that may be drawn of a window, in the plane: its surfaces with their
    /// subsurfaces and popups, our bar, the shadow or the grips' tint around it, a full-screen
    /// one's backdrop, and the pictures of its popups that are leaving. None: it has no place.
    fn window_reach(&self, window: &Window) -> Option<Rectangle<i32, Logical>> {
        let loc = self.space.element_location(window)?;
        let geo = crate::shape::geometry(window);
        let origin = loc - geo.loc + self.mode_offset(window);
        let k = crate::app_scale::of_window(window);
        let surfaces = crate::app_scale::rect_holding(
            crate::shape::sane_rect(window.bbox_with_popups()),
            crate::shape::sane_rect(window.geometry()).loc,
            k,
        );
        let mut reach = Rectangle::new(origin + surfaces.loc, surfaces.size);
        if let Some(backdrop) = self.mode_backdrop(window) {
            reach = reach.merge(backdrop);
        }
        // Our bar, and what goes around it: a window that is zoomed or full screen has no
        // shadow (frames.rs), so that one next to another screen is not that screen's.
        let framed = self.frame_rect(window);
        let around = framed.unwrap_or_else(|| Rectangle::new(loc, geo.size));
        reach = reach.merge(around);
        let is_shadowed = crate::mode::mode_of(window) == crate::mode::Mode::Normal
            && (framed.is_some()
                || self.shape_radius(window).unwrap_or_else(|| window.user_data().get::<RefCell<WinData>>().and_then(|d| d.borrow().radius).or_else(|| self.own_frame_radius(window)).unwrap_or(0)) > 0);
        if is_shadowed || self.grips_show {
            let by = crate::frames::SHADOW_REACH_MAX as i32;
            reach = reach.merge(Rectangle::new(
                (around.loc.x.saturating_sub(by), around.loc.y.saturating_sub(by)).into(),
                (around.size.w.saturating_add(2 * by), around.size.h.saturating_add(2 * by)).into(),
            ));
        }
        if let Some(toplevel) = window.toplevel() {
            for picture in self.leaving.places(toplevel.wl_surface()) {
                reach = reach.merge(Rectangle::new(origin + picture.loc, picture.size));
            }
        }
        Some(reach)
    }
}

/// Which screens' passes a window is in, a bit for each.
#[derive(Default)]
pub struct Passes {
    /// It reaches them, as of each one's last `mark_windows`.
    reaches: u8,
    /// Their last frame had it.
    showed: u8,
}

/// Whether `screen`'s pass has the window.
pub fn in_pass(window: &Window, screen: ScreenId) -> bool {
    window.user_data().get::<RefCell<WinData>>().is_some_and(|d| {
        let passes = &d.borrow().passes;
        (passes.reaches | passes.showed) & screen.bit() != 0
    })
}
