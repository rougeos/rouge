//! Where an engine keeps its files: in the app's own cache, or in a folder of one run where the app has
//! none. Nobody but the person gets in, and two apps never share one.

use std::collections::hash_map::RandomState;
use std::ffi::{CStr, CString};
use std::fs::{DirBuilder, OpenOptions, Permissions};
use std::hash::{BuildHasher, Hasher};
use std::io;
use std::os::fd::RawFd;
use std::os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt, PermissionsExt};
use std::path::Path;
use std::thread::Builder;

/// How many folders deep a folder of one run is removed. The engine writes there what it likes, and what is
/// deeper stays.
const DEEP: usize = 64;

/// For one run of an engine.
pub struct Folder {
    pub path: String,
    /// Made for this run, and removed when this is dropped: by a thread that nobody waits for, as there may be
    /// much in it, and no other run gets its name.
    pub is_new: bool,
}

impl Folder {
    /// Removes it before this returns, if it was made for this run: for the engine's side, whose program ends then.
    pub fn remove(mut self) {
        if let Some(path) = self.path_to_remove() {
            remove(path);
        }
    }

    /// Once.
    fn path_to_remove(&mut self) -> Option<CString> {
        std::mem::take(&mut self.is_new).then(|| CString::new(self.path.as_str()).ok()).flatten()
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        // The other side of the line removes it too: either may be gone by now.
        if let Some(path) = self.path_to_remove() {
            Builder::new().name("kit-web-removes".into()).spawn(move || remove(path)).ok();
        }
    }
}

/// Removes a folder with what is in it. Never through a link: a name is looked up in the folder that was opened,
/// and a link goes by itself.
fn remove(path: CString) {
    // SAFETY: a name that ends in zero and lives through the call, and the descriptor of a folder that is open, or
    // none for the path itself.
    let unlink = |at: RawFd, name: &CStr, how| unsafe { libc::unlinkat(at, name.as_ptr(), how) } == 0;
    // The folders from the first one to the one that is being emptied.
    let mut way: Vec<Listed> = vec![];
    let mut next = Some(path);
    loop {
        let at = |way: &[Listed]| way.last().map_or(libc::AT_FDCWD, Listed::number);
        if let Some(name) = next {
            if !unlink(at(&way), &name, 0) && way.len() < DEEP {
                way.extend(Listed::open(at(&way), name));
            }
        } else if let Some(empty) = way.pop() {
            unlink(at(&way), &empty.name, libc::AT_REMOVEDIR);
        }
        let Some(here) = way.last_mut() else { return };
        next = here.next();
    }
}

/// A folder that is open, and what is in it, one name after the other.
struct Listed {
    name: CString,
    listing: *mut libc::DIR,
}

impl Listed {
    /// None for what is no folder.
    fn open(at: RawFd, name: CString) -> Option<Listed> {
        // SAFETY: a name that ends in zero; the descriptor is the listing's from then on, or closed.
        unsafe {
            let folder = libc::openat(at, name.as_ptr(), libc::O_RDONLY | libc::O_DIRECTORY | libc::O_NOFOLLOW | libc::O_CLOEXEC);
            if folder < 0 {
                return None;
            }
            let listing = libc::fdopendir(folder);
            if listing.is_null() {
                libc::close(folder);
                return None;
            }
            Some(Listed { name, listing })
        }
    }

    fn number(&self) -> RawFd {
        // SAFETY: an open listing.
        unsafe { libc::dirfd(self.listing) }
    }

    fn next(&mut self) -> Option<CString> {
        loop {
            // SAFETY: an open listing, which one thread reads. The name is copied before the next call.
            let name = unsafe {
                let entry = libc::readdir(self.listing);
                if entry.is_null() {
                    return None;
                }
                CStr::from_ptr((*entry).d_name.as_ptr())
            };
            if name != c"." && name != c".." {
                return Some(name.into());
            }
        }
    }
}

impl Drop for Listed {
    fn drop(&mut self) {
        // SAFETY: open until now, and nothing uses it any more.
        unsafe { libc::closedir(self.listing) };
    }
}

/// `web` in the app's cache. None when that is not the person's own folder.
pub fn kept(cache: &Path) -> Option<String> {
    let path = cache.join("web");
    make(&path).or_else(|e| if e.kind() == io::ErrorKind::AlreadyExists { Ok(()) } else { Err(e) }).ok()?;
    // What was opened is judged and closed to others, as its name may lead elsewhere a moment later.
    let folder = OpenOptions::new().read(true).custom_flags(libc::O_DIRECTORY | libc::O_NOFOLLOW).open(&path).ok()?;
    // SAFETY: a question about this process.
    if folder.metadata().ok()?.uid() != unsafe { libc::getuid() } {
        return None;
    }
    folder.set_permissions(Permissions::from_mode(0o700)).ok()?;
    path.into_os_string().into_string().ok()
}

/// A new one in `moment`, the folder for files of the moment. Everybody may write there, so one that is there
/// already is somebody's, and never used. No name comes twice: of two that remove a folder, the later one
/// would take the next run's.
pub fn new(moment: &Path) -> io::Result<Folder> {
    let chance = RandomState::new().build_hasher().finish();
    let path = moment.join(format!("kit-web-{}-{chance:016x}", std::process::id()));
    let folder = path.to_str().ok_or(io::ErrorKind::InvalidInput)?;
    make(&path)?;
    Ok(Folder { path: folder.into(), is_new: true })
}

fn make(path: &Path) -> io::Result<()> {
    DirBuilder::new().mode(0o700).create(path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::line::message::tests::alone;
    use std::fs::set_permissions;
    use std::os::unix::fs::symlink;

    fn of_a_run() -> Folder {
        new(&std::env::temp_dir()).unwrap()
    }

    /// Removed by a thread of its own.
    fn goes(path: &str) {
        let start = std::time::Instant::now();
        while Path::new(path).exists() {
            assert!(start.elapsed().as_secs() < 20, "{path} is still there");
            std::thread::yield_now();
        }
    }

    #[test]
    fn two_apps_get_two_folders() {
        let root = of_a_run();
        let of = |app: &str| {
            let cache = Path::new(&root.path).join(app).join("cache");
            std::fs::create_dir_all(&cache).unwrap();
            kept(&cache).unwrap()
        };
        let mode = |path: &str| Path::new(path).metadata().unwrap().mode() & 0o777;
        let (a, b) = (of("org.example.Notes"), of("org.example.Photos"));
        assert_ne!(a, b);
        assert_eq!(mode(&a), 0o700);
        // The same one the next time, closed again if it was opened to others.
        set_permissions(&a, Permissions::from_mode(0o755)).unwrap();
        assert_eq!((of("org.example.Notes"), mode(&a)), (a.clone(), 0o700));

        // Where an app has none: one for each run, gone with it.
        let (one, two) = (of_a_run(), of_a_run());
        assert_ne!(one.path, two.path);
        assert_eq!(mode(&one.path), 0o700);
        std::fs::write(format!("{}/file", one.path), "x").unwrap();
        let gone = one.path.clone();
        drop(one);
        goes(&gone);
        assert!(Path::new(&two.path).exists());
        assert_ne!(of_a_run().path, gone, "a name that was used");
    }

    #[test]
    fn a_place_that_is_somebody_elses_is_refused() {
        let root = of_a_run();
        let cache = Path::new(&root.path);
        let elsewhere = cache.join("elsewhere");
        std::fs::create_dir(&elsewhere).unwrap();
        set_permissions(&elsewhere, Permissions::from_mode(0o755)).unwrap();
        symlink(&elsewhere, cache.join("web")).unwrap();
        assert_eq!(kept(cache), None);
        assert_eq!(elsewhere.metadata().unwrap().mode() & 0o777, 0o755, "nor touched");
        std::fs::remove_file(cache.join("web")).unwrap();
        std::fs::write(cache.join("web"), "").unwrap();
        assert_eq!(kept(cache), None);
        assert_eq!(kept(&cache.join("not there")), None);
        // A folder of a run that was replaced by a link: the link goes, and nothing behind it.
        std::fs::write(elsewhere.join("file"), "").unwrap();
        let run = of_a_run();
        std::fs::remove_dir(&run.path).unwrap();
        symlink(&elsewhere, &run.path).unwrap();
        let link = run.path.clone();
        run.remove();
        assert!(elsewhere.join("file").exists() && Path::new(&link).symlink_metadata().is_err());
    }

    /// Nor behind one that stays, in a folder that nothing can be taken out of.
    #[test]
    fn a_link_that_cannot_be_removed_is_not_followed() {
        alone("folder::tests::a_person_with_a_folder_that_is_shut");
    }

    /// In a process of its own, as it gives up its rights: an administrator can take a name out of any folder.
    #[test]
    #[ignore = "started by a_link_that_cannot_be_removed_is_not_followed"]
    fn a_person_with_a_folder_that_is_shut() {
        // SAFETY: a question, and a change of this process alone.
        assert!(unsafe { libc::geteuid() != 0 || libc::setuid(65_534) == 0 });
        let (elsewhere, run) = (of_a_run(), of_a_run());
        let file = Path::new(&elsewhere.path).join("file");
        std::fs::write(&file, "").unwrap();
        let shut = Path::new(&run.path).join("shut");
        std::fs::create_dir(&shut).unwrap();
        symlink(&elsewhere.path, shut.join("link")).unwrap();
        set_permissions(&shut, Permissions::from_mode(0o500)).unwrap();
        run.remove();
        assert!(shut.join("link").symlink_metadata().is_ok() && file.exists());
        set_permissions(&shut, Permissions::from_mode(0o700)).unwrap();
        std::fs::remove_dir_all(shut.parent().unwrap()).unwrap();
        elsewhere.remove();
    }

    /// The engine may have put anything there.
    #[test]
    fn what_is_in_a_folder_of_one_run_holds_nobody_up() {
        let run = of_a_run();
        let path = run.path.clone();
        for n in 0..30_000 {
            std::fs::write(format!("{path}/{n}"), "").unwrap();
        }
        drop(run);
        assert!(Path::new(&path).exists(), "it was waited for");
        goes(&path);

        // Folder in folder: the first is the one of the run.
        let run = of_a_run();
        let path = run.path.clone();
        let at = |deep: usize| format!("{path}{}", "/d".repeat(deep - 1));
        std::fs::create_dir_all(at(DEEP + 10)).unwrap();
        for deep in 1..=DEEP + 10 {
            std::fs::write(at(deep) + "/file", "").unwrap();
        }
        run.remove();
        let is_left = |deep: usize| Path::new(&(at(deep) + "/file")).exists();
        assert!((1..=DEEP).all(|deep| !is_left(deep)) && (DEEP + 1..=DEEP + 10).all(is_left));
        std::fs::remove_dir_all(&path).unwrap();
    }
}
