//! `kit-artwork` for the checks only, never shipped: the same program with two things outside it
//! replaced, since a check can neither install the base's decoding helper nor put a process in a
//! control group of its choosing.
//!
//! `KIT_FAKE_DECODER` is the program run in the helper's place; the control groups are lib.rs's.
use std::process::ExitCode;

fn main() -> ExitCode {
    let decoder = std::env::var_os("KIT_FAKE_DECODER").expect("KIT_FAKE_DECODER").into();
    kit_artwork::run(kit_artwork::Outside { decoder, group_of: kit_system_fake_artwork::group_of })
}
