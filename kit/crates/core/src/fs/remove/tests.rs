//! Every path here is made by the check, inside a folder of its own under the temporary folder, the
//! memory file system or the build folder. No real Trash and no home folder is opened.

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
use super::linux::{AHEAD, At, remove};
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

    fn removing(&self) -> PathBuf {
        self.trash.path(b"removing")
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
        remove(self.trash.dir().as_fd(), &what.name, &what.item, what.record.as_deref(), control, at)
    }

    fn remove(&self, what: &Confirmed) -> Removal {
        self.run(what, &RemoveControl::new(), |_| ())
    }

    fn recover(&self) -> Recovery {
        recover_trash_removals(self.trash.dir().as_fd()).unwrap()
    }

    fn is_empty(&self) -> bool {
        names(&self.files()).is_empty() && names(&self.info()).is_empty() && names(&self.removing()).is_empty()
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
    // A path of 6 KB: longer than one call takes. (AppArmor refuses to make one over 8 KB.)
    const DEEP: u64 = 3000;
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
            assert!(matches!(bin.remove(&what), Removal::Changed { now: Some(_) }));
        }
        assert_eq!(names(&bin.files()), ["a", "a 2", "b"]);
        expect_removed(bin.remove(&first), 1);
        assert_eq!(names(&bin.files()), ["a 2", "b"]);
        assert_eq!(names(&bin.info()), ["a 2.trashinfo", "b.trashinfo"]);
        assert!(matches!(bin.remove(&first), Removal::Missing));

        // Replaced under its name.
        fs::write(bin.at("new"), "new").unwrap();
        fs::rename(bin.at("new"), bin.at("b")).unwrap();
        assert!(matches!(bin.remove(&b), Removal::Changed { .. }));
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
    let bin = Bin::within(&volumes()[0], "links");
    bin.work.write(b"a", "a");
    let a = bin.discard(b"a");
    symlink(bin.outside.path(b""), bin.removing()).unwrap();
    assert!(matches!(bin.remove(&a), Removal::Failed { error: RemoveError::NoTrash, .. }));
    assert_eq!(names(&bin.files()), ["a"]);
    assert!(names(&bin.outside.path(b"")).is_empty());
}

#[test]
fn what_takes_the_name_right_before_the_move_is_given_back() {
    for volume in volumes() {
        let bin = Bin::within(&volume, "swapped");
        bin.work.write(b"a", "confirmed");
        let a = bin.discard(b"a");
        let removal = bin.run(&a, &RemoveControl::new(), |step| {
            if step == At::Compared {
                fs::rename(bin.at("a"), bin.outside.path(b"taken")).unwrap();
                fs::write(bin.at("a"), "not asked about").unwrap();
            }
        });
        assert!(matches!(&removal, Removal::Changed { now: Some(now) } if now == "a"), "{removal:?}");
        assert_eq!(fs::read_to_string(bin.at("a")).unwrap(), "not asked about");
        assert_eq!(bin.outside.read(b"taken").as_deref(), Some("confirmed"));
        assert!(names(&bin.removing()).is_empty());
    }
}

#[test]
fn what_comes_into_a_folder_after_the_start_stays() {
    for volume in volumes() {
        // Before the list is made, and after it.
        for when in [At::Aside, At::Listed] {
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
                }
            });
            let Removal::Partial { now, reason: Reason::Kept, .. } = &removal else { panic!("{when:?}: {removal:?}") };
            assert_eq!(now.as_deref(), Some(OsStr::new("f")), "{when:?}");
            assert_eq!(fs::read_to_string(bin.at("f/new")).unwrap(), "new");
            assert_eq!(fs::read_to_string(bin.at("f/a/new")).unwrap(), "new in a folder");
            assert_eq!(fs::read_to_string(bin.at("f/top")).unwrap(), "written after");
            assert_eq!(fs::read_to_string(bin.at("f/b/old")).unwrap(), "moved in");
            assert!(bin.is_partial("f"));
            assert_eq!(identity(&bin.info(), OsStr::new("f.trashinfo")), f.record);
            assert!(names(&bin.removing()).is_empty());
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

#[test]
fn a_folder_with_something_kept_takes_its_record_to_a_free_name() {
    for volume in volumes() {
        let bin = Bin::within(&volume, "carried");
        bin.make_folder("f");
        let f = bin.discard(b"f");
        let removal = bin.run(&f, &RemoveControl::new(), |step| {
            if step == At::Listed {
                fs::write(bin.removing().join("f/late"), "late").unwrap();
                fs::write(bin.at("f"), "somebody's").unwrap();
                fs::write(bin.info().join("f 2.trashinfo"), "somebody's record").unwrap();
            }
        });
        let Removal::Partial { now: Some(now), .. } = &removal else { panic!("{removal:?}") };
        assert_eq!(now, "f 3");
        assert_eq!(names(&bin.files()), ["f", "f 3"]);
        assert_eq!(names(&bin.info()), ["f 2.trashinfo", "f 3.trashinfo"]);
        assert_eq!(identity(&bin.info(), OsStr::new("f 3.trashinfo")), f.record);
        assert_eq!(fs::read_to_string(bin.at("f")).unwrap(), "somebody's");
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
                if step == stop_at.map_or(At::Aside, At::Entry) {
                    control.cancel();
                }
            });
            // The entry it was stopped before still goes.
            let gone = stop_at.map_or(0, |n| n + 1);
            let Removal::Stopped { now: Some(now), removed, .. } = &removal else { panic!("{removal:?}") };
            assert_eq!((now.as_os_str(), *removed), (OsStr::new("f"), gone));
            assert_eq!(tree(&bin.at("f")).len() as u64, 5 - gone);
            assert_eq!(bin.is_partial("f"), stop_at.is_some());
            assert!(names(&bin.removing()).is_empty());
            if bin.at("f/a").is_dir() {
                assert_eq!(fs::metadata(bin.at("f/a")).unwrap().mode() & 0o777, 0o500);
            }
            settle();
            assert!(matches!(bin.remove(&bin.confirm(b"f")), Removal::Removed { .. }));
            assert!(bin.is_empty());
        }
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
                set_mode(&bin.removing().join("f/a"), 0o500);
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
        "aside" => At::Aside,
        "listed" => At::Listed,
        "ending" => At::Ending,
        n => At::Entry(n.parse().unwrap()),
    };
    let folder = File::open(&trash).unwrap();
    let name = OsStr::new("f");
    let item = identity(&Path::new(&trash).join("files"), name).unwrap();
    let record = identity(&Path::new(&trash).join("info"), OsStr::new("f.trashinfo"));
    let removal = remove(folder.as_fd(), name, &item, record.as_deref(), &RemoveControl::new(), |now| {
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
fn after_a_kill_at_each_step_recovery_shows_what_is_left_and_removes_nothing() {
    use std::os::unix::process::ExitStatusExt;
    for volume in volumes() {
        for step in ["compared", "aside", "listed", "0", "1", "2", "3", "4", "5", "ending"] {
            for with_record in [true, false] {
                let bin = Bin::within(&volume, "killed");
                bin.make_folder("f");
                let _ = bin.discard(b"f");
                if !with_record {
                    fs::remove_file(bin.info().join("f.trashinfo")).unwrap();
                }
                let status = this_test("fs::remove::tests::a_process_that_is_killed")
                    .env("KIT_TRASH_KILL_IN", bin.trash.path(b""))
                    .env("KIT_TRASH_KILL_AT", step)
                    .stdout(Stdio::null())
                    .status()
                    .unwrap();
                assert_eq!(status.signal(), Some(libc::SIGKILL), "{step}");
                let count = || {
                    let aside = if bin.removing().join("f").exists() { tree(&bin.removing()).len() } else { 0 };
                    aside + if bin.at("f").exists() { tree(&bin.files()).len() } else { 0 }
                };
                let before = count();
                let Recovery::Done(recovered) = bin.recover() else { panic!("busy") };
                assert_eq!(count(), before, "{step}: recovery removes nothing");
                assert!(names(&bin.removing()).is_empty(), "{step}");
                let is_aside = !matches!(step, "compared" | "ending");
                assert_eq!(recovered.len(), usize::from(is_aside), "{step}");
                let is_there = step != "ending";
                assert_eq!(bin.at("f").exists(), is_there, "{step}");
                // Nothing is removed before the first step at an entry, five entries after it.
                let gone: usize = step.parse().unwrap_or(0);
                if is_there {
                    assert_eq!(tree(&bin.at("f")).len(), 5 - gone, "{step}");
                }
                if with_record {
                    assert_eq!(names(&bin.info()), ["f.trashinfo"], "{step}");
                    // Marked before the first entry goes, so also where the kill came right after.
                    assert_eq!(bin.is_partial("f"), gone > 0 || step == "ending", "{step}");
                }
                if is_there {
                    settle();
                    assert!(matches!(bin.remove(&bin.confirm(b"f")), Removal::Removed { .. }), "{step}");
                    assert!(bin.is_empty(), "{step}");
                }
            }
        }
    }
}

#[test]
fn recovery_keeps_off_a_removal_that_runs_and_finds_a_free_name() {
    for volume in volumes() {
        let bin = Bin::within(&volume, "recover");
        bin.make_folder("f");
        let f = bin.discard(b"f");
        expect_removed(
            bin.run(&f, &RemoveControl::new(), |step| {
                if step == At::Aside {
                    assert!(matches!(bin.recover(), Recovery::Busy));
                }
            }),
            6,
        );
        // Left behind, and its name taken since.
        bin.make_folder("f");
        let f = bin.discard(b"f");
        fs::rename(bin.at("f"), bin.removing().join("f")).unwrap();
        fs::write(bin.at("f"), "somebody's").unwrap();
        let Recovery::Done(recovered) = bin.recover() else { panic!("busy") };
        assert_eq!(recovered, [Recovered { name: "f".into(), now: Some("f 2".into()) }]);
        assert_eq!(names(&bin.info()), ["f 2.trashinfo"]);
        assert_eq!(identity(&bin.info(), OsStr::new("f 2.trashinfo")), f.record);
        assert_eq!(identity(&bin.files(), OsStr::new("f 2")), Some(f.item));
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
        let (mut removed, mut put, mut changed) = (0_u64, 0_u64, 0_u64);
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
                    (0..(round * 37 % 2000)).for_each(|_| std::hint::spin_loop());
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
                let given = move_to_trash(work.as_fd(), OsStr::new("a"), None, trash.as_fd(), OsStr::new("a"), "2026-02-03T04:05:06").unwrap();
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
                    // The other program's file is never removed, whenever it came.
                    assert_eq!(there, Some(format!("theirs {round}")), "{round}: {removal:?}");
                    changed += u64::from(!matches!(removal, Removal::Removed { .. }));
                }
                assert!(names(&bin.removing()).is_empty(), "{round}: {removal:?}");
                let _ = fs::remove_file(bin.at("a"));
                let _ = fs::remove_file(bin.info().join("a.trashinfo"));
            }
        });
        println!("race on {}: removed first {removed}, put back first {put}, replacement came first {changed}", volume.display());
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
                let reader = scope.spawn(|| lines.by_ref().filter_map(|l| l.strip_prefix("added ")?.parse::<u64>().ok()).collect::<Vec<_>>());
                let removal = bin.run(&f, &RemoveControl::new(), |step| {
                    if step == At::Aside {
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
        let way = if made.is_ok_and(|s| s.success()) { ways[0] } else if is_root { ways[1] } else {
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
            if step == At::Aside {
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
            if step == At::Aside {
                settle();
                fs::write(through.join("new"), "new").unwrap();
            }
        });
        AHEAD.with_borrow_mut(Vec::clear);
        assert!(matches!(removal, Removal::Partial { reason: Reason::Kept, removed: 5, listed: 6, .. }), "{removal:?}");
        assert_eq!(tree(&bin.at("f")), ["new"]);
    }
}

#[test]
fn recovery_does_not_give_an_item_the_record_of_another() {
    for volume in volumes() {
        for is_said in [true, false] {
            let bin = Bin::within(&volume, "anothers");
            bin.work.write(b"a", "mine");
            let a = bin.discard(b"a");
            fs::rename(bin.at("a"), bin.removing().join("a")).or_else(|_| {
                fs::create_dir(bin.removing())?;
                fs::rename(bin.at("a"), bin.removing().join("a"))
            })
            .unwrap();
            let other = if is_said { "X-Rouge-Item=0102\n" } else { "" };
            let text = format!("[Trash Info]\nPath=other\nDeletionDate=2026-02-03T04:05:06\n{other}");
            fs::write(bin.info().join("a.trashinfo"), &text).unwrap();
            let Recovery::Done(recovered) = bin.recover() else { panic!("busy") };
            // One that names no item is left as the item's.
            let now = if is_said { "a 2" } else { "a" };
            assert_eq!(recovered, [Recovered { name: "a".into(), now: Some(now.into()) }]);
            assert_eq!(identity(&bin.files(), OsStr::new(now)), Some(a.item));
            assert_eq!(names(&bin.info()), ["a.trashinfo"]);
            assert_eq!(fs::read_to_string(bin.info().join("a.trashinfo")).unwrap(), text);
        }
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
    // As packages of JavaScript lie: 500 folders of 4, each of 49 files.
    let packages = |at: &Path| {
        for package in 0..500 {
            for part in 0..4 {
                let folder = at.join(format!("package-{package}/part-{part}"));
                fs::create_dir_all(&folder).unwrap();
                for file in 0..49 {
                    File::create(folder.join(format!("module-{file}.js"))).unwrap();
                }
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
    let kinds: [(&str, Make); 3] = [("100000 in one folder", &flat), ("100000 as packages", &packages), ("1000 levels", &deep)];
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
            println!("MEASURE {} {kind} {round}: ours {} ms, rm -r {} ms, {:.1} times", volume.display(), ours.as_millis(), rm.as_millis(), ours.as_secs_f64() / rm.as_secs_f64());
        }
    }
}
