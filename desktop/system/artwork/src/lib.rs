//! The picture of what is playing: a media player names one by an address, `mpris:artUrl`, and
//! this program finds it, bounds it and has it decoded in confinement. The design, with what it
//! defends against, is kit/docs/proposals/now-playing-artwork.md (T677): a picture inside the
//! message (`data:`), a file of a sandboxed app's own, and an `https:` address for a sandboxed app
//! that has the network (web/).
//!
//! One run is one request, on the connection given as the standard input: a line with a player's
//! unique name on the session bus (`:1.42`), a space, and what is wanted of it (song.rs). The answer
//! is `picture` on a line and 128 by 128 pixels, 4 bytes each (red, green, blue, alpha, straight);
//! `none` on a line; or `changed` on a line: the player now says another song, or another address,
//! than was asked for. The connection closed with no answer is `none` too. No other reason is given,
//! to the caller or to a log: a reason would tell what a person listens to.
//!
//! The caller closing its writing side is a cancel: the program ends at once, with no answer. So a
//! caller that wants the answer keeps that side open until it has it.
//!
//! The request never carries an address, only its number: the player's own is read from the bus
//! here, so a caller cannot have one of its choosing followed.
mod address;
mod bytes;
pub mod decode;
mod folder;
mod player;
pub mod process;
pub mod says;
pub mod song;
pub mod web;

use std::ffi::c_int;
use std::io::Write;
use std::os::fd::AsFd;
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::process::ExitCode;
use std::time::{Duration, Instant};

use rustix::event::{PollFd, PollFlags, Timespec, poll};
use rustix::io::Errno;

use address::Address;
pub use player::{MAX_BODY, is_too_large};
use process::Process;
use song::Wanted;

/// The side of the square answered, in pixels: the panel's 40 points at three pixels a point.
const SIDE: usize = 128;
/// The whole of a run, the decoder's time in it. The unit ends what is left a second later.
const LIMIT: Duration = Duration::from_secs(5);
/// How long the request may take to come whole.
const REQUEST_LIMIT: Duration = Duration::from_secs(1);
/// The longest request: a unique name, what is wanted, and a newline.
const MAX_REQUEST: usize = 256;

/// What a run takes from outside, which the checks stand in for (fake-artwork): the shipped program
/// gives its own, and reads no setting that changes them.
pub struct Outside {
    /// The base's decoding helper (os/docs/picture-helper.md).
    pub decoder: PathBuf,
    /// A process's control group, by its number.
    pub group_of: fn(i32) -> Option<String>,
    /// What a web address takes.
    pub web: web::Web,
}

enum Answer {
    Picture(Vec<u8>),
    None,
    /// The player says something else than was asked for.
    Changed,
}

pub fn run(outside: Outside) -> ExitCode {
    let end = Instant::now() + LIMIT;
    // First, so that no program started from here, the decoder above all, is given anything this one
    // was started with: the service manager passes the caller's connection a second time, as
    // descriptor 3. And no crash of this one, which holds a song's words, is kept.
    if !close_at_a_start() || web::confine::leave_no_trace().is_none() {
        return ExitCode::FAILURE;
    }
    let Ok(connection) = std::io::stdin().as_fd().try_clone_to_owned() else { return ExitCode::FAILURE };
    let mut connection = UnixStream::from(connection);
    let Some((unique, wanted)) = request(&connection) else { return ExitCode::FAILURE };
    end_with_caller(&connection, end);

    let answer = answer(&unique, wanted, &outside, end);
    // An answer that cannot be written has nobody left to want it, which is no failure.
    let _ = match &answer {
        Answer::Picture(pixels) => connection.write_all(b"picture\n").and_then(|()| connection.write_all(pixels)),
        Answer::None => connection.write_all(b"none\n"),
        Answer::Changed => connection.write_all(b"changed\n"),
    };
    ExitCode::SUCCESS
}

/// Every descriptor above the three of a program's own is closed when another is started.
fn close_at_a_start() -> bool {
    let done = unsafe { libc::syscall(libc::SYS_close_range, 3 as libc::c_uint, libc::c_uint::MAX, libc::CLOSE_RANGE_CLOEXEC) };
    done == 0
}

/// The request, if it comes whole in its time and is one.
fn request(connection: &UnixStream) -> Option<(String, Wanted)> {
    use std::io::Read;
    let end = Instant::now() + REQUEST_LIMIT;
    let mut line = Vec::new();
    let mut connection = connection;
    while line.last() != Some(&b'\n') {
        let left = end.checked_duration_since(Instant::now()).filter(|d| !d.is_zero())?;
        connection.set_read_timeout(Some(left)).ok()?;
        let mut some = [0; MAX_REQUEST];
        let n = connection.read(&mut some).ok().filter(|n| *n > 0)?;
        line.extend_from_slice(&some[..n]);
        if line.len() > MAX_REQUEST {
            return None;
        }
    }
    line.pop();
    let line = String::from_utf8(line).ok()?;
    let (name, wanted) = line.split_once(' ')?;
    let wanted = Wanted::parse(wanted)?;
    is_unique_name(name).then(|| (name.to_string(), wanted))
}

/// `:1.42`: the bus gives these, and never gives one twice.
fn is_unique_name(name: &str) -> bool {
    let is_part = |p: &str| !p.is_empty() && p.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-');
    name.strip_prefix(':').is_some_and(|rest| rest.contains('.') && rest.split('.').all(is_part))
}

unsafe extern "C" {
    /// The C library's: the process ends here and now, with nothing run first (`exit` runs what was left
    /// for the end, beside the threads that still work). Any status is allowed, so it is safe to call.
    safe fn _exit(status: c_int) -> !;
}

/// Ends the program when the caller closes the connection (it wants the picture no longer) or the
/// time is over, whatever the rest of it is doing. The decoder ends when the end of its output
/// held here goes.
fn end_with_caller(connection: &UnixStream, end: Instant) {
    let Ok(connection) = connection.try_clone() else { _exit(1) };
    let watch = move || {
        loop {
            let left = end.saturating_duration_since(Instant::now());
            if left.is_zero() {
                _exit(1);
            }
            let left = Timespec { tv_sec: left.as_secs() as _, tv_nsec: left.subsec_nanos() as _ };
            let mut fds = [PollFd::new(&connection, PollFlags::RDHUP)];
            match poll(&mut fds, Some(&left)) {
                Ok(0) | Err(Errno::INTR) => {}
                // Any event here is the other side's end, which is its choice and no failure.
                Ok(_) => _exit(0),
                Err(_) => _exit(1),
            }
        }
    };
    // With no thread there is no limit of its own: no picture, and nothing said.
    if std::thread::Builder::new().spawn(watch).is_err() {
        _exit(1);
    }
}

fn answer(unique: &str, wanted: Wanted, outside: &Outside, end: Instant) -> Answer {
    let Some(player) = player::read(unique) else { return Answer::None };
    // Before anything is opened or decoded: the address followed is the one compared.
    let Some(address) = address_if(&player, wanted) else { return Answer::Changed };
    let Some(address) = address::parse(address) else { return Answer::None };
    // What it says can be megabytes: let go before the picture is decoded, and before it is read again.
    let process = player.process;
    drop(player.metadata);
    let is_file = matches!(address, Address::File(_));
    let Some(pixels) = picture(&process, address, outside, end) else { return Answer::None };
    // A player can keep one file, and write the next song's picture into it. So it is read again
    // now: if it still says what was asked for, no other song had been said when the file was read.
    if is_file && !player::read(unique).is_some_and(|now| address_if(&now, wanted).is_some()) {
        return Answer::Changed;
    }
    Answer::Picture(pixels)
}

/// The address the player names, if that and its song are what is wanted.
fn address_if(player: &player::Player, wanted: Wanted) -> Option<&str> {
    song::address(&player.metadata).filter(|address| Wanted::of(&player.metadata, address) == wanted)
}

fn picture(process: &Process, address: Address, outside: &Outside, end: Instant) -> Option<Vec<u8>> {
    let file = match address {
        Address::Inside(bytes) => bytes::sealed(&bytes[..])?,
        Address::File(path) => {
            let app = process.sandboxed_app(outside.group_of)?;
            bytes::sealed(folder::open(&app, &path)?)?
        }
        Address::Web(url) => {
            // Settled before any name is looked up, since a lookup alone can carry data out.
            process.has_network(outside.group_of).then_some(())?;
            web::fetch(&outside.web, &url, end)?
        }
    };
    let mut pixels = Vec::with_capacity(SIDE * SIDE * 4);
    // (The run's own limit ends this program, and the decoder with it.)
    decode::decode(&outside.decoder, file, (SIDE, SIDE), &["--max-source", "4096", "--max-seconds", "3"], &|| false, &mut pixels).ok()?;
    Some(pixels)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_unique_name_is_a_request() {
        let wanted = "0123456789abcdef".repeat(4);
        let name_asked = |name: &str| {
            let (ours, mut theirs) = UnixStream::pair().unwrap();
            theirs.write_all(format!("{name} {wanted}\n").as_bytes()).unwrap();
            request(&ours).map(|(name, asked)| (name, asked.to_string() == wanted))
        };
        for good in [":1.42", ":1.0", ":a_b-c.9.7"] {
            assert_eq!(name_asked(good), Some((good.to_string(), true)));
        }
        for bad in ["", ":", ":1", "1.42", ":1.", ":.1", ":1..2", "org.mpris.MediaPlayer2.a", ":1.4/2", ":1.4 2", ":1.42\0"] {
            assert_eq!(name_asked(bad), None, "{bad:?}");
        }
    }
}
