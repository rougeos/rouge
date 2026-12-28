//! rouge-accounts: the account service and its command-line client, in one
//! binary.
//!
//!   rouge-accounts serve            the service (rouge-accounts.service)
//!   rouge-accounts <command> ...    the client; see `rouge-accounts help`
//!
//! Built by default as our own account service (spec 26, decision D134):
//! LUKS2 through libcryptsetup, the record in the machine area, users made
//! known through systemd's user database interface. With the cargo feature
//! `homed` it is instead the earlier front end over systemd-homed (spec 23,
//! decision D114), kept buildable until the new service is accepted.

#[cfg(not(feature = "homed"))]
mod answer;
#[cfg(not(feature = "homed"))]
mod ask;
#[cfg(not(feature = "homed"))]
mod check;
mod client;
mod mounts;
mod procs;
// Its steps are taken in the shared files too; the limits are the new service's.
#[cfg_attr(feature = "homed", allow(dead_code))]
mod slow;
mod util;

#[cfg(feature = "homed")]
mod dbus;
#[cfg(feature = "homed")]
mod homed;
#[cfg(feature = "homed")]
mod server;

#[cfg(not(feature = "homed"))]
mod dm;
#[cfg(not(feature = "homed"))]
mod first;
#[cfg(not(feature = "homed"))]
mod folder;
#[cfg(not(feature = "homed"))]
mod form;
#[cfg(not(feature = "homed"))]
mod greet;
#[cfg(not(feature = "homed"))]
mod keyboard;
#[cfg(not(feature = "homed"))]
mod room;
#[cfg(not(feature = "homed"))]
mod luks;
#[cfg(not(feature = "homed"))]
mod memory_guard;
#[cfg(not(feature = "homed"))]
mod own;
#[cfg(not(feature = "homed"))]
mod people;
#[cfg(not(feature = "homed"))]
mod record;
#[cfg(not(feature = "homed"))]
mod resizer;
#[cfg(not(feature = "homed"))]
mod session;
#[cfg(not(feature = "homed"))]
mod signin;
#[cfg(not(feature = "homed"))]
mod space;
#[cfg(not(feature = "homed"))]
mod steps;
#[cfg(not(feature = "homed"))]
mod store;
#[cfg(not(feature = "homed"))]
mod subid;
#[cfg(not(feature = "homed"))]
mod sys;
#[cfg(not(feature = "homed"))]
mod terminal;
#[cfg(not(feature = "homed"))]
mod tries;
#[cfg(not(feature = "homed"))]
mod turns;
#[cfg(not(feature = "homed"))]
mod userdb;
#[cfg(not(feature = "homed"))]
mod volume;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    // The service's own: one resize of one folder (resizer.rs).
    #[cfg(not(feature = "homed"))]
    if args.first().map(String::as_str) == Some("resize") {
        std::process::exit(resizer::main(args.get(1).map(String::as_str)));
    }
    if args.first().map(String::as_str) == Some("serve") {
        #[cfg(feature = "homed")]
        server::run();
        #[cfg(not(feature = "homed"))]
        own::run();
        return;
    }
    std::process::exit(client::run(&args));
}
