//! What stands around a scrolling element and moves the ends of its bar: the rounded corners of the
//! boxes around it, and the elements laid over its content inset (kit/docs/scrolling.md, "Insets";
//! T2336). Nothing is written by who draws a list.
//!
//! The view's build keeps a stack of both on its way down the tree. A scrolling element reads it,
//! and where layout put it and them: the view runs again, before the frame is drawn, only when what
//! comes of that changes. A popup with a surface of its own is laid out apart from the view, so
//! its lists are not seen here.

use std::cell::{Cell, RefCell};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::rc::Rc;

use kit_core::style::Style;
use kit_core::tree::{Node, Tree};
use kit_core::{NodeId, theme};

use crate::scroll_bar::{Around, clearance};

#[derive(Clone)]
enum Item {
    /// A box with rounded corners (top left, top right, bottom right, bottom left), by its key.
    Frame(Rc<str>, [f32; 4]),
    /// An element out of flow that is drawn after what is built now, so over it.
    Over(Rc<str>, NodeId),
    /// An overlay starts: it is drawn in the overlay layer, where nothing before this is around it.
    Cut,
}

thread_local! {
    /// Each item with the hash of the stack up to it.
    static STACK: RefCell<Vec<(Item, u64)>> = const { RefCell::new(Vec::new()) };
    /// The window fills the display.
    static IS_SQUARE: Cell<bool> = const { Cell::new(false) };
}

/// What macOS rounds a window's corners by, in points, where the app declares no radius
/// (measured: kit/docs/scrolling.md, "Insets").
const MACOS_CORNER: f32 = 16.0;

/// A view run starts. `is_square`: the window fills the display, so it has no corners of its own.
/// A tiled one is not told apart, and keeps its clearance.
pub(crate) fn begin(is_square: bool) {
    STACK.with_borrow_mut(Vec::clear);
    IS_SQUARE.set(is_square);
    // A window of macOS's own: its lower corners (the upper ones are under the title bar).
    if cfg!(target_os = "macos") && !is_square {
        push(Item::Frame("kit-root".into(), [0.0, 0.0, MACOS_CORNER, MACOS_CORNER]));
    }
}

/// What a subtree built now depends on, for the memo that may keep it.
pub(crate) fn hash() -> u64 {
    STACK.with_borrow(|s| s.last().map_or(0, |(_, h)| *h)) << 1 | u64::from(IS_SQUARE.get())
}

fn push(item: Item) {
    STACK.with_borrow_mut(|s| {
        let mut h = DefaultHasher::new();
        s.last().map(|(_, h)| *h).hash(&mut h);
        match &item {
            Item::Frame(key, radii) => (key, radii.map(f32::to_bits)).hash(&mut h),
            Item::Over(key, _) => key.hash(&mut h),
            Item::Cut => {}
        }
        s.push((item, h.finish()));
    });
}

/// Where the stack stands, to [`leave`] to.
pub(crate) fn mark() -> usize {
    STACK.with_borrow(Vec::len)
}

pub(crate) fn leave(mark: usize) {
    STACK.with_borrow_mut(|s| s.truncate(mark));
}

/// Node `n`, styled `st`, is about to build its children.
pub(crate) fn enter(tree: &Tree, n: &Node, st: &Style) {
    let p = &n.props;
    let mut radii = st.corners.unwrap_or([st.radius.unwrap_or(0.0); 4]);
    // A box that paints nothing and clips nothing shows no corner.
    let is_seen = st.clip == Some(true)
        || st.fill.is_some()
        || st.grad.is_some()
        || st.ring.is_some()
        || st.bw.is_some_and(|w| w > 0.0)
        || st.bws.is_some_and(|w| w.iter().any(|w| *w > 0.0))
        || st.shadow.as_ref().is_some_and(|s| !s.is_empty());
    if !is_seen {
        radii = [0.0; 4];
    }
    // The window's own corners, which the platform or the compositor cuts.
    if let Some(window) = p.window_radius.filter(|_| !IS_SQUARE.get()) {
        radii = radii.map(|r| r.max(window));
    }
    if radii.iter().any(|r| *r > 0.0) {
        push(Item::Frame(n.key.as_str().into(), radii));
    }
    // The last first, so that each is on top when the build reaches it ([`reach`]).
    for &c in n.children.iter().rev() {
        let Some(child) = tree.nodes.get(&c) else { continue };
        let p = &child.props;
        let is_out_of_flow = [&p.tw, &p.style].into_iter().any(|s| s.as_ref().is_some_and(|s| s.abs.is_some()));
        if is_out_of_flow && p.overlay.is_none() {
            push(Item::Over(child.key.as_str().into(), c));
        }
    }
}

/// The build reaches node `id`: it is not over itself, nor over what comes after it.
pub(crate) fn reach(id: NodeId) {
    STACK.with_borrow_mut(|s| {
        if matches!(s.last(), Some((Item::Over(_, over), _)) if *over == id) {
            s.pop();
        }
    });
}

/// An overlay's element is about to be built.
pub(crate) fn cut() {
    push(Item::Cut);
}

/// Whether a box `past` points further in than the list's end, and `beside` points further in than
/// the side its bar runs along, has a corner of radius `r` that the bar meets: the room the bar's
/// end then needs, from the list's own end. Seen from `beside` points in, the corner is that much
/// smaller, and as far of the way down as it is in from the side, it is the same corner within
/// the other (as a border's inside is): only what is further down than that is room already.
fn need(r: f32, beside: f32, past: f32) -> f32 {
    let r_there = r - beside.max(0.0);
    // Further past the frame's end than its corner, the end is cropped away whole.
    if r_there <= 0.0 || past <= -r {
        return 0.0;
    }
    let room = if past > 0.0 { (past - beside.max(0.0)).max(0.0) } else { past };
    (clearance(r_there) - room).max(0.0)
}

/// What a list laid out at `list` finds at the two ends of one bar. `pad`: its content inset at
/// them; `edge`: how much further in than usual the bar runs.
fn measure(list: [f32; 4], horizontal: bool, pad: [f32; 2], edge: f32, frames: &[([f32; 4], [f32; 4])], overs: &[[f32; 4]]) -> Around {
    let t = theme::scroll_bar();
    // As left, top, right, bottom.
    let sides = |[x, y, w, h]: [f32; 4]| [x, y, x + w, y + h];
    let [l, top, r, b] = sides(list);
    let mut out = Around::default();
    for &(rect, radii) in frames {
        let [fl, ft, fr, fb] = sides(rect);
        // No corner is rounder than half the box: a pill's ends.
        let radii = radii.map(|r| r.min(rect[2] / 2.0).min(rect[3] / 2.0));
        let ends = if horizontal {
            let beside = fb - b + edge;
            [need(radii[3], beside, l - fl), need(radii[2], beside, fr - r)]
        } else {
            let beside = fr - r + edge;
            [need(radii[1], beside, top - ft), need(radii[2], beside, fb - b)]
        };
        out.frame = [out.frame[0].max(ends[0]), out.frame[1].max(ends[1])];
    }
    // Where the bar runs, and the content inset at each end of it.
    let strip = t.edge + t.width + edge;
    let zone = |i: usize| match (horizontal, i) {
        (false, 0) => [r - strip, top, r, top + pad[0]],
        (false, _) => [r - strip, b - pad[1], r, b],
        (true, 0) => [l, b - strip, l + pad[0], b],
        (true, _) => [r - pad[1], b - strip, r, b],
    };
    for (i, covered) in out.covered.iter_mut().enumerate() {
        let z = zone(i);
        *covered = pad[i] > 0.0
            && overs.iter().any(|&o| {
                let o = sides(o);
                o[0].max(z[0]) + 0.5 < o[2].min(z[2]) && o[1].max(z[1]) + 0.5 < o[3].min(z[3])
            });
    }
    out
}

/// What stands around the list keyed `key`, styled `st`, for its bar along one side. Inside a
/// view's build, after the list's children were left.
pub(crate) fn around(key: &str, st: &Style, horizontal: bool) -> Around {
    let pad = if horizontal { [st.pl, st.pr] } else { [st.pt, st.pb] }.map(|p| p.unwrap_or(0.0).max(0.0));
    let (mut frames, mut overs) = (Vec::new(), Vec::new());
    STACK.with_borrow(|s| {
        // From the innermost out, as far as the overlay this is in, if it is in one.
        for (item, _) in s.iter().rev() {
            match item {
                Item::Frame(key, radii) if st.bar_corners != Some(false) => frames.push((key.clone(), *radii)),
                Item::Over(key, _) if pad != [0.0; 2] => overs.push(key.clone()),
                Item::Cut => break,
                _ => {}
            }
        }
    });
    if frames.is_empty() && overs.is_empty() {
        return Around::default();
    }
    let rect = |key: &str| rune::memo::layout(key);
    let frames: Vec<_> = frames.iter().filter_map(|(key, radii)| Some((rect(key)?, *radii))).collect();
    let overs: Vec<_> = overs.iter().filter_map(|key| rect(key)).collect();
    let edge = st.bar_edge.unwrap_or(0.0).max(0.0);
    rune::memo::layout_with(key, move |list| measure(list, horizontal, pad, edge, &frames, &overs)).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use kit_core::style::Style;
    use rune::{App, AppSpec, Cx, El, Env, ScrollSpec, col};

    use super::{Item, around, begin, measure, push};
    use crate::scroll_bar::Around;

    const FRAME: ([f32; 4], [f32; 4]) = ([0.0, 0.0, 200.0, 300.0], [16.0; 4]);

    #[test]
    fn a_frames_corner_is_cleared_only_where_the_bar_meets_it() {
        let at = |list| measure(list, false, [0.0; 2], 0.0, &[FRAME], &[]).frame;
        // Flush with the frame: the frame's own numbers.
        assert_eq!(at([0.0, 0.0, 200.0, 300.0]), [10.5, 10.5]);
        // Under a header, and above a footer as tall as the clearance.
        assert_eq!(at([0.0, 40.0, 200.0, 249.5]), [0.0, 0.0]);
        assert_eq!(at([0.0, 4.0, 200.0, 292.0]), [6.5, 6.5]);
        // Far enough in from the side that the corner does not reach the bar.
        assert_eq!(at([0.0, 0.0, 184.0, 300.0]), [0.0, 0.0]);
        // Inside a border, or a padding as wide at both: the inner corner, from the list's end.
        assert_eq!(at([2.0, 2.0, 196.0, 296.0]), [8.5, 8.5]);
        // Longer than the frame, which crops it: the bar ends inside what is seen.
        assert_eq!(at([0.0, 0.0, 200.0, 308.0]), [10.5, 18.5]);
    }

    thread_local! {
        static LAST: std::cell::Cell<Around> = const { std::cell::Cell::new(Around { frame: [0.0; 2], covered: [false; 2] }) };
    }

    fn list_in_a_card(_: &(), _: &mut Cx<()>) -> El {
        begin(false);
        push(Item::Frame("card".into(), [16.0; 4]));
        let list = col().scroll(ScrollSpec::default()).key("list").w_full().h_full().min_h(0.0);
        LAST.set(around("list", &Style::default(), false));
        col().key("card").w(200.0).h(300.0).child(list)
    }

    /// The bar stands right in the first frame: the view runs again before that frame is drawn.
    #[test]
    fn the_first_frame_knows_the_corners() {
        rune::credentials::scoped_headless(|| {
            let spec = AppSpec::<()>::new("corners", (200.0, 300.0), || (), list_in_a_card);
            let mut rt = App::new(spec).headless_runtime((200.0, 300.0), Env::new(false, 1.0));
            rt.frame(0.0);
            assert_eq!(LAST.get().frame, [10.5, 10.5]);
        });
    }

    #[test]
    fn a_content_inset_counts_only_where_something_lies_over_it() {
        let header = [0.0, 0.0, 200.0, 28.0];
        let at = |overs: &[[f32; 4]]| measure([0.0, 0.0, 200.0, 300.0], false, [28.0, 12.0], 0.0, &[], overs).covered;
        assert_eq!(at(&[]), [false, false]);
        assert_eq!(at(&[header]), [true, false]);
        // A button at the other side of the list is not over the bar.
        assert_eq!(at(&[[0.0, 270.0, 40.0, 30.0]]), [false, false]);
    }
}
