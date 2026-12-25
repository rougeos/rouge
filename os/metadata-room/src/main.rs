//! rouge-metadata-room: gives the metadata of the partition its room (spec 26
//! section 10, "The metadata's room"; README.md). One command, run at each
//! start and by the installer:
//!
//!     rouge-metadata-room <mount point>
//!
//! It reads how much metadata the partition holds, makes what is missing,
//! says one line and ends. `room` is what it decides, `btrfs` how it is done.

mod btrfs;
mod room;

use std::path::Path;
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let [at] = args.as_slice() else {
        eprintln!("usage: rouge-metadata-room <mount point>");
        return ExitCode::from(2);
    };
    match btrfs::Partition::open(Path::new(at)).and_then(|mut p| room::make(&mut p)) {
        Ok(outcome) => {
            println!("{outcome}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("metadata room: {e}");
            ExitCode::FAILURE
        }
    }
}
