//! Chromium on macOS expects the application object to answer `isHandlingSendEvent` and
//! `setHandlingSendEvent:` (its `CrAppControlProtocol`). Our window toolkit makes its own
//! application class, so we add the two methods to it at run time, before the framework starts.

use std::ffi::{c_char, c_void};
use std::sync::atomic::{AtomicBool, Ordering};

use objc2::runtime::{AnyObject, Bool, Sel};
use objc2::{class, msg_send, sel};

static HANDLING: AtomicBool = AtomicBool::new(false);

unsafe extern "C" {
    fn object_getClass(obj: *const c_void) -> *mut c_void;
    fn class_addMethod(cls: *mut c_void, name: Sel, imp: *const c_void, types: *const c_char) -> Bool;
    fn class_addProtocol(cls: *mut c_void, protocol: *mut c_void) -> Bool;
    fn objc_getProtocol(name: *const c_char) -> *mut c_void;
}

extern "C" fn is_handling(_this: &AnyObject, _cmd: Sel) -> Bool {
    Bool::new(HANDLING.load(Ordering::Relaxed))
}

extern "C" fn set_handling(_this: &AnyObject, _cmd: Sel, v: Bool) {
    HANDLING.store(v.as_bool(), Ordering::Relaxed)
}

/// Loads the Embedded Framework, before anything of it is called.
pub fn load(framework: &str) -> Result<(), String> {
    let library = std::ffi::CString::new(format!("{framework}/Chromium Embedded Framework")).map_err(|e| e.to_string())?;
    // SAFETY: a NUL-terminated path.
    match unsafe { cef::load_library(Some(&*library.as_ptr().cast())) } {
        1 => {
            crate::IS_LOADED.store(true, Ordering::Release);
            Ok(())
        }
        _ => Err(format!("cannot load the Embedded Framework at {framework}")),
    }
}

pub fn install_app_protocol() {
    // SAFETY: called on the main thread once the application object exists; adding methods to
    // a class that lacks them is allowed at any time.
    unsafe {
        let app: *mut AnyObject = msg_send![class!(NSApplication), sharedApplication];
        let cls = object_getClass(app.cast());
        class_addMethod(cls, sel!(isHandlingSendEvent), is_handling as *const c_void, c"c@:".as_ptr());
        class_addMethod(cls, sel!(setHandlingSendEvent:), set_handling as *const c_void, c"v@:c".as_ptr());
        for p in [c"CrAppProtocol", c"CrAppControlProtocol", c"CefAppProtocol"] {
            let proto = objc_getProtocol(p.as_ptr());
            if !proto.is_null() {
                class_addProtocol(cls, proto);
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------
// The main queue. The Embedded Framework's work must not run inside the window toolkit's event
// handler: `do_message_loop_work` may process native events, which re-enter the handler (winit
// refuses that) or wait on it. Work queued on the main dispatch queue runs from the main run
// loop, between the toolkit's events, as the framework's own external pump does on macOS.

#[repr(C)]
pub struct DispatchQueue {
    _p: [u8; 0],
}

unsafe extern "C" {
    static _dispatch_main_q: DispatchQueue;
    fn dispatch_async_f(queue: *const DispatchQueue, ctx: *mut c_void, work: extern "C" fn(*mut c_void));
    fn dispatch_after_f(when: u64, queue: *const DispatchQueue, ctx: *mut c_void, work: extern "C" fn(*mut c_void));
    fn dispatch_time(when: u64, delta: i64) -> u64;
}

type Task = Box<dyn FnOnce() + Send>;

extern "C" fn run(ctx: *mut c_void) {
    // SAFETY: `ctx` is the `Box<Task>` leaked by `main_async` or `main_after`, run once.
    let t: Box<Task> = unsafe { Box::from_raw(ctx.cast()) };
    t()
}

/// Runs `f` on the main thread from the main run loop.
pub fn main_async(f: impl FnOnce() + Send + 'static) {
    let b: Box<Task> = Box::new(Box::new(f));
    // SAFETY: the main queue is static; `run` takes the box back.
    unsafe { dispatch_async_f(&raw const _dispatch_main_q, Box::into_raw(b).cast(), run) }
}

/// Runs `f` on the main thread after `ms` milliseconds.
pub fn main_after(ms: u64, f: impl FnOnce() + Send + 'static) {
    let b: Box<Task> = Box::new(Box::new(f));
    // SAFETY: as above; DISPATCH_TIME_NOW is 0.
    unsafe { dispatch_after_f(dispatch_time(0, (ms * 1_000_000) as i64), &raw const _dispatch_main_q, Box::into_raw(b).cast(), run) }
}
