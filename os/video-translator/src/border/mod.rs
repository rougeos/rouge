//! The only part with unsafe code: libva's calls on one side, the kernel's on the other
//! (tests/unsafe_only_here.rs holds that).
pub mod kernel;
pub mod kernel_abi;
pub mod plain;
#[cfg(test)]
pub mod pretend;
mod va;
pub mod va_abi;

/// What the queue, the decoder and the driver call: the kernel, and in their own tests a decoder that
/// does as the test says.
#[cfg(not(test))]
pub use kernel as calls;
#[cfg(test)]
pub use pretend as calls;
