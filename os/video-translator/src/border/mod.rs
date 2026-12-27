//! The only part with unsafe code: libva's calls on one side, the kernel's on the other
//! (tests/unsafe_only_here.rs holds that).
pub mod kernel;
pub mod kernel_abi;
pub mod plain;
mod va;
pub mod va_abi;
