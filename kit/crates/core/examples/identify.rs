//! Prints the lasting identities of a folder and of entries in it (src/fs/identity.rs), a line each,
//! to compare what a volume answers before and after it is mounted again or the computer restarted:
//!
//!     cargo run -p kit-core --example identify -- FOLDER [NAME ...]
//!
//! It opens the folder only, and changes nothing. The first line is the folder's own, as `.`.

use kit_core::fs::{Identity, IdentityError, identify_entries};
use std::ffi::OsString;
use std::fs::File;
use std::os::fd::AsFd;
use std::process::ExitCode;

fn main() -> ExitCode {
    let mut args = std::env::args_os().skip(1);
    let Some(folder) = args.next() else {
        eprintln!("usage: identify FOLDER [NAME ...]");
        return ExitCode::from(2);
    };
    let names: Vec<OsString> = args.collect();
    let directory = match File::open(&folder) {
        Ok(directory) => directory,
        Err(e) => {
            eprintln!("the folder: {e}");
            return ExitCode::FAILURE;
        }
    };
    let found = identify_entries(directory.as_fd(), &names);
    print(".", &found.directory);
    for (name, answer) in names.iter().zip(&found.entries) {
        print(&name.to_string_lossy(), answer);
    }
    ExitCode::SUCCESS
}

fn print(name: &str, answer: &Result<Identity, IdentityError>) {
    match answer {
        Ok(identity) => println!("{name}: {}", identity.as_bytes().iter().map(|b| format!("{b:02x}")).collect::<String>()),
        Err(e) => println!("{name}: {e}"),
    }
}
