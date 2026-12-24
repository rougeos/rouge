//! The window's material on our compositor (Linux): the elements marked `is_window_material` are
//! told to the compositor through its `rouge_material_v1` (desktop/compositor/protocols/
//! rouge-material-v1.xml; the compositor's side is desktop/compositor/src/material.rs and
//! src/blur.rs), which then draws a blur of what is behind the window behind them. The only file
//! that names the protocol, as shape.rs is for the window's shape.
//!
//! Only for a window opened for our compositor's shape (shape.rs, `active`): the same compositor,
//! the same frameless window. The compositor is told the marked elements' rectangles when they
//! change (whole points from the window's top-left; it cuts them to the window's rounded
//! outline), and answers whether it draws the blur: that is the window's `translucent` state
//! (`Env::translucent`), for `translucent:` styles. A compositor that does not offer the protocol,
//! or does not draw it, leaves the state off, and the material's opaque form is painted.
//!
//! Each window has objects of its own, made on the renderer's Wayland connection for the window's
//! surface (`windows::native`), and made again when it is opened again. Their events go to a queue
//! of ours, which a thread of ours reads (`kit-material`): the compositor's answer can change while
//! the window draws nothing (its blur turned off or on), and the view is then run again at once.
//!
//! Its background is the compositor's to paint, where it offers to (`rouge_material_v1`, version
//! 2; T815): the marked element's resolved background is told with its rectangle and left
//! unpainted, in the translucent form and in the opaque one, and the compositor paints it, tinted
//! by the wallpaper's color. Nothing of that color comes back to us, and a picture an app makes of
//! its own window does not have the background in it. The element paints its own, as it does
//! everywhere else, when the compositor could not paint the same: a background that is not one
//! plain color, that changes or arrives on a curve, or that lies between whole points; two marked
//! elements with two backgrounds; and any frame in which it moves on a curve ([`fill_of`]).
//!
//! From the first frame. The frame being built that first has a marked element opens our objects
//! ([`is_translucent`]), so the compositor's answer is known before that frame is painted: the
//! first frame with the material shows the blur, never the opaque form first.
//!
//! With its own frame. The rectangles are told before the frame that has them is painted, so that
//! they go with its commit ([`ground`]): told after it, one frame would show the tint over what is
//! behind the window as it is, not blurred, wherever the material just came (a window made wider,
//! a panel that jumps). That needs to know where the material will be drawn: where it is laid out,
//! unless it moves there on a curve. Then it is told after each drawn frame, one frame late.
//!
//! Nothing of ours lies under the material. The background the backend paints behind every
//! window's content (view.rs) would hide the blur: the tint would be mixed with it. While the
//! window is translucent, or its material the compositor's to paint, it is painted beside the
//! material only ([`ground`]), where an app that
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
//! The renderer leaves the region to us (`set_host_owns_opaque_region`, the fork's patch `host-opaque-region`): it is told only when it changes. Something that may move the
//! material (a batch of the app's applied, a new size) clears it before that frame is drawn, so
//! that the clear goes with that frame's own commit (`layout_may_change`).

use std::cell::{Cell, RefCell};
use std::collections::HashMap;

use kit_core::NodeId;
use kit_core::style::{Env, Style};
use kit_core::tree::{Node, Tree};
use rune::{Cx, El, Live};

use crate::host::{Host, Slot};
use crate::windows::PerWindow;

/// The protocol's bound: at most 16 rectangles a surface.
const RECTS_MAX: usize = 16;

/// A marked element. Rectangles are in window points; one with no area: not yet.
struct Part {
    /// As drawn, written by the renderer as it paints.
    drawn: Live<[f32; 4]>,
    /// As laid out for the frame last built.
    laid: [f32; 4],
    /// It lands at once where it is laid out: nothing moves it there on a curve.
    lands: bool,
    /// The last drawn frame had it where it was laid out.
    at_rest: bool,
}

impl Part {
    fn new() -> Self {
        Part { drawn: Live::new([0.0; 4]), laid: [0.0; 4], lands: false, at_rest: false }
    }

    /// Whether the frame being built draws it at `to`, where it is laid out.
    fn is_drawn_at(&self, to: &[f32; 4]) -> bool {
        let drawn = self.drawn.get();
        !has_area(&drawn) || is_near(&drawn, to) || (self.lands && self.at_rest)
    }
}

/// A window's material, as last built.
#[derive(Default)]
struct Made {
    /// Its marked elements.
    parts: RefCell<HashMap<NodeId, Part>>,
    /// The window's size, in points.
    size: Cell<(f32, f32)>,
    /// Its own background was not painted wherever the material is not ([`ground`]).
    is_ground_missing: Cell<bool>,
}

thread_local! {
    static MADE: PerWindow<Made> = const { PerWindow::new() };
    static TOO_MANY: Cell<bool> = const { Cell::new(false) };
}

fn of(slot: Slot) -> std::rc::Rc<Made> {
    MADE.with(|all| all.of(slot))
}

/// A further window's goes with it.
pub(crate) fn forget(slot: Slot) {
    MADE.with(|all| all.forget(slot));
    #[cfg(target_os = "linux")]
    wl::forget(slot);
}

/// The most rectangles the opaque region is made of; past it, nothing is declared opaque.
const OPAQUE_MAX: usize = 64;

/// A node as it is built: when it is marked, its drawn rectangle published. `lands`: it has no
/// curve to move on, its own or one it follows.
pub(crate) fn element(e: El, slot: Slot, n: &Node, id: NodeId, lands: bool) -> El {
    if !crate::shape::active() || !crate::shape::on_window_thread() {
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

/// Whether the frame being built is translucent (`Env::translucent`): the compositor draws the
/// blur, by its answer as last handed to the view. A window's first frame with a marked element
/// asks for it here, before anything of it is painted.
pub(crate) fn is_translucent(h: &Host) -> bool {
    #[cfg(target_os = "linux")]
    if crate::shape::active() {
        if marked(h, &h.tree()).next().is_some() {
            wl::open_for_window(h.slot);
        }
        return wl::drawn(h.slot);
    }
    #[cfg(not(target_os = "linux"))]
    let _ = h;
    false
}

/// A marked element of the frame being built.
struct Mark {
    id: NodeId,
    /// Where it is laid out, in window points.
    to: [f32; 4],
    /// It lands there at once: no curve of its own, nor one it follows.
    lands: bool,
    /// Its background as `0xRRGGBBAA`, when it is one plain color, whole from its first frame and
    /// changing at once.
    fill: Option<u32>,
}

impl Mark {
    /// None: not laid out, or of no area.
    fn of(h: &Host, cx: &Cx<Host>, env: &Env, id: NodeId, n: &Node) -> Option<Mark> {
        let to = cx.window_layout(&n.key).filter(has_area)?;
        let p = &n.props;
        let (env, flow) = crate::view::way_down(h, id, *env);
        let (st, _) = h.overrides().effective_style(&h.tree(), id, &env);
        let plan = kit_core::motion::plan(p, &st, flow);
        let is_whole = plan.change.is_none() && plan.enter.is_none() && plan.exit.is_none() && p.matched.is_none() && p.bind.is_none();
        let fill = st.fill.as_ref().filter(|_| is_whole && is_plain(&st)).map(|f| f.resolve(env.dark)).filter(|c| c.a > 0);
        Some(Mark { id, to, lands: plan.layout.is_none() && p.matched.is_none(), fill: fill.map(|c| u32::from_be_bytes([c.r, c.g, c.b, c.a])) })
    }
}

/// The background the compositor is told to paint for the marked elements: theirs, when they have
/// one and the same, and it is put exactly where they would paint it.
fn fill_of(marks: &[Mark]) -> Option<u32> {
    let first = marks.first()?.fill?;
    // Past the bound the compositor is not told where all of them are.
    (marks.len() <= RECTS_MAX && marks.iter().all(|m| m.fill == Some(first) && is_on_points(&m.to))).then_some(first)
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

/// The window's own background for the frame being built, and whether the compositor paints the
/// material's; what it needs for either is told for that frame's own commit. The material's place
/// is read from the layout, which settles before the frame is painted (`Cx::window_layout`: the
/// view runs again in the same commit when what it read moved).
pub(crate) fn ground(h: &Host, cx: &Cx<Host>, env: &Env) -> (Ground, bool) {
    let made = of(h.slot);
    made.is_ground_missing.set(false);
    let can_fill = takes_fill(h.slot);
    if !env.translucent && !can_fill {
        return (Ground::Whole, false);
    }
    let marks: Vec<Mark> = marked(h, &h.tree()).filter_map(|(id, n)| Mark::of(h, cx, env, *id, n)).collect();
    if marks.is_empty() {
        tell(h.slot, None, None);
        return (Ground::Whole, false);
    }
    let is_known = marks.iter().fold(true, |is_known, mark| {
        let mut parts = made.parts.borrow_mut();
        let Some(part) = parts.get_mut(&mark.id) else { return is_known };
        part.laid = mark.to;
        part.lands = mark.lands;
        is_known && part.is_drawn_at(&mark.to)
    });
    let fill = if can_fill && is_known { fill_of(&marks) } else { None };
    if !env.translucent && fill.is_none() {
        // The opaque form, painted by the elements.
        tell(h.slot, None, None);
        return (Ground::Whole, false);
    }
    if !is_known {
        // Told as drawn, after the frame (`frame_drawn`).
        tell(h.slot, None, None);
        made.is_ground_missing.set(true);
        return (Ground::Beside(Vec::new()), false);
    }
    let holes: Vec<[i32; 4]> = marks.iter().map(|m| grown(&m.to)).collect();
    let beside = less(vec![[0, 0, env.width.ceil() as i32, env.height.ceil() as i32]], &holes);
    // In too many parts: painted whole, as nothing is then declared opaque either, and the
    // material over it by its elements.
    let fill = fill.filter(|_| beside.is_some());
    tell(h.slot, Some(rounded(marks.iter().map(|m| m.to))), fill);
    (beside.map_or(Ground::Whole, Ground::Beside), fill.is_some())
}

/// Whether the compositor paints a material's background when told it.
fn takes_fill(slot: Slot) -> bool {
    #[cfg(target_os = "linux")]
    return wl::takes_fill(slot);
    #[cfg(not(target_os = "linux"))]
    {
        let _ = slot;
        false
    }
}

/// For the frame being built: the material's rectangles, when they are known, and the background
/// the compositor paints there (None: the elements paint theirs).
fn tell(slot: Slot, rects: Option<Vec<[i32; 5]>>, fill: Option<u32>) {
    #[cfg(target_os = "linux")]
    if wl::tell_for_frame(slot, rects, fill) {
        // It may be all that changes, and the renderer draws no frame for what it does not paint:
        // one is asked, whose commit carries it.
        crate::drawers::draw_anyway(slot);
    }
    #[cfg(not(target_os = "linux"))]
    let _ = (slot, rects, fill);
}

fn has_area(r: &[f32; 4]) -> bool {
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

/// After the window's tree is built: forget the nodes that left it.
pub(crate) fn after_build(h: &Host) {
    if !crate::shape::active() {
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
        wl::clear_opaque(slot);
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
/// The marked rectangles as last drawn, as they are told: as laid out for one that is there, as
/// `ground` tells it (what is drawn may be moved to whole pixels).
fn current(slot: Slot) -> Vec<[i32; 5]> {
    rounded(of(slot).parts.borrow().values().map(|p| if p.at_rest { p.laid } else { p.drawn.get() }))
}

#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
/// Rectangles as they are told: in whole points (x, y, width, height, radius), in a stable
/// order; at most `RECTS_MAX`. The radius is 0: the compositor cuts them to the window's
/// outline, which is where a window's material has its corners.
fn rounded(rects: impl Iterator<Item = [f32; 4]>) -> Vec<[i32; 5]> {
    let mut rects: Vec<[i32; 5]> = rects
        .filter(has_area)
        .map(|r| {
            let (x0, y0, x1, y1) = (r[0].round(), r[1].round(), (r[0] + r[2]).round(), (r[1] + r[3]).round());
            [x0 as i32, y0 as i32, (x1 - x0) as i32, (y1 - y0) as i32, 0]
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

/// After each drawn frame of the window: the rectangles told when they are not those told for the
/// frame (`ground`), and the compositor's answer read. A change of either asks for one more frame
/// (whose commit carries the rectangles); a change of the answer also runs the view again, for
/// `translucent:` styles.
pub(crate) fn frame_drawn(slot: Slot) {
    if !crate::shape::active() {
        return;
    }
    let made = of(slot);
    made.parts.borrow_mut().values_mut().for_each(|p| p.at_rest = is_near(&p.drawn.get(), &p.laid));
    #[cfg(target_os = "linux")]
    {
        let frame = Frame {
            size: made.size.get(),
            radius: crate::shape::radius(slot),
            covered: covered(&made),
            is_ground_painted: !made.is_ground_missing.get(),
        };
        let (told, changed) = wl::declare(slot, &frame);
        if !told && !changed {
            return;
        }
        let Some(w) = crate::drawers::of_slot(slot) else { return };
        w.update_if(move |_: &mut Host, tx: &mut rune::Tx| {
            if changed {
                // The view reads the answer itself (`is_translucent`).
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

/// The window is about to be destroyed: our object for its surface goes first
/// (`windows::released`).
pub(crate) fn window_released(slot: Slot) {
    #[cfg(target_os = "linux")]
    wl::release(slot);
    #[cfg(not(target_os = "linux"))]
    let _ = slot;
}

#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
/// The frame just drawn, as the opaque region needs it.
struct Frame {
    size: (f32, f32),
    radius: u32,
    covered: Vec<[i32; 4]>,
    /// Our background is painted wherever the material is not ([`ground`]).
    is_ground_painted: bool,
}

/// The inspect interface's `window` request: what was last told, the compositor's answer, and how
/// often material that shows what is behind it was told only after the frame that drew it
/// (`late`); and the background the compositor paints (`fill`, null: the elements paint theirs).
pub(crate) fn report(slot: Slot) -> serde_json::Value {
    #[cfg(not(target_os = "linux"))]
    let _ = slot;
    #[cfg(target_os = "linux")]
    if let Some((rects, drawn, opaque, late, fill)) = wl::told(slot) {
        let fill = fill.map(|f| format!("#{f:08x}"));
        return serde_json::json!({ "rects": rects, "drawn": drawn, "opaque": opaque, "late": late, "fill": fill });
    }
    serde_json::Value::Null
}

#[cfg(target_os = "linux")]
mod wl {
    use std::ptr::NonNull;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};

    use wayland_client::backend::{Backend, ObjectId};
    use wayland_client::globals::{GlobalListContents, registry_queue_init};
    use wayland_client::protocol::{wl_compositor::WlCompositor, wl_region::WlRegion, wl_registry, wl_surface::WlSurface};
    use wayland_client::{Connection, Dispatch, Proxy, QueueHandle, delegate_noop};

    use rune_window::platform::wayland::WindowExtWayland;
    use rune_window::window::Window;

    use crate::host::Slot;
    use crate::shape::Held;
    use crate::windows::{self, PerWindow};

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

    /// Our objects on the window's own connection.
    struct Marked {
        conn: Connection,
        /// The compositor's answer as the reading thread last had it: 0 not yet, 1 off, 2 on.
        answer: Arc<AtomicU8>,
        /// Tells the reading thread to stop (it does at its next wake).
        stop: Arc<AtomicBool>,
        _manager: RougeMaterialManagerV1,
        surface_ptr: NonNull<std::ffi::c_void>,
        surface: WlSurface,
        compositor: WlCompositor,
        qh: QueueHandle<Answer>,
        material: RougeMaterialV1,
        told: Option<Vec<[i32; 5]>>,
        /// The background told, which the compositor paints; None: the elements paint theirs.
        fill: Option<u32>,
        /// How many times the rectangles changed after a frame that is not opaque there.
        late: u64,
        /// The answer last handed to the view (the form it paints).
        drawn: bool,
        /// The opaque region was cleared for the translucent form, which is handed to the view
        /// at the next frame.
        cleared: bool,
        /// The window's size and the material's rectangles at the frame before.
        #[allow(clippy::type_complexity, reason = "a size and its rectangles, compared as one")]
        last: Option<((f32, f32), Vec<[i32; 4]>)>,
        /// The opaque region as last told; None: not yet.
        opaque: Option<Vec<[i32; 4]>>,
    }

    /// The compositor's answer: whether it draws the blur.
    struct Answer {
        slot: Slot,
        shared: Arc<AtomicU8>,
        /// Whether a change is handed to the view at once (on the reading thread; at the
        /// first roundtrip, the window's own thread reads it in `declare`).
        wake: bool,
    }

    impl Dispatch<RougeMaterialManagerV1, ()> for Answer {
        fn event(s: &mut Self, _: &RougeMaterialManagerV1, e: mgr::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
            let mgr::Event::State { drawn } = e;
            let v = if drawn != 0 { 2 } else { 1 };
            if s.shared.swap(v, Ordering::AcqRel) != v && s.wake {
                // The window may be drawing nothing: a frame, after which `frame_drawn` hands the
                // answer to the view (a frame later still when it turns translucent: the opaque
                // region goes first).
                crate::drawers::draw_anyway(s.slot);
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

    /// Of a window: our objects, once made.
    #[derive(Default)]
    struct Ours {
        marked: Held<Marked>,
        /// Its connection could not give us them: not asked again.
        gave_up: std::cell::Cell<bool>,
    }

    thread_local! {
        static OURS: PerWindow<Ours> = const { PerWindow::new() };
    }

    fn of(slot: Slot) -> std::rc::Rc<Ours> {
        OURS.with(|all| all.of(slot))
    }

    /// A further window's go with it: its objects went as it was released.
    pub(super) fn forget(slot: Slot) {
        OURS.with(|all| all.forget(slot));
    }

    impl Marked {
        fn open(slot: Slot, window: &Window, display: NonNull<std::ffi::c_void>, surface_ptr: NonNull<std::ffi::c_void>) -> Option<Marked> {
            // SAFETY: the renderer's `wl_display` for its event loop, which outlives the window;
            // we never close it (a connection made from a foreign display does not).
            let backend = unsafe { Backend::from_foreign_display(display.as_ptr().cast()) };
            let conn = Connection::from_backend(backend);
            let (globals, mut queue) = registry_queue_init::<Answer>(&conn).ok()?;
            let qh = queue.handle();
            let manager: RougeMaterialManagerV1 = globals.bind(&qh, 1..=2, ()).ok()?;
            let compositor: WlCompositor = globals.bind(&qh, 1..=4, ()).ok()?;
            // SAFETY: the window's live `wl_surface` (`windows::native`), used on the thread
            // that draws the window, while it is open.
            let id = unsafe { ObjectId::from_ptr(WlSurface::interface(), surface_ptr.as_ptr().cast()) }.ok()?;
            let surface = WlSurface::from_id(&conn, id).ok()?;
            // The window's opaque region is ours from now on (the renderer sets it no more).
            if !window.set_host_owns_opaque_region(true) {
                eprintln!("kit: the window is not transparent; its material keeps the opaque form's region");
            }
            let material = manager.get_material(&surface, &qh, ());
            // The compositor's answer comes with the bind: read it now, so that the first
            // frames already know which form to paint.
            let shared = Arc::new(AtomicU8::new(0));
            let mut answer = Answer { slot, shared: shared.clone(), wake: false };
            queue.roundtrip(&mut answer).ok()?;
            let drawn = shared.load(Ordering::Acquire) == 2;
            // Then on a thread of ours, which reads the connection with the renderer's own
            // (the library's prepared reads), and hands each change to the view.
            let stop = Arc::new(AtomicBool::new(false));
            let stopped = stop.clone();
            answer.wake = true;
            std::thread::Builder::new()
                .name("kit-material".into())
                .spawn(move || {
                    while !stopped.load(Ordering::Acquire) && queue.blocking_dispatch(&mut answer).is_ok() {}
                    // The window is released or the connection lost, and either way the renderer
                    // may be closing its display now: the queue is not destroyed on it (shape.rs,
                    // `Held`).
                    std::mem::forget(queue);
                })
                .ok()?;
            Some(Marked {
                conn,
                answer: shared,
                stop,
                _manager: manager,
                surface_ptr,
                surface,
                compositor,
                qh,
                material,
                told: None,
                fill: None,
                late: 0,
                // At once: nothing was declared opaque on this surface yet.
                drawn,
                cleared: false,
                last: None,
                opaque: None,
            })
        }
    }

    impl Drop for Marked {
        fn drop(&mut self) {
            self.stop.store(true, Ordering::Release);
            self.material.destroy();
            let _ = self.conn.flush();
        }
    }

    impl Marked {
        /// The material's rectangles, set for the window's next commit; whether they changed.
        fn tell(&mut self, rects: Vec<[i32; 5]>) -> bool {
            if self.told.as_ref() == Some(&rects) {
                return false;
            }
            let bytes: Vec<u8> = rects.iter().flatten().flat_map(|v| v.to_ne_bytes()).collect();
            self.material.set_rects(bytes);
            self.told = Some(rects);
            true
        }

        /// The background the compositor paints over the material, set for the window's next
        /// commit; whether it changed.
        fn tell_fill(&mut self, fill: Option<u32>) -> bool {
            if self.fill == fill {
                return false;
            }
            // Only told where it is taken (`takes_fill`), so the request is there.
            self.material.set_fill(fill.unwrap_or(0));
            if self.fill.is_none() {
                // Not our pixels any more, in this very commit: nothing of them is opaque.
                self.set_opaque(Vec::new());
                self.last = None;
            }
            self.fill = fill;
            true
        }

        /// Whether what is behind the window's surface shows where the material is.
        fn is_seen_through(&self) -> bool {
            self.drawn || self.fill.is_some()
        }

        /// The window's opaque region, set for its next commit (a frame is asked by the caller);
        /// whether it changed.
        fn set_opaque(&mut self, rects: Vec<[i32; 4]>) -> bool {
            if self.opaque.as_ref() == Some(&rects) {
                return false;
            }
            if rects.is_empty() {
                self.surface.set_opaque_region(None);
            } else {
                let region = self.compositor.create_region(&self.qh, ());
                for r in &rects {
                    region.add(r[0], r[1], r[2], r[3]);
                }
                self.surface.set_opaque_region(Some(&region));
                region.destroy();
            }
            self.opaque = Some(rects);
            true
        }

        fn has_opaque(&self) -> bool {
            self.opaque.as_ref().is_some_and(|o| !o.is_empty())
        }
    }

    /// Our objects for the window as it is now, made when there are none for its surface;
    /// whether they were made here.
    pub(super) fn open_for_window(slot: Slot) -> bool {
        let ours = of(slot);
        if ours.gave_up.get() {
            return false;
        }
        // None once it is released: its surface, and our object with it, are gone.
        let Some(window) = windows::native(slot) else { return false };
        let Some((display, surface)) = window.wayland_display_ptr().zip(window.wayland_surface_ptr()) else { return false };
        let mut marked = ours.marked.borrow_mut();
        if marked.as_ref().is_some_and(|m| m.surface_ptr == surface) {
            return false;
        }
        *marked = None;
        *marked = Marked::open(slot, &window, display, surface);
        if marked.is_none() {
            ours.gave_up.set(true);
            eprintln!("kit: the window's material could not be told to the compositor; it keeps its opaque form");
        }
        marked.is_some()
    }

    /// The window's material object goes, before its surface does.
    pub(super) fn release(slot: Slot) {
        of(slot).marked.borrow_mut().take();
    }

    /// The answer as last handed to the view: whether the blur is drawn.
    pub(super) fn drawn(slot: Slot) -> bool {
        of(slot).marked.borrow().as_ref().is_some_and(|m| m.drawn)
    }

    /// Whether the compositor paints a material's background when told it.
    pub(super) fn takes_fill(slot: Slot) -> bool {
        of(slot).marked.borrow().as_ref().is_some_and(|m| m.material.version() >= 2)
    }

    /// The rectangles of the frame being built, when they are known, and the background the
    /// compositor paints there, told before it is painted: they go with its commit. Whether the
    /// background changed.
    pub(super) fn tell_for_frame(slot: Slot, rects: Option<Vec<[i32; 5]>>, fill: Option<u32>) -> bool {
        let ours = of(slot);
        let mut marked = ours.marked.borrow_mut();
        let Some(marked) = marked.as_mut() else { return false };
        let moved = rects.is_some_and(|r| marked.tell(r));
        let filled = marked.tell_fill(fill);
        if moved || filled {
            let _ = marked.conn.flush();
        }
        filled
    }

    /// The rectangles as last drawn (`current`), told if they changed; the compositor's answer if
    /// it changed (handed to the view: a frame late when it turns translucent); the opaque region
    /// for the frame (the module's rule). Returns (a frame is wanted, the answer changed).
    pub(super) fn declare(slot: Slot, frame: &super::Frame) -> (bool, bool) {
        let opened = open_for_window(slot);
        let ours = of(slot);
        let mut marked = ours.marked.borrow_mut();
        let Some(marked) = marked.as_mut() else { return (false, false) };
        let answer = marked.answer.load(Ordering::Acquire) == 2;
        let mut want = false;
        // The form handed to the view: to opaque at once (its pixels are all opaque, the
        // region may stay smaller for a frame); to translucent once the region is cleared.
        let changed = match (marked.drawn, answer) {
            (true, false) => {
                marked.drawn = false;
                marked.cleared = false;
                Some(false)
            }
            (false, true) if marked.cleared => {
                marked.drawn = true;
                marked.cleared = false;
                Some(true)
            }
            (false, true) => {
                marked.cleared = true;
                want = true;
                None
            }
            // Made after the frame was painted (a window with no material in it): the
            // answer is new to the view.
            (true, true) if opened => Some(true),
            _ => None,
        };
        // The opaque region for the next commit.
        let now = (frame.size, frame.covered.clone());
        let steady = marked.last.as_ref() == Some(&now);
        let opaque = if marked.cleared || changed == Some(true) {
            Vec::new()
        } else if changed == Some(false) {
            // The opaque form is painted from the next frame: the whole window a frame later.
            want = true;
            marked.opaque.clone().unwrap_or_default()
        } else if !marked.is_seen_through() {
            super::opaque(frame.size, frame.radius, &[])
        } else if steady && frame.is_ground_painted {
            super::opaque(frame.size, frame.radius, &frame.covered)
        } else {
            Vec::new()
        };
        if marked.is_seen_through() && !steady {
            // Changing (or just cleared): none now, and a frame to see it hold still.
            want = true;
        }
        // A new region goes out with a commit: one frame for it.
        want |= marked.set_opaque(opaque);
        marked.last = Some(now);
        if marked.tell(super::current(slot)) {
            want = true;
            marked.late += u64::from(marked.is_seen_through());
        }
        let _ = marked.conn.flush();
        (want, changed.is_some())
    }

    /// While seen through with an opaque region: none, now (`super::layout_may_change`).
    pub(super) fn clear_opaque(slot: Slot) {
        let ours = of(slot);
        let Ok(mut marked) = ours.marked.try_borrow_mut() else { return };
        let Some(marked) = marked.as_mut() else { return };
        if marked.is_seen_through() && marked.has_opaque() {
            // The frame the change is for carries it: none asked here.
            let _ = marked.set_opaque(Vec::new());
            marked.last = None;
            let _ = marked.conn.flush();
        }
    }

    /// What was last told: the rectangles, the compositor's answer, the opaque region, how often
    /// the rectangles were told late, and the background the compositor paints.
    pub(super) type Told = (Vec<[i32; 5]>, bool, Vec<[i32; 4]>, u64, Option<u32>);

    pub(super) fn told(slot: Slot) -> Option<Told> {
        of(slot).marked.borrow().as_ref().map(|m| (m.told.clone().unwrap_or_default(), m.drawn, m.opaque.clone().unwrap_or_default(), m.late, m.fill))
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
        let part = |drawn, lands, at_rest| Part { drawn: Live::new(drawn), laid: from, lands, at_rest };
        assert!(part([0.0; 4], false, false).is_drawn_at(&to), "its first frame");
        assert!(part(from, true, true).is_drawn_at(&to), "it lands at once");
        assert!(!part(from, false, true).is_drawn_at(&to), "it moves on a curve");
        assert!(!part(from, true, false).is_drawn_at(&to), "it was drawn elsewhere than laid out");
        assert!(part(to, false, true).is_drawn_at(&to), "it did not move");
    }

    #[test]
    fn the_compositor_paints_only_what_it_can_paint_the_same() {
        let mark = |to: [f32; 4], fill: Option<u32>| Mark { id: 1, to, lands: true, fill };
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
    fn a_plain_background_is_one_color_in_every_state() {
        let st = |v: serde_json::Value| serde_json::from_value::<Style>(v).unwrap();
        assert!(is_plain(&st(serde_json::json!({"fill": "#e5e5e5"}))));
        assert!(is_plain(&st(serde_json::json!({"fill": "#e5e5e5", "hover": {"pt": 2}}))));
        assert!(!is_plain(&st(serde_json::json!({"fill": "#e5e5e5", "opacity": 0.5}))));
        assert!(!is_plain(&st(serde_json::json!({"fill": "#e5e5e5", "hover": {"fill": "#ffffff"}}))));
        assert!(!is_plain(&st(serde_json::json!({"fill": "#e5e5e5", "press": {"opacity": 0.5}}))));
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
