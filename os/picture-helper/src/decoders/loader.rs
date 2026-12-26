//! What the picture library starts instead of one of its loaders: it puts the strict filter on,
//! then becomes that loader. The loader is the program that reads the hostile file; with the
//! filter it has threads and the socket it was given, and can start no process.

use std::os::unix::process::CommandExt;
use std::path::Path;
use std::process::Command;

use picture_helper::confine::{filter, Allow, ONE_HEAP};
use picture_helper::processors::ANSWERS;

const LOADERS: &str = "/usr/libexec/glycin-loaders/2+";

fn main() {
    let mut args = std::env::args_os();
    // The library starts it under the loader's own name, in a folder that library.rs has made.
    let program = args.next().unwrap_or_default();
    let program = Path::new(&program);
    let name = program.file_name().and_then(|n| n.to_str()).unwrap_or_default();
    if !["glycin-heif", "glycin-image-rs", "glycin-jxl", "glycin-svg"].contains(&name) {
        eprintln!("this program is started by the picture library only");
        std::process::exit(2);
    }
    if let Err(e) = filter(Allow::Threads) {
        eprintln!("the loader's filter: {e}");
        std::process::exit(1);
    }
    // The library starts it with an empty environment.
    let mut loader = Command::new(format!("{LOADERS}/{name}"));
    loader.args(args).envs([ONE_HEAP]).env("LD_PRELOAD", program.with_file_name(ANSWERS));
    eprintln!("{name}: {}", loader.exec());
    std::process::exit(1);
}
