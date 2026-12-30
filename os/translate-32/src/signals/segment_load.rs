//! The loads of %gs and %fs that the processor refuses, and what the two registers hold.
use crate::border::guest;
use crate::border::processor;
use crate::border::thread::Thread;
use crate::layouts::signals::Context64;
use crate::segments::{Register, Segments};

// --- The program's segments --------------------------------------------------------------------------------

/// Puts into the two registers what the thread has for them. One that already holds its number, and is
/// none of the three, is left as it is: the program's own table may have changed since it was loaded.
pub fn load_registers(thread: &Thread) {
    let mut segments = thread.segments.get();
    for register in [Register::Gs, Register::Fs] {
        if segments.is_gone(register) {
            segments.set(register, 0);
        }
        let (number, base) = (segments.number(register), segments.base(register));
        let now = match register {
            Register::Gs => processor::gs(),
            Register::Fs => processor::fs(),
        };
        if base.is_none() && now == number as u32 {
            continue;
        }
        let number = if processor::is_loadable(number) { number } else { 0 };
        match register {
            Register::Gs => processor::set_gs(number, base),
            Register::Fs => processor::set_fs(number, base),
        }
    }
    thread.segments.set(segments);
}

/// The segments, and what the program has in the two registers: it loads them without telling.
pub fn segments(thread: &Thread) -> Segments {
    let mut segments = thread.segments.get();
    segments.set(Register::Gs, processor::gs() as u16);
    segments.set(Register::Fs, processor::fs() as u16);
    segments
}

/// A register as a handler's frame has it, when the handler returns: what the kernel does with the number.
pub(super) fn restore_register(segments: &mut Segments, register: Register, value: u32) {
    let mut number = value as u16;
    // The handler may have copied what it read in a register itself.
    if segments.is_mark(number) {
        return segments.set(register, number);
    }
    if number > 3 {
        number |= 3;
    }
    if !segments.load(register, number as u32) {
        segments.set(register, if processor::is_loadable(number) { number } else { 0 });
    }
}

/// The program loads %gs or %fs with the number of a segment it was given. No segment stands there, so
/// the processor refuses; the load is done here, with the flat segment and the base beside it.
pub(super) fn load_segment(thread: &Thread, context: &mut Context64) -> bool {
    let mut code = [0u8; 12];
    let at = context.registers.rip as u32;
    // A byte at a time: the instruction may be the last thing that is there.
    let mut there = 0;
    while there < code.len()
        && guest::read_bytes(at.wrapping_add(there as u32), &mut code[there..=there]).is_ok()
    {
        there += 1;
    }
    let r = &context.registers;
    let registers = [r.rax, r.rcx, r.rdx, r.rbx, r.rsp, r.rbp, r.rsi, r.rdi].map(|it| it as u32);
    let Some(load) = decode_segment_load(&code, &registers).filter(|load| load.length <= there) else {
        return false;
    };
    let value = match load.from {
        From::Value(value) => value,
        From::Memory(address) => {
            // Through %fs or %gs, the number lies as far from that register's base.
            let base = load.through.map_or(0, |register| {
                let now = match register {
                    Register::Gs => processor::gs_base(),
                    Register::Fs => processor::fs_base(),
                };
                segments(thread).base(register).unwrap_or(now as u32)
            });
            match guest::read::<u16>(base.wrapping_add(address)) {
                Ok(value) => value as u32,
                Err(_) => return false,
            }
        }
    };
    let mut segments = segments(thread);
    if !segments.load(load.into, value & 0xffff) {
        return false;
    }
    thread.segments.set(segments);
    load_registers(thread);
    context.registers.rip += load.length as u64;
    context.registers.rsp += load.popped as u64;
    true
}

#[derive(Debug, PartialEq, Eq)]
pub(super) enum From {
    Value(u32),
    Memory(u32),
}

#[derive(Debug, PartialEq, Eq)]
pub(super) struct SegmentLoad {
    pub(super) from: From,
    /// The register whose base the address counts from, when the instruction names one.
    pub(super) through: Option<Register>,
    pub(super) into: Register,
    /// How far the stack pointer moves.
    pub(super) popped: u32,
    pub(super) length: usize,
}

/// `mov` or `pop` into %gs or %fs; nothing for any other instruction.
pub(super) fn decode_segment_load(code: &[u8; 12], registers: &[u32; 8]) -> Option<SegmentLoad> {
    const ESP: usize = 4;
    const EBP: usize = 5;
    const FS: u8 = 4;
    const GS: u8 = 5;
    let is_prefix = |it: &&u8| matches!(it, 0x66 | 0x2e | 0x36 | 0x3e | 0x26 | 0x64 | 0x65);
    let prefixes = code.iter().take(4).take_while(is_prefix).count();
    let through = code[..prefixes].iter().rev().find_map(|it| match it {
        0x64 => Some(Register::Fs),
        0x65 => Some(Register::Gs),
        _ => None,
    });
    // With this prefix a `pop` takes two bytes from the stack.
    let popped = if code[..prefixes].contains(&0x66) { 2 } else { 4 };
    let mut at = prefixes;
    let mut byte = || {
        let byte = code.get(at).copied();
        at += 1;
        byte
    };
    match byte()? {
        0x0f => {
            let into = match byte()? {
                0xa1 => Register::Fs,
                0xa9 => Register::Gs,
                _ => return None,
            };
            Some(SegmentLoad { from: From::Memory(registers[ESP]), through: None, into, popped, length: at })
        }
        0x8e => {
            let form = byte()?;
            let (mode, which, register) = (form >> 6, form >> 3 & 7, (form & 7) as usize);
            let into = match which {
                FS => Register::Fs,
                GS => Register::Gs,
                _ => return None,
            };
            let from = if mode == 3 {
                From::Value(registers[register])
            } else {
                let mut number = |size: usize| {
                    let mut bytes = [0u8; 4];
                    for it in &mut bytes[..size] {
                        *it = byte()?;
                    }
                    Some(u32::from_le_bytes(bytes))
                };
                let mut address = 0u32;
                if register == ESP {
                    let scaled = number(1)?;
                    let (index, base) = ((scaled >> 3 & 7) as usize, (scaled & 7) as usize);
                    if index != ESP {
                        address = registers[index] << (scaled >> 6);
                    }
                    let part = if base == EBP && mode == 0 { number(4)? } else { registers[base] };
                    address = address.wrapping_add(part);
                } else if register == EBP && mode == 0 {
                    address = number(4)?;
                } else {
                    address = registers[register];
                }
                address = match mode {
                    1 => address.wrapping_add_signed(number(1)? as u8 as i8 as i32),
                    2 => address.wrapping_add(number(4)?),
                    _ => address,
                };
                From::Memory(address)
            };
            Some(SegmentLoad { from, through, into, popped: 0, length: at })
        }
        _ => None,
    }
}

/// The program read %gs and wrote it back, which takes the base away. The number tells which of the three
/// it was: the base is put back, and the instruction that failed runs again.
pub(super) fn lost_segment(thread: &Thread) -> bool {
    let segments = segments(thread);
    let differs = |register, now: u64| segments.base(register).is_some_and(|base| base as u64 != now);
    let is_lost = differs(Register::Gs, processor::gs_base()) || differs(Register::Fs, processor::fs_base());
    if is_lost {
        // What the registers hold now says which of the three.
        thread.segments.set(segments);
        load_registers(thread);
    }
    is_lost
}
