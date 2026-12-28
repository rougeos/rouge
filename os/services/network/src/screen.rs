// SPDX-License-Identifier: MIT
//! Who may call: root, and the person at the screen or the setup of a new
//! computer that is on it, outside a sandbox. Whatever cannot be read is a no.
//!
//! The kernel says who calls (rouge-peer). Who is at the screen is the login
//! service's word, read by its own library from the files it keeps in /run:
//! nothing to wait for, so it is asked before a call is read, after it, and
//! once a second while a list is open.

use std::ffi::{CStr, c_char, c_int, c_void};
use std::sync::OnceLock;

use rouge_peer::{Caller, Kind};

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
}

/// The active session at the screen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AtScreen {
    pub uid: u32,
    /// The login service's word for the kind of session.
    pub class: String,
}

/// The one place that says who may. The sign-in screen (a `greeter` too) reads
/// the file and may not call.
pub fn may(who: Who, screen: Option<&AtScreen>) -> bool {
    match (who, screen) {
        (Who::Root, _) => true,
        (Who::Program(uid), Some(s)) if s.uid == uid => {
            (s.class.starts_with("user") && PEOPLE.contains(&uid)) || (s.class == "greeter" && uid == SETUP)
        }
        _ => false,
    }
}

/// Of those, who may have the network asked whether it wants a sign-in page.
/// Not the setup of a new computer: whether that may is the owner's question
/// (T751), and this line alone is the answer.
pub fn may_check(who: Who) -> bool {
    who != Who::Program(SETUP)
}

type Active = unsafe extern "C" fn(*const c_char, *mut *mut c_char, *mut libc::uid_t) -> c_int;
type Word = unsafe extern "C" fn(*const c_char, *mut *mut c_char) -> c_int;

struct Login {
    active: Active,
    class: Word,
    state: Word,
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
