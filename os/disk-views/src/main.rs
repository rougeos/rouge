// SPDX-License-Identifier: MIT
//! rouge-disk-views: a second person's folder on an external volume that somebody has open
//! (os/disk-views/README.md). As root, one process for each call, from the socket that
//! rouge-disks alone can reach. It is told numbers and finds everything else itself.

mod ask;
mod look;
mod people;
mod sys;
#[cfg(test)]
mod tests;
mod views;

use std::io::{Read, Write};
use std::os::fd::{AsFd, FromRawFd};
use std::os::unix::net::UnixStream;
use std::time::Duration;

use rouge_peer::{Kind, log};

use ask::{Ask, What};
use look::Places;
use people::Real;

/// Who may ask: this unit alone. The socket lets no other user in.
const CALLER: &str = "rouge-disks.service";
const TIME: Duration = Duration::from_secs(5);

fn attend(call: &mut UnixStream) -> Result<(), String> {
    let caller = rouge_peer::caller(call.as_fd()).map_err(|e| e.to_string())?;
    if !matches!(caller.kind(), Kind::System { unit } if unit == CALLER) {
        return Err(format!("a caller that is not {CALLER}: {}", caller.class()));
    }
    call.set_read_timeout(Some(TIME)).and_then(|()| call.set_write_timeout(Some(TIME))).map_err(|e| e.to_string())?;
    let mut line = Vec::new();
    (&*call).take(ask::MOST).read_to_end(&mut line).map_err(|e| format!("nothing was asked: {e}"))?;
    let ask = Ask::read(&line).ok_or("it was asked something else")?;
    let places = Places::real().map_err(|e| format!("where things are: {e}"))?;
    let answer = match ask.what {
        What::Make => views::make(&places, &Real, &ask, &mut |_| {}),
        What::TakeAway => views::take_away(&places, &Real, &ask, &mut |_| {}),
    };
    log!("rouge-disk-views: {ask}: {answer}");
    // Whoever asked may be gone. How things are is in the kernel's list.
    let _ = call.write_all(format!("{answer}\n").as_bytes());
    Ok(())
}

fn main() {
    // SAFETY: the unit gives the connection as the standard input, and nothing else uses it.
    let mut call = unsafe { UnixStream::from_raw_fd(0) };
    if let Err(e) = attend(&mut call) {
        log!("rouge-disk-views: {e}");
        std::process::exit(1);
    }
}
