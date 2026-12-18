#!/usr/bin/env python3
"""E7: the piece size for setting space aside, on a large partition (task T188).

Runs as root in the build machine. An outer btrfs on a sparse file (nothing is written but
metadata), an image NOCOW file as large as the partition, as the account service makes them.

Part A, time and metadata on a 1 TB partition, for each piece size:
  creation: [0, 16 MiB + 1 GiB) allocated; then a sign-in: the growth to everything above a
  4 GiB reserve allocated in pieces aligned to the piece size, then fsync; then a sign-out:
  the image punched beyond 16 MiB + 1.3 GiB, then fsync. Each step is followed by a commit
  of the partition (BTRFS_IOC_START_SYNC + WAIT_SYNC, as the service does before it reads
  the free space), timed on its own.

Part B, leak over sign-in/sign-out cycles, on a 64 GiB partition: each cycle allocates the
image's holes up to everything above the reserve, then punches beyond a new end that moves
by 8 MiB a cycle (as a folder whose use grows), either at the exact end or with the punch
start rounded up to the piece size. The partition's use minus the image's allocation is the
leak (btrfs counts a file's allocation by its references, and a disk extent stays whole while
any part of it is referenced).

Part C, the partition's metadata nearly full before a sign-in's growth (see part_c).

Usage: e7-piece-size.py SCRATCH [any of A, B, C] [pieces in MiB, 0 = one call]
"""
import ctypes, fcntl, os, struct, subprocess, sys, time

M, G = 1 << 20, 1 << 30
DATA = 16 * M
RESERVE = 4 * G
libc = ctypes.CDLL(None, use_errno=True)
libc.fallocate.argtypes = [ctypes.c_int, ctypes.c_int, ctypes.c_long, ctypes.c_long]


def sh(c):
    return subprocess.run(c, shell=True, check=True, capture_output=True, text=True).stdout


def fall(fd, mode, off, ln):
    if libc.fallocate(fd, mode, off, ln) != 0:
        e = ctypes.get_errno()
        raise OSError(e, os.strerror(e))


def commit(path):
    fd = os.open(path, os.O_RDONLY)
    b = bytearray(8)
    fcntl.ioctl(fd, 0x80089418, b)  # START_SYNC
    fcntl.ioctl(fd, 0x40089416, bytes(b))  # WAIT_SYNC
    os.close(fd)


def free(path):
    s = os.statvfs(path)
    return s.f_bavail * s.f_frsize


def meta(mnt):
    out = sh(f"btrfs filesystem df -b {mnt}")
    for l in out.splitlines():
        if l.startswith("Metadata"):
            t = int(l.split("total=")[1].split(",")[0])
            u = int(l.split("used=")[1])
            return t, u
    return 0, 0


def extents(f):
    return int(sh(f"filefrag {f}").split(":")[1].split()[0])


class Outer:
    def __init__(self, scratch, size):
        self.file = f"{scratch}/outer.img"
        self.mnt = f"{scratch}/outer"
        os.makedirs(self.mnt, exist_ok=True)
        sh(f"rm -f {self.file}; truncate -s {size} {self.file}; mkfs.btrfs -q -f {self.file}; mount -o loop {self.file} {self.mnt}")
        self.img = f"{self.mnt}/u.home"
        sh(f"touch {self.img}; chattr +C {self.img}")
        st = os.statvfs(self.mnt)
        os.truncate(self.img, st.f_blocks * st.f_frsize)
        self.fd = os.open(self.img, os.O_RDWR)

    def close(self):
        os.close(self.fd)
        sh(f"umount {self.mnt}; rm -f {self.file}")


def allocate(fd, a, b, piece):
    """[a, b) in pieces aligned to `piece` (0: one call). Returns the calls made."""
    if piece == 0:
        fall(fd, 0, a, b - a)
        return 1
    n, p = 0, a
    while p < b:
        e = min(b, (p // piece + 1) * piece)
        fall(fd, 0, p, e - p)
        p, n = e, n + 1
    return n


def punch(fd, a, end):
    if a < end:
        fall(fd, 3, a, end - a)  # PUNCH_HOLE | KEEP_SIZE


def timed(f):
    t = time.monotonic()
    r = f()
    return r, time.monotonic() - t


def part_a(scratch, pieces):
    for piece in pieces:
        o = Outer(scratch, "1T")
        end = os.fstat(o.fd).st_size
        allocate(o.fd, 0, DATA + G, piece or M)
        os.fsync(o.fd)
        commit(o.mnt)
        f0 = free(o.mnt)
        m0 = meta(o.mnt)
        grow = (f0 - RESERVE) // M * M
        calls, ta = timed(lambda: allocate(o.fd, DATA + G, DATA + G + grow, piece))
        _, tf = timed(lambda: os.fsync(o.fd))
        _, tc = timed(lambda: commit(o.mnt))
        f1 = free(o.mnt)
        m1 = meta(o.mnt)
        ext, tw = timed(lambda: extents(o.img))
        # Sign-out: the folder shrunk to 1.3 GiB; the punch from its end (rounded up to the piece).
        cut = DATA + 1331 * M
        if piece:
            cut = -(-cut // piece) * piece
        _, tp = timed(lambda: (punch(o.fd, cut, end), os.fsync(o.fd)))
        _, tc2 = timed(lambda: commit(o.mnt))
        f2 = free(o.mnt)
        m2 = meta(o.mnt)
        name = f"{piece // M} MiB" if piece else "one call"
        print(f"A {name}: grow {grow / G:.1f} GiB in {calls} calls: {ta:.3f} s, fsync {tf:.3f} s, commit {tc:.3f} s; "
              f"free above reserve after {(f1 - RESERVE) / M:.0f} MiB (before the growth {(f0 - RESERVE - grow) / M:.0f}); "
              f"metadata total/used {m0[0] // M}/{m0[1] // M} -> {m1[0] // M}/{m1[1] // M} MiB; filefrag {ext} extents in {tw:.2f} s; "
              f"punch+fsync {tp:.3f} s, commit {tc2:.3f} s; free {f2 / M:.0f} MiB, metadata {m2[0] // M}/{m2[1] // M} MiB", flush=True)
        o.close()


def part_b(scratch, pieces, cycles=30):
    for piece in pieces:
        for rounded in ([False, True] if piece > M else [False]):
            o = Outer(scratch, "64G")
            end = os.fstat(o.fd).st_size
            allocate(o.fd, 0, DATA + G, piece or M)
            os.fsync(o.fd)
            fs = G
            first = None
            for c in range(cycles):
                commit(o.mnt)
                st = os.statvfs(o.mnt)
                above = st.f_bavail * st.f_frsize - RESERVE
                # Sign-in: the holes from the file system's end to its new end.
                allocate(o.fd, DATA + fs, DATA + fs + above // M * M, piece)
                os.fsync(o.fd)
                # Sign-out: shrunk to what is used plus 128 MiB, growing 8 MiB a cycle, not aligned.
                fs = G + 128 * M + (c + 1) * 8 * M + (c * 3 % 7) * M
                cut = DATA + fs
                if rounded:
                    cut = -(-cut // piece) * piece
                punch(o.fd, cut, end)
                os.fsync(o.fd)
                commit(o.mnt)
                st = os.statvfs(o.mnt)
                used = (st.f_blocks - st.f_bfree) * st.f_frsize
                img = os.fstat(o.fd).st_blocks * 512
                gap = used - img
                first = gap if first is None else first
            name = f"{piece // M} MiB" if piece else "one call"
            print(f"B {name}{', punch rounded up' if rounded else ''}: after {cycles} cycles the partition holds "
                  f"{(gap - first) / M:.0f} MiB more than the image beyond the first cycle "
                  f"({(gap - first) / M / (cycles - 1):.1f} MiB a cycle); image {img / M:.0f} MiB, extents {extents(o.img)}", flush=True)
            o.close()


def part_c(scratch, pieces):
    """The partition's metadata chunk nearly full (an older partition: here, a filler file of
    4 KiB extents, one per MiB), then the growth of a sign-in: whether btrfs takes a new
    metadata chunk from the free space, and what the free space reads over the next 30 s."""
    for piece in pieces:
        o = Outer(scratch, "1T")
        end = os.fstat(o.fd).st_size
        allocate(o.fd, 0, DATA + G, piece or M)
        fill = f"{o.mnt}/filler"
        sh(f"touch {fill}; chattr +C {fill}")
        ffd = os.open(fill, os.O_RDWR)
        t, u = meta(o.mnt)
        off = 0
        while u < t - 96 * M:
            for _ in range(200000):
                fall(ffd, 0, off, 4096)
                off += M
            os.fsync(ffd)
            commit(o.mnt)
            t, u = meta(o.mnt)
        os.close(ffd)
        commit(o.mnt)
        f0 = free(o.mnt)
        grow = (f0 - RESERVE) // M * M
        _, ta = timed(lambda: allocate(o.fd, DATA + G, DATA + G + grow, piece))
        os.fsync(o.fd)
        commit(o.mnt)
        f1 = free(o.mnt)
        m1 = meta(o.mnt)
        later = []
        for _ in range(10):
            time.sleep(3)
            commit(o.mnt)
            later.append(round((free(o.mnt) - RESERVE) / M))
        name = f"{piece // M} MiB" if piece else "one call"
        print(f"C {name}: metadata {u // M} of {t // M} MiB before; grow {grow / G:.1f} GiB in {ta:.2f} s; metadata total/used after "
              f"{m1[0] // M}/{m1[1] // M} MiB; free above the reserve right after {(f1 - RESERVE) / M:.0f} MiB, every 3 s after: {later}",
              flush=True)
        o.close()


if __name__ == "__main__":
    scratch = sys.argv[1]
    which = sys.argv[2] if len(sys.argv) > 2 else "AB"
    pieces = [int(x) * M for x in sys.argv[3:]] or [M, 16 * M, 64 * M, 128 * M, 256 * M, 0]
    os.makedirs(scratch, exist_ok=True)
    print(f"kernel {os.uname().release}", flush=True)
    if "B" in which:
        part_b(scratch, pieces)
    if "A" in which:
        part_a(scratch, pieces)
    if "C" in which:
        part_c(scratch, pieces)
