#!/usr/bin/env python3
"""E10 (T452): a limit by quota in place of a limit by size (spec 31, option 4c, measured).

Runs as root in the build machine: e10-quota.py SCRATCH PART [options]
  PART a: does an application get EDQUOT at the write, for buffered writes, writes each
          followed by fsync, O_DIRECT and mmap? Is anything accepted and refused later?
  PART b: how far the folder's real use of the partition (the image's allocation) exceeds the
          limit: large files, tiny files and extended attributes, snapshots every round,
          deleting under snapshots, and churn at the limit with discard=async or a trim.
  PART c: the promise: the partition filled so that only (limit - used) + MARGIN is free; a
          workload to the limit; anything accepted and lost (E1's check)? Options: MARGIN in
          MiB, then "meta" to fill the partition's metadata too, as E1 and E2 did.
          "sync": the folder mounted discard=sync; "msingle": its metadata single, not DUP;
          "churn": 40 rounds, no snapshots (each round deletes and writes at the limit), with
          the partition's headroom (its free space less what the limit still lets the folder
          add) after each; "mixed": part d's file sizes; "dio": the image's loop in direct I/O;
          "tiny" adds a first round of tiny files with xattrs until the limit (part b's worst).
  PART d: does space freed inside come back on the partition? 30 cycles of write, delete,
          trim (MODE fstrim, async or sync, then the cycles) (the image's outer extents made by on-demand writes, no fallocate).
          "dio": the image's loop device in direct I/O.
  PART e2: part e with the three modes (and simple quotas with discard=sync and single
          metadata) side by side, each workload run on them in turn,
          three times (the machine is shared: this keeps its other load from favouring one).
  PART e: the cost: snapshot create and delete, and write-heavy throughput, with quotas off,
          simple quotas and full qgroups, with 0, 50 and 200 snapshots present.

The rig (lib.py) differs from the built design in what this option needs: the image is sparse
(nothing set aside), the mapping passes discards, the folder's btrfs is as large as the image,
mounted compress=zstd:1 and discard=async (or nodiscard and a trim, where said), with simple
quotas enabled before the subvolumes are made (simple quotas account only extents made after
they are enabled; here by mkfs -O squota, since this machine refuses `btrfs quota enable`), and a limit on the folder's `user` subvolume (its qgroup 0/ID).
"""
import ctypes, hashlib, mmap, os, random, signal, struct, sys, time
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from lib import *

SCRATCH, PART = sys.argv[1], sys.argv[2]
ARGS = sys.argv[3:]
PFX = "t452q-"
rng = random.Random(4520)
random.seed(4521)


def kernel_errors():
    out = sh("dmesg", check=False)
    pat = ("critical space allocation", "I/O error", "io error", "forced readonly", "Transaction aborted",
           "read-only", "BTRFS error", "BTRFS critical", "blk_update_request")
    return [l for l in out.splitlines() if any(p.lower() in l.lower() for p in pat)]


def _kts(l):
    try:
        return float(l.split("]")[0].lstrip("[").strip())
    except ValueError:
        return -1.0


def kmark():
    """The time of the kernel log's last line (the ring buffer is full, so lines are not counted)."""
    lines = sh("dmesg", check=False).splitlines()
    return _kts(lines[-1]) if lines else 0.0


def kernel_since(mark):
    lines = [l for l in sh("dmesg", check=False).splitlines() if _kts(l) > mark]
    pat = ("critical space allocation", "I/O error", "io error", "forced readonly", "Transaction aborted",
           "read-only", "BTRFS error", "BTRFS critical", "BTRFS warning", "blk_update_request", "loop")
    return [l for l in lines if any(p.lower() in l.lower() for p in pat)]


def rootid(path):
    return int(sh(f"btrfs inspect-internal rootid {path}").strip())


def qgroups(mp):
    """{qgroupid: (rfer, excl, max_rfer, max_excl)} from btrfs qgroup show --raw."""
    out = {}
    for l in sh(f"btrfs qgroup show --raw -re --sync {mp}", check=False).splitlines():
        w = l.split()
        if w and "/" in w[0] and w[0][0].isdigit():
            def num(x):
                try:
                    return int(x)
                except ValueError:
                    return None
            out[w[0]] = tuple(num(x) for x in w[1:5])
    return out


def is_ro(mp):
    for l in open("/proc/mounts"):
        w = l.split()
        if w[1] == mp:
            return w[3].startswith("ro")
    return None


def discard_info(mp):
    """The async discard queue of the file system at mp (sysfs)."""
    fsid = sh(f"btrfs filesystem show {mp}").split("uuid:")[1].split()[0]
    d = f"/sys/fs/btrfs/{fsid}/discard"
    r = {}
    for k in ("discardable_bytes", "discardable_extents", "iops_limit", "kbps_limit", "max_discard_size"):
        try:
            r[k] = int(open(f"{d}/{k}").read())
        except OSError:
            pass
    return r


class Folder:
    """One folder of the quota design: sparse image, discards passed, full-size btrfs,
    simple quotas (or `quota` = None / "full"), the user subvolume limited to `limit`."""

    def __init__(self, rig, name, limit, opts="compress=zstd:1,discard=async", quota="simple", image=None, mkfs="", dio=False):
        self.rig, self.name = rig, name
        self.img = rig.image(name, image or os.path.getsize(rig.outer))
        self.dev = rig.open(name, discards=True, dio=dio)
        # Quotas are enabled by mkfs (-O squota, -O quota): this machine refuses the quota
        # control ioctl (EPERM for `btrfs quota enable`, either mode), not the limits. On an
        # empty file system that is the same as enabling them before anything is written.
        rig.mkfs(name, extra={"simple": "-O squota", "full": "-O quota"}.get(quota, "") + " " + mkfs)
        self.top = rig.mount(name, opts)
        sh(f"btrfs -q subvolume create {self.top}/home")
        for d in ("user", "apps", "config"):
            sh(f"btrfs -q subvolume create {self.top}/home/{d}")
        self.U = f"{self.top}/home/user"
        self.uid = rootid(self.U)
        if limit:
            sh(f"btrfs qgroup limit {limit} 0/{self.uid} {self.top}")
        self.limit = limit
        self.opts = opts
        self.sums = {}

    def usage(self):
        q = qgroups(self.top).get(f"0/{self.uid}")
        return q[0] if q else None

    def alloc(self):
        return allocated(self.img)

    def remount(self):
        sh(f"umount {self.top}")
        sh(f"mount -o {self.opts} /dev/mapper/{PFX}{self.name} {self.top}")

    def verify(self):
        """Every file whose writes and fsync returned 0: still there, same bytes."""
        bad = []
        for p, (n, h) in self.sums.items():
            try:
                d = open(p, "rb").read()
            except OSError as e:
                bad.append((p, str(e)))
                continue
            if len(d) != n or hashlib.sha256(d).hexdigest() != h:
                bad.append((p, f"{len(d)} bytes, expected {n}"))
        return bad


def write_tracked(f, path, size, fsync=True, chunk=4 * M):
    """Write size bytes of data that does not compress; on success with fsync, remember the
    file's hash. Returns (bytes accepted by write, error or None)."""
    b = buf()
    h = hashlib.sha256()
    n = 0
    err = None
    try:
        fd = os.open(path, os.O_CREAT | os.O_WRONLY | os.O_TRUNC, 0o600)
    except OSError as e:
        f.sums.pop(path, None)
        return 0, e.errno
    try:
        while n < size:
            k = min(chunk, size - n)
            o = rng.randrange(0, len(b) - k + 1) & ~4095
            w = os.write(fd, b[o:o + k])
            h.update(b[o:o + w])
            n += w
        if fsync:
            os.fsync(fd)
    except OSError as e:
        err = e.errno
    finally:
        os.close(fd)
    if err is None and fsync:
        f.sums[path] = (n, h.hexdigest())
    elif err is not None:
        f.sums.pop(path, None)
    return n, err


# --- part a ------------------------------------------------------------------------------

def part_a():
    rig = Rig(f"{SCRATCH}/e10", 16 * G, prefix=PFX)
    try:
        lim = 1 * G
        for mode in ("buffered", "fsync-each", "odirect", "mmap", "buffered-compressible"):
            f = Folder(rig, f"a{mode[:3]}{len(mode)}", lim)
            path = f"{f.U}/x"
            mark = kmark()
            accepted, err, note = 0, None, ""
            if mode in ("buffered", "fsync-each", "buffered-compressible"):
                b = buf() if mode != "buffered-compressible" else bytes(64 * M)
                fd = os.open(path, os.O_CREAT | os.O_WRONLY, 0o600)
                try:
                    while accepted < 2 * lim:
                        w = os.write(fd, b[(accepted % (64 * M)):(accepted % (64 * M)) + M])
                        accepted += w
                        if mode == "fsync-each":
                            os.fsync(fd)
                except OSError as e:
                    err = os.strerror(e.errno)
                t = time.monotonic()
                try:
                    os.fsync(fd)
                    note = f"fsync after the error returned 0 ({time.monotonic() - t:.2f} s)"
                except OSError as e:
                    note = f"fsync after the error: {os.strerror(e.errno)}"
                os.close(fd)
            elif mode == "odirect":
                ab = mmap.mmap(-1, M)
                ab.write(buf()[:M])
                fd = os.open(path, os.O_CREAT | os.O_WRONLY | os.O_DIRECT, 0o600)
                try:
                    while accepted < 2 * lim:
                        accepted += os.write(fd, ab)
                except OSError as e:
                    err = os.strerror(e.errno)
                os.close(fd)
            else:
                # mmap: in a child (SIGBUS kills it); it reports every MiB it stored.
                size = 2 * lim
                r, w = os.pipe()
                pid = os.fork()
                if pid == 0:
                    os.close(r)
                    fd = os.open(path, os.O_CREAT | os.O_RDWR, 0o600)
                    os.ftruncate(fd, size)
                    m = mmap.mmap(fd, size)
                    blk = buf()[:M]
                    for off in range(0, size, M):
                        m[off:off + M] = blk
                        os.write(w, struct.pack("Q", off + M))
                    m.flush()
                    os._exit(0)
                os.close(w)
                last = 0
                while True:
                    d = os.read(r, 8)
                    if not d:
                        break
                    last = struct.unpack("Q", d)[0]
                _, st = os.waitpid(pid, 0)
                accepted = last
                err = f"killed by signal {os.WTERMSIG(st)} ({signal.Signals(os.WTERMSIG(st)).name})" if os.WIFSIGNALED(st) else "exited"
            t = time.monotonic()
            rc = subprocess.run(["sync", "-f", f.U], capture_output=True, text=True)
            syncfs = "0" if rc.returncode == 0 else rc.stderr.strip()
            ro = is_ro(f.top)
            use = f.usage()
            # What the file holds after a remount, against what was accepted.
            f.remount()
            size_after = os.path.getsize(path)
            # For buffered and mmap the content is checked block by block against what was written.
            good = 0
            if mode in ("mmap", "odirect", "buffered", "fsync-each"):
                blk = buf()[:M]
                with open(path, "rb") as fh:
                    while good < accepted:
                        d = fh.read(min(M, accepted - good))
                        want = blk if mode in ("mmap", "odirect") else buf()[(good % (64 * M)):(good % (64 * M)) + M]
                        if not d or d != want[:len(d)]:
                            break
                        good += len(d)
            log(f"a {mode}: limit {mib(lim)} MiB; write accepted {mib(accepted)} MiB, then: {err}; {note}; "
                f"syncfs {syncfs} ({time.monotonic() - t:.2f} s); read-only {ro}; quota usage {mib(use or 0)} MiB; "
                f"after remount the file is {mib(size_after)} MiB, of which {mib(good)} MiB as written; "
                f"image allocated {mib(f.alloc())} MiB; kernel lines {kernel_since(mark)[:4]}")
            rig.close(f.name)
            os.unlink(f.img)
    finally:
        rig.teardown()


# --- part b ------------------------------------------------------------------------------

def settle(f, wait_discard=True, timeout=600):
    """Sync, commit, and (async discard) wait until the discard queue is empty."""
    os.sync()
    commit(f.top)
    t = time.monotonic()
    if wait_discard and "discard=async" in f.opts:
        # Until the queue is under 1 MiB, or has not moved for 150 s (btrfs keeps a few small
        # free extents in it that it does not discard on its own; it waits 2 minutes before
        # it discards what was freed).
        last, still = None, time.monotonic()
        while time.monotonic() - t < timeout:
            q = discard_info(f.top).get("discardable_bytes", 0)
            if q < M:
                break
            if q != last:
                last, still = q, time.monotonic()
            elif time.monotonic() - still > 150:
                break
            time.sleep(2)
    commit(f.top)
    commit(f.rig.om)
    return time.monotonic() - t


def line(f, tag, extra=""):
    u = f.usage() or 0
    a = f.alloc()
    over = a - f.limit
    log(f"b {tag}: quota usage {mib(u)} MiB, image allocated {mib(a)} MiB, over the limit {mib(over)} MiB "
        f"({100 * over / f.limit:.1f} %); over the usage {mib(a - u)} MiB; discard queue {discard_info(f.top).get('discardable_bytes', '-')}{extra}")
    return over


def fill_to_limit(f, d, size=64 * M):
    os.makedirs(d, exist_ok=True)
    i = 0
    while True:
        n, e = write_tracked(f, f"{d}/{i}", size)
        i += 1
        if e is not None:
            return i, e


def part_b():
    worst = []
    rig = Rig(f"{SCRATCH}/e10", 16 * G, prefix=PFX)
    try:
        lim = 2 * G
        # b1: large files to the limit.
        f = Folder(rig, "b1", lim)
        n, e = fill_to_limit(f, f"{f.U}/big")
        settle(f)
        worst.append(("large files to the limit", line(f, "b1 large files to the limit", f"; stopped by {os.strerror(e)} after {n} files")))
        rig.close("b1"); os.unlink(f.img)

        # b2: tiny files (inline in metadata) and extended attributes.
        f = Folder(rig, "b2", lim)
        d = f"{f.U}/tiny"
        os.makedirs(d)
        v = b"x" * 3000
        i, err = 0, None
        t = time.monotonic()
        try:
            while i < 400_000:
                p = f"{d}/{i}"
                with open(p, "wb") as fh:
                    fh.write(b"y" * 200)
                os.setxattr(p, "user.fill", v)
                i += 1
                if i % 50_000 == 0:
                    os.sync()
                    line(f, f"b2 {i} tiny files with a 3000-byte xattr each")
        except OSError as e:
            err = os.strerror(e.errno)
        settle(f)
        worst.append(("tiny files and xattrs", line(f, f"b2 tiny files: {i} made in {time.monotonic() - t:.0f} s, then {err}")))
        rig.close("b2"); os.unlink(f.img)

        # b3: snapshots every round (the product's 15 minutes), a part rewritten between.
        f = Folder(rig, "b3", lim)
        os.makedirs(f"{f.U}/s")
        files = []
        for i in range(600):
            p = f"{f.U}/s/{i}"
            write_tracked(f, p, file_size_draw(rng) // 4 + 4096, fsync=False)
            files.append(p)
        os.sync()
        line(f, "b3 before snapshots")
        os.makedirs(f"{f.top}/snaps")
        stop = None
        for r in range(200):
            for p in rng.sample(files, 30):
                n, e = write_tracked(f, p, rng.choice([4096, 65536, M]), fsync=False)
                if e:
                    stop = os.strerror(e)
                    break
            if stop:
                break
            os.sync()
            sh(f"btrfs -q subvolume snapshot -r {f.U} {f.top}/snaps/{r}")
            if r % 25 == 24:
                settle(f, timeout=30)
                worst.append((f"snapshots ({r + 1})", line(f, f"b3 after {r + 1} snapshots")))
        settle(f)
        worst.append(("snapshots", line(f, f"b3 snapshots, end ({stop or 'no error'})")))
        # b4: delete everything under the snapshots, then the snapshots.
        for p in files:
            if os.path.exists(p):
                os.unlink(p)
        settle(f)
        worst.append(("deleted under snapshots", line(f, "b4 files deleted, snapshots kept")))
        for s in os.listdir(f"{f.top}/snaps"):
            sh(f"btrfs -q subvolume delete {f.top}/snaps/{s}")
        sh(f"btrfs subvolume sync {f.top}")
        settle(f)
        line(f, "b4 snapshots deleted, cleaner done")
        rig.close("b3"); os.unlink(f.img)

        # b5: churn at the limit, discard=async against a trim only every 60 s.
        for opts, tag in (("compress=zstd:1,discard=async", "discard=async"), ("compress=zstd:1,nodiscard", "trim every 60 s")):
            f = Folder(rig, "b5", lim, opts=opts)
            os.makedirs(f"{f.U}/base")
            i = 0
            while (f.usage() or 0) < lim - 512 * M:
                write_tracked(f, f"{f.U}/base/{i}", 64 * M)
                i += 1
            os.sync()
            peak = 0
            t0 = time.monotonic()
            last_trim = t0
            samples = []
            for c in range(30):
                p = f"{f.U}/churn{c}"
                n, e = write_tracked(f, p, 256 * M)
                os.unlink(p)
                os.sync()
                a = f.alloc()
                peak = max(peak, a)
                samples.append(mib(a))
                if tag.startswith("trim") and time.monotonic() - last_trim >= 60:
                    sh(f"fstrim {f.top}")
                    last_trim = time.monotonic()
            dt = time.monotonic() - t0
            log(f"b5 {tag}: 30 rounds of 256 MiB written and deleted at {mib(f.usage() or 0)} MiB used, in {dt:.0f} s; "
                f"image allocated every round (MiB): {samples}")
            worst.append((f"churn, {tag}", peak - lim))
            log(f"b5 {tag}: peak image allocation {mib(peak)} MiB, over the limit {mib(peak - lim)} MiB ({100 * (peak - lim) / lim:.1f} %)")
            w = settle(f)
            line(f, f"b5 {tag}, after the discard queue emptied ({w:.0f} s)")
            if tag.startswith("trim"):
                sh(f"fstrim {f.top}")
                os.sync()
                line(f, f"b5 {tag}, after a last trim")
            rig.close("b5"); os.unlink(f.img)
        log("b worst overshoot by workload (MiB over the 2048 MiB limit): " + "; ".join(f"{k}: {mib(v)} ({100 * v / lim:.1f} %)" for k, v in worst))
    finally:
        rig.teardown()


# --- part c ------------------------------------------------------------------------------

def fill_outer_to(rig, free_target, meta=False):
    d = f"{rig.om}/fill"
    os.makedirs(d, exist_ok=True)
    i = 0
    def free():
        commit(rig.om)
        return statfs(rig.om)[1]
    fd_ok = True
    while free() > free_target + 128 * M:
        fd = os.open(f"{d}/big{i}", os.O_CREAT | os.O_WRONLY, 0o600)
        try:
            fall(fd, 0, 0, min(1 * G, free() - free_target - 64 * M))
        except OSError:
            fd_ok = False
        os.close(fd)
        i += 1
        if not fd_ok:
            break
    while free() > free_target:
        fd = os.open(f"{d}/mid{i}", os.O_CREAT | os.O_WRONLY, 0o600)
        try:
            fall(fd, 0, 0, M)
        except OSError:
            os.close(fd)
            break
        os.close(fd)
        i += 1
    if meta:
        subprocess.run(["python3", "-I", f"{os.path.dirname(os.path.abspath(__file__))}/fillmeta.py", f"{d}/meta"], capture_output=True)
    commit(rig.om)
    return free()


def part_c():
    margin = int(ARGS[0]) * M if ARGS else 0
    meta = "meta" in ARGS
    opts = ("compress=zstd:1,nodiscard" if "nodiscard" in ARGS else
            "compress=zstd:1,discard=sync" if "sync" in ARGS else "compress=zstd:1,discard=async")
    mk = "-m single" if "msingle" in ARGS else ""
    rig = Rig(f"{SCRATCH}/e10", 8 * G, prefix=PFX)
    try:
        lim = 2 * G
        f = Folder(rig, "c", lim, opts=opts, mkfs=mk, dio="dio" in ARGS)
        os.makedirs(f"{f.U}/old")
        for i in range(16):
            write_tracked(f, f"{f.U}/old/{i}", 64 * M)
        settle(f)
        used = f.usage()
        target = lim - used + margin
        got = fill_outer_to(rig, target, meta)
        log(f"c margin {mib(margin)} MiB{' (metadata filled too)' if meta else ''}, {opts} {mk}: used {mib(used)} of {mib(lim)} MiB; "
            f"partition free set to {mib(got)} MiB (aim {mib(target)}); image allocated {mib(f.alloc())} MiB")
        mark = kmark()
        events = []
        t0 = time.monotonic()
        # The workload: rounds of filling to the limit, deleting half, small files with
        # xattrs, a snapshot; each round's files are fsynced and remembered.
        os.makedirs(f"{f.top}/snaps")
        unsynced = {}
        churn = "churn" in ARGS
        # "mixed": the files of part d's workload (a few KiB to 256 MiB) instead of 1, 8 and 32 MiB.
        mixed = "mixed" in ARGS
        for r in range(40 if churn else 12):
            d = f"{f.U}/r{r}"
            try:
                os.makedirs(d, exist_ok=True)
                k, e = 0, None
                while True:
                    n, e = write_tracked(f, f"{d}/{k}", file_size_draw(rng) if mixed else rng.choice([M, 8 * M, 32 * M]))
                    k += 1
                    if e is not None:
                        break
                events.append(f"r{r}: {k} files, stopped by {os.strerror(e)}")
                for p in rng.sample(sorted(f.sums), len(f.sums) // 2):
                    os.unlink(p)
                    del f.sums[p]
            except OSError as ex:
                events.append(f"r{r} large files: {os.strerror(ex.errno)}")
            try:
                # "tiny": in the first round, tiny files with extended attributes until the
                # limit refuses one (part b's worst overshoot: metadata, stored twice).
                for j in range(400_000 if ("tiny" in ARGS and r == 0) else 3000):
                    p = f"{d}/t{j}"
                    with open(p, "wb") as fh:
                        fh.write(b"z" * 100)
                    os.setxattr(p, "user.x", b"x" * (3000 if "tiny" in ARGS else 2000))
            except OSError as ex:
                events.append(f"r{r} small files: {os.strerror(ex.errno)} at {j}")
            # E1's probe: a write accepted without fsync, judged by the syncfs below.
            probe = f"{d}/probe"
            n, e = write_tracked(f, probe, 64 * M, fsync=False)
            if e is None and n:
                with open(probe, "rb") as fh:
                    unsynced[probe] = (n, hashlib.sha256(fh.read()).hexdigest())
            if churn and r > 0:
                # "churn": no snapshots, and last round's probe deleted, so that every round
                # deletes and writes at the limit again.
                old = f"{f.U}/r{r - 1}/probe"
                try:
                    if os.path.exists(old):
                        os.unlink(old)
                        unsynced.pop(old, None)
                except OSError as e:
                    events.append(f"r{r} unlink: {e.strerror}")
            if r % 3 == 2 and not churn:
                rc = subprocess.run(["btrfs", "-q", "subvolume", "snapshot", "-r", f.U, f"{f.top}/snaps/{r}"], capture_output=True, text=True)
                if rc.returncode:
                    events.append(f"r{r} snapshot: {rc.stderr.strip()}")
            rc = subprocess.run(["sync", "-f", f.U], capture_output=True, text=True)
            if rc.returncode:
                events.append(f"r{r} syncfs: {rc.stderr.strip()}")
            if churn:
                # What the partition still has beyond what the limit lets the folder add.
                commit(rig.om)
                events.append(f"r{r} headroom {mib(statfs(rig.om)[1] - (lim - (f.usage() or 0)))} MiB")
            if is_ro(f.top):
                events.append(f"r{r}: READ-ONLY")
                break
        commit(rig.om)
        pfree = statfs(rig.om)[1]
        ke = kernel_since(mark)
        ro = is_ro(f.top)
        log(f"c rounds: {events}")
        log(f"c after {time.monotonic() - t0:.0f} s: read-only {ro}; partition free {mib(pfree)} MiB; image allocated {mib(f.alloc())} MiB; "
            f"quota usage {mib(f.usage() or 0)} MiB; kernel lines: {len(ke)} {ke[:6]}")
        rc = subprocess.run(["umount", f.top], capture_output=True, text=True)
        log(f"c umount rc {rc.returncode} {rc.stderr.strip()}")
        # Free the partition (as if another user deleted files), mount again, check.
        sh(f"rm -rf {rig.om}/fill")
        commit(rig.om)
        sh(f"mount -o {opts} /dev/mapper/{PFX}c {f.top}")
        bad = f.verify()
        lost = []
        for p, (n, h) in unsynced.items():
            try:
                dd = open(p, "rb").read()
                if len(dd) != n or hashlib.sha256(dd).hexdigest() != h:
                    lost.append((p, f"{len(dd)} of {n} bytes"))
            except OSError as ex:
                lost.append((p, os.strerror(ex.errno)))
        log(f"c probes (64 MiB accepted by write() without fsync, one a round): {len(unsynced)} accepted, {len(lost)} missing or different after the remount {lost[:4]}")
        log(f"c verdict margin {mib(margin)} MiB{' meta' if meta else ''}: {len(f.sums)} files fsynced and remembered, "
            f"{len(bad)} missing or different {bad[:4]}; kernel errors {len(ke)}; read-only during the run {ro}")
        rc = subprocess.run(["btrfs", "scrub", "start", "-B", f.top], capture_output=True, text=True)
        log("c scrub: " + " ".join(l.strip() for l in rc.stdout.splitlines() if "rror" in l or "summary" in l.lower()))
        rig.close("c")
    finally:
        rig.teardown()


# --- part d ------------------------------------------------------------------------------

def part_d():
    mode = ARGS[0] if ARGS else "fstrim"
    cycles = int(ARGS[1]) if len(ARGS) > 1 else 30
    rig = Rig(f"{SCRATCH}/e10", 16 * G, prefix=PFX)
    try:
        opts = {"async": "compress=zstd:1,discard=async", "sync": "compress=zstd:1,discard=sync"}.get(mode, "compress=zstd:1,nodiscard")
        # "dio": the image's loop device in direct I/O, so that each write is its own extent
        # of the image (no writeback merging them into extents of up to 128 MiB).
        f = Folder(rig, "d", 4 * G, opts=opts, dio="dio" in ARGS)
        os.makedirs(f"{f.U}/keep")
        for i in range(8):
            write_tracked(f, f"{f.U}/keep/{i}", 32 * M)
        settle(f)
        if mode == "fstrim":
            sh(f"fstrim {f.top}")
        settle(f)
        base = outer_used(rig.om) - f.alloc()
        log(f"d {mode}: start: partition used {mib(outer_used(rig.om))} MiB, image allocated {mib(f.alloc())} MiB; outside the image {mib(base)} MiB")
        for c in range(1, cycles + 1):
            d = f"{f.U}/c{c}"
            os.makedirs(d)
            n = 0
            while n < 512 * M:
                s = file_size_draw(rng)
                write_tracked(f, f"{d}/{n}", s, fsync=False)
                n += s
            os.sync()
            # Delete a random 3/4 of this cycle's files, and some older ones.
            names = [f"{d}/{x}" for x in os.listdir(d)]
            for p in rng.sample(names, len(names) * 3 // 4):
                os.unlink(p)
            os.sync()
            if mode == "async":
                w = settle(f, timeout=900)
            elif mode == "sync":
                commit(f.top)
                w = settle(f, wait_discard=False)
            else:
                commit(f.top)
                sh(f"fstrim {f.top}")
                w = settle(f, wait_discard=False)
            pu = outer_used(rig.om)
            a = f.alloc()
            ext = sh(f"filefrag {f.img}").rsplit(":", 1)[1].split()[0]
            log(f"d {mode} cycle {c}: inner used {mib(statfs(f.top)[0] - statfs(f.top)[1])} MiB; image allocated {mib(a)} MiB; "
                f"partition used {mib(pu)} MiB; partition minus image {mib(pu - a)} MiB ({mib(pu - a - base)} more than at the start); "
                f"image extents {ext}; waited {w:.0f} s")
        out = sh(f"filefrag -v {f.img}")
        lens = sorted(int(l.split(":")[3].strip().split()[0]) * 4096 for l in out.splitlines()[3:] if l.strip() and l.strip()[0].isdigit() and len(l.split(":")) > 3)
        if lens:
            log(f"d {mode}: image extents {len(lens)}, sizes median {mib(lens[len(lens) // 2])} MiB, largest {mib(lens[-1])} MiB, "
                f"under 1 MiB {sum(1 for x in lens if x < M)}, 128 MiB {sum(1 for x in lens if x >= 128 * M)}")
        rig.close("d")
    finally:
        rig.teardown()


# --- part e ------------------------------------------------------------------------------

def part_e():
    modes = [m for m in ARGS if m in ("off", "simple", "full")] or ["off", "simple", "full"]
    for quota in modes:
        rig = Rig(f"{SCRATCH}/e10", 16 * G, prefix=PFX)
        try:
            f = Folder(rig, "e", None, quota=None if quota == "off" else quota,
                       opts="compress=zstd:1,discard=sync" if "sync" in ARGS else "compress=zstd:1,discard=async")
            # A folder of 2 GiB: 4000 files of the mix (scaled down), 20,000 small files.
            os.makedirs(f"{f.U}/data")
            files = []
            total = 0
            while total < 2 * G:
                s = file_size_draw(rng) // 4 + 4096
                p = f"{f.U}/data/{len(files)}"
                write_file(p, s)
                files.append(p)
                total += s
            os.makedirs(f"{f.U}/small")
            for i in range(20000):
                with open(f"{f.U}/small/{i}", "wb") as fh:
                    fh.write(os.urandom(2048))
            os.sync()
            os.makedirs(f"{f.top}/snaps")
            nsnap = 0
            create_t = []
            for target in (0, 50, 200):
                while nsnap < target:
                    # Between snapshots, change 1 % of the files (as 15 minutes of work).
                    for p in rng.sample(files, 40):
                        fd = os.open(p, os.O_WRONLY)
                        os.pwrite(fd, buf()[:65536], rng.randrange(0, max(os.path.getsize(p) - 65536, 1)) & ~4095)
                        os.close(fd)
                    for i in rng.sample(range(20000), 200):
                        with open(f"{f.U}/small/{i}", "wb") as fh:
                            fh.write(os.urandom(2048))
                    os.sync()
                    t = time.monotonic()
                    sh(f"btrfs -q subvolume snapshot -r {f.U} {f.top}/snaps/{nsnap}")
                    commit(f.top)
                    create_t.append(time.monotonic() - t)
                    nsnap += 1
                # Workloads, timed with their commit.
                t = time.monotonic()
                for i in range(8):
                    write_file(f"{f.U}/w{i}", 128 * M, fsync=True)
                os.sync()
                commit(f.top)
                seq = 1024 / (time.monotonic() - t)
                t = time.monotonic()
                for p in rng.sample(files, 400):
                    fd = os.open(p, os.O_WRONLY)
                    for _ in range(4):
                        os.pwrite(fd, buf()[:16384], rng.randrange(0, max(os.path.getsize(p) - 16384, 1)) & ~4095)
                    os.fsync(fd)
                    os.close(fd)
                commit(f.top)
                ow = 400 / (time.monotonic() - t)
                t = time.monotonic()
                os.makedirs(f"{f.U}/new{target}")
                for i in range(3000):
                    fd = os.open(f"{f.U}/new{target}/{i}", os.O_CREAT | os.O_WRONLY, 0o600)
                    os.write(fd, os.urandom(16384))
                    os.fsync(fd)
                    os.close(fd)
                commit(f.top)
                sm = 3000 / (time.monotonic() - t)
                for i in range(8):
                    os.unlink(f"{f.U}/w{i}")
                # Snapshot create: the last ten, and one more now; delete the oldest, with the cleaner.
                t = time.monotonic()
                if nsnap:
                    old = min(int(x) for x in os.listdir(f"{f.top}/snaps"))
                    sh(f"btrfs -q subvolume delete {f.top}/snaps/{old}")
                    commit(f.top)
                    d1 = time.monotonic() - t
                    sh(f"btrfs subvolume sync {f.top}")
                    d2 = time.monotonic() - t
                    t = time.monotonic()
                    # And the delete of a newer one (shares more with the live subvolume).
                    new = max(int(x) for x in os.listdir(f"{f.top}/snaps"))
                    sh(f"btrfs -q subvolume delete {f.top}/snaps/{new}")
                    commit(f.top)  # the cleaner starts at a commit; without it, at the next 30 s one
                    sh(f"btrfs subvolume sync {f.top}")
                    d3 = time.monotonic() - t
                    sh(f"btrfs -q subvolume snapshot -r {f.U} {f.top}/snaps/{new}")
                    commit(f.top)
                else:
                    d1 = d2 = d3 = 0.0
                last = create_t[-10:] if create_t else [0]
                log(f"e quotas {quota}{' discard=sync' if 'sync' in ARGS else ''}, {target} snapshots: sequential write {seq:.0f} MiB/s; overwrite+fsync {ow:.0f} files/s; "
                    f"small file create+fsync {sm:.0f} files/s; snapshot create+commit (last {len(last)}) "
                    f"{min(last):.3f}..{max(last):.3f} s; delete the oldest {d1:.3f} s, with the cleaner {d2:.3f} s; "
                    f"delete the newest with the cleaner {d3:.3f} s")
            if quota != "off":
                q = qgroups(f.top)
                log(f"e quotas {quota}: qgroups {len(q)}; the user subvolume's {q.get(f'0/{f.uid}')}; "
                    f"status {sh(f'btrfs qgroup show --raw {f.top} 2>&1 | head -3', check=False).strip().splitlines()[:1]}")
            rig.close("e")
        finally:
            rig.teardown()


def part_e2():
    """Part e again, the three modes side by side on one partition and each workload run on
    them in turn, three times, so that the machine's other load falls on all three alike."""
    rig = Rig(f"{SCRATCH}/e10", 32 * G, prefix=PFX)
    try:
        fs = {}
        # "simple+sync": simple quotas with discard=sync and single metadata, the conditions
        # under which part c kept the promise.
        for q in ("off", "simple", "full", "simple+sync"):
            sync = q == "simple+sync"
            f = Folder(rig, f"e{q.replace('+', '')}", None, quota=None if q == "off" else "simple" if sync else q, image=6 * G,
                       opts="compress=zstd:1,discard=sync" if sync else "compress=zstd:1,discard=async", mkfs="-m single" if sync else "")
            os.makedirs(f"{f.U}/data")
            os.makedirs(f"{f.U}/small")
            os.makedirs(f"{f.top}/snaps")
            r = random.Random(7)
            files = []
            total = 0
            while total < 1 * G:
                sz = file_size_draw(r) // 4 + 4096
                pth = f"{f.U}/data/{len(files)}"
                write_file(pth, sz)
                files.append(pth)
                total += sz
            for i in range(10000):
                with open(f"{f.U}/small/{i}", "wb") as fh:
                    fh.write(os.urandom(2048))
            os.sync()
            fs[q] = (f, files, r)
        nsnap = 0
        res = {}
        for target in (0, 50, 200):
            # Snapshots up to target in each folder, 1 % of the files changed between.
            while nsnap < target:
                for q, (f, files, r) in fs.items():
                    for pth in r.sample(files, 20):
                        fd = os.open(pth, os.O_WRONLY)
                        os.pwrite(fd, buf()[:65536], r.randrange(0, max(os.path.getsize(pth) - 65536, 1)) & ~4095)
                        os.close(fd)
                    for i in r.sample(range(10000), 100):
                        with open(f"{f.U}/small/{i}", "wb") as fh:
                            fh.write(os.urandom(2048))
                    os.sync()
                    t = time.monotonic()
                    sh(f"btrfs -q subvolume snapshot -r {f.U} {f.top}/snaps/{nsnap}")
                    commit(f.top)
                    res.setdefault((q, target, "snapshot create s"), []).append(time.monotonic() - t)
                nsnap += 1
            for rep in range(3):
                for q, (f, files, r) in fs.items():
                    t = time.monotonic()
                    for i in range(4):
                        write_file(f"{f.U}/w{i}", 128 * M, fsync=True)
                    commit(f.top)
                    res.setdefault((q, target, "sequential MiB/s"), []).append(512 / (time.monotonic() - t))
                    t = time.monotonic()
                    for pth in r.sample(files, 200):
                        fd = os.open(pth, os.O_WRONLY)
                        for _ in range(4):
                            os.pwrite(fd, buf()[:16384], r.randrange(0, max(os.path.getsize(pth) - 16384, 1)) & ~4095)
                        os.fsync(fd)
                        os.close(fd)
                    commit(f.top)
                    res.setdefault((q, target, "overwrite+fsync files/s"), []).append(200 / (time.monotonic() - t))
                    t = time.monotonic()
                    d = f"{f.U}/new{target}-{rep}"
                    os.makedirs(d)
                    for i in range(1500):
                        fd = os.open(f"{d}/{i}", os.O_CREAT | os.O_WRONLY, 0o600)
                        os.write(fd, os.urandom(16384))
                        os.fsync(fd)
                        os.close(fd)
                    commit(f.top)
                    res.setdefault((q, target, "create+fsync files/s"), []).append(1500 / (time.monotonic() - t))
                    for i in range(4):
                        os.unlink(f"{f.U}/w{i}")
                    if target:
                        snaps = sorted(int(x) for x in os.listdir(f"{f.top}/snaps"))
                        t = time.monotonic()
                        sh(f"btrfs -q subvolume delete {f.top}/snaps/{snaps[0]}")
                        commit(f.top)
                        sh(f"btrfs subvolume sync {f.top}")
                        res.setdefault((q, target, "delete oldest + cleaner s"), []).append(time.monotonic() - t)
                        sh(f"btrfs -q subvolume snapshot -r {f.U} {f.top}/snaps/{snaps[0]}")
                        commit(f.top)
        for (q, target, k), v in sorted(res.items(), key=lambda x: (x[0][2], x[0][1], x[0][0])):
            v = sorted(v)
            log(f"e2 {k}, {target} snapshots, quotas {q}: {v[0]:.3f} / {v[len(v) // 2]:.3f} / {v[-1]:.3f} (min / median / max of {len(v)})")
        for q, (f, _, _) in fs.items():
            rig.close(f.name)
    finally:
        rig.teardown()


log(f"E10 part {PART} {ARGS}; kernel {os.uname().release}; {sh('btrfs --version').splitlines()[0]}")
{"a": part_a, "b": part_b, "c": part_c, "d": part_d, "e": part_e, "e2": part_e2}[PART]()
