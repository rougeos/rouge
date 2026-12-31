//! The network of one signed-in person's apps and containers (task T2143,
//! D454 and D455; os/person-net/README.md).
//!
//!     rouge-person-net hold              the person's unit: makes and keeps it
//!     rouge-person-net helper            the system unit: joins it to the computer's
//!     rouge-person-net relay             the system unit that asks the home network
//!     rouge-person-net reached           the person's unit that lets the home network in
//!     rouge-person-net podman CMD...     runs Podman's service inside it
//!     rouge-person-net is-person         exit 0 for an account of a person's
//!     enter BWRAP ARGS...                runs a sandbox inside it (Flatpak)

mod hold;
mod join;
mod kinds;
mod names;
mod reached;
mod relay;
mod sys;

use std::ffi::OsString;
use std::process::ExitCode;

fn main() -> ExitCode {
    let mut args: Vec<OsString> = std::env::args_os().collect();
    let name = args.remove(0);
    let done = if std::path::Path::new(&name).file_name() == Some("enter".as_ref()) {
        join::enter(args)
    } else {
        let command = if args.is_empty() { OsString::new() } else { args.remove(0) };
        match command.to_str() {
            Some("hold") => hold::hold(),
            Some("helper") => join::helper(),
            Some("relay") => relay::relay(),
            Some("reached") => reached::reached(),
            Some("podman") => join::podman(args),
            Some("is-person") => {
                return if sys::is_person(sys::uid()) { ExitCode::SUCCESS } else { ExitCode::from(1) }
            }
            _ => Err("usage: rouge-person-net hold|helper|relay|reached|podman CMD...|is-person".into()),
        }
    };
    match done {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            sys::journal(3, &e);
            ExitCode::FAILURE
        }
    }
}
