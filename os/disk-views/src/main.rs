// SPDX-License-Identifier: GPL-3.0-only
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
use views::Step;

/// Who may ask: this unit alone. The socket lets no other user in.
const CALLER: &str = "rouge-disks.service";
const TIME: Duration = Duration::from_secs(5);
/// Seconds for the making of one, which takes some hundredths, and for the wait before the end of
/// one. rouge-disks gives a making up a little later (os/services/disks/src/views.rs).
const MOST: u32 = 15;
/// From one writing out of a volume to the next: what is written is this old on the disk at
/// most, and the time that the writing takes.
const EVERY: i32 = 5_000;

/// The signal ends the process, whatever it waits for, unless the kernel lets nothing end it. 0:
/// it does not come.
fn ends_after(seconds: u32) {
    // SAFETY: a number.
    unsafe { libc::alarm(seconds) };
}

/// The caller of a writing out: it is told `round` before each, answers with an empty line once
/// it has that on record, and is told `ok` after.
struct Caller<'c>(&'c UnixStream);

impl views::Rounds for Caller<'_> {
    fn begin(&mut self) -> bool {
        let mut go = [0];
        self.0.write_all(b"round\n").and_then(|()| self.0.read_exact(&mut go)).is_ok()
    }

    fn ended(&mut self) -> bool {
        self.0.write_all(b"ok\n").is_err() || sys::is_over(self.0.as_fd(), EVERY)
    }
}

fn attend(call: &mut UnixStream) -> Result<(), String> {
    let caller = rouge_peer::caller(call.as_fd()).map_err(|e| e.to_string())?;
    if !matches!(caller.kind(), Kind::System { unit } if unit == CALLER) {
        return Err(format!("a caller that is not {CALLER}: {}", caller.class()));
    }
    call.set_read_timeout(Some(TIME)).and_then(|()| call.set_write_timeout(Some(TIME))).map_err(|e| e.to_string())?;
    let not = |e: std::io::Error| format!("nothing was asked: {e}");
    let (mut line, mut byte) = (Vec::new(), [0]);
    while (line.len() as u64) < ask::MOST && !line.ends_with(b"\n") && (&*call).read(&mut byte).map_err(not)? == 1 {
        line.push(byte[0]);
    }
    // The call for a writing out lasts: its caller says at its end that it has said everything.
    // Every other has said it with its one line.
    if !line.starts_with(b"write-out ") {
        (&*call).take(ask::MOST).read_to_end(&mut line).map_err(not)?;
    }
    let ask = Ask::read(&line).ok_or("it was asked something else")?;
    let places = Places::real().map_err(|e| format!("where things are: {e}"))?;
    let people = Real { call: call.as_fd() };
    if ask.what != What::WriteOut {
        ends_after(MOST);
    }
    let answer = match ask.what {
        // With no limit: a slow disk takes as long as it takes, and only its own process waits.
        What::WriteOut => {
            // Without this word nothing is done: whoever asked would not know of it.
            (&*call).write_all(b"begun\n").map_err(|e| format!("nothing was done: {e}"))?;
            // (The word for the next round is waited for as long as the caller is there.)
            call.set_read_timeout(None).map_err(|e| e.to_string())?;
            views::write_out(&places, &people, &ask, &mut Caller(call))
        }
        What::Make { person } => views::make(&places, &people, (&ask, person), &mut |_| {}),
        // With the last one of a volume the kernel writes out, for as long as that takes.
        What::TakeAway => views::take_away(&places, &ask, &mut |now| {
            if now == Step::Locked {
                ends_after(0);
            }
        }),
    };
    ends_after(0);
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
