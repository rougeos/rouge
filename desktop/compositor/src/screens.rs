//! The screens, what is kept for each, and which windows each shows (docs/proposals/several-screens.md,
//! T985). There is one today. Whoever needs windows asks one of two questions, by its name:
//! - **every window there is** ([`Comp::windows`]): a change of scale, the room, a window found by its
//!   number;
//! - **the windows in sight on a screen** ([`Comp::windows_shown`]): drawing, the pointer, the keyboard.

use std::{
    collections::HashMap,
    ops::{Index, IndexMut},
    time::{Duration, Instant},
};

use smithay::{
    backend::renderer::element::memory::MemoryRenderBuffer,
    desktop::Window,
    output::Output,
    reexports::{
        calloop::RegistrationToken,
        wayland_server::{backend::ObjectId, protocol::wl_surface::WlSurface},
    },
    utils::{Logical, Monotonic, Point, Rectangle, Time},
};

use crate::{
    render::FrameLog,
    state::{Comp, Zone},
};

/// Which screen is meant. A number is a screen's while it is there.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ScreenId(u8);

impl ScreenId {
    /// The screen the compositor starts with.
    pub const FIRST: ScreenId = ScreenId(0);
}

/// At most this many screens at once.
pub const SCREENS_MAX: usize = 8;

/// What is kept once for each screen.
pub struct ScreenState {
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
    /// The desktop's rounded corners (corners.rs): off until set. The pictures are this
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
}

impl ScreenState {
    /// A screen that has drawn nothing yet, so is owed its first frame.
    pub fn new(output: Output, now: Time<Monotonic>) -> ScreenState {
        let scale = output.current_scale().fractional_scale().ceil() as i32;
        ScreenState {
            output,
            frames: FrameLog::default(),
            dirty: true,
            render_queued: false,
            render_failures: 0,
            last_empty_pass: None,
            pass_began: now,
            overdue_timer: None,
            pace: crate::pace::Pace::new(),
            pace_timer: false,
            material_timer: false,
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
        }
    }
}

/// Every screen's own state, by its `ScreenId`. A field of `Comp` of its own, so that one screen's
/// can be written while the rest of the compositor is read.
pub struct Screens {
    /// The main one first.
    list: Vec<(ScreenId, ScreenState)>,
}

impl Screens {
    pub fn new(first: ScreenState) -> Screens {
        Screens { list: vec![(ScreenId::FIRST, first)] }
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
        ScreenId::FIRST
    }

    /// The screen a window is on: its room, its scale and its full screen are that one's.
    pub fn window_screen(&self, _window: &Window) -> ScreenId {
        ScreenId::FIRST
    }

    /// The screen any surface is on: a window's, a layer surface's, a popup's of either.
    pub fn surface_screen(&self, _surface: &WlSurface) -> ScreenId {
        ScreenId::FIRST
    }

    /// The screen a point of the plane lies on.
    pub fn screen_at(&self, _point: Point<f64, Logical>) -> ScreenId {
        ScreenId::FIRST
    }

    /// The screen the pointer is on.
    pub fn pointer_screen(&self) -> ScreenId {
        ScreenId::FIRST
    }

    /// Every window there is, back to front, but those yet to show their first picture (`unmapped`).
    pub fn windows(&self) -> impl DoubleEndedIterator<Item = &Window> + ExactSizeIterator {
        self.space.elements()
    }

    /// The windows in sight on `screen`, back to front. With one screen, and one desktop on it, that
    /// is every window, those dragged past its edge too.
    pub fn windows_shown(&self, _screen: ScreenId) -> impl DoubleEndedIterator<Item = &Window> + ExactSizeIterator {
        self.windows()
    }
}
