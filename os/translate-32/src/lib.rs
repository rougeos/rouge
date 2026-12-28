//! Runs a 32-bit x86 Linux program inside a 64-bit process (README.md).
//!
//! The processor runs the program's own instructions. Only what it asks of the kernel is caught, put
//! into the 64-bit form and asked again from here. Nothing in this program is a wall: it has the rights
//! of the program it runs, and what that program may do is decided by its sandbox.
#![cfg_attr(not(test), no_std)]
#![deny(unsafe_code)]
#![cfg(target_arch = "x86_64")]

#[allow(unsafe_code)]
pub mod border;

pub mod address_space;
pub mod elf;
pub mod errno;
pub mod journal;
pub mod layouts;
pub mod numbers;
pub mod process;
pub mod program;
pub mod requests;
pub mod segments;
pub mod signals;
pub mod vdso;
