//! The app's own folders, ~/apps/<id>/{data,cache} (D513, T757), for what the framework itself keeps of
//! an app. The app's code has the same from `appFolders()` (packages/system/src/appFolders.ts), which
//! says why a folder counts only if its place says whose it is: the two are one rule, and change together.

use std::path::{Component, Path, PathBuf};

/// The `data` folder of the app `id`, as the system names it in the environment. None where the system
/// gives the app none: nothing is then kept for it.
#[cfg(unix)]
pub fn data(id: &str) -> Option<PathBuf> {
    // SAFETY: it reads the process's own user, and cannot fail.
    let person = unsafe { libc::getuid() };
    own(id, "data", &std::env::var_os("XDG_DATA_HOME").map(PathBuf::from)?, person)
}

/// Its `cache` folder, for what can be made again: in no history and no backup.
#[cfg(unix)]
pub fn cache(id: &str) -> Option<PathBuf> {
    let person = unsafe { libc::getuid() };
    own(id, "cache", &std::env::var_os("XDG_CACHE_HOME").map(PathBuf::from)?, person)
}

/// `path`, if it is that app's folder of that name: there, no link, and the person's own.
#[cfg(unix)]
fn own(id: &str, name: &str, path: &Path, person: u32) -> Option<PathBuf> {
    use std::os::unix::fs::MetadataExt;
    // In its plain form only: with a slash at its end, a link would be followed.
    let is_plain = path.is_absolute()
        && path.components().all(|c| matches!(c, Component::RootDir | Component::Normal(_)))
        && path.components().collect::<PathBuf>().as_os_str() == path.as_os_str();
    let parent = path.parent()?;
    if id.is_empty() || !is_plain || path.file_name()? != name || parent.file_name()? != id {
        return None;
    }
    let is_own = |folder: &Path| folder.symlink_metadata().is_ok_and(|at| at.is_dir() && at.uid() == person);
    (is_own(parent) && is_own(path)).then(|| path.to_owned())
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::os::unix::fs::{MetadataExt, symlink};

    const ID: &str = "org.example.Notes";

    #[test]
    fn a_folder_counts_if_its_place_says_whose_it_is() {
        let root = std::env::temp_dir().join(format!("kit-app-data-{}", std::process::id()));
        let app = root.join(ID);
        std::fs::create_dir_all(app.join("data")).unwrap();
        let person = root.metadata().unwrap().uid();
        let data = app.join("data");
        let of = |path: &Path| own(ID, "data", path, person);
        assert_eq!(of(&data), Some(data.clone()));
        // Another app's, the person's own for every program, one that is not there.
        assert_eq!(own("org.example.Photos", "data", &data, person), None);
        assert_eq!(of(&root), None);
        assert_eq!(of(&app.join("cache")), None);
        assert_eq!(own("", "data", &data, person), None);
        // Somebody else's.
        assert_eq!(own(ID, "data", &data, person + 1), None);
        // Not in its plain form.
        for path in [format!("{}/", data.display()), format!("{}/../{ID}/data", app.display()), format!("{}//data", app.display()), format!("{ID}/data")] {
            assert_eq!(of(Path::new(&path)), None, "{path}");
        }
        // A link in its place, of the folder or of the app's own.
        std::fs::remove_dir(&data).unwrap();
        std::fs::create_dir(root.join("elsewhere")).unwrap();
        symlink(root.join("elsewhere"), &data).unwrap();
        assert_eq!(of(&data), None);
        std::fs::remove_dir_all(&root).unwrap();
    }
}
