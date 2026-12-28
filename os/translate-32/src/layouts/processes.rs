//! Processes, their limits and the computer's state.
use crate::layouts;

layouts! {
    /// A segment that a thread asks for; its data lies at `base`.
    struct Segment32: 32 "struct user_desc" in Header("asm/ldt.h") {
        entry: u32 = "entry_number",
        base: u32 = "base_addr",
        limit: u32 = "limit",
        flags: u32 = "",
    }

    struct Limit64: 64 "struct rlimit" in Header("linux/resource.h") {
        now: u64 = "rlim_cur",
        most: u64 = "rlim_max",
    }

    struct Limit32: 32 "struct rlimit" in Header("linux/resource.h") {
        now: u32 = "rlim_cur",
        most: u32 = "rlim_max",
    }

    struct Computer64: 64 "struct sysinfo" in Header("linux/sysinfo.h") {
        uptime: i64 = "uptime",
        loads: [u64; 3] = "loads",
        memory: [u64; 6] = "totalram freeram sharedram bufferram totalswap freeswap",
        processes: u16 = "procs",
        gap: [u16; 3] = "",
        high_memory: [u64; 2] = "totalhigh freehigh",
        unit: u32 = "mem_unit",
        gap_after: u32 = "",
    }

    struct Computer32: 32 "struct sysinfo" in Header("linux/sysinfo.h") {
        uptime: i32 = "uptime",
        loads: [u32; 3] = "loads",
        memory: [u32; 6] = "totalram freeram sharedram bufferram totalswap freeswap",
        processes: u16 = "procs",
        gap: u16 = "pad",
        high_memory: [u32; 2] = "totalhigh freehigh",
        unit: u32 = "mem_unit",
        unused: [u8; 8] = "_f",
    }

    /// The head of a thread's list of locks that must not stay locked when it ends.
    struct LockList32: 32 "struct robust_list_head" in Header("linux/futex.h") {
        first: u32 = "list",
        word_offset: i32 = "futex_offset",
        in_progress: u32 = "list_op_pending",
    }
}
