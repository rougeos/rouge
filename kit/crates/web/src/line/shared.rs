//! A picture on macOS: a surface of the system's (`IOSurface`), which comes as a right to its port.
//! The engine wrote what the message says of it, so the surface itself is asked before it is drawn.

use std::ffi::c_void;
use std::ptr::null;

use super::End;
use super::ports::Right;

/// `BGRA` as the system writes it (kCVPixelFormatType_32BGRA).
const BGRA: u32 = u32::from_be_bytes(*b"BGRA");
/// kCFNumberSInt32Type
const NUMBER: isize = 3;

#[link(name = "IOSurface", kind = "framework")]
unsafe extern "C" {
    static kIOSurfaceWidth: *const c_void;
    static kIOSurfaceHeight: *const c_void;
    static kIOSurfaceBytesPerElement: *const c_void;
    static kIOSurfacePixelFormat: *const c_void;
    fn IOSurfaceCreate(properties: *const c_void) -> *mut c_void;
    fn IOSurfaceCreateMachPort(surface: *mut c_void) -> u32;
    fn IOSurfaceLookupFromMachPort(port: u32) -> *mut c_void;
    fn IOSurfaceGetWidth(surface: *mut c_void) -> usize;
    fn IOSurfaceGetHeight(surface: *mut c_void) -> usize;
    fn IOSurfaceGetPlaneCount(surface: *mut c_void) -> usize;
    fn IOSurfaceGetPixelFormat(surface: *mut c_void) -> u32;
}

#[link(name = "CoreFoundation", kind = "framework")]
unsafe extern "C" {
    static kCFTypeDictionaryKeyCallBacks: c_void;
    static kCFTypeDictionaryValueCallBacks: c_void;
    fn CFNumberCreate(allocator: *const c_void, kind: isize, value: *const c_void) -> *const c_void;
    fn CFDictionaryCreate(
        allocator: *const c_void,
        keys: *const *const c_void,
        values: *const *const c_void,
        count: isize,
        of_keys: *const c_void,
        of_values: *const c_void,
    ) -> *const c_void;
    fn CFRelease(it: *const c_void);
}

/// A surface that this process holds.
pub struct Surface(*mut c_void);

// SAFETY: a surface may be used and released on any thread.
unsafe impl Send for Surface {}

impl Surface {
    /// One of our own, BGRA.
    pub fn new(width: u32, height: u32) -> Option<Surface> {
        let numbers = [width, height, 4, BGRA];
        // SAFETY: the names are the system's, the numbers are 32 bits as said, and the surface keeps what it
        // needs of both, so they are released here.
        unsafe {
            let names = [kIOSurfaceWidth, kIOSurfaceHeight, kIOSurfaceBytesPerElement, kIOSurfacePixelFormat];
            let values = numbers.each_ref().map(|n| CFNumberCreate(null(), NUMBER, (&raw const *n).cast()));
            let about = CFDictionaryCreate(
                null(),
                names.as_ptr(),
                values.as_ptr(),
                4,
                &raw const kCFTypeDictionaryKeyCallBacks,
                &raw const kCFTypeDictionaryValueCallBacks,
            );
            let surface = IOSurfaceCreate(about);
            values.into_iter().chain([about]).for_each(|v| CFRelease(v));
            (!surface.is_null()).then_some(Surface(surface))
        }
    }

    /// The right that a message takes along. A surface with such a right somewhere counts as in use, so it is
    /// dropped as soon as the message is on its way.
    ///
    /// # Safety
    /// `surface` is a live `IOSurfaceRef`.
    pub unsafe fn right(surface: *mut c_void) -> Option<Right> {
        // SAFETY: as the caller says. The right is a new one, and ours.
        Right::new(unsafe { IOSurfaceCreateMachPort(surface) })
    }

    /// The surface that came, when it is what the message said. The right is given back here: with it the
    /// surface would count as in use, and the renderer would copy it.
    pub(super) fn open(right: Right, width: u32, height: u32) -> Result<Surface, End> {
        // SAFETY: a right of ours. The system says no to a port that is no surface's.
        let surface = unsafe { IOSurfaceLookupFromMachPort(right.name()) };
        if surface.is_null() {
            return Err(End::Broken("a picture that is no surface"));
        }
        let surface = Surface(surface);
        // SAFETY: questions about a live surface. Nobody can change the answers after it was made.
        let is_as_said = unsafe {
            IOSurfaceGetWidth(surface.0) == width as usize
                && IOSurfaceGetHeight(surface.0) == height as usize
                && IOSurfaceGetPlaneCount(surface.0) == 0
                && IOSurfaceGetPixelFormat(surface.0) == BGRA
        };
        if is_as_said { Ok(surface) } else { Err(End::Broken("a picture that is not as it says")) }
    }

    /// For a `FrameHandle`, as long as `self` lives.
    pub fn as_ptr(&self) -> *mut c_void {
        self.0
    }
}

impl Drop for Surface {
    fn drop(&mut self) {
        // SAFETY: this hold is ours.
        unsafe { CFRelease(self.0) };
    }
}

#[cfg(test)]
#[path = "shared_tests.rs"]
mod tests;
