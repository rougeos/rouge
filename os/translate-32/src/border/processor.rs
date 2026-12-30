//! What the processor itself is told: the two segments' bases, and the state of its units for sums.
use core::arch::asm;
use core::arch::x86_64::{__cpuid_count, _fxrstor64, _xgetbv};
use core::sync::atomic::{AtomicU32, Ordering};

use super::thread::{Thread, NO_VECTORS};

/// The kernel's segments for 32-bit code and for data, whole and flat.
pub const CODE_SEGMENT: u16 = 0x23;
pub const DATA_SEGMENT: u16 = 0x2b;

/// A segment register loaded with a number gets that segment's base, so another base is written after it.
/// The number must be one that can be loaded (`is_loadable`).
pub fn set_gs(number: u16, base: Option<u32>) {
    // SAFETY: neither we nor the kernel use %gs in 64-bit code of a program.
    unsafe { asm!("mov {0:e}, %gs", in(reg) number as u32, options(att_syntax, nostack)) };
    if let Some(base) = base {
        // SAFETY: as above.
        unsafe { asm!("wrgsbase {}", in(reg) base as u64, options(att_syntax, nostack)) };
    }
}

pub fn set_fs(number: u16, base: Option<u32>) {
    // SAFETY: this program has no data of its own behind %fs.
    unsafe { asm!("mov {0:e}, %fs", in(reg) number as u32, options(att_syntax, nostack)) };
    if let Some(base) = base {
        // SAFETY: as above.
        unsafe { asm!("wrfsbase {}", in(reg) base as u64, options(att_syntax, nostack)) };
    }
}

/// Whether a data register takes this number: none, or a segment that is there, of data or of code that
/// may be read. The program may have segments of its own (`modify_ldt`).
pub fn is_loadable(number: u16) -> bool {
    if number <= 3 {
        return true;
    }
    let (rights, is_known): (u32, u8);
    // SAFETY: only looks the number up.
    unsafe {
        asm!("lar {number:e}, {rights:e}", "setz {known}", number = in(reg) number as u32,
            rights = inout(reg) 0u32 => rights, known = out(reg_byte) is_known,
            options(att_syntax, nostack, nomem))
    };
    const THERE: u32 = 1 << 15;
    const OF_A_PROGRAM: u32 = 1 << 12;
    const CODE: u32 = 1 << 11;
    const READABLE_CODE: u32 = 1 << 9;
    is_known != 0
        && rights & (THERE | OF_A_PROGRAM) == THERE | OF_A_PROGRAM
        && (rights & CODE == 0 || rights & READABLE_CODE != 0)
}

/// The number in the register, without its base.
pub fn gs() -> u32 {
    let number;
    // SAFETY: reads a register.
    unsafe { asm!("mov %gs, {:e}", out(reg) number, options(att_syntax, nostack, nomem)) };
    number
}

pub fn fs() -> u32 {
    let number;
    // SAFETY: reads a register.
    unsafe { asm!("mov %fs, {:e}", out(reg) number, options(att_syntax, nostack, nomem)) };
    number
}

pub fn gs_base() -> u64 {
    let base;
    // SAFETY: reads a register.
    unsafe { asm!("rdgsbase {}", out(reg) base, options(att_syntax, nostack, nomem)) };
    base
}

pub fn fs_base() -> u64 {
    let base;
    // SAFETY: reads a register.
    unsafe { asm!("rdfsbase {}", out(reg) base, options(att_syntax, nostack, nomem)) };
    base
}

/// A 32-bit program starts with these; the kernel starts a 64-bit one without.
pub fn set_data_segments() {
    // SAFETY: 64-bit code does not use them.
    unsafe {
        asm!("mov {0:e}, %ds", "mov {0:e}, %es", in(reg) DATA_SEGMENT as u32, options(att_syntax, nostack))
    };
}

// --- The units for sums ------------------------------------------------------------------------------

/// The parts that a 32-bit program's handler is given and may change: x87, SSE, AVX, and AVX-512's three.
const PARTS: u32 = 0b1110_0111;
/// Marks a state that goes on after its first 512 bytes, at its place in them and at the end.
pub const LONG_STATE: u32 = 0x4650_5853;
pub const LONG_STATE_END: u32 = 0x4650_5845;
const FIRST_PART: usize = 512;
const HEADER: usize = 64;
/// The control word of the unit for vectors as a program starts with it.
const VECTOR_CONTROL: u32 = 0x1f80;
const SUMS_CONTROL: u16 = 0x37f;
/// Bits that the processor does not have would be refused.
const VECTOR_CONTROL_BITS: u32 = 0xffff;

/// Room for all of `PARTS`.
const STATE_ROOM: usize = 2816;

/// The state as the processor writes it, and as the kernel and the program read it.
#[repr(C, align(64))]
pub struct StateBuffer {
    bytes: [u8; STATE_ROOM],
}

impl StateBuffer {
    pub const fn new() -> StateBuffer {
        StateBuffer { bytes: [0; STATE_ROOM] }
    }
}

impl Default for StateBuffer {
    fn default() -> Self {
        StateBuffer::new()
    }
}

static OUR_PARTS: AtomicU32 = AtomicU32::new(0);
static OUR_SIZE: AtomicU32 = AtomicU32::new(0);
/// Every part that the kernel has switched on, and how long the state with all of them is: its own
/// frames are so.
static ALL_PARTS: AtomicU32 = AtomicU32::new(0);
static ALL_SIZE: AtomicU32 = AtomicU32::new(0);
/// Where each part ends.
static PART_ENDS: [AtomicU32; 8] = [const { AtomicU32::new(0) }; 8];

/// Finds out what this processor has, and how long its state is. Once, at the start.
pub fn learn() {
    const HAS_LONG_STATE: u32 = 1 << 27;
    let info = __cpuid_count(1, 0);
    if info.ecx & HAS_LONG_STATE == 0 {
        OUR_SIZE.store(FIRST_PART as u32, Ordering::Relaxed);
        return;
    }
    // SAFETY: the processor has the instruction, as it just said.
    let all = unsafe { read_switched_on() } as u32;
    ALL_PARTS.store(all, Ordering::Relaxed);
    ALL_SIZE.store(__cpuid_count(0xd, 0).ebx, Ordering::Relaxed);
    let switched_on = all & PARTS;
    let (mut parts, mut size) = (0b11, FIRST_PART + HEADER);
    for part in 2..8 {
        if switched_on & 1 << part != 0 {
            let place = __cpuid_count(0xd, part);
            let end = (place.eax + place.ebx) as usize;
            if end <= STATE_ROOM {
                parts |= 1 << part;
                PART_ENDS[part as usize].store(end as u32, Ordering::Relaxed);
                size = size.max(end);
            }
        }
    }
    OUR_PARTS.store(parts & switched_on, Ordering::Relaxed);
    OUR_SIZE.store(size as u32, Ordering::Relaxed);
}

#[target_feature(enable = "xsave")]
unsafe fn read_switched_on() -> u64 {
    unsafe { _xgetbv(0) }
}

fn put(bytes: &mut [u8], at: usize, value: &[u8]) {
    bytes[at..at + value.len()].copy_from_slice(value);
}

fn number(bytes: &[u8], at: usize) -> u32 {
    let mut value = [0; 4];
    value.copy_from_slice(&bytes[at..at + 4]);
    u32::from_le_bytes(value)
}

const VECTOR_CONTROL_AT: usize = 24;
const VECTORS_AT: usize = 160;
/// The kernel's words on a state that goes on: the mark, the whole length with the end mark, the parts,
/// the length without.
const WORDS_AT: usize = 464;

/// One instruction, with the program's vector registers back in their places: they lie in the thread while
/// code of ours runs, which uses them.
macro_rules! with_vectors {
    ($thread:expr, $instruction:literal, $($operand:tt)*) => {
        asm!(
            "movaps ({vectors}), %xmm0",
            "movaps 0x10({vectors}), %xmm1",
            "movaps 0x20({vectors}), %xmm2",
            "movaps 0x30({vectors}), %xmm3",
            "movaps 0x40({vectors}), %xmm4",
            "movaps 0x50({vectors}), %xmm5",
            "movaps 0x60({vectors}), %xmm6",
            "movaps 0x70({vectors}), %xmm7",
            $instruction,
            vectors = in(reg) $thread.vectors.as_ptr(),
            $($operand)*,
            out("xmm0") _, out("xmm1") _, out("xmm2") _, out("xmm3") _,
            out("xmm4") _, out("xmm5") _, out("xmm6") _, out("xmm7") _,
            options(att_syntax, nostack)
        )
    };
}

/// The program's state as it is now, put into the thread's buffer: the vector registers from where the
/// crossing left them, all else from the processor. Answers it with the kernel's words filled in.
pub fn save_state(thread: &Thread) -> &[u8] {
    let (parts, size) = (OUR_PARTS.load(Ordering::Relaxed), OUR_SIZE.load(Ordering::Relaxed) as usize);
    // SAFETY: the buffer is the thread's own, and only one signal's delivery uses it at a time.
    let buffer = unsafe { &mut *thread.state_buffer.get() };
    buffer.bytes[..FIRST_PART + HEADER].fill(0);
    if parts == 0 {
        // SAFETY: 512 bytes, aligned.
        unsafe { with_vectors!(thread, "fxsave64 ({state})", state = in(reg) buffer.bytes.as_mut_ptr()) };
        return &buffer.bytes[..FIRST_PART];
    }
    // SAFETY: `learn` measured that these parts fit.
    unsafe {
        with_vectors!(thread, "xsave64 ({state})", state = in(reg) buffer.bytes.as_mut_ptr(),
            in("eax") parts, in("edx") 0)
    };
    // The two oldest units are always said to be there: a handler that knows nothing of the header may
    // change them.
    buffer.bytes[FIRST_PART] |= 0b11;
    let words = [LONG_STATE, size as u32 + 4, parts, 0, size as u32];
    for (i, word) in words.iter().enumerate() {
        put(&mut buffer.bytes, WORDS_AT + 4 * i, &word.to_le_bytes());
    }
    &buffer.bytes[..size]
}

/// How long the state is that a signal's frame of the kernel holds, without the end mark.
pub fn length_of(first: &[u8; FIRST_PART]) -> usize {
    match number(first, WORDS_AT) {
        LONG_STATE => number(first, WORDS_AT + 16) as usize,
        _ => FIRST_PART,
    }
}

/// Before the state in a 32-bit program's frame stands the oldest unit's in its first form.
pub const OLD_PART: usize = 112;
const OLD_USED: usize = 108;

/// How long a state with these parts is at least.
fn length_with(parts: u32) -> usize {
    let ends = (2..8).filter(|part| parts & 1 << part != 0);
    ends.map(|part| PART_ENDS[part].load(Ordering::Relaxed) as usize).fold(FIRST_PART + HEADER, usize::max)
}

/// The state that a program's handler gives back, taken as the kernel takes it from a 32-bit program:
/// `read` copies from the program's memory, at an offset from where the frame says it lies. `false` when
/// it is not a state, and nothing is loaded.
pub fn load_state(thread: &Thread, read: impl Fn(usize, &mut [u8]) -> bool) -> bool {
    let (ours, room) = (OUR_PARTS.load(Ordering::Relaxed), OUR_SIZE.load(Ordering::Relaxed) as usize);
    // SAFETY: as in `save_state`.
    let buffer = unsafe { &mut *thread.state_buffer.get() };
    let mut old = [0u8; OLD_USED];
    if !read(0, &mut old) || !read(OLD_PART, &mut buffer.bytes[..FIRST_PART]) {
        return false;
    }
    // The whole state only when the kernel's words and both marks agree; else the first 512 bytes count,
    // and every later part starts afresh.
    let length = number(&buffer.bytes, WORDS_AT + 16) as usize;
    let mut is_long = ours != 0
        && number(&buffer.bytes, WORDS_AT) == LONG_STATE
        && (FIRST_PART + HEADER..=ALL_SIZE.load(Ordering::Relaxed) as usize).contains(&length)
        && number(&buffer.bytes, WORDS_AT + 4) as usize >= length + 4;
    if is_long {
        let mut end = [0; 4];
        if !read(OLD_PART + length, &mut end) {
            return false;
        }
        is_long = u32::from_le_bytes(end) == LONG_STATE_END;
    }
    let present = if is_long {
        let parts = number(&buffer.bytes, WORDS_AT + 8) & ours;
        // What lies past our room are parts that we do not give back.
        let used = length.min(room);
        if length < length_with(parts) || !read(OLD_PART + FIRST_PART, &mut buffer.bytes[FIRST_PART..used]) {
            return false;
        }
        buffer.bytes[used..].fill(0);
        // A header that the processor would refuse.
        let header = &buffer.bytes[FIRST_PART..FIRST_PART + HEADER];
        if number(header, 0) & !ALL_PARTS.load(Ordering::Relaxed) != 0
            || header[4..].iter().any(|&byte| byte != 0)
        {
            return false;
        }
        number(header, 0) & parts
    } else {
        buffer.bytes[FIRST_PART..].fill(0);
        ours & 0b11
    };
    if number(&buffer.bytes, VECTOR_CONTROL_AT) & !VECTOR_CONTROL_BITS != 0 {
        return false;
    }
    if ours != 0 {
        put(&mut buffer.bytes, FIRST_PART, &present.to_le_bytes());
    }
    take_old(&mut buffer.bytes, &old);
    restore(thread, buffer);
    true
}

/// Puts what the oldest form says over the later one: in a 32-bit program's frame it is what counts.
fn take_old(state: &mut [u8], old: &[u8; OLD_USED]) {
    // Control and status.
    put(state, 0, &old[0..2]);
    put(state, 2, &old[4..6]);
    // One bit for each register that holds something, in place of two.
    let tags = u16::from_le_bytes([old[8], old[9]]);
    let used = (0..8).filter(|i| tags >> (2 * i) & 3 != 3).fold(0u16, |used, i| used | 1 << i);
    put(state, 4, &used.to_le_bytes());
    // The last instruction and what it touched.
    put(state, 6, &old[18..20]);
    put(state, 8, &(number(old, 12) as u64).to_le_bytes());
    put(state, 16, &(number(old, 20) as u64).to_le_bytes());
    for i in 0..8 {
        put(state, 32 + 16 * i, &old[28 + 10 * i..][..10]);
    }
}

/// As a program starts with it; a handler starts so too.
pub fn fresh_state(thread: &Thread) {
    // SAFETY: as in `save_state`.
    let buffer = unsafe { &mut *thread.state_buffer.get() };
    clean(&mut buffer.bytes[..FIRST_PART + HEADER]);
    restore(thread, buffer);
}

/// Makes a state one that a program starts with.
fn clean(state: &mut [u8]) {
    let long = number(state, WORDS_AT) == LONG_STATE || state.len() > FIRST_PART;
    state[..FIRST_PART - 48].fill(0);
    put(state, 0, &SUMS_CONTROL.to_le_bytes());
    put(state, VECTOR_CONTROL_AT, &VECTOR_CONTROL.to_le_bytes());
    if long && state.len() >= FIRST_PART + HEADER {
        state[FIRST_PART..FIRST_PART + HEADER].fill(0);
    }
}

/// The same for the state in a signal's frame of the kernel, which it loads when the entry returns.
///
/// # Safety
/// `state` must be 0 or point to such a state.
pub unsafe fn clean_in_frame(state: u64) {
    if state == 0 {
        return;
    }
    // SAFETY: the kernel wrote at least the first part, and the header too when its words say so.
    unsafe {
        let first = &*(state as *const [u8; FIRST_PART]);
        let length = if number(first, WORDS_AT) == LONG_STATE { FIRST_PART + HEADER } else { FIRST_PART };
        clean(core::slice::from_raw_parts_mut(state as *mut u8, length));
    }
}

fn restore(thread: &Thread, buffer: &mut StateBuffer) {
    let parts = OUR_PARTS.load(Ordering::Relaxed);
    let control = number(&buffer.bytes, VECTOR_CONTROL_AT) & VECTOR_CONTROL_BITS;
    put(&mut buffer.bytes, VECTOR_CONTROL_AT, &control.to_le_bytes());
    let state = buffer.bytes.as_ptr();
    // SAFETY: the buffer is aligned, and its header holds only parts that this processor has.
    unsafe {
        if parts == 0 {
            _fxrstor64(state);
        } else {
            // It writes the vector registers, which the compiler has to know.
            asm!("xrstor64 ({})", in(reg) state, in("eax") parts, in("edx") 0, clobber_abi("sysv64"),
                options(att_syntax, nostack));
        }
    }
    let mut vectors = NO_VECTORS;
    let present = parts == 0 || number(&buffer.bytes, FIRST_PART) & 0b10 != 0;
    if present {
        for (i, register) in vectors.0.iter_mut().enumerate() {
            for (j, half) in register.iter_mut().enumerate() {
                let at = VECTORS_AT + 16 * i + 8 * j;
                *half = number(&buffer.bytes, at) as u64 | (number(&buffer.bytes, at + 4) as u64) << 32;
            }
        }
    }
    thread.vectors.set(vectors);
}
