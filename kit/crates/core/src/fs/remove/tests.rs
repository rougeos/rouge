//! Every path here is made by the check, inside a folder of its own under the temporary folder, the
//! memory file system or the build folder. No real Trash and no home folder is opened.

use std::ffi::OsString;
use std::fs::{self, File};
use std::io::{BufRead, Write};
use std::os::fd::{AsFd, AsRawFd, FromRawFd};
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::os::unix::fs::{MetadataExt, PermissionsExt, symlink};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::Duration;

use super::super::tests::{Scratch, volumes};
use super::super::{Item, identify_entries, move_to_trash, put_back, read_trash_record};
use super::linux::{AFTER_NAMES, AHEAD, At, BACK, SYNC, open_beneath, read_names, remove, volume_now};
use super::*;

/// A made-up Trash, and a folder outside it for what must never be touched.
struct Bin {
    work: Scratch,
    trash: Scratch,
    outside: Scratch,
}

/// What the person was asked about.
#[derive(Clone)]
struct Confirmed {
    name: OsString,
    item: Vec<u8>,
    record: Option<Vec<u8>>,
}

fn identity(folder: &Path, name: &OsStr) -> Option<Vec<u8>> {
    let folder = File::open(folder).unwrap();
    identify_entries(folder.as_fd(), [name]).entries.pop().unwrap().ok().map(|i| i.as_bytes().to_vec())
}

fn os(name: &[u8]) -> &OsStr {
    OsStr::from_bytes(name)
}

/// Lets the volume's clock move on, so that what was made is older than what comes next.
fn settle() {
    std::thread::sleep(Duration::from_millis(30));
}

fn names(folder: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(folder).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect();
    names.sort();
    names
}

/// Every path below `folder`, sorted.
fn tree(folder: &Path) -> Vec<String> {
    let mut found = Vec::new();
    let mut folders = vec![folder.to_path_buf()];
    while let Some(next) = folders.pop() {
        for entry in fs::read_dir(&next).unwrap() {
            let entry = entry.unwrap();
            found.push(entry.path().strip_prefix(folder).unwrap().to_string_lossy().into_owned());
            if entry.file_type().unwrap().is_dir() {
                folders.push(entry.path());
            }
        }
    }
    found.sort();
    found
}

impl Bin {
    fn within(volume: &Path, tag: &str) -> Bin {
        let bin = Bin {
            work: Scratch::within(volume, &format!("{tag}-work")),
            trash: Scratch::within(volume, &format!("{tag}-bin")),
            outside: Scratch::within(volume, &format!("{tag}-outside")),
        };
        fs::create_dir(bin.trash.path(b"files")).unwrap();
        fs::create_dir(bin.trash.path(b"info")).unwrap();
        bin
    }

    fn files(&self) -> PathBuf {
        self.trash.path(b"files")
    }

    fn info(&self) -> PathBuf {
        self.trash.path(b"info")
    }

    fn at(&self, path: &str) -> PathBuf {
        self.files().join(path)
    }

    /// Moves `work/<name>` to the Trash and gives what a person would be asked about.
    fn discard(&self, name: &[u8]) -> Confirmed {
        let (work, trash) = (self.work.dir(), self.trash.dir());
        let given = move_to_trash(work.as_fd(), os(name), None, trash.as_fd(), os(name), "2026-02-03T04:05:06").unwrap();
        settle();
        self.confirm(given.as_bytes())
    }

    fn confirm(&self, name: &[u8]) -> Confirmed {
        let name = os(name).to_owned();
        let item = identity(&self.files(), &name).expect("the item's identity");
        let record = identity(&self.info(), &record_of(&name));
        Confirmed { name, item, record }
    }

    fn run(&self, what: &Confirmed, control: &RemoveControl, at: impl FnMut(At)) -> Removal {
        remove(self.trash.dir().as_fd(), &what.name, &what.item, what.record.as_deref(), control, MOST_ENTRIES, at)
    }

    fn remove(&self, what: &Confirmed) -> Removal {
        self.run(what, &RemoveControl::new(), |_| ())
    }

    fn is_empty(&self) -> bool {
        names(&self.files()).is_empty() && names(&self.info()).is_empty()
    }

    fn record(&self, name: &str) -> String {
        fs::read_to_string(self.info().join(format!("{name}.trashinfo"))).unwrap()
    }

    fn mode(&self, path: &str) -> u32 {
        fs::metadata(self.at(path)).unwrap().mode() & 0o777
    }

    fn is_partial(&self, name: &str) -> bool {
        read_trash_record(self.trash.dir().as_fd(), OsStr::new(name)).unwrap().is_partial
    }

    /// A small tree in `work/<name>`: 2 folders inside, 3 files.
    fn make_folder(&self, name: &str) {
        let at = self.work.path(name.as_bytes());
        fs::create_dir(&at).unwrap();
        for folder in ["a", "b"] {
            fs::create_dir(at.join(folder)).unwrap();
            fs::write(at.join(folder).join("in"), folder).unwrap();
        }
        fs::write(at.join("top"), "top").unwrap();
    }
}

fn record_of(name: &OsStr) -> OsString {
    OsString::from_vec([name.as_bytes(), b".trashinfo"].concat())
}

fn set_mode(path: &Path, mode: u32) {
    fs::set_permissions(path, fs::Permissions::from_mode(mode)).unwrap();
}

fn expect_removed(removal: Removal, entries: u64) {
    assert!(matches!(removal, Removal::Removed { entries: n, is_record_left: false } if n == entries), "{removal:?}");
}

#[test]
fn files_and_folders_of_every_kind_go_and_nothing_outside_does() {
    for volume in volumes() {
        let bin = Bin::within(&volume, "kinds");
        bin.outside.write(b"target", "keep me");
        fs::create_dir(bin.outside.path(b"folder")).unwrap();
        fs::write(bin.outside.path(b"folder").join("inner"), "keep me too").unwrap();

        bin.work.write(b"one", "1");
        let one = bin.discard(b"one");

        let at = bin.work.path(b"all");
        fs::create_dir(&at).unwrap();
        symlink(bin.outside.path(b"target"), at.join("link")).unwrap();
        symlink(bin.outside.path(b"folder"), at.join("link-to-folder")).unwrap();
        symlink("nowhere", at.join("dangling")).unwrap();
        fs::hard_link(bin.outside.path(b"target"), at.join("other-name")).unwrap();
        fs::write(at.join(os(b"not text \xff")), "x").unwrap();
        File::create(at.join("sparse")).unwrap().set_len(1 << 30).unwrap();
        fs::write(at.join("twice"), "two names").unwrap();
        fs::hard_link(at.join("twice"), at.join("twice again")).unwrap();
        std::os::unix::net::UnixListener::bind(at.join("s")).map(drop).unwrap_or_else(|e| println!("no socket here: {e}"));
        let fifo = std::ffi::CString::new(at.join("fifo").as_os_str().as_bytes()).unwrap();
        // SAFETY: the path is NUL-terminated.
        assert_eq!(unsafe { libc::mkfifo(fifo.as_ptr(), 0o600) }, 0);
        for (folder, mode) in [("read-only", 0o500), ("closed", 0o000), ("no-list", 0o300)] {
            fs::create_dir_all(at.join(folder).join("deeper")).unwrap();
            fs::write(at.join(folder).join("deeper/file"), "x").unwrap();
            set_mode(&at.join(folder).join("deeper"), mode);
            set_mode(&at.join(folder), mode);
        }
        let entries = 1 + tree_count(&at);
        let all = bin.discard(b"all");
        // Read-only itself, once it is in the Trash.
        set_mode(&bin.at("all"), 0o500);

        // An item that is a link itself.
        symlink(bin.outside.path(b"target"), bin.work.path(b"ln")).unwrap();
        let ln = bin.discard(b"ln");

        expect_removed(bin.remove(&ln), 1);
        expect_removed(bin.remove(&all), entries);
        expect_removed(bin.remove(&one), 1);
        assert!(bin.is_empty(), "{:?}", tree(&bin.trash.path(b"")));
        assert_eq!(bin.outside.read(b"target").as_deref(), Some("keep me"));
        assert_eq!(tree(&bin.outside.path(b"folder")), ["inner"]);
        assert_eq!(fs::metadata(bin.outside.path(b"target")).unwrap().nlink(), 1);
    }
}

/// The entries below `folder`, also in folders that are closed for a moment opened.
fn tree_count(folder: &Path) -> u64 {
    let mode = fs::metadata(folder).unwrap().mode() & 0o7777;
    set_mode(folder, mode | 0o700);
    let mut count = 0;
    for entry in fs::read_dir(folder).unwrap() {
        let entry = entry.unwrap();
        count += 1;
        if entry.file_type().unwrap().is_dir() {
            count += tree_count(&entry.path());
        }
    }
    set_mode(folder, mode);
    count
}

#[test]
fn a_very_deep_folder_and_a_very_wide_one_go_on_a_small_stack() {
    // Each folder on the way to an entry is opened and compared: the time grows with the square.
    const DEEP: u64 = 1500;
    const WIDE: u64 = 4000;
    for volume in volumes() {
        let bin = Bin::within(&volume, "deep");
        fs::create_dir(bin.work.path(b"deep")).unwrap();
        let mut folder = File::open(bin.work.path(b"deep")).unwrap();
        for depth in 0..DEEP {
            // SAFETY: the names are NUL-terminated; the descriptor returned is nobody else's.
            unsafe {
                let made = libc::mkdirat(folder.as_raw_fd(), c"d".as_ptr(), 0o700);
                assert_eq!(made, 0, "{} at {depth} on {}", std::io::Error::last_os_error(), volume.display());
                let fd = libc::openat(folder.as_raw_fd(), c"d".as_ptr(), libc::O_RDONLY | libc::O_DIRECTORY);
                assert!(fd >= 0);
                folder = File::from_raw_fd(fd);
            }
        }
        drop(folder);
        let deep = bin.discard(b"deep");
        fs::create_dir(bin.work.path(b"wide")).unwrap();
        for i in 0..WIDE {
            File::create(bin.work.path(b"wide").join(i.to_string())).unwrap();
        }
        let wide = bin.discard(b"wide");
        std::thread::scope(|scope| {
            let run = || {
                let control = RemoveControl::new();
                expect_removed(bin.run(&deep, &control, |_| ()), DEEP + 1);
                assert_eq!(control.progress(), (DEEP + 1, DEEP + 1));
                expect_removed(bin.remove(&wide), WIDE + 1);
            };
            std::thread::Builder::new().stack_size(64 * 1024).spawn_scoped(scope, run).unwrap().join().unwrap();
        });
        assert!(bin.is_empty());
    }
}

#[test]
fn only_what_was_confirmed_is_touched() {
    for volume in volumes() {
        let bin = Bin::within(&volume, "confirmed");
        bin.work.write(b"a", "first");
        let first = bin.discard(b"a");
        // Trashed after the question.
        bin.work.write(b"a", "later");
        let later = bin.discard(b"a");
        bin.work.write(b"b", "b");
        let b = bin.discard(b"b");

        let other_item = Confirmed { item: later.item.clone(), ..first.clone() };
        let other_record = Confirmed { record: later.record.clone(), ..first.clone() };
        let no_record = Confirmed { record: None, ..first.clone() };
        for what in [other_item, other_record, no_record] {
            assert!(matches!(bin.remove(&what), Removal::Changed));
        }
        assert_eq!(names(&bin.files()), ["a", "a 2", "b"]);
        expect_removed(bin.remove(&first), 1);
        assert_eq!(names(&bin.files()), ["a 2", "b"]);
        assert_eq!(names(&bin.info()), ["a 2.trashinfo", "b.trashinfo"]);
        assert!(matches!(bin.remove(&first), Removal::Missing));

        // Replaced under its name.
        fs::write(bin.at("new"), "new").unwrap();
        fs::rename(bin.at("new"), bin.at("b")).unwrap();
        assert!(matches!(bin.remove(&b), Removal::Changed));
        assert_eq!(fs::read_to_string(bin.at("b")).unwrap(), "new");

        // An item that has no record.
        fs::write(bin.at("bare"), "bare").unwrap();
        settle();
        expect_removed(bin.remove(&bin.confirm(b"bare")), 1);
        assert_eq!(names(&bin.files()), ["a 2", "b"]);

        for name in ["", ".", "..", "a/b"] {
            let what = Confirmed { name: name.into(), ..b.clone() };
            assert!(matches!(bin.remove(&what), Removal::Failed { error: RemoveError::InvalidName, .. }));
        }
    }
}

#[test]
fn a_trash_that_is_a_link_or_has_none_of_its_folders_is_refused() {
    for part in ["files", "info"] {
        let bin = Bin::within(&volumes()[0], "links");
        bin.work.write(b"a", "a");
        let a = bin.discard(b"a");
        let elsewhere = bin.outside.path(b"moved");
        fs::rename(bin.trash.path(part.as_bytes()), &elsewhere).unwrap();
        assert!(matches!(bin.remove(&a), Removal::Failed { error: RemoveError::NoTrash }));
        symlink(&elsewhere, bin.trash.path(part.as_bytes())).unwrap();
        assert!(matches!(bin.remove(&a), Removal::Failed { error: RemoveError::NoTrash }));
        assert_eq!(names(&elsewhere).len(), 1);
    }
}

#[test]
fn what_takes_the_name_after_the_comparison_stays() {
    for volume in volumes() {
        let bin = Bin::within(&volume, "swapped");
        bin.work.write(b"a", "confirmed");
        let a = bin.discard(b"a");
        let text = bin.record("a");
        let removal = bin.run(&a, &RemoveControl::new(), |step| {
            if step == At::Compared {
                fs::rename(bin.at("a"), bin.outside.path(b"taken")).unwrap();
                fs::write(bin.at("a"), "not asked about").unwrap();
            }
        });
        assert!(matches!(removal, Removal::Changed), "{removal:?}");
        assert_eq!(fs::read_to_string(bin.at("a")).unwrap(), "not asked about");
        assert_eq!(bin.outside.read(b"taken").as_deref(), Some("confirmed"));
        assert_eq!(bin.record("a"), text);
    }
}

/// Permissions are changed through what was compared, so a folder that takes the name gets none.
#[test]
fn a_folder_that_takes_the_name_keeps_its_permissions() {
    for volume in volumes() {
        let bin = Bin::within(&volume, "modes");
        bin.make_folder("f");
        let f = bin.discard(b"f");
        set_mode(&bin.at("f"), 0o500);
        let removal = bin.run(&f, &RemoveControl::new(), |step| {
            if step == At::Compared {
                set_mode(&bin.at("f"), 0o700);
                fs::rename(bin.at("f"), bin.outside.path(b"taken")).unwrap();
                fs::create_dir(bin.at("f")).unwrap();
                set_mode(&bin.at("f"), 0o300);
            }
        });
        assert!(matches!(removal, Removal::Changed), "{removal:?}");
        assert_eq!(bin.mode("f"), 0o300);
        // A folder that cannot be listed would stay behind, under a name that a later run may take.
        set_mode(&bin.at("f"), 0o700);
    }
}

/// What is held open is compared too: another folder that has the name just when the item is opened
/// would give its permissions and its facts to the confirmed one.
#[test]
fn another_folder_that_has_the_name_when_the_item_is_opened_ends_it() {
    for volume in volumes() {
        let bin = Bin::within(&volume, "opened");
        bin.make_folder("f");
        let mut f = bin.discard(b"f");
        // Without a record: with one, the look after its lock would see the swap too.
        fs::remove_file(bin.info().join("f.trashinfo")).unwrap();
        f.record = None;
        let asked = bin.outside.path(b"asked");
        let removal = bin.run(&f, &RemoveControl::new(), |step| {
            if step == At::Named {
                fs::rename(bin.at("f"), &asked).unwrap();
                fs::create_dir(bin.at("f")).unwrap();
                set_mode(&bin.at("f"), 0o500);
            }
            // Not reached: were it, the confirmed folder would be back under its name.
            if step == At::Compared {
                fs::remove_dir(bin.at("f")).unwrap();
                fs::rename(&asked, bin.at("f")).unwrap();
            }
        });
        assert!(matches!(removal, Removal::Changed), "{removal:?}");
        assert_eq!(tree(&asked), ["a", "a/in", "b", "b/in", "top"]);
        assert_eq!(bin.mode("f"), 0o500);
    }
}

/// A part of a Trash that is a mount is not opened. `/proc` is one on every Linux.
#[test]
fn nothing_is_opened_across_a_mount() {
    let root = File::open("/").unwrap();
    let opened = open_beneath(root.as_raw_fd(), c"proc", libc::O_PATH | libc::O_DIRECTORY);
    assert_eq!(opened.map(drop).map_err(|e| e.raw_os_error()), Err(Some(libc::EXDEV)));
}

/// The names of a folder are not read past the most that can be listed.
#[test]
fn no_more_names_are_read_than_can_be_listed() {
    let scratch = Scratch::new("names");
    for name in [b"a", b"b", b"c"] {
        scratch.write(name, "x");
    }
    let folder = File::open(scratch.path(b"")).unwrap();
    assert!(read_names(&folder, 2).unwrap().is_none());
    assert_eq!(read_names(&folder, 3).unwrap().map(|names| names.len()), Some(3));
}

#[test]
fn what_comes_into_a_folder_after_the_start_stays() {
    for volume in volumes() {
        // Before the list is made, and after it.
        for when in [At::Started, At::Listed] {
            let bin = Bin::within(&volume, "added");
            bin.make_folder("f");
            // One that nobody touches: it goes.
            fs::create_dir(bin.work.path(b"f").join("c")).unwrap();
            fs::write(bin.work.path(b"f").join("c/in"), "c").unwrap();
            fs::write(bin.outside.path(b"old"), "moved in").unwrap();
            let f = bin.discard(b"f");
            // As a program that has the folder open reaches it.
            let held = File::open(bin.at("f")).unwrap();
            let through = PathBuf::from(format!("/proc/self/fd/{}", held.as_raw_fd()));
            let removal = bin.run(&f, &RemoveControl::new(), |step| {
                if step == when {
                    settle();
                    fs::write(through.join("new"), "new").unwrap();
                    fs::write(through.join("a/new"), "new in a folder").unwrap();
                    fs::write(through.join("top"), "written after").unwrap();
                    fs::rename(bin.outside.path(b"old"), through.join("b/old")).unwrap();
                    // The folders' own times move on, past those of what came first.
                    settle();
                    fs::write(through.join("later"), "later").unwrap();
                }
            });
            assert!(matches!(removal, Removal::Partial { is_marked: true, reason: Reason::Kept, .. }), "{when:?}: {removal:?}");
            assert_eq!(fs::read_to_string(bin.at("f/new")).unwrap(), "new");
            assert_eq!(fs::read_to_string(bin.at("f/a/new")).unwrap(), "new in a folder");
            assert_eq!(fs::read_to_string(bin.at("f/top")).unwrap(), "written after");
            assert_eq!(fs::read_to_string(bin.at("f/b/old")).unwrap(), "moved in");
            assert!(bin.is_partial("f"));
            assert_eq!(identity(&bin.info(), OsStr::new("f.trashinfo")), f.record);
            // Asked again, it goes whole.
            settle();
            assert!(matches!(bin.remove(&bin.confirm(b"f")), Removal::Removed { .. }), "{when:?}");
            assert!(bin.is_empty(), "{when:?}: {:?}", tree(&bin.files()));
        }
    }
}

#[test]
fn a_listed_entry_that_is_replaced_and_a_folder_that_is_moved_away_stay() {
    for volume in volumes() {
        let bin = Bin::within(&volume, "moved");
        let at = bin.work.path(b"f");
        fs::create_dir_all(at.join("out/in")).unwrap();
        for i in 0..20 {
            fs::write(at.join(format!("out/in/{i}")), "x").unwrap();
        }
        fs::write(at.join("swap"), "confirmed").unwrap();
        fs::write(at.join("mode"), "x").unwrap();
        set_mode(&at.join("out"), 0o700);
        let f = bin.discard(b"f");
        let held = File::open(bin.at("f")).unwrap();
        let through = PathBuf::from(format!("/proc/self/fd/{}", held.as_raw_fd()));
        let mut kept = 0;
        let mut is_taken = false;
        let removal = bin.run(&f, &RemoveControl::new(), |step| {
            // Some of the deepest folder is gone; then its parent is taken away.
            if step == At::Entry(5) && !is_taken {
                is_taken = true;
                kept = names(&through.join("out/in")).len();
                fs::rename(through.join("out"), bin.outside.path(b"rescued")).unwrap();
                fs::write(through.join("other"), "not listed").unwrap();
                fs::rename(through.join("other"), through.join("swap")).unwrap();
            }
        });
        assert!(matches!(removal, Removal::Partial { reason: Reason::Kept, .. }), "{removal:?}");
        assert_eq!(kept, 15);
        assert_eq!(names(&bin.outside.path(b"rescued").join("in")).len(), kept);
        assert_eq!(fs::read_to_string(bin.at("f/swap")).unwrap(), "not listed");
    }
}

/// The way to an entry is compared folder by folder, the item's own included: a folder that takes
/// the item's name and gets one of its folders loses nothing.
#[test]
fn another_folder_under_the_items_name_loses_nothing() {
    for volume in volumes() {
        let bin = Bin::within(&volume, "other");
        bin.make_folder("f");
        let f = bin.discard(b"f");
        let removal = bin.run(&f, &RemoveControl::new(), |step| {
            if step == At::Listed {
                let moved = bin.outside.path(b"moved");
                fs::rename(bin.at("f"), &moved).unwrap();
                fs::create_dir(bin.at("f")).unwrap();
                fs::rename(moved.join("a"), bin.at("f/a")).unwrap();
            }
        });
        assert!(matches!(removal, Removal::Changed), "{removal:?}");
        assert_eq!(tree(&bin.at("f")), ["a", "a/in"]);
        assert_eq!(tree(&bin.outside.path(b"moved")), ["b", "b/in", "top"]);
    }
}

/// Whatever step it ends at without removing all, the item is in `files` under its name, with its
/// record: it never moves, so there is nothing to bring back.
#[test]
fn the_item_never_leaves_files() {
    for volume in volumes() {
        for stop in [At::Compared, At::Started, At::Listed, At::Marked, At::Entry(0), At::Entry(3), At::Ending] {
            let bin = Bin::within(&volume, "stays");
            bin.make_folder("f");
            let f = bin.discard(b"f");
            let control = RemoveControl::new();
            let mut seen = Vec::new();
            let removal = bin.run(&f, &control, |step| {
                if step == stop {
                    control.cancel();
                }
                if step != At::Ending {
                    seen.push((names(&bin.files()), names(&bin.info()), names(&bin.trash.path(b""))));
                }
            });
            for (files, info, trash) in seen {
                assert_eq!(
                    (files, info, trash),
                    (vec!["f".to_owned()], vec!["f.trashinfo".to_owned()], vec!["files".to_owned(), "info".to_owned()])
                );
            }
            if !matches!(removal, Removal::Removed { .. }) {
                assert_eq!(identity(&bin.files(), OsStr::new("f")), Some(f.item.clone()), "{stop:?}: {removal:?}");
                assert_eq!(identity(&bin.info(), OsStr::new("f.trashinfo")), f.record);
            }
        }
    }
}

#[test]
fn only_the_owners_bits_are_added_and_what_stays_gets_its_own_back() {
    for volume in volumes() {
        let bin = Bin::within(&volume, "owner");
        bin.make_folder("f");
        let f = bin.discard(b"f");
        set_mode(&bin.at("f/a"), 0o055);
        set_mode(&bin.at("f"), 0o505);
        settle();
        // SAFETY: the call takes nothing and cannot fail.
        let is_root = unsafe { libc::geteuid() } == 0;
        let control = RemoveControl::new();
        let mut seen = None;
        let removal = bin.run(&f, &control, |step| {
            if step == At::Listed {
                seen = Some((bin.mode("f"), bin.mode("f/a")));
                control.cancel();
            }
        });
        assert!(matches!(removal, Removal::Stopped { removed: 0, is_marked: false, .. }), "{removal:?}");
        assert_eq!(seen, Some((0o705, 0o755)));
        assert_eq!(bin.mode("f"), 0o505);
        if !is_root {
            set_mode(&bin.at("f"), 0o700);
        }
        assert_eq!(bin.mode("f/a"), 0o055);
        set_mode(&bin.at("f/a"), 0o700);
    }
}

#[test]
fn a_stop_leaves_the_rest_in_the_trash_and_says_how_much_went() {
    for volume in volumes() {
        for stop_at in [None, Some(0), Some(2), Some(4)] {
            let bin = Bin::within(&volume, "stop");
            bin.make_folder("f");
            set_mode(&bin.work.path(b"f").join("a"), 0o500);
            let f = bin.discard(b"f");
            let control = RemoveControl::new();
            let removal = bin.run(&f, &control, |step| {
                if step == stop_at.map_or(At::Started, At::Entry) {
                    control.cancel();
                }
            });
            // The entry it was stopped before still goes.
            let gone = stop_at.map_or(0, |n| n + 1);
            let Removal::Stopped { removed, is_marked, .. } = removal else { panic!("{removal:?}") };
            assert_eq!((removed, is_marked), (gone, gone > 0));
            assert_eq!(tree(&bin.at("f")).len() as u64, 5 - gone);
            assert_eq!(bin.is_partial("f"), gone > 0);
            if bin.at("f/a").is_dir() {
                assert_eq!(bin.mode("f/a"), 0o500);
            }
            settle();
            assert!(matches!(bin.remove(&bin.confirm(b"f")), Removal::Removed { .. }));
            assert!(bin.is_empty());
        }
    }
}

/// Stops after the first entry has gone.
fn stop_after_one(bin: &Bin, what: &Confirmed) -> Removal {
    let control = RemoveControl::new();
    bin.run(what, &control, |step| {
        if step == At::Entry(0) {
            control.cancel();
        }
    })
}

/// A confirmation is good for the item's own identity: a copy with the same names, content, dates
/// and permissions, whose numbers are all new, is not taken for it, and nothing is said to be gone.
#[test]
fn after_the_trash_was_copied_to_new_numbers_the_old_confirmation_ends_as_changed() {
    for volume in volumes() {
        let bin = Bin::within(&volume, "copied");
        bin.make_folder("f");
        let f = bin.discard(b"f");
        // One with no record: only the item's own identity speaks for it.
        fs::write(bin.at("bare"), "bare").unwrap();
        settle();
        let bare = bin.confirm(b"bare");
        assert!(matches!(stop_after_one(&bin, &f), Removal::Stopped { removed: 1, is_marked: true, .. }));
        let before = (tree(&bin.files()), bin.record("f"));
        for (part, folder) in [("files", bin.files()), ("info", bin.info())] {
            // The old one is kept, so that none of its numbers can be given again.
            let old = bin.outside.path(part.as_bytes());
            fs::rename(&folder, &old).unwrap();
            assert!(Command::new("cp").arg("-a").arg(&old).arg(&folder).status().unwrap().success());
        }
        assert_ne!(identity(&bin.files(), &bare.name), Some(bare.item.clone()));
        for what in [&f, &bare] {
            let removal = bin.remove(what);
            assert!(matches!(removal, Removal::Changed), "{removal:?}");
        }
        assert_eq!((tree(&bin.files()), bin.record("f")), before);
        assert!(bin.is_partial("f"));
        // Asked about anew, both go.
        settle();
        for name in [b"f".as_slice(), b"bare"] {
            let removal = bin.remove(&bin.confirm(name));
            assert!(matches!(removal, Removal::Removed { .. }), "{removal:?}");
        }
        assert!(bin.is_empty());
    }
}

/// The syncs made while `run` ran, in order.
fn syncs(run: impl FnOnce()) -> Vec<&'static str> {
    let made = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    let seen = made.clone();
    SYNC.set(Some(Box::new(move |what| {
        seen.borrow_mut().push(what);
        true
    })));
    run();
    SYNC.set(None);
    made.take()
}

#[test]
fn the_record_stays_unless_the_items_going_is_on_the_disk() {
    for volume in volumes() {
        let bin = Bin::within(&volume, "synced");
        bin.work.write(b"a", "a");
        bin.work.write(b"b", "b");
        let (a, b) = (bin.discard(b"a"), bin.discard(b"b"));
        assert_eq!(syncs(|| expect_removed(bin.remove(&a), 1)), ["files"]);
        SYNC.set(Some(Box::new(|what| what != "files")));
        let removal = bin.remove(&b);
        SYNC.set(None);
        assert!(matches!(removal, Removal::Removed { entries: 1, is_record_left: true }), "{removal:?}");
        assert_eq!((names(&bin.files()), names(&bin.info())), (vec![], vec!["b.trashinfo".to_string()]));
    }
}

#[test]
fn the_record_stays_where_the_name_is_taken_or_the_record_was_written() {
    for volume in volumes() {
        for why in ["taken", "written"] {
            let bin = Bin::within(&volume, "left");
            bin.work.write(b"a", "a");
            let a = bin.discard(b"a");
            let record = bin.info().join("a.trashinfo");
            let removal = bin.run(&a, &RemoveControl::new(), |step| {
                if step == At::Ending {
                    if why == "taken" {
                        fs::write(bin.at("a"), "another").unwrap();
                    } else {
                        settle();
                        fs::write(&record, "another's text").unwrap();
                    }
                }
            });
            assert!(matches!(removal, Removal::Removed { entries: 1, is_record_left: true }), "{why}: {removal:?}");
            assert!(record.exists(), "{why}");
        }
    }
}

#[test]
fn a_record_written_while_the_list_was_made_ends_it_before_the_first_removal() {
    for volume in volumes() {
        for is_folder in [true, false] {
            let bin = Bin::within(&volume, "rewritten");
            if is_folder {
                bin.make_folder("f");
            } else {
                bin.work.write(b"f", "f");
            }
            let f = bin.discard(b"f");
            let before = if is_folder { tree(&bin.at("f")) } else { vec![] };
            let removal = bin.run(&f, &RemoveControl::new(), |step| {
                if step == At::Listed {
                    settle();
                    fs::write(bin.info().join("f.trashinfo"), "another's text").unwrap();
                }
            });
            assert!(matches!(removal, Removal::Changed), "{is_folder}: {removal:?}");
            assert_eq!(bin.record("f"), "another's text");
            assert!(bin.at("f").exists());
            if is_folder {
                assert_eq!(tree(&bin.at("f")), before);
            }
        }
    }
}

/// The mark is taken off where nothing went, but only from a record that is as our write left it.
/// What is said of the mark is what the record says at the end.
#[test]
fn bytes_that_are_not_ours_are_never_cut_off() {
    for volume in volumes() {
        // SAFETY: the call takes nothing and cannot fail.
        if unsafe { libc::geteuid() } == 0 {
            println!("as root nothing is refused");
            return;
        }
        for is_ending_as_ours in [false, true] {
            let bin = Bin::within(&volume, "foreign");
            fs::create_dir(bin.work.path(b"f")).unwrap();
            fs::write(bin.work.path(b"f").join("in"), "x").unwrap();
            let f = bin.discard(b"f");
            let record = bin.info().join("f.trashinfo");
            let mut written = String::new();
            let removal = bin.run(&f, &RemoveControl::new(), |step| {
                if step == At::Marked {
                    set_mode(&bin.at("f"), 0o500);
                    settle();
                    // Another's text of the same length, in place.
                    let length = bin.record("f").len();
                    let ending = if is_ending_as_ours { "\nX-Rouge-Partial=true\n" } else { "" };
                    written = format!("{}{ending}", "#".repeat(length - ending.len()));
                    fs::write(&record, &written).unwrap();
                }
            });
            // Nothing went: the system refused the one entry and the folder is not empty.
            assert!(matches!(removal, Removal::Failed { .. }), "{removal:?}");
            assert_eq!(bin.record("f"), written);
            set_mode(&bin.at("f"), 0o700);
        }
    }
}

#[test]
fn what_is_said_of_the_mark_is_what_the_record_says() {
    for volume in volumes() {
        let bin = Bin::within(&volume, "reread");
        bin.make_folder("f");
        let f = bin.discard(b"f");
        let text = bin.record("f");
        let control = RemoveControl::new();
        let removal = bin.run(&f, &control, |step| {
            if step == At::Entry(1) {
                fs::write(bin.info().join("f.trashinfo"), &text).unwrap();
                control.cancel();
            }
        });
        assert!(matches!(removal, Removal::Stopped { removed: 2, is_marked: false, .. }), "{removal:?}");
    }
}

#[test]
fn a_mark_whose_sync_fails_takes_only_itself_back() {
    for volume in volumes() {
        for added in ["", "added by another\n"] {
            let bin = Bin::within(&volume, "unsynced");
            bin.make_folder("f");
            let f = bin.discard(b"f");
            let record = bin.info().join("f.trashinfo");
            let before = bin.record("f");
            let path = record.clone();
            SYNC.set(Some(Box::new(move |what| {
                if what != "record" {
                    return true;
                }
                let mut file = File::options().append(true).open(&path).unwrap();
                file.write_all(added.as_bytes()).unwrap();
                false
            })));
            let removal = stop_after_one(&bin, &f);
            SYNC.set(None);
            assert!(matches!(removal, Removal::Stopped { removed: 1, .. }), "{removal:?}");
            let expected = if added.is_empty() { before } else { format!("{before}\nX-Rouge-Partial=true\n{added}") };
            assert_eq!(bin.record("f"), expected);
        }
    }
}

#[test]
fn a_mark_that_is_there_is_synced_before_anything_goes() {
    for volume in volumes() {
        let bin = Bin::within(&volume, "trusted");
        bin.make_folder("f");
        let _ = bin.discard(b"f");
        fs::write(bin.info().join("f.trashinfo"), format!("{}X-Rouge-Partial=true\n", bin.record("f"))).unwrap();
        settle();
        let f = bin.confirm(b"f");
        let made = syncs(|| assert!(matches!(stop_after_one(&bin, &f), Removal::Stopped { .. })));
        assert_eq!(made, ["record"]);
        assert_eq!(bin.record("f").matches("Partial").count(), 1);
    }
}

/// A second removal of the same item waits for the first; its stop still stops it.
#[test]
fn two_removals_of_one_item_take_turns() {
    for volume in volumes() {
        let bin = Bin::within(&volume, "turns");
        bin.make_folder("f");
        let f = bin.discard(b"f");
        let second = RemoveControl::new();
        let removal = std::thread::scope(|scope| {
            bin.run(&f, &RemoveControl::new(), |step| {
                if step == At::Marked {
                    let waiting = scope.spawn(|| bin.run(&f, &second, |_| ()));
                    std::thread::sleep(Duration::from_millis(300));
                    assert!(!waiting.is_finished(), "the second did not wait");
                    second.cancel();
                    let answer = waiting.join().unwrap();
                    assert!(matches!(answer, Removal::Stopped { removed: 0, is_marked: true, .. }), "{answer:?}");
                    assert_eq!(tree(&bin.at("f")).len(), 5);
                }
            })
        });
        expect_removed(removal, 6);
    }
}

#[test]
fn a_file_is_removed_without_a_write_to_its_folder_first() {
    for volume in volumes() {
        let bin = Bin::within(&volume, "nostart");
        bin.work.write(b"a", "a");
        let a = bin.discard(b"a");
        let before = changed(&bin.files());
        settle();
        let removal = bin.run(&a, &RemoveControl::new(), |step| {
            if step == At::Started {
                assert_eq!(changed(&bin.files()), before);
            }
        });
        expect_removed(removal, 1);
    }
}

#[test]
fn a_clock_set_back_while_the_list_is_made_admits_nothing_new() {
    for volume in volumes() {
        let bin = Bin::within(&volume, "setback");
        bin.make_folder("f");
        let f = bin.discard(b"f");
        let held = File::open(bin.at("f")).unwrap();
        let through = PathBuf::from(format!("/proc/self/fd/{}", held.as_raw_fd()));
        let removal = bin.run(&f, &RemoveControl::new(), |step| {
            if step == At::Started {
                std::thread::sleep(Duration::from_millis(2500));
                fs::write(through.join("new"), "new").unwrap();
                // As if the clock had been set back by two seconds since.
                BACK.set(2);
            }
        });
        BACK.set(0);
        assert!(matches!(removal, Removal::Partial { reason: Reason::Kept, .. }), "{removal:?}");
        assert_eq!(fs::read_to_string(bin.at("f/new")).unwrap(), "new");
    }
}

#[test]
fn an_entry_that_goes_while_the_list_is_made_is_no_error() {
    for volume in volumes() {
        let bin = Bin::within(&volume, "vanished");
        fs::create_dir(bin.work.path(b"f")).unwrap();
        fs::write(bin.work.path(b"f").join("goes"), "x").unwrap();
        let f = bin.discard(b"f");
        let held = File::open(bin.at("f")).unwrap();
        let through = PathBuf::from(format!("/proc/self/fd/{}", held.as_raw_fd()));
        let new = through.clone();
        AFTER_NAMES.set(Some(Box::new(move || {
            let _ = fs::remove_file(through.join("goes"));
            settle();
            fs::write(new.join("came"), "x").unwrap();
        })));
        let removal = bin.remove(&f);
        AFTER_NAMES.set(None);
        assert!(matches!(removal, Removal::Partial { reason: Reason::Kept, .. }), "{removal:?}");
    }
}

#[test]
fn only_the_value_true_says_partial_and_a_record_that_cannot_be_read_gets_no_mark() {
    for volume in volumes() {
        let bin = Bin::within(&volume, "value");
        bin.make_folder("f");
        let _ = bin.discard(b"f");
        for (value, is_partial) in [("false", false), ("", false), ("true", true), ("true\r", true)] {
            let text = bin.record("f");
            let kept = text.split("X-Rouge-Partial").next().unwrap();
            fs::write(bin.info().join("f.trashinfo"), format!("{kept}X-Rouge-Partial={value}\n")).unwrap();
            assert_eq!(bin.is_partial("f"), is_partial, "{value:?}");
        }
        // SAFETY: the call takes nothing and cannot fail.
        if unsafe { libc::geteuid() } == 0 {
            continue;
        }
        let record = bin.info().join("f.trashinfo");
        let before = bin.record("f");
        set_mode(&record, 0o200);
        settle();
        let removal = stop_after_one(&bin, &bin.confirm(b"f"));
        set_mode(&record, 0o600);
        assert!(matches!(removal, Removal::Stopped { is_marked: false, .. }), "{removal:?}");
        assert_eq!(bin.record("f"), before);
    }
}

#[test]
fn a_mark_that_cannot_be_written_stops_nothing() {
    for volume in volumes() {
        for why in ["read only", "another link", "too long", "no record"] {
            // SAFETY: the call takes nothing and cannot fail.
            if why == "read only" && unsafe { libc::geteuid() } == 0 {
                continue;
            }
            let bin = Bin::within(&volume, "unmarked");
            bin.make_folder("f");
            let mut f = bin.discard(b"f");
            let record = bin.info().join("f.trashinfo");
            let copy = bin.outside.path(b"copy");
            match why {
                "read only" => set_mode(&record, 0o400),
                "another link" => fs::hard_link(&record, &copy).unwrap(),
                "too long" => {
                    let mut text = bin.record("f");
                    text.push_str(&"#".repeat(64 * 1024 - text.len() - 5));
                    fs::write(&record, text).unwrap();
                }
                _ => {
                    fs::remove_file(&record).unwrap();
                    f.record = None;
                }
            }
            let before = fs::read(&record).ok();
            let removal = stop_after_one(&bin, &f);
            assert!(matches!(removal, Removal::Stopped { removed: 1, is_marked: false, .. }), "{why}: {removal:?}");
            assert_eq!(fs::read(&record).ok(), before, "{why}");
            settle();
            let mut again = bin.confirm(b"f");
            again.record = f.record.clone();
            expect_removed(bin.remove(&again), 5);
            assert!(bin.is_empty(), "{why}");
            if why == "another link" {
                assert_eq!(fs::read(&copy).ok(), before);
            }
        }
    }
}

#[test]
fn the_mark_is_read_after_another_section_and_is_written_once() {
    for volume in volumes() {
        let bin = Bin::within(&volume, "section");
        bin.make_folder("f");
        let _ = bin.discard(b"f");
        fs::write(bin.info().join("f.trashinfo"), format!("{}[Other]\nk=v\n", bin.record("f"))).unwrap();
        for _ in 0..2 {
            settle();
            let removal = stop_after_one(&bin, &bin.confirm(b"f"));
            assert!(matches!(removal, Removal::Stopped { is_marked: true, .. }), "{removal:?}");
            assert!(bin.is_partial("f"));
            assert_eq!(bin.record("f").matches("Partial").count(), 1);
        }
        // Marked before: said also where this call removed nothing.
        let control = RemoveControl::new();
        control.cancel();
        let removal = bin.run(&bin.confirm(b"f"), &control, |_| ());
        assert!(matches!(removal, Removal::Stopped { removed: 0, is_marked: true, .. }), "{removal:?}");
    }
}

#[test]
fn a_folder_of_which_nothing_went_is_not_left_marked() {
    for volume in volumes() {
        // SAFETY: the call takes nothing and cannot fail.
        if unsafe { libc::geteuid() } == 0 {
            println!("as root nothing is refused");
            return;
        }
        let bin = Bin::within(&volume, "uncut");
        bin.make_folder("f");
        let f = bin.discard(b"f");
        let text = bin.record("f");
        let removal = bin.run(&f, &RemoveControl::new(), |step| {
            if step == At::Marked {
                assert!(bin.is_partial("f"));
                for folder in ["f/a", "f/b", "f"] {
                    set_mode(&bin.at(folder), 0o500);
                }
            }
        });
        assert!(matches!(removal, Removal::Failed { error: RemoveError::Other(_) }), "{removal:?}");
        assert_eq!(bin.record("f"), text);
        for folder in ["f", "f/a", "f/b"] {
            set_mode(&bin.at(folder), 0o700);
        }
    }
}

/// A volume with no room, which the runner makes and names: the folder still goes.
#[test]
fn on_a_full_volume_a_folder_still_goes() {
    let Ok(volume) = std::env::var("KIT_TRASH_FULL") else { return };
    let bin = Bin::within(Path::new(&volume), "full");
    bin.make_folder("f");
    bin.make_folder("g");
    let (f, g) = (bin.discard(b"f"), bin.discard(b"g"));
    let mut filler = File::create(bin.outside.path(b"filler")).unwrap();
    for size in [1 << 20, 4096, 1] {
        while filler.write_all(&vec![1; size]).and_then(|()| filler.sync_all()).is_ok() {}
    }
    let removal = stop_after_one(&bin, &f);
    let Removal::Stopped { removed: 1, is_marked, .. } = removal else { panic!("{removal:?}") };
    println!("full volume: marked {is_marked}");
    assert_eq!(bin.is_partial("f"), is_marked);
    expect_removed(bin.remove(&g), 6);
    settle();
    assert!(matches!(bin.remove(&bin.confirm(b"f")), Removal::Removed { .. }));
    assert!(bin.is_empty());
}

#[test]
fn a_folder_too_large_to_list_is_refused_untouched() {
    for volume in volumes() {
        let bin = Bin::within(&volume, "most");
        bin.make_folder("f");
        set_mode(&bin.work.path(b"f").join("a"), 0o500);
        let f = bin.discard(b"f");
        // The item and five entries; a folder with more names than the bound, and levels that add up.
        for most in [2, 5] {
            let removal = remove(bin.trash.dir().as_fd(), &f.name, &f.item, f.record.as_deref(), &RemoveControl::new(), most, |_| ());
            assert!(matches!(removal, Removal::Failed { error: RemoveError::TooMany }), "{removal:?}");
            assert_eq!(tree(&bin.at("f")).len(), 5);
            assert_eq!(bin.mode("f/a"), 0o500);
        }
        // Past the clock step of the permissions that were given back.
        settle();
        expect_removed(bin.remove(&f), 6);
    }
}

#[test]
fn what_the_system_refuses_is_said_and_left() {
    for volume in volumes() {
        let bin = Bin::within(&volume, "refused");
        bin.make_folder("f");
        let f = bin.discard(b"f");
        // The folder `a` can no longer be written to once it is listed.
        let removal = bin.run(&f, &RemoveControl::new(), |step| {
            if step == At::Listed {
                set_mode(&bin.at("f/a"), 0o500);
            }
        });
        // SAFETY: the call takes nothing and cannot fail.
        if unsafe { libc::geteuid() } == 0 {
            println!("as root nothing is refused");
            continue;
        }
        let Removal::Partial { reason: Reason::Other(e), removed, listed, .. } = &removal else { panic!("{removal:?}") };
        assert_eq!((e.raw_os_error(), *removed, *listed), (Some(libc::EACCES), 3, 6));
        assert_eq!(tree(&bin.at("f")), ["a", "a/in"]);
        set_mode(&bin.at("f/a"), 0o700);
    }
}

/// Run by the check below in a process of its own, which ends itself at the step named.
#[test]
fn a_process_that_is_killed() {
    let (Ok(trash), Ok(step)) = (std::env::var("KIT_TRASH_KILL_IN"), std::env::var("KIT_TRASH_KILL_AT")) else {
        return;
    };
    let step = match step.as_str() {
        "compared" => At::Compared,
        "started" => At::Started,
        "marked" => At::Marked,
        "listed" => At::Listed,
        "ending" => At::Ending,
        n => At::Entry(n.parse().unwrap()),
    };
    let folder = File::open(&trash).unwrap();
    let name = OsStr::new("f");
    let item = identity(&Path::new(&trash).join("files"), name).unwrap();
    let record = identity(&Path::new(&trash).join("info"), OsStr::new("f.trashinfo"));
    let removal = remove(folder.as_fd(), name, &item, record.as_deref(), &RemoveControl::new(), MOST_ENTRIES, |now| {
        if now == step {
            // SAFETY: ends this process at once, as a crash does.
            unsafe { libc::kill(libc::getpid(), libc::SIGKILL) };
        }
    });
    panic!("not killed: {removal:?}");
}

fn this_test(name: &str) -> Command {
    let mut command = Command::new(std::env::current_exe().unwrap());
    command.args([name, "--exact", "--nocapture", "--test-threads=1"]);
    command
}

#[test]
fn after_a_kill_at_each_step_the_same_call_removes_the_rest() {
    use std::os::unix::process::ExitStatusExt;
    for volume in volumes() {
        for step in ["compared", "started", "listed", "marked", "0", "1", "2", "3", "4", "5", "ending"] {
            for with_record in [true, false] {
                let bin = Bin::within(&volume, "killed");
                // Others in the same Trash, which nothing may change.
                bin.make_folder("other");
                let _ = bin.discard(b"other");
                bin.work.write(b"more", "more");
                let _ = bin.discard(b"more");
                bin.make_folder("f");
                let _ = bin.discard(b"f");
                if !with_record {
                    fs::remove_file(bin.info().join("f.trashinfo")).unwrap();
                }
                let others = || {
                    let files: Vec<_> = tree(&bin.files()).into_iter().filter(|p| p != "f" && !p.starts_with("f/")).collect();
                    (files, names(&bin.info()).contains(&"other.trashinfo".to_owned()), bin.record("other"), bin.record("more"))
                };
                let before = others();
                let status = this_test("fs::remove::tests::a_process_that_is_killed")
                    .env("KIT_TRASH_KILL_IN", bin.trash.path(b""))
                    .env("KIT_TRASH_KILL_AT", step)
                    .stdout(Stdio::null())
                    .status()
                    .unwrap();
                // A folder without a record has no step of marking, but the hook is there all the same.
                assert_eq!(status.signal(), Some(libc::SIGKILL), "{step}");
                assert_eq!(others(), before, "{step}");
                assert_eq!(names(&bin.trash.path(b"")), ["files", "info"], "{step}");
                let gone: usize = step.parse().unwrap_or(0);
                if step == "ending" {
                    assert!(!bin.at("f").exists());
                    // A record without an item is left: other programs ignore it.
                    assert_eq!(bin.info().join("f.trashinfo").exists(), with_record);
                    continue;
                }
                assert_eq!(tree(&bin.at("f")).len(), 5 - gone, "{step}");
                if with_record {
                    let is_marked = step == "marked" || step.parse::<u64>().is_ok_and(|n| n > 0);
                    assert_eq!(bin.is_partial("f"), is_marked, "{step}");
                }
                settle();
                assert!(matches!(bin.remove(&bin.confirm(b"f")), Removal::Removed { is_record_left: false, .. }), "{step}");
                assert_eq!(others(), before, "{step}");
                assert!(!bin.at("f").exists() && !bin.info().join("f.trashinfo").exists(), "{step}");
            }
        }
    }
}

/// Another program puts the item back, or puts another in its place, while it is removed: round
/// after round, the confirmed item is removed or left, and nothing else is ever lost.
#[test]
fn putting_back_and_replacing_at_the_same_time_lose_nothing_else() {
    const ROUNDS: u64 = 500;
    for volume in volumes() {
        let bin = Bin::within(&volume, "race");
        let go = AtomicU64::new(0);
        let done = AtomicU64::new(0);
        let (mut removed, mut put, mut changed, mut lost) = (0_u64, 0_u64, 0_u64, 0_u64);
        /// Ends the other side's wait, also when a round's assertion failed.
        struct Over<'a>(&'a AtomicU64);
        impl Drop for Over<'_> {
            fn drop(&mut self) {
                self.0.store(u64::MAX, Ordering::Release);
            }
        }
        std::thread::scope(|scope| {
            scope.spawn(|| {
                for round in 1..=ROUNDS {
                    while go.load(Ordering::Acquire) != round {
                        if go.load(Ordering::Acquire) == u64::MAX {
                            return;
                        }
                        std::thread::yield_now();
                    }
                    // From at once to well after the removal has ended.
                    (0..(round * 397 % 60_000)).for_each(|_| std::hint::spin_loop());
                    if round % 2 == 0 {
                        let (trash, work) = (bin.trash.dir(), bin.work.dir());
                        let back = OsString::from(format!("back {round}"));
                        let _ = put_back(trash.as_fd(), OsStr::new("a"), None::<Item<'_>>, work.as_fd(), &back);
                    } else {
                        let new = bin.outside.path(format!("new {round}").as_bytes());
                        fs::write(&new, format!("theirs {round}")).unwrap();
                        fs::rename(&new, bin.at("a")).unwrap();
                    }
                    done.store(round, Ordering::Release);
                }
            });
            let _over = Over(&go);
            for round in 1..=ROUNDS {
                bin.work.write(b"a", &format!("ours {round}"));
                let (work, trash) = (bin.work.dir(), bin.trash.dir());
                let given =
                    move_to_trash(work.as_fd(), OsStr::new("a"), None, trash.as_fd(), OsStr::new("a"), "2026-02-03T04:05:06").unwrap();
                assert_eq!(given, "a");
                let a = bin.confirm(b"a");
                go.store(round, Ordering::Release);
                (0..(round * 53 % 1500)).for_each(|_| std::hint::spin_loop());
                let removal = bin.remove(&a);
                while done.load(Ordering::Acquire) != round {
                    std::thread::yield_now();
                }
                let back = fs::read_to_string(bin.work.path(format!("back {round}").as_bytes())).ok();
                let there = fs::read_to_string(bin.at("a")).ok();
                if round % 2 == 0 {
                    // Put back, or removed: never both, never neither.
                    match removal {
                        Removal::Removed { .. } => {
                            assert_eq!(back, None, "{round}");
                            removed += 1;
                        }
                        _ => {
                            assert_eq!(back, Some(format!("ours {round}")), "{round}: {removal:?}");
                            put += 1;
                        }
                    }
                } else {
                    // The other program's file stays, but in the last moment between the comparison
                    // and the removal, which the system has no call to close (the page).
                    match there {
                        Some(there) => assert_eq!(there, format!("theirs {round}")),
                        None => {
                            assert!(matches!(removal, Removal::Removed { .. }), "{round}: {removal:?}");
                            lost += 1;
                        }
                    }
                    changed += u64::from(!matches!(removal, Removal::Removed { .. }));
                }
                let _ = fs::remove_file(bin.at("a"));
                let _ = fs::remove_file(bin.info().join("a.trashinfo"));
            }
        });
        println!(
            "race on {}: removed first {removed}, put back first {put}, replacement came first {changed}, lost in the last moment {lost}",
            volume.display()
        );
        // The other's rename holds the folder while it runs: a removal that has compared waits for it
        // and then removes what came.
        assert!(lost < ROUNDS / 4, "more than the last moment");
        assert!(removed > 0 && put > 0, "both orders happen");
    }
}

fn now_ns() -> u64 {
    let mut time = libc::timespec { tv_sec: 0, tv_nsec: 0 };
    // SAFETY: the call writes one `timespec`.
    assert_eq!(unsafe { libc::clock_gettime(libc::CLOCK_MONOTONIC, &raw mut time) }, 0);
    time.tv_sec as u64 * 1_000_000_000 + time.tv_nsec as u64
}

/// Run by the check below in a process of its own: adds files to the folder it has open until the
/// folder is gone, and says when it began to make each.
#[test]
fn a_process_that_keeps_adding() {
    let Ok(folder) = std::env::var("KIT_TRASH_ADD_TO") else { return };
    let held = File::open(folder).unwrap();
    let out = std::io::stdout();
    for i in 0..1000 {
        let began = now_ns();
        let name = std::ffi::CString::new(format!("n{began}")).unwrap();
        // SAFETY: the name is NUL-terminated; a descriptor returned is closed at once.
        let fd = unsafe { libc::openat(held.as_raw_fd(), name.as_ptr(), libc::O_WRONLY | libc::O_CREAT | libc::O_EXCL, 0o600) };
        if fd < 0 {
            break;
        }
        // SAFETY: just opened.
        unsafe { libc::close(fd) };
        writeln!(out.lock(), "added {began}").unwrap();
        if i == 0 {
            writeln!(out.lock(), "ready").unwrap();
        }
        std::thread::sleep(Duration::from_micros(300));
    }
}

#[test]
fn another_process_that_adds_all_the_while_loses_nothing_added_after_the_start() {
    for volume in volumes() {
        let mut after = 0;
        for round in 0..6 {
            let bin = Bin::within(&volume, "adding");
            bin.make_folder("f");
            for i in 0..200 {
                fs::write(bin.work.path(b"f").join(format!("old {i}")), "x").unwrap();
            }
            let f = bin.discard(b"f");
            let mut child = this_test("fs::remove::tests::a_process_that_keeps_adding")
                .env("KIT_TRASH_ADD_TO", bin.at("f"))
                .stdout(Stdio::piped())
                .spawn()
                .unwrap();
            let mut lines = std::io::BufReader::new(child.stdout.take().unwrap()).lines().map(Result::unwrap);
            lines.by_ref().find(|l| l.ends_with("ready")).expect("the other process started");
            settle();
            let ready = AtomicBool::new(false);
            let mut start = 0;
            let (removal, added) = std::thread::scope(|scope| {
                let reader =
                    scope.spawn(|| lines.by_ref().filter_map(|l| l.strip_prefix("added ")?.parse::<u64>().ok()).collect::<Vec<_>>());
                let removal = bin.run(&f, &RemoveControl::new(), |step| {
                    if step == At::Started {
                        start = now_ns();
                        ready.store(true, Ordering::Relaxed);
                        std::thread::sleep(Duration::from_millis(5));
                    }
                });
                (removal, reader.join().unwrap())
            });
            child.wait().unwrap();
            let kept = if bin.at("f").is_dir() { names(&bin.at("f")) } else { Vec::new() };
            for began in added.iter().filter(|&&began| began > start) {
                assert!(kept.contains(&format!("n{began}")), "round {round}: added after the start and gone: {removal:?}");
                after += 1;
            }
            assert!(!kept.iter().any(|n| n.starts_with("old")), "round {round}: {removal:?}");
        }
        println!("adding on {}: {after} files added after a start, all kept", volume.display());
        assert!(after > 0);
    }
}

/// A folder mounted inside the item: needs a mount of its own, which the check makes in a
/// namespace of its own where the system lets it.
#[test]
fn what_is_mounted_inside_is_left_alone() {
    let Ok(at) = std::env::var("KIT_TRASH_MOUNTS_IN") else {
        let scratch = Scratch::new("mounts");
        let made = Command::new("unshare").args(["--user", "--map-root-user", "--mount", "true"]).status();
        let is_root = unsafe { libc::geteuid() } == 0;
        let ways: [&[&str]; 2] = [&["--user", "--map-root-user", "--mount"], &["--mount"]];
        let way = if made.is_ok_and(|s| s.success()) {
            ways[0]
        } else if is_root {
            ways[1]
        } else {
            println!("skipped: no mounts for this process");
            return;
        };
        let status = Command::new("unshare")
            .args(way)
            .arg(std::env::current_exe().unwrap())
            .args(["fs::remove::tests::what_is_mounted_inside_is_left_alone", "--exact", "--nocapture"])
            .env("KIT_TRASH_MOUNTS_IN", scratch.path(b""))
            .status()
            .unwrap();
        assert!(status.success());
        return;
    };
    let bin = Bin::within(Path::new(&at), "mounted");
    fs::write(bin.outside.path(b"precious"), "keep me").unwrap();
    bin.make_folder("f");
    fs::write(bin.work.path(b"f").join("bound-file"), "").unwrap();
    let f = bin.discard(b"f");
    let bind = |from: &Path, to: &Path| {
        let status = Command::new("mount").arg("--bind").arg(from).arg(to).status().unwrap();
        assert!(status.success());
    };
    // `info` as a mount of the same file system: no part of the Trash is reached across one.
    let info = bin.outside.path(b"info");
    fs::create_dir(&info).unwrap();
    fs::rename(bin.info().join("f.trashinfo"), info.join("f.trashinfo")).unwrap();
    bind(&info, &bin.info());
    let mounted = bin.confirm(b"f");
    assert!(matches!(bin.remove(&mounted), Removal::Failed { error: RemoveError::NoTrash }));
    assert!(Command::new("umount").arg(bin.info()).status().unwrap().success());
    fs::rename(info.join("f.trashinfo"), bin.info().join("f.trashinfo")).unwrap();
    fs::remove_dir(info).unwrap();
    bind(&bin.outside.path(b""), &bin.at("f/a"));
    bind(&bin.outside.path(b"precious"), &bin.at("f/bound-file"));
    let removal = bin.remove(&f);
    println!("mounts inside: {removal:?}");
    assert!(matches!(removal, Removal::Partial { reason: Reason::OtherVolume, .. }), "{removal:?}");
    assert_eq!(bin.outside.read(b"precious").as_deref(), Some("keep me"));
    assert_eq!(tree(&bin.at("f")), ["a", "a/precious", "bound-file"]);
    for mounted in ["f/a", "f/bound-file"] {
        assert!(Command::new("umount").arg(bin.at(mounted)).status().unwrap().success());
    }
}

/// A btrfs subvolume inside an item is the same file system, not a mount: it goes with the rest.
#[test]
fn a_subvolume_inside_goes_too() {
    /// `struct btrfs_ioctl_vol_args`, and `BTRFS_IOC_SUBVOL_CREATE`, from `<linux/btrfs.h>`.
    #[repr(C)]
    struct VolumeArgs {
        fd: i64,
        name: [u8; 4088],
    }
    const CREATE: u32 = 0x5000_940E;
    for volume in volumes() {
        let bin = Bin::within(&volume, "subvolume");
        bin.make_folder("f");
        let parent = File::open(bin.work.path(b"f")).unwrap();
        let mut args = VolumeArgs { fd: 0, name: [0; 4088] };
        args.name[..3].copy_from_slice(b"sub");
        // SAFETY: the call reads the struct, which is of the size in its number.
        if unsafe { libc::ioctl(parent.as_raw_fd(), CREATE as _, &raw const args) } != 0 {
            continue;
        }
        println!("a subvolume on {}", volume.display());
        fs::create_dir_all(bin.work.path(b"f").join("sub/deeper")).unwrap();
        fs::write(bin.work.path(b"f").join("sub/deeper/in"), "x").unwrap();
        let f = bin.discard(b"f");
        expect_removed(bin.remove(&f), 9);
        assert!(bin.is_empty());
    }
}

#[test]
fn an_item_with_the_longest_name_keeps_it_and_can_be_removed() {
    for volume in volumes() {
        let bin = Bin::within(&volume, "long");
        let name = "n".repeat(255);
        fs::write(bin.at(&name), "x").unwrap();
        settle();
        let what = bin.confirm(name.as_bytes());
        let control = RemoveControl::new();
        let removal = bin.run(&what, &control, |step| {
            if step == At::Started {
                control.cancel();
            }
        });
        assert!(matches!(removal, Removal::Stopped { .. }), "{removal:?}");
        assert_eq!(names(&bin.files()), [name.as_str()]);
        expect_removed(bin.remove(&what), 1);
    }
}

/// Files of a computer whose clock was once ahead have a time of change that has not come yet. They
/// were there before, so they go; what is added after the start still stays.
#[test]
fn a_file_from_a_clock_that_was_ahead_goes() {
    for volume in volumes() {
        let bin = Bin::within(&volume, "ahead");
        bin.make_folder("f");
        let f = bin.discard(b"f");
        let number = |path: &str| fs::symlink_metadata(bin.at(path)).unwrap().ino();
        AHEAD.with_borrow_mut(|ahead| *ahead = vec![number("f/top"), number("f/a"), number("f/a/in")]);
        let held = File::open(bin.at("f")).unwrap();
        let through = PathBuf::from(format!("/proc/self/fd/{}", held.as_raw_fd()));
        let removal = bin.run(&f, &RemoveControl::new(), |step| {
            if step == At::Started {
                settle();
                fs::write(through.join("new"), "new").unwrap();
            }
        });
        AHEAD.with_borrow_mut(Vec::clear);
        assert!(matches!(removal, Removal::Partial { reason: Reason::Kept, removed: 5, listed: 6, .. }), "{removal:?}");
        assert_eq!(tree(&bin.at("f")), ["new"]);
    }
}

/// The kind of file system a folder is on.
fn kind_of(folder: &Path) -> String {
    let path = std::ffi::CString::new(folder.as_os_str().as_bytes()).unwrap();
    // SAFETY: the path is NUL-terminated; the call writes one `statfs`.
    let mut stat: libc::statfs = unsafe { std::mem::zeroed() };
    assert_eq!(unsafe { libc::statfs(path.as_ptr(), &raw mut stat) }, 0);
    #[allow(clippy::unnecessary_cast)]
    match stat.f_type as u32 {
        0xEF53 => "ext4".into(),
        0x9123_683E => "btrfs".into(),
        0x0102_1994 => "tmpfs".into(),
        other => format!("{other:#x}"),
    }
}

fn changed(file: &Path) -> (i64, i64) {
    let m = fs::symlink_metadata(file).unwrap();
    (m.ctime(), m.ctime_nsec())
}

/// Keeps changing a file and asking its time, which is what has a kernel give finer times.
fn hammer(file: &Path, until: &AtomicBool) {
    while !until.load(Ordering::Relaxed) {
        fs::write(file, "x").unwrap();
        let _ = changed(file);
    }
}

/// Run by the check below in a process of its own: for each start it is told, changes files at once
/// and counts those whose time of change is before the start.
#[test]
fn a_process_that_changes_after_the_start() {
    let Ok(folder) = std::env::var("KIT_TRASH_CLOCK_IN") else { return };
    let folder = PathBuf::from(folder);
    let is_over = AtomicBool::new(false);
    std::thread::scope(|scope| {
        scope.spawn(|| hammer(&folder.join("theirs"), &is_over));
        for (round, line) in std::io::stdin().lines().enumerate() {
            let line = line.unwrap();
            let (seconds, nanos) = line.split_once(' ').unwrap();
            let start: (i64, i64) = (seconds.parse().unwrap(), nanos.parse().unwrap());
            let at = |name: &str| folder.join(name);
            fs::write(at("written"), "more").unwrap();
            fs::write(at(&format!("new {round}")), "new").unwrap();
            fs::rename(at("here"), at("there")).unwrap();
            set_mode(&at("mode"), 0o600);
            let older = [at("written"), at(&format!("new {round}")), at("there"), at("mode")].iter().filter(|f| changed(f) < start).count();
            println!("older {older}");
            fs::rename(at("there"), at("here")).unwrap();
            fs::remove_file(at(&format!("new {round}"))).unwrap();
        }
        is_over.store(true, Ordering::Relaxed);
    });
}

/// What is changed after the start never has a time of change before it, on each file system.
#[test]
fn nothing_changed_after_the_start_has_an_earlier_time() {
    const ROUNDS: u32 = 3000;
    for volume in volumes() {
        let bin = Bin::within(&volume, "clock");
        let folder = bin.work.path(b"");
        for name in ["written", "here", "mode"] {
            bin.work.write(name.as_bytes(), "x");
        }
        let mut child = this_test("fs::remove::tests::a_process_that_changes_after_the_start")
            .env("KIT_TRASH_CLOCK_IN", &folder)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let mut to = child.stdin.take().unwrap();
        let mut lines = std::io::BufReader::new(child.stdout.take().unwrap()).lines().map(Result::unwrap);
        let files = File::open(bin.files()).unwrap();
        let is_over = AtomicBool::new(false);
        let older = std::thread::scope(|scope| {
            scope.spawn(|| hammer(&bin.work.path(b"ours"), &is_over));
            let mut older = 0;
            for _ in 0..ROUNDS {
                let start = volume_now(&files).unwrap();
                writeln!(to, "{} {}", start.0, start.1).unwrap();
                let answer = lines.by_ref().find_map(|l| l.split_once("older ").map(|(_, n)| n.parse::<u32>().unwrap()));
                older += answer.expect("the other process answered");
            }
            is_over.store(true, Ordering::Relaxed);
            older
        });
        drop(to);
        child.wait().unwrap();
        println!("clock on {} ({}): {ROUNDS} starts, {older} later changes with an earlier time", kind_of(&volume), volume.display());
        assert_eq!(older, 0, "{}", volume.display());
    }
}

/// How long it takes, beside `rm -r`: run by hand, on the folder `KIT_TRASH_MEASURE` names.
#[test]
#[ignore = "a measurement"]
fn measure() {
    let volume = PathBuf::from(std::env::var_os("KIT_TRASH_MEASURE").expect("the folder to measure in"));
    let flat = |at: &Path| {
        for i in 0..100_000 {
            File::create(at.join(i.to_string())).unwrap();
        }
    };
    // 100,000 files in 500 folders ten deep, 20 at each level: as a tree of sources or packages.
    let ordinary = |at: &Path| {
        for package in 0..500 {
            let mut folder = at.join(format!("package-{package}"));
            for level in 0..10 {
                fs::create_dir(&folder).unwrap();
                for file in 0..20 {
                    File::create(folder.join(format!("module-{file}.js"))).unwrap();
                }
                folder.push(format!("level-{level}"));
            }
        }
    };
    // The same, all the files at the tenth level.
    let bottom = |at: &Path| {
        for package in 0..500 {
            let folder = at.join(format!("package-{package}/a/b/c/d/e/f/g/h/i"));
            fs::create_dir_all(&folder).unwrap();
            for file in 0..200 {
                File::create(folder.join(format!("module-{file}.js"))).unwrap();
            }
        }
    };
    let deep = |at: &Path| {
        let mut folder = at.to_path_buf();
        for _ in 0..1000 {
            fs::write(folder.join("f"), "x").unwrap();
            folder.push("d");
            fs::create_dir(&folder).unwrap();
        }
    };
    type Make<'a> = &'a dyn Fn(&Path);
    let kinds: [(&str, Make); 4] =
        [("100000 ten deep", &ordinary), ("100000 at the tenth", &bottom), ("100000 in one folder", &flat), ("1000 levels", &deep)];
    let sync = || assert!(Command::new("sync").status().unwrap().success());
    for (kind, make) in kinds {
        for round in 0..3 {
            let bin = Bin::within(&volume, "measure");
            for name in ["f", "g"] {
                fs::create_dir(bin.work.path(name.as_bytes())).unwrap();
                make(&bin.work.path(name.as_bytes()));
            }
            let f = bin.discard(b"f");
            sync();
            let start = std::time::Instant::now();
            let removal = bin.remove(&f);
            let ours = start.elapsed();
            assert!(matches!(removal, Removal::Removed { .. }), "{removal:?}");
            sync();
            let start = std::time::Instant::now();
            assert!(Command::new("rm").arg("-r").arg(bin.work.path(b"g")).status().unwrap().success());
            let rm = start.elapsed();
            println!(
                "MEASURE {} {kind} {round}: ours {} ms, rm -r {} ms, {:.1} times",
                volume.display(),
                ours.as_millis(),
                rm.as_millis(),
                ours.as_secs_f64() / rm.as_secs_f64()
            );
        }
    }
}

/// TEMPORARY: emptying 1,000 small items, without and with the sync of `files`.
#[test]
#[ignore = "a measurement"]
fn measure_items() {
    let volume = PathBuf::from(std::env::var_os("KIT_TRASH_MEASURE").expect("the folder to measure in"));
    for (round, is_synced) in [false, true, false, true, false, true].into_iter().enumerate() {
        // SAFETY: this check runs alone in its process.
        unsafe {
            if is_synced {
                std::env::remove_var("KIT_TRASH_NO_SYNC");
            } else {
                std::env::set_var("KIT_TRASH_NO_SYNC", "1");
            }
        }
        let bin = Bin::within(&volume, "items");
        let (work, trash) = (bin.work.dir(), bin.trash.dir());
        for i in 0..1000 {
            let name = i.to_string();
            bin.work.write(name.as_bytes(), "small");
            move_to_trash(work.as_fd(), OsStr::new(&name), None, trash.as_fd(), OsStr::new(&name), "2026-02-03T04:05:06").unwrap();
        }
        settle();
        let items: Vec<_> = (0..1000).map(|i| bin.confirm(i.to_string().as_bytes())).collect();
        assert!(Command::new("sync").status().unwrap().success());
        let start = std::time::Instant::now();
        for item in &items {
            expect_removed(bin.remove(item), 1);
        }
        println!("MEASURE 1000 items {round} synced {is_synced}: {} ms", start.elapsed().as_millis());
    }
}

/// TEMPORARY: a folder and a file on a btrfs volume with no room for metadata.
#[test]
#[ignore = "a measurement"]
fn metadata_full() {
    let bin = Bin::within(Path::new(&std::env::var_os("KIT_TRASH_META").expect("the volume")), "meta");
    bin.make_folder("f");
    bin.work.write(b"one", "1");
    let (f, one) = (bin.discard(b"f"), bin.discard(b"one"));
    let mut filler = File::create(bin.outside.path(b"filler")).unwrap();
    for size in [1 << 20, 4096] {
        while filler.write_all(&vec![1; size]).and_then(|()| filler.sync_all()).is_ok() {}
    }
    let mut made = 0;
    let error = loop {
        if let Err(e) = fs::write(bin.outside.path(format!("small-{made}").as_bytes()), [1; 2000]) {
            break e;
        }
        made += 1;
    };
    println!("META full after {made} small files: {error}");
    println!("META chmod of a folder: {:?}", volume_now(&File::open(bin.files()).unwrap()));
    println!("META folder: {:?}", bin.remove(&f));
    println!("META file: {:?}", bin.remove(&one));
}
