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
//! or does not draw it, leaves the state off, and the material's opaque form is painted. A shell
//! surface's material is told by material/shell.rs, with what is here.
//!
//! The objects are made on the window's own Wayland connection, for the window's own surface
//! (`rune::wayland_surface`), and made again for a new one. Their events go to a queue of ours,
//! which a thread of ours reads (`kit-material`): the compositor's answer can change while the
//! window draws nothing (its blur turned off or on), and the view is then run again at once.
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
//! The renderer leaves the region to us (`rune::wayland_host_owns_opaque_region`, the fork's
//! patch `host-opaque-region`): it is told only when it changes. Something that may move the
//! material (a batch of the app's applied, a new size) clears it before that frame is drawn, so
//! that the clear goes with that frame's own commit (`layout_may_change`).

use std::cell::RefCell;
use std::collections::HashMap;

use kit_core::NodeId;
use kit_core::style::{CornerCurve, Env, Style};
use kit_core::tree::{Node, Tree};
use rune::{Cx, El, Live};

use crate::host::Slot;
use crate::view::Host;

#[cfg(target_os = "linux")]
pub(crate) mod shell;

/// The protocol's bound: at most 16 rectangles a surface.
const RECTS_MAX: usize = 16;
/// The largest radius of a rectangle's corners the protocol takes, in points.
const CORNER_MAX: f32 = 32.0;

/// A marked element. Rectangles are in window points; one with no area: not yet.
struct Part {
    /// The shell surface that draws it; None: the window.
    slot: Option<Slot>,
    /// As drawn, written by the renderer as it paints.
    drawn: Live<[f32; 4]>,
    /// As laid out for the frame last built.
    laid: [f32; 4],
    /// Its corners' radius as it is told ([`rounded`]).
    corner: i32,
    /// It lands at once where it is laid out: nothing moves it there on a curve.
    lands: bool,
    /// The last drawn frame had it where it was laid out.
    at_rest: bool,
}

impl Part {
    fn new(slot: Option<Slot>) -> Self {
        Part { slot, drawn: Live::new([0.0; 4]), laid: [0.0; 4], corner: 0, lands: false, at_rest: false }
    }

    /// Whether the frame being built draws it at `to`, where it is laid out.
    fn is_drawn_at(&self, to: &[f32; 4]) -> bool {
        let drawn = self.drawn.get();
        !has_area(&drawn) || is_near(&drawn, to) || (self.lands && self.at_rest)
    }
}

thread_local! {
    /// The marked elements.
    static PARTS: RefCell<HashMap<NodeId, Part>> = RefCell::new(HashMap::new());
    static TOO_MANY: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// The window's size as last built, in points.
    static SIZE: std::cell::Cell<(f32, f32)> = const { std::cell::Cell::new((0.0, 0.0)) };
    /// The window's own background was painted by the last view wherever the material is not.
    static GROUND: std::cell::Cell<bool> = const { std::cell::Cell::new(true) };
}

/// The most rectangles the opaque region is made of; past it, nothing is declared opaque.
const OPAQUE_MAX: usize = 64;

/// A node as it is built: when it is marked, its drawn rectangle published. `lands`: it has no
/// curve to move on, its own or one it follows.
pub(crate) fn element(e: El, h: &Host, n: &Node, id: NodeId, lands: bool) -> El {
    if h.slot.is_none() && (!crate::shape::active() || !crate::shape::on_window_thread()) {
        return e;
    }
    if !n.props.is_window_material {
        PARTS.with(|m| m.borrow_mut().remove(&id));
        return e;
    }
    PARTS.with(|m| {
        let mut m = m.borrow_mut();
        let part = m.entry(id).or_insert_with(|| Part::new(h.slot));
        part.slot = h.slot;
        part.lands = lands;
        e.drawn_rect_into(&part.drawn)
    })
}

/// The marked elements of the tree, those of the frame being built.
fn marked(tree: &Tree) -> impl Iterator<Item = (&NodeId, &Node)> {
    tree.nodes.iter().map(|(id, n)| (id, &**n)).filter(|(_, n)| n.props.is_window_material)
}

/// Whether the frame being built is translucent (`Env::translucent`): the compositor draws the
/// blur, by its answer as last handed to the view. A window's first frame with a marked element
/// asks for it here, before anything of it is painted.
pub(crate) fn is_translucent(h: &Host) -> bool {
    #[cfg(target_os = "linux")]
    if crate::shape::active() {
        if marked(&h.tree()).next().is_some() {
            wl::open_for_window();
        }
        return wl::drawn();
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
    /// Its corners' radius, when the compositor draws such corners ([`corner_of`]).
    #[cfg_attr(not(target_os = "linux"), allow(dead_code))]
    corner: Option<i32>,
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
        Some(Mark { id, to, lands: plan.layout.is_none() && p.matched.is_none(), fill: fill.map(|c| u32::from_be_bytes([c.r, c.g, c.b, c.a])), corner: corner_of(&st) })
    }
}

/// The corners of a style as the compositor draws them: one radius of whole points for the four,
/// at most [`CORNER_MAX`], as continuous corners. None: it draws no such corners.
fn corner_of(st: &Style) -> Option<i32> {
    let [r, others @ ..] = st.corners.unwrap_or([st.radius.unwrap_or(0.0); 4]);
    let is_drawn = r == 0.0 || (st.curve == Some(CornerCurve::Continuous) && r.fract() == 0.0 && (0.0..=CORNER_MAX).contains(&r));
    (is_drawn && others.iter().all(|o| *o == r)).then_some(r as i32)
}

/// Where the marked elements are laid out for the frame being built, kept for [`Part`]; whether
/// that is where the frame draws them.
fn lay(marks: &[Mark], corner: impl Fn(&Mark) -> i32) -> bool {
    PARTS.with(|m| {
        let mut m = m.borrow_mut();
        marks.iter().fold(true, |is_known, mark| {
            let Some(part) = m.get_mut(&mark.id) else { return is_known };
            part.laid = mark.to;
            part.lands = mark.lands;
            part.corner = corner(mark);
            is_known && part.is_drawn_at(&mark.to)
        })
    })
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
    GROUND.with(|g| g.set(true));
    let can_fill = takes_fill();
    if !env.translucent && !can_fill {
        return (Ground::Whole, false);
    }
    let marks: Vec<Mark> = marked(&h.tree()).filter_map(|(id, n)| Mark::of(h, cx, env, *id, n)).collect();
    if marks.is_empty() {
        tell(None, None);
        return (Ground::Whole, false);
    }
    // The window's outline cuts it, which is where a window's material has its corners.
    let is_known = lay(&marks, |_| 0);
    let fill = if can_fill && is_known { fill_of(&marks) } else { None };
    if !env.translucent && fill.is_none() {
        // The opaque form, painted by the elements.
        tell(None, None);
        return (Ground::Whole, false);
    }
    if !is_known {
        // Told as drawn, after the frame (`frame_drawn`).
        tell(None, None);
        GROUND.with(|g| g.set(false));
        return (Ground::Beside(Vec::new()), false);
    }
    let holes: Vec<[i32; 4]> = marks.iter().map(|m| grown(&m.to)).collect();
    let beside = less(vec![[0, 0, env.width.ceil() as i32, env.height.ceil() as i32]], &holes);
    // In too many parts: painted whole, as nothing is then declared opaque either, and the
    // material over it by its elements.
    let fill = fill.filter(|_| beside.is_some());
    tell(Some(rounded(marks.iter().map(|m| (m.to, 0)))), fill);
    (beside.map_or(Ground::Whole, Ground::Beside), fill.is_some())
}

/// Whether the compositor paints a material's background when told it.
fn takes_fill() -> bool {
    #[cfg(target_os = "linux")]
    return wl::takes_fill();
    #[cfg(not(target_os = "linux"))]
    false
}

/// For the frame being built: the material's rectangles, when they are known, and the background
/// the compositor paints there (None: the elements paint theirs).
fn tell(rects: Option<Vec<[i32; 5]>>, fill: Option<u32>) {
    #[cfg(target_os = "linux")]
    if wl::tell_for_frame(rects, fill) {
        // It may be all that changes, and the renderer draws no frame for what it does not paint:
        // one is asked, whose commit carries it.
        another_frame();
    }
    #[cfg(not(target_os = "linux"))]
    let _ = (rects, fill);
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
    let tree = h.tree();
    PARTS.with(|m| m.borrow_mut().retain(|id, _| tree.nodes.get(id).is_some_and(|n| n.props.is_window_material)));
    if let Some(env) = h.env.get()
        && SIZE.with(|c| c.replace((env.width, env.height))) != (env.width, env.height)
    {
        // A new size: the material may move in the frame being built.
        layout_may_change();
    }
}

/// What the app changed may move the material in the frame about to be drawn (a batch applied,
/// a new size): while what is behind it shows there, the opaque region is cleared now, on the window's
/// thread before that frame is drawn, so that the clear goes with that frame's commit; it is
/// declared again once two frames agree (`frame_drawn`).
pub(crate) fn layout_may_change() {
    #[cfg(target_os = "linux")]
    if crate::shape::active() {
        wl::clear_opaque();
    }
}

#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
/// The marked rectangles as last drawn, grown to whole points (what the opaque region leaves out).
fn covered() -> Vec<[i32; 4]> {
    PARTS.with(|m| m.borrow().values().map(|p| p.drawn.get()).filter(has_area).map(|r| grown(&r)).collect())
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
fn current(slot: Option<Slot>) -> Vec<[i32; 5]> {
    let of = |p: &Part| (if p.at_rest { p.laid } else { p.drawn.get() }, p.corner);
    rounded(PARTS.with(|m| m.borrow().values().filter(|p| p.slot == slot).map(of).collect::<Vec<_>>()).into_iter())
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

/// After each drawn frame of the window: the rectangles told when they are not those told for the
/// frame (`ground`), and the compositor's answer read. A change of either asks for one more frame
/// (whose commit carries the rectangles); a change of the answer also runs the view again, for
/// `translucent:` styles.
pub(crate) fn frame_drawn() {
    if !crate::shape::active() {
        return;
    }
    PARTS.with(|m| m.borrow_mut().values_mut().for_each(|p| p.at_rest = is_near(&p.drawn.get(), &p.laid)));
    #[cfg(target_os = "linux")]
    {
        let frame = Frame {
            size: SIZE.with(std::cell::Cell::get),
            radius: crate::shape::radius(),
            covered: covered(),
            is_ground_painted: GROUND.with(std::cell::Cell::get),
        };
        let (told, changed) = wl::declare(|| current(None), &frame);
        if !told && !changed {
            return;
        }
        let Some(h) = crate::HANDLE.get() else { return };
        h.update_if(move |_: &mut Host, tx: &mut rune::Tx| {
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
/// (`shape::window_released`, which calls this).
#[cfg(target_os = "linux")]
pub(crate) fn window_released() {
    wl::release();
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

/// One more frame, drawn even with nothing changed (present.rs). Also when the compositor's answer
/// changed while the window may be drawing nothing (wl's reading thread): `frame_drawn` hands the
/// answer to the view after it (a frame later still when it turns translucent: the opaque region
/// goes first).
#[cfg(target_os = "linux")]
fn another_frame() {
    let Some(h) = crate::HANDLE.get() else { return };
    h.update_if(move |_s: &mut Host, tx: &mut rune::Tx| {
        tx.after_presented(|_h: &mut Host, _o, _tx: &mut rune::Tx| {});
        true
    });
}

/// The inspect interface's `window` request: what was last told, the compositor's answer, and how
/// often material that shows what is behind it was told only after the frame that drew it
/// (`late`); and the background the compositor paints (`fill`, null: the elements paint theirs).
/// In an app of shell surfaces, that of each surface that has some, by its name (shell.rs).
pub(crate) fn report() -> serde_json::Value {
    #[cfg(target_os = "linux")]
    if crate::shell::active() {
        return shell::report();
    }
    #[cfg(target_os = "linux")]
    if let Some((rects, drawn, opaque, late, fill)) = wl::told() {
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

    use crate::shape::Held;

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

    /// Our objects on one of the renderer's connections, and the compositor's answer there.
    pub(super) struct Link {
        conn: Connection,
        /// The compositor's answer as the reading thread last had it: 0 not yet, 1 off, 2 on.
        answer: Arc<AtomicU8>,
        /// Tells the reading thread to stop (it does at its next wake).
        stop: Arc<AtomicBool>,
        manager: RougeMaterialManagerV1,
        compositor: WlCompositor,
        qh: QueueHandle<Answer>,
    }

    /// What is told of one surface, a window's or a shell surface's.
    pub(super) struct Told {
        conn: Connection,
        material: RougeMaterialV1,
        rects: Option<Vec<[i32; 5]>>,
        /// The background told, which the compositor paints; None: the elements paint theirs.
        fill: Option<u32>,
        /// How many times the rectangles changed after a frame that is not opaque there.
        pub(super) late: u64,
    }

    /// The window's.
    struct Marked {
        link: Link,
        told: Told,
        surface_ptr: NonNull<std::ffi::c_void>,
        surface: WlSurface,
        /// The answer last handed to the view (the form it paints).
        drawn: bool,
        /// The opaque region was cleared for the translucent form, which is handed to the view
        /// at the next frame.
        cleared: bool,
        /// The window's size and the material's rectangles at the frame before.
        last: Option<((f32, f32), Vec<[i32; 4]>)>,
        /// The opaque region as last told; None: not yet.
        opaque: Option<Vec<[i32; 4]>>,
    }

    /// The compositor's answer: whether it draws the blur.
    struct Answer {
        shared: Arc<AtomicU8>,
        /// Hands a change to the view at once (on the reading thread; none at the first roundtrip,
        /// whose answer the drawing thread reads itself).
        changed: Option<fn()>,
    }

    impl Dispatch<RougeMaterialManagerV1, ()> for Answer {
        fn event(s: &mut Self, _: &RougeMaterialManagerV1, e: mgr::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
            let mgr::Event::State { drawn } = e;
            let v = if drawn != 0 { 2 } else { 1 };
            if s.shared.swap(v, Ordering::AcqRel) != v
                && let Some(changed) = s.changed
            {
                changed();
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

    thread_local! {
        static MARKED: Held<Marked> = const { Held::new() };
        /// Made once: none when the window's connection could not give us the objects.
        static GAVE_UP: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    }

    impl Link {
        /// `changed`: called on a thread of ours at each change of the compositor's answer.
        pub(super) fn open(display: NonNull<std::ffi::c_void>, changed: fn()) -> Option<Link> {
            // SAFETY: the renderer's `wl_display` for its event loop, which outlives its surfaces;
            // we never close it (a connection made from a foreign display does not).
            let backend = unsafe { Backend::from_foreign_display(display.as_ptr().cast()) };
            let conn = Connection::from_backend(backend);
            let (globals, mut queue) = registry_queue_init::<Answer>(&conn).ok()?;
            let qh = queue.handle();
            let manager: RougeMaterialManagerV1 = globals.bind(&qh, 1..=2, ()).ok()?;
            let compositor: WlCompositor = globals.bind(&qh, 1..=4, ()).ok()?;
            // The compositor's answer comes with the bind: read it now, so that the first
            // frames already know which form to paint.
            let shared = Arc::new(AtomicU8::new(0));
            let mut answer = Answer { shared: shared.clone(), changed: None };
            queue.roundtrip(&mut answer).ok()?;
            // Then on a thread of ours, which reads the connection with the renderer's own
            // (the library's prepared reads), and hands each change to the view.
            let stop = Arc::new(AtomicBool::new(false));
            let stopped = stop.clone();
            answer.changed = Some(changed);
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
            Some(Link { conn, answer: shared, stop, manager, compositor, qh })
        }

        /// Whether the compositor draws the blur, by its last answer.
        pub(super) fn draws(&self) -> bool {
            self.answer.load(Ordering::Acquire) == 2
        }

        /// Whether it paints a material's background when told it.
        pub(super) fn takes_fill(&self) -> bool {
            self.manager.version() >= 2
        }

        /// Our proxy of one of the renderer's surfaces.
        ///
        /// # Safety
        ///
        /// `surface` is a live `wl_surface` of this connection, and what is returned is used on
        /// the thread that draws it, while it is there.
        unsafe fn surface(&self, surface: NonNull<std::ffi::c_void>) -> Option<WlSurface> {
            // SAFETY: the caller's.
            let id = unsafe { ObjectId::from_ptr(WlSurface::interface(), surface.as_ptr().cast()) }.ok()?;
            WlSurface::from_id(&self.conn, id).ok()
        }
    }

    impl Drop for Link {
        fn drop(&mut self) {
            self.stop.store(true, Ordering::Release);
        }
    }

    impl Told {
        fn new(link: &Link, surface: &WlSurface) -> Told {
            Told { conn: link.conn.clone(), material: link.manager.get_material(surface, &link.qh, ()), rects: None, fill: None, late: 0 }
        }

        /// For the live `wl_surface` at `surface`.
        ///
        /// # Safety
        ///
        /// As [`Link::surface`]. Nothing is told once the surface is gone: only the drop may come
        /// after it (the protocol's `gone`).
        pub(super) unsafe fn at(link: &Link, surface: NonNull<std::ffi::c_void>) -> Option<Told> {
            // SAFETY: the caller's.
            Some(Told::new(link, &unsafe { link.surface(surface) }?))
        }

        /// The material's rectangles, set for the surface's next commit; whether they changed.
        pub(super) fn tell(&mut self, rects: Vec<[i32; 5]>) -> bool {
            if self.rects.as_ref() == Some(&rects) {
                return false;
            }
            let bytes: Vec<u8> = rects.iter().flatten().flat_map(|v| v.to_ne_bytes()).collect();
            self.material.set_rects(bytes);
            self.rects = Some(rects);
            true
        }

        /// The background the compositor paints over the material, set for the surface's next
        /// commit; whether it changed.
        pub(super) fn tell_fill(&mut self, fill: Option<u32>) -> bool {
            if self.fill == fill {
                return false;
            }
            // Only told where it is taken (`takes_fill`), so the request is there.
            self.material.set_fill(fill.unwrap_or(0));
            self.fill = fill;
            true
        }

        pub(super) fn flush(&self) {
            let _ = self.conn.flush();
        }

        pub(super) fn rects(&self) -> &[[i32; 5]] {
            self.rects.as_deref().unwrap_or_default()
        }

        pub(super) fn fill(&self) -> Option<u32> {
            self.fill
        }
    }

    impl Drop for Told {
        fn drop(&mut self) {
            self.material.destroy();
            self.flush();
        }
    }

    impl Marked {
        fn open(display: NonNull<std::ffi::c_void>, surface_ptr: NonNull<std::ffi::c_void>) -> Option<Marked> {
            let link = Link::open(display, super::another_frame)?;
            // SAFETY: the window's live `wl_surface` (rune::wayland_surface), used on the thread
            // that draws the window, while it is open.
            let surface = unsafe { link.surface(surface_ptr) }?;
            // The window's opaque region is ours from now on (the renderer sets it no more).
            if !rune::wayland_host_owns_opaque_region(true) {
                eprintln!("kit: the window is not transparent; its material keeps the opaque form's region");
            }
            let told = Told::new(&link, &surface);
            // At once: nothing was declared opaque on this surface yet.
            let drawn = link.draws();
            Some(Marked { link, told, surface_ptr, surface, drawn, cleared: false, last: None, opaque: None })
        }

        /// The background the compositor paints, told for the window's next commit; whether it
        /// changed.
        fn tell_fill(&mut self, fill: Option<u32>) -> bool {
            let was_ours = self.told.fill().is_none();
            let is_changed = self.told.tell_fill(fill);
            if is_changed && was_ours {
                // Not our pixels any more, in this very commit: nothing of them is opaque.
                self.set_opaque(Vec::new());
                self.last = None;
            }
            is_changed
        }

        /// Whether what is behind the window's surface shows where the material is.
        fn is_seen_through(&self) -> bool {
            self.drawn || self.told.fill().is_some()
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
                let region = self.link.compositor.create_region(&self.link.qh, ());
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
    pub(super) fn open_for_window() -> bool {
        if GAVE_UP.with(std::cell::Cell::get) {
            return false;
        }
        let Some((display, surface)) = rune::wayland_surface().filter(|_| !crate::shape::is_released()) else {
            // The window is closed: its surface, and our object with it, are gone.
            MARKED.with(|m| m.borrow_mut().take());
            return false;
        };
        MARKED.with(|m| {
            let mut m = m.borrow_mut();
            if m.as_ref().is_some_and(|m| m.surface_ptr == surface) {
                return false;
            }
            // Another window's surface. One made at a closed one's address is not seen here: the
            // closed one's object went with it (`release`).
            *m = None;
            *m = Marked::open(display, surface);
            if m.is_none() {
                GAVE_UP.with(|g| g.set(true));
                eprintln!("kit: the window's material could not be told to the compositor; it keeps its opaque form");
            }
            m.is_some()
        })
    }

    /// The window's material object goes, before its surface does.
    pub(super) fn release() {
        MARKED.with(|m| m.borrow_mut().take());
    }

    /// The answer as last handed to the view: whether the blur is drawn.
    pub(super) fn drawn() -> bool {
        MARKED.with(|m| m.borrow().as_ref().is_some_and(|m| m.drawn))
    }

    /// Whether the compositor paints a material's background when told it.
    pub(super) fn takes_fill() -> bool {
        MARKED.with(|m| m.borrow().as_ref().is_some_and(|m| m.link.takes_fill()))
    }

    /// The rectangles of the frame being built, when they are known, and the background the
    /// compositor paints there, told before it is painted: they go with its commit. Whether the
    /// background changed.
    pub(super) fn tell_for_frame(rects: Option<Vec<[i32; 5]>>, fill: Option<u32>) -> bool {
        MARKED.with(|m| {
            let mut m = m.borrow_mut();
            let Some(marked) = m.as_mut() else { return false };
            let moved = rects.is_some_and(|r| marked.told.tell(r));
            let filled = marked.tell_fill(fill);
            if moved || filled {
                marked.told.flush();
            }
            filled
        })
    }

    /// The rectangles worked out by `current`, told if they changed; the compositor's answer if
    /// it changed (handed to the view: a frame late when it turns translucent); the opaque region
    /// for the frame (the module's rule). Returns (a frame is wanted, the answer changed).
    pub(super) fn declare(current: impl FnOnce() -> Vec<[i32; 5]>, frame: &super::Frame) -> (bool, bool) {
        let opened = open_for_window();
        MARKED.with(|m| {
            let mut m = m.borrow_mut();
            let Some(marked) = m.as_mut() else { return (false, false) };
            let answer = marked.link.draws();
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
            if marked.told.tell(current()) {
                want = true;
                marked.told.late += u64::from(marked.is_seen_through());
            }
            marked.told.flush();
            (want, changed.is_some())
        })
    }

    /// While seen through with an opaque region: none, now (`super::layout_may_change`).
    pub(super) fn clear_opaque() {
        MARKED.with(|m| {
            let Ok(mut m) = m.try_borrow_mut() else { return };
            let Some(marked) = m.as_mut() else { return };
            if marked.is_seen_through() && marked.has_opaque() {
                // The frame the change is for carries it: none asked here.
                let _ = marked.set_opaque(Vec::new());
                marked.last = None;
                marked.told.flush();
            }
        })
    }

    /// What was last told: the rectangles, the compositor's answer, the opaque region, how often
    /// the rectangles were told late, and the background the compositor paints.
    pub(super) type Report = (Vec<[i32; 5]>, bool, Vec<[i32; 4]>, u64, Option<u32>);

    pub(super) fn told() -> Option<Report> {
        MARKED.with(|m| m.borrow().as_ref().map(|m| (m.told.rects().to_vec(), m.drawn, m.opaque.clone().unwrap_or_default(), m.told.late, m.told.fill())))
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
        let part = |drawn, lands, at_rest| Part { drawn: Live::new(drawn), laid: from, lands, at_rest, ..Part::new(None) };
        assert!(part([0.0; 4], false, false).is_drawn_at(&to), "its first frame");
        assert!(part(from, true, true).is_drawn_at(&to), "it lands at once");
        assert!(!part(from, false, true).is_drawn_at(&to), "it moves on a curve");
        assert!(!part(from, true, false).is_drawn_at(&to), "it was drawn elsewhere than laid out");
        assert!(part(to, false, true).is_drawn_at(&to), "it did not move");
    }

    #[test]
    fn the_compositor_paints_only_what_it_can_paint_the_same() {
        let mark = |to: [f32; 4], fill: Option<u32>| Mark { id: 1, to, lands: true, fill, corner: Some(0) };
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
