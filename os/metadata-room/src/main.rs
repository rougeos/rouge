//! rouge-metadata-room: gives the metadata of the partition its room (spec 26
//! section 10, "The metadata's room"; README.md). One command, run at each
//! start and by the installer:
//!
//!     rouge-metadata-room <mount point> [<seconds>]
//!
//! It reads how much metadata the partition holds, makes what is missing,
//! says one line and ends. Given seconds, it stops making when they are over,
//! and the next run goes on. Given none, it ends with 3 if the room is not all
//! there: the installer and the disk builder must know. `room` is what it
//! decides, `btrfs` how it is done.

mod btrfs;
mod room;

use std::path::Path;
use std::process::ExitCode;
use std::time::Duration;

fn main() -> ExitCode {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let time = args
        .get(1)
        .map(|s| s.to_str().and_then(|s| s.parse().ok()).map(Duration::from_secs));
    let (Some(at), 1..=2, None | Some(Some(_))) = (args.first(), args.len(), time) else {
        eprintln!("usage: rouge-metadata-room <mount point> [<seconds>]");
        return ExitCode::from(2);
    };
    match btrfs::Partition::open(Path::new(at), time.flatten()).and_then(|mut p| room::make(&mut p)) {
        Ok(outcome) => {
            println!("{outcome}");
            if args.len() == 1 && outcome.is_short() {
                ExitCode::from(3)
            } else {
                ExitCode::SUCCESS
            }
        }
        Err(e) => {
            eprintln!("metadata room: {e}");
            ExitCode::FAILURE
        }
    }
}
