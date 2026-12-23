//! `kit-system` for the checks only, never shipped: the same program with what tells the app behind a
//! player replaced, since a check can neither put a process in a control group of its choosing nor
//! install a unit. `KIT_FAKE_UNITS` is the folder in place of the image's units; the control groups
//! are fake-artwork's.
use std::process::ExitCode;

fn main() -> ExitCode {
    let units = std::env::var_os("KIT_FAKE_UNITS").expect("KIT_FAKE_UNITS").into();
    kit_system::run(kit_system::Outside { group_of: kit_system_fake_artwork::group_of, units })
}
