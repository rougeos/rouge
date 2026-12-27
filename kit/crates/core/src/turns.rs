//! What the two threads that make an app's frame, the drawing thread and the JavaScript thread, ask of
//! the kernel's scheduler (docs/threads.md): short turns, for as long as they run (T1578), and a fast
//! core while the app is in front (T1586). The desktop's compositor asks for the same, with a shorter
//! slice (desktop/compositor/src/session.rs).

use std::sync::{Mutex, MutexGuard, PoisonError};

/// The time slice asked for, in nanoseconds (the kernel takes 0.1 to 100 ms). Longer than the
/// compositor's 0.3 ms, so that the compositor can still cut in on an app.
const SLICE_NS: u64 = 500_000;

/// `struct sched_attr` with the two fields that the flags for a least and greatest speed use: the
/// kernel writes all of it back.
#[repr(C)]
struct SchedAttr {
    base: libc::sched_attr,
    util_min: u32,
    util_max: u32,
}

/// Asks the kernel for a short time slice for the calling thread. With every processor busy a thread
/// that wakes waits for the kernel's next tick, unless its slice is shorter than that of the one that
/// runs and the kernel lets it cut in at once. Its share of the processor stays what it was, in
/// shorter turns. No thread or program started from here inherits it.
///
/// A kernel that refuses the call changes nothing, and one before 6.12 takes it and has no slice to
/// set. An app has nothing to do about either, so nothing is said.
pub fn ask_for_short_turns() {
    let size = std::mem::size_of::<SchedAttr>() as u32;
    // SAFETY: numbers only, and zero is a value of each.
    let mut attr: SchedAttr = unsafe { std::mem::zeroed() };
    // SAFETY: the kernel writes `size` bytes of `attr` at most, about the calling thread (0).
    if unsafe { libc::syscall(libc::SYS_sched_getattr, 0, &mut attr, size, 0) } != 0 {
        return;
    }
    // The thread's policy and nice value go back as they were read. SCHED_FLAG_KEEP_PARAMS would keep
    // them too, and the slice with them.
    attr.base.size = size;
    attr.base.sched_flags = libc::SCHED_FLAG_RESET_ON_FORK as u64;
    attr.base.sched_runtime = SLICE_NS;
    // SAFETY: the kernel reads `size` bytes of `attr`, for the calling thread (0).
    unsafe { libc::syscall(libc::SYS_sched_setattr, 0, &attr, 0) };
}

/// The whole of the speed a processor has, on the kernel's scale. Half of it did nothing on one of two
/// machines.
const SPEED_MIN: u32 = 1024;
/// To the kernel, "no least speed of this thread's own": what it had before it asked.
const NO_SPEED_MIN: u32 = u32::MAX;

struct FastCore {
    is_asked: bool,
    javascript: Option<libc::pid_t>,
}

/// Held over every call for the JavaScript thread, which takes its number out as it ends: the number
/// may be another thread's later.
static FAST_CORE: Mutex<FastCore> = Mutex::new(FastCore { is_asked: false, javascript: None });

fn fast_core() -> MutexGuard<'static, FastCore> {
    FAST_CORE.lock().unwrap_or_else(PoisonError::into_inner)
}

/// From the drawing thread: asks for a fast core for it and for the JavaScript thread while they run,
/// or gives the request back. It counts only while a thread runs, so an app at rest costs nothing.
pub fn ask_for_fast_core(is_asked: bool) {
    let mut fast = fast_core();
    fast.is_asked = is_asked;
    set_speed_min(0, is_asked);
    if let Some(javascript) = fast.javascript {
        set_speed_min(javascript, is_asked);
    }
}

/// From the JavaScript thread, at its start: it has what the app asks for from here on, until it ends.
pub fn javascript_runs_here() {
    struct Ends;
    impl Drop for Ends {
        fn drop(&mut self) {
            let mut fast = fast_core();
            // SAFETY: no arguments. Another may have started meanwhile: that one's number stays.
            if fast.javascript == Some(unsafe { libc::gettid() }) {
                fast.javascript = None;
            }
        }
    }
    thread_local!(static ENDS: Ends = const { Ends });
    ENDS.with(|_| {});
    let mut fast = fast_core();
    // SAFETY: no arguments.
    fast.javascript = Some(unsafe { libc::gettid() });
    if fast.is_asked {
        set_speed_min(0, true);
    }
}

/// The least speed of the thread `tid` (0: the calling one). Its slice, policy and nice value stay, and
/// no thread or program started from it inherits any of it. A kernel that refuses changes nothing, and
/// an app has nothing to do about that.
fn set_speed_min(tid: libc::pid_t, is_asked: bool) {
    let size = std::mem::size_of::<SchedAttr>() as u32;
    // SAFETY: numbers only, and zero is a value of each.
    let mut attr: SchedAttr = unsafe { std::mem::zeroed() };
    // SAFETY: the kernel writes `size` bytes of `attr` at most.
    if unsafe { libc::syscall(libc::SYS_sched_getattr, tid, &mut attr, size, 0) } != 0 {
        return;
    }
    attr.base.size = size;
    // Reset on fork every time: it is read with a policy named, and a thread may not take it off again.
    attr.base.sched_flags = (libc::SCHED_FLAG_RESET_ON_FORK | libc::SCHED_FLAG_KEEP_PARAMS | libc::SCHED_FLAG_UTIL_CLAMP_MIN) as u64;
    attr.util_min = if is_asked { SPEED_MIN } else { NO_SPEED_MIN };
    // SAFETY: the kernel reads `size` bytes of `attr`.
    unsafe { libc::syscall(libc::SYS_sched_setattr, tid, &attr, 0) };
}
