//! That the screen reader was on, for the sign-in screen after a restart (T2709). The account service keeps
//! it, one yes or no of the computer's with nobody's name (T2712).
//!
//! - **Read** by the sign-in screen alone, once, before its first picture: the file that `FILE` names, with the
//!   word `on`. No file, anything else in it, a link, or what is no plain file: off. Nothing waits for it.
//! - **Told** at each press of the two keys, at the sign-in screen or in a person's session, at that moment:
//!   the last press counts. Nothing else tells it, so that no app can: not a session that starts, not the
//!   person's kept choice, not the switch of our own shell. Nothing waits for an answer; a failure is one line
//!   in the log.
//!
//! The service has no method for it yet. `tell` is the one call that will use it, and only the check has a
//! stand-in for what it calls.

use std::{
    io::{self, Read, Write},
    os::unix::fs::OpenOptionsExt,
    path::Path,
};

use crate::test_hooks::{self, Hook};

/// The variable that names the file.
const FILE: &str = "ROUGE_READER_KEPT";
const ON: &str = "on";
const OFF: &str = "off";

/// Whether the file says that it was on.
pub fn was_on() -> bool {
    std::env::var_os(FILE).is_some_and(|path| says_on(Path::new(&path)))
}

fn says_on(path: &Path) -> bool {
    let read = || -> io::Result<Vec<u8>> {
        // (A link is not followed, and nothing waits for what another has put there.)
        let file = std::fs::File::options().read(true).custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK).open(path)?;
        let mut text = Vec::new();
        if file.metadata()?.is_file() {
            file.take(8).read_to_end(&mut text)?;
        }
        Ok(text)
    };
    read().is_ok_and(|text| text.strip_suffix(b"\n").unwrap_or(&text) == ON.as_bytes())
}

/// The keys have turned it on or off.
pub fn tell(is_on: bool) {
    let Some(socket) = test_hooks::var_os(Hook::ReaderKeeper) else { return };
    let line = format!("{}\n", if is_on { ON } else { OFF });
    // (Connecting does not wait, and a line this short is taken whole or not at all.)
    if let Err(e) = crate::voice::connect(Path::new(&socket)).and_then(|mut to| to.write_all(line.as_bytes())) {
        tracing::warn!("that the screen reader is {} is not kept: {}", line.trim_end(), e.kind());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_one_word_in_a_plain_file_is_on() {
        let folder = std::env::temp_dir().join(format!("rouge-reader-was-{}", std::process::id()));
        std::fs::create_dir(&folder).unwrap();
        let file = folder.join("kept");
        assert!(!says_on(&file), "no file");
        for (text, is_on) in [("on", true), ("on\n", true), ("off\n", false), ("", false), ("on\n\n", false), (" on", false), ("ON", false), ("yes", false), ("on more than there is room for", false)] {
            std::fs::write(&file, text).unwrap();
            assert_eq!(says_on(&file), is_on, "{text:?}");
        }
        std::fs::write(&file, "on\n").unwrap();
        let link = folder.join("link");
        std::os::unix::fs::symlink(&file, &link).unwrap();
        assert!(!says_on(&link), "through a link");
        assert!(!says_on(&folder), "a folder");
        let pipe = folder.join("pipe");
        let name = std::ffi::CString::new(pipe.to_str().unwrap()).unwrap();
        // SAFETY: a name of ours.
        assert_eq!(unsafe { libc::mkfifo(name.as_ptr(), 0o600) }, 0);
        assert!(!says_on(&pipe), "a pipe, which is not waited for");
        std::fs::remove_dir_all(&folder).unwrap();
    }
}
