//! A picture's bytes, copied into a memory file and sealed: the decoder gets that, never the
//! player's own file, so nothing changes under it.
use std::fs::File;
use std::io::{Read, Seek, Write};

use rustix::fs::{MemfdFlags, SealFlags, fcntl_add_seals, memfd_create};

/// The most a picture may be.
const MAX_BYTES: u64 = 10_000_000;

/// All of `from` in a sealed memory file, at its start, counted as it comes; `None` past the limit, or empty. It
/// is read and never mapped: a file cut short meanwhile is a shorter copy, and nothing worse.
pub fn sealed(from: impl Read) -> Option<File> {
    let mut file = File::from(memfd_create("artwork", MemfdFlags::CLOEXEC | MemfdFlags::ALLOW_SEALING | MemfdFlags::NOEXEC_SEAL).ok()?);
    let copied = std::io::copy(&mut from.take(MAX_BYTES + 1), &mut file).ok()?;
    if copied == 0 || copied > MAX_BYTES {
        return None;
    }
    file.flush().ok()?;
    file.rewind().ok()?;
    fcntl_add_seals(&file, SealFlags::WRITE | SealFlags::GROW | SealFlags::SHRINK | SealFlags::SEAL).ok()?;
    Some(file)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::SeekFrom;

    #[test]
    fn whole_and_never_changed_again() {
        let mut file = sealed(&b"hello"[..]).expect("a file");
        let mut text = String::new();
        file.read_to_string(&mut text).unwrap();
        assert_eq!(text, "hello", "given on at its start");
        assert!(file.write_all(b"more").is_err());
        file.seek(SeekFrom::Start(0)).unwrap();
        assert!(file.write_all(b"HELLO").is_err(), "written over, at its length");
        assert!(file.set_len(1).is_err());
        assert!(file.set_len(9).is_err());
        text.clear();
        file.seek(SeekFrom::Start(0)).unwrap();
        file.read_to_string(&mut text).unwrap();
        assert_eq!(text, "hello");
    }

    #[test]
    fn ten_megabytes_at_most_and_not_empty() {
        assert!(sealed(std::io::repeat(1).take(MAX_BYTES)).is_some());
        assert!(sealed(std::io::repeat(1).take(MAX_BYTES + 1)).is_none());
        assert!(sealed(std::io::repeat(1)).is_none(), "one with no end");
        assert!(sealed(&b""[..]).is_none());
    }
}
