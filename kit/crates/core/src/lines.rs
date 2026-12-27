//! A line of the log, in one write.
//!
//! The standard `eprintln!` hands a line to the log in as many writes as it has parts. The app's
//! JavaScript writes to the same log from a thread of its own, and its line then lands inside one of
//! ours, where neither can be read (T661). Here the line is put together first. The crates that make
//! up an app (this one, the backend, the Node module) name `eprintln!` so at their root.

use std::fmt;
use std::io::Write;

/// The line, on standard error. A log that cannot be written to is no reason to stop: the standard
/// macro panics there.
pub fn say(line: fmt::Arguments) {
    let _ = write_line(&mut std::io::stderr().lock(), line);
}

fn write_line(out: &mut impl Write, line: fmt::Arguments) -> std::io::Result<()> {
    out.write_all(format!("{line}\n").as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_of_several_parts_is_one_write() {
        struct Writes(Vec<String>);
        impl Write for Writes {
            fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
                self.0.push(String::from_utf8_lossy(b).into());
                Ok(b.len())
            }
            fn flush(&mut self) -> std::io::Result<()> {
                Ok(())
            }
        }
        let (what, ms, mut out) = ("first-frame", 60.5, Writes(Vec::new()));
        write_line(&mut out, format_args!(r#"{{"what":"{what}","ms":{ms:.1}}}"#)).unwrap();
        assert_eq!(out.0, ["{\"what\":\"first-frame\",\"ms\":60.5}\n"]);
    }
}
