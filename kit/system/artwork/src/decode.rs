//! The picture's pixels, by the base's decoding helper (T675, os/docs/picture-helper.md): a program
//! of its own, in a sandbox made for the one file, which is its standard input.
use std::fs::File;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::path::Path;
use std::process::{ChildStdout, Command, Stdio};
use std::thread::sleep;
use std::time::{Duration, Instant};

use rustix::event::{PollFd, PollFlags, Timespec, poll};
use rustix::io::Errno;

/// The longest first line the helper writes, its newline included.
const MAX_LINE: u64 = 1024;
/// It ends by itself after 10 seconds at most. This is for one that does not.
const LIMIT: Duration = Duration::from_secs(15);
/// How long a picture that nobody wants any more may go on.
const LOOK: Timespec = Timespec { tv_sec: 0, tv_nsec: 100_000_000 };
/// The helper's words for an error (os/docs/picture-helper.md, "Errors").
const WORDS: [&str; 9] = ["unsupported", "damaged", "noSuchPage", "tooLarge", "outOfTime", "cannotConfine", "locked", "badRequest", "failed"];

/// Has `size` pixels, 4 bytes each, of a picture asked for within `limits` (the helper's own options),
/// written `into`, and is ended once `is_over`. An error is the helper's word for it, or `failed`: for
/// any answer but a whole one, and for one whose helper then ended as a failure. What was written is
/// a picture only without one.
pub fn decode(helper: &Path, picture: File, size: (usize, usize), limits: &[&str], is_over: &dyn Fn() -> bool, into: &mut impl Write) -> Result<(), String> {
    let end = Instant::now() + LIMIT;
    let is_over = || is_over() || Instant::now() >= end;
    let mut child = Command::new(helper)
        .args(["--fill", &format!("{}x{}", size.0, size.1)])
        .args(limits)
        .env_clear()
        .stdin(picture)
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|_| failed())?;
    let answer = child.stdout.take().ok_or_else(failed).and_then(|from| read_answer(Until { from, is_over: &is_over }, size, into));
    // After a whole answer it ends by itself. After any other, or once this is over, it is ended.
    let is_success = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status.success(),
            Ok(None) if answer.is_ok() && !is_over() => sleep(Duration::from_millis(2)),
            Ok(None) | Err(_) => {
                let _ = child.kill();
                let _ = child.wait();
                break false;
            }
        }
    };
    answer?;
    if is_success { Ok(()) } else { Err(failed()) }
}

fn failed() -> String {
    "failed".into()
}

/// The helper's output, read no longer than until `is_over`.
struct Until<'a> {
    from: ChildStdout,
    is_over: &'a dyn Fn() -> bool,
}

impl Read for Until<'_> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        while !(self.is_over)() {
            match poll(&mut [PollFd::new(&self.from, PollFlags::IN)], Some(&LOOK)) {
                Ok(0) | Err(Errno::INTR) => {}
                Ok(_) => return self.from.read(buf),
                Err(e) => return Err(e.into()),
            }
        }
        Err(io::ErrorKind::TimedOut.into())
    }
}

fn read_answer(from: impl Read, size: (usize, usize), into: &mut impl Write) -> Result<(), String> {
    let mut from = BufReader::new(from);
    let mut line = Vec::new();
    from.by_ref().take(MAX_LINE).read_until(b'\n', &mut line).map_err(|_| failed())?;
    if line.last() != Some(&b'\n') {
        return Err(failed());
    }
    let says: serde_json::Value = serde_json::from_slice(&line).map_err(|_| failed())?;
    if says["protocol"] != 1 {
        return Err(failed());
    }
    if !says["error"].is_null() {
        // One of its words, and nothing else: it can go on to an app.
        return Err(WORDS.into_iter().find(|word| says["error"] == *word).map_or_else(failed, Into::into));
    }
    if says["width"] != size.0 || says["height"] != size.1 || says["color"] != "srgb" {
        return Err(failed());
    }
    // One byte more than the pixels is asked for: there must be none.
    let whole = size.0 as u64 * size.1 as u64 * 4;
    match io::copy(&mut from.take(whole + 1), into) {
        Ok(read) if read == whole => Ok(()),
        _ => Err(failed()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn answer(line: &str, pixels: usize) -> Result<Vec<u8>, String> {
        let mut into = Vec::new();
        read_answer(&[line.as_bytes(), &vec![7; pixels][..]].concat()[..], (128, 128), &mut into).map(|()| into)
    }

    #[test]
    fn only_a_whole_answer_of_the_asked_size() {
        let good = "{\"protocol\":1,\"kind\":\"png\",\"width\":128,\"height\":128,\"color\":\"srgb\"}\n";
        assert_eq!(answer(good, 65536), Ok(vec![7; 65536]));
        for (line, pixels, word) in [
            (good, 65535, "failed"),
            (good, 65537, "failed"),
            (good, 0, "failed"),
            (&good.replace(":128,\"color", ":127,\"color"), 65536, "failed"),
            (&good.replace(":128,\"height", ":\"128\",\"height"), 65536, "failed"),
            (&good.replace(":1,", ":2,"), 65536, "failed"),
            (&good.replace("srgb", "p3"), 65536, "failed"),
            (&good.replace(",\"color\":\"srgb\"", ""), 65536, "failed"),
            ("{\"protocol\":2,\"error\":\"damaged\"}\n", 0, "failed"),
            ("{\"protocol\":1,\"error\":\"damaged\"}\n", 0, "damaged"),
            ("{\"protocol\":1,\"error\":\"damaged\",\"width\":128,\"height\":128}\n", 65536, "damaged"),
            ("{\"protocol\":1,\"error\":7}\n", 0, "failed"),
            ("{\"protocol\":1,\"error\":\"two words\"}\n", 0, "failed"),
            // A word, but none of the helper's.
            ("{\"protocol\":1,\"error\":\"beach\"}\n", 0, "failed"),
            ("{\"protocol\":1,\"error\":\"\"}\n", 0, "failed"),
            ("", 0, "failed"),
            ("\n", 65536, "failed"),
        ] {
            assert_eq!(answer(line, pixels), Err(word.to_string()), "{line:?} {pixels}");
        }
        for word in WORDS {
            assert_eq!(answer(&format!("{{\"protocol\":1,\"error\":\"{word}\"}}\n"), 0), Err(word.to_string()));
        }
        assert!(answer(&format!("{}{good}", " ".repeat(1024)), 65536).is_err(), "a line too long");
        // All that is read of a line, a whole answer but for its newline, then all the pixels.
        let good = good.trim_end();
        assert!(answer(&format!("{good}{}", " ".repeat(1024 - good.len())), 65536).is_err(), "a line with no end");
    }
}
