// SPDX-License-Identifier: MIT
//! Who may call: root, and the person at the screen or the setup of a new
//! computer that is on it, outside a sandbox. Whatever cannot be read is a no.
//!
//! The kernel says who calls (rouge-peer). Who is at the screen is the login
//! service's word, read by its own library from the files it keeps in /run:
//! nothing to wait for, so it is asked before a call is read, after it, and
//! once a second while a list is open. The same library says when to look again
//! for whose Wi-Fi counts (`Changes`).

use std::ffi::{CStr, c_char, c_int, c_void};
use std::os::fd::{AsRawFd, RawFd};
use std::sync::OnceLock;

use rouge_peer::{Caller, Kind};
use tokio::io::unix::AsyncFd;

/// People's accounts, and the user of the setup's screens
/// (os/files/services/users).
const PEOPLE: std::ops::RangeInclusive<u32> = 1000..=60000;
const SETUP: u32 = 855;

/// Where a call comes from, as far as it matters here.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Who {
    Root,
    /// A program outside any sandbox, of this account.
    Program(u32),
    /// A sandboxed app, or a system service.
    Another,
}

impl Who {
    pub fn of(caller: &Caller) -> Who {
        match caller.kind() {
            Kind::Root => Who::Root,
            _ if caller.is_user_unsandboxed() => Who::Program(caller.uid()),
            Kind::System { .. } if caller.uid() == SETUP => Who::Program(SETUP),
            _ => Who::Another,
        }
    }

    /// The person whose program it is; None: root, the setup, or a service.
    pub fn person(self) -> Option<u32> {
        if let Who::Program(uid) = self { Some(uid).filter(|uid| PEOPLE.contains(uid)) } else { None }
    }
}

/// The active session at the screen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AtScreen {
    pub uid: u32,
    /// The login service's word for the kind of session.
    pub class: String,
}

/// The person whose session it is; None for the sign-in screen and the setup.
pub fn person(screen: &AtScreen) -> Option<u32> {
    (screen.class.starts_with("user") && PEOPLE.contains(&screen.uid)).then_some(screen.uid)
}

/// The one place that says who may. The sign-in screen (a `greeter` too) reads
/// the file and may not call.
pub fn may(who: Who, screen: Option<&AtScreen>) -> bool {
    match (who, screen) {
        (Who::Root, _) => true,
        (Who::Program(uid), Some(s)) if s.uid == uid => person(s).is_some() || (s.class == "greeter" && uid == SETUP),
        _ => false,
    }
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
