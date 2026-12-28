//! The program on real btrfs file systems, on loop devices. Needs root,
//! mkfs.btrfs and btrfs, so `cargo test` leaves it out ("ignored"):
//!
//!     sudo -E cargo test --test root -- --ignored --test-threads=1
//!
//! `TMPDIR` says where the images go (sparse, about 2 GiB written each).

use std::fs;
use std::os::unix::fs::MetadataExt;
use std::path::PathBuf;
use std::process::Command;

fn sh(program: &str, args: &[&str]) -> String {
    let o = Command::new(program)
        .args(args)
        .output()
        .unwrap_or_else(|e| panic!("{program}: {e}"));
    assert!(
        o.status.success(),
        "{program} {args:?}: {}",
        String::from_utf8_lossy(&o.stderr)
    );
    String::from_utf8_lossy(&o.stdout).into_owned()
}

/// A new file system, its top level on `top`, `@machine` on `sub`.
struct Fs {
    dir: PathBuf,
}

impl Fs {
    fn new(name: &str, gib: u64) -> Fs {
        let dir = std::env::temp_dir().join(format!("metadata-room-{name}-{}", std::process::id()));
        fs::create_dir_all(dir.join("top")).unwrap();
        fs::create_dir_all(dir.join("sub")).unwrap();
        let fs = Fs { dir };
        fs::File::create(fs.path("img")).unwrap().set_len(gib << 30).unwrap();
        sh("mkfs.btrfs", &["-q", "--sectorsize", "4096", &fs.path("img")]);
        fs.mount();
        sh("btrfs", &["-q", "subvolume", "create", &fs.path("top/@machine")]);
        sh(
            "mount",
            &["-o", "loop,subvol=@machine", &fs.path("img"), &fs.path("sub")],
        );
        fs
    }

    fn path(&self, p: &str) -> String {
        self.dir.join(p).to_str().unwrap().to_owned()
    }

    fn mount(&self) {
        sh("mount", &["-o", "loop", &self.path("img"), &self.path("top")]);
    }

    fn remount(&self) {
        sh("umount", &[&self.path("sub")]);
        sh("umount", &[&self.path("top")]);
        sh("btrfs", &["check", "--readonly", &self.path("img")]);
        self.mount();
        sh(
            "mount",
            &["-o", "loop,subvol=@machine", &self.path("img"), &self.path("sub")],
        );
    }

    /// The program's line, on the subvolume's mount or the top level's.
    fn run(&self, on: &str) -> String {
        sh(env!("CARGO_BIN_EXE_rouge-metadata-room"), &[&self.path(on)])
    }

    /// The block of each anchor's tree, as the disk has it.
    fn anchor_blocks(&self) -> Vec<(String, String)> {
        let mut names: Vec<_> = fs::read_dir(self.dir.join("top/metadata-room"))
            .unwrap()
            .map(|e| e.unwrap().file_name().into_string().unwrap())
            .collect();
        names.sort();
        let block = |name: String| {
            let path = self.path(&format!("top/metadata-room/{name}"));
            assert!(fs::read_dir(&path).unwrap().next().is_none(), "an anchor is empty");
            let id = sh("btrfs", &["inspect-internal", "rootid", &path]);
            let tree = sh(
                "btrfs",
                &["inspect-internal", "dump-tree", "-t", id.trim(), &self.path("img")],
            );
            let leaf = tree
                .lines()
                .find_map(|l| l.strip_prefix("leaf "))
                .expect("a tree of one leaf");
            (name, leaf.split(' ').next().unwrap().to_owned())
        };
        names.into_iter().map(block).collect()
    }

    fn metadata(&self) -> u64 {
        let usage = sh("btrfs", &["filesystem", "usage", "-b", &self.path("top")]);
        let line = usage
            .lines()
            .find(|l| l.starts_with("Metadata,"))
            .expect("a metadata line");
        line.split("Size:")
            .nth(1)
            .unwrap()
            .split(',')
            .next()
            .unwrap()
            .parse()
            .unwrap()
    }

    fn filler(&self) -> bool {
        self.dir.join("top/metadata-room/fill").exists()
    }
}

impl Drop for Fs {
    fn drop(&mut self) {
        for m in ["sub", "top"] {
            let _ = Command::new("umount").arg(self.path(m)).status();
        }
        let _ = fs::remove_dir_all(&self.dir);
    }
}

#[test]
#[ignore = "needs root"]
fn made_once_and_kept() {
    let fs = Fs::new("made", 16);
    assert!(fs.run("sub").contains("512 of 512 MiB held, 512 MiB of it now"));
    assert_eq!((fs.metadata(), fs.filler()), (512 << 20, false));
    assert!(fs.run("sub").contains("nothing to do"));
    fs.remount();
    for round in 0..3 {
        for i in 0..4000 {
            fs::write(fs.path(&format!("top/{i}")), vec![1u8; 3000]).unwrap();
        }
        sh("sync", &[]);
        for i in 0..4000 {
            fs::remove_file(fs.path(&format!("top/{i}"))).unwrap();
        }
        sh("btrfs", &["filesystem", "sync", &fs.path("top")]);
        fs.remount();
        assert_eq!(fs.metadata(), 512 << 20, "round {round}");
    }
    assert!(fs.run("top").contains("nothing to do"));
}

#[test]
#[ignore = "needs root"]
fn an_anchors_block_stays_where_it_is() {
    let fs = Fs::new("stays", 16);
    fs.run("sub");
    sh("btrfs", &["filesystem", "sync", &fs.path("top")]);
    let before = fs.anchor_blocks();
    assert_eq!(before.len(), 2);
    for i in 0..2 {
        fs::write(fs.path(&format!("top/{i}")), "x").unwrap();
        sh("btrfs", &["filesystem", "sync", &fs.path("top")]);
    }
    sh("ls", &["-laR", &fs.path("top/metadata-room")]);
    fs.remount();
    assert_eq!(fs.anchor_blocks(), before);
}

#[test]
#[ignore = "needs root"]
fn time_over_is_no_failure_and_not_tried_again_at_a_start() {
    let fs = Fs::new("time", 16);
    let limited = |seconds: &str| sh(env!("CARGO_BIN_EXE_rouge-metadata-room"), &[&fs.path("sub"), seconds]);
    let line = limited("0");
    assert!(line.contains("tried again at a start of another version"), "{line}");
    assert!(!fs.filler());
    let note = fs.dir.join("top/metadata-room/slow");
    // Loop devices have no boot image, so no version.
    let said = format!("- 0 {}\n", 512 << 20);
    assert_eq!(fs::read_to_string(&note).unwrap(), said);
    // Its data is on the disk, not the name alone: a commit writes none.
    let inode = fs::metadata(&note).unwrap().ino();
    let tree = sh("btrfs", &["inspect-internal", "dump-tree", "-t", "5", &fs.path("img")]);
    assert!(
        tree.contains(&format!("({inode} EXTENT_DATA 0)")),
        "the note has no data on the disk"
    );
    let line = limited("60");
    assert!(line.contains("not tried again at a start"), "{line}");
    // Left by another version: tried.
    fs::write(&note, said.replace("- ", "1.0.0 ")).unwrap();
    assert!(limited("60").contains("512 of 512 MiB held"));
    assert!(!note.exists());
}

#[test]
#[ignore = "needs root"]
fn what_a_cut_run_left_goes() {
    let fs = Fs::new("cut", 16);
    fs.run("top");
    // Filler, and an anchor that never became read-only.
    fs::create_dir_all(fs.path("top/metadata-room/fill/0")).unwrap();
    fs::write(fs.path("top/metadata-room/fill/0/0"), "left").unwrap();
    sh(
        "btrfs",
        &["-q", "subvolume", "create", &fs.path("top/metadata-room/99")],
    );
    assert!(fs.run("sub").contains("leftovers of a cut run removed"));
    assert!(!fs.filler());
    // The anchors are looked at before the answer.
    assert!(!fs.dir.join("top/metadata-room/99").exists());
}

#[test]
#[ignore = "needs root"]
fn too_little_room_is_no_failure() {
    let fs = Fs::new("full", 16);
    // All but 2 GiB, the reserve here, is taken.
    let free: u64 = sh("df", &["-B1", "--output=avail", &fs.path("top")])
        .split_whitespace()
        .last()
        .unwrap()
        .parse()
        .unwrap();
    sh(
        "fallocate",
        &["-l", &(free - (2 << 30)).to_string(), &fs.path("top/data")],
    );
    // With no limit, a room that is not all there is said by the status too.
    let o = Command::new(env!("CARGO_BIN_EXE_rouge-metadata-room"))
        .arg(fs.path("sub"))
        .output()
        .unwrap();
    assert_eq!(o.status.code(), Some(3), "{o:?}");
    let line = String::from_utf8(o.stdout).unwrap();
    // The chunk that is there is held all the same.
    assert!(line.contains("256 of 512 MiB held"), "{line}");
    assert!(line.contains("not enough free space"), "{line}");
    assert!(!fs.filler());
    fs::remove_file(fs.path("top/data")).unwrap();
    sh("btrfs", &["filesystem", "sync", &fs.path("top")]);
    assert!(fs.run("sub").contains("512 of 512 MiB held"));
}

/// The kernel takes the new chunk before the old one is full here; the room is
/// all held all the same within two starts, and no third writes anything.
#[test]
#[ignore = "needs root"]
fn room_for_one_more_chunk_is_used() {
    let fs = Fs::new("one", 16);
    // All but the reserve, 2 GiB, and one chunk of 256 MiB stored twice.
    let free: u64 = sh("df", &["-B1", "--output=avail", &fs.path("top")])
        .split_whitespace()
        .last()
        .unwrap()
        .parse()
        .unwrap();
    let data = free - (2 << 30) - (540 << 20);
    sh("fallocate", &["-l", &data.to_string(), &fs.path("top/data")]);
    sh("sync", &[]);
    let limited = || sh(env!("CARGO_BIN_EXE_rouge-metadata-room"), &[&fs.path("sub"), "60"]);
    let (first, second) = (limited(), limited());
    assert!(second.contains("512 of 512 MiB held"), "{first}{second}");
    assert!(limited().contains("nothing to do"));
    assert!(!fs.filler() && !fs.dir.join("top/metadata-room/slow").exists());
}
