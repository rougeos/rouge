//! The folder an app gets as /run/host/monitor: copies of the computer's name
//! resolution files and time zone, kept current while the app runs.
//! `flatpak run` binds the folder and links the app's /etc files into it, so
//! the folder stays and each file is replaced by a rename.

use std::collections::BTreeSet;
use std::ffi::CString;
use std::fs;
use std::io;
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};

/// The files of /etc an app is given, by the names Flatpak links to.
const FILES: [&str; 5] = ["resolv.conf", "host.conf", "hosts", "gai.conf", "localtime"];
/// A chain of links longer than this is not followed (the kernel's own bound).
const MAX_LINKS: usize = 40;

pub struct Monitor {
    etc: PathBuf,
    folder: PathBuf,
}

/// The path and every path its links lead through, the last one included.
fn chain(path: &Path) -> Vec<PathBuf> {
    let mut seen = vec![path.to_path_buf()];
    while seen.len() <= MAX_LINKS {
        let last = &seen[seen.len() - 1];
        let Ok(target) = fs::read_link(last) else {
            break;
        };
        let next = match last.parent() {
            Some(parent) => normal(&parent.join(target)),
            None => target,
        };
        seen.push(next);
    }
    seen
}

/// `.` and `..` taken out of a path by its words alone, as the links of /etc
/// write them (`../run/...`).
fn normal(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for part in path.components() {
        match part {
            std::path::Component::ParentDir => {
                out.pop();
            }
            std::path::Component::CurDir => {}
            other => out.push(other),
        }
    }
    out
}

/// Writes `data` under `folder` as `name`, unless it already holds just that.
fn put(folder: &Path, name: &str, data: &[u8]) -> io::Result<()> {
    let dest = folder.join(name);
    if fs::read(&dest).is_ok_and(|held| held == data) {
        return Ok(());
    }
    let new = folder.join(format!(".{name}.new"));
    fs::write(&new, data)?;
    fs::rename(new, dest)
}

impl Monitor {
    pub fn new(etc: impl Into<PathBuf>, folder: impl Into<PathBuf>) -> io::Result<Self> {
        let monitor = Self {
            etc: etc.into(),
            folder: folder.into(),
        };
        fs::create_dir_all(&monitor.folder)?;
        Ok(monitor)
    }

    pub fn folder(&self) -> &Path {
        &self.folder
    }

    /// The zone's name, from where /etc/localtime leads; else what
    /// /etc/timezone says; else UTC, as Flatpak itself decides.
    fn zone(&self) -> String {
        for step in chain(&self.etc.join("localtime")) {
            let text = step.to_string_lossy();
            if let Some((_, zone)) = text.split_once("/zoneinfo/") {
                return zone.to_owned();
            }
        }
        match fs::read_to_string(self.etc.join("timezone")) {
            Ok(text) if !text.trim().is_empty() => text.trim().to_owned(),
            _ => "UTC".to_owned(),
        }
    }

    /// Copies what the computer has now. A file that cannot be read keeps the
    /// copy it had.
    pub fn refresh(&self) {
        for name in FILES {
            if let Ok(data) = fs::read(self.etc.join(name))
                && let Err(error) = put(&self.folder, name, &data)
            {
                rouge_peer::log!("monitor: {name}: {error}");
            }
        }
        if let Err(error) = put(
            &self.folder,
            "timezone",
            format!("{}\n", self.zone()).as_bytes(),
        ) {
            rouge_peer::log!("monitor: timezone: {error}");
        }
    }

    /// The folders in which a change could change a copy: that of each file and
    /// of everything its links lead through.
    fn watched(&self) -> BTreeSet<PathBuf> {
        FILES
            .iter()
            .flat_map(|name| chain(&self.etc.join(name)))
            .filter_map(|path| path.parent().map(Path::to_path_buf))
            .collect()
    }
}

/// inotify over those folders.
pub struct Watch(OwnedFd);

impl Watch {
    pub fn new() -> io::Result<Self> {
        // SAFETY: inotify_init1 takes flags and returns a new descriptor or -1.
        let fd = unsafe { libc::inotify_init1(libc::IN_NONBLOCK | libc::IN_CLOEXEC) };
        if fd < 0 {
            return Err(io::Error::last_os_error());
        }
        // SAFETY: the descriptor is new and nobody else holds it.
        Ok(Self(unsafe { OwnedFd::from_raw_fd(fd) }))
    }

    /// Watches what `monitor` needs now. A folder that is not there yet is
    /// waited for in the nearest one above it. Watching one twice is harmless.
    pub fn follow(&self, monitor: &Monitor) {
        let events = libc::IN_CREATE
            | libc::IN_MOVED_TO
            | libc::IN_MOVED_FROM
            | libc::IN_CLOSE_WRITE
            | libc::IN_DELETE
            | libc::IN_ATTRIB
            | libc::IN_DELETE_SELF
            | libc::IN_MOVE_SELF;
        for folder in monitor.watched() {
            for path in folder.ancestors() {
                let Ok(name) = CString::new(path.as_os_str().as_bytes()) else {
                    break;
                };
                // SAFETY: a valid descriptor and a NUL-terminated path.
                if unsafe { libc::inotify_add_watch(self.0.as_raw_fd(), name.as_ptr(), events) }
                    >= 0
                {
                    break;
                }
            }
        }
    }

    /// Takes every event that waits. Which one it was does not matter.
    pub fn drain(&self) {
        let mut buffer = [0u8; 4096];
        // SAFETY: the buffer is writable for its whole length.
        while unsafe { libc::read(self.0.as_raw_fd(), buffer.as_mut_ptr().cast(), buffer.len()) }
            > 0
        {}
    }
}

impl AsRawFd for Watch {
    fn as_raw_fd(&self) -> std::os::fd::RawFd {
        self.0.as_raw_fd()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::{MetadataExt, symlink};

    struct Tree(PathBuf);

    impl Tree {
        fn new(name: &str) -> Self {
            let root = std::env::temp_dir()
                .join(format!("rouge-environments-{name}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&root);
            for folder in [
                "etc",
                "run/resolve",
                "usr/share/zoneinfo/Europe",
                "usr/share/zoneinfo/Asia",
            ] {
                fs::create_dir_all(root.join(folder)).unwrap();
            }
            fs::write(root.join("usr/share/zoneinfo/Europe/Paris"), "paris").unwrap();
            fs::write(root.join("usr/share/zoneinfo/Asia/Tokyo"), "tokyo").unwrap();
            fs::write(root.join("run/resolve/stub.conf"), "nameserver 1\n").unwrap();
            fs::write(root.join("etc/hosts"), "localhost\n").unwrap();
            symlink("../run/resolve/stub.conf", root.join("etc/resolv.conf")).unwrap();
            symlink(
                "../usr/share/zoneinfo/Europe/Paris",
                root.join("etc/localtime"),
            )
            .unwrap();
            Self(root)
        }

        fn monitor(&self) -> Monitor {
            Monitor::new(self.0.join("etc"), self.0.join("monitor")).unwrap()
        }

        fn copy(&self, name: &str) -> Option<String> {
            fs::read_to_string(self.0.join("monitor").join(name)).ok()
        }

        fn waits(&self, watch: &Watch) -> bool {
            let mut poll = libc::pollfd {
                fd: watch.as_raw_fd(),
                events: libc::POLLIN,
                revents: 0,
            };
            // SAFETY: one pollfd, as the count says.
            let ready = unsafe { libc::poll(&mut poll, 1, 2000) };
            ready == 1
        }
    }

    impl Drop for Tree {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn copies_what_is_there_and_names_the_zone() {
        let tree = Tree::new("copies");
        tree.monitor().refresh();
        assert_eq!(tree.copy("resolv.conf").as_deref(), Some("nameserver 1\n"));
        assert_eq!(tree.copy("hosts").as_deref(), Some("localhost\n"));
        assert_eq!(tree.copy("localtime").as_deref(), Some("paris"));
        assert_eq!(tree.copy("timezone").as_deref(), Some("Europe/Paris\n"));
        assert_eq!(tree.copy("gai.conf"), None);
    }

    #[test]
    fn a_zone_through_a_second_link_is_named() {
        let tree = Tree::new("zone");
        fs::remove_file(tree.0.join("etc/localtime")).unwrap();
        symlink(tree.0.join("run/kept"), tree.0.join("etc/localtime")).unwrap();
        symlink(
            tree.0.join("usr/share/zoneinfo/Asia/Tokyo"),
            tree.0.join("run/kept"),
        )
        .unwrap();
        assert_eq!(tree.monitor().zone(), "Asia/Tokyo");
    }

    #[test]
    fn no_link_is_the_file_or_utc() {
        let tree = Tree::new("nolink");
        fs::remove_file(tree.0.join("etc/localtime")).unwrap();
        assert_eq!(tree.monitor().zone(), "UTC");
        fs::write(tree.0.join("etc/timezone"), "Asia/Tokyo\n").unwrap();
        assert_eq!(tree.monitor().zone(), "Asia/Tokyo");
    }

    #[test]
    fn a_change_behind_a_link_and_of_a_link_are_both_heard() {
        let tree = Tree::new("watch");
        let monitor = tree.monitor();
        let watch = Watch::new().unwrap();
        watch.follow(&monitor);
        monitor.refresh();
        let before = fs::metadata(tree.0.join("monitor")).unwrap().ino();

        fs::write(tree.0.join("run/resolve/new"), "nameserver 2\n").unwrap();
        fs::rename(
            tree.0.join("run/resolve/new"),
            tree.0.join("run/resolve/stub.conf"),
        )
        .unwrap();
        assert!(tree.waits(&watch));
        watch.drain();
        monitor.refresh();
        assert_eq!(tree.copy("resolv.conf").as_deref(), Some("nameserver 2\n"));

        symlink("../usr/share/zoneinfo/Asia/Tokyo", tree.0.join("etc/new")).unwrap();
        fs::rename(tree.0.join("etc/new"), tree.0.join("etc/localtime")).unwrap();
        assert!(tree.waits(&watch));
        watch.drain();
        monitor.refresh();
        assert_eq!(tree.copy("timezone").as_deref(), Some("Asia/Tokyo\n"));
        assert_eq!(fs::metadata(tree.0.join("monitor")).unwrap().ino(), before);
    }

    #[test]
    fn a_folder_that_is_not_there_yet_is_waited_for() {
        let tree = Tree::new("later");
        fs::remove_dir_all(tree.0.join("run/resolve")).unwrap();
        let monitor = tree.monitor();
        let watch = Watch::new().unwrap();
        watch.follow(&monitor);
        fs::create_dir(tree.0.join("run/resolve")).unwrap();
        assert!(tree.waits(&watch));
        watch.drain();
        watch.follow(&monitor);
        fs::write(tree.0.join("run/resolve/stub.conf"), "nameserver 3\n").unwrap();
        assert!(tree.waits(&watch));
        monitor.refresh();
        assert_eq!(tree.copy("resolv.conf").as_deref(), Some("nameserver 3\n"));
    }
}
