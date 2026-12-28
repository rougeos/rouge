//! Chromium on macOS expects the application object to answer `isHandlingSendEvent` and
//! `setHandlingSendEvent:` (its `CrAppControlProtocol`). The system's own class has neither, so we add
//! the two methods to it at run time, before the framework starts.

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
        1 => Ok(()),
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
