//! A picture on macOS: a surface of the system's (`IOSurface`), which comes as a right to its port.
//! The engine wrote what the message says of it, so the surface itself is asked before it is drawn.
//!
//! Whoever made one may also have attached values to it, as what its colors mean. Nothing here reads them.

use std::ffi::c_void;
use std::ptr::{null, null_mut};

use super::picture::STRIDE;
use super::ports::{Name, Right};

/// `BGRA` as the system writes it (kCVPixelFormatType_32BGRA).
const BGRA: u32 = u32::from_be_bytes(*b"BGRA");
/// How much longer than twice its rows a surface may be: a graphics card lines up the end too.
const SPARE: usize = 1 << 16;
/// kCFNumberSInt32Type
const NUMBER: isize = 3;

#[link(name = "IOSurface", kind = "framework")]
unsafe extern "C" {
    static kIOSurfaceWidth: *const c_void;
    static kIOSurfaceHeight: *const c_void;
    static kIOSurfaceBytesPerElement: *const c_void;
    static kIOSurfaceBytesPerRow: *const c_void;
    static kIOSurfacePixelFormat: *const c_void;
    fn IOSurfaceCreate(properties: *const c_void) -> *mut c_void;
    fn IOSurfaceCreateMachPort(surface: *mut c_void) -> u32;
    fn IOSurfaceLookupFromMachPort(port: u32) -> *mut c_void;
    fn IOSurfaceGetWidth(surface: *mut c_void) -> usize;
    fn IOSurfaceGetHeight(surface: *mut c_void) -> usize;
    fn IOSurfaceGetPlaneCount(surface: *mut c_void) -> usize;
    fn IOSurfaceGetPixelFormat(surface: *mut c_void) -> u32;
    fn IOSurfaceGetBytesPerElement(surface: *mut c_void) -> usize;
    fn IOSurfaceGetElementWidth(surface: *mut c_void) -> usize;
    fn IOSurfaceGetElementHeight(surface: *mut c_void) -> usize;
    fn IOSurfaceGetBytesPerRow(surface: *mut c_void) -> usize;
    fn IOSurfaceGetAllocSize(surface: *mut c_void) -> usize;
    fn IOSurfaceAlignProperty(property: *const c_void, value: usize) -> usize;
    fn IOSurfaceGetBaseAddress(surface: *mut c_void) -> *mut u8;
    fn IOSurfaceLock(surface: *mut c_void, options: u32, seed: *mut u32) -> i32;
    fn IOSurfaceUnlock(surface: *mut c_void, options: u32, seed: *mut u32) -> i32;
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
    fn CFRetain(it: *const c_void) -> *const c_void;
    fn CFRelease(it: *const c_void);
}

/// A surface that this process holds.
pub struct Surface(*mut c_void);

// SAFETY: a surface may be used and released on any thread.
unsafe impl Send for Surface {}

impl Surface {
    /// One of our own, BGRA, for an engine that draws by itself.
    pub fn new(width: u32, height: u32) -> Option<Surface> {
        // SAFETY: names that the system has from the start.
        let names = unsafe { [kIOSurfaceWidth, kIOSurfaceHeight, kIOSurfaceBytesPerElement, kIOSurfacePixelFormat] };
        Surface::with(&names, &[width, height, 4, BGRA])
    }

    /// One with these properties, a number for each name.
    fn with(names: &[*const c_void], numbers: &[u32]) -> Option<Surface> {
        assert_eq!(names.len(), numbers.len());
        // SAFETY: the names are the system's, the numbers are 32 bits as said, and the surface keeps what it
        // needs of both, so they are released here.
        unsafe {
            let values: Vec<_> = numbers.iter().map(|n| CFNumberCreate(null(), NUMBER, (&raw const *n).cast())).collect();
            let about = CFDictionaryCreate(
                null(),
                names.as_ptr(),
                values.as_ptr(),
                names.len() as isize,
                &raw const kCFTypeDictionaryKeyCallBacks,
                &raw const kCFTypeDictionaryValueCallBacks,
            );
            let surface = IOSurfaceCreate(about);
            values.into_iter().chain([about]).for_each(|v| CFRelease(v));
            (!surface.is_null()).then(|| Surface(surface))
        }
    }

    /// Its rows, for as long as the call. None when the system does not give them.
    pub fn rows<R>(&self, f: impl FnOnce(&mut [u8]) -> R) -> Option<R> {
        // SAFETY: the memory is there while the surface is locked, and as long as its rows say. Who else has
        // the surface may write to it too: then the colors are wrong, and nothing else.
        unsafe {
            if IOSurfaceLock(self.0, 0, null_mut()) != 0 {
                return None;
            }
            let length = IOSurfaceGetBytesPerRow(self.0) * IOSurfaceGetHeight(self.0);
            let result = f(std::slice::from_raw_parts_mut(IOSurfaceGetBaseAddress(self.0), length));
            IOSurfaceUnlock(self.0, 0, null_mut());
            Some(result)
        }
    }

    /// The hold on one that is lent.
    ///
    /// # Safety
    /// `surface` is a live `IOSurfaceRef`.
    pub unsafe fn hold(surface: *mut c_void) -> Surface {
        // SAFETY: as the caller says.
        Surface(unsafe { CFRetain(surface) }.cast_mut())
    }

    /// The right that a message takes along. A surface with such a right somewhere counts as in use, so it is
    /// dropped as soon as the message is on its way.
    pub fn right(&self) -> Option<Right> {
        // SAFETY: a live surface. The right is a new one, and ours.
        Right::new(unsafe { IOSurfaceCreateMachPort(self.0) })
    }

    /// The surface whose port that is, if it is one's. The right stays the caller's, who gives it back at once:
    /// with it the surface would count as in use, and the renderer would copy it.
    pub(super) fn of(port: Name) -> Option<Surface> {
        // SAFETY: a right that the caller has. The system says no to a port that is no surface's.
        let surface = unsafe { IOSurfaceLookupFromMachPort(port) };
        (!surface.is_null()).then(|| Surface(surface))
    }

    /// Whether it is a picture of that size, laid out as pictures are: plain rows, four bytes a pixel, BGRA.
    pub(super) fn is(&self, width: u32, height: u32) -> bool {
        let (width, height) = (width as usize, height as usize);
        // SAFETY: questions about a live surface. Nobody can change the answers after it was made.
        unsafe {
            let row = IOSurfaceGetBytesPerRow(self.0);
            (IOSurfaceGetWidth(self.0), IOSurfaceGetHeight(self.0)) == (width, height)
                && IOSurfaceGetPlaneCount(self.0) == 0
                && IOSurfaceGetPixelFormat(self.0) == BGRA
                && IOSurfaceGetBytesPerElement(self.0) == 4
                && (IOSurfaceGetElementWidth(self.0), IOSurfaceGetElementHeight(self.0)) == (1, 1)
                && (width * 4..=STRIDE as usize).contains(&row)
                && IOSurfaceAlignProperty(kIOSurfaceBytesPerRow, row) == row
                && IOSurfaceGetAllocSize(self.0) <= row * height * 2 + SPARE
        }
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
