//! What Flatpak reads at an app's start: `<folder>/<user number>/<app id>`,
//! the grant file of one app of one person (os/docs/flatpak-ceiling.md), with
//! a line for each yes that Flatpak has to know. In memory only, and gone with
//! the service: it is written again at the person's next call.

use std::io::{self, Write};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};

const HEADER: &str = "rouge-flatpak-grant 1";

pub struct Grants {
    pub dir: PathBuf,
    /// `open_to`; another in the tests, whose sandbox knows one user only.
    pub open_to: fn(&Path, u32) -> io::Result<()>,
}

impl Grants {
    /// The person's folder, new and empty, that they alone can list.
    pub fn begin(&self, uid: u32) -> io::Result<()> {
        let folder = self.dir.join(uid.to_string());
        match std::fs::remove_dir_all(&folder) {
            Err(e) if e.kind() != io::ErrorKind::NotFound => return Err(e),
            _ => {}
        }
        std::fs::DirBuilder::new().mode(0o700).create(&folder)?;
        (self.open_to)(&folder, uid)
    }

    /// One app's file, whole at once, or none when there is no line.
    pub fn put(&self, uid: u32, app: &str, lines: &[&str]) -> io::Result<()> {
        let folder = self.dir.join(uid.to_string());
        let file = folder.join(app);
        if lines.is_empty() {
            return match std::fs::remove_file(&file) {
                Err(e) if e.kind() != io::ErrorKind::NotFound => Err(e),
                _ => Ok(()),
            };
        }
        // No app's id begins with a dot.
        let new = folder.join(".new");
        let mut f = std::fs::OpenOptions::new().write(true).create(true).truncate(true).mode(0o600).open(&new)?;
        f.write_all(format!("{HEADER}\n{}\n", lines.join("\n")).as_bytes())?;
        f.set_permissions(std::fs::Permissions::from_mode(0o644))?;
        std::fs::rename(&new, &file)
    }
}

/// Lets `uid` list the folder and open what is in it, and nobody else, by an
/// access list. The owner of a folder may set one, without any capability.
pub fn open_to(folder: &Path, uid: u32) -> io::Result<()> {
    const NOBODY: u32 = u32::MAX;
    // include/uapi/linux/posix_acl_xattr.h: version 2, then tag, rights and
    // number of each: the owner, the person, the group, the mask, the others.
    let mut list = 2u32.to_le_bytes().to_vec();
    for (tag, rights, id) in [(0x01u16, 7u16, NOBODY), (0x02, 5, uid), (0x04, 0, NOBODY), (0x10, 5, NOBODY), (0x20, 0, NOBODY)] {
        list.extend(tag.to_le_bytes());
        list.extend(rights.to_le_bytes());
        list.extend(id.to_le_bytes());
    }
    let path = std::ffi::CString::new(folder.as_os_str().as_bytes())?;
    // SAFETY: two C strings and a buffer of the length given.
    let r = unsafe { libc::setxattr(path.as_ptr(), c"system.posix_acl_access".as_ptr(), list.as_ptr().cast(), list.len(), 0) };
    if r == 0 { Ok(()) } else { Err(io::Error::last_os_error()) }
}

#[cfg(test)]
pub mod tests {
    use super::*;

    pub fn new(dir: PathBuf) -> Grants {
        std::fs::create_dir_all(&dir).unwrap();
        Grants { dir, open_to: |_, _| Ok(()) }
    }

    #[test]
    fn a_file_is_whole_or_absent() {
        let g = new(std::env::temp_dir().join(format!("rouge-answers-{}-grants", std::process::id())));
        g.begin(1000).unwrap();
        g.put(1000, "org.x.Y", &["filesystem ~/user", "device dri"]).unwrap();
        let file = g.dir.join("1000/org.x.Y");
        assert_eq!(std::fs::read_to_string(&file).unwrap(), "rouge-flatpak-grant 1\nfilesystem ~/user\ndevice dri\n");
        assert_eq!(file.metadata().unwrap().permissions().mode() & 0o777, 0o644);
        assert_eq!(std::fs::read_dir(g.dir.join("1000")).unwrap().count(), 1);
        g.put(1000, "org.x.Y", &[]).unwrap();
        g.put(1000, "org.x.Y", &[]).unwrap();
        assert!(!file.exists());
        // Begun again, it is empty.
        g.put(1000, "org.x.Y", &["device dri"]).unwrap();
        g.begin(1000).unwrap();
        assert!(!file.exists());
    }

    /// On this kernel, for the one user the build's sandbox knows. That
    /// another person is kept out is a test of the image.
    #[test]
    fn the_access_list_is_taken() {
        let d = std::env::temp_dir().join(format!("rouge-answers-{}-list", std::process::id()));
        std::fs::DirBuilder::new().mode(0o700).recursive(true).create(&d).unwrap();
        // SAFETY: getuid has no arguments and cannot fail.
        open_to(&d, unsafe { libc::getuid() }).unwrap();
        // The group's bits show the list's mask, and nobody but the owner may
        // write.
        assert_eq!(d.metadata().unwrap().permissions().mode() & 0o777, 0o750);
    }
}
