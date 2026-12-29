//! The numbers of an app's rectangles and places, brought within `FAR` of the origin as they come in: the
//! library adds them up in 32 bits, and no sum of a few of them overflows then.
//!
//! A rectangle is cut at its ends and not made another: one that reaches from far on one side to far on the
//! other, which is how an app says "all of it", still does.

use std::any::Any;

use smithay::reexports::{
    wayland_protocols::xdg::shell::server::xdg_positioner,
    wayland_server::protocol::{wl_region, wl_surface},
};

/// Far past any screen and any picture (which has 16,384 at most, times a scale).
const FAR: i32 = 1 << 24;

/// Before the library is given the request.
pub fn within(request: &mut dyn Any) {
    use xdg_positioner::Request as Place;
    if let Some(request) = request.downcast_mut::<wl_surface::Request>() {
        if let wl_surface::Request::Damage { x, y, width, height } | wl_surface::Request::DamageBuffer { x, y, width, height } = request {
            cut(x, width);
            cut(y, height);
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
    }
}

fn near(n: &mut i32) {
    *n = (*n).clamp(-FAR, FAR);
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
}
