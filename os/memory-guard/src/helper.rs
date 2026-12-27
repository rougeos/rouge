//! `rouge-memory tell UID`: speaks to one person's service manager, over
//! their bus, for the guard. What is at the other end of that bus is the
//! person's, and can send much: so this is a process of its own, which is
//! the person and nothing else, with little memory, and the one the kernel
//! takes first. libsystemd is loaded here only.
//!
//! A line in is `F unit` or `T unit`; the line out is `ok`, `gone` (the
//! manager has no such unit at work) or `no` (it will not now). Anything
//! else that goes wrong ends the process.

use std::ffi::{c_char, c_int, c_void, CStr, CString};
use std::io::{self, BufRead, Write};
use std::os::unix::fs::MetadataExt;
use std::time::Duration;

/// The most this process may take for itself. A message of the bus that
/// announces more ends it.
pub const DATA: u64 = 8 * 1024 * 1024;
/// How long one call may take.
const CALL: Duration = Duration::from_secs(3);

#[repr(C)]
struct BusError {
    name: *const c_char,
    message: *const c_char,
    need_free: c_int,
}

type P = *mut c_void;

struct Bus {
    bus: P,
    call: unsafe extern "C" fn(P, *const c_char, *const c_char, *const c_char, *const c_char, *mut BusError, *mut P, *const c_char, ...) -> c_int,
    error_free: unsafe extern "C" fn(*mut BusError),
    message_unref: unsafe extern "C" fn(P) -> P,
}

impl Bus {
    fn open(address: &CStr) -> Option<Bus> {
        // SAFETY: a library name; the symbols have the types of sd-bus.h;
        // each call gets the bus it made and valid strings. The process
        // ends with the bus, so nothing is released.
        unsafe {
            let h = libc::dlopen(c"libsystemd.so.0".as_ptr(), libc::RTLD_NOW);
            if h.is_null() {
                return None;
            }
            let sym = |name: &CStr| Some(libc::dlsym(h, name.as_ptr())).filter(|p| !p.is_null());
            let new: unsafe extern "C" fn(*mut P) -> c_int = std::mem::transmute::<P, _>(sym(c"sd_bus_new")?);
            let set_address: unsafe extern "C" fn(P, *const c_char) -> c_int = std::mem::transmute::<P, _>(sym(c"sd_bus_set_address")?);
            let set_bus_client: unsafe extern "C" fn(P, c_int) -> c_int = std::mem::transmute::<P, _>(sym(c"sd_bus_set_bus_client")?);
            let set_timeout: unsafe extern "C" fn(P, u64) -> c_int = std::mem::transmute::<P, _>(sym(c"sd_bus_set_method_call_timeout")?);
            let start: unsafe extern "C" fn(P) -> c_int = std::mem::transmute::<P, _>(sym(c"sd_bus_start")?);
            let call = std::mem::transmute::<P, _>(sym(c"sd_bus_call_method")?);
            let error_free = std::mem::transmute::<P, _>(sym(c"sd_bus_error_free")?);
            let message_unref = std::mem::transmute::<P, _>(sym(c"sd_bus_message_unref")?);
            let mut bus: P = std::ptr::null_mut();
            if new(&mut bus) < 0 {
                return None;
            }
            set_address(bus, address.as_ptr());
            set_bus_client(bus, 1);
            set_timeout(bus, CALL.as_micros() as u64);
            (start(bus) >= 0).then_some(Bus { bus, call, error_free, message_unref })
        }
    }

    /// The line to answer with; None where the bus is not to be used again.
    fn say(&self, method: &CStr, unit: &CStr) -> Option<&'static str> {
        let mut error = BusError { name: std::ptr::null(), message: std::ptr::null(), need_free: 0 };
        let mut reply: P = std::ptr::null_mut();
        // SAFETY: the unit's name is an argument of the call; reply and
        // error are released after they are read.
        unsafe {
            let r = (self.call)(
                self.bus,
                c"org.freedesktop.systemd1".as_ptr(),
                c"/org/freedesktop/systemd1".as_ptr(),
                c"org.freedesktop.systemd1.Manager".as_ptr(),
                method.as_ptr(),
                &mut error,
                &mut reply,
                c"s".as_ptr(),
                unit.as_ptr(),
            );
            let answer = if r >= 0 {
                Some("ok")
            } else if error.name.is_null() {
                None
            } else {
                match CStr::from_ptr(error.name).to_bytes() {
                    b"org.freedesktop.systemd1.NoSuchUnit" | b"org.freedesktop.systemd1.UnitInactive" => Some("gone"),
                    b"org.freedesktop.DBus.Error.NoReply" | b"org.freedesktop.DBus.Error.Timeout" | b"org.freedesktop.DBus.Error.Disconnected" | b"System.Error.ETIMEDOUT" | b"org.freedesktop.DBus.Error.LimitsExceeded" | b"org.freedesktop.DBus.Error.NoMemory" => None,
                    _ => Some("no"),
                }
            };
            (self.message_unref)(reply);
            (self.error_free)(&mut error);
            answer
        }
    }
}

/// Be the person, with their rights and no others, and be small. `folder` is
/// their runtime folder.
fn confine(uid: u32, folder: &str) -> io::Result<()> {
    let gid = std::fs::metadata(folder)?.gid();
    std::fs::write("/proc/self/oom_score_adj", "1000")?;
    let limit = libc::rlimit { rlim_cur: DATA as libc::rlim_t, rlim_max: DATA as libc::rlim_t };
    let check = |r: c_int| if r == 0 { Ok(()) } else { Err(io::Error::last_os_error()) };
    // SAFETY: a struct and plain numbers.
    unsafe {
        check(libc::setrlimit(libc::RLIMIT_DATA, &limit))?;
        // Become them, where we are root and are not them already: the
        // build's sandbox runs the tests as a root that may not.
        if libc::getuid() == 0 && uid != 0 {
            check(libc::setgroups(0, std::ptr::null()))?;
            check(libc::setresgid(gid, gid, gid))?;
            check(libc::setresuid(uid, uid, uid))?;
        }
    }
    Ok(())
}

pub fn run(uid: u32, folder: &str) -> io::Result<()> {
    confine(uid, folder)?;
    let address = CString::new(format!("unix:path={folder}/bus")).map_err(io::Error::other)?;
    let bus = Bus::open(&address).ok_or_else(|| io::Error::other("cannot reach their bus"))?;
    let mut out = io::stdout();
    for line in io::stdin().lock().lines() {
        let line = line?;
        let (word, unit) = line.split_once(' ').ok_or(io::ErrorKind::InvalidData)?;
        let method = if word == "F" { c"FreezeUnit" } else { c"ThawUnit" };
        let unit = CString::new(unit).map_err(io::Error::other)?;
        let answer = bus.say(method, &unit).ok_or_else(|| io::Error::other("their bus does not answer"))?;
        writeln!(out, "{answer}")?;
        out.flush()?;
    }
    Ok(())
}
