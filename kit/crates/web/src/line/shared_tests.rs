use super::super::ports::tests::{is_in_use, is_same, joined, next};
use super::*;

unsafe extern "C" {
    static kIOSurfaceElementWidth: *const c_void;
    static kIOSurfaceElementHeight: *const c_void;
    static kIOSurfaceAllocSize: *const c_void;
}

#[test]
fn a_surface_goes_along_with_its_message() {
    let (app, engine) = joined();
    let drawn = Surface::new(640, 480).unwrap();
    engine.put(b"a picture", &[drawn.right().unwrap()]).unwrap();
    assert!(is_in_use(&drawn), "on its way");
    let (_, surfaces) = next(&app).unwrap();
    assert!(is_same(&surfaces[0], &drawn), "the same one, and no copy");
    assert!(!is_in_use(&drawn), "the renderer takes it as it is, without a copy");
}

#[test]
fn a_surface_is_what_it_says() {
    let drawn = Surface::new(640, 480).unwrap();
    assert!(drawn.is(640, 480));
    for (width, height) in [(641, 480), (640, 479), (480, 640), (1, 1)] {
        assert!(!drawn.is(width, height));
    }
}

/// The system makes each of these, and the renderer would draw some of them.
#[test]
fn a_surface_of_another_shape_is_refused() {
    let as_drawn = [("width", 640), ("height", 480), ("a pixel's bytes", 4), ("format", BGRA), ("row", 2688), ("across", 1), ("down", 1)];
    let made = |other: (&str, u32)| {
        // SAFETY: names that the system has from the start.
        let names = unsafe {
            [
                kIOSurfaceWidth,
                kIOSurfaceHeight,
                kIOSurfaceBytesPerElement,
                kIOSurfacePixelFormat,
                kIOSurfaceBytesPerRow,
                kIOSurfaceElementWidth,
                kIOSurfaceElementHeight,
            ]
        };
        Surface::with(&names, &as_drawn.map(|(name, n)| if name == other.0 { other.1 } else { n }))
    };
    assert!(made(("row", 4)).is_none(), "less than its pixels need");
    assert!(made(("row", 2688)).unwrap().is(640, 480), "with room at the end of each row");
    let rgba = u32::from_be_bytes(*b"RGBA");
    for other in [("a pixel's bytes", 1), ("a pixel's bytes", 3), ("format", rgba), ("row", 2689), ("row", STRIDE + 128), ("across", 2), ("down", 2)] {
        assert!(!made(other).unwrap().is(640, 480), "{other:?}");
    }
    let long = |rows: u32| {
        // SAFETY: as above.
        let names = unsafe { [kIOSurfaceWidth, kIOSurfaceHeight, kIOSurfaceBytesPerElement, kIOSurfacePixelFormat, kIOSurfaceAllocSize] };
        Surface::with(&names, &[640, 480, 4, BGRA, 2560 * rows]).unwrap()
    };
    assert!(long(512).is(640, 480), "with room for a few rows more");
    assert!(!long(1000).is(640, 480), "it may be small to look at, and take any amount");
}
