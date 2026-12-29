//! Files where any program of the person's could have put something else: a pipe, a device, a link, a
//! file without end. Nothing here waits for what is behind a name, or reads more than it was asked to.
use std::fs::File;
use std::io::{self, Read, Write};
use std::path::Path;

use rustix::fs::{Mode, OFlags};

/// The text of a file of `most` bytes or fewer. Links are followed.
pub fn text(path: &Path, most: u64) -> io::Result<String> {
    counted(path, most, &mut 0)
}

/// The same; `read` grows by the bytes that were read, whatever came of them.
pub fn counted(path: &Path, most: u64, read: &mut u64) -> io::Result<String> {
    let flags = OFlags::RDONLY | OFlags::NONBLOCK | OFlags::NOCTTY | OFlags::CLOEXEC;
    let file = File::from(rustix::fs::open(path, flags, Mode::empty())?);
    if !file.metadata()?.is_file() {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    let mut text = Vec::new();
    let done = file.take(most.saturating_add(1)).read_to_end(&mut text);
    *read = read.saturating_add(text.len() as u64);
    done?;
    if text.len() as u64 > most {
        return Err(io::ErrorKind::FileTooLarge.into());
    }
    String::from_utf8(text).map_err(|_| io::ErrorKind::InvalidData.into())
}

/// The file with this text in the place of what it had, all at once. What stands where it is written
/// first is taken away, whatever it is, and not written to.
pub fn replace(path: &Path, text: &str) -> io::Result<()> {
    let new = path.with_extension("new");
    match std::fs::remove_file(&new) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(error),
        _ => {}
    }
    File::create_new(&new)?.write_all(text.as_bytes())?;
    std::fs::rename(&new, path)
}

#[cfg(test)]
mod tests {
    use rustix::fs::{CWD, FileType, mknodat};

    use super::*;

    struct Folder(std::path::PathBuf);

    impl Folder {
        fn new(name: &str) -> Self {
            let folder = std::env::temp_dir().join(format!("rouge-portal-{}-files-{name}", std::process::id()));
            std::fs::create_dir_all(&folder).expect("a folder");
            Self(folder)
        }

        fn pipe(&self, name: &str) -> std::path::PathBuf {
            let path = self.0.join(name);
            mknodat(CWD, &path, FileType::Fifo, Mode::RUSR | Mode::WUSR, 0).expect("a pipe");
            path
        }
    }

    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn a_file_is_read_and_nothing_else_is() {
        let folder = Folder::new("read");
        let file = folder.0.join("a");
        std::fs::write(&file, "12345").expect("a file");
        assert_eq!(text(&file, 5).expect("a text"), "12345");
        assert_eq!(text(&file, 4).expect_err("too long").kind(), io::ErrorKind::FileTooLarge);
        // It would wait for a writer, or never end.
        assert_eq!(text(&folder.pipe("b"), 5).expect_err("a pipe").kind(), io::ErrorKind::InvalidInput);
        std::os::unix::fs::symlink("/dev/zero", folder.0.join("c")).expect("a link");
        assert_eq!(text(&folder.0.join("c"), 5).expect_err("a device").kind(), io::ErrorKind::InvalidInput);
    }

    #[test]
    fn a_file_is_replaced_whatever_stands_in_the_way() {
        let folder = Folder::new("replace");
        let file = folder.0.join("a.json");
        replace(&file, "1").expect("written");
        folder.pipe("a.new");
        replace(&file, "2").expect("written");
        std::fs::write(folder.0.join("other"), "mine").expect("a file");
        std::os::unix::fs::symlink(folder.0.join("other"), folder.0.join("a.new")).expect("a link");
        replace(&file, "3").expect("written");
        assert_eq!(std::fs::read_to_string(&file).expect("a text"), "3");
        assert_eq!(std::fs::read_to_string(folder.0.join("other")).expect("a text"), "mine");
    }
}
