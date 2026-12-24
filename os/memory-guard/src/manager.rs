//! Telling people's service managers, over each person's own bus, on a
//! thread of its own: a manager short of memory can take seconds, and the
//! service must not wait for it. libsystemd is loaded at run time.

use crate::guard::{Manager, Verb};
use std::ffi::{c_char, c_int, c_void, CStr, CString};
use std::sync::mpsc;
use std::time::{Duration, Instant};

/// How long one call may take before the rest of its batch is given up.
const CALL: Duration = Duration::from_secs(20);

enum Job {
    Tell(u32, Verb, Vec<String>),
    /// Answered when everything sent before it is done.
    Done(mpsc::Sender<()>),
}

pub struct Teller(mpsc::Sender<Job>);

impl Teller {
    pub fn start() -> std::io::Result<Teller> {
        let (tx, rx) = mpsc::channel();
        std::thread::Builder::new().name("managers".into()).stack_size(256 * 1024).spawn(move || {
            let bus = Bus::load();
            if bus.is_none() {
                eprintln!("libsystemd cannot be loaded: people's service managers are not told");
            }
            for job in rx {
                match job {
                    Job::Tell(uid, verb, units) => {
                        if let Some(bus) = &bus {
                            if let Err(e) = bus.tell(uid, verb, &units) {
                                eprintln!("uid {uid}: the service manager was not told: {e}");
                            }
                        }
                    }
                    Job::Done(tx) => {
                        let _ = tx.send(());
                    }
                }
            }
        })?;
        Ok(Teller(tx))
    }

    /// Wait, at most `time`, for what was sent so far.
    pub fn wait(&self, time: Duration) {
        let (tx, rx) = mpsc::channel();
        if self.0.send(Job::Done(tx)).is_ok() {
            let _ = rx.recv_timeout(time);
        }
    }
}

impl Manager for Teller {
    fn tell(&mut self, uid: u32, verb: Verb, units: Vec<String>) {
        let _ = self.0.send(Job::Tell(uid, verb, units));
    }
}

#[repr(C)]
struct BusError {
    name: *const c_char,
    message: *const c_char,
    need_free: c_int,
}

type P = *mut c_void;

struct Bus {
    new: unsafe extern "C" fn(*mut P) -> c_int,
    set_address: unsafe extern "C" fn(P, *const c_char) -> c_int,
    set_bus_client: unsafe extern "C" fn(P, c_int) -> c_int,
    set_timeout: unsafe extern "C" fn(P, u64) -> c_int,
    start: unsafe extern "C" fn(P) -> c_int,
    call: unsafe extern "C" fn(P, *const c_char, *const c_char, *const c_char, *const c_char, *mut BusError, *mut P, *const c_char, ...) -> c_int,
    error_free: unsafe extern "C" fn(*mut BusError),
    message_unref: unsafe extern "C" fn(P) -> P,
    close: unsafe extern "C" fn(P) -> P,
}

/// Set this thread's effective user ID and no other thread's: the libc
/// function changes the whole process.
fn set_effective_uid(uid: u32) -> std::io::Result<()> {
    // SAFETY: plain numbers; -1 leaves an ID as it is.
    let r = unsafe { libc::syscall(libc::SYS_setresuid, -1 as libc::c_long, uid as libc::c_long, -1 as libc::c_long) };
    if r == 0 {
        Ok(())
    } else {
        Err(std::io::Error::last_os_error())
    }
}

impl Bus {
    fn load() -> Option<Bus> {
        // SAFETY: a library name; the symbols have the types of sd-bus.h.
        unsafe {
            let h = libc::dlopen(c"libsystemd.so.0".as_ptr(), libc::RTLD_NOW);
            if h.is_null() {
                return None;
            }
            let sym = |name: &CStr| Some(libc::dlsym(h, name.as_ptr())).filter(|p| !p.is_null());
            Some(Bus {
                new: std::mem::transmute::<P, _>(sym(c"sd_bus_new")?),
                set_address: std::mem::transmute::<P, _>(sym(c"sd_bus_set_address")?),
                set_bus_client: std::mem::transmute::<P, _>(sym(c"sd_bus_set_bus_client")?),
                set_timeout: std::mem::transmute::<P, _>(sym(c"sd_bus_set_method_call_timeout")?),
                start: std::mem::transmute::<P, _>(sym(c"sd_bus_start")?),
                call: std::mem::transmute::<P, _>(sym(c"sd_bus_call_method")?),
                error_free: std::mem::transmute::<P, _>(sym(c"sd_bus_error_free")?),
                message_unref: std::mem::transmute::<P, _>(sym(c"sd_bus_message_unref")?),
                close: std::mem::transmute::<P, _>(sym(c"sd_bus_flush_close_unref")?),
            })
        }
    }

    /// Freeze or thaw each unit through the person's manager. Their bus
    /// takes the person alone, so this thread is the person while it
    /// connects, which is when the bus learns who it is.
    fn tell(&self, uid: u32, verb: Verb, units: &[String]) -> Result<(), String> {
        let address = CString::new(format!("unix:path=/run/user/{uid}/bus")).map_err(|e| e.to_string())?;
        let method = match verb {
            Verb::Freeze => c"FreezeUnit",
            Verb::Thaw => c"ThawUnit",
        };
        // SAFETY: each call gets the bus it made and valid strings; the bus
        // and each reply and error are released.
        unsafe {
            let mut bus: P = std::ptr::null_mut();
            if (self.new)(&mut bus) < 0 {
                return Err("no bus".into());
            }
            (self.set_address)(bus, address.as_ptr());
            (self.set_bus_client)(bus, 1);
            (self.set_timeout)(bus, CALL.as_micros() as u64);
            let started = set_effective_uid(uid).map(|()| (self.start)(bus));
            if set_effective_uid(0).is_err() {
                // Never go on as somebody else.
                std::process::abort();
            }
            let result = match started {
                Err(e) => Err(format!("cannot act as the person: {e}")),
                Ok(r) if r < 0 => Err(format!("cannot reach their bus: {}", std::io::Error::from_raw_os_error(-r))),
                Ok(_) => {
                    for unit in units {
                        let Ok(name) = CString::new(unit.as_str()) else { continue };
                        let mut error = BusError { name: std::ptr::null(), message: std::ptr::null(), need_free: 0 };
                        let mut reply: P = std::ptr::null_mut();
                        let before = Instant::now();
                        // The unit's name is an argument of the call.
                        let r = (self.call)(
                            bus,
                            c"org.freedesktop.systemd1".as_ptr(),
                            c"/org/freedesktop/systemd1".as_ptr(),
                            c"org.freedesktop.systemd1.Manager".as_ptr(),
                            method.as_ptr(),
                            &mut error,
                            &mut reply,
                            c"s".as_ptr(),
                            name.as_ptr(),
                        );
                        (self.message_unref)(reply);
                        (self.error_free)(&mut error);
                        // A unit that has ended, or is none of the manager's,
                        // is refused at once; a manager that does not answer
                        // is not asked about the rest.
                        if r < 0 && before.elapsed() >= CALL {
                            break;
                        }
                    }
                    Ok(())
                }
            };
            (self.close)(bus);
            result
        }
    }
}
