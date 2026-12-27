//! Where an engine keeps its files: in the app's own cache, or in a folder of one run where the app has
//! none. Nobody but the person gets in, and two apps never share one.

use std::fs::{DirBuilder, Permissions, remove_dir_all, set_permissions};
use std::io;
use std::os::unix::fs::{DirBuilderExt, MetadataExt, PermissionsExt};
use std::path::Path;

/// For one run of an engine.
pub struct Folder {
    pub path: String,
    /// Made for this run, and removed when this is dropped.
    pub is_new: bool,
}

impl Drop for Folder {
    fn drop(&mut self) {
        if self.is_new {
            // The other side of the line removes it too: either may be gone by now.
            remove_dir_all(&self.path).ok();
        }
    }
}

/// `web` in the app's cache. None when that is not the person's own folder.
pub fn kept(cache: &Path) -> Option<String> {
    let path = cache.join("web");
    if let Err(e) = make(&path) {
        let at = path.symlink_metadata().ok()?;
        // SAFETY: a question about this process.
        let is_own = at.is_dir() && at.uid() == unsafe { libc::getuid() };
        if e.kind() != io::ErrorKind::AlreadyExists || !is_own {
            return None;
        }
        set_permissions(&path, Permissions::from_mode(0o700)).ok()?;
    }
    path.into_os_string().into_string().ok()
}

/// A new one, in the folder for files of the moment. Everybody may write there, so a name that is taken
/// is somebody's, and never used.
pub fn new() -> io::Result<Folder> {
    let stem = std::env::temp_dir().join(format!("kit-web-{}", std::process::id()));
    let stem = stem.to_str().ok_or(io::ErrorKind::InvalidInput)?;
    for n in 0..1000 {
        let path = format!("{stem}-{n}");
        match make(Path::new(&path)) {
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {}
            made => return made.map(|()| Folder { path, is_new: true }),
        }
    }
    Err(io::ErrorKind::AlreadyExists.into())
}

fn make(path: &Path) -> io::Result<()> {
    DirBuilder::new().mode(0o700).create(path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::symlink;

    #[test]
    fn two_apps_get_two_folders() {
        let root = new().unwrap();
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
        let (one, two) = (new().unwrap(), new().unwrap());
        assert_ne!(one.path, two.path);
        assert_eq!(mode(&one.path), 0o700);
        std::fs::write(format!("{}/file", one.path), "x").unwrap();
        let gone = one.path.clone();
        drop(one);
        assert!(!Path::new(&gone).exists() && Path::new(&two.path).exists());
    }

    #[test]
    fn a_place_that_is_somebody_elses_is_refused() {
        let root = new().unwrap();
        let cache = Path::new(&root.path);
        let elsewhere = cache.join("elsewhere");
        std::fs::create_dir(&elsewhere).unwrap();
        symlink(&elsewhere, cache.join("web")).unwrap();
        assert_eq!(kept(cache), None);
        std::fs::remove_file(cache.join("web")).unwrap();
        std::fs::write(cache.join("web"), "").unwrap();
        assert_eq!(kept(cache), None);
        assert_eq!(kept(&cache.join("not there")), None);
        // A folder of a run that was replaced by a link: the link goes, and nothing behind it.
        let run = new().unwrap();
        std::fs::remove_dir(&run.path).unwrap();
        symlink(&elsewhere, &run.path).unwrap();
        let link = run.path.clone();
        drop(run);
        assert!(elsewhere.exists() && Path::new(&link).symlink_metadata().is_err());
    }
}
