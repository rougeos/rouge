# Trial only (T2657), run as root in the TEST machine. Not part of any test.
#   guest.py full ROUNDS [VARIANT]   step C-full of part C, again and again
#   guest.py mini                    the partition alone: writes into a set-aside NOCOW file
#   guest.py who                     where an ordinary user can write on the partition
import errno, glob, importlib.util, json, mmap, os, re, subprocess, sys, threading, time

spec = importlib.util.spec_from_file_location("ag", "/run/ag/ag.py")
ag = importlib.util.module_from_spec(spec)
spec.loader.exec_module(ag)


def sh(c):
    r = subprocess.run(["sh", "-c", c], capture_output=True, text=True)
    return (r.stdout + r.stderr).strip()


def say(*a, **k):
    print(*a, flush=True, **k)


def numbers(mnt):
    u = sh(f"findmnt -no UUID -T {mnt}").splitlines()[0]
    base = f"/sys/fs/btrfs/{u}/allocation"

    def r(p):
        try:
            return int(open(f"{base}/{p}").read())
        except (OSError, ValueError):
            return None
    n = {f"meta_{k}": r(f"metadata/{k}") for k in
         ("total_bytes", "bytes_used", "bytes_may_use", "bytes_reserved", "bytes_pinned", "bytes_readonly")}
    n.update({k: r(k) for k in ("global_rsv_size", "global_rsv_reserved")})
    n["data_total"], n["data_used"] = r("data/total_bytes"), r("data/bytes_used")
    n["meta_free"] = n["meta_total_bytes"] - sum(n[f"meta_bytes_{k}"] for k in ("used", "may_use", "reserved", "pinned", "readonly"))
    n["statfs_free"] = os.statvfs(mnt).f_bavail * os.statvfs(mnt).f_frsize
    return n


def unallocated(mnt):
    m = re.search(r"Device unallocated:\s+(\d+)", sh(f"btrfs filesystem usage -b {mnt}"))
    return int(m.group(1)) if m else None


T = "/sys/kernel/tracing"


def tw(p, v):
    try:
        with open(f"{T}/{p}", "a") as f:
            f.write(v + "\n")
        return True
    except OSError as e:
        say("trace:", p, v, e)
        return False


def trace_on():
    if not os.path.exists(f"{T}/trace"):
        say("trace:", sh(f"mount -t tracefs nodev {T}"))
    tw("events/btrfs/btrfs_space_reservation/filter", 'type == "space_info:enospc"')
    tw("events/btrfs/btrfs_space_reservation/trigger", 'stacktrace:3 if type == "space_info:enospc" && bytes == 393216')
    tw("events/btrfs/btrfs_space_reservation/enable", "1")
    say("loop dio:", {p: open(p).read().strip() for p in glob.glob("/sys/block/loop*/loop/dio")})


def trace_read():
    try:
        lines = [l for l in open(f"{T}/trace").read().splitlines() if not l.startswith("#")]
        open(f"{T}/trace", "w").close()
        return lines
    except OSError as e:
        return [str(e)]


def refused_at(tr):
    """The first refused reservations of one write's size (393216), with their
    stacks."""
    out, take = [], 0
    for l in tr:
        if "enospc" in l and "reserve 393216" in l:
            take = 1
        if "<stack trace>" in l:
            take = 24
        if take:
            out.append(l); take -= 1
    return out[:48] or ["(no refused reservation of 393216 bytes in the trace)"]


def one_write_left(path):
    """4 KiB writes into the set-aside file `path` until one is refused: what
    is left for bookkeeping is then less than one such write asks for."""
    buf = mmap.mmap(-1, 4096); buf.write(os.urandom(4096))
    fd = os.open(path, os.O_WRONLY | os.O_DIRECT)
    n = 0
    try:
        for n in range(200000):
            os.pwrite(fd, buf, (n * 2654435761 % (1 << 18)) * 4096)
    except OSError as e:
        return n, errno.errorcode.get(e.errno)
    finally:
        os.close(fd)
    return n, None


def klog(n=60):
    return sh(f"dmesg | tail -n {n}")


class Sampler(threading.Thread):
    def __init__(self, mnt):
        super().__init__(daemon=True)
        self.mnt, self.stop, self.low, self.last = mnt, False, None, []

    def run(self):
        while not self.stop:
            try:
                n = numbers(self.mnt)
            except Exception:  # noqa: BLE001
                continue
            if self.low is None or n["meta_free"] < self.low["meta_free"]:
                self.low = n
            time.sleep(0.02)


def full(rounds, variant):
    ag.load()
    if "c1" not in ag.S["users"]:
        ag.new_space_user("c1")
    images, fillp = ag.IMAGES, f"{ag.IMAGES}/.ag-fill"
    sh(f"mount -o remount,enospc_debug {images}")
    bad = 0
    for i in range(rounds):
        t = time.time()
        ok, _, reply = ag.signin("c1", ag.passwords_of("c1"))
        if not ok:
            say(f"round {i}: sign-in refused {reply}"); break
        ag.write_file("c1", "known-1", 1 << 20)
        before = numbers(images), unallocated(images)
        if "exact" in variant:
            sh(f"mkdir -p {fillp} && touch {fillp}/pad && chattr +C {fillp}/pad && fallocate -l 1G {fillp}/pad && sync")
        ag.fill(fillp)
        if "settled" in variant:
            # The service's pass takes the folder's unused space back; the
            # partition is filled again, so that nothing is left to free.
            time.sleep(8)
            ag.fill(f"{fillp}/again")
        filled = numbers(images), unallocated(images)
        meta = ag.fill_meta(f"{fillp}/meta", 300)
        if "tight" in variant:
            # On until even empty files are refused, five times over.
            misses = k = 0
            while misses < 5 and k < 200000:
                try:
                    os.close(os.open(f"{fillp}/meta/e{k}", os.O_WRONLY | os.O_CREAT, 0o600))
                except OSError:
                    misses += 1
                k += 1
            os.sync()
        if "exact" in variant:
            say(f"  writes into the set-aside pad until refused: {one_write_left(f'{fillp}/pad')}")
            os.sync()
        if i == 0:
            trace_on()
        trace_read()
        sh("dmesg -C")
        metafull = numbers(images), unallocated(images)
        s = Sampler(images); s.start()
        w = ag.write_until_full("/home/c1/user/c-big", 64 << 10)
        s.stop = True; s.join()
        after = numbers(images), unallocated(images)
        fail = w.get("syncfs") != 0 or w.get("fsync") != 0 or w.get("read_only") or w.get("stopped_by") != "ENOSPC"
        tr = trace_read()
        say(f"round {i}: {'FAIL' if fail else 'ok'} written={w.get('bytes', 0) >> 20}MiB fsync={w.get('fsync')} syncfs={w.get('syncfs')} "
            f"ro={w.get('read_only')} meta_files={meta['files']} refusals={len([l for l in tr if 'space_info:enospc' in l])} "
            f"meta_free_low={s.low and s.low['meta_free']} secs={time.time() - t:.0f}")
        bad += fail
        if i == 0 or (fail and bad <= 3):
            for k, v in (("before-fill", before), ("after-fill", filled), ("after-meta", metafull), ("lowest", (s.low, None)), ("after-write", after)):
                say(f"  {k}: {json.dumps(v[0])} unallocated={v[1]}")
            say("  trace:", *refused_at(tr), sep="\n  ")
            say("  dmesg:", klog(70))
            say("  journal:", sh("journalctl -u rouge-accounts -n 8 --no-pager -o cat"))
        ag.signout("c1")
        ag.unfill(fillp)
        ok, _, reply = ag.signin("c1", ag.passwords_of("c1"))
        if not ok:
            say(f"round {i}: sign-in after free refused {reply}"); break
        try:
            os.unlink("/home/c1/user/c-big")
        except OSError as e:
            say("  unlink", e)
        ag.signout("c1")
        ag.save()
    say(f"RESULT variant={variant or 'asis'} failed={bad} rounds={i + 1}")


def mini():
    """The partition's own file system alone, on a loop file: an image set
    aside as the service does (NOCOW, fallocate), the data filled, then the
    metadata, then 4 KiB writes into the image."""
    root = "/var/tmp/t2657"
    sh(f"rm -rf {root}; mkdir -p {root}/mnt")
    buf = mmap.mmap(-1, 4096); buf.write(os.urandom(4096))
    for case in ("unwritten", "written"):
        m = f"{root}/mnt-{case}"
        sh(f"mkdir -p {m}; truncate -s 700M {root}/{case} && mkfs.btrfs -q -f {root}/{case} && mount -o loop,enospc_debug {root}/{case} {m}")
        sh(f"touch {m}/img && chattr +C {m}/img && fallocate -l 256M {m}/img")
        if case == "written":
            sh(f"dd if=/dev/urandom of={m}/img bs=1M count=256 conv=notrunc,fsync")
        os.sync()
        size = 1 << 30
        k = 0
        while size >= 4096:
            if sh(f"fallocate -l {size} {m}/f{k} && echo ok || rm -f {m}/f{k}").endswith("ok"):
                k += 1
            else:
                size //= 2
        meta = ag.fill_meta(f"{m}/meta", 600)
        misses = j = 0
        while misses < 20 and j < 300000:
            try:
                os.close(os.open(f"{m}/meta/e{j}", os.O_WRONLY | os.O_CREAT, 0o600))
            except OSError:
                misses += 1
            j += 1
        os.sync()
        say(f"== {case}: filled; meta_files={meta['files']} unallocated={unallocated(m)}\n  {json.dumps(numbers(m))}")
        trace_on()
        tw("events/btrfs/btrfs_space_reservation/filter", 'type == "space_info:enospc" && bytes == 393216')
        tw("options/stacktrace", "1")
        trace_read(); sh("dmesg -C")
        fd = os.open(f"{m}/img", os.O_WRONLY | os.O_DIRECT)
        ok = bad = 0
        first = None
        for i in range(20000):
            off = (i * 2654435761 % (1 << 16)) * 4096
            try:
                os.pwrite(fd, buf, off); ok += 1
            except OSError as e:
                bad += 1
                if first is None:
                    first = (i, errno.errorcode.get(e.errno), numbers(m))
        os.close(fd)
        tr = trace_read()
        say(f"  direct 4 KiB writes into the set-aside file: ok={ok} refused={bad} first_refused={json.dumps(first)}\n  after: {json.dumps(numbers(m))}")
        say(*tr[:30], sep="\n  ")
        tw("options/stacktrace", "0")
        sh(f"umount -l {m}")
    sh(f"rm -rf {root}")


def who():
    """What an ordinary signed-in person can write on the partition itself,
    and how many pieces a folder's image comes to with everyday writing."""
    ag.load()
    if "c1" not in ag.S["users"]:
        ag.new_space_user("c1")
    ok, _, reply = ag.signin("c1", ag.passwords_of("c1"))
    uid = ag.S["users"]["c1"]["uid"]
    say("sign-in", ok, "uid", uid)
    say("folders a signed-in person can write on a disk file system (find as that uid):")
    say(sh(f"setpriv --reuid={uid} --regid={uid} --init-groups find /var/lib/rouge/homes /var/lib/rouge/machine /var/log/journal /sysroot /var/lib/rouge/area / -xdev -writable \\( -type d -o -type f \\) 2>/dev/null "
           "| xargs -r -d '\\n' findmnt -rno FSTYPE,SOURCE,TARGET -T 2>/dev/null | sort | uniq -c"))
    img = f"{ag.IMAGES}/c1.home"
    images = ag.IMAGES

    def frag(tag):
        os.sync()
        say(f"{tag}: {sh(f'filefrag -v {img} | grep -c unwritten; filefrag -v {img} | wc -l')} (unwritten, lines) fs_meta={json.dumps(numbers(images))}")
    frag("after sign-in")

    def work():
        d = "/home/c1/user/many"
        os.makedirs(d, exist_ok=True)
        for i in range(30000):
            with open(f"{d}/{i}", "wb") as f:
                f.write(os.urandom(8192))
        os.sync()
        for i in range(0, 30000, 2):
            os.unlink(f"{d}/{i}")
        os.sync()
        with open("/home/c1/user/big", "wb") as f:
            for _ in range(1024):
                f.write(os.urandom(1 << 20))
        fd = os.open("/home/c1/user/big", os.O_WRONLY)
        for i in range(20000):
            os.pwrite(fd, os.urandom(4096), (i * 2654435761 % 262144) * 4096)
            if i % 50 == 0:
                os.fsync(fd)
        os.close(fd)
        return 1
    say(ag.as_user("c1", work))
    frag("after 30,000 small files, half removed, 1 GiB and 20,000 rewrites in it")
    ag.signout("c1")


if sys.argv[1] == "full":
    full(int(sys.argv[2]), sys.argv[3] if len(sys.argv) > 3 else "")
else:
    {"mini": mini, "who": who}[sys.argv[1]]()
