//! Root-only tests on the real kernel (libcryptsetup, dm-crypt, btrfs): a
//! small btrfs mounted at the images' path in a private mount namespace.
//! Run: sudo unshare -m --propagation private <test binary> --ignored space::root

use std::collections::BTreeSet;
use super::*;
use crate::folder::{self, Disk};
use crate::mounts;
use crate::steps::{Images, Kdf, VolumeKey};
use std::cell::Cell;
use std::io::Write;
use std::path::PathBuf;
const M: u64 = 1 << 20;
const G: u64 = 1 << 30;

fn sh(c: &str) -> bool {
    std::process::Command::new("/bin/sh").args(["-c", c]).status().unwrap().success()
}

fn out(c: &str) -> String {
    String::from_utf8_lossy(&std::process::Command::new("/bin/sh").args(["-c", c]).output().unwrap().stdout).into_owned()
}

/// Lines of the kernel log about loop devices or btrfs errors.
fn kernel_errors() -> usize {
    out("dmesg | grep -ciE 'critical space|I/O error|BTRFS (error|critical)|forced readonly|Transaction aborted' || true").trim().parse().unwrap_or(0)
}

/// The names in the kernel log of the devices of `user`'s open folder and
/// of the images' partition: added to `to`.
fn devices(user: &str, to: &mut BTreeSet<String>) {
    let node = crate::dm::node(&folder::dm_name(user).unwrap()).unwrap();
    let dm = node.trim_start_matches("/dev/");
    to.insert(dm.to_string());
    // findmnt names a subvolume after its device, in brackets.
    to.extend(out(&format!("ls /sys/block/{dm}/slaves; findmnt -no SOURCE {} | sed 's|/dev/||; s|\\[.*||'", folder::IMAGES)).split_whitespace().map(String::from));
}

/// The same lines as `kernel_errors` counts, of `devices` only and after
/// the time `since`: the log is the whole machine's.
fn errors_of(devices: &BTreeSet<String>, since: f64) -> Vec<String> {
    let said = std::process::Command::new("dmesg").output().unwrap();
    assert!(said.status.success(), "dmesg: {}", said.status);
    let words = ["critical space", "i/o error", "btrfs error", "btrfs critical", "forced readonly", "transaction aborted"];
    String::from_utf8_lossy(&said.stdout)
        .lines()
        .filter(|l| {
            let l = l.to_ascii_lowercase();
            words.iter().any(|w| l.contains(w))
        })
        .filter(|l| logged_at(l) > since && l.split(|c: char| !c.is_ascii_alphanumeric() && c != '-').any(|w| devices.contains(w)))
        .map(String::from)
        .collect()
}

/// The time of a line of dmesg.
fn logged_at(line: &str) -> f64 {
    line.trim_start_matches('[').split(']').next().and_then(|t| t.trim().parse().ok()).unwrap_or(0.0)
}

/// The service's paths in this namespace, and a btrfs of `size` at the
/// images' path. Returns the scratch folder.
fn setup(tag: &str, size: &str) -> PathBuf {
    setup_with(tag, size, "")
}

/// The same, the images' partition mounted with `opts` added.
fn setup_with(tag: &str, size: &str, opts: &str) -> PathBuf {
    *BEFORE.lock().unwrap_or_else(|e| e.into_inner()) = crate::dm::names().unwrap();
    let base = crate::store::temp_dir(tag);
    for p in [folder::HOMES, "/run/rouge/accounts", folder::IMAGES] {
        std::fs::create_dir_all(p).unwrap();
    }
    for p in [folder::HOMES, "/run/rouge/accounts"] {
        assert!(sh(&format!("mount -t tmpfs tmpfs {p}")));
    }
    let h = base.join("part.img");
    assert!(sh(&format!("truncate -s {size} {h} && mkfs.btrfs -q -f {h} && mount -o loop{opts} {h} {i}", h = h.display(), i = folder::IMAGES)));
    base
}

/// Undoes `setup` when dropped, even after a failed assertion.
struct Torn(PathBuf);

impl Drop for Torn {
    fn drop(&mut self) {
        teardown(&self.0);
    }
}

/// The mappings there were before the test began: never touched by
/// its teardown (review 6, item 7).
static BEFORE: Mutex<Vec<String>> = Mutex::new(Vec::new());

/// The mappings the test made (its folders' and its `acc-stuck`).
fn made_here() -> Vec<String> {
    let before = BEFORE.lock().unwrap_or_else(|e| e.into_inner()).clone();
    crate::dm::names().unwrap_or_default().into_iter().filter(|n| (n.starts_with("home-") || n == "acc-stuck") && !before.contains(n)).collect()
}

fn teardown(base: &PathBuf) {
    folder::set_flush_ceiling(folder::FLUSH_CEILING);
    set_kill_wait(Duration::from_secs(20));
    fake_op_at(None);
    for n in made_here() {
        sh(&format!("dmsetup resume {n}"));
    }
    let open: Vec<String> = std::mem::take(&mut state().open).into_keys().collect();
    for u in open {
        let _ = folder::close(&u);
    }
    // What is left of the test's own: its mounts (under this
    // namespace's /home, a tmpfs of the test's), then its mappings,
    // each by name, without force.
    for n in made_here() {
        if let Some(u) = n.strip_prefix("home-").map(|r| r.split('.').next().unwrap_or(r)) {
            sh(&format!("umount -R -l {}/{u} 2>/dev/null", folder::HOMES));
        }
        sh(&format!("dmsetup remove {n} 2>/dev/null"));
    }
    *STAND_IN.lock().unwrap_or_else(|e| e.into_inner()) = None;
    STOP_AT_START.store(false, std::sync::atomic::Ordering::SeqCst);
    sh(&format!("umount -l {} {} /run/rouge/accounts", folder::IMAGES, folder::HOMES));
    let _ = std::fs::remove_dir_all(base);
}

fn disk() -> Disk {
    Disk { home: PathBuf::from(folder::IMAGES) }
}

fn create(user: &str, size: u64) -> VolumeKey {
    let d = disk();
    let vk = VolumeKey::new(crate::store::random(64).unwrap());
    d.begin(user, size).unwrap();
    let keys = d.format(user, vk.bytes()).unwrap();
    keys.add_slot(0, vk.bytes(), b"pw", Kdf::Fast).unwrap();
    drop(keys);
    let mut rec = crate::record::sample(user);
    rec.uid = 1000;
    d.populate(user, &rec, b"pw").unwrap();
    d.commit(user).unwrap();
    vk
}

/// What op_signin does, without the service.
fn sign_in(user: &str, vk: &VolumeKey) -> Res<Plan> {
    // The build machine's /dev is managed by udev, not devtmpfs: a late
    // removal event for a mapping's node can remove the node of the next
    // mapping given the same number (seen there, not on the OS).
    sh("udevadm settle -t 10");
    let dev = disk().device(user)?;
    dev.activate_with_key(&folder::new_dm_name(user)?, vk)?;
    let fl = folder_lock(user);
    let mut found = None;
    let r = (|| {
        let _held = try_lock_for(&fl, FOLDER_WAIT).ok_or("Busy")?;
        let mut plan = {
            let _g = lock_within(FOLDER_WAIT).ok_or("Busy")?;
            before_mount(user, dev.image(), &crate::dm::node(&folder::dm_name(user)?)?)?
        };
        found = Some(plan.found);
        let top = folder::mount_top(user)?;
        let s = after_mount(user, &mut plan, dev.image(), &top.to_string_lossy());
        let a = s.and_then(|_| folder::attach(user, None));
        folder::unmount_top(user)?;
        a?;
        let path = folder::home_of(user);
        register(user, reopen(dev.image()).unwrap(), File::open(&path).unwrap());
        if let Some(e) = &plan.failed {
            mark_failed(user, e);
        }
        Ok(plan)
    })();
    if r.is_err() {
        let _ = close_failed_sign_in(user, dev.image(), found);
    }
    r
}

/// What signout_locked does to the space and the close, then the
/// rebalance after it.
fn sign_out(user: &str) -> folder::Closed {
    let (v, c) = super::sign_out(user, Duration::from_secs(10), || Ok(()));
    rouge_peer::log!("{user}: signed out: {v}");
    let c = c.unwrap();
    rebalance();
    c
}

/// The watched folder of `user`.
fn opened(user: &str) -> Arc<Open> {
    state().open[user].1.clone()
}

/// The close was the plain one: nothing held the folder, nothing was
/// detached, shut down or retired, and nothing may be lost.
fn plain(c: &folder::Closed) {
    assert!(c.retired.is_none() && !c.shut_down && c.detached.is_empty() && !c.data_may_be_lost && c.not_shut_down.is_none(),
            "the close took the held path: {c:?}");
}

/// The rule, checked: the open folder's file system is entirely
/// allocated in its image.
fn rule_holds(user: &str) {
    let o = opened(user);
    let (size, _) = dev_info(&o.dir).unwrap();
    let h = decided_gap(&o.image, DATA_OFFSET, DATA_OFFSET + size).unwrap().bytes();
    assert_eq!(h, 0, "{user}: {} MiB of its {} MiB file system are not allocated", h >> 20, size >> 20);
}

/// A stand-in for the resizer that, once the returned flag file exists,
/// removes it and does `what` before the real resize.
fn slow_resize(base: &std::path::Path, what: &str) -> PathBuf {
    let flag = base.join("slow");
    stand_in(base, "resizer.slow", &format!("if [ -e {f} ]; then rm -f {f}; {what}\nfi", f = flag.display()));
    flag
}

/// Puts a shell script in the resizer's place (teardown takes it out):
/// its first argument is the size, standard input the folder. `what`
/// runs first, then the real resizer. SIGTERM ends the script with the
/// status of a cancel; `real BYTES` is the real resizer as a step of it,
/// `hang SECONDS` a wait that SIGTERM ends.
///
/// It starts with the stops blocked (`resizer_start`). python3 unblocks
/// them: not every `env --default-signal` does (uutils' only resets the
/// handler).
fn stand_in(base: &std::path::Path, name: &str, what: &str) {
    use std::os::unix::fs::PermissionsExt;
    // python3 does not start with a folder as its standard input, which
    // waits on 3 meanwhile; the last two signals it ignores by itself.
    const UNBLOCK: &str = "import os, signal, sys; os.dup2(3, 0); os.close(3); signal.pthread_sigmask(signal.SIG_SETMASK, []); \
                           [signal.signal(s, signal.SIG_DFL) for s in (signal.SIGPIPE, signal.SIGXFSZ)]; os.execv(sys.argv[1], sys.argv[1:])";
    let w = base.join(name);
    let real = format!("ROUGE_TEST_RESIZE=$n {{exec}} env --block-signal=TERM,INT,HUP {t} space::root::the_resizer \
                        --exact --ignored --nocapture >/dev/null", t = std::env::current_exe().unwrap().display());
    std::fs::write(&w, format!(
        "#!/bin/sh\n\
         [ -n \"$UNBLOCKED\" ] || UNBLOCKED=1 exec python3 -Ic '{UNBLOCK}' /bin/sh \"$0\" \"$@\" 3<&0 </dev/null\n\
         trap 'exit {c}' TERM\n\
         at=/proc/$$/fd/0\n\
         real() {{ n=$1; {step}; }}\n\
         hang() {{ sleep $1 >/dev/null 2>&1 & s=$!; trap 'kill $s 2>/dev/null; exit {c}' TERM; wait $s; trap 'exit {c}' TERM; }}\n\
         {what}\n\
         n=$1; {last}\n",
        c = resizer::CANCELLED, step = real.replace("{exec}", ""), last = real.replace("{exec}", "exec"))).unwrap();
    std::fs::set_permissions(&w, std::fs::Permissions::from_mode(0o755)).unwrap();
    *STAND_IN.lock().unwrap_or_else(|e| e.into_inner()) = Some(w);
}

/// The resizer itself, run by the tests as the program the service starts
/// (`resizer_command`). Run with the other tests, it does nothing.
#[test]
#[ignore = "a program of the tests, not a test"]
fn the_resizer() {
    let Ok(size) = std::env::var("ROUGE_TEST_RESIZE") else { return };
    if std::env::var_os("ROUGE_TEST_RESIZE_STOP").is_some() {
        // SAFETY: stops this process until it is continued.
        unsafe { libc::raise(libc::SIGSTOP) };
    }
    std::process::exit(resizer::main(Some(&size)));
}

fn fill_partition() {
    assert!(sh(&format!("mkdir -p {i}/.fill; i=0; while fallocate -l 64M {i}/.fill/b$i 2>/dev/null; do i=$((i+1)); done; \
                         while fallocate -l 1M {i}/.fill/m$i 2>/dev/null; do i=$((i+1)); done; \
                         i=0; while head -c 4096 /dev/zero > {i}/.fill/s$i 2>/dev/null; do i=$((i+1)); [ $i -gt 20000 ] && break; done; sync; true",
                        i = folder::IMAGES)));
}

/// Removes the fill, then waits (up to 60 s) for btrfs to drop the
/// chunks it emptied, so the free space is back.
fn unfill() {
    assert!(sh(&format!("rm -rf {}/.fill; sync", folder::IMAGES)));
    let t0 = Instant::now();
    let mut last = 0;
    while t0.elapsed() < Duration::from_secs(60) {
        std::thread::sleep(Duration::from_secs(2));
        sh(&format!("btrfs filesystem sync {}", folder::IMAGES));
        let f = partition().unwrap().1;
        if f == last {
            break;
        }
        last = f;
    }
    rouge_peer::log!("unfilled: {} MiB free after {:.0} s", last >> 20, t0.elapsed().as_secs_f64());
}

/// Writes `path` until ENOSPC (or `max`), fsyncing every 16 MiB.
/// Returns (bytes accepted, the error that stopped it).
fn write_until_full(path: &str, max: u64) -> (u64, Option<i32>) {
    let mut f = std::fs::File::create(path).unwrap();
    let chunk: Vec<u8> = (0..M as u32).map(|i| (i.wrapping_mul(2654435761) >> 13) as u8).collect();
    let mut n = 0;
    while n < max {
        match f.write(&chunk) {
            Ok(k) => n += k as u64,
            Err(e) => return (n, e.raw_os_error()),
        }
        if n % (16 * M) == 0 {
            if let Err(e) = f.sync_all() {
                return (n, e.raw_os_error());
            }
        }
    }
    (n, None)
}

fn same_content(path: &str, n: u64) -> bool {
    let b = std::fs::read(path).unwrap();
    let chunk: Vec<u8> = (0..M as u32).map(|i| (i.wrapping_mul(2654435761) >> 13) as u8).collect();
    b.len() as u64 >= n - n % M && b.chunks(M as usize).all(|c| c == &chunk[..c.len()])
}

/// Leaves btrfs's own thread writing a commit of the partition, with
/// something new to commit: a commit asked for now is not heard.
fn busy_committing(d: &File) {
    // The thread sleeps by now, and hears this one request.
    std::thread::sleep(Duration::from_millis(20));
    std::fs::write(format!("{}/a", folder::IMAGES), "a").unwrap();
    start_sync(d).unwrap();
    std::fs::write(format!("{}/b", folder::IMAGES), "b").unwrap();
}

/// What `f` returns, and how many commits it had to ask for again.
fn asked_again<T>(f: impl FnOnce() -> T) -> (T, usize) {
    let before = AGAIN.get();
    let r = f();
    (r, AGAIN.get() - before)
}

// T1107: a commit that btrfs's own thread did not hear is asked for
// again, and not waited for until that thread's next round (30 s).
#[test]
#[ignore = "root, private mount namespace, btrfs"]
fn a_commit_that_was_not_heard_is_asked_for_again() {
    let _t = Torn(setup("commit", "2G"));
    let d = File::open(folder::IMAGES).unwrap();
    let (mut lost, mut longest) = (0, Duration::ZERO);
    for _ in 0..50 {
        busy_committing(&d);
        let t0 = Instant::now();
        let (r, again) = asked_again(|| commit(&d));
        r.unwrap();
        lost += usize::from(again > 0);
        longest = longest.max(t0.elapsed());
        assert!(longest < Duration::from_secs(15), "a commit took {longest:?}");
    }
    rouge_peer::log!("{lost} of 50 commits were asked for again; the longest took {longest:?}");
    assert!(lost > 0, "no commit was asked for again: this test shows nothing");
}

// The same as the person meets it: the 5 s pass waits for such a commit
// with the space lock held, and an account is made and signed in to. In
// most rounds btrfs hears every commit a pass beside them asks for, so
// they are repeated until it has missed one.
#[test]
#[ignore = "root, private mount namespace, dm-crypt and btrfs"]
fn a_creation_and_a_sign_in_beside_a_commit_that_was_not_heard() {
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::SeqCst};
    let _t = Torn(setup("commit-signin", "6G"));
    let d = File::open(folder::IMAGES).unwrap();
    let (tx, rx) = std::sync::mpsc::channel::<()>();
    // The passes that had to ask again beside a creation or a sign-in.
    let (at_work, lost) = (AtomicBool::new(false), AtomicUsize::new(0));
    let rounds = std::thread::scope(|s| {
        // Ends when `tx` is dropped, by a failed assertion too.
        let passes = s.spawn(|| {
            let rx = rx;
            while rx.recv_timeout(Duration::from_millis(100)) == Err(std::sync::mpsc::RecvTimeoutError::Timeout) {
                busy_committing(&d);
                let began_beside = at_work.load(SeqCst);
                // The space lock is held over all of it.
                let again = asked_again(rebalance).1;
                if began_beside || at_work.load(SeqCst) {
                    lost.fetch_add(again, SeqCst);
                }
            }
        });
        std::thread::sleep(Duration::from_secs(1));
        let (start, mut rounds) = (Instant::now(), 0);
        while rounds < 10 && start.elapsed() < Duration::from_secs(60) && lost.load(SeqCst) == 0 {
            let user = format!("ann{rounds}");
            rounds += 1;
            at_work.store(true, SeqCst);
            let t0 = Instant::now();
            let vk = create(&user, 1 << 30);
            let made = t0.elapsed();
            sign_in(&user, &vk).unwrap();
            let all = t0.elapsed();
            at_work.store(false, SeqCst);
            rouge_peer::log!("round {rounds}: made in {made:?}, signed in after {all:?}");
            // One commit that is not heard takes longer than this by itself.
            assert!(all < Duration::from_secs(30), "round {rounds}: made in {made:?}, signed in after {all:?}");
            plain(&sign_out(&user));
            disk().remove(&user).unwrap();
        }
        drop(tx);
        passes.join().unwrap();
        rounds
    });
    let lost = lost.load(SeqCst);
    rouge_peer::log!("{rounds} rounds; the passes beside them asked {lost} times again");
    assert!(lost > 0, "no pass beside {rounds} creations and sign-ins had to ask again: this test shows nothing");
}

// The loop device is locked, so that udev leaves it alone, from before it
// is bound until its volume is open.
#[test]
#[ignore = "root, private mount namespace, dm-crypt and btrfs"]
fn the_loop_is_locked_until_its_volume_is_open() {
    let _t = Torn(setup("loop-lock", "3G"));
    let vk = create("lo", 1 << 30);
    // No probe of an earlier loop device is left to hold one.
    sh("udevadm settle -t 10");
    let dev = disk().device("lo").unwrap();
    let other = File::open(out(&format!("losetup -nO NAME -j {}/lo.home", folder::IMAGES)).trim()).unwrap();
    // SAFETY: flock takes an open descriptor.
    let shared = || unsafe { libc::flock(other.as_raw_fd(), libc::LOCK_SH | libc::LOCK_NB) };
    assert_ne!(shared(), 0, "udev could probe the loop device before its volume is open");
    dev.activate_with_key(&folder::new_dm_name("lo").unwrap(), &vk).unwrap();
    assert_eq!(shared(), 0, "the loop device is still locked with its volume open");
}

// Task T2494: tiny files fill the folder's bookkeeping while its free
// data chunks still read as free. No new file can be made, and what the
// account is told is free is 0; before, and for large files, it is what
// statfs says.
#[test]
#[ignore = "root, private mount namespace, dm-crypt and btrfs"]
fn a_folder_full_of_tiny_files_is_not_told_as_free() {
    let _torn = Torn(setup("tiny", "4G"));
    let vk = create("ty", 768 << 20);
    sign_in("ty", &vk).unwrap();
    let at = format!("{}/ty/files", folder::HOMES);
    let told = || match inside("ty", Duration::from_secs(5)).unwrap() {
        Inside::Read { free, .. } => free,
        other => panic!("{other:?}"),
    };
    let statfs_says = || statfs_path(&at).unwrap().1;
    // Ordinary use: the figure is statfs's own.
    assert_eq!(told(), statfs_says());
    // All of the device into data chunks, then every third piece away, so
    // that no chunk empties.
    assert!(sh(&format!("cd {at} && i=0; while fallocate -l 4M b$i 2>/dev/null; do i=$((i+1)); done; \
                         j=0; while [ $j -lt $i ]; do rm -f b$j; j=$((j+3)); done; sync")));
    let before = (told(), statfs_says());
    assert!(before.0 == before.1 && before.0 > 100 * M, "{before:?}");
    let mut made = 0u32;
    // One refusal is not the end: see the next test.
    loop {
        let before = made;
        let stopped = loop {
            match std::fs::write(format!("{at}/t{made}"), [7u8; 1500]) {
                Ok(()) => made += 1,
                Err(e) => break e,
            }
        };
        assert_eq!(stopped.raw_os_error(), Some(libc::ENOSPC), "after {made} files");
        sh("sync");
        if made == before {
            break;
        }
        rouge_peer::log!("refused after {made} files, told {} MiB", told() >> 20);
    }
    let (now, raw) = (told(), statfs_says());
    rouge_peer::log!("refused after {made} files: statfs {} MiB free, told {} MiB", raw >> 20, now >> 20);
    // If btrfs says 0 itself one day, this shows nothing and may go.
    assert!(raw > 100 * M, "statfs reads {raw}");
    assert_eq!(now, 0, "told as free with no new file possible");
    // Room made: told again.
    assert!(sh(&format!("cd {at} && find . -name 't*' -delete && sync")));
    assert_eq!(told(), statfs_says());
    assert!(std::fs::write(format!("{at}/again"), [7u8; 1500]).is_ok());
    sign_out("ty");
}

// Task T2494: a folder whose bookkeeping is full gets room through the
// pass, although it reads hundreds of MB free, the partition has none and
// the shares move nothing: the other folder gives it. New files can be
// made past where they were refused, and the passes come to rest.
#[test]
#[ignore = "root, private mount namespace, dm-crypt and btrfs, a few GiB"]
fn a_folder_full_of_tiny_files_is_given_room_before_others_read_short() {
    let _torn = Torn(setup("tiny-room", "6G"));
    for u in ["ty", "un"] {
        let vk = create(u, 4 << 30);
        sign_in(u, &vk).unwrap();
    }
    // Each to its share.
    rebalance();
    let at = |u: &str| format!("{}/{u}/files", folder::HOMES);
    let free = |u: &str| statfs_path(&at(u)).unwrap().1;
    let size = || size_of("ty");
    let told = || match inside("ty", Duration::from_secs(5)).unwrap() {
        Inside::Read { free, .. } => free,
        other => panic!("{other:?}"),
    };
    // All of its device into data chunks, then every third piece away.
    assert!(sh(&format!("cd {} && i=0; while fallocate -l 4M b$i 2>/dev/null; do i=$((i+1)); done; \
                         j=0; while [ $j -lt $i ]; do rm -f b$j; j=$((j+3)); done; sync", at("ty"))));
    // The other has about as much free, so the shares move nothing.
    assert!(free("un") > free("ty"), "{} {}", free("un"), free("ty"));
    // In small pieces, so that the rest stays in no chunk: what it can give
    // must (`books`).
    let pieces = (free("un") - free("ty")) / (32 * M);
    assert!(sh(&format!("cd {} && for i in $(seq {pieces}); do fallocate -l 32M b$i && sync -f . || exit 1; done", at("un"))));
    // Nothing left on the partition above what it keeps.
    let (psize, pfree) = partition().unwrap();
    let by = pfree.saturating_sub(Floor::now(psize).kept() + 4 * M);
    assert!(by == 0 || sh(&format!("fallocate -l {by} {}/.fill && sync", folder::IMAGES)));
    rebalance();
    let was = size();
    let mut made = 0u32;
    let more = |made: &mut u32, most: u32| loop {
        if *made == most {
            break None;
        }
        match std::fs::write(format!("{}/t{made}", at("ty")), [7u8; 1500]) {
            Ok(()) => *made += 1,
            Err(e) => break e.raw_os_error(),
        }
    };
    // btrfs may refuse a file before its last chunk for bookkeeping is made,
    // and after a commit take over a thousand more. The folder is full when
    // none can be made after a sync.
    loop {
        let before = made;
        assert_eq!(more(&mut made, u32::MAX), Some(libc::ENOSPC), "after {made} files");
        sh("sync");
        if made == before {
            break;
        }
        rouge_peer::log!("refused after {made} files, told {} MiB", told() >> 20);
    }
    let raw = free("ty");
    rouge_peer::log!("refused after {made} files: statfs {} MiB free, told {} MiB", raw >> 20, told() >> 20);
    assert!(size() == was && raw > 256 * M, "{} {was} {raw}", size());
    assert_eq!(told(), 0, "told as free with no new file possible");
    let other = size_of("un");
    let did = rebalance();
    rouge_peer::log!("from the other: {did:?}");
    assert!(size() >= was + 64 * M, "not grown: {did:?}");
    assert!(size_of("un") < other && free("un") >= settings().min_free, "{} {other} {}", size_of("un"), free("un"));
    assert_eq!(told(), free("ty"), "told with room for new files");
    for _ in 0..3 {
        let did = rebalance();
        assert!(did.is_empty(), "not at rest: {did:?}");
    }
    let refused_at = made;
    assert_eq!(more(&mut made, refused_at + 10_000), None, "refused again after {made} files");
    // What the two ioctls cost each pass and folder.
    let d = File::open(at("ty")).unwrap();
    let t0 = Instant::now();
    for _ in 0..1000 {
        assert!(books(&d).is_some());
    }
    rouge_peer::log!("books: {:?} a reading", t0.elapsed() / 1000);
    drop(d);
    for u in ["ty", "un"] {
        sign_out(u);
    }
}

// D155, the new Part C in miniature: the partition full (data and
// metadata) while a folder is open. A large write gets ENOSPC from
// write(); syncfs and the sign-out succeed; nothing written is lost;
// the kernel logs no loop or btrfs error.
#[test]
#[ignore = "root, private mount namespace, dm-crypt and btrfs"]
fn a_full_partition_cannot_reach_an_open_folder() {
    let base = setup("d155-full", "3G");
    let _torn = Torn(base.clone());
    let k0 = kernel_errors();
    let vk = create("pa", 3 << 30);
    let p = sign_in("pa", &vk).unwrap();
    rouge_peer::log!("signed in: {p:?}");
    rule_holds("pa");
    let (_, pfree) = partition().unwrap();
    let (psize, _) = partition().unwrap();
    assert!(pfree <= reserve(psize) + band(psize) + 64 * M, "the free space above the reserve was not given: {} MiB free", pfree >> 20);
    let home = folder::home_of("pa");
    std::fs::write(format!("{home}/files/known"), b"known").unwrap();
    fill_partition();
    let (n, err) = write_until_full(&format!("{home}/files/big"), 8 << 30);
    rouge_peer::log!("wrote {} MiB, stopped by {err:?}", n >> 20);
    assert_eq!(err, Some(libc::ENOSPC), "the write did not stop with ENOSPC");
    let d = File::open(format!("{home}/files")).unwrap();
    crate::sys::syncfs(d.as_raw_fd()).expect("syncfs after the folder filled");
    assert_eq!(statfs(&d).map(|_| ()), Ok(()));
    drop(d);
    rule_holds("pa");
    let c = sign_out("pa");
    assert!(!c.data_may_be_lost && c.flush_error.is_none(), "{c:?}");
    unfill();
    sign_in("pa", &vk).unwrap();
    assert_eq!(std::fs::read(format!("{home}/files/known")).unwrap(), b"known");
    assert!(same_content(&format!("{home}/files/big"), n), "the accepted write was not kept");
    sign_out("pa");
    assert!(kernel_errors() <= k0, "the kernel logged loop or btrfs errors: {}", out("dmesg | tail -20"));
}

// Two folders: the second sign-in takes back from the first; both write
// to their limit with the partition full; one signs out; the other can
// then use the space.
#[test]
#[ignore = "root, private mount namespace, dm-crypt and btrfs"]
fn two_folders_share_and_hand_back() {
    let base = setup("d155-two", "4G");
    let _torn = Torn(base.clone());
    let k0 = kernel_errors();
    let va = create("ta", 4 << 30);
    sign_in("ta", &va).unwrap();
    // Made while the first folder holds the free space: the smallest
    // folder comes from the reserve, which the loop then takes back.
    let vb = create("tb", 4 << 30);
    rebalance();
    let a0 = dev_info(&opened("ta").dir).unwrap().0;
    let p = sign_in("tb", &vb).unwrap();
    rouge_peer::log!("b signed in: {p:?}");
    // The equal share is the pass's (T1557).
    rebalance();
    rule_holds("ta");
    rule_holds("tb");
    let a1 = dev_info(&opened("ta").dir).unwrap().0;
    let fa = statfs(&opened("ta").dir).unwrap().1;
    let fb = statfs(&opened("tb").dir).unwrap().1;
    rouge_peer::log!("a: {} -> {} MiB; free a {} MiB, b {} MiB", a0 >> 20, a1 >> 20, fa >> 20, fb >> 20);
    assert!(fa.abs_diff(fb) <= 3 * band(4 << 30), "not shared equally: a {} MiB free, b {} MiB", fa >> 20, fb >> 20);
    fill_partition();
    let (na, ea) = write_until_full(&format!("{}/files/a", folder::home_of("ta")), 8 << 30);
    let (nb, eb) = write_until_full(&format!("{}/files/b", folder::home_of("tb")), 8 << 30);
    rouge_peer::log!("a wrote {} MiB ({ea:?}), b {} MiB ({eb:?})", na >> 20, nb >> 20);
    assert_eq!((ea, eb), (Some(libc::ENOSPC), Some(libc::ENOSPC)));
    assert!(nb > 64 * M && na > 64 * M);
    unfill();
    // a deletes what it wrote and signs out: what it held goes to b.
    assert!(same_content(&format!("{}/files/a", folder::home_of("ta")), na));
    std::fs::remove_file(format!("{}/files/a", folder::home_of("ta"))).unwrap();
    let c = sign_out("ta");
    assert!(!c.data_may_be_lost, "{c:?}");
    // b now gets what a gave back (the rebalance after the sign-out).
    let (_, freeb) = statfs(&opened("tb").dir).unwrap();
    assert!(freeb > 512 * M, "b was not given the space a gave back: {} MiB free", freeb >> 20);
    let (nb2, eb2) = write_until_full(&format!("{}/files/b2", folder::home_of("tb")), 512 * M);
    assert_eq!((nb2, eb2), (512 * M, None));
    rule_holds("tb");
    sign_out("tb");
    sign_in("tb", &vb).unwrap();
    assert!(same_content(&format!("{}/files/b", folder::home_of("tb")), nb));
    assert!(same_content(&format!("{}/files/b2", folder::home_of("tb")), nb2));
    sign_out("tb");
    assert!(kernel_errors() <= k0, "{}", out("dmesg | tail -20")); // the ring buffer may drop old lines
}

// An image in the format made before D155: its file system as large as
// the image, sparse. It opens, is brought under the rule, and keeps
// its files.
#[test]
#[ignore = "root, private mount namespace, dm-crypt and btrfs"]
fn an_old_sparse_image_is_brought_under_the_rule() {
    let base = setup("d155-old", "6G");
    let _torn = Torn(base.clone());
    let vk = create("oa", 6 << 30);
    sign_in("oa", &vk).unwrap();
    let home = folder::home_of("oa");
    let (s0, _) = {
        let o = opened("oa");
        assert!(sh(&format!("btrfs filesystem resize max {}/files", folder::home_of("oa"))));
        dev_info(&o.dir).unwrap()
    };
    // Data that does not compress, scattered over the file system.
    let known: Vec<u8> = (0..300u32 << 20).map(|i| (i.wrapping_mul(2654435761) >> 7) as u8).collect();
    std::fs::write(format!("{home}/files/known"), &known).unwrap();
    // Close it as an old sparse image: no shrink, and holes wherever its
    // file system has no chunk (the old trim's effect; the mapping
    // passes no discards since review 6, so they are punched here).
    folder::punch_unallocated(&opened("oa").image, "oa");
    let o = forget("oa").unwrap();
    let (size, _) = dev_info(&o.dir).unwrap();
    drop(o);
    folder::close("oa").unwrap();
    let img = disk().image("oa").unwrap();
    let old_alloc = allocated_bytes(&img);
    rouge_peer::log!("old format: file system {} MiB (was {} MiB), image holds {} MiB", size >> 20, s0 >> 20, old_alloc >> 20);
    assert!(size >= (6 << 30) - DATA_OFFSET - 64 * M);
    // Most of the partition taken, so the whole cannot be set aside.
    assert!(sh(&format!("mkdir -p {i}/.fill && fallocate -l 3G {i}/.fill/big && sync", i = folder::IMAGES)));
    let t0 = Instant::now();
    let p = sign_in("oa", &vk).unwrap();
    rouge_peer::log!("upgraded in {:.2} s: {p:?}", t0.elapsed().as_secs_f64());
    assert!(p.shrink_to.is_some());
    rule_holds("oa");
    assert!(std::fs::read(format!("{home}/files/known")).unwrap() == known, "the known file changed");
    sign_out("oa");
    unfill();
    sign_in("oa", &vk).unwrap();
    rule_holds("oa");
    sign_out("oa");
    assert!(sh("true"));
}

// Review 2, finding 1: another user's long hold of the space lock (an
// upgrade's shrink, a stalled rebalance) does not hold up a sign-out:
// it shrinks and closes, plainly, while the lock is held. With a867dc5's
// sign-out, which took the space lock to forget the folder, this waited
// the whole 45 s.
#[test]
#[ignore = "root, private mount namespace, dm-crypt and btrfs"]
fn a_sign_out_does_not_wait_for_the_space_lock() {
    let base = setup("d155-lockwait", "3G");
    let _torn = Torn(base.clone());
    let vk = create("la", 3 << 30);
    sign_in("la", &vk).unwrap();
    let home = folder::home_of("la");
    std::fs::write(format!("{home}/files/known"), b"known").unwrap();
    let (tx, rx) = std::sync::mpsc::channel();
    let holder = std::thread::spawn(move || {
        let _g = lock();
        tx.send(()).unwrap();
        std::thread::sleep(Duration::from_secs(45));
    });
    rx.recv().unwrap();
    let t0 = Instant::now();
    let (v, c) = super::sign_out("la", Duration::from_secs(10), || Ok(()));
    let took = t0.elapsed();
    rouge_peer::log!("signed out in {:.1} s with the space lock held elsewhere: {v}", took.as_secs_f64());
    assert!(took < Duration::from_secs(30), "the sign-out waited {:.1} s for the space lock", took.as_secs_f64());
    assert!(v["to"].as_u64().unwrap() < v["from"].as_u64().unwrap(), "not shrunk: {v}");
    plain(&c.unwrap());
    holder.join().unwrap();
    sign_in("la", &vk).unwrap();
    rule_holds("la");
    assert_eq!(std::fs::read(format!("{home}/files/known")).unwrap(), b"known");
    sign_out("la");
}

// Review 2, finding 1's caution: a sign-out never resizes, reads the size
// of, or punches a folder while another resize of it is in progress. It
// waits for that resize (its folder lock), then reads the size it ended
// at. (Review 4 found that the second half that stood here, a lock held
// with no descriptor, passed on defective code: it is replaced by
// `a_sign_out_during_a_real_step_ends_in_a_plain_unmount`.)
#[test]
#[ignore = "root, private mount namespace, dm-crypt and btrfs"]
fn a_sign_out_never_overlaps_a_resize_of_its_folder() {
    let base = setup("d155-overlap", "3G");
    let _torn = Torn(base.clone());
    let vk = create("ra", 3 << 30);
    sign_in("ra", &vk).unwrap();
    let home = folder::home_of("ra");
    let known: Vec<u8> = (0..64u32 << 20).map(|i| (i.wrapping_mul(2654435761) >> 7) as u8).collect();
    std::fs::write(format!("{home}/files/known"), &known).unwrap();
    // A resize of the folder in progress (as the space manager makes
    // one): a real shrink under the folder lock, held 4 s more.
    let size0 = dev_info(&opened("ra").dir).unwrap().0;
    let (tx, rx) = std::sync::mpsc::channel();
    let resizer = std::thread::spawn(move || {
        let fl = folder_lock("ra");
        let _f = fl.lock().unwrap();
        let n = {
            let o = opened("ra");
            tx.send(()).unwrap();
            // Stopped by the sign-out's leaving mark, or done first.
            let r = shrink_watched("ra", &o, size0 - (256 << 20), 0, settings().shrink_budget, &|| false).map(Option::unwrap);
            rouge_peer::log!("the other resize: {r:?}");
            dev_info(&o.dir).unwrap().0
        };
        std::thread::sleep(Duration::from_secs(4));
        n
    });
    rx.recv().unwrap();
    let (v, c) = super::sign_out("ra", Duration::from_secs(10), || Ok(()));
    let n = resizer.join().unwrap();
    rouge_peer::log!("the other resize ended at {} MiB; the sign-out: {v}", n >> 20);
    assert!(v["lock_seconds"].as_f64().unwrap() >= 3.5, "the sign-out did not wait for the resize in progress: {v}");
    assert_eq!(v["from"].as_u64(), Some(n), "the sign-out read a size other than the one the resize ended at: {v}");
    plain(&c.unwrap());
    sign_in("ra", &vk).unwrap();
    rule_holds("ra");
    assert!(std::fs::read(format!("{home}/files/known")).unwrap() == known, "the known file changed");
    sign_out("ra");
}

// Review 3, F1: a sign-out whose shrink is slow (here the `btrfs`
// program takes 40 s, with nothing moving under the folder) ends with
// the plain last unmount when nobody else holds the folder: the program
// is killed at the budget, nothing detached, shut down or retired,
// nothing reported lost. On
// 0b8bf16 the shrink ran in a thread given up after 20 s without
// movement, whose descriptor on the mount sent the close down the
// held-folder path.
#[test]
#[ignore = "root, private mount namespace, dm-crypt and btrfs"]
fn a_slow_shrink_at_sign_out_ends_in_a_plain_unmount() {
    let base = setup("d155-slow", "3G");
    let _torn = Torn(base.clone());
    let vk = create("sa", 3 << 30);
    sign_in("sa", &vk).unwrap();
    let home = folder::home_of("sa");
    let known: Vec<u8> = (0..32u32 << 20).map(|i| (i.wrapping_mul(2654435761) >> 7) as u8).collect();
    std::fs::write(format!("{home}/files/known"), &known).unwrap();
    let flag = slow_resize(&base, "hang 40");
    std::fs::write(&flag, b"").unwrap();
    let t0 = Instant::now();
    let (v, c) = super::sign_out("sa", Duration::from_secs(10), || Ok(()));
    let took = t0.elapsed();
    rouge_peer::log!("signed out in {:.1} s: {v}", took.as_secs_f64());
    assert!(!flag.exists(), "the slow program was not run: {v}");
    // Killed at the budget (review 4: the program's time is bounded).
    assert!(took >= Duration::from_secs(9) && took < Duration::from_secs(30), "the shrink was not cut at its budget: {v}");
    assert_eq!(v["to"], v["from"], "{v}");
    plain(&c.unwrap());
    sign_in("sa", &vk).unwrap();
    rule_holds("sa");
    assert!(std::fs::read(format!("{home}/files/known")).unwrap() == known, "the known file changed");
    sign_out("sa");
}

// Review 3, F2: a step of the space manager on another folder (here a
// shrink of "ka" whose program takes 40 s, killed at 10 s) does not keep a
// descriptor on a folder signing out ("kb"), whose close is then plain.
// On 0b8bf16 the rebalance held every open folder's descriptor for its
// whole pass.
#[test]
#[ignore = "root, private mount namespace, dm-crypt and btrfs"]
fn a_rebalance_elsewhere_does_not_hold_a_folder_signing_out() {
    let base = setup("d155-elsewhere", "4G");
    let _torn = Torn(base.clone());
    let va = create("ka", 4 << 30);
    sign_in("ka", &va).unwrap();
    let vb = create("kb", 4 << 30);
    sign_in("kb", &vb).unwrap();
    std::fs::write(format!("{}/files/known", folder::home_of("kb")), b"known").unwrap();
    let flag = slow_resize(&base, "hang 40");
    std::fs::write(&flag, b"").unwrap();
    // Room for something as large as the partition: both folders are
    // to give back what they can, "ka" first.
    let pass = std::thread::spawn(|| {
        let _g = lock();
        make_room_locked(4 << 30)
    });
    let t0 = Instant::now();
    while flag.exists() && t0.elapsed() < Duration::from_secs(30) {
        std::thread::sleep(Duration::from_millis(100));
    }
    assert!(!flag.exists(), "the pass did not start its first shrink");
    std::thread::sleep(Duration::from_secs(2));
    let (v, c) = super::sign_out("kb", Duration::from_secs(10), || Ok(()));
    rouge_peer::log!("kb signed out while the pass shrank ka: {v}");
    assert!(!pass.is_finished(), "the pass ended before the sign-out: the test proves nothing");
    plain(&c.unwrap());
    let done = pass.join().unwrap();
    rouge_peer::log!("the pass: {done:?}");
    sign_in("kb", &vb).unwrap();
    assert_eq!(std::fs::read(format!("{}/files/known", folder::home_of("kb"))).unwrap(), b"known");
    sign_out("kb");
    sign_out("ka");
}

// Review 3, F3: a close by anyone (the start-up's or a sign-in's
// clearing of a close cut short) stops the folder being watched first,
// so no registration outlives it, and its own descriptor does not send
// the close down the held-folder path. On 0b8bf16 only the sign-out
// forgot the folder.
#[test]
#[ignore = "root, private mount namespace, dm-crypt and btrfs"]
fn any_close_forgets_the_folder() {
    let base = setup("d155-forget", "3G");
    let _torn = Torn(base.clone());
    let vk = create("ma", 3 << 30);
    sign_in("ma", &vk).unwrap();
    assert!(is_registered("ma"));
    // The `space` report waits for a folder's short step (one of 300 ms
    // here) rather than say busy.
    let (tx, rx) = std::sync::mpsc::channel();
    let step = std::thread::spawn(move || {
        let fl = folder_lock("ma");
        let _f = fl.lock().unwrap();
        tx.send(()).unwrap();
        std::thread::sleep(Duration::from_millis(300));
    });
    rx.recv().unwrap();
    let r = report_with(true, None);
    step.join().unwrap();
    // The report answered once the lock was had: both numbers there.
    assert!(r["open"]["ma"]["busy"].is_null(), "{r}");
    assert!(r["open"]["ma"]["rule_gap"].is_u64() && r["open"]["ma"]["rule_pending"].is_u64(), "{r}");
    let c = folder::close("ma").unwrap();
    assert!(!is_registered("ma"), "still watched after its close");
    plain(&c);
    sign_in("ma", &vk).unwrap();
    rule_holds("ma");
    sign_out("ma");
}

// A folder held for longer than a report waits (T1556): the report is
// answered within the request's limit, that folder busy and with no
// numbers, the other with all of its own.
#[test]
#[ignore = "root, private mount namespace, dm-crypt and btrfs"]
fn a_held_folder_is_busy_in_a_report_that_does_not_wait_for_it() {
    let _torn = Torn(setup("report-busy", "6G"));
    for u in ["one", "two"] {
        let vk = create(u, 1 << 30);
        sign_in(u, &vk).unwrap();
    }
    // The one a report meets first is held.
    let order: Vec<String> = listed(None).into_iter().map(|(u, _)| u).collect();
    let (first, second) = (order[0].as_str(), order[1].as_str());
    let fl = folder_lock(first);
    let held = fl.lock().unwrap();
    let t0 = Instant::now();
    // From another thread, as a request is: a lock is not had twice.
    let r = std::thread::spawn(|| report_with(true, None)).join().unwrap();
    let took = t0.elapsed();
    drop(held);
    // `space` and `status` have 2 s (os/tests/request_times.py).
    // `try_lock_for` looks every 10 ms.
    assert!(took >= REPORT_WAIT - Duration::from_millis(10) && took < Duration::from_secs(2), "answered after {took:?}");
    assert!(r["open"][first]["busy"] == true && r["open"][first]["fs_size"].is_null(), "{r}");
    for n in ["fs_size", "free", "rule_gap", "rule_pending"] {
        assert!(r["open"][second][n].is_u64(), "{n}: {r}");
    }
    for u in ["one", "two"] {
        sign_out(u);
    }
}

// Review 4, finding 1: a sign-out arriving while a real step of the space
// manager is on the folder (a grow, holding the folder's lock and its
// descriptor, its `btrfs` program holding one of its own on the mount
// for 50 s and its output for 30 s more) ends with the plain last
// unmount, nothing reported lost: the folder's leaving mark makes the
// step kill its program and return. On b41e34b the sign-out gave up
// the lock after 60 s and closed with the step still on the mount: the
// held path.
#[test]
#[ignore = "root, private mount namespace, dm-crypt and btrfs"]
fn a_sign_out_during_a_real_step_ends_in_a_plain_unmount() {
    let base = setup("d155-step", "4G");
    let _torn = Torn(base.clone());
    let vk = create("ga", 4 << 30);
    // Room taken before the sign-in, given back after it: the next
    // rebalance grows the folder.
    assert!(sh(&format!("mkdir -p {i}/.fill && fallocate -l 1G {i}/.fill/big && sync", i = folder::IMAGES)));
    sign_in("ga", &vk).unwrap();
    let home = folder::home_of("ga");
    let known: Vec<u8> = (0..32u32 << 20).map(|i| (i.wrapping_mul(2654435761) >> 7) as u8).collect();
    std::fs::write(format!("{home}/files/known"), &known).unwrap();
    assert!(sh(&format!("rm -rf {}/.fill; sync", folder::IMAGES)));
    partition().unwrap();
    // A growth told to stop goes on, as the resizer's does.
    let flag = slow_resize(&base, r#"trap '' TERM; exec 3<"$at"; sleep 8"#);
    std::fs::write(&flag, b"").unwrap();
    let pass = std::thread::spawn(rebalance);
    let t0 = Instant::now();
    while flag.exists() && t0.elapsed() < Duration::from_secs(30) {
        std::thread::sleep(Duration::from_millis(100));
    }
    assert!(!flag.exists(), "the rebalance did not start a grow");
    std::thread::sleep(Duration::from_secs(2));
    let t1 = Instant::now();
    let (v, c) = super::sign_out("ga", Duration::from_secs(10), || Ok(()));
    let took = t1.elapsed();
    rouge_peer::log!("signed out in {:.1} s during the step: {v}", took.as_secs_f64());
    let c = c.unwrap();
    rouge_peer::log!("the close: {c:?}");
    assert!(!pass.is_finished() || took < Duration::from_secs(30), "the step ended by itself: the test proves nothing");
    assert_eq!(v["lock"], serde_json::json!(true), "{v}");
    plain(&c);
    let done = pass.join().unwrap();
    rouge_peer::log!("the pass: {done:?}");
    assert!(took < Duration::from_secs(30), "the sign-out waited {:.1} s for the step", took.as_secs_f64());
    sign_in("ga", &vk).unwrap();
    rule_holds("ga");
    assert!(std::fs::read(format!("{home}/files/known")).unwrap() == known, "the known file changed");
    sign_out("ga");
}

// Review 5, C2: a flush still running at the ceiling while no one else
// holds the folder: the sign-out fails, nothing forced, nothing
// unmounted; asked again, it ends plain with the data intact. On
// 6ba5a8a it waited the flush out past the ceiling.
#[test]
#[ignore = "root, private mount namespace, dm-crypt and btrfs, a few GiB"]
fn a_long_flush_past_the_ceiling_fails_the_sign_out_cleanly() {
    // Slow storage that moves: the images' partition mounted `sync`.
    let base = setup_with("d155-flush", "8G", ",sync");
    let _torn = Torn(base.clone());
    let vk = create("wa", 8 << 30);
    sign_in("wa", &vk).unwrap();
    let home = folder::home_of("wa");
    let chunks: Vec<Vec<u8>> = (0..64u64).map(|i| (0..M).map(|j| ((i * 7919 + j).wrapping_mul(2654435761) >> 11) as u8).collect()).collect();
    {
        let mut f = File::create(format!("{home}/files/big")).unwrap();
        for i in 0..3072 {
            f.write_all(&chunks[i % 64]).unwrap();
        }
    }
    // Well under what flushing 3 GiB takes here (0.3 s at the least seen).
    folder::set_flush_ceiling(Duration::from_millis(100));
    let t0 = Instant::now();
    let (v, c) = super::sign_out("wa", Duration::from_secs(10), || Ok(()));
    rouge_peer::log!("signed out after {:.1} s: {v}; {c:?}", t0.elapsed().as_secs_f64());
    assert!(c.as_ref().is_err_and(|e| e.contains("its flush")), "{c:?}");
    assert!(t0.elapsed() < Duration::from_secs(3));
    assert!(mounts::is_mounted(&home) && !folder::is_closing("wa").unwrap());
    folder::set_flush_ceiling(folder::FLUSH_CEILING);
    // Watched again as it was, at once: no walk, no allocation, no sync
    // (review 6, item 4), though the flush is still writing.
    let t1 = Instant::now();
    assert_eq!(rewatch("wa", disk().image("wa").unwrap(), FOLDER_WAIT), Ok(()));
    assert!(t1.elapsed() < Duration::from_secs(1) && is_registered("wa"), "{:?}", t1.elapsed());
    let c = sign_out("wa");
    plain(&c);
    assert_eq!(c.flushed, None);
    sign_in("wa", &vk).unwrap();
    rule_holds("wa");
    let got = std::fs::read(format!("{home}/files/big")).unwrap();
    assert!(got.len() == 3072 * M as usize && got.chunks(M as usize).enumerate().all(|(i, c)| c == &chunks[i % 64][..]), "the big file changed");
    sign_out("wa");
}

/// Runs `f` and looks ten times a second at where its thread is in the
/// kernel: the innermost calls down from the system call, and how often
/// each was seen, the most first.
fn waits_of<T>(f: impl FnOnce() -> T) -> (T, Vec<(String, usize)>) {
    use std::sync::atomic::{AtomicBool, Ordering};
    /// Ends the looking also when `f` panics: the scope waits for it.
    struct End<'a>(&'a AtomicBool);
    impl Drop for End<'_> {
        fn drop(&mut self) {
            self.0.store(true, Ordering::Relaxed);
        }
    }
    // SAFETY: gettid has no preconditions.
    let stack = format!("/proc/self/task/{}/stack", unsafe { libc::gettid() });
    let done = AtomicBool::new(false);
    std::thread::scope(|s| {
        let seen = s.spawn(|| {
            let mut seen = std::collections::BTreeMap::<String, usize>::new();
            while !done.load(Ordering::Relaxed) {
                let text = std::fs::read_to_string(&stack).unwrap_or_else(|e| format!("[<0>] unreadable: {e}"));
                let calls: Vec<&str> = text.lines().filter_map(|l| l.split(' ').nth(1)?.split('+').next()).collect();
                let end = calls.iter().position(|c| c.contains("_sys_")).map_or(calls.len(), |i| i + 1);
                let at = if end == 0 { "no system call".into() } else { calls[end.saturating_sub(5)..end].join(" < ") };
                *seen.entry(at).or_default() += 1;
                std::thread::sleep(Duration::from_millis(100));
            }
            seen
        });
        let end = End(&done);
        let r = f();
        drop(end);
        let mut seen: Vec<_> = seen.join().unwrap().into_iter().collect();
        seen.sort_by_key(|(_, n)| std::cmp::Reverse(*n));
        (r, seen)
    })
}

// Review 6, item 3: a flush past the ceiling while another mount
// namespace holds a copy of the folder's mount: the holder is found (by
// its mount's source), and the close takes the held path: the key
// leaves (the mapping retired) and no mount is taken from under the
// service's own flush. On ddf9c742 the holder was never found (the
// device number btrfs shows is not the mapping's) and the sign-out
// failed with the key loaded.
#[test]
#[ignore = "root, private mount namespace, dm-crypt and btrfs, a few GiB"]
fn a_flush_past_the_ceiling_with_a_holder_elsewhere_takes_the_held_path() {
    let base = setup_with("d155-heldns", "8G", ",sync");
    let _torn = Torn(base.clone());
    let vk = create("na", 8 << 30);
    sign_in("na", &vk).unwrap();
    let home = folder::home_of("na");
    {
        let chunk: Vec<u8> = (0..M).map(|j| (j.wrapping_mul(2654435761) >> 11) as u8).collect();
        let mut f = File::create(format!("{home}/files/big")).unwrap();
        for i in 0..3072u64 {
            let mut c = chunk.clone();
            c[..8].copy_from_slice(&i.to_le_bytes());
            f.write_all(&c).unwrap();
        }
    }
    let mut holder = std::process::Command::new("unshare").args(["-m", "--propagation", "private", "sleep", "300"]).spawn().unwrap();
    let mine = std::fs::read_link("/proc/self/ns/mnt").unwrap();
    let t0 = Instant::now();
    while std::fs::read_link(format!("/proc/{}/ns/mnt", holder.id())).is_ok_and(|n| n == mine) && t0.elapsed() < Duration::from_secs(5) {
        std::thread::sleep(Duration::from_millis(20));
    }
    std::thread::sleep(Duration::from_millis(200));
    // Well under what flushing 3 GiB takes here (0.3 s at the least seen).
    folder::set_flush_ceiling(Duration::from_millis(100));
    let t0 = Instant::now();
    let ((v, c), waits) = waits_of(|| super::sign_out("na", Duration::from_secs(10), || Ok(())));
    let all = t0.elapsed().as_secs_f64();
    rouge_peer::log!("signed out after {all:.1} s: {v}; {c:?}");
    let (flush, device) = c.as_ref().map_or((0.0, 0.0), |c| (c.flush_seconds, c.device_seconds));
    let shrink = v["seconds"].as_f64().unwrap_or(0.0);
    rouge_peer::log!("held sign-out: {all:.1} s in all: flush {flush:.1}, shrink {shrink:.1}, mapping {device:.1}, the rest of the close {:.1}", all - flush - shrink - device);
    for (at, n) in waits {
        rouge_peer::log!("held sign-out: about {:.1} s in {at}", n as f64 / 10.0);
    }
    let _ = holder.kill();
    let _ = holder.wait();
    match &c {
        Ok(c) => {
            assert!(c.retired.is_some() && c.data_may_be_lost, "{c:?}");
            assert!(c.holders.as_deref().is_some_and(|h| h.contains(&format!("{}:", holder.id()))), "the holder was not named: {c:?}");
            assert!(!mounts::is_mounted(&home));
        }
        Err(e) => assert!(e.contains("the key has left"), "{e}"),
    }
    assert_eq!(folder::live_mapping("na").unwrap(), None, "the key did not leave");
    // Against a sign-out that hangs, not a measure of one: most of it is
    // the suspend of the mapping, which waits for the disk to take what
    // was on its way of the 3 GiB (32 s of 33 on a hosted runner).
    assert!(t0.elapsed() < Duration::from_secs(90), "{:?}", t0.elapsed());
}

// Review 6, item 1: the mapping passes no discards, so a trim of an
// open folder punches nothing. On ddf9c742 `fstrim` punched its free
// space, and the open folder had holes.
#[test]
#[ignore = "root, private mount namespace, dm-crypt and btrfs"]
fn no_trim_reaches_an_open_folder() {
    let base = setup("d155-trim", "4G");
    let _torn = Torn(base.clone());
    let vk = create("ta", 4 << 30);
    sign_in("ta", &vk).unwrap();
    let home = folder::home_of("ta");
    assert_eq!(passes_discards("ta"), Ok(false));
    let data: Vec<u8> = (0..256u32 << 20).map(|i| (i.wrapping_mul(2654435761) >> 7) as u8).collect();
    std::fs::write(format!("{home}/files/gone"), &data).unwrap();
    assert!(sh(&format!("sync -f {home}/files && rm {home}/files/gone && sync -f {home}/files && btrfs filesystem sync {home}/files")));
    let before = allocated_bytes(&opened("ta").image);
    let out = std::process::Command::new("fstrim").args(["-v", &format!("{home}/files")]).output().unwrap();
    rouge_peer::log!("fstrim: {:?} {} {}", out.status, String::from_utf8_lossy(&out.stdout).trim(), String::from_utf8_lossy(&out.stderr).trim());
    rule_holds("ta");
    assert_eq!(allocated_bytes(&opened("ta").image), before, "a trim reached the image");
    plain(&sign_out("ta"));
}

// Review 6, item 9: each of rule 3's checks (before the resize, before
// the commit, before the punch) stops the shrink with nothing punched,
// and each is pinned alone: the test's exclusive operation appears at
// that one point, so with that check removed the shrink would punch.
#[test]
#[ignore = "root, private mount namespace, dm-crypt and btrfs"]
fn each_check_of_rule_3_stops_the_punch() {
    let base = setup("d155-rule3", "6G");
    let _torn = Torn(base.clone());
    let vk = create("ra", 6 << 30);
    sign_in("ra", &vk).unwrap();
    for point in ["resize", "commit", "punch"] {
        let o = opened("ra");
        let (size, _) = dev_info(&o.dir).unwrap();
        let before = allocated_bytes(&o.image);
        fake_op_at(Some(point));
        let r = shrink_open("ra", &o, size / 2, Duration::from_secs(20), &|| false);
        fake_op_at(None);
        rouge_peer::log!("{point}: {r:?}");
        assert_eq!(allocated_bytes(&o.image), before, "punched past the check before the {point}");
        if point == "resize" {
            // Not a refusal for room: said, as Busy (T262, H2).
            assert!(r.as_ref().is_err_and(|e| shrink_error_kind(e) == "Busy"), "{r:?}");
        } else {
            assert!(r.as_ref().is_err_and(|e| e.contains("nothing punched")), "{r:?}");
        }
        rule_holds("ra");
        drop(o);
    }
    // With no operation, the same shrink punches.
    let o = opened("ra");
    let (size, _) = dev_info(&o.dir).unwrap();
    let before = allocated_bytes(&o.image);
    let r = shrink_open("ra", &o, size / 2, Duration::from_secs(20), &|| false).unwrap();
    assert!(r < size && allocated_bytes(&o.image) < before, "{r} {size}");
    drop(o);
    rule_holds("ra");
    plain(&sign_out("ra"));
}

// Review 4, finding 5: a folder still mounted under its closing mark (a
// close begun and not finished) is not watched again, by the start-up's
// reconcile or anyone (`adopt` refuses it). On b41e34b reconcile
// adopted it.
#[test]
#[ignore = "root, private mount namespace, dm-crypt and btrfs"]
fn a_folder_under_its_closing_mark_is_not_adopted() {
    let base = setup("d155-mark", "3G");
    let _torn = Torn(base.clone());
    let vk = create("xa", 3 << 30);
    sign_in("xa", &vk).unwrap();
    drop(forget("xa"));
    std::fs::create_dir_all("/run/rouge/accounts/closing").unwrap();
    std::fs::write("/run/rouge/accounts/closing/xa", b"").unwrap();
    assert!(folder::is_closing("xa").unwrap());
    let r = adopt("xa", disk().image("xa").unwrap());
    rouge_peer::log!("adopt under the closing mark: {r:?}");
    assert!(r.is_err() && !is_registered("xa"), "a folder under its closing mark was watched again");
    // The next sign-in finishes the close, then opens it afresh.
    folder::clear_stale("xa").unwrap();
    sign_in("xa", &vk).unwrap();
    rule_holds("xa");
    sign_out("xa");
}

// Review 5, C1: an open folder never has holes. A sign-out that fails
// after its shrink, before anything is unmounted, leaves a smaller open
// folder whose every block is allocated (checked at the last moment
// before the unmount, and after), with nothing to allocate again; it
// is watched again as it is. On 6ba5a8a the trim had punched the
// folder's free space by then, and the failed sign-out allocated it
// again afterwards.
#[test]
#[ignore = "root, private mount namespace, dm-crypt and btrfs"]
fn an_open_folder_never_has_holes() {
    let base = setup("d155-readopt", "3G");
    let _torn = Torn(base.clone());
    let vk = create("fa", 3 << 30);
    sign_in("fa", &vk).unwrap();
    let home = folder::home_of("fa");
    let path = format!("{home}/files");
    std::fs::write(format!("{path}/gone"), vec![7u8; 200 << 20]).unwrap();
    std::fs::write(format!("{path}/known"), b"known").unwrap();
    assert!(sh(&format!("sync; rm {path}/gone; sync")));
    let img = disk().image("fa").unwrap();
    let p2 = path.clone();
    let (v, c) = super::sign_out("fa", Duration::from_secs(10), || {
        let (size, _) = dev_info(&File::open(&p2).unwrap()).unwrap();
        let gap = decided_gap(&disk().image("fa").unwrap(), DATA_OFFSET, DATA_OFFSET + size).unwrap().bytes();
        rouge_peer::log!("before the unmount: {} MiB of its {} MiB not allocated", gap >> 20, size >> 20);
        if gap == 0 { Err("stopped here".into()) } else { Err(format!("HOLES: {gap}")) }
    });
    rouge_peer::log!("the failed sign-out: {v} {c:?}");
    assert_eq!(c.unwrap_err(), "stopped here", "the open folder had holes before its unmount");
    assert!(v["to"].as_u64() < v["from"].as_u64(), "no shrink: the test proves nothing: {v}");
    assert!(!is_registered("fa") && !folder::is_closing("fa").unwrap() && mounts::is_mounted(&home));
    let (size, _) = dev_info(&File::open(&path).unwrap()).unwrap();
    assert_eq!(decided_gap(&img, DATA_OFFSET, DATA_OFFSET + size).unwrap().bytes(), 0);
    assert_eq!(adopt("fa", img), Ok(0));
    rule_holds("fa");
    plain(&sign_out("fa"));
    sign_in("fa", &vk).unwrap();
    rule_holds("fa");
    assert_eq!(std::fs::read(format!("{path}/known")).unwrap(), b"known");
    sign_out("fa");
}

// Space over many cycles (E6's check, briefly here; the VM runs it at
// scale): sign in, write a little, sign out; the partition's used space
// follows the image's.
#[test]
#[ignore = "root, private mount namespace, dm-crypt and btrfs"]
fn no_space_leaks_over_cycles() {
    let base = setup("d155-cycles", "4G");
    let _torn = Torn(base.clone());
    let vk = create("ca", 4 << 30);
    let used = || {
        let (s, f) = partition().unwrap();
        s - f
    };
    let mut first = None;
    for i in 0..30 {
        sign_in("ca", &vk).unwrap();
        rule_holds("ca");
        std::fs::write(format!("{}/files/f{}", folder::home_of("ca"), i % 5), vec![i as u8; 8 << 20]).unwrap();
        sign_out("ca");
        let img = allocated_bytes(&disk().image("ca").unwrap());
        let u = used();
        rouge_peer::log!("cycle {i}: partition used {} MiB, image {} MiB", u >> 20, img >> 20);
        let gap = u as i64 - img as i64;
        first.get_or_insert(gap);
        assert!(gap - first.unwrap() < 64 * M as i64, "the partition's use grew {} MiB beyond the image's", (gap - first.unwrap()) >> 20);
    }
}

/// `dmsetup suspend` without flush or freeze: I/O to the mapping waits
/// until it is resumed (a process waiting on it cannot even be killed).
fn suspend(name: &str, on: bool) {
    let what = if on { "suspend --noflush --nolockfs" } else { "resume" };
    assert!(sh(&format!("dmsetup {what} {name}")), "dmsetup {what} {name}");
}

/// Review 5, C2 and C4: no close unmounts while a step of the service's
/// own holds the folder's lock; past the ceiling, a sign-out and any
/// other close fail and say so, the folder left open and consistent;
/// the same request succeeds once the step has ended. On 6ba5a8a the
/// sign-out waited the step out past the ceiling (nobody else held the
/// folder), and `folder::close` took no lock at all.
#[test]
#[ignore = "root, private mount namespace, dm-crypt and btrfs"]
fn a_close_never_runs_under_our_own_step() {
    let base = setup("d155-own", "3G");
    let _torn = Torn(base.clone());
    let vk = create("la", 3 << 30);
    sign_in("la", &vk).unwrap();
    let home = folder::home_of("la");
    std::fs::write(format!("{home}/files/known"), b"known").unwrap();
    folder::set_flush_ceiling(Duration::from_secs(1));
    for which in ["sign-out", "close"] {
        let (tx, rx) = std::sync::mpsc::channel();
        let step = std::thread::spawn(move || {
            let fl = folder_lock("la");
            let _g = fl.lock().unwrap();
            tx.send(()).unwrap();
            std::thread::sleep(Duration::from_secs(4));
        });
        rx.recv().unwrap();
        let t0 = Instant::now();
        let r = if which == "sign-out" { super::sign_out("la", Duration::from_secs(10), || Ok(())).1 } else { folder::close("la") };
        let took = t0.elapsed();
        rouge_peer::log!("{which} under our own step: {r:?} after {:.1} s", took.as_secs_f64());
        assert!(r.as_ref().is_err_and(|e| e.starts_with("Busy: the service's own step")), "{which}: {r:?}");
        assert!(took < Duration::from_secs(3), "{which} waited {took:?}");
        assert!(mounts::is_mounted(&home) && !folder::is_closing("la").unwrap(), "{which} left the folder half closed");
        step.join().unwrap();
        assert_eq!(adopt("la", disk().image("la").unwrap()), Ok(0));
        rule_holds("la");
    }
    folder::set_flush_ceiling(folder::FLUSH_CEILING);
    plain(&sign_out("la"));
    sign_in("la", &vk).unwrap();
    assert_eq!(std::fs::read(format!("{home}/files/known")).unwrap(), b"known");
    sign_out("la");
}

/// Review 5, F4 and C4: a `btrfs` program of ours that does not end
/// when killed (here: stuck in I/O on a suspended device) stays owned
/// until it is reaped; until then no close runs (the sign-out fails at
/// the ceiling, nothing unmounted); once it ends, it is reaped and the
/// sign-out is plain. On 6ba5a8a the sign-out went on without it.
#[test]
#[ignore = "root, private mount namespace, dm-crypt and btrfs"]
fn an_unreaped_program_holds_the_close_until_it_ends() {
    let base = setup("d155-unreaped", "3G");
    let _torn = Torn(base.clone());
    let vk = create("ua", 3 << 30);
    sign_in("ua", &vk).unwrap();
    let home = folder::home_of("ua");
    let stuck = base.join("stuck.img");
    let lo = out(&format!("truncate -s 16M {s} && losetup -f --show {s}", s = stuck.display()));
    assert!(sh(&format!("dmsetup create acc-stuck --table '0 32768 linear {} 0'", lo.trim())));
    suspend("acc-stuck", true);
    // Not dd: uutils' cannot read a block device with O_DIRECT. The folder
    // stays open in it, on 3.
    let flag = slow_resize(&base, r#"trap '' TERM; exec python3 -Ic 'import mmap, os
os.preadv(os.open("/dev/mapper/acc-stuck", os.O_RDONLY | os.O_DIRECT), [mmap.mmap(-1, 4096)], 0)' 3<&0 </dev/null 2>/dev/null"#);
    std::fs::write(&flag, b"").unwrap();
    set_kill_wait(Duration::from_secs(1));
    folder::set_flush_ceiling(Duration::from_secs(2));
    {
        let o = opened("ua");
        let (size, _) = dev_info(&o.dir).unwrap();
        let id = state().open["ua"].0;
        let r = with_folder("ua", id, |o| resize("ua", &o.dir, size, Duration::from_secs(1), &|| false)).unwrap();
        rouge_peer::log!("the stuck resize: {r:?}");
        assert!(r.as_ref().is_err_and(|e| shrink_error_kind(e) == "Busy") && strays("ua") == 1, "{r:?}");
        // No other resize of the folder beside it.
        let e = with_folder("ua", id, |o| resize("ua", &o.dir, size, Duration::from_secs(1), &|| false)).unwrap().unwrap_err();
        assert!(never_started(&e) && shrink_error_kind(&e) == "Busy" && strays("ua") == 1, "{e}");
        // Nor a shrink to a size the folder seems to be under already:
        // the size may be an earlier shrink's, which can come back.
        let e = with_folder("ua", id, |o| shrink_open("ua", o, size + (64 << 20), Duration::from_secs(1), &|| false)).unwrap();
        assert!(e.as_ref().is_err_and(|e| shrink_error_kind(e) == "Busy"), "{e:?}");
        let r = take_back_shrink("ua", id, size + (64 << 20), 0, &|| Duration::from_secs(1));
        assert!(matches!(r, Shrunk::Busy(_)), "counted as given");
    }
    let (v, c) = super::sign_out("ua", Duration::from_secs(10), || Ok(()));
    rouge_peer::log!("sign-out with an unreaped program: {v} {c:?}");
    assert!(c.as_ref().is_err_and(|e| e.contains("not ended")), "{c:?}");
    assert!(mounts::is_mounted(&home) && !folder::is_closing("ua").unwrap());
    suspend("acc-stuck", false);
    let t0 = Instant::now();
    while strays("ua") > 0 && t0.elapsed() < Duration::from_secs(10) {
        std::thread::sleep(Duration::from_millis(100));
    }
    assert_eq!(strays("ua"), 0, "the program was not reaped once it ended");
    folder::set_flush_ceiling(folder::FLUSH_CEILING);
    set_kill_wait(Duration::from_secs(20));
    assert_eq!(adopt("ua", disk().image("ua").unwrap()), Ok(0));
    plain(&sign_out("ua"));
    sh(&format!("dmsetup remove acc-stuck; losetup -d {}", lo.trim()));
}

/// Review 5, C3: a shrink still under way from before (a resize of ours
/// that outlived a restart of the service: here one started outside
/// this process, held in its relocation by a suspended mapping, then
/// killed so that it fails and restores the size) means no other resize,
/// no punch and no adoption. On 6ba5a8a `adopt` watched the folder at
/// the shrink's provisional size, and `shrink_open`, its own tries
/// refused, committed and punched beyond that size, so the restored
/// file system had holes.
#[test]
#[ignore = "root, private mount namespace, dm-crypt and btrfs"]
fn an_operation_under_way_stops_resizes_punches_and_adoption() {
    let base = setup("d155-exclop", "6G");
    let _torn = Torn(base.clone());
    let vk = create("ea", 6 << 30);
    sign_in("ea", &vk).unwrap();
    let home = folder::home_of("ea");
    let path = format!("{home}/files");
    // Data spread over the file system, so a shrink has chunks to move.
    let o = opened("ea");
    let (size, _) = dev_info(&o.dir).unwrap();
    for i in 0..12 {
        std::fs::write(format!("{path}/f{i}"), (0..(96u32 << 20)).map(|j| (j.wrapping_mul(2654435761).wrapping_add(i) >> 9) as u8).collect::<Vec<u8>>()).unwrap();
    }
    for i in (0..12).step_by(2) {
        std::fs::remove_file(format!("{path}/f{i}")).unwrap();
    }
    assert!(sh("sync"));
    drop(o);
    let o = forget("ea").unwrap();
    let before = allocated_bytes(&o.image);
    let dm = folder::dm_name("ea").unwrap();
    suspend(&dm, true);
    let mut ext = std::process::Command::new("btrfs")
        .args(["filesystem", "resize", &format!("1:{}", MIN_FS + (256 << 20)), &path])
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .unwrap();
    let t0 = Instant::now();
    while exclusive_op(&o.dir).unwrap() == "none" && t0.elapsed() < Duration::from_secs(5) {
        std::thread::sleep(Duration::from_millis(20));
    }
    let op = exclusive_op(&o.dir).unwrap();
    let (mid, _) = dev_info(&o.dir).unwrap();
    rouge_peer::log!("under way: {op}; the file system reads {} MiB (was {} MiB)", mid >> 20, size >> 20);
    assert_ne!(op, "none", "the outside shrink was not seen under way");
    let a = adopt("ea", disk().image("ea").unwrap());
    rouge_peer::log!("adopt under it: {a:?}");
    assert!(a.is_err() && !is_registered("ea"), "a folder was adopted with an operation under way");
    let o2 = o.clone();
    let (tx, rx) = std::sync::mpsc::channel();
    let shr = std::thread::spawn(move || {
        let r = shrink_open("ea", &o2, MIN_FS, Duration::from_secs(5), &|| false);
        let _ = tx.send(());
        r
    });
    let quick = rx.recv_timeout(Duration::from_secs(8)).is_ok();
    let _ = ext.kill();
    suspend(&dm, false);
    let _ = ext.wait();
    let r = shr.join().unwrap();
    let (now, _) = dev_info(&o.dir).unwrap();
    let gap = decided_gap(&o.image, DATA_OFFSET, DATA_OFFSET + now).unwrap().bytes();
    rouge_peer::log!("our shrink: {r:?} (returned while the other was under way: {quick}); now {} MiB, {} MiB not allocated, image {} -> {} MiB",
              now >> 20, gap >> 20, before >> 20, allocated_bytes(&o.image) >> 20);
    assert!(quick, "our shrink waited on the other one");
    assert_eq!(gap, 0, "a punch under an operation under way left the file system with holes");
    drop(o);
    assert!(adopt("ea", disk().image("ea").unwrap()).is_ok());
    rule_holds("ea");
    plain(&sign_out("ea"));
    sign_in("ea", &vk).unwrap();
    rule_holds("ea");
    sign_out("ea");
}

/// What a program in a folder is told is written has reached the
/// partition's disk (T1482): written and handed on with
/// sync_file_range, with no flush. Through the memory cache of the
/// partition, as before, next to nothing has arrived by then.
#[test]
#[ignore = "root, private mount namespace, dm-crypt and btrfs"]
fn a_write_told_as_done_has_reached_the_disk() {
    const N: u64 = 128 * M;
    let base = setup("t1482-told", "3G");
    let _torn = Torn(base.clone());
    let vk = create("da", 3 << 30);
    sign_in("da", &vk).unwrap();
    let (dio, block) = folder_loop("da");
    assert_eq!((dio.as_str(), block.as_str()), ("1", "4096"), "the folder's loop device");
    // The disk under the partition: a loop device over `part.img`.
    let disk = out(&format!("findmnt -vno SOURCE {} | xargs basename", folder::IMAGES));
    let sectors = || -> u64 {
        let s = std::fs::read_to_string(format!("/sys/block/{}/stat", disk.trim())).unwrap();
        s.split_whitespace().nth(6).unwrap().parse().unwrap()
    };
    assert!(sh("sync"));
    let before = sectors();
    let home = folder::home_of("da");
    let random = crate::store::random(M as usize).unwrap();
    write_and_hand_on(&format!("{home}/files/told"), N, &random);
    let arrived = (sectors() - before) * 512;
    rouge_peer::log!("MEASURE told: {} MiB of {} on the disk", arrived >> 20, N >> 20);
    assert!(arrived >= N, "told as written, {} MiB of {} on the disk", arrived >> 20, N >> 20);
    // Data that compresses (half of each 4 KiB block is zeros): the
    // answer may come while the last of it is still being compressed.
    let mut half = random;
    half.chunks_mut(4096).for_each(|c| c[2048..].fill(0));
    assert!(sh("sync"));
    let before = sectors();
    write_and_hand_on(&format!("{home}/files/packed"), N, &half);
    let arrived = (sectors() - before) * 512;
    assert!(sh("sync"));
    let all = (sectors() - before) * 512;
    rouge_peer::log!("MEASURE told, compressible: {} MiB of {} on the disk", arrived >> 20, all >> 20);
    assert!(all >= N / 4 && arrived + 16 * M >= all, "told as written, {} MiB of {} on the disk", arrived >> 20, all >> 20);
    sign_out("da");
}

/// A folder made and written through a loop device as it was before
/// direct I/O (512-byte blocks, through the cache) opens with it, holds
/// its files, and takes new ones.
#[test]
#[ignore = "root, private mount namespace, dm-crypt and btrfs"]
fn a_folder_made_before_direct_io_opens_and_holds_its_files() {
    let base = setup("t1482-before", "3G");
    let _torn = Torn(base.clone());
    let cached = ThroughTheCache::on();
    let vk = create("db", 2 << 30);
    sign_in("db", &vk).unwrap();
    assert_eq!(folder_loop("db"), ("0".to_string(), "512".to_string()));
    let d = format!("{}/files", folder::home_of("db"));
    assert!(sh(&format!("head -c 4M /dev/urandom > {d}/f0 && head -c 5000 /dev/urandom > {d}/f1")));
    let before = sums("db");
    sign_out("db");
    drop(cached);
    sign_in("db", &vk).unwrap();
    assert_eq!(folder_loop("db"), ("1".to_string(), "4096".to_string()));
    assert_eq!(sums("db"), before);
    assert!(sh(&format!("head -c 4M /dev/urandom > {d}/f2 && sync")));
    let after = sums("db");
    rule_holds("db");
    sign_out("db");
    sign_in("db", &vk).unwrap();
    assert_eq!(sums("db"), after);
    sign_out("db");
    // The way back after an update: the older form opens what the new
    // one wrote.
    let _cached = ThroughTheCache::on();
    sign_in("db", &vk).unwrap();
    assert_eq!(folder_loop("db"), ("0".to_string(), "512".to_string()));
    assert_eq!(sums("db"), after);
    rule_holds("db");
    sign_out("db");
}

/// Loop devices as before direct I/O while this is held, and no longer,
/// however the test ends.
struct ThroughTheCache;

impl ThroughTheCache {
    fn on() -> Self {
        crate::sys::THROUGH_THE_CACHE.store(true, std::sync::atomic::Ordering::SeqCst);
        ThroughTheCache
    }
}

impl Drop for ThroughTheCache {
    fn drop(&mut self) {
        crate::sys::THROUGH_THE_CACHE.store(false, std::sync::atomic::Ordering::SeqCst);
    }
}

/// The open folder's loop device: whether it has direct I/O, its block.
fn folder_loop(user: &str) -> (String, String) {
    let st = crate::dm::state(&folder::dm_name(user).unwrap()).unwrap().unwrap();
    let lp = out(&format!("ls /sys/block/dm-{}/slaves", st.minor));
    let read = |f: &str| std::fs::read_to_string(format!("/sys/block/{}/{f}", lp.trim())).unwrap().trim().to_string();
    (read("loop/dio"), read("queue/logical_block_size"))
}

/// `n` bytes written to `path`, each part handed to the disk and waited
/// for (what a copy that counts its progress does), nothing flushed.
fn write_and_hand_on(path: &str, n: u64, part: &[u8]) {
    use std::os::fd::AsRawFd;
    let mut f = File::create(path).unwrap();
    let mut part = part.to_vec();
    for i in 0..n / M {
        part[..8].copy_from_slice(&i.to_le_bytes());
        f.write_all(&part).unwrap();
        // SAFETY: sync_file_range on an open descriptor.
        let r = unsafe {
            libc::sync_file_range(f.as_raw_fd(), (i * M) as i64, M as i64,
                                  libc::SYNC_FILE_RANGE_WAIT_BEFORE | libc::SYNC_FILE_RANGE_WRITE | libc::SYNC_FILE_RANGE_WAIT_AFTER)
        };
        assert_eq!(r, 0, "{}", std::io::Error::last_os_error());
    }
}

/// T227: the sign-in's check counts what is set aside, not what is
/// written back. A page written through the page cache into space set
/// aside (as a loop device without direct I/O writes it: `loop_from`) is
/// mapped DELALLOC|UNKNOWN by btrfs until it is written back; the check refused a sign-in for it. The image is no-copy-on-
/// write, as images are, and has more than 512 extents, so the walk
/// takes several calls and the page is past the first. A true hole is
/// still refused, and so is a dirty page over a true hole until its
/// write-back has allocated it; a report forces nothing.
#[test]
#[ignore = "root, private mount namespace, btrfs"]
fn a_page_not_yet_written_back_is_set_aside() {
    use std::os::unix::fs::FileExt;
    let base = setup("t227-dirty", "2G");
    let _torn = Torn(base.clone());
    let p = format!("{}/dirty.img", folder::IMAGES);
    File::create(&p).unwrap();
    assert!(sh(&format!("chattr +C {p}")));
    let f = File::options().read(true).write(true).open(&p).unwrap();
    let size = 1200 * M;
    f.set_len(DATA_OFFSET + size).unwrap();
    // 1200 pieces of 1 MiB, each its own call, in reverse order so that
    // no two are merged into one extent.
    for i in (0..1200).rev() {
        allocate(&f, DATA_OFFSET + i * M, DATA_OFFSET + (i + 1) * M).unwrap();
    }
    let mut n = 0;
    extents(&f, DATA_OFFSET, DATA_OFFSET + size, false, &mut |_, _, _| { n += 1; true }).unwrap();
    assert!(n > 512, "{n} extents: the walk is one call");
    assert_eq!(decided_gap(&f, DATA_OFFSET, DATA_OFFSET + size).unwrap(), Gap::default());
    // A page of zeros (what space set aside reads as) written into the
    // last piece, not written back.
    // The kernel may write it back at any moment: written again until
    // a map sees it pending, five times at most.
    let at = DATA_OFFSET + size - M + 8192;
    let (mut seen, mut old) = (Gap::default(), 0);
    for _ in 0..5 {
        f.write_all_at(&[0u8; 4096], at).unwrap();
        seen = gap_map(&f, DATA_OFFSET, DATA_OFFSET + size, false).unwrap();
        old = hole_bytes(&f, DATA_OFFSET, DATA_OFFSET + size).unwrap();
        if seen.pending > 0 && old > 0 {
            break;
        }
    }
    rouge_peer::log!("unsynced: {seen:?}; counted by the old check: {old}");
    assert_eq!((seen.holes, seen.pending, seen.first_pending, seen.writebacks), (0, 4096, Some(at), 0), "the case is not reproduced");
    assert_eq!(old, 4096, "the old check counted the pending page as a hole");
    check_rule("t227", &f, size).unwrap();
    // A true hole: refused.
    punch(&f, DATA_OFFSET + 64 * M, DATA_OFFSET + 65 * M).unwrap();
    let e = check_rule("t227", &f, size).unwrap_err();
    assert!(e.starts_with("NoDiskSpace: 1 MiB"), "{e}");
    // A page written into that hole: a report counts it pending and
    // writes nothing back; the check writes it back, which allocates
    // its 4 KiB, and refuses the rest.
    f.write_all_at(&[7u8; 4096], DATA_OFFSET + 64 * M).unwrap();
    let r = gap_map(&f, DATA_OFFSET, DATA_OFFSET + size, false).unwrap();
    assert_eq!((r.holes, r.pending), (M - 4096, 4096), "{r:?}");
    let g = decided_gap(&f, DATA_OFFSET, DATA_OFFSET + size).unwrap();
    assert_eq!((g.holes, g.pending, g.writebacks), (M - 4096, 0, 1), "{g:?}");
    assert!(check_rule("t227", &f, size).is_err());
}

/// Review 5, C2: a grow stopped by the leaving mark allocates no piece
/// after the stop, and returns where it stopped.
#[test]
#[ignore = "root, private mount namespace, dm-crypt and btrfs"]
fn a_stop_between_pieces_ends_the_allocation_there() {
    let base = setup("d155-stop", "2G");
    let _torn = Torn(base.clone());
    let p = format!("{}/stop.img", folder::IMAGES);
    let f = File::options().read(true).write(true).create(true).truncate(true).open(&p).unwrap();
    f.set_len(8 * STEP).unwrap();
    let n = std::sync::atomic::AtomicU64::new(0);
    let stop = || n.fetch_add(1, std::sync::atomic::Ordering::SeqCst) >= 3;
    let (got, reached) = allocate_while(&f, 0, 8 * STEP, &stop).unwrap();
    rouge_peer::log!("stopped: {} MiB allocated, reached {} MiB", got >> 20, reached >> 20);
    assert_eq!((got, reached), (3 * STEP, 3 * STEP));
    assert_eq!(hole_bytes(&f, 0, 8 * STEP).unwrap(), 5 * STEP);
}

/// What a closed folder may hold beyond what it uses (spec 26 section 10).
const CLOSED_MARGIN: u64 = 2 << 30;

// T188: sign-in and sign-out on a 1 TB partition (a sparse file: only
// metadata is written). Measurement, with bounds that a return to one
// call per MiB (11 s on the lab machine, 7 s here) would break.
#[test]
#[ignore = "root, measurement"]
fn a_large_partition_signs_in_and_out_quickly() {
    let base = setup("t188-large", "1T");
    let _torn = Torn(base.clone());
    let vk = create("lg", 1 << 40);
    let img = disk().image("lg").unwrap();
    for round in 0..2 {
        let t0 = Instant::now();
        let p = sign_in("lg", &vk).unwrap();
        let took = t0.elapsed().as_secs_f64();
        rule_holds("lg");
        let o = opened("lg");
        let (size, _) = dev_info(&o.dir).unwrap();
        drop(o);
        let rep = report();
        let mut flaps = Vec::new();
        for _ in 0..3 {
            let r = rebalance();
            if !r.is_empty() {
                flaps.push(r);
            }
        }
        rouge_peer::log!("MEASURE round {round}: sign-in {took:.2} s (space {:.2} s), fs {} MiB, image {} MiB, {} extents; \
                   machine {}, partition free {} MiB, reserve {} MiB; rebalances after: {flaps:?}",
                  p.seconds, size >> 20, allocated_bytes(&img) >> 20, out(&format!("filefrag {}/lg.home", folder::IMAGES)).trim(),
                  rep["machine_level"], rep["partition_free"].as_u64().unwrap_or(0) >> 20, rep["reserve"].as_u64().unwrap_or(0) >> 20);
        // Data that does not compress, as a user's would (the folder is
        // compressed): 8 MiB in the first round, 32 MiB in the second.
        let mut x = 0x9E37_79B9_7F4A_7C15u64 ^ round as u64;
        let data: Vec<u8> = (0..(8u64 << 20) << (2 * round)).map(|_| { x ^= x << 13; x ^= x >> 7; x ^= x << 17; x as u8 }).collect();
        std::fs::write(format!("{}/files/f{round}", folder::home_of("lg")), data).unwrap();
        assert!(sh("sync"));
        let used = {
            let o = opened("lg");
            let (fs, free) = statfs(&o.dir).unwrap();
            fs - free
        };
        let t1 = Instant::now();
        let (v, c) = super::sign_out("lg", Duration::from_secs(10), || Ok(()));
        let close = t1.elapsed().as_secs_f64();
        plain(&c.unwrap());
        let t2 = Instant::now();
        let after = rebalance();
        let reb = t2.elapsed().as_secs_f64();
        let closed = allocated_bytes(&img);
        rouge_peer::log!("MEASURE round {round}: sign-out {close:.2} s ({v}), then the rebalance {reb:.2} s ({after:?}); \
                   used {} MiB, closed image {} MiB", used >> 20, closed >> 20);
        // What a closed folder holds (T188, round two): its data, plus a
        // data chunk btrfs made while the folder was large (1 GiB) that
        // it cannot move, plus the climb's steps; not an eighth of the
        // disk.
        assert!(closed <= used + CLOSED_MARGIN, "the closed folder holds {} MiB for {} MiB used", closed >> 20, used >> 20);
        assert_eq!(rep["machine_level"], "ok", "below the reserve right after the sign-in: {rep}");
        assert!(flaps.is_empty(), "the folder was resized again with nothing changed: {flaps:?}");
        assert!(p.seconds < 2.0 && took < 5.0, "the sign-in took {took:.2} s, its space step {:.2} s", p.seconds);
        assert!(close < 5.0 && reb < 2.0, "the sign-out took {close:.2} s and the rebalance after it {reb:.2} s");
    }
}

// Review 5, C1: the cost of not trimming (measurement only).
#[test]
#[ignore = "root, measurement"]
fn measure_trim_cost() {
    let base = setup("d155-measure", "8G");
    let _torn = Torn(base.clone());
    let vk = create("mt", 8 << 30);
    for round in 0..2 {
        sign_in("mt", &vk).unwrap();
        let home = folder::home_of("mt");
        let chunks: Vec<Vec<u8>> = (0..16u64).map(|i| (0..M).map(|j| ((i * 7919 + j + round).wrapping_mul(2654435761) >> 11) as u8).collect()).collect();
        for k in 0..4 {
            let mut f = File::create(format!("{home}/files/f{k}")).unwrap();
            for i in 0..1024 {
                f.write_all(&chunks[i % 16]).unwrap();
            }
            f.sync_all().unwrap();
        }
        for k in 1..4 {
            std::fs::remove_file(format!("{home}/files/f{k}")).unwrap();
        }
        assert!(sh("sync"));
        let img = disk().image("mt").unwrap();
        let (size, _) = dev_info(&opened("mt").dir).unwrap();
        rouge_peer::log!("MEASURE round {round}: signed in, fs {} MiB, image allocated {} MiB", size >> 20, allocated_bytes(&img) >> 20);
        let (v, c) = super::sign_out("mt", Duration::from_secs(10), || Ok(()));
        c.unwrap();
        rouge_peer::log!("MEASURE round {round}: after sign-out {v}; image allocated {} MiB", allocated_bytes(&img) >> 20);
    }
}

// --- review round 2 (T262), on the real kernel: each written before
// its fix and seen to fail on the branch as it was.

/// A stand-in for the resizer that does `what` first, every time.
fn resize_does(base: &std::path::Path, what: &str) {
    stand_in(base, "resizer.always", what);
}

fn statfs_free(user: &str) -> u64 {
    statfs(&opened(user).dir).unwrap().1
}

// Task T1557: the pass every few seconds is shrinking one person's folder,
// and the shrink takes as long as it may; another person signs in and an
// account is created. Nobody waits for that pass, so it gives way, and
// the folder it was shrinking is not marked as having refused.
#[test]
#[ignore = "root, private mount namespace, dm-crypt and btrfs, a few GiB"]
fn a_request_does_not_wait_for_a_resize_that_nobody_waits_for() {
    let base = setup("t1557", "8G");
    let _torn = Torn(base.clone());
    let (slow, slowing) = (base.join("slow"), base.join("slowing"));
    // The first resize after `slow` is made does not answer.
    resize_does(&base, &format!("if rm {} 2>/dev/null; then touch {}; hang 60; fi", slow.display(), slowing.display()));
    let other = create("wb", 1 << 30);
    let vk = create("wa", 6 << 30);
    sign_in("wa", &vk).unwrap();
    // Nothing of a refusal: the passes do not leave the folder alone.
    let unrefused = |what: &str| {
        let o = opened("wa");
        let f = o.refusal();
        assert!(f.at.is_none() && f.wait == Duration::ZERO, "{what}: a shrink stopped for a request was taken as refused");
    };
    // The pass, with a shrink of wa's folder due, once it is in it.
    let pass = || {
        unfill();
        rebalance();
        fill_partition();
        let _ = std::fs::remove_file(&slowing);
        std::fs::write(&slow, b"").unwrap();
        let pass = std::thread::spawn(|| {
            let t = Instant::now();
            (rebalance(), t.elapsed().as_secs_f64())
        });
        let t = Instant::now();
        while !slowing.exists() {
            assert!(t.elapsed() < Duration::from_secs(60) && !pass.is_finished(), "the pass had no folder to shrink");
            std::thread::sleep(Duration::from_millis(10));
        }
        pass
    };
    let timed = |what: &str, limit: f64, pass: std::thread::JoinHandle<(Vec<String>, f64)>, request: &mut dyn FnMut()| {
        let t = Instant::now();
        request();
        let took = t.elapsed().as_secs_f64();
        let (done, passed) = pass.join().unwrap();
        rouge_peer::log!("MEASURE {what}: {took:.2} s beside a pass of {passed:.2} s: {done:?}");
        // And, the partition being full, the line about the mark.
        assert_eq!(done.first().map(String::as_str), Some("wa: shrink stopped for a request that waits"), "{what}");
        assert!(done[1..].iter().all(|l| l.starts_with("wa: new files may be refused")), "{what}: {done:?}");
        unrefused(what);
        (what.to_string(), took, limit)
    };
    let mut results = vec![timed("sign-in", 5.0, pass(), &mut || drop(sign_in("wb", &other).unwrap()))];
    // Marked, so that a pass grows it by a piece: the partition is full,
    // so none has yet. (A creation takes room back, and the pass it stopped
    // may then have grown the folder already, which ends the mark.)
    assert!(opened("wa").refusal().mark, "a shrink stopped for a request left no mark");
    sign_out("wb");
    results.push(timed("creation", 7.0, pass(), &mut || drop(create("wc", 1 << 30))));
    // With no pass under way, and the partition a little above its
    // reserve: a request shrinks nobody's folder.
    unfill();
    rebalance();
    fill_nearly_all();
    let size_of_wa = || dev_info(&opened("wa").dir).unwrap().0;
    let size = size_of_wa();
    for (what, limit, request) in [
        ("sign-in alone", 5.0, &mut (|| drop(sign_in("wb", &other).unwrap())) as &mut dyn FnMut()),
        ("creation alone", 7.0, &mut || drop(create("wd", 1 << 30))),
    ] {
        let t = Instant::now();
        request();
        let took = t.elapsed().as_secs_f64();
        rouge_peer::log!("MEASURE {what}: {took:.2} s");
        results.push((what.to_string(), took, limit));
        assert_eq!(size_of_wa(), size, "{what} resized another person's folder");
    }
    let late: Vec<_> = results.iter().filter(|(_, took, limit)| took > limit).collect();
    assert!(late.is_empty(), "over their limits: {late:?}");
    sign_out("wb");
    sign_out("wa");
}

// Tasks T354 and T922: a folder gives nothing back for another that is only
// busy, nor for a reading of the partition that is short for a moment.
#[test]
#[ignore = "root, private mount namespace, dm-crypt and btrfs, a few GiB"]
fn a_pass_takes_nothing_back_for_a_busy_folder_or_a_short_reading() {
    let base = setup("t922", "8G");
    let _torn = Torn(base.clone());
    let (a, b) = (create("pa", 6 << 30), create("pb", 1 << 30));
    sign_in("pa", &a).unwrap();
    sign_in("pb", &b).unwrap();
    fill_nearly_all();
    rebalance();
    rebalance();
    let size = |u: &str| dev_info(&opened(u).dir).unwrap().0;
    let was = (size("pa"), size("pb"));
    rouge_peer::log!("MEASURE settled: pa {} MiB, pb {} MiB", was.0 >> 20, was.1 >> 20);
    for busy in ["pa", "pb"] {
        let fl = folder_lock(busy);
        let _held = fl.lock().unwrap();
        let done = rebalance();
        rouge_peer::log!("MEASURE with {busy} busy: {done:?}");
        assert!(size("pa") >= was.0 && size("pb") >= was.1, "a folder gave back room for one that was busy: {done:?}");
    }
    rebalance();
    let was = (size("pa"), size("pb"));
    *SHORT.lock().unwrap() = Some((1 << 30, Instant::now() + Duration::from_millis(500)));
    let done = rebalance();
    *SHORT.lock().unwrap() = None;
    rouge_peer::log!("MEASURE short for a moment: {done:?}");
    assert_eq!((size("pa"), size("pb")), was, "a folder was asked for room on a reading that was short for a moment");
    // Somebody who comes in the wait before the second look is served
    // first: nothing is read again, and nothing asked.
    *SHORT.lock().unwrap() = Some((1 << 30, Instant::now() + Duration::from_secs(30)));
    COMES.store(true, std::sync::atomic::Ordering::SeqCst);
    let looks = SECOND_LOOKS.load(std::sync::atomic::Ordering::SeqCst);
    let done = rebalance();
    assert_eq!(SECOND_LOOKS.load(std::sync::atomic::Ordering::SeqCst), looks, "read again with somebody waiting");
    assert!(!COMES.load(std::sync::atomic::Ordering::SeqCst), "the pass did not wait for a second look");
    WAITING.fetch_sub(1, std::sync::atomic::Ordering::SeqCst);
    *SHORT.lock().unwrap() = None;
    assert!(done.is_empty() && (size("pa"), size("pb")) == was, "{done:?}");
    // Short for longer than that, it is believed.
    *SHORT.lock().unwrap() = Some((1 << 30, Instant::now() + Duration::from_secs(30)));
    let done = rebalance();
    *SHORT.lock().unwrap() = None;
    rouge_peer::log!("MEASURE short and stays so: {done:?}");
    assert!(size("pa") + size("pb") < was.0 + was.1, "no folder gave back");
    sign_out("pa");
    sign_out("pb");
}

// Task T354: a busy folder still counts, so that another does not grow
// into its share, and still gets its own.
#[test]
#[ignore = "root, private mount namespace, dm-crypt and btrfs, a few GiB"]
fn a_busy_folder_keeps_its_share_from_the_others() {
    let base = setup("t354-share", "8G");
    let _torn = Torn(base.clone());
    let (a, b) = (create("pa", 6 << 30), create("pb", 1 << 30));
    sign_in("pa", &a).unwrap();
    sign_in("pb", &b).unwrap();
    // Measured from the registration on, so that it counts while busy.
    assert!(opened("pb").seen.lock().unwrap().is_some());
    fill_nearly_all();
    rebalance();
    rebalance();
    let have = |u: &str| have_of(&opened(u));
    let seen = |u: &str| opened(u).seen.lock().unwrap().expect("never measured").size;
    let was = (seen("pa"), seen("pb"));
    assert_eq!(was, (have("pa").size, have("pb").size));
    assert!(sh(&format!("cd {}/files && head -c 2G /dev/urandom > big && sync -f .", folder::home_of("pa"))));
    unfill();
    let (psize, pfree) = partition().unwrap();
    let both = [have("pa"), have("pb")];
    let share = pass_plan(&Floor::now(psize), pfree as i64, &both, band(psize)).0[0];
    let alone = pass_plan(&Floor::now(psize), pfree as i64, &both[..1], band(psize)).0[0];
    let fl = folder_lock("pb");
    let held = fl.lock().unwrap();
    let done = rebalance();
    drop(held);
    let grew = have("pa").size as i64 - both[0].size as i64;
    rouge_peer::log!("MEASURE pa grew {} MiB, its share {}, alone {}: {done:?}", grew >> 20, share >> 20, alone >> 20);
    // And a resize of the service's own is seen at once.
    let id = state().open["pa"].0;
    let before = have("pa").size;
    take_back_shrink("pa", id, before - (512 << 20), 64 * M, &|| Duration::from_secs(60));
    let left = seen("pa");
    assert!(left < before && left == have("pa").size, "{} MiB seen, {} MiB before", left >> 20, before >> 20);
    assert!(alone > share + (1 << 30) && share > 1 << 29, "no case: {share} {alone}");
    assert!((grew - share).unsigned_abs() <= band(psize), "{done:?}");
    sign_out("pa");
    sign_out("pb");
}

// Task T354: a folder that is not measured is asked nothing, and a pass with
// one does not commit for it every time.
#[test]
#[ignore = "root, private mount namespace, dm-crypt and btrfs, a few GiB"]
fn a_pass_with_a_folder_it_cannot_measure_does_not_commit_each_time() {
    let base = setup("t354", "8G");
    let _torn = Torn(base.clone());
    let keys = [("qa", 6u64 << 30), ("qb", 1 << 30), ("qc", 1 << 30)].map(|(u, max)| (u, create(u, max)));
    for (u, vk) in &keys {
        sign_in(u, vk).unwrap();
    }
    let size = |u: &str| dev_info(&opened(u).dir).unwrap().0;
    for below in [false, true] {
        if below {
            leave_free(reserve(partition().unwrap().0) / 2);
        }
        for _ in 0..3 {
            rebalance();
        }
        let was = ["qa", "qb", "qc"].map(size);
        let fl = folder_lock("qb");
        let _held = fl.lock().unwrap();
        rebalance();
        let commits = COMMITS.get();
        for _ in 0..3 {
            assert_eq!(rebalance(), Vec::<String>::new());
        }
        assert_eq!(COMMITS.get(), commits, "below its reserve: {below}");
        assert_eq!(["qa", "qb", "qc"].map(size), was, "below its reserve: {below}");
    }
    unfill();
    for (u, _) in &keys {
        sign_out(u);
    }
}

// Task T178: a sign-in that fails after it has set room aside leaves the
// holes the image had, and one that is refused leaves the image alone.
#[test]
#[ignore = "root, private mount namespace, dm-crypt and btrfs, a few GiB"]
fn a_sign_in_that_fails_gives_back_the_room_it_set_aside() {
    let base = setup("t178-back", "8G");
    let _torn = Torn(base.clone());
    let vk = create("fa", 6 << 30);
    let img = format!("{}/fa.home", folder::IMAGES);
    let sums = || out(&format!("cd {}/files && sha256sum t178-*", folder::home_of("fa")));
    sign_in("fa", &vk).unwrap();
    assert!(sh(&format!("cd {}/files && head -c 40M /dev/urandom > t178-a && head -c 1M /dev/urandom > t178-b && sync -f .",
                        folder::home_of("fa"))));
    let whole = sums();
    assert!(whole.contains("t178-b"), "{whole}");
    sign_out("fa");
    let file = disk().image("fa").unwrap();
    let map = || holes(&file, 0, file_len(&file).unwrap()).unwrap();
    let (was, held) = (map(), allocated_bytes(&file));
    FILLED.store(true, std::sync::atomic::Ordering::SeqCst);
    let e = sign_in("fa", &vk).unwrap_err();
    assert!(e.contains("filled meanwhile"), "{e}");
    rouge_peer::log!("MEASURE filled meanwhile: {} -> {} MiB set aside", held >> 20, allocated_bytes(&file) >> 20);
    assert_eq!(map(), was);
    // Refused before anything is set aside: not written to at all.
    assert!(sh(&format!("touch {0}.copy && chattr +C {0}.copy && cp --reflink=always {0} {0}.copy && sync", img)));
    let written = std::fs::metadata(&img).unwrap().modified().unwrap();
    let e = sign_in("fa", &vk).unwrap_err();
    assert!(e.starts_with(IMAGE_UNSAFE), "{e}");
    assert_eq!((map(), std::fs::metadata(&img).unwrap().modified().unwrap()), (was, written));
    std::fs::remove_file(format!("{}.copy", img)).unwrap();
    assert!(sh("sync"));
    sign_in("fa", &vk).unwrap();
    assert_eq!(sums(), whole);
    rule_holds("fa");
    sign_out("fa");
}

// Task T354: the minimum is what the folder has free for files, not what
// its superblock reads.
#[test]
#[ignore = "root, private mount namespace, dm-crypt and btrfs, a few GiB"]
fn a_sign_in_gives_the_minimum_in_real_free_room() {
    let base = setup("t354-min", "8G");
    let _torn = Torn(base.clone());
    let vk = create("ma", 4 << 30);
    fill_nearly_all();
    sign_in("ma", &vk).unwrap();
    sh(&format!("cd {}/files && dd if=/dev/urandom of=big bs=1M 2>/dev/null; sync -f .", folder::home_of("ma")));
    let free = || statfs(&opened("ma").dir).unwrap().1;
    rouge_peer::log!("MEASURE filled: {} MiB free", free() >> 20);
    folder::close("ma").unwrap();
    sign_in("ma", &vk).unwrap();
    rouge_peer::log!("MEASURE signed in: {} MiB free", free() >> 20);
    assert!(free() + 8 * M >= min_free_for(4 << 30), "{} MiB free", free() >> 20);
    rule_holds("ma");
    unfill();
    sign_out("ma");
}

// Task T354: a top-up that cannot grow the folder refuses nobody.
#[test]
#[ignore = "root, private mount namespace, dm-crypt and btrfs, a few GiB"]
fn a_sign_in_whose_top_up_fails_opens_the_folder() {
    let base = setup("t354-top", "8G");
    let _torn = Torn(base.clone());
    let vk = create("mb", 4 << 30);
    fill_nearly_all();
    sign_in("mb", &vk).unwrap();
    sh(&format!("cd {}/files && dd if=/dev/urandom of=big bs=1M 2>/dev/null; sync -f .", folder::home_of("mb")));
    folder::close("mb").unwrap();
    // The plan's own growth runs; the top-up's, the second, fails.
    let (first, failed) = (base.join("first"), base.join("failed"));
    resize_does(&base, &format!("if [ -e {f} ] && [ ! -e {d} ]; then touch {d}; exit 1; fi; touch {f}",
                                f = first.display(), d = failed.display()));
    sign_in("mb", &vk).unwrap();
    let o = opened("mb");
    let (free, size) = (statfs(&o.dir).unwrap().1, dev_info(&o.dir).unwrap().0);
    drop(o);
    assert!(failed.exists() && free < min_free_for(4 << 30) - 8 * M, "{} MiB free", free >> 20);
    rule_holds("mb");
    unfill();
    sign_out("mb");
    let held = allocated_bytes(&disk().image("mb").unwrap());
    assert!(held <= DATA_OFFSET + size + STEP, "{} MiB set aside for a file system of {} MiB", held >> 20, size >> 20);
}

/// A full folder of `user`, closed uncut: its next sign-in tops it up.
fn full_folder(user: &str) -> VolumeKey {
    let vk = create(user, 4 << 30);
    fill_nearly_all();
    sign_in(user, &vk).unwrap();
    sh(&format!("cd {}/files && dd if=/dev/urandom of=big bs=1M 2>/dev/null; sync -f .", folder::home_of(user)));
    folder::close(user).unwrap();
    vk
}

// Task T354: the space lock is not held while a sign-in's top-up resizes.
#[test]
#[ignore = "root, private mount namespace, dm-crypt and btrfs, a few GiB"]
fn a_top_up_resizes_without_the_space_lock() {
    let base = setup("t354-lock", "8G");
    let _torn = Torn(base.clone());
    let vk = full_folder("mc");
    let (first, top, free) = (base.join("first"), base.join("top"), base.join("free"));
    // The second resize of the sign-in is the top-up's: it waits for
    // the test's word that the lock could be taken.
    resize_does(&base, &format!("if [ -e {f} ]; then touch {t}; for i in $(seq 100); do [ -e {l} ] && break; sleep 0.1; done; fi; touch {f}",
                                f = first.display(), t = top.display(), l = free.display()));
    std::thread::scope(|s| {
        let asked = s.spawn(|| {
            while !top.exists() {
                std::thread::sleep(Duration::from_millis(20));
            }
            let got = lock_within(Duration::from_secs(2)).is_some();
            std::fs::write(&free, "").unwrap();
            got
        });
        sign_in("mc", &vk).unwrap();
        assert!(asked.join().unwrap(), "the space lock was held through the top-up's resize");
    });
    unfill();
    sign_out("mc");
}

// Task T354: nor does a top-up refuse anyone for a partition it cannot
// read, and a storage error it meets leaves the folder unresized.
#[test]
#[ignore = "root, private mount namespace, dm-crypt and btrfs, a few GiB"]
fn a_top_up_that_meets_an_error_opens_the_folder() {
    let base = setup("t354-err", "8G");
    let _torn = Torn(base.clone());
    let vk = full_folder("md");
    FAIL_READ.set(2);
    sign_in("md", &vk).unwrap();
    assert_eq!(FAIL_READ.get(), 0, "the top-up read nothing");
    assert!(!opened("md").has_failed());
    folder::close("md").unwrap();
    // The third allocation of a sign-in is the top-up's.
    FAIL_ALLOC.set(3);
    sign_in("md", &vk).unwrap();
    assert_eq!(FAIL_ALLOC.get(), 0, "the top-up allocated nothing");
    assert!(opened("md").has_failed());
    unfill();
    sign_out("md");
}

// Task T178: and one that fails after its folder was mounted and grown.
#[test]
#[ignore = "root, private mount namespace, dm-crypt and btrfs, a few GiB"]
fn a_sign_in_that_fails_on_a_mounted_folder_gives_its_room_back() {
    let base = setup("t178-late", "8G");
    let _torn = Torn(base.clone());
    let vk = create("fb", 6 << 30);
    sign_in("fb", &vk).unwrap();
    sign_out("fb");
    let file = disk().image("fb").unwrap();
    let held = allocated_bytes(&file);
    sh("udevadm settle -t 10");
    let dev = disk().device("fb").unwrap();
    dev.activate_with_key(&folder::new_dm_name("fb").unwrap(), &vk).unwrap();
    let fl = folder_lock("fb");
    let found;
    {
        let _held = fl.lock().unwrap();
        let node = crate::dm::node(&folder::dm_name("fb").unwrap()).unwrap();
        let mut plan = before_mount("fb", dev.image(), &node).unwrap();
        let top = folder::mount_top("fb").unwrap();
        assert!(after_mount("fb", &mut plan, dev.image(), &top.to_string_lossy()).unwrap() > plan.found + (1 << 30));
        found = plan.found;
    }
    close_failed_sign_in("fb", dev.image(), Some(found)).unwrap();
    let now = allocated_bytes(&file);
    rouge_peer::log!("MEASURE failed after the growth: {} -> {} MiB set aside", held >> 20, now >> 20);
    assert!(now <= held + 2 * STEP, "{} MiB stayed set aside, {} MiB before", now >> 20, held >> 20);
    assert!(!is_registered("fb") && !folder::is_open("fb").unwrap());
    sign_in("fb", &vk).unwrap();
    rule_holds("fb");
    // Grown and closed uncut: a failed sign-in cuts no lower than what it
    // found, and gives nothing back where the rule does not hold.
    folder::close("fb").unwrap();
    for broken in [false, true] {
        sh("udevadm settle -t 10");
        let dev = disk().device("fb").unwrap();
        dev.activate_with_key(&folder::new_dm_name("fb").unwrap(), &vk).unwrap();
        let top = folder::mount_top("fb").unwrap();
        let found = dev_info(&File::open(&top).unwrap()).unwrap().0;
        if broken {
            punch(&file, DATA_OFFSET + found - M, DATA_OFFSET + found).unwrap();
        }
        let held = allocated_bytes(&file);
        close_failed_sign_in("fb", dev.image(), Some(if broken { 0 } else { found })).unwrap();
        let now = allocated_bytes(&file);
        rouge_peer::log!("MEASURE broken {broken}: found {} MiB, {} -> {} MiB set aside", found >> 20, held >> 20, now >> 20);
        assert!(now + 2 * STEP >= held, "broken {broken}: {} MiB given back", (held - now) >> 20);
    }
}

// Task T178: a need pass that could not read the partition is no pass.
#[test]
#[ignore = "root, private mount namespace, dm-crypt and btrfs, a few GiB"]
fn a_sign_in_whose_need_pass_cannot_read_the_partition_fails() {
    let base = setup("t178-read", "8G");
    let _torn = Torn(base.clone());
    let vk = create("fc", 4 << 30);
    // A folder smaller than it may be, full, and left uncut.
    fill_nearly_all();
    sign_in("fc", &vk).unwrap();
    sh(&format!("cd {}/files && dd if=/dev/urandom of=big bs=1M 2>/dev/null; sync -f .", folder::home_of("fc")));
    folder::close("fc").unwrap();
    unfill();
    leave_free(reserve(partition().unwrap().0) / 2 + 64 * M);
    // The second reading is the need pass's first.
    FAIL_READ.set(2);
    let e = sign_in("fc", &vk).unwrap_err();
    assert!(e.contains("cannot be read"), "{e}");
    assert_eq!(FAIL_READ.get(), 0);
    sign_in("fc", &vk).unwrap();
    unfill();
    sign_out("fc");
}

// Task T178: where the partition gives part of the room a growth was
// planned with, the folder grows by that part.
#[test]
#[ignore = "root, private mount namespace, dm-crypt and btrfs, a few GiB"]
fn a_growth_that_gets_part_of_its_room_grows_by_that_part() {
    let base = setup("t178-part", "8G");
    let _torn = Torn(base.clone());
    let vk = create("fd", 6 << 30);
    sign_in("fd", &vk).unwrap();
    sign_out("fd");
    *BEFORE_ALLOCATING.lock().unwrap() = Some(|| leave_free(200 * M));
    let plan = sign_in("fd", &vk).unwrap();
    let size = dev_info(&opened("fd").dir).unwrap().0;
    rouge_peer::log!("MEASURE part: {} -> {} MiB, planned {}", plan.found >> 20, size >> 20, plan.grow_to >> 20);
    assert!(size > plan.found && size < plan.found + 256 * M, "{} MiB from {} MiB", size >> 20, plan.found >> 20);
    let image = disk().image("fd").unwrap();
    let reached = holes(&image, DATA_OFFSET, file_len(&image).unwrap()).unwrap()[0].0 - DATA_OFFSET;
    assert_eq!(size, round_down(reached), "set aside to {} MiB", reached >> 20);
    rule_holds("fd");
    unfill();
    sign_out("fd");
}

// Task T178: the service's own sign-in gives back what it set aside when a
// step after the plan fails.
#[cfg(feature = "test-hook")]
#[test]
#[ignore = "root, private mount namespace, dm-crypt and btrfs, a few GiB"]
fn the_services_sign_in_that_fails_gives_its_room_back() {
    let base = setup("t178-own", "8G");
    let _torn = Torn(base.clone());
    sh("udevadm settle -t 10");
    crate::own::account_for_tests(&base.join("area"), "fc", 6 << 30, "correct horse battery").unwrap();
    // In one process there is one service, so its wipe of a name that has a change
    // and no more is here too (task T2341).
    assert_eq!(crate::own::wipe_for_tests("gone"), Err(format!("gone{}", crate::steps::NO_ACCOUNT)));
    let area = crate::store::Area::open(&base.join("area")).unwrap();
    area.write_intent("gone", &crate::store::Intent::Passwd { kind: "password".into(), old: 0, new: 2, verified: true, before: vec![0, 1], uuid: "x".into(),
                                                             fp: "x".into(), sweep: vec![], entry: None }).unwrap();
    assert_eq!(crate::own::wipe_for_tests("gone").map(|r| r["erased_keyslots"].clone()), Ok(serde_json::json!(0)));
    assert_eq!(area.read_intent("gone"), Ok(None));
    let file = disk().image("fc").unwrap();
    let held = allocated_bytes(&file);
    std::fs::write("/run/rouge/accounts/test-pause", "fail signin fc 1\n").unwrap();
    let e = crate::own::sign_in_for_tests("fc", "correct horse battery").unwrap_err();
    assert!(e.contains("the test hook failed signin"), "{e}");
    let now = allocated_bytes(&file);
    rouge_peer::log!("MEASURE the service's sign-in failed: {} -> {} MiB set aside", held >> 20, now >> 20);
    assert!(now <= held + 2 * STEP, "{} MiB stayed set aside, {} MiB before", now >> 20, held >> 20);
    assert!(!folder::is_open("fc").unwrap());
    // The next one opens it, and each part of it that can take long has its name
    // (task T2409). In one process there is one service, so it is here.
    std::fs::remove_file("/run/rouge/accounts/test-pause").unwrap();
    crate::slow::every();
    let t = Instant::now();
    crate::own::sign_in_for_tests("fc", "correct horse battery").unwrap();
    let (took, steps) = (t.elapsed(), crate::slow::every());
    let named: Duration = steps.iter().map(|(_, t)| *t).sum();
    rouge_peer::log!("MEASURE a sign-in of {:.3} s, {:.3} s of it without a name: {steps:?}", took.as_secs_f64(), took.saturating_sub(named).as_secs_f64());
    assert!(named <= took, "a wait inside another was counted twice");
    let names: BTreeSet<&str> = steps.iter().map(|(s, _)| *s).collect();
    let long = ["waiting for the user's lock", "looking for a change that was cut", "closing what was left open", "making a loop device",
                "reading the folder's header", "checking the password", "waiting for a turn", "opening a key slot", "reading a key slot",
                "opening the volume", "opening the folder", "waiting for the folder's lock", "waiting for the space lock", "planning the folder's space",
                "mounting the folder", "giving the folder its space", "measuring the space", "making the session's files", "noting the sign-in",
                "writing the records", "letting a loop device go", "writing the lists of accounts"];
    assert_eq!(long.iter().filter(|s| !names.contains(*s)).collect::<Vec<_>>(), Vec::<&&str>::new(), "without a name; there are {names:?}");
    sign_out("fc");
    // An account of an earlier layout, whose record says none (T2983): refused
    // before its image is opened, which stays as it was, byte for byte.
    let old = crate::record::Record { folder_layout: 0, ..area.read_record("fc").unwrap().unwrap() };
    area.write_record(&old).unwrap();
    let image = format!("{}/fc.home", folder::IMAGES);
    let of = || (out(&format!("sha256sum {image}")), std::fs::metadata(&image).unwrap().modified().unwrap());
    let before = of();
    let e = crate::own::sign_in_for_tests("fc", "correct horse battery").unwrap_err();
    assert_eq!(e, crate::home::OLD);
    assert_eq!(of(), before);
    assert!(!folder::is_open("fc").unwrap() && !mounts::is_mounted(&folder::home_of("fc")));
    // So are a password change and a repair, before a key slot is tried.
    for req in [serde_json::json!({"op": "passwd", "user": "fc", "password": "correct horse battery", "new_password": "another horse battery"}),
                serde_json::json!({"op": "repair", "user": "fc", "recovery_key": "no key", "new_password": "another horse battery"})] {
        assert_eq!(crate::own::request_for_tests(req.clone()), Err(crate::home::OLD.to_string()), "{req}");
        assert_eq!(of(), before, "{req}");
    }
    // A record that says a later layout is refused as early, and is not
    // listed as an earlier one.
    area.write_record(&crate::record::Record { folder_layout: 4, ..old.clone() }).unwrap();
    assert_eq!(crate::own::sign_in_for_tests("fc", "correct horse battery").unwrap_err(), crate::home::NEWER);
    assert_eq!(of(), before);
    let list = crate::own::request_for_tests(serde_json::json!({"op": "list"})).unwrap();
    assert_eq!(list["users"][0]["old_layout"], false, "{list}");
    // No record, and a change that was cut which writes an earlier one: asked
    // again after the recovery.
    area.remove_record("fc").unwrap();
    area.write_intent("fc", &crate::store::Intent::Update { record: old.clone(), sweep: vec![], entry: None }).unwrap();
    assert_eq!(crate::own::sign_in_for_tests("fc", "correct horse battery").unwrap_err(), crate::home::OLD);
    assert!(!folder::is_open("fc").unwrap() && !mounts::is_mounted(&folder::home_of("fc")));
    // Removing it is as for any account (not an administrator's here: it is
    // the only account).
    area.write_record(&crate::record::Record { admin: false, ..old }).unwrap();
    crate::own::wipe_for_tests("fc").unwrap();
    assert!(!std::path::Path::new(&image).exists() && area.read_record("fc").unwrap().is_none());
}

/// A growth that a request stops while its room is being set aside grows
/// into all that was set aside, so that no plan loses it.
#[test]
#[ignore = "root, private mount namespace, dm-crypt and btrfs"]
fn a_growth_stopped_for_a_request_grows_into_what_was_set_aside() {
    let base = setup("t1557-grow", "8G");
    let _torn = Torn(base.clone());
    let vk = create("ga", 6 << 30);
    sign_in("ga", &vk).unwrap();
    let o = opened("ga");
    let shrunk_to = shrink_open("ga", &o, 1 << 30, Duration::from_secs(60), &|| false).unwrap();
    let asked = Cell::new(0);
    let now = grow_within("ga", &o, 1 << 30, Duration::from_secs(60), &|| {
        asked.set(asked.get() + 1);
        asked.get() > 3
    })
    .unwrap();
    rouge_peer::log!("ga: {} -> {} MiB, asked {} times", shrunk_to >> 20, now >> 20, asked.get());
    assert!(now > shrunk_to && now < shrunk_to + (1 << 30), "not stopped part of the way: {} MiB", now >> 20);
    assert_eq!(dev_info(&o.dir).unwrap().0, now);
    rule_holds("ga");
    // Nothing set aside beyond the next boundary above the new end.
    assert!(allocated_bytes(&o.image) <= DATA_OFFSET + now + STEP, "{} MiB held for {} MiB", allocated_bytes(&o.image) >> 20, now >> 20);
    drop(o);
    sign_out("ga");
}

/// A shrink that was done just before its program was ended for a
/// request: the program is asked for that size once more, and what the
/// shrink freed is given back on its word.
#[test]
#[ignore = "root, private mount namespace, dm-crypt and btrfs"]
fn a_shrink_done_as_it_is_stopped_is_read_from_the_folder() {
    let base = setup("t1557-done", "8G");
    let _torn = Torn(base.clone());
    let vk = create("da", 4 << 30);
    sign_in("da", &vk).unwrap();
    let done = base.join("done");
    let flag = slow_resize(&base, &format!("real $1; touch {}; hang 60", done.display()));
    let o = opened("da");
    let (size, held) = (dev_info(&o.dir).unwrap().0, allocated_bytes(&o.image));
    let free = partition().unwrap().1;
    std::fs::write(&flag, b"").unwrap();
    let r = shrink_giving("da", &o, size - (512 << 20), Duration::from_secs(30), &|| false, &|| done.exists()).unwrap();
    let now = dev_info(&o.dir).unwrap().0;
    rouge_peer::log!("da: {} -> {} MiB, told {r:?}", size >> 20, now >> 20);
    assert!(now < size && r == Some(now));
    // Punched from the next multiple of 64 MiB above the new end.
    sh("sync");
    let (after, free1) = (allocated_bytes(&o.image), partition().unwrap().1);
    rouge_peer::log!("da: {} -> {} MiB allocated, partition free {} -> {} MiB", held >> 20, after >> 20, free >> 20, free1 >> 20);
    assert!(held - after >= 448 * M && free1 >= free + 384 * M, "what the shrink freed is still set aside");
    assert!(!o.refusal().mark);
    rule_holds("da");
    drop(o);
    sign_out("da");
}

// Task T178: a resize that has to stop, by the budget, a request that
// waits or a close, is asked to with SIGTERM and ends by itself; one
// ended by a signal is a failure; a cancel left over from the resize
// before does not fail the next.
#[test]
#[ignore = "root, private mount namespace, dm-crypt and btrfs"]
fn a_resize_told_to_stop_ends_by_itself() {
    let base = setup("t178-stops", "4G");
    let _torn = Torn(base.clone());
    let vk = create("na", 3 << 30);
    sign_in("na", &vk).unwrap();
    let (runs, ends, stale, killed) = (base.join("runs"), base.join("ends"), base.join("stale"), base.join("killed"));
    // Every resize notes that it began and, only if it was not killed,
    // that it ended.
    resize_does(&base, &format!(
        "if rm {s} 2>/dev/null; then exit {c}; fi; if rm {k} 2>/dev/null; then kill -KILL $$; fi; \
         echo $$ >> {r}; trap 'echo $$ >> {e}' EXIT; hang 30",
        s = stale.display(), c = resizer::CANCELLED, k = killed.display(), r = runs.display(), e = ends.display()));
    let o = opened("na");
    let (size, _) = dev_info(&o.dir).unwrap();
    let to = size - (64 << 20);
    let lines = |p: &std::path::Path| std::fs::read_to_string(p).unwrap_or_default().lines().count();
    let t0 = Instant::now();
    let after = |d: Duration| {
        let t = Instant::now();
        move || t.elapsed() >= d
    };
    // The budget.
    let r = resize("na", &o.dir, to, Duration::from_millis(500), &|| false);
    assert!(r.as_ref().is_err_and(|e| e.contains("no answer after") && e.ends_with("; cancelled")), "{r:?}");
    assert_eq!(shrink_error_kind(&r.unwrap_err()), "Busy");
    // The folder is being closed.
    let r = resize("na", &o.dir, to, Duration::from_secs(30), &after(Duration::from_millis(500)));
    assert!(r.as_ref().is_err_and(|e| e.contains("being closed") && e.ends_with("; cancelled")), "{r:?}");
    // A request that waits.
    let waits = after(Duration::from_millis(500));
    let r = resize_for("na", &o.dir, to, Duration::from_secs(30), None, &|| waits().then_some(Stop::Request));
    assert!(matches!(r, Resized::ForRequest), "{r:?}");
    assert_eq!((lines(&runs), lines(&ends)), (3, 3), "a resize did not end by itself");
    assert_eq!(strays("na"), 0);
    assert!(t0.elapsed() < Duration::from_secs(20), "a resize waited out its stand-in");
    // Cancelled by nobody here: asked again, once.
    std::fs::write(&stale, b"").unwrap();
    let r = resize("na", &o.dir, to, Duration::from_secs(1), &|| false);
    assert!(!stale.exists() && r.as_ref().is_err_and(|e| e.contains("no answer after")), "{r:?}");
    assert_eq!(lines(&runs), 4);
    // Ended by a signal: not the service's, and a failure.
    std::fs::write(&killed, b"").unwrap();
    let r = resize("na", &o.dir, to, Duration::from_secs(30), &|| false);
    assert!(r.as_ref().is_err_and(|e| shrink_error_kind(e) == "Failed"), "{r:?}");
    drop(o);
    sign_out("na");
}

/// A resizer of this test's that has stopped itself.
fn stopped_resizer() -> Option<libc::pid_t> {
    std::fs::read_dir("/proc").unwrap().flatten().find_map(|e| {
        let pid: libc::pid_t = e.file_name().to_str()?.parse().ok()?;
        let stat = std::fs::read_to_string(e.path().join("stat")).ok()?;
        let mut after = stat.rsplit_once(") ")?.1.split(' ');
        let (state, parent) = (after.next()?, after.next()?);
        (state == "T" && parent == std::process::id().to_string()).then_some(pid)
    })
}

/// Ends a stopped resizer that a failed test would leave, and whoever
/// waits for it.
struct EndStopped;

impl Drop for EndStopped {
    fn drop(&mut self) {
        if std::thread::panicking() {
            STOP_AT_START.store(false, std::sync::atomic::Ordering::SeqCst);
            while let Some(p) = stopped_resizer() {
                // SAFETY: a stopped child of this process.
                unsafe {
                    libc::kill(p, libc::SIGKILL);
                    libc::kill(p, libc::SIGCONT);
                }
                std::thread::sleep(Duration::from_millis(50));
            }
        }
    }
}

// Task T178: the resizer has its folder from its first moment, as its
// standard input: the service may close its own descriptor and the number
// may be another folder's before the resizer has done anything.
#[test]
#[ignore = "root, private mount namespace, dm-crypt and btrfs"]
fn a_resize_keeps_its_folder_when_the_number_is_given_to_another() {
    let base = setup("t178-number", "4G");
    let _torn = Torn(base.clone());
    for u in ["xa", "xb"] {
        let vk = create(u, 1 << 30);
        sign_in(u, &vk).unwrap();
    }
    let (a, b) = (opened("xa"), opened("xb"));
    let (size_a, size_b) = (dev_info(&a.dir).unwrap().0, dev_info(&b.dir).unwrap().0);
    let to = size_a - (64 << 20);
    let n = a.dir.as_raw_fd();
    // SAFETY: a copy of a descriptor this test holds open.
    let kept = unsafe { libc::dup(n) };
    assert!(kept >= 0);
    STOP_AT_START.store(true, std::sync::atomic::Ordering::SeqCst);
    let r = std::thread::scope(|sc| {
        let _end = EndStopped;
        let resizing = sc.spawn(|| resize("xa", &a.dir, to, Duration::from_secs(60), &|| false));
        let t = Instant::now();
        let pid = loop {
            if let Some(p) = stopped_resizer() {
                break p;
            }
            assert!(t.elapsed() < Duration::from_secs(10) && !resizing.is_finished(), "no resizer stopped");
            std::thread::sleep(Duration::from_millis(10));
        };
        // SAFETY: the number of the first folder's descriptor now names
        // the second's; then the resizer goes on.
        unsafe {
            assert_eq!(libc::dup2(b.dir.as_raw_fd(), n), n);
            libc::kill(pid, libc::SIGCONT);
        }
        resizing.join().unwrap()
    });
    STOP_AT_START.store(false, std::sync::atomic::Ordering::SeqCst);
    // SAFETY: the number names the first folder again.
    unsafe {
        assert_eq!(libc::dup2(kept, n), n);
        libc::close(kept);
    }
    r.unwrap();
    assert_eq!((dev_info(&a.dir).unwrap().0, dev_info(&b.dir).unwrap().0), (to, size_b), "another folder was resized");
    drop((a, b));
    sign_out("xb");
    // One that does not end when told: the sign-out is refused, nothing
    // unmounted, and succeeds once it has ended.
    set_kill_wait(Duration::from_secs(1));
    folder::set_flush_ceiling(Duration::from_secs(2));
    {
        let _end = EndStopped;
        STOP_AT_START.store(true, std::sync::atomic::Ordering::SeqCst);
        let id = state().open["xa"].0;
        let r = with_folder("xa", id, |o| resize("xa", &o.dir, to - (1 << 20), Duration::from_secs(1), &|| false)).unwrap();
        STOP_AT_START.store(false, std::sync::atomic::Ordering::SeqCst);
        assert!(r.as_ref().is_err_and(|e| e.contains("still not ended")) && strays("xa") == 1, "{r:?}");
        let (v, c) = super::sign_out("xa", Duration::from_secs(10), || Ok(()));
        assert!(c.as_ref().is_err_and(|e| e.starts_with("Busy") && e.contains("not ended")), "{v} {c:?}");
        assert!(mounts::is_mounted(&folder::home_of("xa")));
        // SAFETY: the resizer of this test, not yet reaped.
        unsafe { libc::kill(stopped_resizer().expect("still stopped"), libc::SIGCONT) };
        let t = Instant::now();
        while strays("xa") > 0 {
            assert!(t.elapsed() < Duration::from_secs(10), "it did not end once continued");
            std::thread::sleep(Duration::from_millis(20));
        }
    }
    folder::set_flush_ceiling(folder::FLUSH_CEILING);
    assert_eq!(adopt("xa", disk().image("xa").unwrap()), Ok(0));
    plain(&sign_out("xa"));
}

// Task T178, on the real kernel: shrinks that move data, cancelled after
// different times, leave the folder writable, at its size and whole.
#[test]
#[ignore = "root, private mount namespace, dm-crypt and btrfs, a few GiB"]
fn a_cancelled_shrink_leaves_the_folder_writable() {
    let base = setup("t178-cancel", "8G");
    let _torn = Torn(base.clone());
    let vk = create("ce", 6 << 30);
    sign_in("ce", &vk).unwrap();
    let home = folder::home_of("ce");
    assert!(sh(&format!("cd {home}/files && for i in $(seq 1 32); do head -c 128M /dev/urandom > f$i; sync -f .; done && \
                         rm $(seq -f f%g 1 16) && sync -f . && btrfs filesystem sync . >/dev/null")));
    let whole = sums("ce");
    let o = opened("ce");
    let (size, _) = dev_info(&o.dir).unwrap();
    let to = 3072 * M;
    // 24 shrinks cut short at various points, then 24 more while a
    // person writes beside them.
    for beside in [false, true] {
        let over = std::sync::atomic::AtomicBool::new(false);
        let (stopped, cancelled, wrote) = std::thread::scope(|sc| {
            // A failure in here ends the writer too.
            let _over = Over(&over);
            let writer = beside.then(|| {
                sc.spawn(|| {
                    let mut wrote = vec![None; 32];
                    for k in 0u64.. {
                        if over.load(std::sync::atomic::Ordering::SeqCst) {
                            break;
                        }
                        let at = (k % 32) as usize;
                        let mut f = File::create(format!("{home}/files/w{at}")).unwrap();
                        f.write_all(&vec![k as u8; 4 << 20]).unwrap();
                        f.sync_data().unwrap();
                        wrote[at] = Some(k as u8);
                        std::thread::sleep(Duration::from_millis(20));
                    }
                    wrote
                })
            });
            let (mut cancelled, mut no_room, mut unstarted, mut refused, mut done, mut back) = (0, 0, 0, 0, 0, Vec::new());
            for i in 0..24 {
                let budget = Duration::from_millis([20, 50, 100, 200][i % 4]);
                let t0 = Instant::now();
                match resize("ce", &o.dir, to, budget, &|| false) {
                    Ok(()) => {
                        done += 1;
                        resize("ce", &o.dir, size, Duration::from_secs(30), &|| false).unwrap();
                    }
                    Err(e) => {
                        // Told to stop, as the kernel named it: cancelled,
                        // "no room" (it forgot the cancel), or stopped
                        // before it began. Beside a writer it may also be
                        // refused for room before it is told anything.
                        if e.ends_with("; cancelled") {
                            cancelled += 1;
                        } else if e.ends_with("; no room") {
                            no_room += 1;
                        } else if never_started(&e) {
                            unstarted += 1;
                        } else {
                            assert!(beside && e.ends_with("no room for what the folder holds"), "{e}");
                            refused += 1;
                        }
                        if !e.ends_with("folder holds") {
                            back.push(t0.elapsed().saturating_sub(budget).as_secs_f64());
                        }
                        assert_eq!(dev_info(&o.dir).unwrap().0, size, "after {e}");
                    }
                }
                assert!(sh(&format!("head -c 4M /dev/urandom > {home}/files/still && sync -f {home}/files")), "not writable after try {i}");
                assert_eq!(strays("ce"), 0);
            }
            over.store(true, std::sync::atomic::Ordering::SeqCst);
            back.sort_by(f64::total_cmp);
            rouge_peer::log!("MEASURE shrinks beside a writer: {beside}: {cancelled} cancelled, {no_room} no room, {unstarted} not started, {refused} refused for room on their own, {done} done; \
                       back after the budget: median {:.3} s, longest {:.3} s",
                      back.get(back.len() / 2).copied().unwrap_or(0.0), back.last().copied().unwrap_or(0.0));
            (cancelled + no_room + unstarted, cancelled, writer.map(|w| w.join().unwrap()))
        });
        if beside {
            assert!(stopped >= 8, "{stopped} of 24 stopped without having shrunk: the test proves little");
        } else {
            assert!(cancelled >= 8, "{cancelled} cancelled of 24: the test proves little");
        }
        assert!(sh("sync; echo 3 > /proc/sys/vm/drop_caches"));
        assert_eq!(out(&format!("cd {home}/files && sha256sum f*")), whole, "a file changed");
        for (at, k) in wrote.into_iter().flatten().enumerate() {
            if let Some(k) = k {
                assert!(std::fs::read(format!("{home}/files/w{at}")).unwrap() == vec![k; 4 << 20], "w{at} changed");
            }
        }
    }
    drop(o);
    sign_out("ce");
}

/// Sets the flag when dropped.
struct Over<'a>(&'a std::sync::atomic::AtomicBool);

impl Drop for Over<'_> {
    fn drop(&mut self) {
        self.0.store(true, std::sync::atomic::Ordering::SeqCst);
    }
}

// Task T178: "no room" after a stop of ours is a stop: busy, no next
// target, the folder marked. Without a stop of ours it is a refusal for
// room.
#[test]
#[ignore = "root, private mount namespace, dm-crypt and btrfs"]
fn no_room_after_a_stop_is_a_stop() {
    let base = setup("t178-noroom", "4G");
    let _torn = Torn(base.clone());
    let vk = create("nr", 3 << 30);
    sign_in("nr", &vk).unwrap();
    let tries = base.join("tries");
    let count = || std::fs::read_to_string(&tries).map_or(0, |t| t.lines().count());
    // Answers "no room" once it is told to stop.
    resize_does(&base, &format!("echo x >> {}; sleep 30 >/dev/null 2>&1 & s=$!; trap 'kill $s; exit {}' TERM; wait $s",
                                tries.display(), resizer::NO_ROOM));
    let o = opened("nr");
    let (size, _) = dev_info(&o.dir).unwrap();
    let to = size - (512 << 20);
    let e = resize("nr", &o.dir, to, Duration::from_millis(500), &|| false).unwrap_err();
    assert!(e.ends_with("; no room") && shrink_error_kind(&e) == "Busy", "{e}");
    // A stop only once the stand-in has set its trap.
    let t = Instant::now();
    let r = resize_for("nr", &o.dir, to, Duration::from_secs(30), None,
                       &|| (t.elapsed() >= Duration::from_millis(500)).then_some(Stop::Request));
    assert!(matches!(r, Resized::ForRequest), "{r:?}");
    // The ladder: one target, and the mark.
    let before = count();
    let e = shrink_open("nr", &o, to, Duration::from_millis(500), &|| false).unwrap_err();
    assert!(shrink_error_kind(&e) == "Busy" && count() == before + 1, "{e}: {} tries", count() - before);
    assert!(o.refusal().mark);
    // Not told to stop: a refusal for room, and the next targets.
    resize_does(&base, &format!("echo x >> {}; exit {}", tries.display(), resizer::NO_ROOM));
    let r = resize_for("nr", &o.dir, to, Duration::from_secs(30), None, &|| None);
    assert!(matches!(r, Resized::NoRoom(_)), "{r:?}");
    let before = count();
    assert_eq!(shrink_open("nr", &o, to, Duration::from_secs(30), &|| false), Ok(size));
    assert!(count() > before + 1, "no next target after a refusal for room");
    drop(o);
    sign_out("nr");
}

// Task T178: a sign-in whose resize is stopped because everyone is signed
// out is busy, not out of space; one refused for room is out of space.
#[test]
#[ignore = "root, private mount namespace, dm-crypt and btrfs"]
fn a_sign_in_stopped_by_the_sign_out_of_everyone_is_busy() {
    let base = setup("t178-allout", "4G");
    let _torn = Torn(base.clone());
    let vk = create("ao", 3 << 30);
    sign_in("ao", &vk).unwrap();
    let (size, _) = dev_info(&opened("ao").dir).unwrap();
    let path = format!("{}/files", folder::home_of("ao"));
    let image = disk().image("ao").unwrap();
    let mut plan = Plan { found: size, shrink_to: Some(size - (512 << 20)), grow_to: size, taken_back: Vec::new(), allocated: 0, seconds: 0.0, failed: None };
    let began = base.join("began");
    resize_does(&base, &format!("touch {}; hang 30", began.display()));
    let r = std::thread::scope(|sc| {
        let signing_in = sc.spawn(|| after_mount("ao", &mut plan, &image, &path));
        let t = Instant::now();
        while !began.exists() {
            assert!(t.elapsed() < Duration::from_secs(10) && !signing_in.is_finished(), "no resize began");
            std::thread::sleep(Duration::from_millis(10));
        }
        // The stand-in has its trap by now.
        std::thread::sleep(Duration::from_millis(200));
        let _all = SigningAllOut::begin();
        signing_in.join().unwrap()
    });
    assert!(r.as_ref().is_err_and(|e| e.starts_with("Busy")), "{r:?}");
    resize_does(&base, &format!("exit {}", resizer::NO_ROOM));
    let r = after_mount("ao", &mut plan, &image, &path);
    assert!(r.as_ref().is_err_and(|e| e.starts_with("NoDiskSpace")), "{r:?}");
    // A resize that fails is not a full disk.
    resize_does(&base, &format!("exit {}", resizer::FAILED));
    let r = after_mount("ao", &mut plan, &image, &path);
    assert!(r.as_ref().is_err_and(|e| !e.starts_with("NoDiskSpace") && !e.starts_with("Busy")), "{r:?}");
    sign_out("ao");
}

/// An account made at the smallest size on a partition as full as it may
/// be, then signed in: its `min_free`, from a person who has it to give.
#[test]
#[ignore = "root, private mount namespace, dm-crypt and btrfs, a few GiB"]
fn a_new_account_on_a_full_partition_gets_its_min_free_at_its_first_sign_in() {
    let base = setup("t1557-first", "8G");
    let _torn = Torn(base.clone());
    let giver = create("fa", 6 << 30);
    sign_in("fa", &giver).unwrap();
    let p = partition().unwrap().0;
    leave_free(creation_floor(p) + MIN_FS + 40 * M);
    let size = dev_info(&opened("fa").dir).unwrap().0;
    let vk = create("fb", 6 << 30);
    assert_eq!(dev_info(&opened("fa").dir).unwrap().0, size, "the creation shrank a folder");
    // No slack left: what the new folder lacks is the other person's.
    leave_free(reserve(p) / 2);
    let plan = sign_in("fb", &vk).unwrap();
    let free = statfs_free("fb");
    rouge_peer::log!("fb: {plan:?}; {} MiB free", free >> 20);
    assert_eq!(plan.found, MIN_FS, "{plan:?}");
    assert!(plan.taken_back.iter().any(|t| t.starts_with("fa:")), "{plan:?}");
    // What it lacks is read from its superblock, which says more free than
    // the mounted file system does (as in g3): a usable folder is asked.
    assert!(plan.grow_to > plan.found && free >= settings().min_free / 2, "{plan:?}, {} MiB free", free >> 20);
    assert_eq!(write_random(&format!("{}/files/f", folder::home_of("fb")), 128), (128, None));
    rule_holds("fa");
    rule_holds("fb");
    sign_out("fb");
    sign_out("fa");
}

/// The smallest folder and its header, above half the reserve and above a
/// floor held: no lower, and NoDiskSpace where nobody can give.
#[test]
#[ignore = "root, private mount namespace, dm-crypt and btrfs"]
fn a_creation_keeps_half_the_reserve_and_a_floor_held() {
    let base = setup("t1557-floor", "8G");
    let _torn = Torn(base.clone());
    // 8 GiB: a reserve of 1024 MiB. The smallest folder and its header
    // are 272 MiB: above half the reserve 784, above 700 held 972.
    assert_eq!(reserve(partition().unwrap().0), 1024 * M);
    let begin = |u: &str| disk().begin(u, 1 << 30);
    leave_free(760 * M);
    assert!(begin("ca").unwrap_err().starts_with("NoDiskSpace"));
    leave_free(808 * M);
    begin("cb").unwrap();
    let h = hold_for_test(700 * M);
    leave_free(948 * M);
    assert!(begin("cc").unwrap_err().starts_with("NoDiskSpace"));
    leave_free(996 * M);
    begin("cd").unwrap();
    drop(h);
    for u in ["ca", "cb", "cc", "cd"] {
        let _ = disk().remove_unfinished(u);
    }
    // Short by less than a STEP, with a folder open: it gives.
    assert!(sh(&format!("rm -rf {}/.fill; sync", folder::IMAGES)));
    let vk = create("ce", 4 << 30);
    sign_in("ce", &vk).unwrap();
    leave_free(760 * M);
    let size = dev_info(&opened("ce").dir).unwrap().0;
    begin("cf").unwrap();
    let now = dev_info(&opened("ce").dir).unwrap().0;
    rouge_peer::log!("ce gave: {} -> {} MiB", size >> 20, now >> 20);
    assert!(now < size);
    let _ = disk().remove_unfinished("cf");
    sign_out("ce");
}

/// The partition filled but for the reserve and a little.
fn fill_nearly_all() {
    let i = folder::IMAGES;
    let (size, free) = partition().unwrap();
    let by = free.saturating_sub(reserve(size) + (64 << 20));
    if by > 0 {
        assert!(sh(&format!("mkdir -p {i}/.fill && fallocate -l {by} {i}/.fill/n && sync")));
    }
}

// Task T2479: a folder filled to its end, with room above the reserve that
// is under the band (1 GiB on this 200 GiB partition). The next pass gives
// it all of that, and its person can write again.
#[test]
#[ignore = "root, private mount namespace, dm-crypt and btrfs"]
fn a_full_folder_gets_the_room_that_is_under_the_band() {
    let base = setup("t2479-band", "200G");
    let _torn = Torn(base.clone());
    let vk = create("ba", 3 << 30);
    // Its largest size raised (the image's length, sparse), so that it may
    // grow; the partition filled before its share could be all of it.
    let i = folder::IMAGES;
    assert!(sh(&format!("truncate -s 20G {i}/ba.home")));
    let (p, free) = partition().unwrap();
    assert_eq!(band(p), 1 << 30);
    assert!(sh(&format!("mkdir -p {i}/.fill && fallocate -l {} {i}/.fill/n && fallocate -l 900M {i}/.fill/later && sync",
                        free - reserve(p) - (4 << 30))));
    sign_in("ba", &vk).unwrap();
    rebalance();
    let home = format!("{}/files", folder::home_of("ba"));
    assert!(sh(&format!("i=0; while fallocate -l 64M {home}/f$i 2>/dev/null; do i=$((i+1)); done; \
                         while fallocate -l 1M {home}/m$i 2>/dev/null; do i=$((i+1)); done; sync -f {home}")));
    let above = |what: &str| {
        sh(&format!("btrfs filesystem sync {i}"));
        let above = partition().unwrap().1 as i64 - reserve(p) as i64;
        rouge_peer::log!("{what}: {} MiB free in the folder, {} MiB above the reserve", statfs_free("ba") >> 20, above >> 20);
        above
    };
    let before = above("full");
    assert!(sh(&format!("rm {i}/.fill/later; sync")));
    let t = Instant::now();
    while above("room made") < before + 850 * M as i64 && t.elapsed() < Duration::from_secs(60) {
        std::thread::sleep(Duration::from_secs(2));
    }
    let room = above("before the pass");
    assert!((1..band(p) as i64).contains(&room) && statfs_free("ba") < 32 * M, "the case is not set up");
    let (n, e) = write_until_full(&format!("{home}/refused"), 64 * M);
    assert!(n < 64 * M && e == Some(libc::ENOSPC), "{n} bytes were taken, {e:?}");
    let size = dev_info(&opened("ba").dir).unwrap().0;
    // Not while that room is held for an update.
    let hold = hold_for_test(reserve(p) + band(p));
    assert_eq!(rebalance(), Vec::<String>::new());
    drop(hold);
    // Of one in the middle of that room, only what is above it.
    let hold = hold_for_test(reserve(p) + 500 * M);
    rebalance();
    let part = dev_info(&opened("ba").dir).unwrap().0 - size;
    let left = above("with 500 MiB of it held") - 500 * M as i64;
    assert!((left - 64 * M as i64..=left + room - 500 * M as i64).contains(&(part as i64)) && left > -(8 * M as i64),
            "{} MiB given, {} MiB left above the hold", part >> 20, left >> 20);
    assert!(sh(&format!("fallocate -l {part} {home}/held; sync -f {home}")));
    drop(hold);
    let done = rebalance();
    let left = above("after the pass");
    let grew = dev_info(&opened("ba").dir).unwrap().0 - size;
    assert!(grew as i64 >= room - 64 * M as i64, "{} of {} MiB given: {done:?}", grew >> 20, room >> 20);
    assert!(left >= -(64 * M as i64), "{} MiB of the reserve taken", -left >> 20);
    assert_eq!(rebalance(), Vec::<String>::new(), "the pass after it moved something");
    let fits = statfs_free("ba") - 32 * M;
    let (n, e) = write_until_full(&format!("{home}/taken"), fits);
    assert!(fits > 400 * M && n == fits && e.is_none(), "{n} of {fits} bytes were taken, {e:?}");
    rule_holds("ba");
    // Another pass has nothing to do.
    assert_eq!(rebalance(), Vec::<String>::new());
    sign_out("ba");
}

// Task T2479: a shrink leaves up to 63 MiB set aside past the end of the
// file system. A growth takes them along, or a few MiB above the reserve
// would be a resize at every pass until they are used up.
#[test]
#[ignore = "root, private mount namespace, dm-crypt and btrfs"]
fn what_is_set_aside_past_the_end_goes_into_one_growth() {
    let base = setup("t2479-past", "200G");
    let _torn = Torn(base.clone());
    let vk = create("bb", 3 << 30);
    assert!(sh(&format!("truncate -s 20G {}/bb.home", folder::IMAGES)));
    let (p, _) = partition().unwrap();
    leave_free(reserve(p) + (1 << 30));
    sign_in("bb", &vk).unwrap();
    rebalance();
    let o = opened("bb");
    // 1 MiB past a multiple of 64 MiB, the rest of that piece set aside.
    let end = || DATA_OFFSET + dev_info(&o.dir).unwrap().0;
    grow_open("bb", &o, punch_from(end()) + M - end()).unwrap();
    allocate(&o.image, end(), punch_from(end())).unwrap();
    let past = || past_end(&o, dev_info(&o.dir).unwrap().0).unwrap();
    assert_eq!(past(), 63 * M);
    let home = format!("{}/files", folder::home_of("bb"));
    write_until_full(&format!("{home}/f"), 8 * G);
    leave_free(reserve(p) + 20 * M);
    let left = partition().unwrap().1 as i64 - reserve(p) as i64;
    assert!((1..60).contains(&(left >> 20)) && statfs_free("bb") < 32 * M, "the case is not set up: {left} bytes above the reserve");
    let was = end();
    let done = rebalance();
    rouge_peer::log!("{} MiB above the reserve, 63 MiB past the end: {done:?}, then {} MiB above", left >> 20,
                     (partition().unwrap().1 as i64 - reserve(p) as i64) >> 20);
    assert_eq!(done.len(), 1);
    let grew = ((end() - was) >> 20) as i64 - (left >> 20);
    assert!((60..=63).contains(&grew), "{grew} MiB of what was set aside");
    assert_eq!(rebalance(), Vec::<String>::new(), "another growth for nothing");
    rule_holds("bb");
    drop(o);
    sign_out("bb");
}

// Task T2479: a full folder with 900 MiB above the reserve on a partition of
// 200 GiB, whose passes are at rest. Its images' path is `setup`'s.
fn full_beside_room(user: &str) -> VolumeKey {
    let vk = create(user, 3 << 30);
    assert!(sh(&format!("truncate -s 20G {}/{user}.home", folder::IMAGES)));
    let (p, _) = partition().unwrap();
    leave_free(reserve(p) + (1 << 30));
    sign_in(user, &vk).unwrap();
    rebalance();
    write_until_full(&format!("{}/files/f", folder::home_of(user)), 8 * G);
    leave_free(reserve(p) + 900 * M);
    assert!(statfs_free(user) < 32 * M, "the case is not set up");
    vk
}

// Task T2479: a growth that cannot be made is not asked for at every pass,
// each with its commit, and what it had set aside is not lost.
#[test]
#[ignore = "root, private mount namespace, dm-crypt and btrfs"]
fn a_growth_that_failed_is_put_off_and_then_gets_all_of_its_room() {
    let base = setup("t2479-fails", "200G");
    let _torn = Torn(base.clone());
    let vk = full_beside_room("bc");
    let size = || dev_info(&opened("bc").dir).unwrap().0;
    let (was, asked) = (size(), base.join("asked"));
    let at_rest = |what: &str| {
        let commits = COMMITS.get();
        for _ in 0..4 {
            assert_eq!(rebalance(), Vec::<String>::new(), "{what}");
        }
        assert_eq!((COMMITS.get(), size()), (commits, was), "{what}");
    };
    // Leaving, or its storage failed, or a program on it has not ended.
    for (what, on) in [("leaving", true), ("leaving", false), ("failed", true), ("failed", false)] {
        let o = opened("bc");
        if what == "leaving" { &o.leaving } else { &o.failed }.store(on, std::sync::atomic::Ordering::SeqCst);
        if on {
            at_rest(what);
        }
    }
    STRAYS.lock().unwrap().push(("bc".into(), std::process::Command::new("sleep").arg("60").spawn().unwrap()));
    at_rest("a program on it");
    STRAYS.lock().unwrap().iter_mut().for_each(|(_, c)| c.kill().and_then(|_| c.wait()).map(drop).unwrap());
    // No room for the first piece, whatever the partition says: no line.
    NO_PIECE.set(true);
    assert_eq!(rebalance(), Vec::<String>::new());
    assert!(opened("bc").put_off().full.is_some(), "no growth was tried");
    at_rest("no first piece");
    NO_PIECE.set(false);
    at_rest("no first piece, a moment later");
    // Nor what is no failure: another operation on it, or somebody who waits.
    *opened("bc").put_off() = PutOff::default();
    fake_op_at(Some(""));
    at_rest("another operation on it");
    fake_op_at(None);
    assert!(opened("bc").put_off().until.is_none());
    // A resize that fails, once its room is set aside.
    stand_in(&base, "resizer.fails", &format!("echo x >> {}; echo 'unable to resize: Input/output error' >&2; exit 13", asked.display()));
    let done = rebalance();
    assert!(done.len() == 1 && done[0].starts_with("bc: grow failed"), "{done:?}");
    at_rest("its resize failed");
    assert_eq!(lines(&asked), 1);
    let (p, left) = partition().unwrap();
    assert!(left < reserve(p) + 16 * M, "nothing was set aside: {left}");
    assert!(opened("bc").put_off().until.is_some());
    *STAND_IN.lock().unwrap() = None;
    std::thread::sleep(GROW_AGAIN);
    let done = rebalance();
    assert!(size() >= was + 880 * M, "{} -> {} MiB: {done:?}", was >> 20, size() >> 20);
    assert_eq!(rebalance(), Vec::<String>::new());
    rule_holds("bc");
    // The person who signs in again waits for none of it: a new count.
    opened("bc").put_off().failed(Instant::now(), None);
    sign_out("bc");
    sign_in("bc", &vk).unwrap();
    assert!(opened("bc").put_off().until.is_none() && statfs_free("bc") >= settings().min_free);
    sign_out("bc");
}

// Task T2479: the size read while another's shrink is ending can be its
// target, and the old one come back. What lies between the two is part of
// the file system then, not room set aside past its end.
#[test]
#[ignore = "root, private mount namespace, dm-crypt and btrfs"]
fn a_size_that_comes_back_takes_nothing_of_the_reserve() {
    let base = setup("t2479-back", "200G");
    let _torn = Torn(base.clone());
    full_beside_room("bd");
    let o = opened("bd");
    let end = || DATA_OFFSET + dev_info(&o.dir).unwrap().0;
    let (p, _) = partition().unwrap();
    // 1 MiB past a multiple of 64 MiB, the rest of that piece set aside.
    grow_open("bd", &o, punch_from(end()) + M - end()).unwrap();
    allocate(&o.image, end(), punch_from(end())).unwrap();
    write_until_full(&format!("{}/files/g", folder::home_of("bd")), G);
    leave_free(reserve(p) + 64 * M);
    let full = punch_from(end()) - DATA_OFFSET;
    let dir = o.dir.try_clone().unwrap();
    *COMES_BACK.lock().unwrap() = Some(Box::new(move || {
        assert!(matches!(resize_for("bd", &dir, full, Duration::from_secs(10), None, &|| None), Resized::Done));
    }));
    let above = partition().unwrap().1 as i64 - reserve(p) as i64;
    let done = rebalance();
    assert!(COMES_BACK.lock().unwrap().is_none(), "no growth: {done:?}");
    let left = partition().unwrap().1 as i64 - reserve(p) as i64;
    rouge_peer::log!("{} MiB above the reserve, then {}: {done:?}", above >> 20, left >> 20);
    assert!(left > -(8 * M as i64), "{} MiB of the reserve taken: {done:?}", -left >> 20);
    rule_holds("bd");
    drop(o);
    sign_out("bd");
}

// Task T2479: an idle computer pays nothing for the last room: with nobody
// running out, or nothing there for one who does, each folder is looked at
// once a pass, and nothing is committed. And with a partition that cannot be
// read before an ordinary growth, nobody else gets its room.
#[test]
#[ignore = "root, private mount namespace, dm-crypt and btrfs"]
fn a_pass_with_nothing_to_give_looks_once() {
    let base = setup("t2479-idle", "200G");
    let _torn = Torn(base.clone());
    let users = ["be", "bf"];
    let keys = users.map(|u| create(u, 3 << 30));
    let (p, _) = partition().unwrap();
    let i = folder::IMAGES;
    leave_free(reserve(p) + 600 * M);
    for (u, vk) in users.iter().zip(&keys) {
        assert!(sh(&format!("truncate -s 20G {i}/{u}.home")));
        sign_in(u, vk).unwrap();
    }
    let idle = |what: &str| {
        for _ in 0..3 {
            rebalance();
        }
        let was = (LOOKED.get(), COMMITS.get());
        for n in 0..5 {
            std::fs::write(format!("{i}/.line{n}"), vec![n as u8; 4096]).unwrap();
            assert_eq!(rebalance(), Vec::<String>::new(), "{what}");
        }
        assert_eq!((LOOKED.get() - was.0, COMMITS.get() - was.1), (5, 0), "{what}");
    };
    // Both run out, and there is nothing above the reserve.
    idle("nothing there");
    // After a change of the service's own, one commit and still one look.
    let was = (LOOKED.get(), COMMITS.get());
    CHANGES.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    assert_eq!(rebalance(), Vec::<String>::new());
    assert_eq!((LOOKED.get() - was.0, COMMITS.get() - was.1), (1, 1));
    // About 900 and 100 MiB free, and 2 GiB above the reserve: an ordinary
    // growth for the second alone.
    for (u, free) in users.iter().zip([900 * M, 256 * M]) {
        let has = statfs_free(u);
        leave_free(reserve(p) + 2 * G);
        grow_open(u, &opened(u), round_up(free.saturating_sub(has))).unwrap();
    }
    leave_free(reserve(p) + 2200 * M);
    let size = |u: &str| dev_info(&opened(u).dir).unwrap().0;
    let was = users.map(size);
    rouge_peer::log!("free: {:?} MiB", users.map(|u| statfs_free(u) >> 20));
    // The first look reads it once, the growth again.
    FAIL_SEEN.set(2);
    assert_eq!(rebalance(), Vec::<String>::new());
    assert_eq!((FAIL_SEEN.get(), users.map(size)), (0, was));
    let done = rebalance();
    assert!(done[0].starts_with("bf: "), "{done:?}");
    // Nobody runs out, with 700 MiB above the reserve.
    leave_free(reserve(p) + 4 * G);
    for _ in 0..3 {
        rebalance();
    }
    leave_free(reserve(p) + 700 * M);
    assert!(users.iter().all(|u| statfs_free(u) >= band(p)), "the case is not set up");
    idle("nobody runs out");
    for u in users {
        rule_holds(u);
        sign_out(u);
    }
}

// Task T2479: a shrink that btrfs refuses is no room. What is there goes to
// the ordinary growth first, not to a folder that is only low.
#[test]
#[ignore = "root, private mount namespace, dm-crypt and btrfs"]
fn a_shrink_that_is_refused_costs_the_ordinary_growth_nothing() {
    let base = setup("t2479-refused", "200G");
    let _torn = Torn(base.clone());
    let users = ["ca", "cb", "cc"];
    let keys = users.map(|u| create(u, 3 << 30));
    for u in users {
        assert!(sh(&format!("truncate -s 20G {}/{u}.home", folder::IMAGES)));
    }
    let (p, _) = partition().unwrap();
    leave_free(reserve(p) + 800 * M);
    for (u, vk) in users.iter().zip(&keys) {
        sign_in(u, vk).unwrap();
    }
    // About 650, 256 and 2800 MiB free, and 1100 above the reserve: a share
    // of 1600. "cc" is asked for a shrink, "cb" gets an ordinary growth, as
    // much of it as is there without that shrink, and "ca" is only low.
    assert!(sh(&format!("rm -rf {}/.fill; sync", folder::IMAGES)));
    for (u, free) in users.iter().zip([650 * M, 256 * M, 2800 * M]) {
        let o = opened(u);
        let has = statfs(&o.dir).unwrap().1;
        grow_open(u, &o, round_up(free.saturating_sub(has))).unwrap();
    }
    leave_free(reserve(p) + 1100 * M);
    let size = |u: &str| dev_info(&opened(u).dir).unwrap().0;
    let was = users.map(size);
    rouge_peer::log!("free: {:?} MiB", users.map(|u| statfs_free(u) >> 20));
    std::fs::write(slow_resize(&base, "echo 'unable to resize: Input/output error' >&2; exit 13"), b"").unwrap();
    let done = rebalance();
    let got: Vec<i64> = users.iter().zip(was).map(|(u, was)| (size(u) as i64 - was as i64) >> 20).collect();
    rouge_peer::log!("got {got:?} MiB: {done:?}");
    assert!(done.iter().any(|d| d.starts_with("cc: shrink failed")), "{done:?}");
    assert!(got[0] == 0 && got[1] >= 1024, "{got:?}: {done:?}");
    for u in users {
        rule_holds(u);
        sign_out(u);
    }
}

/// H1: a room request never waits for a folder's lock under the space
/// lock: a folder busy elsewhere is answered Busy at once.
#[test]
#[ignore = "root, private mount namespace, dm-crypt and btrfs"]
fn h1_a_busy_folder_is_answered_busy_at_once() {
    let base = setup("t262-h1", "3G");
    let _torn = Torn(base.clone());
    let vk = create("ha", 3 << 30);
    sign_in("ha", &vk).unwrap();
    let (_, pfree) = partition().unwrap();
    let (tx, rx) = std::sync::mpsc::channel();
    let holder = std::thread::spawn(move || {
        let fl = folder_lock("ha");
        let _f = fl.lock().unwrap();
        tx.send(()).unwrap();
        std::thread::sleep(Duration::from_secs(8));
    });
    rx.recv().unwrap();
    let t0 = Instant::now();
    let ask = pfree + (256 << 20);
    let r = hold_room(ask, ask).map(|(_, v)| v);
    let took = t0.elapsed();
    rouge_peer::log!("H1: answered in {:.1} s: {r:?}", took.as_secs_f64());
    holder.join().unwrap();
    let e = r.err().expect("a busy folder gave room");
    assert!(e["error"].as_str().unwrap().starts_with("Busy"), "{e}");
    assert!(took < Duration::from_secs(2), "waited {:.1} s", took.as_secs_f64());
    sign_out("ha");
}

/// H2: a resize that fails for a reason other than room is an error,
/// not "nothing to do".
#[test]
#[ignore = "root, private mount namespace, dm-crypt and btrfs"]
fn h2_a_resize_that_fails_for_another_reason_is_an_error() {
    let base = setup("t262-h2a", "3G");
    let _torn = Torn(base.clone());
    let vk = create("hb", 3 << 30);
    sign_in("hb", &vk).unwrap();
    let flag = slow_resize(&base, "echo 'unable to resize: Input/output error' >&2; exit 13");
    std::fs::write(&flag, b"").unwrap();
    let r = {
        let fl = folder_lock("hb");
        let _f = fl.lock().unwrap();
        let o = opened("hb");
        let (size, _) = dev_info(&o.dir).unwrap();
        shrink_open("hb", &o, size - (512 << 20), Duration::from_secs(10), &|| false)
    };
    rouge_peer::log!("H2: {r:?}");
    let e = r.expect_err("a failed resize read as nothing to do");
    assert_eq!(shrink_error_kind(&e), "Failed", "{e}");
    sign_out("hb");
}

/// H2: a refusal's numbers count what was given once: a folder that
/// gave nothing (every resize refused for room) is counted as giving
/// nothing, so they never say more can be made free than was asked.
#[test]
#[ignore = "root, private mount namespace, dm-crypt and btrfs"]
fn h2_a_refusal_says_no_more_than_can_be_made_free() {
    let base = setup("t262-h2b", "3G");
    let _torn = Torn(base.clone());
    let vk = create("hc", 3 << 30);
    sign_in("hc", &vk).unwrap();
    resize_does(&base, "exit 11");
    let (_, pfree) = partition().unwrap();
    let ask = pfree + (512 << 20);
    let r = hold_room(ask, ask).map(|(_, v)| v);
    rouge_peer::log!("H2: {r:?}");
    let e = r.err().expect("room made by a folder that cannot shrink");
    assert!(e["error"].as_str().unwrap().starts_with("NoRoom"), "{e}");
    let n = &e["numbers"];
    let can = n["partition_free"].as_u64().unwrap() + n["folders_can_give"].as_u64().unwrap();
    assert!(can < ask, "the refusal says {can} can be made free, for {ask} asked: {e}");
    sign_out("hc");
}

/// H3: what the person writes between the plan's measure and the
/// resize is given room back: after the shrink the folder keeps what it
/// was to keep.
#[test]
#[ignore = "root, private mount namespace, dm-crypt and btrfs"]
fn h3_a_write_during_a_shrink_is_given_its_room_back() {
    let base = setup("t262-h3", "3G");
    let _torn = Torn(base.clone());
    let vk = create("hd", 3 << 30);
    sign_in("hd", &vk).unwrap();
    let keep: u64 = 512 << 20;
    // Random data: the folders are mounted compressed (zeros take no room).
    let flag = slow_resize(&base, "dd if=/dev/urandom of=$at/h3 bs=1M count=256 conv=fsync 2>/dev/null");
    let (before, after, n, size0) = {
        let fl = folder_lock("hd");
        let _f = fl.lock().unwrap();
        let _g = lock();
        let o = opened("hd");
        let (size, _) = dev_info(&o.dir).unwrap();
        let free = statfs(&o.dir).unwrap().1;
        std::fs::write(&flag, b"").unwrap();
        let n = shrink_watched("hd", &o, size - (free - keep), keep, Duration::from_secs(20), &|| false).map(Option::unwrap);
        (free, statfs(&o.dir).unwrap().1, n, size)
    };
    rouge_peer::log!("H3: {} MiB free, shrunk to {n:?}, then {} MiB free (to keep {} MiB)", before >> 20, after >> 20, keep >> 20);
    assert!(!flag.exists(), "the write did not run");
    assert!(after + (16 << 20) >= keep, "{} MiB free after the shrink, {} MiB to keep", after >> 20, keep >> 20);
    // R1: never grown past its size before the shrink.
    assert!(n.as_ref().is_ok_and(|n| *n <= size0), "{n:?} after, {size0} before");
    rule_holds("hd");
    sign_out("hd");
}

/// H5: the take-back aims at `want`; what is held is what is free
/// afterwards, at most `want`; the verdict is on `bytes`.
#[test]
#[ignore = "root, private mount namespace, dm-crypt and btrfs"]
fn h5_the_take_back_aims_at_want() {
    let base = setup("t262-h5", "3G");
    let _torn = Torn(base.clone());
    let vk = create("he", 3 << 30);
    sign_in("he", &vk).unwrap();
    let (_, pfree) = partition().unwrap();
    let (bytes, want) = (pfree + (128 << 20), pfree + (640 << 20));
    let (hold, v) = hold_room(bytes, want).map_err(|e| e.to_string()).unwrap();
    let (_, now) = partition().unwrap();
    rouge_peer::log!("H5: {v}; {} MiB free now", now >> 20);
    assert!(now >= want, "{} MiB free, {} MiB wanted", now >> 20, want >> 20);
    assert_eq!(held(), now.min(want));
    drop(hold);
    assert_eq!(held(), 0);
    sign_out("he");
}

/// G3: with no hold, a full folder signs in and gets what it needs from
/// another open folder, where the plan alone gives it nothing (the
/// other's move is within the band: 1 GiB on this 200 GiB partition) and
/// the partition is below its reserve.
#[test]
#[ignore = "root, private mount namespace, dm-crypt and btrfs"]
fn g3_a_full_folder_signs_in_where_the_plan_alone_gives_nothing() {
    let base = setup("t262-g3", "200G");
    let _torn = Torn(base.clone());
    let p = partition().unwrap().0;
    assert_eq!(band(p), 1 << 30);
    let (vka, vkb) = (create("ga", 3 << 30), create("gb", 3 << 30));
    // gb's folder filled to its last MiB, and closed so (too full to
    // shrink at its sign-out).
    sign_in("gb", &vkb).unwrap();
    let hb = folder::home_of("gb");
    assert!(sh(&format!("i=0; while fallocate -l 64M {hb}/files/f$i 2>/dev/null; do i=$((i+1)); done; \
                         while fallocate -l 1M {hb}/files/m$i 2>/dev/null; do i=$((i+1)); done; sync -f {hb}/files")));
    rouge_peer::log!("G3: gb filled, {} MiB free", statfs_free("gb") >> 20);
    sign_out("gb");
    // Its largest size raised (the image's length, sparse), so that it
    // may grow: at its largest, no rule can give it room.
    assert!(sh(&format!("truncate -s 6G {}/gb.home", folder::IMAGES)));
    // ga open with about 1.75 GiB free, its data in one file at the
    // start: under the band from gb's free space, so that the plan does
    // not move it (seen with 2.5 GiB: the plan took 1349 MiB), and enough
    // that btrfs's chunks do not hold its shrink (seen with 1 GiB: ENOSPC
    // from btrfs after 192 MiB).
    sign_in("ga", &vka).unwrap();
    let ha = folder::home_of("ga");
    let fa = statfs_free("ga");
    assert!(sh(&format!("fallocate -l {} {ha}/files/big && sync -f {ha}/files", fa - (7 << 28))));
    rouge_peer::log!("G3: ga open, {} MiB free", statfs_free("ga") >> 20);
    // The partition filled, then 3840 MiB freed: below its reserve.
    fill_partition();
    assert!(sh(&format!("rm -f {}/.fill/b[0-9] {i}/.fill/b[1-2][0-9]; sync", folder::IMAGES, i = folder::IMAGES)));
    let t0 = Instant::now();
    let mut pfree = 0;
    while t0.elapsed() < Duration::from_secs(60) {
        std::thread::sleep(Duration::from_secs(2));
        sh(&format!("btrfs filesystem sync {}", folder::IMAGES));
        let f = partition().unwrap().1;
        if f == pfree {
            break;
        }
        pfree = f;
    }
    let r = reserve(p);
    rouge_peer::log!("G3: the partition has {} MiB free, its reserve is {} MiB", pfree >> 20, r >> 20);
    assert!(pfree < r / 2 && pfree + band(p) > r / 2, "the case is not set up");
    let plan = sign_in("gb", &vkb);
    rouge_peer::log!("G3: {plan:?}");
    let plan = plan.expect("a full folder was refused");
    let fb = statfs_free("gb");
    rouge_peer::log!("G3: gb signed in with {} MiB free; ga has {} MiB", fb >> 20, statfs_free("ga") >> 20);
    // What the folder needs is read from its superblock, which says more
    // free than the mounted file system does (seen: 119 MiB against 0);
    // that is an older fault, for a task of its own. So the test asks for
    // a usable folder, not for all of min_free.
    assert!(fb >= 64 << 20, "gb signed in with {} MiB free", fb >> 20);
    assert!(plan.grow_to > plan.found, "{plan:?}");
    // Taken by the need pass, not by the plan (whose entries are not
    // marked so): the plan alone gives nothing here.
    assert!(plan.taken_back.iter().any(|t| t.starts_with("ga:") && t.ends_with("(for what gb's folder needs)") && t.contains("->")), "{plan:?}");
    assert!(plan.taken_back.iter().all(|t| t.ends_with("(for what gb's folder needs)")), "{plan:?}");
    sign_out("gb");
    sign_out("ga");
}

// --- T617: a shrink that btrfs refuses looks for room at the small size,
// finds none, and leaves a mark behind when the size goes back: every
// write that needs a new chunk is refused, with room in no chunk, and
// nobody has to be writing.

/// Writes `mib` MiB that do not compress (the folders are mounted
/// compressed: zeros take no room) to `path`, and to the disk. Returns
/// how much was taken before an error, and the error.
fn write_random(path: &str, mib: u64) -> (u64, Option<String>) {
    use std::io::Write;
    let block = crate::store::random(8 << 20).unwrap();
    let mut f = File::create(path).unwrap();
    for i in 0..mib.div_ceil(8) {
        if let Err(e) = f.write_all(&block).and_then(|_| if i % 32 == 31 { f.sync_data() } else { Ok(()) }) {
            return (i * 8, Some(e.to_string()));
        }
    }
    (mib, f.sync_all().err().map(|e| e.to_string()))
}

/// The MiB of the folder's file system that no chunk holds.
fn in_no_chunk(user: &str) -> u64 {
    out(&format!("btrfs filesystem usage -b {}/files | sed -n 's/.*Device unallocated:[^0-9]*//p'", folder::home_of(user)))
        .trim().parse::<u64>().unwrap() >> 20
}

/// Signs `user` in, and leaves two files in five of 2.75 GiB.
fn emptied_in_part(user: &str) -> Arc<Open> {
    let vk = create(user, 8 << 30);
    sign_in(user, &vk).unwrap();
    let d = format!("{}/files", folder::home_of(user));
    for i in 0..44 {
        assert_eq!(write_random(&format!("{d}/f{i}"), 64), (64, None));
    }
    for i in (0..44).filter(|i| (i * 7919) % 100 >= 40) {
        std::fs::remove_file(format!("{d}/f{i}")).unwrap();
    }
    assert!(sh("sync; sync; sleep 0.5"));
    // At rest: the space manager's next pass has nothing to plan.
    for _ in 0..5 {
        if rebalance().is_empty() {
            return opened(user);
        }
    }
    panic!("the passes go on resizing {user}");
}

/// The folder's person can write what no chunk holds, all but a little,
/// and that is much.
fn all_of_its_room_can_be_written(user: &str) {
    let (room, free) = (in_no_chunk(user), statfs_free(user) >> 20);
    let p = format!("{}/files/new", folder::home_of(user));
    let (n, e) = write_random(&p, free + 256);
    rouge_peer::log!("{user}: {room} MiB in no chunk, {n} MiB written until {e:?}, {} MiB in no chunk then", in_no_chunk(user));
    assert!(room >= 1024, "only {room} MiB in no chunk: the test proves nothing");
    assert!(n + 64 >= room, "{n} MiB written of {room} in no chunk: {e:?}");
    std::fs::remove_file(p).unwrap();
}

/// From here on every shrink of the folder of `user`, now of `size`, by
/// more than a piece is one that cannot fit: btrfs itself refuses it, and
/// sets its mark. Returns the file that has a line for each try. (That
/// each was refused is read from the result: its size as it was, and no
/// error, is what the service returns after tries for room only.)
fn refuses_to_shrink(base: &std::path::Path, user: &str, size: u64) -> PathBuf {
    let tries = base.join("tries");
    std::fs::write(&tries, "").unwrap();
    resize_does(base, &format!("case $(readlink $at) in *{}*) [ $1 -lt {} ] && {{ echo x >> {}; real {}; exit $?; }};; esac",
                               folder::home_of(user), size - PIECE, tries.display(), (size - statfs_free(user)) / 2));
    tries
}

/// Fills the partition but for `free` bytes, or takes that fill back.
fn leave_free(free: u64) {
    let i = folder::IMAGES;
    assert!(sh(&format!("rm -rf {i}/.fill; sync; btrfs filesystem sync {i}; sleep 1")));
    let n = partition().unwrap().1.checked_sub(free).unwrap();
    assert!(sh(&format!("mkdir -p {i}/.fill && fallocate -l {n} {i}/.fill/f && sync")));
    let now = partition().unwrap().1;
    assert!(now.abs_diff(free) < 16 * M, "{} MiB free, not {}", now >> 20, free >> 20);
}

fn lines(f: &std::path::Path) -> usize {
    std::fs::read_to_string(f).unwrap().lines().count()
}

/// A shrink for someone else, refused at every try, with nobody writing:
/// after the next pass, which plans nothing of its own, the folder's
/// person can use all of its room.
#[test]
#[ignore = "root, private mount namespace, dm-crypt and btrfs, a few GiB"]
fn a_refused_shrink_leaves_the_folder_writable() {
    let base = setup("t617-mark", "8G");
    let _torn = Torn(base.clone());
    let o = emptied_in_part("ma");
    let size = dev_info(&o.dir).unwrap().0;
    let tries = refuses_to_shrink(&base, "ma", size);
    let r = shrink_watched("ma", &o, 0, 0, Duration::from_secs(60), &|| false).map(Option::unwrap);
    let n = lines(&tries);
    rouge_peer::log!("the shrink: {r:?}, {n} tries, all refused");
    assert!(r == Ok(size) && n > 0, "not refused: the test proves nothing");
    let done = rebalance();
    assert_eq!((lines(&tries), &done), (n, &Vec::<String>::new()), "the pass had a plan of its own: the test proves nothing");
    let now = dev_info(&o.dir).unwrap().0;
    assert!((size..=size + PIECE).contains(&now), "from {} to {} MiB", size >> 20, now >> 20);
    rule_holds("ma");
    all_of_its_room_can_be_written("ma");
    drop(o);
    sign_out("ma");
}

/// The same after a sign-out whose shrink was refused and which then
/// failed, so that the folder is watched again: at the next pass, which
/// plans no shrink of its own.
#[test]
#[ignore = "root, private mount namespace, dm-crypt and btrfs, a few GiB"]
fn a_sign_out_taken_back_leaves_the_folder_writable() {
    let base = setup("t617-back", "8G");
    let _torn = Torn(base.clone());
    let size = dev_info(&emptied_in_part("mb").dir).unwrap().0;
    let tries = refuses_to_shrink(&base, "mb", size);
    // The pass can have a plan of its own: while btrfs removes an empty
    // chunk of the partition, its free space reads short by that chunk
    // for a moment. Such a pass proves nothing, and all is done again.
    let quiet = (1..=3).any(|attempt| {
        let (size, before) = (dev_info(&opened("mb").dir).unwrap().0, lines(&tries));
        let (v, c) = super::sign_out("mb", Duration::from_secs(60), || Err("taken back".into()));
        let n = lines(&tries);
        rouge_peer::log!("the sign-out: {v}; {c:?}; {} tries", n - before);
        assert!(c.is_err() && mounts::is_mounted(&folder::home_of("mb")));
        // Refused at every try, or cut short at the end of its time on a
        // slow machine: the folder may be marked either way.
        let now = dev_info(&File::open(format!("{}/files", folder::home_of("mb"))).unwrap()).unwrap().0;
        assert!(n > before && now == size, "not refused: the test proves nothing");
        assert_eq!(rewatch("mb", disk().image("mb").unwrap(), FOLDER_WAIT), Ok(()));
        let done = rebalance();
        let own = lines(&tries) - n;
        rouge_peer::log!("taken back, attempt {attempt} of 3: the pass did {done:?}, with {own} shrinks asked of the folder");
        done.is_empty() && own == 0
    });
    assert!(quiet, "each pass had a plan of its own: the test proves nothing");
    rule_holds("mb");
    all_of_its_room_can_be_written("mb");
    sign_out("mb");
}

/// A folder over its share that can give nothing, twenty passes in a row
/// with nobody writing and its time to be left alone over at every fifth: it is
/// asked four times and grows by a piece each time, on the partition too;
/// a sign-in that can open without the room does not ask it (T1557); and
/// its person can use all of its room.
#[test]
#[ignore = "root, private mount namespace, dm-crypt and btrfs, a few GiB"]
fn a_folder_that_refused_is_left_alone_but_not_by_a_sign_in() {
    let base = setup("t617-passes", "8G");
    let _torn = Torn(base.clone());
    let vk = create("md", 1 << 30);
    // "mf": a folder filled to its last MiB, so that its sign-in needs a donor.
    let vkf = create("mf", 1 << 30);
    sign_in("mf", &vkf).unwrap();
    let hf = folder::home_of("mf");
    assert!(sh(&format!("i=0; while fallocate -l 16M {hf}/files/f$i 2>/dev/null; do i=$((i+1)); done; \
                         while fallocate -l 1M {hf}/files/m$i 2>/dev/null; do i=$((i+1)); done; sync -f {hf}/files")));
    sign_out("mf");
    // Its largest size raised, so that it may grow.
    assert!(sh(&format!("truncate -s 6G {}/mf.home", folder::IMAGES)));
    let o = emptied_in_part("mc");
    // The partition short of its reserve (1 GiB), with more than half of it.
    leave_free(700 * M);
    let (size, blocks) = (dev_info(&o.dir).unwrap().0, allocated_bytes(&o.image));
    let tries = refuses_to_shrink(&base, "mc", size);
    let (mut asked, mut said) = (0, 0);
    for pass in 0..20 {
        if pass % 5 == 0 {
            let wait = o.refusal().wait;
            o.refusal().at = Instant::now().checked_sub(wait);
        }
        let (n, before) = (lines(&tries), dev_info(&o.dir).unwrap().0 >> 20);
        let done = rebalance();
        // Asked, and nothing given; or not asked, and nothing done.
        let refused = done == [format!("mc: {before} -> {before} MiB")] || (done.len() == 1 && done[0].starts_with("mc: shrink failed"));
        assert!(if pass % 5 == 0 { refused && lines(&tries) > n } else { done.is_empty() && lines(&tries) == n }, "pass {pass}: {done:?}");
        asked += refused as u64;
        said += done.iter().filter(|l| l.contains("new files may be refused")).count();
    }
    let (size1, blocks1) = (dev_info(&o.dir).unwrap().0, allocated_bytes(&o.image));
    rouge_peer::log!("mc: asked {asked} times in 20 passes, {} tries, all refused; {} -> {} MiB, {} -> {} KiB allocated, {said} lines",
              lines(&tries), size >> 20, size1 >> 20, blocks >> 10, blocks1 >> 10);
    assert_eq!((asked, said, o.refusal().wait), (4, 0, 8 * ASK_AGAIN));
    assert!((size..=size + asked * PIECE).contains(&size1) && blocks1 <= blocks + asked * PIECE);
    let n = lines(&tries);
    let r = sign_in("md", &vk).unwrap();
    rouge_peer::log!("md's sign-in: {r:?}, {} tries", lines(&tries) - n);
    assert_eq!(lines(&tries), n, "the sign-in asked, and waited for, a folder it could do without");
    sign_out("md");
    // Under half the reserve: what "mf" lacks is asked of "mc", which
    // refused lately.
    leave_free(400 * M);
    let rf = sign_in("mf", &vkf).unwrap();
    rouge_peer::log!("mf's sign-in: {rf:?}");
    assert!(rf.taken_back.iter().any(|t| t.starts_with("mc:")), "the sign-in did not ask the only donor");
    sign_out("mf");
    leave_free(700 * M);
    rebalance();
    assert!(!o.refusal().mark);
    rule_holds("mc");
    all_of_its_room_can_be_written("mc");
    assert!(sh(&format!("rm -rf {}/.fill", folder::IMAGES)));
    drop(o);
    sign_out("mc");
}

/// A folder that cannot grow after a refusal (here: as large as its image
/// allows) has one line in the journal, however many passes try, also when
/// it is only watched again after a restart. And nothing grows, nor
/// is the mark taken for cleared, while a program on the folder has not
/// ended.
#[test]
#[ignore = "root, private mount namespace, dm-crypt and btrfs"]
fn a_growth_that_was_not_seen_is_tried_again_and_said_once() {
    let base = setup("t617-seen", "6G");
    let _torn = Torn(base.clone());
    let said = || rebalance().iter().filter(|l| l.contains("new files may be refused")).count();
    let (small, large) = (create("me", 512 << 20), create("mf", 6 << 30));
    sign_in("me", &small).unwrap();
    let o = opened("me");
    grow_open("me", &o, 1 << 30).unwrap();
    assert_eq!(dev_info(&o.dir).unwrap().0, max_fs(&o.image).unwrap());
    drop(o);
    forget("me");
    adopt("me", disk().image("me").unwrap()).unwrap();
    let o = opened("me");
    assert!(o.refusal().mark && o.refusal().at.is_none());
    assert_eq!((said(), said()), (1, 0));
    o.refusal().refused(true);
    assert_eq!(said(), 0, "said twice for one mark");
    assert!(o.refusal().mark);
    drop(o);
    sign_out("me");

    sign_in("mf", &large).unwrap();
    rebalance();
    let o = opened("mf");
    o.refusal().refused(true);
    let size = dev_info(&o.dir).unwrap().0;
    STRAYS.lock().unwrap().push(("mf".into(), std::process::Command::new("sleep").arg("60").spawn().unwrap()));
    assert!(grow_open("mf", &o, PIECE).unwrap_err().starts_with("Busy"));
    assert_eq!((said(), said()), (1, 0));
    assert!(o.refusal().mark && dev_info(&o.dir).unwrap().0 == size);
    STRAYS.lock().unwrap().iter_mut().for_each(|(_, c)| c.kill().unwrap());
    while strays("mf") > 0 {
        std::thread::sleep(Duration::from_millis(20));
    }
    assert_eq!(said(), 0);
    assert!(!o.refusal().mark && dev_info(&o.dir).unwrap().0 == size + PIECE);
    // The reserve is 768 MiB. Not out of its last half, however often:
    // the mark stays, and with room again the folder grows.
    leave_free(300 * M);
    o.refusal().refused(true);
    let (blocks, before) = (allocated_bytes(&o.image), partition().unwrap().1);
    assert_eq!((said(), said(), said()), (1, 0, 0));
    assert!(o.refusal().mark && dev_info(&o.dir).unwrap().0 == size + PIECE && allocated_bytes(&o.image) == blocks);
    assert!(partition().unwrap().1 >= before);
    leave_free(500 * M);
    assert_eq!(said(), 0);
    assert!(!o.refusal().mark && dev_info(&o.dir).unwrap().0 == size + 2 * PIECE);
    rule_holds("mf");
    drop(o);
    plain(&sign_out("mf"));
}

// --- T617: what a sign-out gives back. The tests of the cut, of the
// shrink and of the commits were seen to fail on the code before it.

/// `n` files of 64 MiB that do not compress in the folder of `user`, all
/// of them removed again but those `keep` says, and the chunks they leave
/// empty gone. Returns the checksums of what is left.
fn fill_and_empty(user: &str, n: usize, keep: impl Fn(usize) -> bool) -> String {
    let d = format!("{}/files", folder::home_of(user));
    assert!(sh(&format!("i=0; while [ $i -lt {n} ]; do head -c 64M /dev/urandom > {d}/f$i || exit 1; i=$((i+1)); done; sync")));
    for i in (0..n).filter(|i| !keep(*i)) {
        std::fs::remove_file(format!("{d}/f{i}")).unwrap();
    }
    assert!(sh("sync"));
    empty_chunks(&opened(user).dir, Instant::now() + Duration::from_secs(10), &|| false);
    sums(user)
}

fn sums(user: &str) -> String {
    assert!(sh("sync; echo 3 > /proc/sys/vm/drop_caches"));
    let s = out(&format!("cd {}/files && sha256sum f*", folder::home_of(user)));
    assert!(!s.is_empty());
    s
}

/// Bytes written so far to the open folder's mapping.
fn written(user: &str) -> u64 {
    let st = crate::dm::state(&folder::dm_name(user).unwrap()).unwrap().unwrap();
    let s = std::fs::read_to_string(format!("/sys/block/dm-{}/stat", st.minor)).unwrap();
    s.split_whitespace().nth(6).unwrap().parse::<u64>().unwrap() * 512
}

fn size_of(user: &str) -> u64 {
    dev_info(&opened(user).dir).unwrap().0
}

/// A sign-out with `budget`: what it did, the resizes it asked for (the
/// test's `btrfs_resize_does` writes a line for each) and what it wrote.
fn sign_out_measured(user: &str, budget: Duration, base: &std::path::Path) -> (serde_json::Value, usize, u64) {
    let runs = base.join("runs");
    let _ = std::fs::remove_file(&runs);
    let (w0, t0) = (written(user), Instant::now());
    let mut w1 = w0;
    let (v, c) = super::sign_out(user, budget, || {
        w1 = written(user);
        Ok(())
    });
    plain(&c.unwrap());
    let n = std::fs::read_to_string(&runs).unwrap_or_default().lines().count();
    let held = allocated_bytes(&disk().image(user).unwrap());
    rouge_peer::log!("MEASURE sign-out in {:.2} s: {v}; {n} resizes, {} MiB written, {} MiB held", t0.elapsed().as_secs_f64(), (w1 - w0) >> 20, held >> 20);
    (v, n, w1 - w0)
}

/// Alone on the machine: one resize, which moves nothing, whatever lies
/// where in the folder. Once an update was refused for room, what the
/// emptied folder holds is given back too.
#[test]
#[ignore = "root, private mount namespace, dm-crypt and btrfs, a few GiB"]
fn a_sign_out_alone_on_the_machine_moves_nothing() {
    let base = setup("t617-cut", "8G");
    let _torn = Torn(base.clone());
    resize_does(&base, &format!("echo x >> {}", base.join("runs").display()));
    let vk = create("qc", 8 << 30);
    sign_in("qc", &vk).unwrap();
    // The files written last are kept: the last chunks are full, most of
    // what lies below them is free, and the folder's end is empty.
    let sums0 = fill_and_empty("qc", 60, |i| i >= 54);
    *ROOM_WANTED.lock().unwrap() = None;
    let from = size_of("qc");
    let (v, n, wrote) = sign_out_measured("qc", Duration::from_secs(10), &base);
    assert_eq!(n, 1, "the sign-out tried {n} sizes: {v}");
    assert!(wrote < 8 * M, "the sign-out wrote {} MiB: {v}", wrote >> 20);
    let cut = v["to"].as_u64().unwrap();
    assert!(cut < from && cut > 3 * G, "{v}");
    sign_in("qc", &vk).unwrap();
    rule_holds("qc");
    assert_eq!(sums("qc"), sums0);
    assert!(hold_room(8 << 30, 8 << 30).is_err());
    let (v, _, _) = sign_out_measured("qc", Duration::from_secs(10), &base);
    assert!(v["moved"].as_u64().is_some_and(|n| n > 0) && v["to"].as_u64().unwrap() + G <= cut, "{v}");
    sign_in("qc", &vk).unwrap();
    // And no longer once an update was given its room.
    drop(hold_room(M, M).unwrap());
    assert!(!room_is_wanted());
    assert_eq!(sums("qc"), sums0);
    sign_out("qc");
}

/// With another account on the machine: what an emptied folder holds is
/// given back, no resize is refused, and no more is written than is given
/// back. The same person signs in right after, every file whole. Then
/// with too little time: what was moved until then stays given back.
#[test]
#[ignore = "root, private mount namespace, dm-crypt and btrfs, a few GiB"]
fn a_sign_out_gives_back_what_an_emptied_folder_holds() {
    let base = setup("t617-given", "8G");
    let _torn = Torn(base.clone());
    resize_does(&base, &format!("echo x >> {}", base.join("runs").display()));
    create("other", 1 << 30);
    let vk = create("sa", 8 << 30);
    sign_in("sa", &vk).unwrap();
    let since = logged_at(&out("dmesg | tail -1"));
    let mut own = BTreeSet::new();
    devices("sa", &mut own);
    for ms in [60_000u64, 1200, 500, 200] {
        let sums0 = fill_and_empty("sa", 60, |i| i >= 54);
        let (used, t0) = (size_of("sa") - statfs_free("sa"), Instant::now());
        let (v, n, wrote) = sign_out_measured("sa", Duration::from_millis(ms), &base);
        let took = t0.elapsed().as_secs_f64();
        let n64 = |k: &str| v[k].as_u64().unwrap_or(0);
        let held = allocated_bytes(&disk().image("sa").unwrap());
        if ms == 60_000 {
            assert!(v["error"].is_null() && v["stopped"].is_null() && n64("moved") > 0, "{v}");
            assert!(n as u64 <= n64("moved") + 2, "{n} resizes: {v}");
            assert!(n64("to") + G <= n64("cut") && n64("to") < 2 * used + G, "{} MiB used: {v}", used >> 20);
            assert!(wrote <= n64("cut") - n64("to"), "{} MiB written: {v}", wrote >> 20);
        } else {
            assert!(took < ms as f64 / 1000.0 + 5.0, "{took:.2} s with {ms} ms");
        }
        // Given back as far as it came, whatever stopped it.
        assert!(n64("to") == 0 || held <= n64("to") + DATA_OFFSET + 2 * STEP, "{} MiB held: {v}", held >> 20);
        sign_in("sa", &vk).unwrap();
        rule_holds("sa");
        assert_eq!(sums("sa"), sums0);
        devices("sa", &mut own);
        assert_eq!(errors_of(&own, since), Vec::<String>::new());
    }
    sign_out("sa");
}

/// After a resize that worked and a step after it that did not, the size the
/// sign-out knew is not the file system's any more: a last cut to it would
/// grow the file system into what was just given back. So for a sync of the
/// image that fails, and for a program killed when the kernel was done.
#[test]
#[ignore = "root, private mount namespace, dm-crypt and btrfs, a few GiB"]
fn a_sign_out_asks_for_no_size_it_no_longer_knows() {
    // A chunk is under 600 MiB on this partition: a resize that lowers the
    // end by more than this has also crossed a gap.
    const FAR: u64 = 800 << 20;
    // Where btrfs puts a chunk is its own choice, and without a gap there
    // is nothing to prove: then again, on a new partition.
    const TRIES: usize = 6;
    for killed in [false, true] {
        assert!((1..=TRIES).any(|n| sign_out_across_a_gap(killed, FAR, n)),
                "killed {killed}: in {TRIES} layouts no resize of the sign-out crossed a gap of the folder's chunks, so the test proved nothing");
    }
}

/// One sign-out of an emptied folder on a new partition, with the step
/// after the first resize that lowers the end by more than `far` made to
/// fail. False: no resize did.
fn sign_out_across_a_gap(killed: bool, far: u64, attempt: usize) -> bool {
    let base = setup("t617-stale", "8G");
    let _torn = Torn(base.clone());
    let (runs, late) = (base.join("runs"), base.join("late"));
    resize_does(&base, &format!(
        "to=$1; echo $to >> {r}; if [ -e {l} ] && [ $(($(tail -n 2 {r} | head -n 1) - to)) -gt {far} ]; then real $to; hang 20; fi",
        r = runs.display(), l = late.display()));
    // What the partition before this one took down is gone before a new
    // mapping is made (see `sign_in`).
    sh("udevadm settle -t 10");
    create("other", 1 << 30);
    let vk = create("sb", 8 << 30);
    sign_in("sb", &vk).unwrap();
    // Files left at the end and in the middle, a gap between them:
    // once the last chunk is moved, the chunks end well below the
    // file system's end.
    let sums0 = fill_and_empty("sb", 60, |i| i >= 57 || (26..30).contains(&i));
    let _ = std::fs::remove_file(&runs);
    if killed {
        std::fs::write(&late, b"").unwrap();
    } else {
        let mut last = 0;
        *SYNC_FAILS.lock().unwrap() = Some(Box::new(move |from| std::mem::replace(&mut last, from) > from + far));
    }
    let image = disk().image("sb").unwrap();
    let (mut size, mut holes) = (0, u64::MAX);
    let (v, c) = super::sign_out("sb", Duration::from_secs(if killed { 10 } else { 60 }), || {
        size = dev_info(&File::open(format!("{}/files", folder::home_of("sb"))).unwrap()).unwrap().0;
        holes = decided_gap(&image, DATA_OFFSET, DATA_OFFSET + size).unwrap().bytes();
        Ok(())
    });
    let _ = std::fs::remove_file(&late);
    *SYNC_FAILS.lock().unwrap() = None;
    let asked: Vec<u64> = std::fs::read_to_string(&runs).unwrap().lines().map(|l| l.parse().unwrap()).collect();
    rouge_peer::log!("MEASURE killed {killed}, layout {attempt}: {v}; asked for {:?} MiB, ends at {} MiB, {} MiB not set aside",
              asked.iter().map(|a| a >> 20).collect::<Vec<_>>(), size >> 20, holes >> 20);
    plain(&c.unwrap());
    assert_eq!(holes, 0, "{} MiB of the file system are not set aside", holes >> 20);
    let crossed = asked.windows(2).position(|w| w[0] > w[1] + far).map(|i| i + 1);
    if let Some(crossed) = crossed {
        assert!(asked.len() == crossed + 1 && size == asked[crossed], "asked for {asked:?} after a step that failed, and it is at {size}");
    }
    sign_in("sb", &vk).unwrap();
    rule_holds("sb");
    assert_eq!(sums("sb"), sums0);
    sign_out("sb");
    crossed.is_some()
}

/// The partition's commits so far.
fn commits() -> u64 {
    let id = out(&format!("findmnt -rno UUID {}", folder::IMAGES));
    let s = std::fs::read_to_string(format!("/sys/fs/btrfs/{}/commit_stats", id.trim())).unwrap();
    s.lines().find_map(|l| l.strip_prefix("commits ")).unwrap().trim().parse().unwrap()
}

/// A pass with nothing to do asks the partition for no commit, though
/// something writes there; one that resized does.
#[test]
#[ignore = "root, private mount namespace, dm-crypt and btrfs"]
fn a_pass_with_nothing_to_do_commits_nothing() {
    let base = setup("t617-commits", "3G");
    let _torn = Torn(base.clone());
    let vk = create("qd", 3 << 30);
    sign_in("qd", &vk).unwrap();
    for _ in 0..3 {
        rebalance();
    }
    assert!(sh("sync"));
    let c0 = commits();
    for i in 0..10 {
        std::fs::write(format!("{}/.line{i}", folder::IMAGES), vec![i as u8; 4096]).unwrap();
        assert!(rebalance().is_empty());
    }
    let c1 = commits();
    rouge_peer::log!("MEASURE commits: {} in 10 passes with nothing to do", c1 - c0);
    assert!(c1 - c0 <= 1, "{} commits in 10 passes with nothing to do", c1 - c0);
    // Space taken, then given back by someone else: the pass acts, and
    // what it did is committed (its next one plans on true numbers).
    assert!(sh(&format!("fallocate -l 300M {i}/.big && sync", i = folder::IMAGES)));
    assert!(!rebalance().is_empty());
    assert!(commits() > c1);
    assert!(rebalance().is_empty(), "the pass after a resize did not see what it did");
    // Nor a folder that refused, on a partition too full to repair it. Its
    // image keeps nothing beyond its end: such a piece it could always use.
    let o = opened("qd");
    let end = DATA_OFFSET + dev_info(&o.dir).unwrap().0;
    grow_open("qd", &o, punch_from(end) - end).unwrap();
    leave_free(100 * M);
    o.refusal().refused(true);
    drop(o);
    rebalance();
    let c0 = commits();
    for i in 0..10 {
        std::fs::write(format!("{}/.line{i}", folder::IMAGES), vec![i as u8; 4096]).unwrap();
        assert!(rebalance().is_empty());
    }
    let c1 = commits();
    rouge_peer::log!("MEASURE commits: {} in 10 passes with a folder to repair and no room", c1 - c0);
    assert!(opened("qd").refusal().mark && c1 - c0 <= 1, "{} commits in 10 passes with a folder to repair and no room", c1 - c0);
    sign_out("qd");
}

/// A room request that arrives while a folder is on its way out (off
/// the watched list, what it holds not given back yet) is Busy, to be
/// asked again; it is not told that there is no room. Meanwhile the account
/// reads "closing", not "active" nor "opening".
#[test]
#[ignore = "root, private mount namespace, dm-crypt and btrfs"]
fn a_room_request_during_a_sign_out_is_busy_not_a_shortage() {
    let base = setup("t617-race", "3G");
    let _torn = Torn(base.clone());
    let vk = create("qa", 3 << 30);
    sign_in("qa", &vk).unwrap();
    let ask = partition().unwrap().1 + (512 << 20);
    let word = || crate::own::state("qa");
    assert_eq!(word(), "active");
    let fl = folder_lock("qa");
    let held = fl.lock().unwrap();
    let out_ = std::thread::spawn(|| super::sign_out("qa", Duration::from_secs(10), || Ok(())));
    let t0 = Instant::now();
    while is_registered("qa") && t0.elapsed() < Duration::from_secs(10) {
        std::thread::sleep(Duration::from_millis(5));
    }
    let r = hold_room(ask, ask).map(|(_, v)| v);
    let on_its_way = word();
    drop(held);
    let (v, c) = out_.join().unwrap();
    plain(&c.unwrap());
    rouge_peer::log!("during the sign-out: {on_its_way:?}, {r:?}; the sign-out: {v}");
    assert_eq!((on_its_way, word()), ("closing", "inactive"));
    let e = r.err().expect("room made by a folder that had given nothing yet");
    assert!(e["error"].as_str().unwrap().starts_with("Busy"), "{e}");
    // Asked again once it has ended, the room is there.
    assert!(hold_room(ask, ask).is_ok());
}

/// Another operation under way on the folder: a shrink that was never
/// started is no refusal, and a growth that was never started clears no
/// mark. The piece that growth had set aside is used later, with less than
/// the repair's floor free. And a folder whose image failed its sync is not
/// shrunk at its sign-out.
#[test]
#[ignore = "root, private mount namespace, dm-crypt and btrfs"]
fn what_was_never_started_changes_nothing() {
    let _torn = Torn(setup("t617-never", "6G"));
    let vk = create("mg", 6 << 30);
    sign_in("mg", &vk).unwrap();
    rebalance();
    let o = opened("mg");
    let size = dev_info(&o.dir).unwrap().0;
    fake_op_at(Some("resize"));
    let r = shrink_open("mg", &o, 0, Duration::from_secs(5), &|| false);
    assert!(r.is_err_and(|e| never_started(&e)) && !o.refusal().mark && !o.refused_lately());
    o.refusal().refused(true);
    leave_free(300 * M);
    let r = grow_open("mg", &o, PIECE);
    assert!(r.is_err_and(|e| never_started(&e)) && o.refusal().mark && dev_info(&o.dir).unwrap().0 == size);
    fake_op_at(None);
    let blocks = allocated_bytes(&o.image);
    let said = rebalance();
    assert!(!o.refusal().mark && dev_info(&o.dir).unwrap().0 == size + PIECE && allocated_bytes(&o.image) == blocks, "{said:?}");
    rule_holds("mg");
    assert!(sh(&format!("rm -rf {}/.fill", folder::IMAGES)));
    o.failed.store(true, std::sync::atomic::Ordering::SeqCst);
    drop(o);
    let (v, c) = super::sign_out("mg", Duration::from_secs(10), || Ok(()));
    plain(&c.unwrap());
    assert!(v["skipped"].as_str().is_some_and(|w| w.contains("failing")) && v.get("to").is_none(), "{v}");
}

/// The service restarts while a shrink of an open folder runs on in the
/// kernel: the folder is adopted, marked, at the first tick after that.
#[test]
#[ignore = "root, private mount namespace, dm-crypt and btrfs"]
fn a_folder_busy_at_the_start_is_adopted_once_it_is_not() {
    let _torn = Torn(setup("t617-busy", "3G"));
    let vk = create("mh", 1 << 30);
    sign_in("mh", &vk).unwrap();
    drop(forget("mh"));
    let again = |u: &str, whole: bool| {
        assert!(whole);
        match adopt(u, disk().image(u).unwrap()) {
            Err(e) if passes(&e) => Ok(false),
            r => r.map(|_| true),
        }
    };
    fake_op_at(Some(""));
    assert!(passes(&adopt("mh", disk().image("mh").unwrap()).unwrap_err()));
    adopt_later("mh");
    watch_pending(again);
    assert!(!is_registered("mh") && state().rewatch.contains_key("mh"));
    // It holds space that nobody counts: no update is told "no room".
    let ask = partition().unwrap().1 + (512 << 20);
    let e = hold_room(ask, ask).err().expect("room made by a folder that is not watched");
    assert!(e["error"].as_str().unwrap().starts_with("Busy"), "{e}");
    fake_op_at(None);
    watch_pending(again);
    assert!(state().rewatch.is_empty() && opened("mh").refusal().mark);
    plain(&sign_out("mh"));
}

// Task T2629: the partition filled to its last byte, bookkeeping included.
// Writes into room set aside inside an open folder and never written need
// bookkeeping outside; the room kept for that is let go, and they succeed.
// Also: the room is completed after a cut in its making, and made again
// once the disk has it.
#[test]
#[ignore = "root, private mount namespace, dm-crypt and btrfs"]
fn a_folder_stays_writable_when_the_disks_bookkeeping_is_full() {
    use std::os::fd::AsRawFd;
    use std::os::unix::fs::{FileExt, OpenOptionsExt};
    let _torn = Torn(setup("books", "2G"));
    let vk = create("bk", 768 * M);
    sign_in("bk", &vk).unwrap();
    let inside_at = format!("{}/bk/files/disk", folder::HOMES);
    // Set aside inside the folder, never written.
    const WRITES: u64 = 40_000;
    assert!(sh(&format!("touch {inside_at} && chattr +C {inside_at} && fallocate -l {} {inside_at} && sync", WRITES * 8192)));

    let images = std::path::Path::new(folder::IMAGES);
    let kept = images.join(".bookkeeping-room");
    let files = || std::fs::read_dir(&kept).map_or(0, |d| d.count() as u64);
    let make = |spare: &mut crate::spare::Spare| {
        for _ in 0..100 {
            if spare.look(false) >= Duration::from_secs(1) {
                return;
            }
        }
        panic!("the room is still being made");
    };
    // Nothing is made in the service's first minute.
    let mut young = crate::spare::Spare::new(images, crate::spare::HOLD);
    young.look(false);
    assert!(!kept.exists(), "made at once after a start");
    let mut spare = crate::spare::Spare::new(images, Duration::ZERO);
    make(&mut spare);
    let all = files();
    assert_eq!(all, crate::spare::want(2 * G) / (16 << 10));
    // A cut in the middle: files missing, one with no attributes yet.
    for n in (all / 2)..all {
        std::fs::remove_file(kept.join(n.to_string())).unwrap();
    }
    std::fs::File::create(kept.join((all / 2 - 1).to_string())).unwrap();
    let mut spare = crate::spare::Spare::new(images, Duration::ZERO);
    make(&mut spare);
    assert_eq!(files(), all);

    // The partition filled as a program of the system's can: data, then
    // bookkeeping, until no new file can be made.
    let fill = images.join(".fill");
    assert!(sh(&format!(
        "mkdir {f} && cd {f} && s=$(df -B1 --output=avail . | tail -1) i=0; while [ $s -ge 4096 ]; do \
         if fallocate -l $s b$i 2>/dev/null; then i=$((i+1)); else rm -f b$i; s=$((s/2)); fi; done",
        f = fill.display()
    )));
    let value = [b'x'; 3800];
    'full: for n in 0u32.. {
        let Ok(f) = std::fs::File::create(fill.join(format!("m{n}"))) else { break };
        for name in [c"user.a", c"user.b", c"user.c", c"user.d"] {
            // SAFETY: a valid name, and as many bytes as are said.
            if unsafe { libc::fsetxattr(f.as_raw_fd(), name.as_ptr(), value.as_ptr().cast(), value.len(), 0) } != 0 {
                break 'full;
            }
        }
    }
    let mut n = 0u32;
    while std::fs::File::create(fill.join(format!("e{n}"))).is_ok() {
        n += 1;
    }
    sh("sync");
    let dir = std::fs::File::open(images).unwrap();
    assert!(books_full(&books(&dir).unwrap()), "{:?}", books(&dir));
    // Also in the first minute after a start.
    crate::spare::Spare::new(images, crate::spare::HOLD).look(false);
    assert!(!kept.exists(), "the room was not let go: {:?}", books(&dir));

    let mut buffer = vec![7u8; 8192];
    let at = buffer.as_ptr().align_offset(4096);
    let piece = &mut buffer[at..at + 4096];
    let f = std::fs::OpenOptions::new().write(true).custom_flags(libc::O_DIRECT).open(&inside_at).unwrap();
    for i in 0..WRITES {
        f.write_all_at(piece, i * 8192).unwrap_or_else(|e| panic!("write {i}: {e}"));
        if i % 256 == 255 {
            f.sync_data().unwrap_or_else(|e| panic!("fsync after write {i}: {e}"));
        }
    }
    f.sync_all().unwrap();
    drop(f);
    assert!(std::fs::write(format!("{}/bk/files/after", folder::HOMES), b"x").is_ok() && sh(&format!("sync -f {}/bk/files", folder::HOMES)));

    // The disk has room again: it is made again.
    std::fs::remove_dir_all(&fill).unwrap();
    sh("sync");
    make(&mut spare);
    assert_eq!(files(), all);
    sign_out("bk");
}
