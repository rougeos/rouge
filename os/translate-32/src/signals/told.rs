//! What is told of a signal, in both forms.
use super::{BUS, CHLD, FPE, ILL, POLL, SEGV, SYS, TRAP};
use crate::layouts::signals::{SignalInfo32, SignalInfo64};

// --- What is told of a signal ---------------------------------------------------------------------------------

/// Which fields follow the first three, as the kernel decides it.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Kind {
    /// Who sent it, and with a value.
    Queued,
    Timer,
    Child,
    /// An address.
    Fault,
    /// A file.
    File,
    /// A request that a filter refused.
    Request,
}

pub(super) fn kind(signal: i32, code: i32) -> Kind {
    const TIMER: i32 = -2;
    const FILE: i32 = -5;
    const FROM_THE_KERNEL: i32 = 0x80;
    match (code, signal) {
        (TIMER, _) => Kind::Timer,
        (FILE, _) => Kind::File,
        (1..FROM_THE_KERNEL, CHLD) => Kind::Child,
        (1..FROM_THE_KERNEL, ILL | FPE | SEGV | BUS | TRAP) => Kind::Fault,
        (1..FROM_THE_KERNEL, SYS) => Kind::Request,
        (1..FROM_THE_KERNEL, POLL) => Kind::File,
        // A file's six reasons, told by a signal that the program chose for them (F_SETSIG).
        (1..=6, _) => Kind::File,
        _ => Kind::Queued,
    }
}

/// In both forms the fields are words here; the 64-bit form has eight bytes for each address and each
/// long number, on a multiple of eight.
pub fn info_for_program(info: &SignalInfo64) -> SignalInfo32 {
    let from = &info.rest;
    let mut rest = [0u32; 29];
    let words: &[u32] = match kind(info.signal, info.code) {
        // Sender, account, value; or timer, missed, value.
        Kind::Queued | Kind::Timer => &[from[0], from[1], from[2]],
        // Child, account, result, and the two times it used.
        Kind::Child => &[from[0], from[1], from[2], from[4], from[6]],
        // Address, how much of it, and the lock on that memory.
        Kind::Fault => &[from[0], from[2], from[4]],
        Kind::File => &[from[0], from[2]],
        Kind::Request => &[from[0], from[2], from[3]],
    };
    rest[..words.len()].copy_from_slice(words);
    SignalInfo32 { signal: info.signal, error: info.error, code: info.code, rest }
}

/// For a signal that the program sends with a value.
pub fn info_from_program(info: &SignalInfo32) -> SignalInfo64 {
    let mut rest = [0u32; 28];
    rest[..3].copy_from_slice(&info.rest[..3]);
    SignalInfo64 { signal: info.signal, error: info.error, code: info.code, gap: 0, rest }
}
