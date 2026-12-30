// SPDX-License-Identifier: GPL-3.0-only
//! Who is at the screen, for the rule on who may call (rouge_peer::may_call).
//! Whatever cannot be read is a no.
//!
//! The kernel says who calls (rouge-peer). Who is at the screen is the login
//! service's word, read by its own library from the files it keeps in /run:
//! nothing to wait for, so it is asked before a call is read, after it, and
//! once a second while a list is open. The same library says when to look again
//! for whose Wi-Fi counts (`Changes`).

use std::ffi::{CStr, c_char, c_int, c_void};
use std::os::fd::{AsRawFd, RawFd};
use std::sync::OnceLock;

pub use rouge_peer::Who;
use tokio::io::unix::AsyncFd;

/// The active session at the screen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AtScreen {
    pub uid: u32,
    /// The login service's word for the kind of session.
    pub class: String,
}

/// Whether this one may call ([`rouge_peer::may_call`]).
pub fn may(who: Who, screen: Option<&AtScreen>) -> bool {
    rouge_peer::may_call(who, screen.map(|s| (s.uid, s.class.as_str())))
}

type Active = unsafe extern "C" fn(*const c_char, *mut *mut c_char, *mut libc::uid_t) -> c_int;
type Word = unsafe extern "C" fn(*const c_char, *mut *mut c_char) -> c_int;
type Listen = unsafe extern "C" fn(*const c_char, *mut *mut c_void) -> c_int;
type Of = unsafe extern "C" fn(*mut c_void) -> c_int;

struct Login {
    active: Active,
    class: Word,
    state: Word,
    listen: Listen,
    descriptor: Of,
    flush: Of,
}

fn load() -> Option<Login> {
    // SAFETY: a library's name; the symbols have the types of sd-login.h.
    unsafe {
        let library = libc::dlopen(c"libsystemd.so.0".as_ptr(), libc::RTLD_NOW);
        if library.is_null() {
            return None;
        }
        let symbol = |name: &CStr| Some(libc::dlsym(library, name.as_ptr())).filter(|p| !p.is_null());
        Some(Login {
            active: std::mem::transmute::<*mut c_void, Active>(symbol(c"sd_seat_get_active")?),
            class: std::mem::transmute::<*mut c_void, Word>(symbol(c"sd_session_get_class")?),
            state: std::mem::transmute::<*mut c_void, Word>(symbol(c"sd_session_get_state")?),
            listen: std::mem::transmute::<*mut c_void, Listen>(symbol(c"sd_login_monitor_new")?),
            descriptor: std::mem::transmute::<*mut c_void, Of>(symbol(c"sd_login_monitor_get_fd")?),
            flush: std::mem::transmute::<*mut c_void, Of>(symbol(c"sd_login_monitor_flush")?),
        })
    }
}

fn login() -> Option<&'static Login> {
    static LOGIN: OnceLock<Option<Login>> = OnceLock::new();
    LOGIN.get_or_init(load).as_ref()
}

/// Whether the login service can be asked at all: said at the start.
pub fn is_loaded() -> bool {
    login().is_some()
}

/// A string that sd-login allocated.
///
/// # Safety
/// `p` is null or from malloc, ended by a NUL, and owned by the caller.
unsafe fn taken(p: *mut c_char) -> Option<String> {
    if p.is_null() {
        return None;
    }
    // SAFETY: as the caller promises.
    unsafe {
        let s = CStr::from_ptr(p).to_str().ok().map(String::from);
        libc::free(p.cast());
        s
    }
}

pub fn at_screen() -> Option<AtScreen> {
    let login = login()?;
    let mut uid = 0;
    // SAFETY: each call writes only its outputs, on success; each string is
    // taken once.
    unsafe {
        let mut session = std::ptr::null_mut();
        if (login.active)(c"seat0".as_ptr(), &mut session, &mut uid) < 0 {
            return None;
        }
        let session = std::ffi::CString::new(taken(session)?).ok()?;
        let word = |ask: Word| {
            let mut said = std::ptr::null_mut();
            if ask(session.as_ptr(), &mut said) < 0 { None } else { taken(said) }
        };
        let class = word(login.class)?;
        (word(login.state)? == "active").then_some(AtScreen { uid, class })
    }
}

/// Can be read when the login service has written something: another session in
/// front, and much else. For the life of the process.
pub struct Changes {
    monitor: *mut c_void,
    descriptor: RawFd,
    flush: Of,
}

impl Changes {
    pub fn new() -> Option<AsyncFd<Changes>> {
        let login = login()?;
        let mut monitor = std::ptr::null_mut();
        // SAFETY: it writes a monitor of its own on success, and only then is
        // it used. No category: all of them. Nobody closes the monitor, so its
        // descriptor is open for as long as the process.
        unsafe {
            if (login.listen)(std::ptr::null(), &mut monitor) < 0 {
                return None;
            }
            let descriptor = (login.descriptor)(monitor);
            AsyncFd::register(Changes { monitor, descriptor, flush: login.flush }).ok()
        }
    }

    /// Until the next one it cannot be read.
    pub fn flush(&self) {
        // SAFETY: the monitor is there for as long as the process.
        unsafe { (self.flush)(self.monitor) };
    }
}

impl AsRawFd for Changes {
    fn as_raw_fd(&self) -> RawFd {
        self.descriptor
    }
}
