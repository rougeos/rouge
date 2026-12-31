//! `kit-artwork`: one picture for one request, then it ends (lib.rs). Started by the socket of the
//! account's service manager, one instance a request, the connection as its standard input.
use std::path::Path;
use std::process::ExitCode;

use kit_artwork::web;

fn main() -> ExitCode {
    // Started again by itself, as the web client, with one connection and nothing else.
    if std::env::args_os().nth(1).is_some_and(|first| first == web::client::ARGUMENT) {
        return web::client::run(web::client::Settings::shipped());
    }
    kit_artwork::run(kit_artwork::Outside {
        decoder: Path::new("/usr/libexec/rouge/picture-helper").into(),
        group_of: kit_artwork::process::group_of,
        web: web::shipped(),
    })
}
