//! `kit-system` for the checks only, never shipped: the same program with what tells the app behind a
//! player replaced, since a check can neither put a process in a control group of its choosing nor
//! install a unit, nor write as root. `KIT_FAKE_UNITS` is the folder in place of the image's units,
//! `KIT_FAKE_SPACE` and `KIT_FAKE_NOTICES` those in place of the account service's; `KIT_FAKE_DECODER`
//! is a program in place of the base's picture helper; the control groups are fake-artwork's.
use std::process::ExitCode;

fn main() -> ExitCode {
    let units = std::env::var_os("KIT_FAKE_UNITS").expect("KIT_FAKE_UNITS").into();
    // The storage report's folder and the user a file in it must be of. With neither said, a folder
    // that is not there, and the service's user.
    let space = std::env::var_os("KIT_FAKE_SPACE").map_or_else(|| "/nonexistent".into(), Into::into);
    let space_owner = std::env::var("KIT_FAKE_SPACE_OWNER").map_or(0, |uid| uid.parse().expect("KIT_FAKE_SPACE_OWNER"));
    let computer = std::env::var_os("KIT_FAKE_COMPUTER").map_or_else(|| "/nonexistent".into(), Into::into);
    let computer_owner = std::env::var("KIT_FAKE_COMPUTER_OWNER").map_or(0, |uid| uid.parse().expect("KIT_FAKE_COMPUTER_OWNER"));
    let notices = std::env::var_os("KIT_FAKE_NOTICES").map_or_else(|| "/nonexistent".into(), Into::into);
    let decoder = std::env::var_os("KIT_FAKE_DECODER").map_or_else(|| "/nonexistent".into(), Into::into);
    kit_system::run(kit_system::Outside { group_of: kit_system_fake_artwork::group_of, units, space, space_owner, computer, computer_owner, notices, decoder })
}
