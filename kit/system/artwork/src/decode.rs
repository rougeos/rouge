//! The picture's pixels, by the base's decoding helper (T675, os/docs/picture-helper.md): a program
//! of its own, in a sandbox made for the one file, which is its standard input.
use std::fs::File;
use std::io::{BufRead, BufReader, Read};
use std::path::Path;
use std::process::{Command, Stdio};

/// The side of the square answered, in pixels: the panel's 40 points at three pixels a point.
const SIDE: usize = 128;
/// The longest first line the helper writes, its newline included.
const MAX_LINE: u64 = 1024;

/// SIDE by SIDE pixels, 4 bytes each; `None` for an error, for any answer but a whole one, and for
/// one whose helper then ended as a failure.
pub fn decode(helper: &Path, picture: File) -> Option<Vec<u8>> {
    let size = format!("{SIDE}x{SIDE}");
    let mut child = Command::new(helper)
        .args(["--fill", &size, "--max-source", "4096", "--max-seconds", "3"])
        .env_clear()
        .stdin(picture)
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let answer = child.stdout.take().and_then(read_answer);
    // An answer that is not whole, or too long, is not read on: the helper ends by its output's
    // end having gone, and by this.
    if answer.is_none() {
        let _ = child.kill();
    }
    let is_success = child.wait().is_ok_and(|status| status.success());
    answer.filter(|_| is_success)
}

fn read_answer(from: impl Read) -> Option<Vec<u8>> {
    let mut from = BufReader::new(from);
    let mut line = Vec::new();
    from.by_ref().take(MAX_LINE).read_until(b'\n', &mut line).ok()?;
    if line.last() != Some(&b'\n') {
        return None;
    }
    let says: serde_json::Value = serde_json::from_slice(&line).ok()?;
    if says["protocol"] != 1 || !says["error"].is_null() || says["width"] != SIDE || says["height"] != SIDE {
        return None;
    }
    // One byte more than the pixels is asked for: there must be none.
    let mut pixels = Vec::with_capacity(SIDE * SIDE * 4 + 1);
    from.take((SIDE * SIDE * 4 + 1) as u64).read_to_end(&mut pixels).ok()?;
    (pixels.len() == SIDE * SIDE * 4).then_some(pixels)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn answer(line: &str, pixels: usize) -> Option<Vec<u8>> {
        read_answer(&[line.as_bytes(), &vec![7; pixels][..]].concat()[..])
    }

    #[test]
    fn only_a_whole_answer_of_the_asked_size() {
        let good = "{\"protocol\":1,\"kind\":\"png\",\"width\":128,\"height\":128}\n";
        assert_eq!(answer(good, 65536), Some(vec![7; 65536]));
        for (line, pixels) in [
            (good, 65535),
            (good, 65537),
            (good, 0),
            ("{\"protocol\":1,\"width\":128,\"height\":127}\n", 65536),
            ("{\"protocol\":1,\"width\":\"128\",\"height\":128}\n", 65536),
            ("{\"protocol\":2,\"width\":128,\"height\":128}\n", 65536),
            ("{\"protocol\":1,\"error\":\"damaged\"}\n", 0),
            ("{\"protocol\":1,\"error\":\"damaged\",\"width\":128,\"height\":128}\n", 65536),
            ("", 0),
            ("\n", 65536),
        ] {
            assert_eq!(answer(line, pixels), None, "{line:?} {pixels}");
        }
        assert_eq!(answer(&format!("{}{good}", " ".repeat(1024)), 65536), None, "a line too long");
        // All that is read of a line, a whole answer but for its newline, then all the pixels.
        let good = good.trim_end();
        assert_eq!(answer(&format!("{good}{}", " ".repeat(1024 - good.len())), 65536), None, "a line with no end");
    }
}
