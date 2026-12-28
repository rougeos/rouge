//! The picture's pixels, by the base's decoding helper (T675, os/docs/picture-helper.md): a program
//! of its own, in a sandbox made for the one file, which is its standard input.
use std::fs::File;
use std::io::{BufRead, BufReader, Read};
use std::path::Path;
use std::process::{Command, Stdio};

/// The longest first line the helper writes, its newline included.
const MAX_LINE: u64 = 1024;

/// `side` by `side` pixels, 4 bytes each, of a picture asked for within `limits` (the helper's own
/// options). An error is the helper's word for it, or `failed`: for any answer but a whole one, and
/// for one whose helper then ended as a failure.
pub fn decode(helper: &Path, picture: File, side: usize, limits: &[&str]) -> Result<Vec<u8>, String> {
    let failed = || "failed".to_string();
    let mut child = Command::new(helper)
        .args(["--fill", &format!("{side}x{side}")])
        .args(limits)
        .env_clear()
        .stdin(picture)
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|_| failed())?;
    let answer = child.stdout.take().ok_or_else(failed).and_then(|from| read_answer(from, side));
    // An answer that is not whole, or too long, is not read on: the helper ends by its output's
    // end having gone, and by this.
    if answer.is_err() {
        let _ = child.kill();
    }
    let is_success = child.wait().is_ok_and(|status| status.success());
    let pixels = answer?;
    if is_success { Ok(pixels) } else { Err(failed()) }
}

fn read_answer(from: impl Read, side: usize) -> Result<Vec<u8>, String> {
    let failed = || "failed".to_string();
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
        // A word, and nothing longer: it can go on to an app.
        let word = says["error"].as_str().filter(|word| word.len() <= 32 && word.bytes().all(|b| b.is_ascii_alphabetic()));
        return Err(word.map_or_else(failed, Into::into));
    }
    if says["width"] != side || says["height"] != side {
        return Err(failed());
    }
    // One byte more than the pixels is asked for: there must be none.
    let whole = side * side * 4;
    let mut pixels = Vec::with_capacity(whole + 1);
    from.take(whole as u64 + 1).read_to_end(&mut pixels).map_err(|_| failed())?;
    if pixels.len() == whole { Ok(pixels) } else { Err(failed()) }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn answer(line: &str, pixels: usize) -> Result<Vec<u8>, String> {
        read_answer(&[line.as_bytes(), &vec![7; pixels][..]].concat()[..], 128)
    }

    #[test]
    fn only_a_whole_answer_of_the_asked_size() {
        let good = "{\"protocol\":1,\"kind\":\"png\",\"width\":128,\"height\":128}\n";
        assert_eq!(answer(good, 65536), Ok(vec![7; 65536]));
        let long = format!("{{\"protocol\":1,\"error\":\"{}\"}}\n", "x".repeat(33));
        for (line, pixels, word) in [
            (good, 65535, "failed"),
            (good, 65537, "failed"),
            (good, 0, "failed"),
            ("{\"protocol\":1,\"width\":128,\"height\":127}\n", 65536, "failed"),
            ("{\"protocol\":1,\"width\":\"128\",\"height\":128}\n", 65536, "failed"),
            ("{\"protocol\":2,\"width\":128,\"height\":128}\n", 65536, "failed"),
            ("{\"protocol\":2,\"error\":\"damaged\"}\n", 0, "failed"),
            ("{\"protocol\":1,\"error\":\"damaged\"}\n", 0, "damaged"),
            ("{\"protocol\":1,\"error\":\"damaged\",\"width\":128,\"height\":128}\n", 65536, "damaged"),
            ("{\"protocol\":1,\"error\":7}\n", 0, "failed"),
            ("{\"protocol\":1,\"error\":\"two words\"}\n", 0, "failed"),
            (long.as_str(), 0, "failed"),
            ("", 0, "failed"),
            ("\n", 65536, "failed"),
        ] {
            assert_eq!(answer(line, pixels), Err(word.to_string()), "{line:?} {pixels}");
        }
        assert!(answer(&format!("{}{good}", " ".repeat(1024)), 65536).is_err(), "a line too long");
        // All that is read of a line, a whole answer but for its newline, then all the pixels.
        let good = good.trim_end();
        assert!(answer(&format!("{good}{}", " ".repeat(1024 - good.len())), 65536).is_err(), "a line with no end");
    }
}
