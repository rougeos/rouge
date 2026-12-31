//! The material of a window or of a shell surface on our compositor (Linux): the elements marked
//! `is_window_material` are told to the compositor through its `rouge_material_v1` (desktop/
//! compositor/protocols/rouge-material-v1.xml; the compositor's side is desktop/compositor/src/
//! material.rs and src/blur.rs), which then draws a blur of what is behind the surface behind them.
//! The only file that names the protocol, as shape.rs is for the window's shape.
//!
//! Only for a window opened for our compositor's shape (shape.rs, `active`): the same compositor,
//! the same frameless window; and for the surfaces of a program that has shell surfaces, which has no
//! window (shell.rs, `active`). The compositor is told the marked elements' rectangles when they
//! change (whole points from the surface's top-left), and answers whether it draws the blur: that is
//! the `translucent` state (`Env::translucent`), for `translucent:` styles. A compositor that does
//! not offer the protocol, or does not draw it, leaves the state off, and the material's opaque form
//! is painted.
//!
//! What is told of each is kept by its slot ([`Made`]). The program's surfaces share one connection,
//! the renderer's own, with one manager and the compositor's one answer (`Link`), made with the first
//! that needs it and kept. Its events go to a queue of ours, which a thread of ours reads
//! (`kit-material`): the answer can change while nothing is drawn (the blur turned off or on), and
//! every surface that was told anything then draws again.
//!
//! What differs in a shell surface (docs/shell-surfaces.md, "The material"):
//! - Its corners are the element's own, told with its rectangle, where a window's outline cuts the
//!   window's. Where the compositor does not draw such corners ([`corner_of`]) the surface keeps the
//!   opaque form, and one line says so.
//! - There is no background of ours under it to leave out, and no opaque region: it is transparent
//!   wherever its elements paint nothing, and the renderer declares none of it opaque.
//! - It goes with no word from the renderer, where a window's release is told (`windows::released`).
//!   One that goes to another display is shown by another surface, maybe at the same address, and one
//!   of the display's size has nothing built between the two. So the renderer's number of it
//!   (`OverlayHandle::wayland_surface`) is asked before each use: to tell anything of a surface that
//!   is gone would end the connection.
//! - A frame may be built before its surface is there. It has the opaque form, and once it is drawn
//!   the view runs again.
//! - A marked element that has an entrance or an exit is seen on its way, which no rectangle tells: it
//!   fades, grows, has a blurred edge, and one that leaves is no longer in our tree. So the whole
//!   surface is told once, with the opacity of the tint (`set_tint`, version 3; T2491), and the
//!   compositor shows the blur as far as each pixel of ours is painted with it ([`Made::follows`]). The
//!   elements then paint their own background, which has no color of the wallpaper's. A compositor
//!   without it is told rectangles, as for any other.
//!
//! Its background is the compositor's to paint, where it offers to (`rouge_material_v1`, version
//! 2; T815): the marked element's resolved background is told with its rectangle and left
//! unpainted, in the translucent form and in the opaque one, and the compositor paints it, tinted
//! by the wallpaper's color. Nothing of that color comes back to us, and a picture an app makes of
//! its own window does not have the background in it. The element paints its own, as it does
//! everywhere else, when the compositor could not paint the same: a background that is not one
//! plain color, or that changes or arrives on a curve; two marked elements with two backgrounds;
//! any frame in which it moves on a curve; and, in a window, a rectangle between whole points, which
//! our background beside it would not meet ([`fill_of`]). In a shell surface nothing of ours is
//! beside it: there such a rectangle, as of a plate centered in an odd room, is told rounded.
//!
//! From the first frame. The frame being built that first has a marked element opens our objects
//! ([`before_build`]), so the compositor's answer is known before that frame is painted: the
//! first frame with the material shows the blur, never the opaque form first.
//!
//! With its own frame. The rectangles are told before the frame that has them is painted, so that
//! they go with its commit ([`before_build`]): told after it, one frame would show the tint over what
//! is behind the window as it is, not blurred, wherever the material just came (a window made wider,
//! a panel that jumps). That needs to know where the material will be drawn: where it is laid out,
//! unless it moves there on a curve. Then it is told after each drawn frame, one frame late.
//!
//! A popup of a window (popups.rs: a menu that leaves its window) is a surface of its own, with an
//! object of its own, kept by its window's slot and its overlay's node. Our compositor draws the blur
//! behind the popups of a window, not behind those of a layer surface: only a window's are told
//! ([`popups_blurred`]). The menu is the whole content, inset in the surface by the margin of its
//! shadow, told as soon as the popup is there, before its first buffer, and again from the layout of
//! each new size, so that it goes with the frame of that size. It paints no background here: the menu
//! paints its own tint over the blur, or the opaque form where there is none (paint.rs). Our object
//! is destroyed before we close a popup: what was told is double-buffered, so the last frame's blur
//! stays in the picture the compositor fades out. A popup the compositor dismisses has lost its
//! surface by the time we hear of it, and its object, inert then, may still be destroyed.
//!
//! Nothing of ours lies under the material. The background the backend paints behind every
//! window's content (view.rs) would hide the blur: the tint would be mixed with it. While the
//! window is translucent, or its material the compositor's to paint, it is painted beside the
//! material only ([`Ground`]), where an app that
//! marks a part of its window may paint nothing. In a frame where the material moves on a curve it
//! is left out whole: where the material will be drawn on its way is not known, and a frame of
//! the background under it would flash.
//!
//! What is opaque. Such a window opens with alpha (window.rs), so that its material's tint is
//! translucent over the blur; it still tells the compositor what is opaque, on its surface, with
//! the same commit as the rectangles, so that the compositor need not draw what is behind it:
//! - painted by us in the opaque form: the whole window, less its corners (the compositor's);
//! - translucent, or painted by the compositor: the window less the material's rectangles, once they and the window's size
//!   are what they were at the frame before and our background is painted beside them; while
//!   they change, nothing (the smaller when one must lag); and from the opaque form to the
//!   translucent one, nothing first, a frame before the translucent form is painted, so that no
//!   translucent pixel is ever declared opaque.
//!
//! The renderer leaves the region to us (`Window::set_host_owns_opaque_region`, the fork's
//! patch `host-opaque-region`): it is told only when it changes. Something that may move the
//! material (a batch of the app's applied, a new size) clears it before that frame is drawn, so
//! that the clear goes with that frame's own commit (`layout_may_change`).

use std::cell::{Cell, RefCell};
use std::collections::HashMap;

use kit_core::NodeId;
use kit_core::style::{CornerCurve, Env, Style};
use kit_core::tree::{Node, Tree};
use rune::{Cx, El, Live};

use crate::host::{Host, Slot};
use crate::windows::PerWindow;

/// The protocol's bound: at most 16 rectangles a surface.
const RECTS_MAX: usize = 16;
/// The largest radius of a rectangle's corners the protocol takes, in points.
const CORNER_MAX: f32 = 32.0;
/// The whole of a surface, whatever its size: the compositor cuts what it is told to the surface.
const WHOLE: [i32; 5] = [0, 0, 65536, 65536, 0];

/// A marked element. Rectangles are in window points; one with no area: not yet.
pub(crate) struct Part {
    /// As drawn, written by the renderer as it paints.
    pub(crate) drawn: Live<[f32; 4]>,
    /// As laid out for the frame last built.
    laid: [f32; 4],
    /// Its corners' radius as it is told ([`Mark::corner`]).
    pub(crate) corner: Option<i32>,
    /// It lands at once where it is laid out: nothing moves it there on a curve.
    pub(crate) lands: bool,
    /// The last drawn frame had it where it was laid out.
    at_rest: bool,
}

impl Part {
    pub(crate) fn new() -> Self {
        Part { drawn: Live::new([0.0; 4]), laid: [0.0; 4], corner: Some(0), lands: false, at_rest: false }
    }

    /// Whether the frame being built draws it at `to`, where it is laid out.
    fn is_drawn_at(&self, to: &[f32; 4]) -> bool {
        let drawn = self.drawn.get();
        !has_area(&drawn) || is_near(&drawn, to) || (self.lands && self.at_rest)
    }

    /// It is laid out as `mark` for the frame being built; whether that is where the frame draws it.
    pub(crate) fn lay(&mut self, mark: &Mark) -> bool {
        (self.laid, self.lands, self.corner) = (mark.to, mark.lands, mark.corner);
        self.is_drawn_at(&mark.to)
    }

    /// Once the frame is drawn.
    pub(crate) fn is_now_drawn(&mut self) {
        self.at_rest = is_near(&self.drawn.get(), &self.laid);
    }

    /// Where the last frame drew it: as laid out for one that is there (what is drawn may be moved to whole
    /// pixels).
    #[cfg_attr(not(target_os = "linux"), allow(dead_code))]
    pub(crate) fn seen(&self) -> [f32; 4] {
        if self.at_rest { self.laid } else { self.drawn.get() }
    }
}

/// The material of a window or a shell surface, as last built.
#[derive(Default)]
struct Made {
    /// Its marked elements.
    parts: RefCell<HashMap<NodeId, Part>>,
    /// Its size, in points.
    size: Cell<(f32, f32)>,
    /// A window's own background was not painted wherever the material is not ([`Ground`]).
    is_ground_missing: Cell<bool>,
    /// The blur follows what the shell surface paints: the opacity of its tint, once told and for as
    /// long as the surface lives, as an element that leaves is painted after it left the tree.
    follows: Cell<Option<u8>>,
    /// Our objects for its surface, and what the compositor was told of it.
    #[cfg(target_os = "linux")]
    marked: crate::shape::Held<wl::Marked>,
}

thread_local! {
    static MADE: PerWindow<Made> = const { PerWindow::new() };
    static TOO_MANY: Cell<bool> = const { Cell::new(false) };
    /// It was said that a material's corners are not drawn by the compositor.
    static CORNERS_SAID: Cell<bool> = const { Cell::new(false) };
}

fn of(slot: Slot) -> std::rc::Rc<Made> {
    MADE.with(|all| all.of(slot))
}

/// Whether what this program shows may have the material: windows opened for our compositor's shape,
/// or shell surfaces.
fn is_offered_here() -> bool {
    crate::shape::active() || crate::shell::active()
}

/// Whether our compositor draws the blur behind the popups of the window `slot`, by its last answer.
/// False for a shell surface (the compositor keeps a layer surface's popup request and does not draw
/// it), on another compositor and on macOS. A change of the answer runs the view again (`answered`).
#[cfg(feature = "overlay-surfaces")]
pub(crate) fn popups_blurred(slot: Slot) -> bool {
    #[cfg(target_os = "linux")]
    return !crate::shell::active() && wl::popups_blurred(slot);
    #[cfg(not(target_os = "linux"))]
    {
        let _ = slot;
        false
    }
}

/// The corners a popup's content is told with, if it is a material: it asks for a blur of what is
/// behind it, with corners the compositor draws ([`corner_of`]).
#[cfg(feature = "overlay-surfaces")]
pub(crate) fn popup_corner(st: &Style) -> Option<i32> {
    st.bblur?;
    corner_of(st)
}

/// A popup's content as it is told: `size` points, `margin` in from its surface's corner, with
/// corners of `corner`; none without them.
#[cfg(all(feature = "overlay-surfaces", target_os = "linux"))]
fn popup_rects(margin: f32, size: [f32; 2], corner: Option<i32>) -> Vec<[i32; 5]> {
    rounded(corner.map(|c| ([margin, margin, size[0], size[1]], c)).into_iter())
}

/// Popup `id` of the window `slot` was opened, and its surface (the renderer's `wl_display` and
/// `wl_surface`) has no buffer yet: told now, the first frame has its blur.
#[cfg(all(feature = "overlay-surfaces", target_os = "linux"))]
pub(crate) fn popup_opened(slot: Slot, id: NodeId, wayland: (*mut std::ffi::c_void, *mut std::ffi::c_void), margin: f32, size: [f32; 2], corner: Option<i32>) {
    if !crate::shell::active() && corner.is_some() {
        wl::popup_opened(slot, id, wayland, popup_rects(margin, size, corner));
    }
}

/// The content of popup `id` was laid out, in its popup's own frame: told before that is committed.
#[cfg(all(feature = "overlay-surfaces", target_os = "linux"))]
pub(crate) fn popup_laid(slot: Slot, id: NodeId, margin: f32, size: [f32; 2], corner: Option<i32>) {
    wl::popup_laid(slot, id, popup_rects(margin, size, corner));
}

/// Popup `id` of the window `slot` goes: our object for it first.
#[cfg(feature = "overlay-surfaces")]
pub(crate) fn popup_gone(slot: Slot, id: NodeId) {
    crate::capture::popups_gone(|at| at == (slot, id));
    #[cfg(target_os = "linux")]
    wl::popups_gone(|at| at == (slot, id));
    #[cfg(not(target_os = "linux"))]
    let _ = (slot, id);
}

/// Every popup of the window `slot` goes: our objects for them first.
#[cfg(feature = "overlay-surfaces")]
pub(crate) fn popups_gone(slot: Slot) {
    crate::capture::popups_gone(|(at, _)| at == slot);
    #[cfg(target_os = "linux")]
    wl::popups_gone(|(at, _)| at == slot);
    #[cfg(not(target_os = "linux"))]
    let _ = slot;
}

/// A further window's goes with it, and a shell surface's as it is closed, while its surface is there.
pub(crate) fn forget(slot: Slot) {
    released(slot);
    MADE.with(|all| all.forget(slot));
}

/// The surface of `slot` is about to be destroyed: our object for it goes first (a window's:
/// `windows::released`).
pub(crate) fn released(slot: Slot) {
    #[cfg(feature = "overlay-surfaces")]
    popups_gone(slot);
    #[cfg(target_os = "linux")]
    drop(of(slot).marked.borrow_mut().take());
    #[cfg(not(target_os = "linux"))]
    let _ = slot;
}

/// The most rectangles the opaque region is made of; past it, nothing is declared opaque.
const OPAQUE_MAX: usize = 64;

/// A node as it is built: when it is marked, its drawn rectangle published. `lands`: it has no
/// curve to move on, its own or one it follows.
pub(crate) fn element(e: El, slot: Slot, n: &Node, id: NodeId, lands: bool) -> El {
    if !is_offered_here() || !crate::shape::on_window_thread() {
        return e;
    }
    let made = of(slot);
    let mut parts = made.parts.borrow_mut();
    if !n.props.is_window_material {
        parts.remove(&id);
        return e;
    }
    let part = parts.entry(id).or_insert_with(Part::new);
    part.lands = lands;
    e.drawn_rect_into(&part.drawn)
}

/// The marked elements that `h` draws, those of the frame being built.
fn marked<'a>(h: &'a Host, tree: &'a Tree) -> impl Iterator<Item = (&'a NodeId, &'a Node)> {
    let is_in_it = |id: NodeId| tree.root_of(id).is_some_and(|root| h.draws(root));
    tree.nodes.iter().map(|(id, n)| (id, &**n)).filter(move |(id, n)| n.props.is_window_material && is_in_it(**id))
}

/// A marked element of the frame being built.
pub(crate) struct Mark {
    id: NodeId,
    /// Where it is laid out, in window points.
    pub(crate) to: [f32; 4],
    /// It lands there at once: no curve of its own, nor one it follows.
    lands: bool,
    /// Its background as `0xRRGGBBAA`, when it is one plain color, whole from its first frame and
    /// changing at once.
    fill: Option<u32>,
    /// Its corners' radius as it is told: none in a window, whose outline cuts it. In a shell surface
    /// its own, or None where the compositor does not draw such corners ([`corner_of`]).
    corner: Option<i32>,
    /// The opacity of its background, if that is one plain color that shows what is behind it.
    tint: Option<u8>,
    /// It has an entrance or an exit.
    comes_and_goes: bool,
}

impl Mark {
    /// None: not laid out, or of no area.
    pub(crate) fn of(h: &Host, cx: &Cx<Host>, env: &Env, id: NodeId, n: &Node) -> Option<Mark> {
        let to = cx.window_layout(&n.key).filter(has_area)?;
        let p = &n.props;
        let (env, flow) = crate::view::way_down(h, id, *env);
        let (st, _) = h.overrides().effective_style(&h.tree(), id, &env);
        let plan = kit_core::motion::plan(p, &st, flow);
        let is_whole = plan.change.is_none() && plan.enter.is_none() && plan.exit.is_none() && p.matched.is_none() && p.bind.is_none();
        let color = st.fill.as_ref().filter(|_| is_plain(&st)).map(|f| f.resolve(env.dark)).filter(|c| c.a > 0);
        let fill = color.filter(|_| is_whole);
        Some(Mark {
            id,
            to,
            lands: plan.layout.is_none() && p.matched.is_none(),
            fill: fill.map(|c| u32::from_be_bytes([c.r, c.g, c.b, c.a])),
            corner: if crate::shell::active() { corner_of(&st) } else { Some(0) },
            tint: color.map(|c| c.a).filter(|a| *a < 255),
            comes_and_goes: plan.enter.is_some() || plan.exit.is_some(),
        })
    }
}

/// The corners of a style as the compositor draws them: one radius of whole points for the four,
/// at most [`CORNER_MAX`], as continuous corners. None: it draws no such corners.
fn corner_of(st: &Style) -> Option<i32> {
    let [r, others @ ..] = st.corners.unwrap_or([st.radius.unwrap_or(0.0); 4]);
    let is_drawn = r == 0.0 || (st.curve == Some(CornerCurve::Continuous) && r.fract() == 0.0 && (0.0..=CORNER_MAX).contains(&r));
    (is_drawn && others.iter().all(|o| *o == r)).then_some(r as i32)
}

/// The background the compositor is told to paint for the marked elements: theirs, when they have
/// one and the same. In a window it is put exactly where they would paint it, or not at all. In a
/// shell surface it is where the blur is, on the rounded rectangle, at most half a point off.
fn fill_of(marks: &[Mark]) -> Option<u32> {
    let first = marks.first()?.fill?;
    // Past the bound the compositor is not told where all of them are.
    (marks.len() <= RECTS_MAX && marks.iter().all(|m| m.fill == Some(first) && (crate::shell::active() || is_on_points(&m.to)))).then_some(first)
}

/// The opacity of the tint that the blur is to follow: some marked element comes and goes, and each
/// paints one. The least of them, so that the blur is whole at rest under every one.
fn follow_of(marks: &[Mark]) -> Option<u8> {
    let is_needed = marks.iter().any(|m| m.comes_and_goes);
    let tints: Option<Vec<u8>> = marks.iter().map(|m| m.tint).collect();
    tints.filter(|_| is_needed)?.into_iter().min()
}

/// Whether nothing of a style paints its background but one color, the same in every state the
/// renderer draws on its own.
fn is_plain(st: &Style) -> bool {
    let states = [&st.hover, &st.press, &st.group_press, &st.adjacent_press];
    st.grad.is_none() && st.opacity.is_none_or(|o| o >= 1.0) && states.into_iter().flatten().all(|s| s.fill.is_none() && s.grad.is_none() && s.opacity.is_none())
}

/// Whether a rectangle is told as it is laid out: on whole points.
fn is_on_points(r: &[f32; 4]) -> bool {
    r.iter().all(|v| (v - v.round()).abs() < 1.0 / 64.0)
}

/// Where the window's own background is painted in the frame being built.
pub(crate) enum Ground {
    /// Behind everything, as in any window: it has no material, or paints an opaque one itself.
    Whole,
    /// In these rectangles (x, y, width, height), beside the material; none in a frame where
    /// the material moves on a curve.
    Beside(Vec<[i32; 4]>),
}

/// The material of the frame being built. In `env`, whether the compositor draws the blur, by its
/// answer as last handed to the view (`translucent`), and whether it paints the material's background
/// (`material_filled`); what it needs for either is told for that frame's own commit. The first frame
/// with a marked element asks for it here, before anything of it is painted. Returns where the
/// window's own background goes; a shell surface has none.
///
/// The material's place is read from the layout, which settles before the frame is painted
/// (`Cx::window_layout`: the view runs again in the same commit when what it read moved).
pub(crate) fn before_build(h: &Host, cx: &Cx<Host>, env: &mut Env) -> Ground {
    if !is_offered_here() {
        return Ground::Whole;
    }
    let (slot, made) = (h.slot, of(h.slot));
    made.is_ground_missing.set(false);
    let has_some = marked(h, &h.tree()).next().is_some();
    let Offer { is_blurred, can_fill, can_follow } = offered(slot, &made, has_some);
    env.translucent = is_blurred;
    if !is_blurred && !can_fill {
        return Ground::Whole;
    }
    let marks: Vec<Mark> = marked(h, &h.tree()).filter_map(|(id, n)| Mark::of(h, cx, env, *id, n)).collect();
    if can_follow && is_blurred {
        // (In the opaque form nothing is told anew: the compositor draws no blur, and keeps what it was told.)
        made.follows.set(follow_of(&marks).or(made.follows.get()));
    }
    if can_follow && let Some(tint) = made.follows.get() {
        follow(slot, &made, tint);
        return Ground::Whole;
    }
    if marks.is_empty() {
        // Not laid out yet, or none any more.
        tell(slot, &made, (!has_some).then(Vec::new), None);
        return Ground::Whole;
    }
    let is_known = lay(&made, &marks);
    if marks.iter().any(|m| m.corner.is_none()) {
        if !CORNERS_SAID.replace(true) {
            eprintln!(
                "kit: shell surface {}: its material keeps its opaque form: the corners the compositor draws are continuous, with one radius of at most {CORNER_MAX} whole points",
                crate::shell::name_of(slot).unwrap_or_default()
            );
        }
        env.translucent = false;
        tell(slot, &made, Some(Vec::new()), None);
        return Ground::Whole;
    }
    let fill = if can_fill && is_known { fill_of(&marks) } else { None };
    if !is_blurred && fill.is_none() {
        // The opaque form, painted by the elements.
        tell(slot, &made, None, None);
        return Ground::Whole;
    }
    if !is_known {
        // Told as drawn, after the frame (`frame_drawn`).
        tell(slot, &made, None, None);
        made.is_ground_missing.set(true);
        return Ground::Beside(Vec::new());
    }
    let beside = if crate::shell::active() {
        Some(Vec::new())
    } else {
        let holes: Vec<[i32; 4]> = marks.iter().map(|m| grown(&m.to)).collect();
        less(vec![[0, 0, env.width.ceil() as i32, env.height.ceil() as i32]], &holes)
    };
    // In too many parts: painted whole, as nothing is then declared opaque either, and the
    // material over it by its elements.
    let fill = fill.filter(|_| beside.is_some());
    tell(slot, &made, Some(rounded(marks.iter().map(|m| (m.to, m.corner.unwrap_or(0))))), fill);
    env.material_filled = fill.is_some();
    beside.map_or(Ground::Whole, Ground::Beside)
}

/// Where the marked elements are laid out for the frame being built, kept for [`Part`]; whether
/// that is where the frame draws them.
fn lay(made: &Made, marks: &[Mark]) -> bool {
    let mut parts = made.parts.borrow_mut();
    marks.iter().fold(true, |is_known, mark| {
        let Some(part) = parts.get_mut(&mark.id) else { return is_known };
        part.lay(mark) && is_known
    })
}

/// What the compositor does in the frame being built.
#[derive(Default)]
struct Offer {
    /// It draws the blur.
    is_blurred: bool,
    /// It paints a material's background when told it.
    can_fill: bool,
    /// Its blur follows what the surface paints when told its tint (a shell surface's alone).
    can_follow: bool,
}

/// `opens`: our objects are made when there are none.
fn offered(slot: Slot, made: &Made, opens: bool) -> Offer {
    #[cfg(target_os = "linux")]
    return wl::offered(slot, made, opens);
    #[cfg(not(target_os = "linux"))]
    {
        let _ = (slot, made, opens);
        Offer::default()
    }
}

/// For the frame being built: the material's rectangles, when they are known, and the background
/// the compositor paints there (None: the elements paint theirs).
fn tell(slot: Slot, made: &Made, rects: Option<Vec<[i32; 5]>>, fill: Option<u32>) {
    #[cfg(target_os = "linux")]
    if wl::tell_for_frame(slot, made, rects, fill) {
        // It may be all that changes, and the renderer draws no frame for what it does not paint:
        // one is asked, whose commit carries it.
        crate::drawers::draw_anyway(slot);
    }
    #[cfg(not(target_os = "linux"))]
    let _ = (slot, made, rects, fill);
}

/// For the frame being built: the blur follows what the surface paints, whose tint has that opacity.
fn follow(slot: Slot, made: &Made, tint: u8) {
    #[cfg(target_os = "linux")]
    if wl::follow_for_frame(slot, made, tint) {
        crate::drawers::draw_anyway(slot);
    }
    #[cfg(not(target_os = "linux"))]
    let _ = (slot, made, tint);
}

pub(crate) fn has_area(r: &[f32; 4]) -> bool {
    r[2] > 0.0 && r[3] > 0.0
}

fn is_near(a: &[f32; 4], b: &[f32; 4]) -> bool {
    a.iter().zip(b).all(|(a, b)| (a - b).abs() <= 0.5)
}

/// A rectangle grown to whole points.
fn grown(r: &[f32; 4]) -> [i32; 4] {
    let (x0, y0, x1, y1) = (r[0].floor(), r[1].floor(), (r[0] + r[2]).ceil(), (r[1] + r[3]).ceil());
    [x0 as i32, y0 as i32, (x1 - x0) as i32, (y1 - y0) as i32]
}

/// After the tree of a window or a shell surface is built: forget the nodes that left it.
pub(crate) fn after_build(h: &Host) {
    if !is_offered_here() {
        return;
    }
    let (tree, made) = (h.tree(), of(h.slot));
    made.parts.borrow_mut().retain(|id, _| tree.nodes.get(id).is_some_and(|n| n.props.is_window_material) && tree.root_of(*id).is_some_and(|root| h.draws(root)));
    if let Some(env) = h.env.get()
        && made.size.replace((env.width, env.height)) != (env.width, env.height)
    {
        // A new size: the material may move in the frame being built.
        layout_may_change(h.slot);
    }
}

/// What the app changed may move the material in the frame about to be drawn (a batch applied,
/// a new size): while what is behind it shows there, the opaque region is cleared now, on the window's
/// thread before that frame is drawn, so that the clear goes with that frame's commit; it is
/// declared again once two frames agree (`frame_drawn`).
pub(crate) fn layout_may_change(slot: Slot) {
    #[cfg(target_os = "linux")]
    if crate::shape::active() {
        wl::clear_opaque(&of(slot));
    }
    #[cfg(not(target_os = "linux"))]
    let _ = slot;
}

#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
/// The marked rectangles as last drawn, grown to whole points (what the opaque region leaves out).
fn covered(made: &Made) -> Vec<[i32; 4]> {
    made.parts.borrow().values().map(|p| p.drawn.get()).filter(has_area).map(|r| grown(&r)).collect()
}

#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
/// What a window of `size` points is opaque in: all of it less its corners (squares of `radius`),
/// less `holes`; none past `OPAQUE_MAX` rectangles.
fn opaque(size: (f32, f32), radius: u32, holes: &[[i32; 4]]) -> Vec<[i32; 4]> {
    let (w, h) = (size.0.floor() as i32, size.1.floor() as i32);
    let r = radius as i32;
    if w <= 0 || h <= 0 {
        return Vec::new();
    }
    let whole = if r > 0 && w > 2 * r && h > 2 * r {
        vec![[r, 0, w - 2 * r, r], [0, r, w, h - 2 * r], [r, h - r, w - 2 * r, r]]
    } else if r > 0 {
        Vec::new()
    } else {
        vec![[0, 0, w, h]]
    };
    less(whole, holes).unwrap_or_default()
}

/// `rects` less `holes`; none past `OPAQUE_MAX` rectangles.
fn less(mut rects: Vec<[i32; 4]>, holes: &[[i32; 4]]) -> Option<Vec<[i32; 4]>> {
    for hole in holes {
        rects = rects.into_iter().flat_map(|a| subtract(a, *hole)).collect();
        if rects.len() > OPAQUE_MAX {
            return None;
        }
    }
    Some(rects)
}

/// `a` less `b`: at most four rectangles (x, y, width, height).
fn subtract(a: [i32; 4], b: [i32; 4]) -> Vec<[i32; 4]> {
    let (ax0, ay0, ax1, ay1) = (a[0], a[1], a[0].saturating_add(a[2]), a[1].saturating_add(a[3]));
    let (bx0, by0, bx1, by1) = (b[0], b[1], b[0].saturating_add(b[2]), b[1].saturating_add(b[3]));
    let (ix0, iy0, ix1, iy1) = (ax0.max(bx0), ay0.max(by0), ax1.min(bx1), ay1.min(by1));
    if ix0 >= ix1 || iy0 >= iy1 {
        return vec![a];
    }
    let mut out = Vec::new();
    if ay0 < iy0 {
        out.push([ax0, ay0, ax1 - ax0, iy0 - ay0]);
    }
    if iy1 < ay1 {
        out.push([ax0, iy1, ax1 - ax0, ay1 - iy1]);
    }
    if ax0 < ix0 {
        out.push([ax0, iy0, ix0 - ax0, iy1 - iy0]);
    }
    if ix1 < ax1 {
        out.push([ix1, iy0, ax1 - ix1, iy1 - iy0]);
    }
    out
}

#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
/// The marked rectangles as last drawn ([`Part::seen`]), as they are told. None of them where one has
/// corners the compositor does not draw. The whole surface where the blur follows what is painted.
fn current(made: &Made) -> Vec<[i32; 5]> {
    if made.follows.get().is_some() {
        return vec![WHOLE];
    }
    let as_drawn = |p: &Part| Some((p.seen(), p.corner?));
    let all: Option<Vec<_>> = made.parts.borrow().values().map(as_drawn).collect();
    rounded(all.unwrap_or_default().into_iter())
}

#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
/// Rectangles with their corners' radius as they are told: in whole points (x, y, width, height,
/// radius), in a stable order; at most `RECTS_MAX`.
fn rounded(rects: impl Iterator<Item = ([f32; 4], i32)>) -> Vec<[i32; 5]> {
    let mut rects: Vec<[i32; 5]> = rects
        .filter(|(r, _)| has_area(r))
        .map(|(r, corner)| {
            let (x0, y0, x1, y1) = (r[0].round(), r[1].round(), (r[0] + r[2]).round(), (r[1] + r[3]).round());
            [x0 as i32, y0 as i32, (x1 - x0) as i32, (y1 - y0) as i32, corner]
        })
        .filter(|r| r[2] > 0 && r[3] > 0)
        .collect();
    rects.sort();
    rects.dedup();
    if rects.len() > RECTS_MAX {
        TOO_MANY.with(|said| {
            if !said.replace(true) {
                eprintln!("kit: {} elements are the window's material, over the {RECTS_MAX} the compositor takes; the first {RECTS_MAX} are told", rects.len());
            }
        });
        rects.truncate(RECTS_MAX);
    }
    rects
}

/// After each drawn frame of a window or a shell surface: the rectangles told when they are not those
/// told for the frame (`before_build`), and the compositor's answer read. A change of either asks for
/// one more frame (whose commit carries the rectangles); a change of the answer also runs the view
/// again, for `translucent:` styles.
pub(crate) fn frame_drawn(slot: Slot) {
    if !is_offered_here() {
        return;
    }
    let made = of(slot);
    made.parts.borrow_mut().values_mut().for_each(Part::is_now_drawn);
    #[cfg(target_os = "linux")]
    {
        let (told, changed) = wl::declare(slot, &made);
        if !told && !changed {
            return;
        }
        let Some(d) = crate::drawers::of_slot(slot) else { return };
        d.update_if(move |_: &mut Host, tx: &mut rune::Tx| {
            if changed {
                // The view reads the answer itself (`before_build`).
                tx.instant();
            }
            if told {
                // Drawn even with nothing changed (present.rs): its commit carries the rectangles.
                tx.after_presented(|_h: &mut Host, _o, _tx: &mut rune::Tx| {});
            }
            true
        });
    }
}

/// The compositor's answer changed (wl's reading thread). A surface may be drawing nothing: each that
/// was told anything draws a frame, after which `frame_drawn` hands the answer to its view (a
/// window's a frame later still when it turns translucent: the opaque region goes first).
#[cfg(target_os = "linux")]
fn answered() {
    let Some(h) = crate::HANDLE.get() else { return };
    // What is kept of each is on the drawing thread.
    h.app.update_if(|_: &mut Host, _: &mut rune::Tx| {
        let all = MADE.with(PerWindow::all);
        all.iter().filter(|(_, made)| made.marked.borrow().is_some()).for_each(|(slot, _)| crate::drawers::draw_anyway(*slot));
        // The form a menu paints in its popup is the view's: a window with an open one runs it again.
        #[cfg(feature = "overlay-surfaces")]
        for d in wl::popup_slots().into_iter().filter_map(crate::drawers::of_slot) {
            d.update_if(|_: &mut Host, tx: &mut rune::Tx| {
                tx.instant();
                true
            });
        }
        false
    });
}

/// The inspect interface's `window` request: what was last told, the compositor's answer, and how
/// often material that shows what is behind it was told only after the frame that drew it
/// (`late`); the background the compositor paints (`fill`, null: the elements paint theirs); and the
/// opacity of the tint its blur follows (`tint`, null: it is whole in the rectangles).
/// In an app of shell surfaces, that of each surface that has some, by its name.
pub(crate) fn report(slot: Slot) -> serde_json::Value {
    #[cfg(not(target_os = "linux"))]
    let _ = slot;
    #[cfg(target_os = "linux")]
    if crate::shell::active() {
        let all = MADE.with(PerWindow::all);
        return all.iter().filter_map(|(slot, made)| Some((crate::shell::name_of(*slot)?, wl::report(*slot, made)?))).collect();
    } else if let Some(told) = wl::report(slot, &of(slot)) {
        return told;
    }
    serde_json::Value::Null
}

#[cfg(target_os = "linux")]
mod wl {
    use std::cell::Cell;
    #[cfg(feature = "overlay-surfaces")]
    use std::collections::HashMap;
    use std::ffi::c_void;
    use std::ptr::NonNull;
    use std::rc::Rc;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicU8, Ordering};

    use rune::OverlayHandle;
    use wayland_client::backend::{Backend, ObjectId};
    use wayland_client::globals::{GlobalListContents, registry_queue_init};
    use wayland_client::protocol::{wl_compositor::WlCompositor, wl_region::WlRegion, wl_registry, wl_surface::WlSurface};
    use wayland_client::{Connection, Dispatch, Proxy, QueueHandle, delegate_noop};

    use rune_window::platform::wayland::WindowExtWayland;

    use super::{Made, Offer};
    #[cfg(feature = "overlay-surfaces")]
    use kit_core::NodeId;
    use crate::host::{Host, Slot};
    use crate::shape::Held;
    use crate::{shell, windows};

    #[allow(non_upper_case_globals, non_camel_case_types, dead_code, unused_imports, clippy::all)]
    mod proto {
        use wayland_client;
        use wayland_client::protocol::*;
        pub mod __interfaces {
            use wayland_client::backend as wayland_backend;
            use wayland_client::protocol::__interfaces::*;
            wayland_scanner::generate_interfaces!("../../../desktop/compositor/protocols/rouge-material-v1.xml");
        }
        use self::__interfaces::*;
        wayland_scanner::generate_client_code!("../../../desktop/compositor/protocols/rouge-material-v1.xml");
    }
    use proto::rouge_material_manager_v1::{self as mgr, RougeMaterialManagerV1};
    use proto::rouge_material_v1::RougeMaterialV1;

    /// The XML as an input of this file, so a change to it rebuilds the crate.
    const _PROTOCOL: &[u8] = include_bytes!("../../../../desktop/compositor/protocols/rouge-material-v1.xml");

    /// The program's, on the renderer's own connection: made with the first surface that needs it, and
    /// kept, as the connection is.
    struct Link {
        conn: Connection,
        /// The compositor's answer as the reading thread last had it: 0 not yet, 1 off, 2 on.
        answer: Arc<AtomicU8>,
        manager: RougeMaterialManagerV1,
        compositor: WlCompositor,
        qh: QueueHandle<Answer>,
    }

    thread_local! {
        static LINK: Held<Rc<Link>> = Held::default();
        /// The connection could not give us our objects: not asked again.
        static GAVE_UP: Cell<bool> = const { Cell::new(false) };
    }

    /// The compositor's answer: whether it draws the blur.
    struct Answer {
        shared: Arc<AtomicU8>,
        /// Whether a change is handed on at once (on the reading thread; at the first roundtrip, the
        /// drawing thread reads the answer itself).
        wake: bool,
    }

    impl Dispatch<RougeMaterialManagerV1, ()> for Answer {
        fn event(s: &mut Self, _: &RougeMaterialManagerV1, e: mgr::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
            let mgr::Event::State { drawn } = e;
            let v = if drawn != 0 { 2 } else { 1 };
            if s.shared.swap(v, Ordering::AcqRel) != v && s.wake {
                super::answered();
            }
        }
    }
    delegate_noop!(Answer: ignore RougeMaterialV1);
    delegate_noop!(Answer: ignore WlSurface);
    delegate_noop!(Answer: ignore WlCompositor);
    delegate_noop!(Answer: ignore WlRegion);

    impl Dispatch<wl_registry::WlRegistry, GlobalListContents> for Answer {
        fn event(_: &mut Self, _: &wl_registry::WlRegistry, _: wl_registry::Event, _: &GlobalListContents, _: &Connection, _: &QueueHandle<Self>) {}
    }

    impl Link {
        fn open(display: NonNull<c_void>) -> Option<Link> {
            // SAFETY: the renderer's `wl_display` for its event loop, which outlives what it shows;
            // we never close it (a connection made from a foreign display does not).
            let backend = unsafe { Backend::from_foreign_display(display.as_ptr().cast()) };
            let conn = Connection::from_backend(backend);
            let (globals, mut queue) = registry_queue_init::<Answer>(&conn).ok()?;
            let qh = queue.handle();
            let manager: RougeMaterialManagerV1 = globals.bind(&qh, 1..=3, ()).ok()?;
            let compositor: WlCompositor = globals.bind(&qh, 1..=4, ()).ok()?;
            // The compositor's answer comes with the bind: read it now, so that the first
            // frames already know which form to paint.
            let shared = Arc::new(AtomicU8::new(0));
            let mut answer = Answer { shared: shared.clone(), wake: false };
            queue.roundtrip(&mut answer).ok()?;
            // Then on a thread of ours, which reads the connection with the renderer's own
            // (the library's prepared reads), and hands each change on.
            answer.wake = true;
            std::thread::Builder::new()
                .name("kit-material".into())
                .spawn(move || {
                    while queue.blocking_dispatch(&mut answer).is_ok() {}
                    // The connection is lost, and the renderer may be closing its display now: the
                    // queue is not destroyed on it (shape.rs, `Held`).
                    std::mem::forget(queue);
                })
                .ok()?;
            Some(Link { conn, answer: shared, manager, compositor, qh })
        }

        /// The program's, made when there is none.
        fn get(display: NonNull<c_void>) -> Option<Rc<Link>> {
            LINK.with(|link| {
                let mut link = link.borrow_mut();
                if link.is_none() {
                    *link = Link::open(display).map(Rc::new);
                }
                link.clone()
            })
        }

        /// Whether the compositor draws the blur, by its last answer.
        fn draws(&self) -> bool {
            self.answer.load(Ordering::Acquire) == 2
        }
    }

    /// Our objects for a surface, and what the compositor was told of it.
    pub(super) struct Marked {
        link: Rc<Link>,
        at: At,
        material: RougeMaterialV1,
        rects: Option<Vec<[i32; 5]>>,
        /// The background told, which the compositor paints; None: the elements paint theirs.
        fill: Option<u32>,
        /// The tint's opacity told, which the blur follows.
        tint: Option<u8>,
        /// How many times the rectangles changed after a frame that is not opaque there.
        late: u64,
        /// The answer last handed to the view (the form it paints).
        drawn: bool,
    }

    /// The renderer's surface it is for.
    enum At {
        Window(Window),
        /// The renderer's overlay, kept as one that is closing is no longer in shell.rs's table, and its
        /// number of the surface.
        Shell(OverlayHandle<Host>, u64),
    }

    /// A window's surface, and what is declared opaque of it.
    struct Window {
        surface_ptr: NonNull<c_void>,
        surface: WlSurface,
        /// The opaque region was cleared for the translucent form, which is handed to the view
        /// at the next frame.
        cleared: bool,
        /// The window's size and the material's rectangles at the frame before.
        #[allow(clippy::type_complexity, reason = "a size and its rectangles, compared as one")]
        last: Option<((f32, f32), Vec<[i32; 4]>)>,
        /// The opaque region as last told; None: not yet.
        opaque: Option<Vec<[i32; 4]>>,
    }

    impl Marked {
        /// For the surface `slot` is shown in now. None: it is not there. Some of None: we could not
        /// have our objects.
        fn open(slot: Slot) -> Option<Option<Marked>> {
            if shell::active() {
                let overlay = shell::of_slot(slot)?;
                let (display, surface, number) = overlay.wayland_surface()?;
                return Some(Marked::new(display, surface, |_| At::Shell(overlay, number)));
            }
            // None once it is released: its surface, and our object with it, are gone.
            let window = windows::native(slot)?;
            let (display, surface_ptr) = window.wayland_display_ptr().zip(window.wayland_surface_ptr())?;
            Some(Marked::new(display, surface_ptr, |surface| {
                // The window's opaque region is ours from now on (the renderer sets it no more).
                if !window.set_host_owns_opaque_region(true) {
                    eprintln!("kit: the window is not transparent; its material keeps the opaque form's region");
                }
                At::Window(Window { surface_ptr, surface, cleared: false, last: None, opaque: None })
            }))
        }

        /// `surface`: live, as the renderer has just said.
        fn new(display: NonNull<c_void>, surface: NonNull<c_void>, at: impl FnOnce(WlSurface) -> At) -> Option<Marked> {
            let link = Link::get(display)?;
            // What is told of it later is told once [`Marked::is_there`] has said that it is there.
            let surface = surface_of(&link, surface)?;
            let material = link.manager.get_material(&surface, &link.qh, ());
            // At once: nothing was declared opaque on this surface yet.
            let drawn = link.draws();
            Some(Marked { at: at(surface), link, material, rects: None, fill: None, tint: None, late: 0, drawn })
        }

        /// Whether the surface it is for is still the one `slot` is shown in. Of one that is gone
        /// nothing may be told (the protocol's `gone`): only the drop may come after it.
        fn is_there(&self, slot: Slot) -> bool {
            match &self.at {
                At::Window(w) => windows::native(slot).and_then(|n| n.wayland_surface_ptr()) == Some(w.surface_ptr),
                At::Shell(overlay, number) => overlay.wayland_surface().is_some_and(|(_, _, now)| now == *number),
            }
        }

        /// The material's rectangles, set for the surface's next commit; whether they changed.
        fn tell(&mut self, rects: Vec<[i32; 5]>) -> bool {
            if self.rects.as_ref() == Some(&rects) {
                return false;
            }
            set_rects(&self.material, &rects);
            self.rects = Some(rects);
            true
        }

        /// The background the compositor paints over the material, set for the surface's next
        /// commit; whether it changed.
        fn tell_fill(&mut self, fill: Option<u32>) -> bool {
            if self.fill == fill {
                return false;
            }
            // Only told where it is taken (`offered`), so the request is there.
            self.material.set_fill(fill.unwrap_or(0));
            if self.fill.is_none()
                && let At::Window(w) = &mut self.at
            {
                // Not our pixels any more, in this very commit: nothing of them is opaque.
                w.set_opaque(&self.link, Vec::new());
                w.last = None;
            }
            self.fill = fill;
            true
        }

        /// The tint that the blur follows, set for the surface's next commit; whether it changed. Only
        /// told where it is taken (`offered`).
        fn tell_tint(&mut self, tint: u8) -> bool {
            let is_new = self.tint != Some(tint);
            if is_new {
                self.material.set_tint(tint.into());
                self.tint = Some(tint);
            }
            is_new
        }

        /// Whether what is behind the surface shows where the material is.
        fn is_seen_through(&self) -> bool {
            self.drawn || self.fill.is_some()
        }

        fn flush(&self) {
            let _ = self.link.conn.flush();
        }

        /// After a drawn frame: the compositor's answer, handed to the view if it changed (a window's a
        /// frame late when it turns translucent), and what is opaque of a window for the next commit
        /// (the module's rule). `is_new`: made after the frame was painted. Returns (a frame is wanted,
        /// the answer changed).
        fn declare(&mut self, slot: Slot, made: &Made, is_new: bool) -> (bool, bool) {
            let answer = self.link.draws();
            let At::Window(w) = &mut self.at else {
                return (false, std::mem::replace(&mut self.drawn, answer) != answer);
            };
            let mut want = false;
            // The form handed to the view: to opaque at once (its pixels are all opaque, the
            // region may stay smaller for a frame); to translucent once the region is cleared.
            let changed = match (self.drawn, answer) {
                (true, false) => {
                    self.drawn = false;
                    w.cleared = false;
                    Some(false)
                }
                (false, true) if w.cleared => {
                    self.drawn = true;
                    w.cleared = false;
                    Some(true)
                }
                (false, true) => {
                    w.cleared = true;
                    want = true;
                    None
                }
                // Made after the frame was painted (a window with no material in it): the
                // answer is new to the view.
                (true, true) if is_new => Some(true),
                _ => None,
            };
            let is_seen_through = self.drawn || self.fill.is_some();
            // The opaque region for the next commit.
            let (size, radius, covered) = (made.size.get(), crate::shape::radius(slot), super::covered(made));
            let now = (size, covered);
            let steady = w.last.as_ref() == Some(&now);
            let opaque = if w.cleared || changed == Some(true) {
                Vec::new()
            } else if changed == Some(false) {
                // The opaque form is painted from the next frame: the whole window a frame later.
                want = true;
                w.opaque.clone().unwrap_or_default()
            } else if !is_seen_through {
                super::opaque(size, radius, &[])
            } else if steady && !made.is_ground_missing.get() {
                super::opaque(size, radius, &now.1)
            } else {
                Vec::new()
            };
            if is_seen_through && !steady {
                // Changing (or just cleared): none now, and a frame to see it hold still.
                want = true;
            }
            // A new region goes out with a commit: one frame for it.
            want |= w.set_opaque(&self.link, opaque);
            w.last = Some(now);
            (want, changed.is_some())
        }
    }

    impl Drop for Marked {
        fn drop(&mut self) {
            self.material.destroy();
            self.flush();
        }
    }

    /// Our object for an open popup, and what was told of it.
    #[cfg(feature = "overlay-surfaces")]
    struct Popup {
        link: Rc<Link>,
        material: RougeMaterialV1,
        rects: Vec<[i32; 5]>,
    }

    #[cfg(feature = "overlay-surfaces")]
    impl Popup {
        fn tell(&mut self, rects: Vec<[i32; 5]>) {
            if self.rects != rects {
                set_rects(&self.material, &rects);
                self.rects = rects;
                let _ = self.link.conn.flush();
            }
        }
    }

    #[cfg(feature = "overlay-surfaces")]
    impl Drop for Popup {
        fn drop(&mut self) {
            self.material.destroy();
            let _ = self.link.conn.flush();
        }
    }

    #[cfg(feature = "overlay-surfaces")]
    thread_local! {
        /// By their window's slot and their overlay's node; kept as the windows' are.
        static POPUPS: Held<HashMap<(Slot, NodeId), Popup>> = Held::default();
    }

    #[cfg(feature = "overlay-surfaces")]
    pub(super) fn popups_blurred(slot: Slot) -> bool {
        if GAVE_UP.get() {
            return false;
        }
        let Some(display) = windows::native(slot).and_then(|w| w.wayland_display_ptr()) else { return false };
        let link = Link::get(display);
        // Without the protocol: not asked again.
        GAVE_UP.set(link.is_none());
        link.is_some_and(|l| l.draws())
    }

    #[cfg(feature = "overlay-surfaces")]
    pub(super) fn popup_opened(slot: Slot, id: NodeId, (display, surface): (*mut c_void, *mut c_void), rects: Vec<[i32; 5]>) {
        // The last one of this node goes before the new object is made.
        popups_gone(|at| at == (slot, id));
        let (Some(display), Some(surface)) = (NonNull::new(display), NonNull::new(surface)) else { return };
        let Some(link) = Link::get(display) else { return };
        let Some(surface) = surface_of(&link, surface) else { return };
        let material = link.manager.get_material(&surface, &link.qh, ());
        let mut popup = Popup { link, material, rects: Vec::new() };
        popup.tell(rects);
        POPUPS.with(|all| all.borrow_mut().get_or_insert_default().insert((slot, id), popup));
    }

    #[cfg(feature = "overlay-surfaces")]
    pub(super) fn popup_laid(slot: Slot, id: NodeId, rects: Vec<[i32; 5]>) {
        POPUPS.with(|all| {
            // In the popup's own frame, so its surface is there.
            if let Some(popup) = all.borrow_mut().as_mut().and_then(|all| all.get_mut(&(slot, id))) {
                popup.tell(rects);
            }
        });
    }

    #[cfg(feature = "overlay-surfaces")]
    pub(super) fn popups_gone(is_gone: impl Fn((Slot, NodeId)) -> bool) {
        POPUPS.with(|all| {
            if let Some(all) = all.borrow_mut().as_mut() {
                all.retain(|at, _| !is_gone(*at));
            }
        });
    }

    /// The windows with an open popup we have an object for.
    #[cfg(feature = "overlay-surfaces")]
    pub(super) fn popup_slots() -> std::collections::BTreeSet<Slot> {
        POPUPS.with(|all| all.borrow().as_ref().map(|all| all.keys().map(|(slot, _)| *slot).collect()).unwrap_or_default())
    }

    /// The renderer's live `wl_surface`, as ours to name in a request.
    fn surface_of(link: &Link, surface: NonNull<c_void>) -> Option<WlSurface> {
        // SAFETY: the renderer has just said that the surface is there, and it is used on the thread
        // that draws it: a window's until it is released, a popup's or a shell surface's only here
        // (what is told of it later is told of our own object).
        let id = unsafe { ObjectId::from_ptr(WlSurface::interface(), surface.as_ptr().cast()) }.ok()?;
        WlSurface::from_id(&link.conn, id).ok()
    }

    fn set_rects(material: &RougeMaterialV1, rects: &[[i32; 5]]) {
        material.set_rects(rects.iter().flatten().flat_map(|v| v.to_ne_bytes()).collect());
    }

    impl Window {
        /// The window's opaque region, set for its next commit (a frame is asked by the caller);
        /// whether it changed.
        fn set_opaque(&mut self, link: &Link, rects: Vec<[i32; 4]>) -> bool {
            if self.opaque.as_ref() == Some(&rects) {
                return false;
            }
            if rects.is_empty() {
                self.surface.set_opaque_region(None);
            } else {
                let region = link.compositor.create_region(&link.qh, ());
                for r in &rects {
                    region.add(r[0], r[1], r[2], r[3]);
                }
                self.surface.set_opaque_region(Some(&region));
                region.destroy();
            }
            self.opaque = Some(rects);
            true
        }
    }

    /// Our objects for the surface as it is now, made when there are none for it; whether they were
    /// made here.
    fn open(slot: Slot, marked: &mut Option<Marked>) -> bool {
        if GAVE_UP.get() || marked.as_ref().is_some_and(|m| m.is_there(slot)) {
            return false;
        }
        *marked = None;
        let Some(new) = Marked::open(slot) else { return false };
        if new.is_none() {
            GAVE_UP.set(true);
            eprintln!("kit: the material could not be told to the compositor; it keeps its opaque form");
        }
        *marked = new;
        marked.is_some()
    }

    pub(super) fn offered(slot: Slot, made: &Made, opens: bool) -> Offer {
        let mut marked = made.marked.borrow_mut();
        if opens {
            open(slot, &mut marked);
        }
        let Some(m) = marked.as_mut().filter(|m| m.is_there(slot)) else { return Offer::default() };
        let is_shell = matches!(m.at, At::Shell(..));
        if is_shell {
            // Nothing was declared opaque of it: the answer is handed at once.
            m.drawn = m.link.draws();
        }
        let version = m.link.manager.version();
        Offer { is_blurred: m.drawn, can_fill: version >= 2, can_follow: is_shell && version >= 3 }
    }

    /// The blur follows what the surface paints, told before the frame being built is painted; whether
    /// that is new.
    pub(super) fn follow_for_frame(slot: Slot, made: &Made, tint: u8) -> bool {
        let mut marked = made.marked.borrow_mut();
        let Some(m) = marked.as_mut().filter(|m| m.is_there(slot)) else { return false };
        // (Both told, always.)
        let is_new = m.tell(vec![super::WHOLE]) | m.tell_tint(tint);
        if is_new {
            m.flush();
        }
        is_new
    }

    /// The rectangles of the frame being built, when they are known, and the background the
    /// compositor paints there, told before it is painted: they go with its commit. Whether the
    /// background changed.
    pub(super) fn tell_for_frame(slot: Slot, made: &Made, rects: Option<Vec<[i32; 5]>>, fill: Option<u32>) -> bool {
        let mut marked = made.marked.borrow_mut();
        let Some(m) = marked.as_mut().filter(|m| m.is_there(slot)) else { return false };
        let is_moved = rects.is_some_and(|r| m.tell(r));
        let is_filled = m.tell_fill(fill);
        if is_moved || is_filled {
            m.flush();
        }
        is_filled
    }

    /// After a drawn frame: the compositor's answer and what is opaque ([`Marked::declare`]), and the
    /// rectangles as drawn, told if they changed. Returns (a frame is wanted, the answer changed).
    pub(super) fn declare(slot: Slot, made: &Made) -> (bool, bool) {
        // A window's are made though it has no material: what is opaque of it is told with them. A
        // shell surface declares nothing opaque.
        if shell::active() && made.parts.borrow().is_empty() {
            return (false, false);
        }
        let mut marked = made.marked.borrow_mut();
        let is_new = open(slot, &mut marked);
        let Some(m) = marked.as_mut() else { return (false, false) };
        if is_new && matches!(m.at, At::Shell(..)) {
            // Its surface was not there as the frame was built: the view runs again, and tells.
            return (false, true);
        }
        let (mut want, changed) = m.declare(slot, made, is_new);
        if m.tell(super::current(made)) {
            want = true;
            m.late += u64::from(m.is_seen_through());
        }
        m.flush();
        (want, changed)
    }

    /// While a window is seen through with an opaque region: none, now (`super::layout_may_change`).
    pub(super) fn clear_opaque(made: &Made) {
        let Ok(mut marked) = made.marked.try_borrow_mut() else { return };
        let Some(m) = marked.as_mut().filter(|m| m.is_seen_through()) else { return };
        let At::Window(w) = &mut m.at else { return };
        if w.opaque.as_ref().is_some_and(|o| !o.is_empty()) {
            // The frame the change is for carries it: none asked here.
            w.set_opaque(&m.link, Vec::new());
            w.last = None;
            m.flush();
        }
    }

    /// What was last told, for `super::report`: with the opaque region of a window, or the renderer's
    /// number of a shell surface.
    pub(super) fn report(slot: Slot, made: &Made) -> Option<serde_json::Value> {
        let marked = made.marked.borrow();
        let m = marked.as_ref().filter(|m| m.is_there(slot))?;
        let fill = m.fill.map(|f| format!("#{f:08x}"));
        let mut told = serde_json::json!({ "rects": m.rects.as_deref().unwrap_or_default(), "drawn": m.drawn, "late": m.late, "fill": fill, "tint": m.tint });
        match &m.at {
            At::Window(w) => told["opaque"] = serde_json::json!(w.opaque.as_deref().unwrap_or_default()),
            At::Shell(_, number) => told["surface"] = serde_json::json!(number),
        }
        Some(told)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn area(v: &[[i32; 4]]) -> i64 {
        v.iter().map(|r| i64::from(r[2]) * i64::from(r[3])).sum()
    }

    #[test]
    fn a_window_without_material_is_opaque_but_its_corners() {
        let o = opaque((640.0, 400.0), 18, &[]);
        assert_eq!(area(&o), 640 * 400 - 4 * 18 * 18);
        assert_eq!(opaque((640.0, 400.0), 0, &[]), vec![[0, 0, 640, 400]]);
    }

    #[test]
    fn the_material_is_never_in_the_opaque_region() {
        let holes = [[0, 0, 200, 400], [500, 40, 140, 300]];
        let o = opaque((640.0, 400.0), 18, &holes);
        let hit = |x: i32, y: i32, r: &[i32; 4]| x >= r[0] && x < r[0] + r[2] && y >= r[1] && y < r[1] + r[3];
        for y in 0..400 {
            for x in 0..640 {
                let inside = o.iter().filter(|r| hit(x, y, r)).count();
                assert!(inside <= 1, "({x}, {y}) twice");
                if holes.iter().any(|h| hit(x, y, h)) {
                    assert_eq!(inside, 0, "({x}, {y}) is material");
                }
            }
        }
        assert_eq!(area(&o), 640 * 400 - 200 * 400 - 140 * 300 - 2 * 18 * 18);
    }

    #[test]
    fn a_part_is_told_with_its_frame_unless_it_moves_on_a_curve() {
        let (from, to) = ([0.0, 0.0, 640.0, 400.0], [0.0, 0.0, 720.0, 400.0]);
        let part = |drawn, lands, at_rest| Part { drawn: Live::new(drawn), laid: from, lands, at_rest, ..Part::new() };
        assert!(part([0.0; 4], false, false).is_drawn_at(&to), "its first frame");
        assert!(part(from, true, true).is_drawn_at(&to), "it lands at once");
        assert!(!part(from, false, true).is_drawn_at(&to), "it moves on a curve");
        assert!(!part(from, true, false).is_drawn_at(&to), "it was drawn elsewhere than laid out");
        assert!(part(to, false, true).is_drawn_at(&to), "it did not move");
    }

    #[test]
    fn the_compositor_paints_only_what_it_can_paint_the_same() {
        let mark = |to: [f32; 4], fill: Option<u32>| Mark { id: 1, to, lands: true, fill, corner: Some(0), tint: None, comes_and_goes: false };
        let (whole, side) = ([0.0, 0.0, 640.0, 400.0], [0.0, 38.0, 200.0, 362.0]);
        let (chrome, other) = (Some(0xe5e5e5ff), Some(0x181818ff));
        assert_eq!(fill_of(&[]), None);
        assert_eq!(fill_of(&[mark(whole, chrome)]), chrome);
        assert_eq!(fill_of(&[mark(whole, chrome), mark(side, chrome)]), chrome);
        assert_eq!(fill_of(&[mark(whole, None)]), None, "not a plain color");
        assert_eq!(fill_of(&[mark(whole, chrome), mark(side, None)]), None, "one of the two is not");
        assert_eq!(fill_of(&[mark(whole, chrome), mark(side, other)]), None, "two colors");
        assert_eq!(fill_of(&[mark([0.0, 0.0, 640.5, 400.0], chrome)]), None, "between points");
        let many: Vec<Mark> = (0..17).map(|i| mark([i as f32 * 10.0, 0.0, 10.0, 10.0], chrome)).collect();
        assert_eq!(fill_of(&many[..16]), chrome);
        assert_eq!(fill_of(&many), None, "past the protocol's bound");
    }

    #[test]
    fn the_blur_follows_what_comes_and_goes() {
        let mark = |tint, comes_and_goes| Mark { id: 1, to: [0.0, 0.0, 360.0, 90.0], lands: true, fill: None, corner: None, tint, comes_and_goes };
        assert_eq!(follow_of(&[]), None);
        assert_eq!(follow_of(&[mark(Some(214), false)]), None, "a plate that is there or not");
        assert_eq!(follow_of(&[mark(Some(214), true), mark(Some(214), true)]), Some(214));
        assert_eq!(follow_of(&[mark(Some(217), true), mark(Some(180), false)]), Some(180), "whole at rest under both");
        assert_eq!(follow_of(&[mark(Some(214), true), mark(None, false)]), None, "one is no plain tint");
    }

    #[test]
    fn a_plain_background_is_one_color_in_every_state() {
        let st = |v: serde_json::Value| serde_json::from_value::<Style>(v).unwrap();
        assert!(is_plain(&st(serde_json::json!({"fill": "#e5e5e5"}))));
        assert!(is_plain(&st(serde_json::json!({"fill": "#e5e5e5", "hover": {"pt": 2}}))));
        assert!(!is_plain(&st(serde_json::json!({"fill": "#e5e5e5", "opacity": 0.5}))));
        assert!(!is_plain(&st(serde_json::json!({"fill": "#e5e5e5", "hover": {"fill": "#ffffff"}}))));
        assert!(!is_plain(&st(serde_json::json!({"fill": "#e5e5e5", "press": {"opacity": 0.5}}))));
    }

    #[test]
    fn corners_are_told_only_where_the_compositor_draws_the_same() {
        let corner = |v: serde_json::Value| corner_of(&serde_json::from_value::<Style>(v).unwrap());
        assert_eq!(corner(serde_json::json!({})), Some(0));
        assert_eq!(corner(serde_json::json!({"radius": 18, "curve": "continuous"})), Some(18));
        assert_eq!(corner(serde_json::json!({"corners": [18, 18, 18, 18], "curve": "continuous"})), Some(18));
        assert_eq!(corner(serde_json::json!({"radius": 18})), None, "a corner of a circle");
        assert_eq!(corner(serde_json::json!({"radius": 33, "curve": "continuous"})), None, "past the protocol's bound");
        assert_eq!(corner(serde_json::json!({"radius": 17.5, "curve": "continuous"})), None, "between points");
        assert_eq!(corner(serde_json::json!({"corners": [18, 18, 0, 0], "curve": "continuous"})), None, "two radii");
    }

    #[test]
    fn too_many_holes_declare_nothing() {
        let holes: Vec<[i32; 4]> = (0..40).map(|i| [i * 15 + 3, i * 9 + 2, 4, 4]).collect();
        assert!(opaque((640.0, 400.0), 0, &holes).is_empty());
    }

    #[test]
    fn what_is_declared_opaque_is_within_the_background() {
        let panel = grown(&[40.3, 195.0, 199.4, 119.5]);
        assert_eq!(panel, [40, 195, 200, 120]);
        let ground = less(vec![[0, 0, 640, 400]], &[panel]).unwrap();
        assert_eq!(area(&ground), 640 * 400 - 200 * 120);
        assert!(ground.iter().all(|r| subtract(*r, panel) == vec![*r]), "{ground:?}");
        for r in opaque((640.0, 400.0), 18, &[panel]) {
            assert_eq!(less(vec![r], &ground), Some(Vec::new()), "{r:?}");
        }
        // A window that is all material has no background of ours.
        assert_eq!(less(vec![[0, 0, 640, 400]], &[[0, 0, 640, 400]]), Some(Vec::new()));
    }
}
