//! Times, clocks and what counts the time a program used.
use crate::layouts;

layouts! {
    struct Timespec64: 64 "struct __kernel_timespec" in Header("linux/time_types.h") {
        seconds: i64 = "tv_sec",
        nanoseconds: i64 = "tv_nsec",
    }

    struct Timespec32: 32 "struct __kernel_old_timespec" in Header("linux/time_types.h") {
        seconds: i32 = "tv_sec",
        nanoseconds: i32 = "tv_nsec",
    }

    /// The form for years after 2038. Only the lower half of the nanoseconds counts.
    struct LongTimespec32: 32 "struct __kernel_timespec" in Header("linux/time_types.h") {
        seconds: [u32; 2] = "tv_sec",
        nanoseconds: [i32; 2] = "tv_nsec",
    }

    struct Timeval64: 64 "struct __kernel_old_timeval" in Header("linux/time_types.h") {
        seconds: i64 = "tv_sec",
        microseconds: i64 = "tv_usec",
    }

    struct Timeval32: 32 "struct __kernel_old_timeval" in Header("linux/time_types.h") {
        seconds: i32 = "tv_sec",
        microseconds: i32 = "tv_usec",
    }

    struct FileTimes64: 64 "struct utimbuf" in Header("linux/utime.h") {
        read_at: i64 = "actime",
        changed_at: i64 = "modtime",
    }

    struct FileTimes32: 32 "struct utimbuf" in Header("linux/utime.h") {
        read_at: i32 = "actime",
        changed_at: i32 = "modtime",
    }

    struct Times64: 64 "struct tms" in Header("linux/times.h") {
        all: [i64; 4] = "tms_utime tms_stime tms_cutime tms_cstime",
    }

    struct Times32: 32 "struct tms" in Header("linux/times.h") {
        all: [i32; 4] = "tms_utime tms_stime tms_cutime tms_cstime",
    }

    /// Two times, then fourteen counts.
    struct Usage64: 64 "struct rusage" in Header("linux/resource.h") {
        user_and_system: [i64; 4] = "ru_utime ru_stime",
        counts: [i64; 14] = "ru_maxrss ru_ixrss ru_idrss ru_isrss ru_minflt ru_majflt ru_nswap ru_inblock ru_oublock \
            ru_msgsnd ru_msgrcv ru_nsignals ru_nvcsw ru_nivcsw",
    }

    struct Usage32: 32 "struct rusage" in Header("linux/resource.h") {
        user_and_system: [i32; 4] = "ru_utime ru_stime",
        counts: [i32; 14] = "ru_maxrss ru_ixrss ru_idrss ru_isrss ru_minflt ru_majflt ru_nswap ru_inblock ru_oublock \
            ru_msgsnd ru_msgrcv ru_nsignals ru_nvcsw ru_nivcsw",
    }

    struct ClockChange64: 64 "struct __kernel_timex" in Header("linux/timex.h") {
        modes: u32 = "modes",
        gap: u32 = "",
        first: [i64; 4] = "offset freq maxerror esterror",
        status: i32 = "status",
        gap_after_status: u32 = "",
        second: [i64; 3] = "constant precision tolerance",
        time: Timeval64 = "time",
        tick: i64 = "tick",
        frequency: i64 = "ppsfreq",
        jitter: i64 = "jitter",
        shift: i32 = "shift",
        gap_after_shift: u32 = "",
        third: [i64; 5] = "stabil jitcnt calcnt errcnt stbcnt",
        tai: i32 = "tai",
        unused: [u32; 11] = "",
    }

    struct ClockChange32: 64 "struct old_timex32" in Source("include/linux/time32.h") {
        modes: u32 = "modes",
        first: [i32; 4] = "offset freq maxerror esterror",
        status: i32 = "status",
        second: [i32; 3] = "constant precision tolerance",
        time: Timeval32 = "time",
        tick: i32 = "tick",
        frequency: i32 = "ppsfreq",
        jitter: i32 = "jitter",
        shift: i32 = "shift",
        third: [i32; 5] = "stabil jitcnt calcnt errcnt stbcnt",
        tai: i32 = "tai",
        unused: [u32; 11] = "",
    }
}
