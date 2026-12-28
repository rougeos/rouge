use super::super::ports::tests::{joined, next, other_port};
use super::*;

unsafe extern "C" {
    fn IOSurfaceIsInUse(surface: *mut c_void) -> bool;
    fn IOSurfaceGetID(surface: *mut c_void) -> u32;
}

fn right(of: &Surface) -> Right {
    // SAFETY: a live surface.
    unsafe { Surface::right(of.as_ptr()) }.unwrap()
}

fn is_in_use(surface: &Surface) -> bool {
    // SAFETY: a live surface.
    unsafe { IOSurfaceIsInUse(surface.as_ptr()) }
}

#[test]
fn a_surface_goes_along_with_its_message() {
    let (app, engine) = joined();
    let drawn = Surface::new(640, 480).unwrap();
    engine.put(b"a picture", &[right(&drawn)]).unwrap();
    assert!(is_in_use(&drawn), "on its way");
    let (_, mut rights) = next(&app).unwrap();
    let shown = Surface::open(rights.pop().unwrap(), 640, 480).unwrap();
    // SAFETY: two live surfaces.
    let (one, other) = unsafe { (IOSurfaceGetID(shown.as_ptr()), IOSurfaceGetID(drawn.as_ptr())) };
    assert_eq!(one, other, "the same one, and no copy");
    assert!(!is_in_use(&shown), "the renderer takes it as it is, without a copy");
}

#[test]
fn a_surface_is_what_it_says() {
    let drawn = Surface::new(640, 480).unwrap();
    for (width, height) in [(641, 480), (640, 479), (480, 640), (1, 1)] {
        assert_eq!(Surface::open(right(&drawn), width, height).err(), Some(End::Broken("a picture that is not as it says")));
    }
    assert!(Surface::open(right(&drawn), 640, 480).is_ok());
    // A right to something else.
    let (app, engine) = joined();
    let (_port, right) = other_port();
    engine.put(b"a picture", &[right]).unwrap();
    let (_, mut rights) = next(&app).unwrap();
    assert_eq!(Surface::open(rights.pop().unwrap(), 640, 480).err(), Some(End::Broken("a picture that is no surface")));
}
