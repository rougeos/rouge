#!/usr/bin/env python3
"""E11 (T452): what the space manager's 5-second pass costs when nothing has changed.

Runs as root in the build machine: e11-loop-cost.py SCRATCH [seconds]

The pass is read from os/accounts/src/space.rs (start_loop, rebalance_pass, report_with) and
copied here call for call for one open folder with nothing to change (no shrink, no grow, no
change of level; the minute's FIEMAP check of the image every 12th pass), so that it can be
counted with strace and its effect on the partition measured. What one pass makes, by the code:

  start_loop: clock_nanosleep (the tick)
  rebalance_pass:
    partition(): commit_partition(): openat(images dir), ioctl START_SYNC, ioctl WAIT_SYNC, close
                 statfs_path(images dir): openat, fstatvfs, close
    per open folder, under its lock (tried): try_have_of: ioctl DEV_INFO, fstatvfs, statx (max_fs)
    levels() -> report_with(false): partition() again (openat, START_SYNC, WAIT_SYNC, close,
                 openat, fstatvfs, close); per folder: statx (allocated_bytes);
                 under its lock: ioctl DEV_INFO, fstatvfs, statx (max_fs)
  every 60 s, shared_check(): FIEMAP over the whole image (one ioctl per 512 extents)

START_SYNC commits the partition's running transaction if there is one (btrfs_ioctl_start_sync
attaches to it; with none, it returns at once). The partition holds @os and @machine too, so a
pass commits whatever anything on the machine has dirtied since the last commit.

Measured here: the syscalls of 12 passes (strace -c), the time of a pass, and, over SECONDS
each, the partition's transaction commits (sysfs commit_stats), bytes written and flushes on
its device, with the pass every 5 s and without it: on an idle partition, with a writer that
appends 1 KiB a second to a file on the partition as a journal does, and with a writer of 64 KiB
a second inside the folder (no fsync in either), each writer twice. A commit counted while a
pass ran is the pass's own. Run it alone on the machine: a sync(2) by anything else commits
this partition too, and is counted.
"""
import fcntl, os, subprocess, sys, threading, time
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from lib import *

SCRATCH = sys.argv[1]
SECS = int(sys.argv[2]) if len(sys.argv) > 2 else 300
PFX = "t452l-"


def one_pass(images, folder_dir, image, n):
    # rebalance_pass: partition()
    commit(images)
    fd = os.open(images, os.O_RDONLY)
    os.fstatvfs(fd)
    os.close(fd)
    # have_of
    dev_info_fd(folder_dir)
    os.fstatvfs(folder_dir)
    os.fstat(image)
    # levels(): report(): partition() again
    commit(images)
    fd = os.open(images, os.O_RDONLY)
    os.fstatvfs(fd)
    os.close(fd)
    os.fstat(image)
    dev_info_fd(folder_dir)
    os.fstatvfs(folder_dir)
    os.fstat(image)
    if n % 12 == 0:
        fiemap_all(image)


def dev_info_fd(fd):
    b = bytearray(4096)
    b[:8] = (1).to_bytes(8, "little")
    fcntl.ioctl(fd, 0xD000941E, b)


def fiemap_all(fd):
    import struct
    start = 0
    n = 0
    while True:
        hdr = struct.pack("QQIIII", start, (1 << 64) - 1 - start, 0, 0, 512, 0)
        b = bytearray(hdr + bytes(56 * 512))
        fcntl.ioctl(fd, 0xC020660B, b)
        mapped = struct.unpack_from("I", b, 20)[0]
        n += 1
        if mapped == 0:
            return n
        last = 32 + 56 * (mapped - 1)
        lg, ph, ln = struct.unpack_from("QQQ", b, last)
        flags = struct.unpack_from("I", b, last + 40)[0]
        if flags & 1:
            return n
        start = lg + ln


def commit_stats(om):
    fsid = sh(f"btrfs filesystem show {om}").split("uuid:")[1].split()[0]
    r = {}
    for l in open(f"/sys/fs/btrfs/{fsid}/commit_stats"):
        k, v = l.split()
        r[k] = int(v)
    return r


def flushes(dev):
    st = os.stat(dev).st_rdev
    f = open(f"/sys/dev/block/{os.major(st)}:{os.minor(st)}/stat").read().split()
    return int(f[15]) if len(f) > 15 else -1


rig = Rig(f"{SCRATCH}/e11", 8 * G, prefix=PFX)
fdir = fimg = None
try:
    img = rig.image("a", 8 * G)
    allocate(img, 0, DATA_OFFSET + 1 * G)
    rig.open("a")
    rig.mkfs("a", 1 * G)
    top = rig.mount("a", layout=True)
    images = rig.homes
    fdir = os.open(f"{top}/home/user", os.O_RDONLY | os.O_DIRECTORY)
    fimg = os.open(img, os.O_RDONLY)
    os.makedirs(f"{rig.om}/var/log", exist_ok=True)
    os.sync()

    # 1. The syscalls of 12 passes: strace -c attached to this process while it makes them.
    t = time.monotonic()
    for n in range(12):
        one_pass(images, fdir, fimg, n)
    log(f"12 passes in {time.monotonic() - t:.4f} s on a partition with nothing to commit")
    st = subprocess.Popen(["strace", "-c", "-p", str(os.getpid()), "-o", f"{rig.s}/strace.txt"],
                          stderr=subprocess.DEVNULL)
    time.sleep(2)
    for n in range(12):
        one_pass(images, fdir, fimg, n)
    time.sleep(0.5)
    st.send_signal(2)
    st.wait()
    log("strace -c of 12 passes (two of them with the FIEMAP check; also counts this script's own sleep):")
    print(open(f"{rig.s}/strace.txt").read(), flush=True)

    # 2. The partition's commits, writes and flushes over SECS, four ways.
    def writer_loop(stop, path, size):
        fd = os.open(path, os.O_CREAT | os.O_WRONLY | os.O_APPEND, 0o600)
        while not stop.is_set():
            os.write(fd, b"j" * size)
            stop.wait(1.0)
        os.close(fd)

    kinds = {"idle": None,
             "a writer of 1 KiB a second on the partition, as a journal (no fsync)": (f"{rig.om}/var/log/journal", 1024),
             "a writer of 64 KiB a second inside the folder (no fsync)": (f"{top}/home/user/notes", 65536)}
    for kind, w in list(kinds.items()) + list(kinds.items())[1:]:
        for with_loop in (False, True):
            os.sync()
            time.sleep(35)  # let any commit of the setup pass
            c0, (r0, w0, _), f0 = commit_stats(rig.om), disk_stat(rig.oloop), flushes(rig.oloop)
            stop = threading.Event()
            th = threading.Thread(target=writer_loop, args=(stop, *w), daemon=True) if w else None
            if th:
                th.start()
            t0 = time.monotonic()
            n = caused = 0
            spent = 0.0
            while time.monotonic() - t0 < SECS:
                time.sleep(5)
                if with_loop:
                    a = time.monotonic()
                    k0 = commit_stats(rig.om)["commits"]
                    one_pass(images, fdir, fimg, n)
                    # A commit counted while the pass ran is the pass's own (it waits for it).
                    caused += commit_stats(rig.om)["commits"] - k0
                    spent += time.monotonic() - a
                    n += 1
            stop.set()
            if th:
                th.join()
            c1, (r1, w1, _), f1 = commit_stats(rig.om), disk_stat(rig.oloop), flushes(rig.oloop)
            log(f"{SECS} s, {kind}, {'the pass every 5 s' if with_loop else 'no pass'}: "
                f"{c1['commits'] - c0['commits']} commits of the partition ({caused} while a pass ran); {mib(w1 - w0)} MiB written to its device, "
                f"{f1 - f0} flushes; {n} passes, {spent:.3f} s in them (max commit {c1.get('max_commit_ms')} ms)")
finally:
    for fd in (fdir, fimg):
        if fd is not None:
            os.close(fd)
    rig.teardown()
