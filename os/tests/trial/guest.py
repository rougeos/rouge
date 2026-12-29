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


def say(*a):
    print(*a, flush=True)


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
    for name, fn in (("resm", "btrfs_delalloc_reserve_metadata"), ("dio", "btrfs_dio_write"), ("buf", "btrfs_buffered_write"),
                     ("nocow", "can_nocow_extent")):
        if name == "nocow":
            ok = tw("kprobe_events", f"r:t2657/{name} {fn} ret=$retval:s32")
            f = "ret != 1"
        else:
            ok = tw("kprobe_events", f"r:t2657/{name} {fn} ret=$retval:{'s32' if name == 'resm' else 's64'}")
            f = "ret < 0"
        if ok:
            tw(f"events/t2657/{name}/filter", f)
            if name == "resm":
                tw(f"events/t2657/{name}/trigger", "stacktrace:3")
            tw(f"events/t2657/{name}/enable", "1")
    say("loop dio:", {p: open(p).read().strip() for p in glob.glob("/sys/block/loop*/loop/dio")})


def trace_read():
    try:
        lines = [l for l in open(f"{T}/trace").read().splitlines() if not l.startswith("#")]
        open(f"{T}/trace", "w").close()
        return lines
    except OSError as e:
        return [str(e)]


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
        ag.fill(fillp)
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
            f"ro={w.get('read_only')} meta_files={meta['files']} refusals={len([l for l in tr if ' resm:' in l])} "
            f"meta_free_low={s.low and s.low['meta_free']} secs={time.time() - t:.0f}")
        if fail or i == 0:
            bad += fail
            for k, v in (("before-fill", before), ("after-fill", filled), ("after-meta", metafull), ("lowest", (s.low, None)), ("after-write", after)):
                say(f"  {k}: {json.dumps(v[0])} unallocated={v[1]}")
            say("  trace:", *tr[:40], sep="\n  ")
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
        sh(f"umount {root}/mnt; rm -f {root}/outer; truncate -s 3G {root}/outer && mkfs.btrfs -q -f {root}/outer && mount -o loop,enospc_debug {root}/outer {root}/mnt")
        m = f"{root}/mnt"
        sh(f"touch {m}/img && chattr +C {m}/img && fallocate -l 1G {m}/img")
        if case == "written":
            sh(f"dd if=/dev/urandom of={m}/img bs=1M count=1024 conv=notrunc,fsync")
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
        trace_on(); trace_read(); sh("dmesg -C")
        fd = os.open(f"{m}/img", os.O_WRONLY | os.O_DIRECT)
        ok = bad = 0
        first = None
        for i in range(20000):
            off = (i * 2654435761 % (1 << 18)) * 4096
            try:
                os.pwrite(fd, buf, off); ok += 1
            except OSError as e:
                bad += 1
                if first is None:
                    first = (i, errno.errorcode.get(e.errno), numbers(m))
        os.close(fd)
        tr = trace_read()
        say(f"  direct 4 KiB writes into the set-aside file: ok={ok} refused={bad} first_refused={json.dumps(first)}\n  after: {json.dumps(numbers(m))}")
        say(*tr[:14], sep="\n  ")
        say(klog(30))
    sh(f"umount {root}/mnt; rm -rf {root}")


def who():
    sh("useradd -M t2657 2>/dev/null")
    say(sh(f"findmnt -T {ag.IMAGES}; findmnt -t btrfs,tmpfs -o TARGET,SOURCE,FSTYPE,OPTIONS"))
    say("writable by an ordinary user on a disk file system:")
    say(sh("for d in $(find / -xdev -type d -perm -0002 2>/dev/null; find /var /run /etc /sysroot /usr/local /opt /srv -type d -perm -0002 2>/dev/null) ; do findmnt -no FSTYPE -T $d | grep -q btrfs && echo \"$d $(stat -c '%a %U' $d)\"; done | sort -u"))


if sys.argv[1] == "full":
    full(int(sys.argv[2]), sys.argv[3] if len(sys.argv) > 3 else "")
else:
    {"mini": mini, "who": who}[sys.argv[1]]()
