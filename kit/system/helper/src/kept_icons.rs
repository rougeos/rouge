//! What is kept of the status icons over a restart of the desktop (T2301): a line for each, in a file of
//! the session's runtime folder, which goes with the session. An app that has an icon need not ask for it
//! again as the desktop comes back, and would be without one.
//!
//! **A line is only a hint.** It is looked up and read as a registration is (status_icons.rs), by a name
//! that the bus gives to no other connection as long as it runs. So whoever writes to the file, which is
//! the account's alone, gets no more by it than by asking.
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
use std::os::unix::fs::OpenOptionsExt;
use std::path::PathBuf;

use rustix::fs::{Mode, OFlags, open};

const FILE: &str = "rouge-status-icons";
const NEW: &str = ".rouge-status-icons.new";
/// The longest line, in bytes: longer than any that is written.
const LINE: usize = 600;

/// So many lines at most, as they were written last. One that is too long is not among them.
pub fn read(most: usize) -> Vec<String> {
    let mut text = Vec::new();
    if let Some(file) = file() {
        // (What was read when it fails is as good a hint.)
        let _ = file.take((most * (LINE + 1)) as u64).read_to_end(&mut text);
    }
    lines_of(&text, most)
}

/// The session's runtime folder, which is the account's alone.
fn folder() -> Option<PathBuf> {
    std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from).filter(|path| path.is_absolute())
}

fn file() -> Option<File> {
    // A link is refused, and a pipe does not make the helper wait.
    let flags = OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::NOCTTY | OFlags::CLOEXEC;
    let found = File::from(open(folder()?.join(FILE), flags, Mode::empty()).ok()?);
    found.metadata().is_ok_and(|its| its.is_file()).then_some(found)
}

/// (What is after the last end of a line may be a part of one.)
fn lines_of(text: &[u8], most: usize) -> Vec<String> {
    let whole = text.split_inclusive(|byte| *byte == b'\n').filter_map(|line| line.strip_suffix(b"\n"));
    whole.filter(|line| line.len() <= LINE).filter_map(|line| String::from_utf8(line.to_vec()).ok()).take(most).collect()
}

/// Puts these in the place of what was there, all at once.
pub fn write(lines: &[String]) -> io::Result<()> {
    let folder = folder().ok_or(io::ErrorKind::NotFound)?;
    let new = folder.join(NEW);
    // (Left by one that was ended as it wrote.)
    let _ = fs::remove_file(&new);
    let mut file = OpenOptions::new().write(true).create_new(true).mode(0o600).open(&new)?;
    file.write_all(lines.iter().map(|line| format!("{line}\n")).collect::<String>().as_bytes())?;
    fs::rename(&new, folder.join(FILE))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_that_is_too_long_is_dropped_and_not_cut() {
        let long = "x".repeat(LINE + 1);
        let text = format!(":1.1 /a\n{long}\n:1.2 /b\n:1.3 /c");
        assert_eq!(lines_of(text.as_bytes(), 32), [":1.1 /a", ":1.2 /b"]);
        assert_eq!(lines_of(b":1.1 /a\n\xff\n:1.2 /b\n:1.3 /c\n", 2), [":1.1 /a", ":1.2 /b"]);
        assert_eq!(lines_of(b"", 32), [""; 0]);
    }
}
