//! The numbers of an app's rectangles and places, brought within `FAR` of the origin as they come in: the
//! library adds them up in 32 bits, and no sum of a few of them overflows then.
//!
//! A rectangle is cut at its ends and not made another: one that reaches from far on one side to far on the
//! other, which is how an app says "all of it", still does.

use std::any::Any;

use smithay::{
    reexports::{
        wayland_protocols::{
            wp::viewporter::server::wp_viewport,
            xdg::shell::server::{xdg_positioner, xdg_surface, xdg_toplevel},
        },
        wayland_server::protocol::{wl_pointer, wl_region, wl_subsurface, wl_surface},
    },
    utils::{Logical, Point},
};

/// Far past any screen and any picture (which has 16,384 at most, times a scale). The places of as many parts as
/// one can be in, each in the next (`SURFACE_PARENTS_MAX`), still add up within 32 bits.
const FAR: i32 = 1 << 24;

/// Before the library is given the request.
pub fn within(request: &mut dyn Any) {
    use xdg_positioner::Request as Place;
    if let Some(request) = request.downcast_mut::<wl_surface::Request>() {
        match request {
            wl_surface::Request::Damage { x, y, width, height } | wl_surface::Request::DamageBuffer { x, y, width, height } => {
                cut(x, width);
                cut(y, height);
            }
            wl_surface::Request::Attach { x, y, .. } | wl_surface::Request::Offset { x, y } => {
                near(x);
                near(y);
            }
            _ => {}
        }
    } else if let Some(request) = request.downcast_mut::<wl_region::Request>() {
        if let wl_region::Request::Add { x, y, width, height } | wl_region::Request::Subtract { x, y, width, height } = request {
            cut(x, width);
            cut(y, height);
        }
    } else if let Some(request) = request.downcast_mut::<Place>() {
        match request {
            Place::SetAnchorRect { x, y, width, height } => {
                // (Its size stays one: none is an error of the app's, and this is not.)
                for n in [x, y, width, height] {
                    near(n);
                }
            }
            Place::SetSize { width: a, height: b } | Place::SetOffset { x: a, y: b } | Place::SetParentSize { parent_width: a, parent_height: b } => {
                near(a);
                near(b);
            }
            _ => {}
        }
    } else if let Some(wl_subsurface::Request::SetPosition { x, y }) = request.downcast_mut() {
        near(x);
        near(y);
    } else if let Some(wl_pointer::Request::SetCursor { hotspot_x: x, hotspot_y: y, .. }) = request.downcast_mut() {
        near(x);
        near(y);
    } else if let Some(xdg_toplevel::Request::SetMinSize { width, height } | xdg_toplevel::Request::SetMaxSize { width, height }) = request.downcast_mut() {
        near(width);
        near(height);
    } else if let Some(xdg_surface::Request::SetWindowGeometry { x, y, width, height }) = request.downcast_mut() {
        // (As above: its size stays one.)
        for n in [x, y, width, height] {
            near(n);
        }
    } else if let Some(wp_viewport::Request::SetDestination { width, height }) = request.downcast_mut() {
        near(width);
        near(height);
    }
}

fn near(n: &mut i32) {
    *n = (*n).clamp(-FAR, FAR);
}

/// A place that an app moves with each of its commits, as near.
pub fn moved(at: Point<i32, Logical>, by: Point<i32, Logical>) -> Point<i32, Logical> {
    let [x, y] = [(at.x, by.x), (at.y, by.y)].map(|(at, by)| at.saturating_add(by).clamp(-FAR, FAR));
    (x, y).into()
}

fn cut(from: &mut i32, long: &mut i32) {
    let mut to = from.saturating_add(*long);
    near(from);
    near(&mut to);
    *long = to - *from;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cut_to(mut from: i32, mut long: i32) -> (i32, i32) {
        cut(&mut from, &mut long);
        (from, long)
    }

    #[test]
    fn a_rectangle_is_cut_at_its_ends() {
        assert_eq!(cut_to(-5, 300), (-5, 300));
        assert_eq!(cut_to(0, i32::MAX), (0, FAR));
        assert_eq!(cut_to(i32::MIN / 2, i32::MAX), (-FAR, 2 * FAR), "all of it");
        assert_eq!(cut_to(i32::MAX, i32::MAX), (FAR, 0));
        assert_eq!(cut_to(i32::MIN, i32::MIN), (-FAR, 0));
        assert_eq!(cut_to(10, -4), (10, -4), "what makes no sense stays so");
    }

    #[test]
    fn the_numbers_of_a_popups_place_are_near() {
        let mut asked = xdg_positioner::Request::SetAnchorRect { x: i32::MIN, y: 7, width: i32::MAX, height: 0 };
        within(&mut asked);
        assert!(matches!(asked, xdg_positioner::Request::SetAnchorRect { x, y: 7, width: FAR, height: 0 } if x == -FAR));
    }

    #[test]
    fn the_places_of_parts_and_of_a_windows_edges_are_near() {
        let mut asked = wl_subsurface::Request::SetPosition { x: i32::MIN, y: 7 };
        within(&mut asked);
        assert!(matches!(asked, wl_subsurface::Request::SetPosition { x, y: 7 } if x == -FAR));
        assert!(i64::from(FAR) * (crate::state::SURFACE_PARENTS_MAX as i64 + 4) < i64::from(i32::MAX), "and all of them together");
        let mut asked = xdg_surface::Request::SetWindowGeometry { x: i32::MAX, y: -7, width: i32::MAX, height: 1 };
        within(&mut asked);
        assert!(matches!(asked, xdg_surface::Request::SetWindowGeometry { x: FAR, y: -7, width: FAR, height: 1 }));
        let mut asked = xdg_toplevel::Request::SetMinSize { width: i32::MAX, height: 0 };
        within(&mut asked);
        assert!(matches!(asked, xdg_toplevel::Request::SetMinSize { width: FAR, height: 0 }));
        let mut asked = wl_surface::Request::Attach { buffer: None, x: i32::MIN, y: 3 };
        within(&mut asked);
        assert!(matches!(asked, wl_surface::Request::Attach { x, y: 3, .. } if x == -FAR));
        let mut asked = wl_pointer::Request::SetCursor { serial: 1, surface: None, hotspot_x: i32::MAX, hotspot_y: 3 };
        within(&mut asked);
        assert!(matches!(asked, wl_pointer::Request::SetCursor { hotspot_x: FAR, hotspot_y: 3, .. }));
        assert_eq!(moved((FAR - 1, 5).into(), (FAR, -7).into()), (FAR, -2).into(), "however often it is moved");
        let mut asked = wp_viewport::Request::SetDestination { width: i32::MAX, height: -1 };
        within(&mut asked);
        assert!(matches!(asked, wp_viewport::Request::SetDestination { width: FAR, height: -1 }));
    }
}
