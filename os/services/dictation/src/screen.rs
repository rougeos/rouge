// SPDX-License-Identifier: GPL-3.0-only
//! Active-seat lookup via `libsystemd.so.0` (`sd_seat_get_active`,
//! `sd_session_get_class`, `sd_session_get_state`), loaded dynamically with
//! `dlopen` (zero additional Rust crates).
//!
//! Whatever cannot be read fails closed (`None`).

/// The active session currently at `seat0`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AtScreen {
    pub uid: u32,
    /// The login service's session class (e.g. `"user"`, `"greeter"`).
    pub class: String,
}

#[cfg(target_os = "linux")]
mod imp {
    use super::AtScreen;
    use std::ffi::{c_char, c_int, c_void, CStr, CString};
    use std::sync::OnceLock;

    type ActiveFn = unsafe extern "C" fn(*const c_char, *mut *mut c_char, *mut libc::uid_t) -> c_int;
    type WordFn = unsafe extern "C" fn(*const c_char, *mut *mut c_char) -> c_int;

    struct Login {
        active: ActiveFn,
        class: WordFn,
        state: WordFn,
    }

    fn load() -> Option<Login> {
        // SAFETY: standard library name and symbol signatures matching `<systemd/sd-login.h>`.
        unsafe {
            let library = libc::dlopen(c"libsystemd.so.0".as_ptr(), libc::RTLD_NOW);
            if library.is_null() {
                return None;
            }
            let symbol =
                |name: &CStr| Some(libc::dlsym(library, name.as_ptr())).filter(|p| !p.is_null());
            Some(Login {
                active: std::mem::transmute::<*mut c_void, ActiveFn>(symbol(c"sd_seat_get_active")?),
                class: std::mem::transmute::<*mut c_void, WordFn>(symbol(c"sd_session_get_class")?),
                state: std::mem::transmute::<*mut c_void, WordFn>(symbol(c"sd_session_get_state")?),
            })
        }
    }

    fn login() -> Option<&'static Login> {
        static LOGIN: OnceLock<Option<Login>> = OnceLock::new();
        LOGIN.get_or_init(load).as_ref()
    }

    /// Take ownership of a `malloc`-allocated NUL-terminated string from sd-login.
    ///
    /// # Safety
    /// `p` must be null or a valid `malloc`-allocated NUL-terminated C string.
    unsafe fn taken(p: *mut c_char) -> Option<String> {
        if p.is_null() {
            return None;
        }
        let s = CStr::from_ptr(p).to_str().ok().map(String::from);
        libc::free(p.cast());
        s
    }

    pub fn is_loaded() -> bool {
        login().is_some()
    }

    pub fn at_screen() -> Option<AtScreen> {
        let login = login()?;
        let mut uid: libc::uid_t = 0;
        // SAFETY: each sd-login call writes only its out-parameters on success;
        // every returned heap string is freed exactly once by `taken`.
        unsafe {
            let mut session = std::ptr::null_mut();
            if (login.active)(c"seat0".as_ptr(), &mut session, &mut uid) < 0 {
                return None;
            }
            let session = CString::new(taken(session)?).ok()?;
            let word = |ask: WordFn| {
                let mut said = std::ptr::null_mut();
                if ask(session.as_ptr(), &mut said) < 0 {
                    None
                } else {
                    taken(said)
                }
            };
            let class = word(login.class)?;
            (word(login.state)? == "active").then_some(AtScreen { uid, class })
        }
    }
}

#[cfg(not(target_os = "linux"))]
mod imp {
    use super::AtScreen;

    pub fn is_loaded() -> bool {
        false
    }

    pub fn at_screen() -> Option<AtScreen> {
        None
    }
}

/// Whether `libsystemd.so.0` and its active-seat symbols loaded cleanly.
pub fn is_loaded() -> bool {
    imp::is_loaded()
}

/// Query the currently active session on `seat0`, failing closed (`None`) on
/// any error or when no active session exists.
pub fn at_screen() -> Option<AtScreen> {
    imp::at_screen()
}
