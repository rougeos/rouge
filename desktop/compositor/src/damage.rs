//! The lists a surface sends are bounded.
//!
//! From one commit at most `PIECES_MAX` rectangles of damage are kept; more
//! become their box. More is then drawn again, and the picture is the same:
//! outside its damage a surface shows what it showed before.
//!
//! An opaque region of more rectangles than that is none: it only says what
//! need not be drawn behind the surface. (Not its box, which would call opaque
//! what is not.)
//!
//! It is done at the commit, before the library takes the lists in, and not at
//! each request: the lists of a synchronized subsurface's commits add up until
//! its parent's, and a list stays over commits that bring no new buffer.

use smithay::{
    reexports::wayland_server::protocol::wl_surface::WlSurface,
    utils::Rectangle,
    wayland::compositor::{Damage, SurfaceAttributes, TraversalAction, is_sync_subsurface, with_surface_tree_upward},
};

/// The most rectangles kept of each list.
pub const PIECES_MAX: usize = 64;

/// Bounds the damage and the opaque regions of the surfaces a commit of `surface` applies: its
/// own and those of its tree, as the library walks them. Called first in every commit.
pub fn bound(surface: &WlSurface) {
    if is_sync_subsurface(surface) {
        return;
    }
    with_surface_tree_upward(
        surface,
        (),
        |_, _, _| TraversalAction::DoChildren(()),
        |_, states, _| {
            let mut attrs = states.cached_state.get::<SurfaceAttributes>();
            let attrs = attrs.current();
            if attrs.damage.len() > PIECES_MAX {
                attrs.damage = boxes(&attrs.damage);
            }
            if attrs.opaque_region.as_ref().is_some_and(|r| r.rects.len() > PIECES_MAX) {
                attrs.opaque_region = None;
            }
        },
        |_, _, _| true,
    );
}

/// The box of the rectangles given in the surface's coordinates, and of those in the buffer's.
fn boxes(damage: &[Damage]) -> Vec<Damage> {
    let surface = around(damage.iter().filter_map(|d| if let Damage::Surface(r) = d { Some(*r) } else { None }));
    let buffer = around(damage.iter().filter_map(|d| if let Damage::Buffer(r) = d { Some(*r) } else { None }));
    surface.map(Damage::Surface).into_iter().chain(buffer.map(Damage::Buffer)).collect()
}

/// The box of `rects` from the origin on (nothing of a surface is before it), its ends within
/// i32; None when nothing is left.
fn around<K>(rects: impl Iterator<Item = Rectangle<i32, K>>) -> Option<Rectangle<i32, K>> {
    let end = |at: i32, len: i32| i64::from(at) + i64::from(len);
    let (x0, y0, x1, y1) = rects.fold((i64::MAX, i64::MAX, 0, 0), |(x0, y0, x1, y1), r| {
        (x0.min(r.loc.x.into()), y0.min(r.loc.y.into()), x1.max(end(r.loc.x, r.size.w)), y1.max(end(r.loc.y, r.size.h)))
    });
    let within = |v: i64| v.clamp(0, i32::MAX.into()) as i32;
    let (x0, y0, x1, y1) = (within(x0), within(y0), within(x1), within(y1));
    (x1 > x0 && y1 > y0).then(|| Rectangle::new((x0, y0).into(), (x1 - x0, y1 - y0).into()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use smithay::utils::{Buffer, Logical};

    fn px(x: i32, y: i32, w: i32, h: i32) -> Rectangle<i32, Buffer> {
        Rectangle::new((x, y).into(), (w, h).into())
    }

    /// The box holds every rectangle's part of the surface, whatever a client sends.
    #[test]
    fn the_box_holds_them_all() {
        assert_eq!(around([px(10, 20, 5, 5), px(100, 3, 1, 1)].into_iter()), Some(px(10, 3, 91, 22)));
        assert_eq!(around([px(-50, -50, 60, 70)].into_iter()), Some(px(0, 0, 10, 20)), "from the origin on");
        let max = i32::MAX;
        assert_eq!(around([px(i32::MIN, 0, max, 9), px(max, 5, max, max)].into_iter()), Some(px(0, 0, max, max)), "at the ends of i32");
        assert_eq!(around([px(i32::MIN, i32::MIN, 5, 5)].into_iter()), None, "all before it");
        assert_eq!(around(std::iter::empty::<Rectangle<i32, Buffer>>()), None);
    }

    /// Each kind has its own box: the two are not in the same coordinates.
    #[test]
    fn a_box_for_each_kind() {
        let logical: Rectangle<i32, Logical> = Rectangle::new((1, 2).into(), (3, 4).into());
        let b = boxes(&[Damage::Surface(logical), Damage::Buffer(px(7, 7, 2, 2)), Damage::Buffer(px(20, 7, 2, 2))]);
        assert_eq!(b, [Damage::Surface(logical), Damage::Buffer(px(7, 7, 15, 2))]);
        assert_eq!(boxes(&[Damage::Buffer(px(7, 7, 2, 2))]), [Damage::Buffer(px(7, 7, 2, 2))]);
    }
}
