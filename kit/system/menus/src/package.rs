//! Where the declared menus of the app of a running window are (declared.rs): in its package, else in our image. A file
//! is opened inside the app's own files only, and its kind and size are looked at before it is read.
use std::fs::File;
use std::io::Read;
use std::os::fd::AsRawFd;
use std::path::Path;

use rustix::fs::{FileType, Mode, OFlags, ResolveFlags, fstat, open, openat2};
use rustix::io::Errno;

use crate::declared::{self, ENTRY_TOO_LARGE, ENTRY_UNREADABLE, Entry, MOST_BYTES, MOST_ENTRY_BYTES, Menus, TOO_LARGE};

/// The file's place in a package, under its files (`/app` inside).
pub const PACKAGE_FILE: &str = "share/desktop-menus/menus.json";
/// The image's folder of files for apps that we do not package, one `<app id>.json` each.
pub const IMAGE_FOLDER: &str = "/usr/share/rouge/menus";

/// What a running app has declared, with its desktop entry.
pub struct Declared {
    pub menus: Menus,
    pub entry: Option<Entry>,
}

/// The declared menus of `app`, whose build's files are at `files`, where that is known: the package's file wins over
/// the one in `image`. None for an app with no file; for one whose file is left out, the name of the file that says why
/// and the rule. A package's file needs the app's desktop entry, or its menus could take the app's name.
pub fn find(app: &str, files: Option<&Path>, image: &Path) -> Result<Option<Declared>, (String, &'static str)> {
    let name = format!("{app}.json");
    let in_image = || image.join(&name).display().to_string();
    let package = match files {
        Some(files) => beneath(files, PACKAGE_FILE, MOST_BYTES).map_err(|rule| (PACKAGE_FILE.to_string(), rule))?,
        None => None,
    };
    let (bytes, is_package) = match package {
        Some(bytes) => (bytes, true),
        None => match beneath(image, &name, MOST_BYTES).map_err(|rule| (in_image(), rule))? {
            Some(bytes) => (bytes, false),
            None => return Ok(None),
        },
    };
    // The entry that Flatpak exported for that build, beside its files.
    let exported = format!("export/share/applications/{app}.desktop");
    let entry = match files.and_then(Path::parent) {
        Some(build) => beneath(build, &exported, MOST_ENTRY_BYTES).map_err(|rule| if rule == TOO_LARGE { ENTRY_TOO_LARGE } else { rule }),
        None => Ok(None),
    };
    let entry = entry.and_then(|bytes| bytes.map(|bytes| Entry::read(&bytes).ok_or(ENTRY_UNREADABLE)).transpose());
    let entry = match entry {
        Ok(None) if is_package => return Err((exported, ENTRY_UNREADABLE)),
        Err(rule) if is_package => return Err((exported, rule)),
        entry => entry.ok().flatten(),
    };
    let menus = declared::check(&bytes, entry.as_ref(), false)
        .map_err(|broken| (if is_package { PACKAGE_FILE.to_string() } else { in_image() }, broken[0].rule))?;
    Ok(Some(Declared { menus, entry }))
}

/// The bytes of the plain file at `path` under `root`; none if there is nothing there. No link leads out of `root`.
fn beneath(root: &Path, path: &str, most: u64) -> Result<Option<Vec<u8>>, &'static str> {
    const UNREADABLE: &str = "the file cannot be read";
    let flags = OFlags::PATH | OFlags::CLOEXEC;
    let is_absent = |why: Errno| why == Errno::NOENT || why == Errno::NOTDIR;
    let dir = match open(root, flags | OFlags::DIRECTORY, Mode::empty()) {
        Ok(dir) => dir,
        Err(why) if is_absent(why) => return Ok(None),
        Err(_) => return Err(UNREADABLE),
    };
    let found = match openat2(&dir, path, flags, Mode::empty(), ResolveFlags::BENEATH | ResolveFlags::NO_MAGICLINKS) {
        Ok(found) => found,
        Err(why) if is_absent(why) => return Ok(None),
        Err(Errno::XDEV) => return Err("a link leads out of the app's files"),
        Err(_) => return Err(UNREADABLE),
    };
    // (Looked at before it is opened: a pipe or a device is never opened.)
    let is = fstat(&found).map_err(|_| UNREADABLE)?;
    if FileType::from_raw_mode(is.st_mode) != FileType::RegularFile {
        return Err("it is not a plain file");
    }
    if is.st_size as u64 > most {
        return Err(TOO_LARGE);
    }
    let same = format!("/proc/self/fd/{}", found.as_raw_fd());
    let file = open(same, OFlags::RDONLY | OFlags::NONBLOCK | OFlags::NOCTTY | OFlags::CLOEXEC, Mode::empty()).map_err(|_| UNREADABLE)?;
    let mut bytes = Vec::new();
    File::from(file).take(most + 1).read_to_end(&mut bytes).map_err(|_| UNREADABLE)?;
    Ok(Some(bytes))
}

#[cfg(test)]
mod tests {
    use std::os::unix::fs::symlink;
    use std::path::PathBuf;

    use super::*;

    const APP: &str = "org.example.Boxed";
    const GOOD: &str = r#"{"version":1,"menus":[{"title":{"en":"File"},"items":[{"title":{"en":"A"},"shortcut":["F1"]}]}]}"#;

    /// A build's folder (`files`, `export`) and an image's, made anew.
    struct Folders(PathBuf);

    impl Folders {
        fn new(name: &str) -> Folders {
            let root = std::env::temp_dir().join(format!("rouge-menus-{}-{name}", std::process::id()));
            let _ = std::fs::remove_dir_all(&root);
            std::fs::create_dir_all(root.join("build/files").join(PACKAGE_FILE).parent().unwrap()).unwrap();
            std::fs::create_dir_all(root.join("image")).unwrap();
            std::fs::create_dir_all(root.join("build/export/share/applications")).unwrap();
            let folders = Folders(root);
            std::fs::write(folders.entry(), "[Desktop Entry]\nName=Boxed\n").unwrap();
            folders
        }

        fn package(&self) -> PathBuf {
            self.0.join("build/files").join(PACKAGE_FILE)
        }

        fn entry(&self) -> PathBuf {
            self.0.join(format!("build/export/share/applications/{APP}.desktop"))
        }

        fn image(&self) -> PathBuf {
            self.0.join("image").join(format!("{APP}.json"))
        }

        fn named(&self) -> Result<Option<Declared>, (String, &'static str)> {
            find(APP, Some(&self.0.join("build/files")), &self.0.join("image"))
        }

        /// The first title, or the rule.
        fn find(&self) -> Result<Option<String>, &'static str> {
            let found = self.named().map_err(|(_, rule)| rule)?;
            Ok(found.map(|found| found.menus.rows(&[], found.entry.as_ref())[0]["title"].as_str().unwrap().to_string()))
        }
    }

    impl Drop for Folders {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn the_package_then_the_image() {
        let at = Folders::new("order");
        assert_eq!(at.find(), Ok(None));
        std::fs::write(at.image(), GOOD.replace("File", "Image")).unwrap();
        assert_eq!(at.find(), Ok(Some("Image".into())));
        std::fs::write(at.package(), GOOD).unwrap();
        assert_eq!(at.find(), Ok(Some("File".into())));
        // Changed, then broken, then gone while the app runs: what is there at the next look.
        std::fs::write(at.package(), GOOD.replace("File", "Edit")).unwrap();
        assert_eq!(at.find(), Ok(Some("Edit".into())));
        std::fs::write(at.package(), "{").unwrap();
        assert_eq!(at.find(), Err("the file is not JSON in UTF-8"));
        assert_eq!(at.named().err().unwrap().0, PACKAGE_FILE);
        std::fs::remove_file(at.package()).unwrap();
        assert_eq!(at.find(), Ok(Some("Image".into())));
        std::fs::remove_dir_all(at.0.join("build")).unwrap();
        assert_eq!(at.find(), Ok(Some("Image".into())));
        std::fs::write(at.image(), "{").unwrap();
        assert_eq!(at.named().err().unwrap().0, at.image().display().to_string());
    }

    #[test]
    fn a_package_s_menus_need_the_entry() {
        let at = Folders::new("entry");
        std::fs::write(at.package(), GOOD).unwrap();
        let name = |length: usize| format!("[Desktop Entry]\nName=Boxed\n#{}", "x".repeat(length - 28));
        std::fs::write(at.entry(), name(MOST_ENTRY_BYTES as usize)).unwrap();
        assert_eq!(at.find(), Ok(Some("File".into())));
        for (text, rule) in [(name(MOST_ENTRY_BYTES as usize + 1), ENTRY_TOO_LARGE), ("[Desktop Entry]\nExec=x\n".into(), ENTRY_UNREADABLE)] {
            std::fs::write(at.entry(), text).unwrap();
            assert_eq!(at.find(), Err(rule));
        }
        std::fs::remove_file(at.entry()).unwrap();
        assert_eq!(at.find(), Err(ENTRY_UNREADABLE));
        // The image's own file is ours, and needs none.
        std::fs::remove_file(at.package()).unwrap();
        std::fs::write(at.image(), GOOD).unwrap();
        assert_eq!(at.find(), Ok(Some("File".into())));
    }

    #[test]
    fn the_size_is_looked_at() {
        let at = Folders::new("size");
        let of = |length: usize| format!("{GOOD}{}", " ".repeat(length - GOOD.len()));
        std::fs::write(at.package(), of(MOST_BYTES as usize)).unwrap();
        assert_eq!(at.find(), Ok(Some("File".into())));
        std::fs::write(at.package(), of(MOST_BYTES as usize + 1)).unwrap();
        assert_eq!(at.find(), Err(TOO_LARGE));
        // (Looked at, not read: a file of 4 GB with nothing in it is refused at once.)
        File::options().write(true).open(at.package()).unwrap().set_len(4 << 30).unwrap();
        assert_eq!(beneath(&at.0.join("build/files"), PACKAGE_FILE, MOST_BYTES), Err(TOO_LARGE));
    }

    #[test]
    fn a_link_leads_nowhere_outside() {
        let at = Folders::new("link");
        let outside = at.0.join("outside.json");
        std::fs::write(&outside, GOOD).unwrap();
        const OUT: &str = "a link leads out of the app's files";
        for to in [outside.as_path(), Path::new("../../../../outside.json")] {
            let _ = std::fs::remove_file(at.package());
            symlink(to, at.package()).unwrap();
            assert_eq!(at.find(), Err(OUT), "{to:?}");
        }
        // A folder on the way that is a link out.
        std::fs::remove_file(at.package()).unwrap();
        std::fs::remove_dir(at.package().parent().unwrap()).unwrap();
        std::fs::create_dir(at.0.join("elsewhere")).unwrap();
        std::fs::write(at.0.join("elsewhere/menus.json"), GOOD).unwrap();
        symlink(at.0.join("elsewhere"), at.package().parent().unwrap()).unwrap();
        assert_eq!(at.find(), Err(OUT));
        // One that stays inside is followed.
        std::fs::remove_file(at.package().parent().unwrap()).unwrap();
        std::fs::create_dir(at.package().parent().unwrap()).unwrap();
        std::fs::write(at.0.join("build/files/own.json"), GOOD).unwrap();
        symlink("../../own.json", at.package()).unwrap();
        assert_eq!(at.find(), Ok(Some("File".into())));
    }

    #[test]
    fn a_plain_file_only() {
        let at = Folders::new("plain");
        std::fs::create_dir(at.package()).unwrap();
        assert_eq!(at.find(), Err("it is not a plain file"));
        std::fs::remove_dir(at.package()).unwrap();
        rustix::fs::mkfifoat(rustix::fs::CWD, at.package(), Mode::RUSR | Mode::WUSR).unwrap();
        assert_eq!(at.find(), Err("it is not a plain file"));
    }
}
