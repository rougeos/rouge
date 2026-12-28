//! The program's requests. rows.rs has a row for every number the kernel knows from a 32-bit program:
//! the same request in the 64-bit form, one that is put into it by a function here, or none, with why.
#![forbid(unsafe_code)]
pub mod accounts;
pub mod devices;
pub mod events;
pub mod files;
pub mod folders;
pub mod ipc;
pub mod memory;
pub mod pieces;
pub mod processes;
pub mod rows;
pub mod signals;
pub mod sockets;
pub mod time;

use crate::ask;
use crate::border::thread::Thread;
use crate::errno::{Answer, Errno, ASK_AGAIN, ENOSYS};
use crate::journal;

pub type Args = [u32; 6];

#[derive(Clone, Copy)]
pub enum How {
    /// The kernel has the same function under this 64-bit number, and it takes the same values.
    Same(u16),
    By(fn(&'static Thread, Args) -> Answer),
    /// Ends a handler: everything is as its frame says.
    LeavesHandler {
        has_info: bool,
    },
    /// Not translated, and why. The program is told that there is no such request, and the journal gets a
    /// line.
    Refused(&'static str),
    /// Not translated, and no line either: C libraries ask at every start, and go the older way.
    Absent(&'static str),
}

pub struct Row {
    pub number: u16,
    /// The kernel's name for it.
    pub name: &'static str,
    pub how: How,
}

const NUMBERS: usize = 512;

/// The rows by their numbers.
static INDEX: [Option<&Row>; NUMBERS] = {
    let mut index = [None; NUMBERS];
    let mut i = 0;
    while i < rows::ROWS.len() {
        index[rows::ROWS[i].number as usize] = Some(&rows::ROWS[i]);
        i += 1;
    }
    index
};

/// Answers the request that lies in the thread's registers.
pub fn answer(thread: &'static Thread) {
    let r = &thread.registers;
    let number = r.eax.get();
    let args = [r.ebx.get(), r.ecx.get(), r.edx.get(), r.esi.get(), r.edi.get(), r.ebp.get()];
    let row = INDEX.get(number as usize).copied().flatten();
    let answer = match row.map(|row| (row, row.how)) {
        Some((_, How::Same(same))) => {
            let [a, b, c, d, e, f] = args;
            ask!(thread, same, a, b, c, d, e, f)
        }
        Some((_, How::By(function))) => function(thread, args),
        Some((_, How::LeavesHandler { has_info })) => return crate::signals::leave_handler(thread, has_info),
        Some((row, How::Refused(_))) => {
            journal::refused_request(number, row.name);
            Err(ENOSYS)
        }
        Some((_, How::Absent(_))) => Err(ENOSYS),
        None => {
            journal::refused_request(number, "unknown");
            Err(ENOSYS)
        }
    };
    match answer {
        Ok(value) => r.eax.set(value as u32),
        // The number is still in %eax.
        Err(ASK_AGAIN) => r.eip.set(thread.ask_again_at.get()),
        Err(Errno(error)) => r.eax.set(-error as u32),
    }
}

/// A 64-bit number that a 32-bit program passes in two.
pub fn wide(low: u32, high: u32) -> u64 {
    low as u64 | (high as u64) << 32
}

/// The other way round, for a structure.
pub fn halves(number: u64) -> [u32; 2] {
    [number as u32, (number >> 32) as u32]
}
