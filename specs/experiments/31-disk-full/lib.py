"""Shared helpers for E9 to E11 (task T452): the Python counterpart of lib.sh.

Runs as root in the build machine. Everything lives under the scratch folder given to each
script; loop devices are found by their backing file under it, and device-mapper names start
with "t452-", so nothing of another user of the machine is touched.

The rig, as the account service builds it (spec 26 section 10):
  - the outer partition: a sparse file on a loop device (direct I/O, so that its data is not
    cached twice), btrfs, mounted discard=async, with the images' subvolume @homes;
  - an image: a NOCOW file in @homes, as large as asked (the partition by default);
  - its mapping: a loop device (buffered, as the service's LOOP_CONFIGURE makes it), then
    dm-crypt with a random key and a data offset of 16 MiB (the LUKS2 header's room), passing
    discards only when asked (the service's mapping passes none, spec 26 A2);
  - the folder's btrfs: mkfs -K --sectorsize 4096 [-b SIZE], mounted compress=zstd:1 and
    nodiscard (or what is asked), subvolumes home/{user,apps,config} as the service lays out.
"""
import ctypes, fcntl, glob, os, random, signal, subprocess, sys, time

M, G = 1 << 20, 1 << 30
DATA_OFFSET = 16 * M       # space::DATA_OFFSET
STEP = 64 * M              # space::STEP
PIECE = M                  # space::PIECE
MIN_FS = 256 * M           # space::MIN_FS
CLIMB = 256 * M            # space::CLIMB
SIGNOUT_MARGIN = 128 * M   # space::SIGNOUT_MARGIN

libc = ctypes.CDLL(None, use_errno=True)
libc.fallocate.argtypes = [ctypes.c_int, ctypes.c_int, ctypes.c_long, ctypes.c_long]
FALLOC_FL_KEEP_SIZE, FALLOC_FL_PUNCH_HOLE = 1, 2


def log(*a):
    print(f"[{time.strftime('%H:%M:%S')}] " + " ".join(str(x) for x in a), flush=True)


def sh(c, check=True):
    r = subprocess.run(c, shell=True, capture_output=True, text=True)
    if check and r.returncode != 0:
        raise RuntimeError(f"{c}: {r.returncode}: {r.stderr.strip()}")
    return r.stdout


def mib(x):
    return round(x / M, 1)


def fall(fd, mode, off, ln):
    if libc.fallocate(fd, mode, off, ln) != 0:
        e = ctypes.get_errno()
        raise OSError(e, os.strerror(e))


def commit(path):
    """BTRFS_IOC_START_SYNC then WAIT_SYNC on the file system holding path (the service's commit)."""
    fd = os.open(path, os.O_RDONLY)
    try:
        b = bytearray(8)
        fcntl.ioctl(fd, 0x80089418, b)
        fcntl.ioctl(fd, 0x40089416, bytes(b))
    finally:
        os.close(fd)


def btrfs_sync(path):
    """BTRFS_IOC_SYNC: a commit, and the cleaner woken (removes empty chunks)."""
    fd = os.open(path, os.O_RDONLY)
    try:
        fcntl.ioctl(fd, 0x9408)
    finally:
        os.close(fd)


def dev_info(path):
    """BTRFS_IOC_DEV_INFO for devid 1: (device size, bytes of the device in chunks)."""
    fd = os.open(path, os.O_RDONLY)
    try:
        b = bytearray(4096)
        b[:8] = (1).to_bytes(8, "little")
        fcntl.ioctl(fd, 0xD000941E, b)
        return int.from_bytes(b[32:40], "little"), int.from_bytes(b[24:32], "little")
    finally:
        os.close(fd)


def statfs(path):
    s = os.statvfs(path)
    return s.f_blocks * s.f_frsize, s.f_bavail * s.f_frsize


def allocated(path):
    return os.stat(path).st_blocks * 512


def disk_stat(dev):
    """(bytes read, bytes written, discard bytes) of a block device so far, from /sys/block."""
    st = os.stat(dev).st_rdev
    f = open(f"/sys/dev/block/{os.major(st)}:{os.minor(st)}/stat").read().split()
    disc = int(f[13]) * 512 if len(f) > 13 else 0
    return int(f[2]) * 512, int(f[6]) * 512, disc


def round_up(x, p=PIECE):
    return -(-x // p) * p


def round_down(x, p=PIECE):
    return x // p * p


def drop_file_cache(path):
    try:
        fd = os.open(path, os.O_RDONLY)
        os.posix_fadvise(fd, 0, 0, os.POSIX_FADV_DONTNEED)
        os.close(fd)
    except OSError:
        pass


def outer_used(om):
    """The partition's used bytes (data + metadata), as btrfs filesystem usage says."""
    for l in sh(f"btrfs filesystem usage -b {om}").splitlines():
        if l.strip().startswith("Used:"):
            return int(l.split()[1])
    return 0


def chunks(dev):
    """The chunk map of a btrfs (last committed state, read from the device):
    [(device offset, length, type, used)] sorted by device offset, from the chunk tree and the
    block group tree. DUP chunks are listed once per stripe."""
    sh(f"blockdev --flushbufs {dev}", check=False)  # the device's cache is not kept coherent with the file system's writes
    ch = {}
    cur = None
    for l in sh(f"btrfs inspect-internal dump-tree -t chunk {dev}").splitlines():
        l = l.strip()
        if "CHUNK_ITEM" in l and l.startswith("item"):
            cur = int(l.split("CHUNK_ITEM")[1].split(")")[0])
            ch[cur] = {"stripes": []}
        elif cur is not None and l.startswith("length"):
            w = l.split()
            ch[cur]["length"] = int(w[1])
            ch[cur]["type"] = w[w.index("type") + 1]
        elif cur is not None and l.startswith("stripe") and "offset" in l:
            w = l.split()
            ch[cur]["stripes"].append(int(w[w.index("offset") + 1]))
    used = {}
    for l in sh(f"btrfs inspect-internal dump-tree -t block-group {dev}").splitlines():
        l = l.strip()
        if "BLOCK_GROUP_ITEM" in l and l.startswith("item"):
            cur = int(l.split("key (")[1].split()[0])
        elif l.startswith("block group used"):
            used[cur] = int(l.split()[3])
    out = []
    for log_, c in ch.items():
        for s in c["stripes"]:
            out.append((s, c["length"], c["type"], used.get(log_, 0), log_))
    return sorted(out)


def chunk_summary(dev, end=None):
    """Aging indicators: data chunks, their slack (bytes in data chunks not used), how many are
    under 75 % used, the highest device byte in a chunk, and (with end) the used bytes and the
    chunk bytes lying beyond end (what a shrink to end must move)."""
    cs = chunks(dev)
    data = [c for c in cs if c[2].startswith("DATA")]
    s = {
        "data_chunks": len(data),
        "data_chunk_bytes": sum(c[1] for c in data),
        "data_used": sum(c[3] for c in data),
        "data_under_75": sum(1 for c in data if c[3] < 0.75 * c[1]),
        "meta_chunk_bytes": sum(c[1] for c in cs if c[2].startswith("METADATA")),
        "top": max((c[0] + c[1] for c in cs), default=0),
        "chunks_in_device": sum(c[1] for c in cs),
    }
    s["data_slack"] = s["data_chunk_bytes"] - s["data_used"]
    if end is not None:
        # DUP's used is counted per stripe: halve for DUP so that bytes are data bytes moved.
        s["beyond_used"] = sum(c[3] for c in cs if c[0] + c[1] > end)
        s["beyond_chunks"] = sum(1 for c in cs if c[0] + c[1] > end)
    return s


class Rig:
    def __init__(self, scratch, size, outer_opts="discard=async", prefix="t452-"):
        self.s = os.path.abspath(scratch)
        self.prefix = prefix
        os.makedirs(self.s, exist_ok=True)
        self.outer = f"{self.s}/outer.img"
        self.om = f"{self.s}/outer"
        self.homes = f"{self.om}/@homes"
        self.open_maps = {}
        self.teardown(quiet=True)
        os.makedirs(self.om, exist_ok=True)
        if os.path.exists(self.outer):
            os.unlink(self.outer)
        sh(f"truncate -s {size} {self.outer}")
        self.oloop = sh(f"losetup --direct-io=on --find --show {self.outer}").strip()
        sh(f"mkfs.btrfs -q -f {self.oloop}")
        sh(f"mount -o {outer_opts} {self.oloop} {self.om}")
        sh(f"btrfs subvolume create {self.homes}")
        log(f"outer: {size} on {self.oloop}, {outer_opts}; kernel {os.uname().release}; {sh('btrfs --version').splitlines()[0]}")

    def image(self, name, size):
        f = f"{self.homes}/{name}.home"
        open(f, "w").close()
        sh(f"chattr +C {f}")
        os.truncate(f, size)
        return f

    def open(self, name, discards=False, dio=False):
        f = f"{self.homes}/{name}.home"
        l = sh(f"losetup {'--direct-io=on ' if dio else ''}--find --show {f}").strip()
        size = os.path.getsize(f)
        sec = (size - DATA_OFFSET) // 512
        key = os.urandom(64).hex()
        opt = " 2 allow_discards sector_size:4096" if discards else " 1 sector_size:4096"
        m = f"{self.prefix}{name}"
        sh(f"dmsetup create {m} --table '0 {sec} crypt aes-xts-plain64 {key} 0 {l} {DATA_OFFSET // 512}{opt}'")
        self.open_maps[name] = (l, m)
        for _ in range(100):
            sh(f"dmsetup mknodes {m}", check=False)
            if os.path.exists(f"/dev/mapper/{m}"):
                break
            time.sleep(0.05)
        sh("udevadm settle", check=False)
        return f"/dev/mapper/{m}"

    def mkfs(self, name, size=None, extra=""):
        b = f"-b {size}" if size else ""
        sh(f"mkfs.btrfs -q -f -K --sectorsize 4096 {b} {extra} -L {name} /dev/mapper/{self.prefix}{name}")

    def mount(self, name, opts="compress=zstd:1,nodiscard", layout=False):
        mp = f"{self.s}/mnt-{name}"
        os.makedirs(mp, exist_ok=True)
        sh(f"mount -o {opts} /dev/mapper/{self.prefix}{name} {mp}")
        if layout:
            sh(f"btrfs -q subvolume create {mp}/home")
            for d in ("user", "apps", "config"):
                sh(f"btrfs -q subvolume create {mp}/home/{d}")
        return mp

    def umount(self, name):
        mp = f"{self.s}/mnt-{name}"
        return subprocess.run(["umount", mp], capture_output=True).returncode

    def close(self, name):
        rc = self.umount(name)
        l, m = self.open_maps.pop(name)
        sh(f"dmsetup remove {m}", check=False)
        sh(f"losetup -d {l}", check=False)
        return rc

    def teardown(self, quiet=False):
        for mp in sorted(glob.glob(f"{self.s}/mnt-*"), reverse=True):
            subprocess.run(["umount", "-R", mp], capture_output=True)
            subprocess.run(["umount", "-l", mp], capture_output=True)
        for l in sh("dmsetup ls", check=False).splitlines():
            n = l.split()[0] if l.split() else ""
            if n.startswith(self.prefix):
                sh(f"dmsetup remove --force {n}", check=False)
        # The images' loop devices first (their backing files are on the outer file system,
        # which cannot be unmounted while they are attached), then the outer one.
        for l in sh("losetup -a", check=False).splitlines():
            if f"{self.homes}/" in l:
                sh(f"losetup -d {l.split(':')[0]}", check=False)
        for l in self.open_maps.values():
            sh(f"losetup -d {l[0]}", check=False)
        self.open_maps = {}
        time.sleep(0.5)
        if subprocess.run(["umount", self.om], capture_output=True).returncode != 0:
            subprocess.run(["umount", "-l", self.om], capture_output=True)
            time.sleep(1)
        for l in sh("losetup -a", check=False).splitlines():
            if f"({self.outer}" in l:
                sh(f"losetup -d {l.split(':')[0]}", check=False)
        if os.path.exists(self.outer):
            os.unlink(self.outer)
        for mp in glob.glob(f"{self.s}/mnt-*"):
            try:
                os.rmdir(mp)
            except OSError:
                pass
        if not quiet:
            left_l = sum(1 for l in sh("losetup -a", check=False).splitlines() if f"({self.outer}" in l or f"({self.homes}/" in l)
            left_m = sum(1 for l in sh("dmsetup ls", check=False).splitlines() if l.startswith(self.prefix))
            log(f"teardown done; loops left: {left_l}, maps left: {left_m}")


# --- what the account service does to a folder's size (space.rs), in Python ---------------

def allocate(image, frm, to):
    """Set aside [frm, to) of the image in calls that never cross a multiple of STEP."""
    fd = os.open(image, os.O_RDWR)
    try:
        at = frm
        while at < to:
            end = min(to, (at // STEP + 1) * STEP)
            fall(fd, FALLOC_FL_KEEP_SIZE, at, end - at)
            at = end
        os.fsync(fd)
    finally:
        os.close(fd)


def punch_tail(image, fs_end):
    """Punch the image from the next multiple of STEP beyond DATA_OFFSET + fs_end."""
    frm = round_up(DATA_OFFSET + fs_end, STEP)
    ln = os.path.getsize(image) - frm
    if ln > 0:
        fd = os.open(image, os.O_RDWR)
        try:
            fall(fd, FALLOC_FL_PUNCH_HOLE | FALLOC_FL_KEEP_SIZE, frm, ln)
            os.fsync(fd)
        finally:
            os.close(fd)


def resize(mp, size, budget):
    """The btrfs program, killed (SIGKILL) at the budget: ('ok' | 'enospc' | 'killed' | error, seconds, kill latency)."""
    t0 = time.monotonic()
    p = subprocess.Popen(["btrfs", "filesystem", "resize", f"1:{size}", mp], stdout=subprocess.DEVNULL,
                         stderr=subprocess.PIPE, text=True)
    while True:
        r = p.poll()
        if r is not None:
            err = p.stderr.read()
            dt = time.monotonic() - t0
            if r == 0:
                return "ok", dt, 0.0
            return ("enospc" if "No space left" in err else err.strip()[-120:]), dt, 0.0
        if budget is not None and time.monotonic() - t0 >= budget:
            k = time.monotonic()
            p.kill()
            p.wait()
            return "killed", time.monotonic() - t0, time.monotonic() - k
        time.sleep(0.02)


def empty_chunks(mp, until):
    commit(mp)
    btrfs_sync(mp)
    last = dev_info(mp)[1]
    still = 0
    while time.monotonic() < until and still < 4:
        time.sleep(0.05)
        now = dev_info(mp)[1]
        still = 0 if now < last else still + 1
        last = now
    commit(mp)


def shrink_open(mp, image, to, budget):
    """space::shrink_open: the target, then +256 MiB, doubling, always below the size; empty
    chunks removed once after the first refusal for room; a punch only after a success.
    budget None: no time limit. Returns a dict of what happened."""
    t0 = time.monotonic()
    until = None if budget is None else t0 + budget
    left = (lambda: 1e9) if budget is None else (lambda: until - time.monotonic())
    size = dev_info(mp)[0]
    to = round_up(max(to, MIN_FS))
    tries, done, emptied, why = [], None, False, None
    if to < size:
        for k in range(64):
            t = to if k == 0 else round_up(to + (CLIMB << min(k - 1, 40)))
            if t >= size or left() < 0.1:
                break
            r, dt, kl = resize(mp, t, None if budget is None else left())
            tries.append((t // M, r, round(dt, 3)))
            if r == "ok":
                done = t
                break
            if r != "enospc":
                why = r
                if r == "killed":
                    tries[-1] = (t // M, r, round(dt, 3), f"kill took {kl:.3f} s")
                break
            if not emptied and left() >= 1:
                emptied = True
                empty_chunks(mp, time.monotonic() + min(left() / 2, 1e6))
                if left() < 0.1:
                    break
                r, dt, kl = resize(mp, t, None if budget is None else left())
                tries.append((t // M, "after emptying: " + r, round(dt, 3)))
                if r == "ok":
                    done = t
                    break
                if r != "enospc":
                    why = r
                    break
    end = size
    if done is not None:
        commit(mp)
        end = dev_info(mp)[0]
        assert end == done, (end, done)
        punch_tail(image, end)
    return {"from": size, "to": end, "target": to, "tries": tries, "seconds": time.monotonic() - t0,
            "stopped": why}


def grow(mp, image, to):
    """A grow: allocate the image up to the new end, fsync, then resize online."""
    size = dev_info(mp)[0]
    if to <= size:
        return size
    allocate(image, DATA_OFFSET + size, DATA_OFFSET + to)
    r, _, _ = resize(mp, to, 60)
    if r != "ok":
        raise RuntimeError(f"grow to {to}: {r}")
    return dev_info(mp)[0]


# --- workloads ---------------------------------------------------------------------------

_BUF = None


def buf():
    global _BUF
    if _BUF is None:
        _BUF = os.urandom(64 * M)
    return _BUF


def write_file(path, size, fsync=False, chunk=4 * M):
    """Write size bytes that do not compress; returns bytes written (stops at ENOSPC/EDQUOT)."""
    b = buf()
    fd = os.open(path, os.O_CREAT | os.O_WRONLY | os.O_TRUNC, 0o600)
    n = 0
    try:
        while n < size:
            k = min(chunk, size - n)
            o = random.randrange(0, len(b) - k + 1) & ~4095
            n += os.write(fd, b[o:o + k])
        if fsync:
            os.fsync(fd)
    finally:
        os.close(fd)
    return n


def file_size_draw(rng):
    """A size from a mix: 60 % 4-64 KiB, 30 % 64 KiB-8 MiB, 10 % 8-256 MiB, log-uniform in each."""
    import math
    u = rng.random()
    lo, hi = (4 << 10, 64 << 10) if u < 0.6 else ((64 << 10, 8 * M) if u < 0.9 else (8 * M, 256 * M))
    return int(math.exp(rng.uniform(math.log(lo), math.log(hi)))) & ~4095 or 4096
