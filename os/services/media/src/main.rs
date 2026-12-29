//! Started by rouge-media@.service for one connection, which is its standard
//! input. The order: check the caller, load the libraries (the loader did),
//! open the files of the caller's share, close itself (src/shut.rs), and only
//! then read the caller's bytes.
#![deny(unsafe_code)]

use std::os::fd::AsFd;
use std::os::unix::net::UnixStream;

use rouge_media::{shut, Shares};
use rouge_peer::{log, Kind, Sandbox};

fn main() -> std::process::ExitCode {
    let Ok(socket) = std::io::stdin().as_fd().try_clone_to_owned() else {
        log!("no connection on standard input");
        return std::process::ExitCode::FAILURE;
    };
    let socket = UnixStream::from(socket);
    // Who calls: the app's name, for the journal and for its share of the
    // streams. Nothing is given by it (D183).
    let caller = match rouge_peer::caller(socket.as_fd()) {
        Ok(c) => c,
        Err(refused) => {
            log!("{refused}");
            return std::process::ExitCode::FAILURE;
        }
    };
    let Kind::User { sandbox } = caller.kind() else {
        log!("caller refused: not a person's program ({})", caller.class());
        return std::process::ExitCode::FAILURE;
    };
    // An app's id has no slash and no '@'; all that runs outside a sandbox
    // shares one set of places.
    let app = match sandbox {
        Sandbox::Flatpak { app_id } => app_id,
        Sandbox::None => "@host",
    };
    let Some(runtime) = std::env::var_os("XDG_RUNTIME_DIR") else {
        log!("no XDG_RUNTIME_DIR");
        return std::process::ExitCode::FAILURE;
    };
    let shares = match Shares::open(&std::path::Path::new(&runtime).join("rouge-media-shares"), app) {
        Ok(shares) => shares,
        Err(e) => {
            log!("the share of {app} cannot be counted: {e}");
            return std::process::ExitCode::FAILURE;
        }
    };
    shut::forget_environment();
    if let Err(e) = shut::shut_in(&shares.places()) {
        log!("cannot close myself: {e}");
        return std::process::ExitCode::FAILURE;
    }
    rouge_media::serve(socket, app, Some(shares));
    std::process::ExitCode::SUCCESS
}
