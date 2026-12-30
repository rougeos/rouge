//! What a capture shows of a window (T1139; kit/docs/proposals/hidden-from-captures.md): the mark
//! that keeps a surface, or parts of one, out of captures (`rouge_capture_v1`,
//! protocols/rouge-capture-v1.xml), and the one function that answers for each kind of capture.
//! **Whatever pictures a window asks here** (`Comp::capture_of`, or `shown` with a mark that a
//! picture carried along), so that none can forget the mark. Nothing captures yet.
//!
//! - **The surface's.** The mark is kept in the surface's double-buffered state, so it changes with
//!   the content it is about, and goes with the surface.
//! - **The window's** (`Comp::capture_mark`): its surfaces, subsurfaces and popups. A window is
//!   hidden as a whole when its own surface is, or that of a window it is a dialog of. A dialog's
//!   mark goes for no window above it.
//! - **A picture of what has gone** (leaving.rs) carries the mark its window had as it went.
//! - **Layer surfaces** are no windows: what captures the screen asks `mark_of_tree` for them.
//! - **Bounds.** One object a surface, `OBJECTS_MAX` a client, `RECTS_MAX` rectangles a region.

use std::{
    cell::Cell,
    collections::HashMap,
    iter::{once, successors},
};

use smithay::{
    backend::renderer::utils::RendererSurfaceStateUserData,
    desktop::{PopupKind, PopupManager, Window, utils::bbox_from_surface_tree},
    reexports::wayland_server::{
        Client, DataInit, DisplayHandle, New, Resource, Weak,
        backend::{ClientId, GlobalId},
        protocol::wl_surface::WlSurface,
    },
    utils::{Logical, Point, Rectangle},
    wayland::{
        Dispatch2, GlobalDispatch2,
        compositor::{Cacheable, RectangleKind, TraversalAction, get_region_attributes, with_states, with_surface_tree_downward},
        shell::xdg::XdgToplevelSurfaceData,
    },
};

use crate::state::Comp;

#[allow(non_upper_case_globals, non_camel_case_types, dead_code, unused_imports, clippy::all)]
mod proto {
    use smithay::reexports::wayland_server;
    use smithay::reexports::wayland_server::protocol::*;
    pub mod __interfaces {
        use smithay::reexports::wayland_server::backend as wayland_backend;
        use smithay::reexports::wayland_server::protocol::__interfaces::*;
        wayland_scanner::generate_interfaces!("protocols/rouge-capture-v1.xml");
    }
    use self::__interfaces::*;
    wayland_scanner::generate_server_code!("protocols/rouge-capture-v1.xml");
}
use proto::{
    rouge_capture_manager_v1::{self as mgr, RougeCaptureManagerV1},
    rouge_capture_v1::{self as capture, RougeCaptureV1},
};

/// The XML as an input of this file (see src/painter.rs).
const _PROTOCOL: &[u8] = include_bytes!("../protocols/rouge-capture-v1.xml");

/// The most rectangles a region may be made of.
pub const RECTS_MAX: usize = 64;
/// The most objects one client has at once.
pub const OBJECTS_MAX: usize = 256;

type Rect = Rectangle<i32, Logical>;

/// What the surface's client says of it.
#[derive(Clone, Default)]
struct Hidden {
    is_whole: bool,
    /// The parts, in surface coordinates.
    parts: Vec<Rect>,
}

impl Cacheable for Hidden {
    fn commit(&mut self, _: &DisplayHandle) -> Self {
        self.clone()
    }

    fn merge_into(self, into: &mut Self, _: &DisplayHandle) {
        *into = self;
    }
}

/// Whether the surface has an object (one at a time).
#[derive(Default)]
struct HasObject(Cell<bool>);

fn committed(surface: &WlSurface) -> Hidden {
    with_states(surface, |s| s.cached_state.get::<Hidden>().current().clone())
}

/// The kinds of capture, as the design's table has them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Capture {
    /// A recording, a shared screen or a remote session, the window's small previews in them too.
    Recording,
    /// The sharing of that one window.
    SharedWindow,
    /// A screenshot by another app or an agent, or the person's own of the screen or of an area.
    Screenshot,
    /// The person's own screenshot of that one window, picked in our tool.
    PickedByPerson,
    /// The picture kept for a restart (T426).
    Kept,
}

impl Capture {
    pub const ALL: [(Capture, &'static str); 5] = [
        (Capture::Recording, "recording"),
        (Capture::SharedWindow, "shared_window"),
        (Capture::Screenshot, "screenshot"),
        (Capture::PickedByPerson, "picked"),
        (Capture::Kept, "kept"),
    ];
}

/// What a capture shows of a window, its popups with it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Shown {
    AsItIs,
    /// The flat shape with the window's outline in its place, and in its popups' places.
    Shape,
    /// The window as it is, but for these rectangles, which are covered: in points from the window
    /// geometry's corner, and past it for a popup.
    Covered(Vec<Rect>),
    /// No picture of it at all: a kept picture is not taken (the frame alone stands for it), and a
    /// window that is offered for sharing is listed and cannot be picked.
    Nothing,
}

impl Shown {
    pub fn report(&self) -> serde_json::Value {
        match self {
            Shown::AsItIs => "as_it_is".into(),
            Shown::Shape => "shape".into(),
            Shown::Nothing => "nothing".into(),
            Shown::Covered(rects) => serde_json::json!({ "covered": rects.iter().map(|r| [r.loc.x, r.loc.y, r.size.w, r.size.h]).collect::<Vec<_>>() }),
        }
    }
}

/// What is hidden of a window.
///
/// The person's own "Hide in Captures" (step 3 of the design) is not built: it goes over `is_whole`,
/// both ways, where the mark is made (`Comp::capture_mark`). It never takes a part away: a password
/// is covered in every capture.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Mark {
    pub is_whole: bool,
    /// The parts that are hidden, in points from the window geometry's corner.
    pub parts: Vec<Rect>,
}

impl Mark {
    /// What is also hidden in a picture that has both.
    pub fn add(&mut self, other: &Mark) {
        self.is_whole |= other.is_whole;
        self.parts.extend_from_slice(&other.parts);
    }
}

/// What a `capture` of a window with `mark` shows: the design's table, in one place.
pub fn shown(mark: &Mark, capture: Capture) -> Shown {
    let covered = || if mark.parts.is_empty() { Shown::AsItIs } else { Shown::Covered(mark.parts.clone()) };
    if !mark.is_whole {
        return covered();
    }
    match capture {
        Capture::Recording | Capture::Screenshot => Shown::Shape,
        Capture::SharedWindow | Capture::Kept => Shown::Nothing,
        // Whoever points at one window means it.
        Capture::PickedByPerson => covered(),
    }
}

/// The hidden parts of `root` and its subsurfaces, added to `parts`, `root` being at `at`. A
/// surface below the root that is hidden as a whole is a part, with its own subsurfaces.
fn parts_of_tree(root: &WlSurface, at: Point<i32, Logical>, parts: &mut Vec<Rect>) {
    let mut whole = Vec::new();
    with_surface_tree_downward(
        root,
        at,
        |surface, states, &at| {
            let view = states.data_map.get::<RendererSurfaceStateUserData>().and_then(|d| d.lock().unwrap().view());
            // Not shown, and nothing of it is.
            let Some(view) = view else { return TraversalAction::SkipChildren };
            let at = at + view.offset;
            let hidden = states.cached_state.get::<Hidden>().current().clone();
            let size = Rectangle::from_size(view.dst);
            parts.extend(hidden.parts.iter().filter_map(|r| r.intersection(size)).map(|r| Rectangle::new(at + r.loc, r.size)));
            if hidden.is_whole && surface != root {
                whole.push((surface.clone(), at - view.offset));
            }
            TraversalAction::DoChildren(at)
        },
        |_, _, _| {},
        |_, _, _| true,
    );
    // (Outside the walk, which holds each surface's state.)
    parts.extend(whole.into_iter().map(|(surface, at)| bbox_from_surface_tree(&surface, at)));
}

/// What is hidden of a surface tree that is no window (a layer surface), from its own origin.
pub fn mark_of_tree(root: &WlSurface) -> Mark {
    let mut mark = Mark { is_whole: committed(root).is_whole, parts: Vec::new() };
    parts_of_tree(root, Point::default(), &mut mark.parts);
    mark
}

/// The hidden parts of a popup's surfaces and whether it is hidden as a whole, `at` its surface's
/// place from the window geometry's corner.
pub fn mark_of_popup(surface: &WlSurface, at: Point<i32, Logical>) -> Mark {
    let mut mark = Mark::default();
    if committed(surface).is_whole {
        mark.parts.push(bbox_from_surface_tree(surface, at));
    }
    parts_of_tree(surface, at, &mut mark.parts);
    mark
}

fn parent_surface(surface: &WlSurface) -> Option<WlSurface> {
    with_states(surface, |s| s.data_map.get::<XdgToplevelSurfaceData>().and_then(|d| d.lock().unwrap().parent.clone()))
}

/// Whether the window of `w`, or one that it is a dialog of, is hidden as a whole.
pub fn is_hidden_whole(w: &Window) -> bool {
    let Some(surface) = w.toplevel().map(|t| t.wl_surface().clone()) else { return false };
    // Both by what its app said (also of a parent that is not on the screen) and by what the
    // compositor holds it over (also another app's window, by a handle).
    let by_its_app = successors(Some(surface), parent_surface).take(64);
    let by_the_compositor = once(w.clone()).chain(crate::dialogs::parents(w)).filter_map(|w| Some(w.toplevel()?.wl_surface().clone()));
    by_its_app.chain(by_the_compositor).any(|s| s.alive() && committed(&s).is_whole)
}

impl Comp {
    /// What is hidden of a window now.
    pub fn capture_mark(&self, w: &Window) -> Mark {
        let mut mark = Mark { is_whole: is_hidden_whole(w), parts: Vec::new() };
        let Some(root) = w.toplevel().map(|t| t.wl_surface()) else { return mark };
        // In the app's points, from its surface's origin; an app drawn smaller has its own.
        let mut parts = Vec::new();
        parts_of_tree(root, Point::default(), &mut parts);
        let corner = crate::shape::sane_rect(w.geometry()).loc;
        for (popup, offset) in PopupManager::popups_for_surface(root) {
            let PopupKind::Xdg(ref xdg) = popup else { continue };
            let at = crate::render::popup_from(w, &popup, offset);
            if committed(xdg.wl_surface()).is_whole {
                parts.push(bbox_from_surface_tree(xdg.wl_surface(), at));
            }
            parts_of_tree(xdg.wl_surface(), at, &mut parts);
        }
        let (k, geometry) = (crate::app_scale::of_window(w), crate::app_scale::own(w).loc);
        mark.parts = parts
            .into_iter()
            .map(|r| crate::app_scale::rect_holding(crate::shape::sane_rect(r), corner, k))
            .map(|r| Rectangle::new(r.loc - geometry, r.size))
            .collect();
        mark
    }

    /// What a `capture` of the window `w` shows.
    pub fn capture_of(&self, w: &Window, capture: Capture) -> Shown {
        shown(&self.capture_mark(w), capture)
    }
}

pub struct CaptureGlobal {
    _global: GlobalId,
    /// Each client's objects.
    objects: HashMap<ClientId, usize>,
}

impl CaptureGlobal {
    pub fn new(dh: &DisplayHandle) -> CaptureGlobal {
        CaptureGlobal { _global: dh.create_global::<Comp, RougeCaptureManagerV1, _>(1, ManagerGlobal), objects: HashMap::new() }
    }
}

pub struct ManagerGlobal;
pub struct ManagerData;
/// An object's surface (none: one that was refused).
pub struct Object(Option<Weak<WlSurface>>);

impl Object {
    fn surface(&self) -> Option<WlSurface> {
        self.0.as_ref().and_then(|s| s.upgrade().ok())
    }
}

/// From the surface's next commit.
fn say(surface: &WlSurface, hidden: Hidden) {
    with_states(surface, |s| *s.cached_state.get::<Hidden>().pending() = hidden);
}

impl GlobalDispatch2<RougeCaptureManagerV1, Comp> for ManagerGlobal {
    fn bind(&self, _: &mut Comp, _: &DisplayHandle, _: &Client, res: New<RougeCaptureManagerV1>, init: &mut DataInit<'_, Comp>) {
        init.init(res, ManagerData);
    }
}

impl Dispatch2<RougeCaptureManagerV1, Comp> for ManagerData {
    fn request(
        &self,
        state: &mut Comp,
        client: &Client,
        res: &RougeCaptureManagerV1,
        req: mgr::Request,
        _: &DisplayHandle,
        init: &mut DataInit<'_, Comp>,
    ) {
        match req {
            mgr::Request::Destroy => {}
            mgr::Request::GetCapture { id, surface } => {
                let count = state.capture_global.objects.entry(client.id()).or_default();
                let is_taken = with_states(&surface, |s| {
                    s.data_map.insert_if_missing(HasObject::default);
                    s.data_map.get::<HasObject>().is_some_and(|h| h.0.get())
                });
                if is_taken {
                    init.init(id, Object(None));
                    res.post_error(mgr::Error::AlreadyExists, "the surface already has an object");
                    return;
                }
                if *count >= OBJECTS_MAX {
                    init.init(id, Object(None));
                    res.post_error(mgr::Error::TooMany, "too many objects of one client");
                    return;
                }
                *count += 1;
                with_states(&surface, |s| s.data_map.get::<HasObject>().inspect(|h| h.0.set(true)));
                init.init(id, Object(Some(surface.downgrade())));
            }
        }
    }
}

impl Dispatch2<RougeCaptureV1, Comp> for Object {
    fn request(&self, _: &mut Comp, _: &Client, res: &RougeCaptureV1, req: capture::Request, _: &DisplayHandle, _: &mut DataInit<'_, Comp>) {
        // (The destructor's work is `destroyed`'s, also for a client that goes.)
        let capture::Request::SetHidden { region, whole } = req else { return };
        if whole > 1 {
            res.post_error(capture::Error::BadWhole, "whole is neither 0 nor 1");
            return;
        }
        let rects = region.map(|r| get_region_attributes(&r).rects).unwrap_or_default();
        if rects.len() > RECTS_MAX {
            res.post_error(capture::Error::TooComplex, "a region of more than 64 rectangles");
            return;
        }
        let parts = rects
            .into_iter()
            .filter(|(kind, _)| matches!(kind, RectangleKind::Add))
            .map(|(_, r)| crate::shape::sane_rect(r))
            .filter(|r| !r.is_empty())
            .collect();
        if let Some(surface) = self.surface() {
            say(&surface, Hidden { is_whole: whole == 1, parts });
        }
    }

    fn destroyed(&self, state: &mut Comp, client: ClientId, _: &RougeCaptureV1) {
        if self.0.is_none() {
            return;
        }
        if let Some(n) = state.capture_global.objects.get_mut(&client) {
            *n -= 1;
            if *n == 0 {
                state.capture_global.objects.remove(&client);
            }
        }
        if let Some(surface) = self.surface() {
            with_states(&surface, |s| s.data_map.get::<HasObject>().inspect(|h| h.0.set(false)));
            say(&surface, Hidden::default());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Capture::{Kept, PickedByPerson, Recording, Screenshot, SharedWindow};

    fn rect() -> Rect {
        Rectangle::new((10, 20).into(), (100, 24).into())
    }

    fn mark(is_whole: bool, has_part: bool) -> Mark {
        Mark { is_whole, parts: has_part.then(rect).into_iter().collect() }
    }

    /// Every kind of capture of every mark: the design's table, cell by cell.
    #[test]
    fn what_a_capture_shows_is_the_designs_table() {
        let covered = || Shown::Covered(vec![rect()]);
        let table = [
            (Recording, [Shown::AsItIs, covered(), Shown::Shape, Shown::Shape]),
            (SharedWindow, [Shown::AsItIs, covered(), Shown::Nothing, Shown::Nothing]),
            (Screenshot, [Shown::AsItIs, covered(), Shown::Shape, Shown::Shape]),
            (PickedByPerson, [Shown::AsItIs, covered(), Shown::AsItIs, covered()]),
            (Kept, [Shown::AsItIs, covered(), Shown::Nothing, Shown::Nothing]),
        ];
        assert_eq!(table.len(), Capture::ALL.len());
        for (capture, want) in table {
            let marks = [mark(false, false), mark(false, true), mark(true, false), mark(true, true)];
            assert_eq!(marks.map(|m| shown(&m, capture)), want, "{capture:?}");
        }
    }

    #[test]
    fn a_picture_of_two_hides_what_either_does() {
        let mut both = mark(false, true);
        both.add(&mark(true, true));
        assert_eq!((both.is_whole, both.parts), (true, vec![rect(), rect()]));
    }
}
