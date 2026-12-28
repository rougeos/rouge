//! `rouge-menus` for the checks only, never shipped: the same program with the control groups of
//! `KIT_FAKE_GROUPS` (fake-artwork's), since a check cannot put a process in one of its choosing.
use std::process::ExitCode;

fn main() -> ExitCode {
    rouge_menus::run(kit_system_fake_artwork::group_of)
}
