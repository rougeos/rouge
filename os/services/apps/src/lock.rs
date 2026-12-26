//! Flatpak's own locks, taken as Flatpak takes them: an open file
//! description's lock (`F_OFD_SETLK`) on a file that whoever ends last takes
//! away. Another kind, `flock`, is one that Flatpak does not see.

use std::fs::File;
use std::io::{Error, ErrorKind, Result};
use std::os::fd::AsRawFd;
use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
use std::path::Path;
use std::time::{Duration, Instant};

/// Takes the lock at `path`, with others or alone, and waits for it as long as
/// `time`. It is held for as long as the file is open.
pub fn take(path: &Path, is_alone: bool, time: Duration) -> Result<File> {
    let end = Instant::now() + time;
    loop {
        let file = File::options().read(true).write(true).create(true).truncate(false).mode(0o600).custom_flags(libc::O_NOFOLLOW).open(path)?;
        // SAFETY: a structure of numbers, for which zero is a value.
        let mut lock: libc::flock = unsafe { std::mem::zeroed() };
        lock.l_type = if is_alone { libc::F_WRLCK } else { libc::F_RDLCK } as _;
        lock.l_whence = libc::SEEK_SET as _;
        // SAFETY: an open file, and a lock that lives through the call.
        let is_taken = unsafe { libc::fcntl(file.as_raw_fd(), libc::F_OFD_SETLK, &lock) } == 0;
        let refusal = Error::last_os_error();
        // Whoever held it before may have taken the file away: the lock then
        // is on a file that nobody else will find.
        let is_same = is_taken && std::fs::symlink_metadata(path).is_ok_and(|m| file.metadata().is_ok_and(|f| (f.dev(), f.ino()) == (m.dev(), m.ino())));
        if is_same {
            return Ok(file);
        }
        if !is_taken && !matches!(refusal.kind(), ErrorKind::WouldBlock | ErrorKind::PermissionDenied) {
            return Err(refusal);
        }
        if Instant::now() >= end {
            return Err(Error::from(ErrorKind::WouldBlock));
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_holds_against_others_and_follows_the_file() {
        let path = std::env::temp_dir().join(format!("rouge-apps-lock-{}", std::process::id()));
        let now = |is_alone| take(&path, is_alone, Duration::ZERO);
        let (one, two) = (now(false).unwrap(), now(false).unwrap());
        assert!(now(true).is_err(), "others hold it");
        drop((one, two));
        let old = crate::tests::lock(&path, true);
        assert!(now(false).is_err());
        // As Flatpak ends: the file is taken away, then let go.
        std::fs::remove_file(&path).unwrap();
        let new = now(false).unwrap();
        drop(old);
        assert!(now(true).is_err(), "the new file's lock is held");
        drop(new);
        std::fs::remove_file(&path).unwrap();
    }
}
