//! The input: lines from the app, read on a thread of its own that sleeps in the read. A line
//! longer than the limit is skipped whole. The input's end is the app's way to end the helper.
use std::io::{BufRead, Read};

/// The longest line taken from the app.
const MAX_LINE: usize = 64 * 1024;

/// Calls `on_line` with each line (without its newline), until it returns false or the input
/// ends; then calls `on_end`.
pub fn spawn(mut on_line: impl FnMut(Vec<u8>) -> bool + Send + 'static, on_end: impl FnOnce() + Send + 'static) {
    std::thread::Builder::new()
        .name("kit-system-input".into())
        .spawn(move || {
            let mut input = std::io::stdin().lock();
            loop {
                let mut line = Vec::new();
                match (&mut input).take(MAX_LINE as u64 + 1).read_until(b'\n', &mut line) {
                    Ok(0) | Err(_) => break,
                    Ok(_) => {}
                }
                if line.last() == Some(&b'\n') {
                    line.pop();
                } else if line.len() > MAX_LINE {
                    // Too long: skip to its end.
                    let mut rest = Vec::new();
                    loop {
                        rest.clear();
                        match (&mut input).take(MAX_LINE as u64).read_until(b'\n', &mut rest) {
                            Ok(0) | Err(_) => return on_end(),
                            Ok(_) if rest.last() == Some(&b'\n') => break,
                            Ok(_) => {}
                        }
                    }
                    continue;
                } else {
                    // The last line, with no newline: the input has ended after it.
                }
                if !line.is_empty() && !on_line(line) {
                    break;
                }
            }
            on_end()
        })
        .expect("a thread for the input");
}
