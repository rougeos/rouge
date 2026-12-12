//! rouge-accounts: the account service (spec 04 sections 1.1 and 8.1,
//! decision D114) and its command-line client, in one binary.
//!
//!   rouge-accounts serve            the service (rouge-accounts.service)
//!   rouge-accounts <command> ...    the client; see `rouge-accounts help`
//!
//! Every call to systemd-homed in the image is made by the service. It keeps
//! each signed-in user's folder root read-only with a mount, lifts that mount
//! only around homed's own record writes and at sign-out, and records every
//! moment the root is writable (the "window" of D114) in
//! /run/rouge/accounts/windows.log.

mod client;
mod dbus;
mod homed;
mod mounts;
mod procs;
mod server;
mod util;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().map(String::as_str) == Some("serve") {
        server::run();
        return;
    }
    std::process::exit(client::run(&args));
}
