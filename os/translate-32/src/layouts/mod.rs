//! The kernel's structures, as 32-bit programs lay them out (`…32`) and as the kernel's 64-bit requests
//! do (`…64`). None is trusted: tests/layouts.rs has the C compiler hold each size and each place against
//! the headers of the kernel that the image has.
pub mod devices;
pub mod elf;
pub mod files;
pub mod ipc;
pub mod network;
pub mod processes;
pub mod signals;
pub mod time;

use crate::border::plain::Layout;

pub const ALL: &[&[Layout]] = &[
    devices::LAYOUTS,
    elf::LAYOUTS,
    files::LAYOUTS,
    ipc::LAYOUTS,
    network::LAYOUTS,
    processes::LAYOUTS,
    signals::LAYOUTS,
    time::LAYOUTS,
];
