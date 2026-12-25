//! The program on real btrfs file systems, on loop devices. Needs root,
//! mkfs.btrfs and btrfs, so `cargo test` leaves it out ("ignored"):
//!
//!     sudo -E cargo test --test root -- --ignored --test-threads=1
//!
//! `TMPDIR` says where the images go (sparse, about 2 GiB written each).

use std::fs;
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
    assert!(fs.run("sub").contains("nothing to do"));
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
    let line = fs.run("sub");
    assert!(line.contains("not enough free space"), "{line}");
    assert!(!fs.filler());
    fs::remove_file(fs.path("top/data")).unwrap();
    sh("btrfs", &["filesystem", "sync", &fs.path("top")]);
    assert!(fs.run("sub").contains("512 of 512 MiB held"));
}
