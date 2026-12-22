#!/usr/bin/env python3
"""E9 (T452): what the built design's resizing costs on an aged folder, against a young one.

Runs as root in the build machine: e9-aged-shrink.py SCRATCH young|aged FRACTION [runs] [sessions]
(PART_GIB=N in the environment: a partition of N GiB in place of 12, a variant;
CHUNK=bytes in the environment: the folder's data chunk size set through sysfs, a variant;
FLOOR=1: after each B, the smallest size btrfs takes, found by bisection; BALANCE=N: after
each B, a balance of the data chunks used at most N %, then the shrink to B's target again.)

The rig is the service's (lib.py): a 12 GiB partition (a sparse file), its reserve an eighth
(1.5 GiB), one image as large as the partition, the folder's btrfs made at 1 GiB and grown at
each sign-in to everything above the reserve (about 10.3 GiB), as D155 does with one person
signed in. FRACTION is the folder's use as a part of that size (0.2, 0.5, 0.8).

A session: sign-in (allocate in 64 MiB-aligned pieces, fsync, resize online), work, sign-out
(space::shrink_open to used + 128 MiB with the 10 s budget: the target, +256 MiB, doubling; the
empty chunks removed once after a refusal for room; the program killed at the budget; a commit
and the image's tail punched only after a success).

Work, for an aged folder: rounds of writing files of mixed sizes (60 % 4-64 KiB, 30 % 64 KiB to
8 MiB, 10 % 8-256 MiB, log-uniform; data that does not compress), deleting a random part back
to the fraction (within 10 %), and in one round of three rewriting 1 MiB ranges inside large
files (in place, so they fragment); in sessions 3, 6 and 9 one round fills the folder until it
has under 3 % free. Ageing is measured after each session: data chunks, their slack, chunks
under 75 % used, and at the end extents per large file.

A young folder: made, grown, written once to the fraction in the same mix, nothing deleted.

Measured, each `runs` times (aged: one more session of work before each; young: a new folder
each run):
  A: the sign-out shrink with the 10 s budget;
  C: a second person signs in: the folder shrunk by half its free share (the plan's equal share
     of the pool: the free space above the reserve plus the folder's own free), within the 10 s
     budget, while a writer writes 1 MiB buffered writes at about 50 MB/s with an fsync every
     8 MiB; its slowest write and fsync, and any error; then the sign-out as in A (counted in A);
  B: the sign-out shrink with no budget.
For each: the tries, the size reached, the time, bytes read and written on the folder's mapping
and on the partition's device, the bytes in chunks beyond the target before, the partition's
use before and after.
"""
import multiprocessing, os, random, subprocess, sys, time
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from lib import *
mp_ = multiprocessing.get_context("fork")

SCRATCH, MODE, FRAC = sys.argv[1], sys.argv[2], float(sys.argv[3])
RUNS = int(sys.argv[4]) if len(sys.argv) > 4 else 3
SESSIONS = int(sys.argv[5]) if len(sys.argv) > 5 else 10
P = int(os.environ.get("PART_GIB", "12")) * G  # PART_GIB: the partition's size, a variant (12 by default)
RESERVE = min(4 * G, P // 8)  # the service's rule; 1.5 GiB at the default size
BUDGET = 10.0
MIN_FREE = 256 * M
rng = random.Random(452 + int(FRAC * 100) + (0 if MODE == "aged" else 1000))
random.seed(rng.random())

CHUNK = os.environ.get("CHUNK")  # e.g. 268435456: the folder's data chunk size (sysfs), a variant


def set_chunk(top):
    if CHUNK:
        fsid = sh(f"btrfs filesystem show {top}").split("uuid:")[1].split()[0]
        with open(f"/sys/fs/btrfs/{fsid}/allocation/data/chunk_size", "w") as fh:
            fh.write(CHUNK)
        log(f"data chunk size set to {mib(int(CHUNK))} MiB")


rig = Rig(SCRATCH, P)
img = rig.image("a", P)
allocate(img, 0, DATA_OFFSET + 1 * G)
dev = rig.open("a")
rig.mkfs("a", 1 * G)
top = rig.mount("a", layout=True)
U = f"{top}/home/user"
inner_dev = os.path.realpath(dev)
files = {}   # path -> size
seq = [0]


def outer_free():
    commit(rig.om)
    return statfs(rig.om)[1]


def sign_in():
    size = dev_info(top)[0]
    above = outer_free() - RESERVE
    to = round_down(min(size + max(above, 0), os.path.getsize(img) - DATA_OFFSET))
    if to - size >= STEP:
        grow(top, img, to)
    return dev_info(top)[0]


def used_now():
    sz, fr = statfs(top)
    return sz - fr


def snapshot_io():
    return disk_stat(inner_dev), disk_stat(rig.oloop)


def io_delta(a, b):
    (ir0, iw0, _), (or0, ow0, _) = a
    (ir1, iw1, _), (or1, ow1, _) = b
    return {"folder_read": mib(ir1 - ir0), "folder_written": mib(iw1 - iw0),
            "partition_read": mib(or1 - or0), "partition_written": mib(ow1 - ow0)}


def new_file():
    seq[0] += 1
    d = f"{U}/d{seq[0] % 50}"
    os.makedirs(d, exist_ok=True)
    return f"{d}/f{seq[0]}"


def write_some(total, stop_free=None):
    """Write about total bytes in files of the mix (or until the folder's free < stop_free)."""
    n = 0
    written = []
    while n < total:
        s = file_size_draw(rng)
        p = new_file()
        try:
            w = write_file(p, s)
        except OSError:
            # ENOSPC: what was written stays (truncated file); the round ends.
            files[p] = os.path.getsize(p) if os.path.exists(p) else 0
            break
        files[p] = w
        written.append(p)
        n += w
        if stop_free is not None and len(written) % 8 == 0:
            os.sync()
            if statfs(top)[1] < stop_free:
                break
    os.sync()
    for p in written:
        drop_file_cache(p)
    return n


def delete_to(target):
    """Delete random files until the folder's use is under target."""
    names = list(files)
    rng.shuffle(names)
    freed = 0
    for p in names:
        if used_now() - freed <= target:
            break
        os.unlink(p)
        freed += files.pop(p)
    os.sync()
    commit(top)
    return freed


def rewrite_inside():
    big = [p for p, s in files.items() if s >= 8 * M]
    for p in rng.sample(big, min(5, len(big))):
        fd = os.open(p, os.O_WRONLY)
        for _ in range(8):
            off = rng.randrange(0, max(files[p] - M, 1)) & ~4095
            os.pwrite(fd, buf()[:M], off)
        os.close(fd)
    os.sync()


def churn_round(target_used, r, near_full=False):
    size = statfs(top)[0]
    if near_full:
        write_some(size, stop_free=size * 3 // 100)
    else:
        write_some(int(size * rng.uniform(0.05, 0.10)))
    delete_to(int(target_used * rng.uniform(0.9, 1.1)))
    if r % 3 == 2:
        rewrite_inside()
    drop_file_cache(img)


def extents_per_file():
    big = [p for p, s in files.items() if s >= 8 * M]
    xs = []
    for p in rng.sample(big, min(20, len(big))):
        out = sh(f"filefrag {p}")
        xs.append(int(out.rsplit(":", 1)[1].split()[0]))
    xs.sort()
    return {"files_sampled": len(xs), "median": xs[len(xs) // 2] if xs else 0, "max": max(xs, default=0)}


def aging_line(tag):
    os.sync()
    commit(top)
    cs = chunk_summary(dev)
    return (f"{tag}: used {mib(used_now())} MiB of {mib(dev_info(top)[0])} MiB; {cs['data_chunks']} data chunks "
            f"({mib(cs['data_chunk_bytes'])} MiB, slack {mib(cs['data_slack'])} MiB, {cs['data_under_75']} under 75 % used); "
            f"metadata chunks {mib(cs['meta_chunk_bytes'])} MiB; highest chunk byte {mib(cs['top'])} MiB; "
            f"files {len(files)}")


def measured_shrink(kind, to, budget, writer=False):
    os.sync()
    commit(top)
    size = dev_info(top)[0]
    cs = chunk_summary(dev, end=round_up(max(to, MIN_FS)))
    ou0 = outer_used(rig.om)
    al0 = allocated(img)
    w = None
    if writer:
        q = mp_.Queue()
        stopf = f"{SCRATCH}/stop-writer"
        if os.path.exists(stopf):
            os.unlink(stopf)
        w = mp_.Process(target=writer_proc, args=(f"{U}/writer", stopf, q))
        w.start()
        time.sleep(2)
    io0 = snapshot_io()
    r = shrink_open(top, img, to, budget)
    io1 = snapshot_io()
    wres = None
    if w:
        time.sleep(2)
        open(stopf, "w").close()
        wres = q.get(timeout=60)
        w.join()
    commit(rig.om)
    ou1 = outer_used(rig.om)
    res = {"kind": kind, "used": mib(used_now()), "from": mib(r["from"]), "target": mib(r["target"]),
           "reached": mib(r["to"]), "seconds": round(r["seconds"], 2), "tries": r["tries"], "stopped": r["stopped"],
           "beyond_target_used": mib(cs["beyond_used"]), "beyond_target_chunks": cs["beyond_chunks"],
           **io_delta(io0, io1), "partition_used_before": mib(ou0), "partition_used_after": mib(ou1),
           "image_allocated_before": mib(al0), "image_allocated_after": mib(allocated(img))}
    if wres:
        res["writer"] = wres
    log(f"{MODE} {FRAC} {kind}: {res}")
    return res


def floor_after(res, target):
    """FLOOR=1: after a measured shrink, the smallest size btrfs takes, by bisection at 64 MiB
    between the target (or the last size refused) and the size reached; no time limit. Tells
    what of the size kept is btrfs's and what is the ladder's coarseness."""
    if not os.environ.get("FLOOR"):
        return
    hi = dev_info(top)[0]
    lo = round_up(max(target, MIN_FS))
    if hi - lo <= STEP:
        log(f"floor: reached within 64 MiB of the target ({mib(hi)} MiB)")
        return
    t0 = time.monotonic()
    n = 0
    while hi - lo > STEP:
        mid = round_up((lo + hi) // 2)
        r, _, _ = resize(top, mid, None)
        n += 1
        if r == "ok":
            hi = mid
        elif r == "enospc":
            lo = mid
        else:
            break
    commit(top)
    punch_tail(img, dev_info(top)[0])
    log(f"floor: btrfs takes {mib(hi)} MiB (refuses {mib(lo)}), the target {mib(target)} MiB, the ladder reached {mib(res['reached'] * M)} MiB; "
        f"{n} tries in {time.monotonic() - t0:.1f} s")


def balance_after(res, target):
    """BALANCE=N: after a measured shrink, what a compaction would buy and cost: a balance of
    the data chunks used at most N %, timed, with the bytes read and written on the folder and
    the partition, then the shrink to the same target with no time limit."""
    pct = os.environ.get("BALANCE")
    if not pct:
        return
    (fr0, fw0, _), (pr0, pw0, _) = snapshot_io()
    t0 = time.monotonic()
    rc = subprocess.run(["btrfs", "balance", "start", f"-dusage={pct}", top], capture_output=True, text=True)
    commit(top)
    bt = time.monotonic() - t0
    (fr1, fw1, _), (pr1, pw1, _) = snapshot_io()
    out = (rc.stdout + rc.stderr).strip().splitlines()
    t1 = time.monotonic()
    r, _, _ = resize(top, round_up(max(target, MIN_FS)), None)
    st = time.monotonic() - t1
    (fr2, fw2, _), (pr2, pw2, _) = snapshot_io()
    commit(top)
    punch_tail(img, dev_info(top)[0])
    log(f"balance -dusage={pct}: {bt:.1f} s, folder read {mib(fr1 - fr0)} written {mib(fw1 - fw0)} MiB, "
        f"partition read {mib(pr1 - pr0)} written {mib(pw1 - pw0)} MiB ({out[-1] if out else rc.returncode}); "
        f"then the shrink to the target {mib(target)} MiB: {r} in {st:.1f} s, folder written {mib(fw2 - fw1)} MiB; "
        f"size now {mib(dev_info(top)[0])} MiB (the ladder had reached {res['reached']} MiB)")
    log(aging_line("after the balance"))


def writer_proc(path, stopf, q):
    b = os.urandom(M)
    worst_w = worst_f = 0.0
    n = errs = 0
    first_err = None
    fd = os.open(path, os.O_CREAT | os.O_WRONLY | os.O_TRUNC, 0o600)
    t_start = time.monotonic()
    while not os.path.exists(stopf):
        t = time.monotonic()
        try:
            os.write(fd, b)
        except OSError as e:
            errs += 1
            first_err = first_err or str(e)
        worst_w = max(worst_w, time.monotonic() - t)
        n += 1
        if n % 8 == 0:
            t = time.monotonic()
            try:
                os.fsync(fd)
            except OSError as e:
                errs += 1
                first_err = first_err or str(e)
            worst_f = max(worst_f, time.monotonic() - t)
        if n % 64 == 0:
            os.lseek(fd, 0, 0)
            os.posix_fadvise(fd, 0, 0, os.POSIX_FADV_DONTNEED)
        # about 50 MB/s
        lag = n * M / 50e6 - (time.monotonic() - t_start)
        if lag > 0:
            time.sleep(lag)
    os.close(fd)
    q.put({"writes": n, "slowest_write_s": round(worst_w, 3), "slowest_fsync_s": round(worst_f, 3), "errors": errs,
           "first_error": first_err, "MB_per_s": round(n * M / 1e6 / (time.monotonic() - t_start), 1)})


def second_person_target():
    """The plan with two folders: the pool is the free space above the reserve plus this
    folder's free (the newcomer's own free is small; counted as 0); this folder's share is
    half of it, so it gives back what it has free beyond that, but keeps used + min_free."""
    size, free = statfs(top)
    above = outer_free() - RESERVE
    pool = above + free
    fair = pool // 2
    d = fair - free
    d = max(d, -(free - MIN_FREE))
    return dev_info(top)[0] + d


results = []
try:
    target_frac_used = None
    if MODE == "aged":
        size = sign_in()
        set_chunk(top)  # after the growth: btrfs refuses a chunk size over a tenth of the file system
        target = int(size * FRAC)
        log(f"aged folder: grown to {mib(size)} MiB, used target {mib(target)} MiB; {SESSIONS} sessions of 5 rounds")
        written_total = 0
        for s in range(1, SESSIONS + 1):
            if s > 1:
                sign_in()
            o0 = disk_stat(inner_dev)[1]
            for r in range(5):
                if r == 0 and used_now() < target * 0.8:
                    write_some(target - used_now())
                churn_round(target, r, near_full=(r == 2 and s in (3, 6, 9)))
            written_total += disk_stat(inner_dev)[1] - o0
            res = shrink_open(top, img, used_now() + SIGNOUT_MARGIN, BUDGET)
            log(f"session {s} sign-out: {mib(res['from'])} -> {mib(res['to'])} MiB (target {mib(res['target'])}) in {res['seconds']:.2f} s, tries {res['tries']}")
            log(aging_line(f"after session {s} (written so far {mib(written_total)} MiB)"))
        log(f"extents per large file: {extents_per_file()}")
        log(sh(f"btrfs filesystem usage -b {top}").split("Data,")[0].strip().replace("\n", " | "))
        for k in range(RUNS):
            sign_in()
            churn_round(target, k)
            results.append(measured_shrink("A", used_now() + SIGNOUT_MARGIN, BUDGET))
            log(aging_line(f"after A{k + 1}"))
        for k in range(RUNS):
            sign_in()
            churn_round(target, k + 1)
            results.append(measured_shrink("C", second_person_target(), BUDGET, writer=True))
            os.unlink(f"{U}/writer")
            results.append(measured_shrink("A", used_now() + SIGNOUT_MARGIN, BUDGET))
        for k in range(RUNS):
            sign_in()
            churn_round(target, k + 2)
            t = used_now() + SIGNOUT_MARGIN
            results.append(measured_shrink("B", t, None))
            floor_after(results[-1], t)
            balance_after(results[-1], t)
            log(aging_line(f"after B{k + 1}"))
    else:
        for k in range(RUNS):
            if k > 0:
                rig.teardown(quiet=True)
                rig = Rig(SCRATCH, P)
                img = rig.image("a", P)
                allocate(img, 0, DATA_OFFSET + 1 * G)
                dev = rig.open("a")
                rig.mkfs("a", 1 * G)
                top = rig.mount("a", layout=True)
                U = f"{top}/home/user"
                inner_dev = os.path.realpath(dev)
                files.clear()
            size = sign_in()
            target = int(size * FRAC)
            write_some(target - used_now())
            drop_file_cache(img)
            log(aging_line(f"young run {k + 1}, written once"))
            results.append(measured_shrink("A", used_now() + SIGNOUT_MARGIN, BUDGET))
            sign_in()
            results.append(measured_shrink("C", second_person_target(), BUDGET, writer=True))
            os.unlink(f"{U}/writer")
            results.append(measured_shrink("A", used_now() + SIGNOUT_MARGIN, BUDGET))
            sign_in()
            results.append(measured_shrink("B", used_now() + SIGNOUT_MARGIN, None))
    # Summary.
    for kind in "ACB":
        rs = [r for r in results if r["kind"] == kind]
        if not rs:
            continue
        def rng_(key):
            v = [r[key] for r in rs]
            return f"{min(v)}..{max(v)}"
        ok = sum(1 for r in rs if r["reached"] < r["from"])
        log(f"SUMMARY {MODE} {FRAC} {kind}: {len(rs)} runs, {ok} shrank; seconds {rng_('seconds')}; "
            f"from {rng_('from')} MiB, reached {rng_('reached')}, target {rng_('target')}; "
            f"folder read {rng_('folder_read')} MiB, written {rng_('folder_written')}; "
            f"partition read {rng_('partition_read')}, written {rng_('partition_written')}; "
            f"beyond target (used bytes in chunks) {rng_('beyond_target_used')}")
        if kind == "C":
            log(f"SUMMARY writer: {[r['writer'] for r in rs]}")
    rig.close("a")
finally:
    rig.teardown()
    for f in glob.glob(f"{SCRATCH}/stop-writer"):
        os.unlink(f)
