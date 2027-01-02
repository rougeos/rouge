//! rouge-accounts: the account service and its command-line client, in one
//! binary.
//!
//!   rouge-accounts serve            the service (rouge-accounts.service)
//!   rouge-accounts <command> ...    the client; see `rouge-accounts help`
//!   rouge-accounts reauth-agent UID polkit's agent of one person
//!                                   (rouge-reauth-agent@.service)
//!
//! Our own account service (spec 26, decision D134): LUKS2 through
//! libcryptsetup, the record in the machine area, users made known through
//! systemd's user database interface.

mod answer;
mod area_key;
mod ask;
mod between;
mod changed;
mod check;
mod client;
mod mounts;
mod procs;
mod question;
mod reauth;
mod reauth_agent;
mod slow;
mod util;

mod dm;
mod events;
mod first;
mod folder;
mod form;
mod greet;
mod home;
mod keyboard;
mod room;
mod luks;
mod memory_guard;
mod own;
mod pair;
mod people;
mod record;
mod resizer;
mod seal;
mod session;
mod sleep;
mod signin;
mod space;
mod spare;
mod steps;
mod store;
mod subid;
mod sys;
mod terminal;
mod tries;
mod turns;
mod userdb;

fn main() {
    // Root's, without the service: for the start-up screen and for tests. Its
    // arguments are paths, which need not be text.
    let raw: Vec<std::ffi::OsString> = std::env::args_os().skip(1).collect();
    if raw.first().is_some_and(|a| a == "area-open") {
        std::process::exit(area_key::main(&raw[1..]));
    }
    let args: Vec<String> = std::env::args().skip(1).collect();
    // The service's own: one resize of one folder (resizer.rs).
    if args.first().map(String::as_str) == Some("resize") {
        std::process::exit(resizer::main(args.get(1).map(String::as_str)));
    }
    if args.first().map(String::as_str) == Some("reauth-agent") {
        std::process::exit(reauth_agent::main(args.get(1).map(String::as_str)));
    }
    if args.first().map(String::as_str) == Some("serve") {
        own::run();
        return;
    }
    std::process::exit(client::run(&args));
}
