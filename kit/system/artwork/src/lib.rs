//! The picture of what is playing: a media player names one by an address, `mpris:artUrl`, and
//! this program finds it, bounds it and has it decoded in confinement. The design, with what it
//! defends against, is kit/docs/proposals/now-playing-artwork.md (T677); this is its first step,
//! a picture inside the message (`data:`) and a file of a sandboxed app's own. No web address is
//! followed, and no name is looked up.
//!
//! One run is one request, on the connection given as the standard input: a line with a player's
//! unique name on the session bus (`:1.42`), a space, and what is wanted of it (song.rs). The answer
//! is `picture` on a line and 128 by 128 pixels, 4 bytes each (red, green, blue, alpha, straight);
//! `none` on a line; or `changed` on a line: the player now says another song, or another address,
//! than was asked for. The connection closed with no answer is `none` too. No other reason is given,
//! to the caller or to a log: a reason would tell what a person listens to.
//!
//! The request never carries an address, only its number: the player's own is read from the bus
//! here, so a caller cannot have one of its choosing followed.
mod address;
mod bytes;
mod decode;
mod folder;
mod player;
pub mod song;

use std::io::Write;
use std::os::fd::AsFd;
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::process::ExitCode;
use std::time::{Duration, Instant};

use rustix::event::{PollFd, PollFlags, Timespec, poll};

use address::Address;
use song::Wanted;

pub use player::group_of;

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
}

enum Answer {
    Picture(Vec<u8>),
    None,
    /// The player says something else than was asked for.
    Changed,
}

pub fn run(outside: Outside) -> ExitCode {
    let end = Instant::now() + LIMIT;
    let Ok(connection) = std::io::stdin().as_fd().try_clone_to_owned() else { return ExitCode::FAILURE };
    let mut connection = UnixStream::from(connection);
    let Some((unique, wanted)) = request(&connection) else { return ExitCode::FAILURE };
    end_with_caller(&connection, end);

    let answer = answer(&unique, wanted, &outside);
    // An answer that cannot be written has nobody left to want it, which is no failure.
    let _ = match &answer {
        Answer::Picture(pixels) => connection.write_all(b"picture\n").and_then(|()| connection.write_all(pixels)),
        Answer::None => connection.write_all(b"none\n"),
        Answer::Changed => connection.write_all(b"changed\n"),
    };
    ExitCode::SUCCESS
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

/// Ends the program when the caller closes the connection (it wants the picture no longer) or the
/// time is over, whatever the rest of it is doing. The decoder ends when the end of its output
/// held here goes.
fn end_with_caller(connection: &UnixStream, end: Instant) {
    let Ok(connection) = connection.try_clone() else { std::process::exit(1) };
    std::thread::spawn(move || {
        loop {
            let left = end.saturating_duration_since(Instant::now());
            if left.is_zero() {
                std::process::exit(1);
            }
            let left = Timespec { tv_sec: left.as_secs() as _, tv_nsec: left.subsec_nanos() as _ };
            let mut fds = [PollFd::new(&connection, PollFlags::RDHUP)];
            // Any event here is the other side's end, which is its choice and no failure; an
            // interrupted wait is waited again.
            if poll(&mut fds, Some(&left)).is_ok_and(|n| n > 0) {
                std::process::exit(0);
            }
        }
    });
}

fn answer(unique: &str, wanted: Wanted, outside: &Outside) -> Answer {
    let Some(player) = player::read(unique) else { return Answer::None };
    // Before anything is opened or decoded. The player was read once: the address followed is the
    // one compared.
    match song::address(&player.metadata).filter(|address| Wanted::of(&player.metadata, address) == wanted) {
        Some(address) => picture(&player, address, outside).map_or(Answer::None, Answer::Picture),
        None => Answer::Changed,
    }
}

fn picture(player: &player::Player, address: &str, outside: &Outside) -> Option<Vec<u8>> {
    let file = match address::parse(address)? {
        Address::Inside(bytes) => bytes::sealed(&bytes[..])?,
        Address::File(path) => {
            let app = player.sandboxed_app(outside.group_of)?;
            bytes::sealed(folder::open(&app, &path)?)?
        }
    };
    decode::decode(&outside.decoder, file)
}

#[cfg(test)]
mod tests {
    use super::is_unique_name;

    #[test]
    fn only_a_unique_name_is_a_request() {
        for good in [":1.42", ":1.0", ":a_b-c.9.7"] {
            assert!(is_unique_name(good), "{good}");
        }
        for bad in ["", ":", ":1", "1.42", ":1.", ":.1", ":1..2", "org.mpris.MediaPlayer2.a", ":1.4/2", ":1.4 2", ":1.42\0"] {
            assert!(!is_unique_name(bad), "{bad:?}");
        }
    }
}
