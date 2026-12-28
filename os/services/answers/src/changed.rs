//! That a person's answers have changed, for programs that show them:
//! `<user number>.json` in a folder of /run that the base makes
//! (os/files/answers-rights) and that anyone may watch. It has the revision and
//! nothing else, and is for that person and root. com.rougeos.Answers.varlink
//! says what a reader does with it.

use std::fs::{self, File, OpenOptions};
use std::io::{self, ErrorKind, Write};
use std::os::fd::AsRawFd;
use std::os::unix::fs::OpenOptionsExt;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};

pub const DIR: &str = "/run/rouge/answers";

pub struct Files {
    pub dir: PathBuf,
    /// Lets one more person read a file.
    pub open_to: fn(&File, u32) -> io::Result<()>,
    /// The last writing failed: said once, not at every call.
    has_fault: AtomicBool,
}

impl Files {
    pub fn new(dir: PathBuf, open_to: fn(&File, u32) -> io::Result<()>) -> Files {
        Files { dir, open_to, has_fault: AtomicBool::new(false) }
    }

    /// The person's revision is this one. Called under their lock, before the
    /// reply. No call fails for want of this file: the next one writes it.
    pub fn say(&self, uid: u32, revision: u64) {
        let (path, text) = (self.path(uid), format!("{{\"version\":1,\"revision\":{revision}}}\n"));
        if fs::read(&path).is_ok_and(|b| b == text.as_bytes()) {
            return;
        }
        let done = self.replace(uid, text.as_bytes());
        if let Err(e) = &done {
            // The old number would say that nothing has changed.
            self.take_away(uid);
            if !self.has_fault.load(Ordering::Relaxed) {
                rouge_peer::log!("rouge-answers: {}: {e}; whoever shows the answers is not told of changes", path.display());
            }
        }
        self.has_fault.store(done.is_err(), Ordering::Relaxed);
    }

    /// The person's revision is not known.
    pub fn take_away(&self, uid: u32) {
        let _ = fs::remove_file(self.path(uid));
    }

    /// Those of an earlier run of the service, which may have ended between a
    /// change and its file.
    pub fn clean(&self) {
        for e in fs::read_dir(&self.dir).into_iter().flatten().flatten() {
            let _ = fs::remove_file(e.path());
        }
    }

    fn path(&self, uid: u32) -> PathBuf {
        self.dir.join(format!("{uid}.json"))
    }

    fn replace(&self, uid: u32, text: &[u8]) -> io::Result<()> {
        let new = self.dir.join(format!("{uid}.new"));
        match fs::remove_file(&new) {
            Err(e) if e.kind() != ErrorKind::NotFound => return Err(e),
            _ => {}
        }
        let mut f = OpenOptions::new().write(true).create_new(true).mode(0o600).open(&new)?;
        let done = f.write_all(text).and_then(|()| (self.open_to)(&f, uid)).and_then(|()| fs::rename(&new, self.path(uid)));
        if done.is_err() {
            let _ = fs::remove_file(&new);
        }
        done
    }
}

/// By the file's access list, which its owner sets without any right of its own:
/// to give the file to the person would take one.
pub fn open_to(f: &File, uid: u32) -> io::Result<()> {
    let list = access_list(uid);
    // SAFETY: a descriptor that is open, a name that ends, and a value with its
    // length.
    match unsafe { libc::fsetxattr(f.as_raw_fd(), c"system.posix_acl_access".as_ptr(), list.as_ptr().cast(), list.len(), 0) } {
        0 => Ok(()),
        _ => Err(io::Error::last_os_error()),
    }
}

/// The owner may write and read, `uid` may read, and nobody else: as
/// linux/posix_acl_xattr.h has it, version 2 and then each entry's kind, rights
/// and number.
fn access_list(uid: u32) -> Vec<u8> {
    const NO_NUMBER: u32 = u32::MAX;
    let (owner, person, group, mask, others) = (0x01u16, 0x02, 0x04, 0x10, 0x20);
    let mut list = 2u32.to_le_bytes().to_vec();
    for (kind, rights, number) in [(owner, 6u16, NO_NUMBER), (person, 4, uid), (group, 0, NO_NUMBER), (mask, 4, NO_NUMBER), (others, 0, NO_NUMBER)] {
        list.extend(kind.to_le_bytes());
        list.extend(rights.to_le_bytes());
        list.extend(number.to_le_bytes());
    }
    list
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    /// For the tests: whoever makes the file reads it.
    pub fn nobody_else(_: &File, _: u32) -> io::Result<()> {
        Ok(())
    }

    #[test]
    fn the_list_as_the_kernel_reads_it() {
        assert_eq!(
            access_list(1000),
            [
                2, 0, 0, 0, // version
                1, 0, 6, 0, 255, 255, 255, 255, // the owner
                2, 0, 4, 0, 232, 3, 0, 0, // 1000
                4, 0, 0, 0, 255, 255, 255, 255, // the group
                16, 0, 4, 0, 255, 255, 255, 255, // the most that the two above get
                32, 0, 0, 0, 255, 255, 255, 255, // everybody else
            ]
        );
    }

    /// The kernel takes it, where the build lets a test ask: part AN reads the
    /// file as other people.
    #[test]
    fn the_kernel_takes_the_list() {
        let path = std::env::temp_dir().join(format!("rouge-answers-list-{}", std::process::id()));
        let f = OpenOptions::new().write(true).create(true).truncate(true).mode(0o600).open(&path).unwrap();
        // SAFETY: no arguments, no failure.
        let done = open_to(&f, unsafe { libc::getuid() });
        let mode = f.metadata().unwrap().permissions().mode() & 0o777;
        fs::remove_file(&path).unwrap();
        match done {
            Ok(()) => assert_eq!(mode, 0o640),
            // A file system without access lists.
            Err(e) => assert_eq!(e.raw_os_error(), Some(libc::EOPNOTSUPP), "{e}"),
        }
    }
}
