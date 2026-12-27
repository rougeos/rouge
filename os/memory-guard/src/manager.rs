//! Telling people's service managers, over each person's own bus: a manager
//! short of memory can take seconds, and the service must not wait for it.
//! Each person with something to hear has a thread of their own, so that a
//! bus that does not answer holds up its own person only; of each unit only
//! the last state wanted is kept, so that nothing piles up and no freeze is
//! told after the thaw that replaced it. libsystemd is loaded at run time.

use crate::cgroups::open_at;
use crate::guard::{Manager, Verb};
use std::collections::{BTreeMap, BTreeSet};
use std::ffi::{c_char, c_int, c_void, CStr, CString};
use std::os::fd::AsRawFd;
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::time::{Duration, Instant};

/// How long one person's batch may take, every call of it together.
const BATCH: Duration = Duration::from_secs(20);
/// The most units held for one person: they can make names without end.
const HELD: usize = 4096;

/// How a batch reaches a person's manager. `replaced` says that a newer
/// word for a unit is waiting, and this one is not to be said.
type Deliver = dyn Fn(u32, &[(String, Verb)], &dyn Fn(&str) -> bool) -> Result<(), String> + Send + Sync;

#[derive(Default)]
struct Waiting {
    /// Per person and unit: when it was said, and what.
    pending: BTreeMap<u32, BTreeMap<String, (u64, Verb)>>,
    /// Who has a thread.
    busy: BTreeSet<u32>,
    said: u64,
}

#[derive(Default)]
struct Shared {
    waiting: Mutex<Waiting>,
    done: Condvar,
}

impl Shared {
    fn lock(&self) -> MutexGuard<'_, Waiting> {
        self.waiting.lock().unwrap_or_else(|e| e.into_inner())
    }
}

#[derive(Clone)]
pub struct Teller {
    shared: Arc<Shared>,
    deliver: Arc<Deliver>,
}

impl Teller {
    pub fn start() -> Teller {
        let bus = Bus::load();
        if bus.is_none() {
            rouge_peer::log!("libsystemd cannot be loaded: people's service managers are not told");
        }
        Teller::with(move |uid, batch, replaced| bus.as_ref().map_or(Ok(()), |b| b.tell(uid, batch, replaced)))
    }

    fn with(deliver: impl Fn(u32, &[(String, Verb)], &dyn Fn(&str) -> bool) -> Result<(), String> + Send + Sync + 'static) -> Teller {
        Teller { shared: Arc::default(), deliver: Arc::new(deliver) }
    }

    /// One person's thread: batches until nothing waits for them.
    fn run(&self, uid: u32) {
        loop {
            let mut batch: Vec<(u64, String, Verb)> = {
                let mut w = self.shared.lock();
                let Some(units) = w.pending.remove(&uid) else {
                    w.busy.remove(&uid);
                    self.shared.done.notify_all();
                    return;
                };
                units.into_iter().map(|(unit, (said, verb))| (said, unit, verb)).collect()
            };
            // In the order they were said: the largest unit first.
            batch.sort_by_key(|b| b.0);
            let batch: Vec<(String, Verb)> = batch.into_iter().map(|(_, unit, verb)| (unit, verb)).collect();
            let replaced = |unit: &str| self.shared.lock().pending.get(&uid).is_some_and(|p| p.contains_key(unit));
            if let Err(e) = (self.deliver)(uid, &batch, &replaced) {
                rouge_peer::log!("uid {uid}: the service manager was not told: {e}");
            }
        }
    }

    /// Wait, at most `time`, until nothing waits for this person, or for
    /// anybody. False if something still does.
    pub fn wait(&self, uid: Option<u32>, time: Duration) -> bool {
        let busy = |w: &mut Waiting| match uid {
            Some(uid) => w.busy.contains(&uid),
            None => !w.busy.is_empty(),
        };
        let waited = self.shared.done.wait_timeout_while(self.shared.lock(), time, busy).unwrap_or_else(|e| e.into_inner());
        !waited.1.timed_out()
    }
}

impl Manager for Teller {
    fn tell(&mut self, uid: u32, verb: Verb, units: Vec<String>) {
        let mut w = self.shared.lock();
        for unit in units {
            w.said += 1;
            let said = w.said;
            let pending = w.pending.entry(uid).or_default();
            if pending.len() < HELD || pending.contains_key(&unit) {
                pending.insert(unit, (said, verb));
            }
        }
        if !w.pending.contains_key(&uid) || !w.busy.insert(uid) {
            return;
        }
        let this = self.clone();
        // It takes the lock first thing, so it starts when this returns.
        if let Err(e) = std::thread::Builder::new().name("managers".into()).stack_size(256 * 1024).spawn(move || this.run(uid)) {
            rouge_peer::log!("uid {uid}: no thread to tell the service manager with: {e}");
            w.busy.remove(&uid);
        }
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
                // Not the flushing one: every call has had its answer or
                // its time, and a flush to a bus that never answers has no
                // end.
                close: std::mem::transmute::<P, _>(sym(c"sd_bus_close_unref")?),
            })
        }
    }

    /// Freeze or thaw each unit through the person's manager. Their bus
    /// takes the person alone, so this thread is the person while it
    /// connects, which is when the bus learns who it is.
    fn tell(&self, uid: u32, units: &[(String, Verb)], replaced: &dyn Fn(&str) -> bool) -> Result<(), String> {
        // The bus is the person's to put where they like: opened without
        // following anything, and connected to by what was opened.
        let folder = std::fs::File::open(format!("/run/user/{uid}")).map_err(|e| format!("no runtime folder: {e}"))?;
        let socket = open_at(&folder, "bus", libc::O_PATH).map_err(|e| format!("no bus: {e}"))?;
        let address = CString::new(format!("unix:path=/proc/self/fd/{}", socket.as_raw_fd())).map_err(|e| e.to_string())?;
        let began = Instant::now();
        // SAFETY: each call gets the bus it made and valid strings; the bus
        // and each reply and error are released.
        unsafe {
            let mut bus: P = std::ptr::null_mut();
            if (self.new)(&mut bus) < 0 {
                return Err("no bus".into());
            }
            (self.set_address)(bus, address.as_ptr());
            (self.set_bus_client)(bus, 1);
            (self.set_timeout)(bus, BATCH.as_micros() as u64);
            let started = set_effective_uid(uid).map(|()| (self.start)(bus));
            if set_effective_uid(0).is_err() {
                // Never go on as somebody else.
                std::process::abort();
            }
            let result = match started {
                Err(e) => Err(format!("cannot act as the person: {e}")),
                Ok(r) if r < 0 => Err(format!("cannot reach their bus: {}", std::io::Error::from_raw_os_error(-r))),
                Ok(_) => {
                    let mut result = Ok(());
                    for (unit, verb) in units {
                        let Ok(name) = CString::new(unit.as_str()) else { continue };
                        if replaced(unit) {
                            continue;
                        }
                        let left = BATCH.saturating_sub(began.elapsed());
                        if left < Duration::from_millis(1) {
                            result = Err("it takes too long; the rest of this batch is left".into());
                            break;
                        }
                        (self.set_timeout)(bus, left.as_micros() as u64);
                        let method = match verb {
                            Verb::Freeze => c"FreezeUnit",
                            Verb::Thaw => c"ThawUnit",
                        };
                        let mut error = BusError { name: std::ptr::null(), message: std::ptr::null(), need_free: 0 };
                        let mut reply: P = std::ptr::null_mut();
                        // The unit's name is an argument of the call. A unit
                        // that has ended, or is none of the manager's, is
                        // refused at once.
                        (self.call)(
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
                    }
                    result
                }
            };
            (self.close)(bus);
            result
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;

    fn s(n: u64) -> Duration {
        Duration::from_secs(n)
    }

    #[test]
    fn a_bus_that_does_not_answer_holds_up_its_own_person_only() {
        let (told, heard) = mpsc::channel();
        let (answer, held) = mpsc::channel::<()>();
        let (told, held) = (Mutex::new(told), Mutex::new(held));
        let mut t = Teller::with(move |uid, batch, _| {
            told.lock().unwrap().send((uid, batch.to_vec())).unwrap();
            if uid == 1000 {
                held.lock().unwrap().recv_timeout(s(5)).ok();
            }
            Ok(())
        });
        let names = |n: &[&str]| n.iter().map(|x| x.to_string()).collect::<Vec<_>>();
        t.tell(1000, Verb::Freeze, names(&["a"]));
        assert_eq!(heard.recv_timeout(s(2)).unwrap().0, 1000);
        // While 1000 hangs: what is said of a unit of theirs replaces what
        // was not yet told.
        t.tell(1000, Verb::Freeze, names(&["c", "b"]));
        t.tell(1000, Verb::Freeze, names(&["b"]));
        t.tell(1000, Verb::Thaw, names(&["b"]));
        t.tell(1001, Verb::Thaw, names(&["x"]));
        assert_eq!(heard.recv_timeout(s(2)).unwrap(), (1001, vec![("x".into(), Verb::Thaw)]));
        assert!(t.wait(Some(1001), s(2)), "another person is not waited for");
        assert!(!t.wait(Some(1000), Duration::from_millis(50)));
        answer.send(()).unwrap();
        assert_eq!(heard.recv_timeout(s(2)).unwrap(), (1000, vec![("c".into(), Verb::Freeze), ("b".into(), Verb::Thaw)]));
        answer.send(()).unwrap();
        assert!(t.wait(None, s(2)));
    }
}
