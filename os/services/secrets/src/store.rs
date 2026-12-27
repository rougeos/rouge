//! One file of 64 bytes for each app, `~/apps/<id>/secret`, beside the app's data: it is deleted,
//! restored and renamed with the folder. The app itself does not see it (Flatpak mounts only the
//! folders under `~/apps/<id>/`).
//!
//! The file is made once and then only read. It is written without a name, synced, and only then
//! given its name, so the name never holds part of a secret, and nothing is left over when that
//! fails. A name that is there is never replaced: a new secret would make the app's own saved
//! sign-ins unreadable.

use std::os::fd::{AsRawFd, OwnedFd};
use std::path::Path;

use rustix::fs::{AtFlags, CWD, FileType, Mode, OFlags};
use rustix::io::Errno;
use rustix::rand::GetRandomFlags;

/// libsecret takes exactly this many from the portal.
pub const LENGTH: usize = 64;
const NAME: &str = "secret";
/// The one refusal that does not mend by itself.
pub const DAMAGED: &str = "the secret is damaged; it is left as it is";

/// A Flatpak app's id: a well-known D-Bus name. So it holds no `/` and starts with no dot.
pub fn is_app_id(id: &str) -> bool {
    let element = |part: &str| {
        let mut bytes = part.bytes();
        bytes.next().is_some_and(|first| first.is_ascii_alphabetic() || first == b'_' || first == b'-')
            && bytes.all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
    };
    id.len() <= 255 && id.contains('.') && id.split('.').all(element)
}

/// The secret of APP, whose folder is in APPS. The folder is never made here and no link is
/// followed.
pub fn secret(apps: &Path, app: &str) -> Result<[u8; LENGTH], &'static str> {
    if !is_app_id(app) {
        return Err("not an app id");
    }
    let folder = OFlags::RDONLY | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC;
    let apps = rustix::fs::open(apps, folder, Mode::empty()).map_err(|_| "there is no folder of apps")?;
    let app = rustix::fs::openat(&apps, app, folder, Mode::empty()).map_err(|_| "the app has no folder")?;
    let mine = rustix::process::geteuid().as_raw();
    if rustix::fs::fstat(&app).map_err(|_| "the app's folder cannot be read")?.st_uid != mine {
        return Err("the app's folder is another account's");
    }
    if let Some(secret) = read(&app)? {
        return Ok(secret);
    }
    make(&app)
}

/// The secret that is there, or None when there is none.
fn read(folder: &OwnedFd) -> Result<Option<[u8; LENGTH]>, &'static str> {
    // NONBLOCK: a pipe by this name must not hold the program.
    let flags = OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::NOCTTY | OFlags::CLOEXEC;
    let file = match rustix::fs::openat(folder, NAME, flags, Mode::empty()) {
        Ok(file) => file,
        Err(Errno::NOENT) => return Ok(None),
        Err(_) => return Err("the secret cannot be opened"),
    };
    let stat = rustix::fs::fstat(&file).map_err(|_| "the secret cannot be read")?;
    if FileType::from_raw_mode(stat.st_mode) != FileType::RegularFile
        || stat.st_uid != rustix::process::geteuid().as_raw()
        || usize::try_from(stat.st_size) != Ok(LENGTH)
    {
        return Err(DAMAGED);
    }
    let mut secret = [0; LENGTH];
    let mut rest: &mut [u8] = &mut secret;
    while !rest.is_empty() {
        match rustix::io::read(&file, &mut *rest) {
            Ok(0) | Err(_) => return Err("the secret cannot be read"),
            Ok(n) => rest = rest.get_mut(n..).ok_or("the secret cannot be read")?,
        }
    }
    // Who made it may have ended before it was on the disk.
    keep(&file, folder)?;
    Ok(Some(secret))
}

/// The file and its name put on the disk: no app may get what a power cut could take. For a file
/// that has long been there, nothing is written.
fn keep(file: &OwnedFd, folder: &OwnedFd) -> Result<(), &'static str> {
    rustix::fs::fsync(file).and_then(|()| rustix::fs::fsync(folder)).map_err(|_| "the secret cannot be kept")
}

fn make(folder: &OwnedFd) -> Result<[u8; LENGTH], &'static str> {
    let mut secret = [0; LENGTH];
    // Up to 256 bytes come whole.
    if rustix::rand::getrandom(&mut secret, GetRandomFlags::empty()) != Ok(LENGTH) {
        return Err("there are no random bytes");
    }
    let flags = OFlags::WRONLY | OFlags::TMPFILE | OFlags::CLOEXEC;
    let file = rustix::fs::openat(folder, ".", flags, Mode::RUSR | Mode::WUSR).map_err(|_| "the secret cannot be made")?;
    let mut rest: &[u8] = &secret;
    while !rest.is_empty() {
        let n = rustix::io::write(&file, rest).map_err(|_| "the secret cannot be written")?;
        rest = rest.get(n..).filter(|_| n > 0).ok_or("the secret cannot be written")?;
    }
    rustix::fs::fsync(&file).map_err(|_| "the secret cannot be written")?;
    let unnamed = format!("/proc/self/fd/{}", file.as_raw_fd());
    match rustix::fs::linkat(CWD, unnamed, folder, NAME, AtFlags::SYMLINK_FOLLOW) {
        Ok(()) => {
            // Again, under its name: btrfs does not promise that a file synced without one is
            // whole under the name given to it later.
            keep(&file, folder)?;
            Ok(secret)
        }
        // Made by another in the meantime: theirs is the secret.
        Err(Errno::EXIST) => read(folder)?.ok_or("the secret cannot be read"),
        Err(_) => Err("the secret cannot be kept"),
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::os::unix::fs::{PermissionsExt, symlink};
    use std::path::PathBuf;

    use super::*;

    const APP: &str = "org.example.App";

    struct Apps(PathBuf);

    impl Apps {
        fn new(name: &str) -> Apps {
            let path = std::env::temp_dir().join(format!("rouge-secrets-{}-{name}", std::process::id()));
            let _ = fs::remove_dir_all(&path);
            fs::create_dir_all(path.join(APP)).unwrap();
            Apps(path)
        }

        fn file(&self) -> PathBuf {
            self.0.join(APP).join(NAME)
        }
    }

    impl Drop for Apps {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn names(folder: &Path) -> Vec<String> {
        fs::read_dir(folder).unwrap().map(|entry| entry.unwrap().file_name().into_string().unwrap()).collect()
    }

    #[test]
    fn an_app_gets_the_same_bytes_every_time_and_another_app_others() {
        let apps = Apps::new("same");
        let first = secret(&apps.0, APP).unwrap();
        assert_eq!(secret(&apps.0, APP), Ok(first));
        assert_eq!(fs::read(apps.file()).unwrap(), first);
        assert_eq!(fs::metadata(apps.file()).unwrap().permissions().mode() & 0o7777, 0o600);
        assert_eq!(names(&apps.0.join(APP)), [NAME]);
        fs::create_dir(apps.0.join("org.example.Other")).unwrap();
        assert_ne!(secret(&apps.0, "org.example.Other"), Ok(first));
    }

    #[test]
    fn many_first_requests_at_once_get_one_secret() {
        let apps = Apps::new("race");
        let got: Vec<_> = std::thread::scope(|scope| {
            let threads: Vec<_> = (0..16).map(|_| scope.spawn(|| secret(&apps.0, APP).unwrap())).collect();
            threads.into_iter().map(|thread| thread.join().unwrap()).collect()
        });
        assert!(got.iter().all(|secret| *secret == got[0]), "{got:?}");
        assert_eq!(names(&apps.0.join(APP)), [NAME]);
    }

    #[test]
    fn ids_that_are_no_app_id_are_refused_and_nothing_is_made() {
        let apps = Apps::new("ids");
        let long = format!("a.{}", "b".repeat(255));
        for id in ["", "App", ".org.example", "org..example", "org.example.", "../x", "a/b.c", "org.1example", "org.ex ample", &long] {
            assert!(!is_app_id(id), "{id:?}");
            assert_eq!(secret(&apps.0, id), Err("not an app id"), "{id:?}");
        }
        for id in [APP, "a.b", "org.example._1.App-Devel"] {
            assert!(is_app_id(id), "{id:?}");
        }
    }

    #[test]
    fn an_app_without_a_real_folder_gets_nothing() {
        let apps = Apps::new("folder");
        assert_eq!(secret(&apps.0, "org.example.Missing"), Err("the app has no folder"));
        assert!(!apps.0.join("org.example.Missing").exists());
        symlink(apps.0.join(APP), apps.0.join("org.example.Link")).unwrap();
        assert_eq!(secret(&apps.0, "org.example.Link"), Err("the app has no folder"));
        fs::write(apps.0.join("org.example.File"), "").unwrap();
        assert_eq!(secret(&apps.0, "org.example.File"), Err("the app has no folder"));
        let linked = apps.0.join("linked");
        symlink(&apps.0, &linked).unwrap();
        assert_eq!(secret(&linked, APP), Err("there is no folder of apps"));
        assert!(!apps.file().exists());
    }

    #[test]
    fn a_damaged_secret_is_refused_and_left_as_it_is() {
        let apps = Apps::new("damaged");
        for length in [0, LENGTH - 1, LENGTH + 1] {
            fs::write(apps.file(), vec![7; length]).unwrap();
            assert!(secret(&apps.0, APP).is_err(), "{length}");
            assert_eq!(fs::read(apps.file()).unwrap(), vec![7; length]);
        }
        fs::remove_file(apps.file()).unwrap();
        let elsewhere = apps.0.join("elsewhere");
        fs::write(&elsewhere, [7; LENGTH]).unwrap();
        symlink(&elsewhere, apps.file()).unwrap();
        assert!(secret(&apps.0, APP).is_err());
        fs::remove_file(apps.file()).unwrap();
        rustix::fs::mkfifoat(CWD, apps.file(), Mode::RUSR | Mode::WUSR).unwrap();
        assert!(secret(&apps.0, APP).is_err());
    }

    #[test]
    fn a_folder_that_takes_no_file_is_a_refusal_with_nothing_left() {
        if rustix::process::geteuid().is_root() {
            return;
        }
        let apps = Apps::new("readonly");
        let folder = apps.0.join(APP);
        fs::set_permissions(&folder, fs::Permissions::from_mode(0o500)).unwrap();
        assert_eq!(secret(&apps.0, APP), Err("the secret cannot be made"));
        assert!(names(&folder).is_empty());
        fs::set_permissions(&folder, fs::Permissions::from_mode(0o700)).unwrap();
        assert!(secret(&apps.0, APP).is_ok());
    }
}
