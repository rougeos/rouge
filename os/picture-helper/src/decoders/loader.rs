//! What the picture library starts instead of one of its loaders: it puts the strict filter on,
//! then becomes that loader. The loader is the program that reads the hostile file; with the
//! filter it has threads and the socket it was given, and can start no process.

use std::os::unix::process::CommandExt;
use std::path::Path;
use std::process::Command;

use picture_helper::confine::{filter, Allow};

const LOADERS: &str = "/usr/libexec/glycin-loaders/2+";

fn main() {
    let mut args = std::env::args_os();
    // The library starts it under the loader's own name.
    let program = args.next().unwrap_or_default();
    let name = Path::new(&program).file_name().and_then(|n| n.to_str()).unwrap_or_default();
    if !["glycin-heif", "glycin-image-rs", "glycin-jxl", "glycin-svg"].contains(&name) {
        eprintln!("this program is started by the picture library only");
        std::process::exit(2);
    }
    if let Err(e) = filter(Allow::Threads) {
        eprintln!("the loader's filter: {e}");
        std::process::exit(1);
    }
    eprintln!("{name}: {}", Command::new(format!("{LOADERS}/{name}")).args(args).exec());
    std::process::exit(1);
}
