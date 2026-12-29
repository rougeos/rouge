//! The only folder with unsafe code (tests/unsafe_only_here.rs): the crossings between 32-bit and 64-bit
//! code, the program's memory, the kernel's requests, and what the processor is told.
pub mod crossing;
pub mod guest;
pub mod kernel;
pub mod lock;
pub mod plain;
pub mod processor;
pub mod scratch;
pub mod signal_entry;
pub mod start;
pub mod thread;
