//! `kit-artwork` for the checks only, never shipped: the same program with two things outside it
//! replaced, since a check can neither install the base's decoding helper nor put a process in a
//! control group of its choosing.
//!
//! `KIT_FAKE_DECODER` is the program run in the helper's place. `KIT_FAKE_GROUPS` is a file with a
//! line a process, its number, a space and its control group; one not there has none.
use std::process::ExitCode;

fn main() -> ExitCode {
    let decoder = std::env::var_os("KIT_FAKE_DECODER").expect("KIT_FAKE_DECODER").into();
    kit_artwork::run(kit_artwork::Outside { decoder, group_of })
}

fn group_of(pid: i32) -> Option<String> {
    let groups = std::fs::read_to_string(std::env::var_os("KIT_FAKE_GROUPS")?).ok()?;
    groups.lines().find_map(|l| l.split_once(' ').filter(|(p, _)| *p == pid.to_string()).map(|(_, group)| group.to_string()))
}
