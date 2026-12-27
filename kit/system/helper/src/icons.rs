//! The file of an app's icon, for the apps family (docs/proposals/app-icons.md): found, and never
//! opened here. Who draws it has it decoded in a sandbox.
//!
//! An entry gives a name, looked for in the theme `hicolor`, the one that every app installs into,
//! or a path, taken only in an entry of the image's or of the person's own folder.
use std::collections::HashMap;
use std::fs::File;
use std::os::fd::AsRawFd;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};

use rustix::fs::{Mode, OFlags};

/// Where the icons of a folder's entries are.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sources {
    /// The themes' folders (`…/icons/hicolor`), the first to have a name giving it.
    pub themes: Vec<PathBuf>,
    pub takes_a_path: bool,
    /// Whether an app has no icon but one named by its id, as Flatpak has an app export them: the
    /// apps of an installation share a folder, and none may wear another's.
    pub are_by_id: bool,
}

/// Whether an icon's name is an app's own: its id, or its id and more (`org.example.App-symbolic`).
pub fn is_by_id(name: &str, id: &str) -> bool {
    name.strip_prefix(id).is_some_and(|rest| rest.is_empty() || rest.starts_with(['.', '-']))
}

/// A file as it is once every link to it is followed: Flatpak's icons are links, and who opens an
/// app's file follows none (packages/fs, `openRegularFile`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Icon {
    pub folder: String,
    pub file: String,
    /// Another when the file is, or what is in it: its number on the disk, its size, and the time of its
    /// last change, which no program sets, as it can the time of its contents.
    pub stamp: String,
}

/// The best file of each name in a theme.
#[derive(Default)]
pub struct Theme {
    files: HashMap<String, (u32, PathBuf, String)>,
}

impl Theme {
    /// A file seen in the folder `folder` of icons that are `side` pixels wide. The widest is the one,
    /// whether or not it can be used: an app with a broken drawing beside good pictures has no icon.
    pub fn put(&mut self, side: u32, folder: &Path, file: &str) {
        let Some(name) = file.strip_suffix(".svg").or_else(|| file.strip_suffix(".png")) else { return };
        if self.files.get(name).is_none_or(|(best, _, _)| side > *best) {
            self.files.insert(name.into(), (side, folder.into(), file.into()));
        }
    }

    /// The icon of this name, one that is there now.
    pub fn find(&self, name: &str) -> Option<Icon> {
        // Some write the file's ending, which the specification has none of.
        let name = name.strip_suffix(".svg").or_else(|| name.strip_suffix(".png")).unwrap_or(name);
        let (_, folder, file) = self.files.get(name)?;
        icon(&folder.join(file))
    }
}

/// How wide the icons of a theme's folder of this name are: a drawing is wider than any picture. None
/// for a folder that is not one of icons, or whose size nobody would draw.
pub fn side(folder: &str) -> Option<u32> {
    if folder == "scalable" {
        return Some(u32::MAX);
    }
    let (size, scale) = folder.split_once('@').unwrap_or((folder, "1"));
    let (width, height) = size.split_once('x')?;
    let (width, scale): (u32, u32) = (width.parse().ok().filter(|_| width == height)?, scale.parse().ok()?);
    width.checked_mul(scale).filter(|side| (1..=1024).contains(side))
}

/// The icon at a path that an entry gives.
pub fn at(path: &str) -> Option<Icon> {
    let is_drawing = path.starts_with('/') && (path.ends_with(".svg") || path.ends_with(".png"));
    if is_drawing { icon(Path::new(path)) } else { None }
}

fn icon(path: &Path) -> Option<Icon> {
    // With `PATH` nothing is opened, so a pipe or a device is only looked at.
    let place = File::from(rustix::fs::open(path, OFlags::PATH | OFlags::CLOEXEC, Mode::empty()).ok()?);
    let facts = place.metadata().ok().filter(|f| f.is_file())?;
    let real = std::fs::read_link(format!("/proc/self/fd/{}", place.as_raw_fd())).ok()?;
    let stamp = format!("{:x}-{:x}-{:x}.{:x}", facts.ino(), facts.size(), facts.ctime(), facts.ctime_nsec());
    Some(Icon { folder: real.parent()?.to_str()?.into(), file: real.file_name()?.to_str()?.into(), stamp })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_size_of_a_themes_folder() {
        assert_eq!(["scalable", "512x512@2", "48x48", "1x1"].map(side), [Some(u32::MAX), Some(1024), Some(48), Some(1)]);
        for no in ["", "symbolic", "x", "48", "48x32", "0x0", "48x48@0", "48x48@x", "1024x1024@2", "4294967295x4294967295@2", "-48x-48", "index.theme"] {
            assert_eq!(side(no), None, "{no}");
        }
    }

    #[test]
    fn a_name_gives_its_best_file() {
        let here = Path::new(env!("CARGO_MANIFEST_DIR"));
        let mut theme = Theme::default();
        for (side, file) in [(48, "a.png"), (512, "a.png"), (64, "a.png"), (512, "b.png"), (u32::MAX, "b.svg"), (512, "c.xpm"), (512, "d")] {
            theme.put(side, &here.join(side.to_string()), file);
        }
        let best = |name: &str| theme.files.get(name).map(|(side, _, file)| (*side, file.as_str()));
        assert_eq!((best("a"), best("b"), best("c"), best("d")), (Some((512, "a.png")), Some((u32::MAX, "b.svg")), None, None));
        assert_eq!(theme.find("a"), None, "it is not there");
    }

    #[test]
    fn a_drawing_that_is_there_is_found_and_is_another_once_written_over() {
        let folder = std::env::temp_dir().join(format!("kit-icons-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).unwrap();
        let folder = folder.canonicalize().unwrap();
        let file = folder.join("a.svg");
        std::fs::write(&file, "1").unwrap();
        std::os::unix::fs::symlink(&file, folder.join("link.svg")).unwrap();
        let mut theme = Theme::default();
        for name in ["a.svg", "link.svg"] {
            theme.put(u32::MAX, &folder, name);
        }
        let found = theme.find("a").expect("it is there");
        assert_eq!((found.folder.as_str(), found.file.as_str()), (folder.to_str().unwrap(), "a.svg"));
        for same in [theme.find("a.svg"), theme.find("link"), at(file.to_str().unwrap())] {
            assert_eq!(same.as_ref(), Some(&found));
        }
        // With the size and the time of its contents that it had.
        let time = std::fs::metadata(&file).unwrap().modified().unwrap();
        std::thread::sleep(std::time::Duration::from_millis(20));
        std::fs::write(&file, "2").unwrap();
        File::options().write(true).open(&file).unwrap().set_modified(time).unwrap();
        let after = theme.find("a").expect("it is there");
        assert_eq!((&after.folder, &after.file), (&found.folder, &found.file));
        assert_ne!(after.stamp, found.stamp);
        std::fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn an_apps_own_names() {
        for (name, is_own) in [("org.a.App", true), ("org.a.App.Files", true), ("org.a.App-2", true), ("org.a.Apple", false), ("org.a", false), ("", false)] {
            assert_eq!(is_by_id(name, "org.a.App"), is_own, "{name}");
        }
    }

    #[test]
    fn a_path_is_a_drawing_that_is_there() {
        let here = env!("CARGO_MANIFEST_DIR");
        for no in ["Cargo.toml".to_string(), format!("{here}/Cargo.toml"), format!("{here}/none.svg"), "/".into(), "..".into(), "icon.svg".into()] {
            assert_eq!(at(&no), None, "{no}");
        }
    }
}
