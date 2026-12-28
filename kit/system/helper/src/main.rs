//! `kit-system`: the framework's helper for system values (lib.rs).
use std::process::ExitCode;

fn main() -> ExitCode {
    kit_system::run(kit_system::Outside { group_of: kit_artwork::process::group_of, units: "/usr/lib/systemd/user".into(), space: "/run/rouge/space".into(), space_owner: 0, computer: "/run/rouge-computer".into(), computer_owner: 0, notices: "/run/rouge/notices".into(), decoder: "/usr/libexec/rouge/picture-helper".into() })
}
