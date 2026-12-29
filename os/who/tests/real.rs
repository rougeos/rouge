//! Each kind of holder, seen once by a real process. The tests that are ignored need more than a
//! user's rights give them by themselves; `os/who/test` runs all of them.

use std::io::{BufRead, BufReader, Read};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::Duration;

use rouge_who::{look, Holder, Target, Who};

/// Python that runs `hold`, says so, and keeps what it has until it is killed.
struct Process(Child);

impl Drop for Process {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn start(mut command: Command, hold: &str, args: &[&Path]) -> Process {
    let code = format!("import os, sys, mmap, time\n{hold}\nprint('ready', flush=True)\ntime.sleep(60)");
    command.args(["python3", "-I", "-c", &code]).args(args).stdout(Stdio::piped()).stderr(Stdio::piped());
    let mut child = command.spawn().unwrap();
    let mut line = String::new();
    BufReader::new(child.stdout.as_mut().unwrap()).read_line(&mut line).unwrap();
    if line != "ready\n" {
        let mut error = String::new();
        let _ = child.stderr.take().unwrap().read_to_string(&mut error);
        panic!("the holder did not start: {error}");
    }
    Process(child)
}

fn program(hold: &str, args: &[&Path]) -> Process {
    start(Command::new("env"), hold, args)
}

/// A folder of one test, with the file `a` in it.
struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Folder {
        let folder = std::env::temp_dir().join(format!("rouge-who-{}-{name}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let folder = folder.canonicalize().unwrap();
        std::fs::write(folder.join("a"), "a").unwrap();
        Folder(folder)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn holders(folder: &Path) -> Vec<Holder> {
    let answer = look(&Target::Folders(&[folder.to_path_buf()]), Duration::from_secs(10));
    assert_eq!(answer.not_whole, None, "{answer:?}");
    answer.holders
}

/// Who holds it, and whether each writes.
fn short(folder: &Path) -> Vec<(Who, bool)> {
    holders(folder).into_iter().map(|h| (h.who, h.writes)).collect()
}

fn python() -> Who {
    Who::Program { name: "python3".into() }
}

#[test]
fn nobody() {
    let folder = Folder::new("nobody");
    let beside = Folder::new("nobody-beside");
    let _held = program("f = open(sys.argv[1] + '/a')", &[&beside.0]);
    assert_eq!(short(&folder.0), []);
}

#[test]
fn an_open_file() {
    let folder = Folder::new("open");
    let held = program("f = open(sys.argv[1] + '/a')", &[&folder.0]);
    assert_eq!(short(&folder.0), [(python(), false)]);
    drop(held);
    let _held = program("f = open(sys.argv[1] + '/a', 'a')", &[&folder.0]);
    assert_eq!(short(&folder.0), [(python(), true)]);
}

#[test]
fn a_working_folder() {
    let folder = Folder::new("cwd");
    let _held = program("os.chdir(sys.argv[1])", &[&folder.0]);
    assert_eq!(short(&folder.0), [(python(), false)]);
}

#[test]
fn a_mapping_with_no_descriptor() {
    let folder = Folder::new("maps");
    // The C library's mmap keeps no descriptor of its own. Python's does, unless told not to, and can
    // be told so only from 3.13 on.
    let map = |kind: &str| {
        format!(
            "import ctypes\nc = ctypes.CDLL(None, use_errno=True)\nc.mmap.restype = ctypes.c_void_p\n\
             c.mmap.argtypes = [ctypes.c_void_p, ctypes.c_size_t, ctypes.c_int, ctypes.c_int, ctypes.c_int, ctypes.c_long]\n\
             fd = os.open(sys.argv[1] + '/a', os.O_RDWR)\n\
             at = c.mmap(None, 1, mmap.PROT_READ | mmap.PROT_WRITE, mmap.{kind}, fd, 0)\n\
             assert at != ctypes.c_void_p(-1).value, os.strerror(ctypes.get_errno())\nos.close(fd)"
        )
    };
    let held = program(&map("MAP_SHARED"), &[&folder.0]);
    assert_eq!(short(&folder.0), [(python(), true)]);
    drop(held);
    let _held = program(&map("MAP_PRIVATE"), &[&folder.0]);
    assert_eq!(short(&folder.0), [(python(), false)]);
}

#[test]
fn several_of_one_name_are_one_holder() {
    let folder = Folder::new("several");
    let _one = program("f = open(sys.argv[1] + '/a')", &[&folder.0]);
    let _two = program("f = open(sys.argv[1] + '/a', 'a')", &[&folder.0]);
    let _three = program("open('/proc/self/comm', 'w').write('other'); f = open(sys.argv[1] + '/a')", &[&folder.0]);
    assert_eq!(short(&folder.0), [(Who::Program { name: "other".into() }, false), (python(), true)]);
}

#[test]
fn a_holder_that_has_no_name() {
    let folder = Folder::new("unnamed");
    let _held = program("open('/proc/self/comm', 'w').write('\\x01'); f = open(sys.argv[1] + '/a')", &[&folder.0]);
    assert_eq!(short(&folder.0), [(Who::NotKnown, false)]);
}

// --- a disk: run as root of a user and mount namespace of its own (unshare -rm) ---

fn run(line: &str) {
    assert!(Command::new("sh").args(["-ec", line]).status().unwrap().success(), "{line}");
}

struct Disk(Folder);

impl Disk {
    fn new(name: &str) -> Disk {
        let folder = Folder::new(name);
        run(&format!("mount -t tmpfs disk {0} && mkdir {0}/sub && echo a > {0}/sub/a", folder.0.display()));
        Disk(folder)
    }
}

impl Drop for Disk {
    fn drop(&mut self) {
        run(&format!("umount -l {}", (self.0).0.display()));
    }
}

#[test]
#[ignore = "needs unshare -rm"]
fn a_disk_seen_at_another_place() {
    let disk = Disk::new("disk");
    let elsewhere = Folder::new("disk-elsewhere");
    run(&format!("mount --bind {}/sub {}", (disk.0).0.display(), elsewhere.0.display()));
    let held = program("f = open(sys.argv[1] + '/a')", &[&elsewhere.0]);
    // The whole disk is asked about: any path to it counts. A folder of it: its own paths.
    assert_eq!(short(&(disk.0).0), [(python(), false)]);
    assert_eq!(short(&(disk.0).0.join("sub")), []);
    drop(held);
    run(&format!("umount {}", elsewhere.0.display()));
}

#[test]
#[ignore = "needs unshare -rm"]
fn a_disk_after_a_long_mount_list() {
    // More than a megabyte of mounts, and the disk's line after them.
    let many = Disk::new("long-list");
    let name = "n".repeat(200);
    run(&format!("cd {} && for i in $(seq 3000); do mkdir -p {name}/{name}/$i && mount --bind sub {name}/{name}/$i; done", (many.0).0.display()));
    let disk = Disk::new("after-the-list");
    assert!(std::fs::read("/proc/self/mountinfo").unwrap().len() > 1 << 20);
    let _held = program("f = open(sys.argv[1] + '/sub/a')", &[&(disk.0).0]);
    assert_eq!(short(&(disk.0).0), [(python(), false)]);
}

#[test]
#[ignore = "needs unshare -rm"]
fn a_mount_of_its_own() {
    let disk = Disk::new("own");
    // As the system mounts a disk: what happens to it is passed on.
    run(&format!("mount --make-shared {}", (disk.0).0.display()));
    let apart = |propagation: &str| {
        let mut command = Command::new("unshare");
        command.args(["-m", "--propagation", propagation]);
        start(command, "", &[])
    };
    let held = apart("slave");
    assert_eq!(short(&(disk.0).0), []);
    drop(held);
    let _held = apart("private");
    assert_eq!(short(&(disk.0).0), [(python(), false)]);
}

/// A disk that stops answering: whatever asks its file system then waits for ever.
#[test]
#[ignore = "needs unshare -rm and /dev/fuse"]
fn a_disk_that_does_not_answer() {
    let folder = Folder::new("hung");
    let stand_in = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/deaf.py");
    let mut server = Command::new("python3").arg("-I").arg(stand_in).arg(&folder.0).stdout(Stdio::piped()).spawn().unwrap();
    let mut said = BufReader::new(server.stdout.take().unwrap());
    let mut line = String::new();
    said.read_line(&mut line).unwrap();
    assert_eq!(line, "mounted\n");
    // A file open on it, one mapped and a working folder in it. Then it goes deaf.
    let held = program("os.chdir(sys.argv[1]); f = open('a')", &[&folder.0]);
    server.kill_on_signal();
    let (send, done) = std::sync::mpsc::channel();
    let asked = folder.0.clone();
    std::thread::spawn(move || send.send(short(&asked)));
    let answer = done.recv_timeout(Duration::from_secs(20));
    // The stand-in ends first, so that nothing waits for it any more.
    let _ = server.kill();
    let _ = server.wait();
    drop(held);
    run(&format!("umount -l {}", folder.0.display()));
    assert_eq!(answer.expect("the look waited for the disk"), [(python(), false)]);
}

trait Deaf {
    fn kill_on_signal(&mut self);
}

impl Deaf for Child {
    fn kill_on_signal(&mut self) {
        run(&format!("kill -USR1 {} && sleep 0.3", self.id()));
    }
}

// --- apps: need the person's service manager, bwrap and the document portal ---

/// A command that runs in the unit `name` of the person's `app.slice`.
fn in_unit(name: &str) -> Command {
    let mut command = Command::new("systemd-run");
    command.args(["--user", "--scope", "--quiet", "--collect", "--slice=app.slice", &format!("--unit={name}")]);
    command
}

#[test]
#[ignore = "needs the person's service manager"]
fn an_app_of_ours_with_two_units() {
    let folder = Folder::new("app");
    let pid = std::process::id();
    let one = format!("app-org.example.Photos-{pid}1.scope");
    let two = format!("app-org.example.Photos-{pid}2.scope");
    let _one = start(in_unit(&one), "f = open(sys.argv[1] + '/a')", &[&folder.0]);
    let _two = start(in_unit(&two), "f = open(sys.argv[1] + '/a', 'a')", &[&folder.0]);
    let holders = holders(&folder.0);
    assert_eq!(holders.len(), 1, "{holders:?}");
    assert_eq!(holders[0].who, Who::App { id: "org.example.Photos".into(), environment: None });
    assert!(holders[0].writes);
    assert_eq!(holders[0].units, [one, two]);
}

#[test]
#[ignore = "needs the person's service manager and bwrap"]
fn a_sandboxed_app_linked_to_an_environment() {
    let folder = Folder::new("flatpak");
    let info = Folder::new("flatpak-info");
    let file = info.0.join("info");
    std::fs::write(&file, "[Application]\nname=org.example.Code\n\n[Environment]\nROUGE_ENVIRONMENT=9c1e44\n").unwrap();
    let mut command = in_unit(&format!("app-flatpak-org.example.Code-{}.scope", std::process::id()));
    // A root of its own, with Flatpak's file in it, as a sandbox has.
    command.args(["sh", "-c", "exec 9< \"$0\"; folder=$1; shift; exec bwrap --die-with-parent --tmpfs / --ro-bind /usr /usr --symlink usr/lib64 /lib64 --symlink usr/lib /lib --symlink usr/bin /bin --setenv PATH /usr/bin:/usr/sbin --proc /proc --dev /dev --bind \"$folder\" \"$folder\" --ro-bind-data 9 /.flatpak-info \"$@\""]);
    command.arg(&file).arg(&folder.0);
    let _held = start(command, "f = open(sys.argv[1] + '/a')", &[&folder.0]);
    let holders = holders(&folder.0);
    assert_eq!(holders.len(), 1, "{holders:?}");
    assert_eq!(holders[0].who, Who::App { id: "org.example.Code".into(), environment: Some("9c1e44".into()) });
}

#[test]
#[ignore = "needs the document portal"]
fn an_app_with_a_file_through_the_document_portal() {
    let folder = Folder::new("documents");
    let added = Command::new("sh")
        .args(["-c", "exec 3< \"$0\"; busctl --user call org.freedesktop.portal.Documents /org/freedesktop/portal/documents org.freedesktop.portal.Documents Add hbb 3 false false"])
        .arg(folder.0.join("a"))
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&added.stdout);
    let id = text.split('"').nth(1).unwrap_or_else(|| panic!("no document: {}", String::from_utf8_lossy(&added.stderr)));
    let view = PathBuf::from(std::env::var_os("XDG_RUNTIME_DIR").unwrap()).join("doc").join(id).join("a");
    let unit = format!("app-org.example.Editor-{}.scope", std::process::id());
    let held = start(in_unit(&unit), "f = open(sys.argv[1], 'r+')", &[&view]);
    let answer = holders(&folder.0);
    drop(held);
    run(&format!("busctl --user call org.freedesktop.portal.Documents /org/freedesktop/portal/documents org.freedesktop.portal.Documents Delete s {id}"));
    assert_eq!(answer.len(), 1, "{answer:?}");
    assert_eq!(answer[0].who, Who::App { id: "org.example.Editor".into(), environment: None });
    assert!(answer[0].writes);
}
