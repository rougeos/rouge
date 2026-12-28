//! Signals: what the kernel gives the translator, and the frames that the translator builds for the
//! program's handlers as the kernel does for a 32-bit program.
use crate::layouts;

layouts! {
    struct Action64: 64 "struct sigaction" in Header("asm/signal.h") {
        handler: u64 = "sa_handler",
        flags: u64 = "sa_flags",
        restorer: u64 = "sa_restorer",
        mask: u64 = "sa_mask",
    }

    struct Action32: 64 "struct compat_sigaction" in Source("include/linux/compat.h") {
        handler: u32 = "sa_handler",
        flags: u32 = "sa_flags",
        restorer: u32 = "sa_restorer",
        mask: [u32; 2] = "sa_mask",
    }

    struct OldAction32: 64 "struct compat_old_sigaction" in Source("include/linux/compat.h") {
        handler: u32 = "sa_handler",
        mask: u32 = "sa_mask",
        flags: u32 = "sa_flags",
        restorer: u32 = "sa_restorer",
    }

    struct Stack64: 64 "stack_t" in Header("asm/signal.h") {
        start: u64 = "ss_sp",
        flags: u32 = "ss_flags",
        gap: u32 = "",
        size: u64 = "ss_size",
    }

    struct Stack32: 32 "stack_t" in Header("asm/signal.h") {
        start: u32 = "ss_sp",
        flags: u32 = "ss_flags",
        size: u32 = "ss_size",
    }

    /// What is told of a signal. What follows the first three depends on them (signals.rs).
    struct SignalInfo64: 64 "siginfo_t" in Header("asm/siginfo.h") {
        signal: i32 = "si_signo",
        error: i32 = "si_errno",
        code: i32 = "si_code",
        gap: u32 = "",
        rest: [u32; 28] = "_sifields..",
    }

    struct SignalInfo32: 32 "siginfo_t" in Header("asm/siginfo.h") {
        signal: i32 = "si_signo",
        error: i32 = "si_errno",
        code: i32 = "si_code",
        rest: [u32; 29] = "_sifields..",
    }

    struct Registers64: 64 "struct sigcontext_64" in Header("asm/sigcontext.h") {
        r8: u64 = "r8",
        r9: u64 = "r9",
        r10: u64 = "r10",
        r11: u64 = "r11",
        r12: u64 = "r12",
        r13: u64 = "r13",
        r14: u64 = "r14",
        r15: u64 = "r15",
        rdi: u64 = "di",
        rsi: u64 = "si",
        rbp: u64 = "bp",
        rbx: u64 = "bx",
        rdx: u64 = "dx",
        rax: u64 = "ax",
        rcx: u64 = "cx",
        rsp: u64 = "sp",
        rip: u64 = "ip",
        flags: u64 = "flags",
        cs: u16 = "cs",
        gs: u16 = "gs",
        fs: u16 = "fs",
        ss: u16 = "ss",
        error: u64 = "err",
        trap: u64 = "trapno",
        old_mask: u64 = "oldmask",
        address: u64 = "cr2",
        state: u64 = "fpstate",
        reserved: [u64; 8] = "reserved1",
    }

    struct Context64: 64 "struct ucontext" in Header("asm/signal.h asm/sigcontext.h asm/ucontext.h") {
        flags: u64 = "uc_flags",
        link: u64 = "uc_link",
        stack: Stack64 = "uc_stack",
        registers: Registers64 = "uc_mcontext",
        mask: u64 = "uc_sigmask",
    }

    struct Registers32: 32 "struct sigcontext_32" in Header("asm/sigcontext.h") {
        gs: u32 = "gs __gsh",
        fs: u32 = "fs __fsh",
        es: u32 = "es __esh",
        ds: u32 = "ds __dsh",
        edi: u32 = "di",
        esi: u32 = "si",
        ebp: u32 = "bp",
        esp: u32 = "sp",
        ebx: u32 = "bx",
        edx: u32 = "dx",
        ecx: u32 = "cx",
        eax: u32 = "ax",
        trap: u32 = "trapno",
        error: u32 = "err",
        eip: u32 = "ip",
        cs: u32 = "cs __csh",
        eflags: u32 = "flags",
        esp_at_signal: u32 = "sp_at_signal",
        ss: u32 = "ss __ssh",
        state: u32 = "fpstate",
        old_mask: u32 = "oldmask",
        address: u32 = "cr2",
    }

    /// Before the state as the processor writes it, a 32-bit program finds the oldest unit's in its first
    /// form.
    struct OldState32: 32 "struct _fpstate_32" in Header("asm/sigcontext.h") {
        control: u32 = "cw",
        status: u32 = "sw",
        tags: u32 = "tag",
        last: [u32; 4] = "ipoff cssel dataoff datasel",
        registers: [[u8; 10]; 8] = "_st",
        status_again: u16 = "status",
        magic: u16 = "magic",
        state: [u8; 512] = "_fxsr_env..",
    }

    /// The frame of a handler that asked for all that is told of a signal, down to where the state lies.
    struct Frame32: 64 "struct rt_sigframe_ia32" in Source("arch/x86/include/asm/sigframe.h") {
        return_to: u32 = "pretcode",
        signal: i32 = "sig",
        info_at: u32 = "pinfo",
        context_at: u32 = "puc",
        info: SignalInfo32 = "info",
        context: Context32 = "uc",
        return_code: [u8; 8] = "retcode",
    }

    struct Context32: 64 "struct ucontext_ia32" in Source("arch/x86/include/asm/ia32.h") {
        flags: u32 = "uc_flags",
        link: u32 = "uc_link",
        stack: Stack32 = "uc_stack",
        registers: Registers32 = "uc_mcontext",
        mask: [u32; 2] = "uc_sigmask",
    }

    /// The frame of a handler that did not.
    struct OldFrame32: 64 "struct sigframe_ia32" in Source("arch/x86/include/asm/sigframe.h") {
        return_to: u32 = "pretcode",
        signal: i32 = "sig",
        registers: Registers32 = "sc",
        unused_state: [u8; 624] = "fpstate_unused",
        upper_mask: u32 = "extramask",
        return_code: [u8; 8] = "retcode",
        gap: u32 = "",
    }

    /// How a timer or a queue tells of itself.
    struct Notice64: 64 "struct sigevent" in Header("asm/siginfo.h") {
        value: u64 = "sigev_value",
        signal: i32 = "sigev_signo",
        how: i32 = "sigev_notify",
        thread: i32 = "_sigev_un._tid",
        unused: [u32; 11] = "",
    }

    struct Notice32: 32 "struct sigevent" in Header("asm/siginfo.h") {
        value: u32 = "sigev_value",
        signal: i32 = "sigev_signo",
        how: i32 = "sigev_notify",
        thread: i32 = "_sigev_un._tid",
        unused: [u32; 12] = "",
    }
}
