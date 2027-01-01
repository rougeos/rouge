//! `kit-artwork` for the checks only, never shipped: the same program with what is outside it
//! replaced, since a check can neither install the base's decoding helper, nor put a process in a
//! control group of its choosing, nor serve a picture from a public address.
//!
//! `KIT_FAKE_DECODER` is the program run in the helper's place; the control groups are lib.rs's and
//! the web is web.rs's. Its first argument can make it the web client (with a test's certificates and
//! an older kernel's Landlock) or a probe in the web client's place (probe.rs).
mod probe;
mod web;

use std::process::ExitCode;

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    match arguments.first().map(String::as_str) {
        Some(kit_artwork::web::client::ARGUMENT) => web::client(&arguments[1..]),
        Some("probe") => probe::run(&arguments[1..]),
        _ => {
            let decoder = std::env::var_os("KIT_FAKE_DECODER").expect("KIT_FAKE_DECODER").into();
            kit_artwork::run(kit_artwork::Outside { decoder, group_of: kit_system_fake_artwork::group_of, web: web::stand_in() })
        }
    }
}
