//! Short turns for the two threads that make an app's frame, the drawing thread and the JavaScript
//! thread (docs/threads.md, "Short turns"; T1578). The desktop's compositor asks for the same, with
//! a shorter slice (desktop/compositor/src/session.rs).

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

/// FOR THE MEASUREMENT ONLY (T1586), gone before anything lands: with `KIT_FAST_CORE` naming this
/// thread ("drawing": the drawing thread; "both": it and the JavaScript one), asks for the fast core
/// for the whole of the thread's life. Says what the kernel then holds, whatever was asked.
pub fn measure_fast_core(thread: &str) {
    let Ok(mode) = std::env::var("KIT_FAST_CORE") else { return };
    let size = std::mem::size_of::<SchedAttr>() as u32;
    // SAFETY: numbers only, and zero is a value of each.
    let mut attr: SchedAttr = unsafe { std::mem::zeroed() };
    // SAFETY: the kernel writes `size` bytes of `attr` at most, about the calling thread (0).
    let read = |attr: &mut SchedAttr| unsafe { libc::syscall(libc::SYS_sched_getattr, 0, attr, size, 0) } == 0;
    let mut said = String::new();
    if (mode == "both" || (mode == "drawing" && thread == "drawing")) && read(&mut attr) {
        attr.base.size = size;
        attr.base.sched_flags = (libc::SCHED_FLAG_RESET_ON_FORK | libc::SCHED_FLAG_KEEP_PARAMS | libc::SCHED_FLAG_UTIL_CLAMP_MIN) as u64;
        attr.util_min = 1024;
        // SAFETY: the kernel reads `size` bytes of `attr`, for the calling thread (0).
        if unsafe { libc::syscall(libc::SYS_sched_setattr, 0, &attr, 0) } != 0 {
            said = format!(" refused ({})", std::io::Error::last_os_error());
        }
    }
    // SAFETY: no arguments.
    let tid = unsafe { libc::gettid() };
    let held = if read(&mut attr) { attr.util_min.to_string() } else { "unread".to_string() };
    eprintln!("kit fast core: {thread} {tid} holds {held}{said}");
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
