# Trial only (T1482): what a program in a folder is told of its writes, and what the outer cache
# holds, with the folder's loop device as it is and with direct I/O. Run by the root test
# `measure_t1482`, signed in. Prints lines "R <json>".
import ctypes, json, os, subprocess, sys, threading, time

libc = ctypes.CDLL(None, use_errno=True)
libc.mmap.restype = ctypes.c_void_p
libc.mmap.argtypes = [ctypes.c_void_p, ctypes.c_size_t, ctypes.c_int, ctypes.c_int, ctypes.c_int, ctypes.c_long]
libc.mincore.argtypes = [ctypes.c_void_p, ctypes.c_size_t, ctypes.c_void_p]
libc.munmap.argtypes = [ctypes.c_void_p, ctypes.c_size_t]
libc.sync_file_range.argtypes = [ctypes.c_int, ctypes.c_int64, ctypes.c_int64, ctypes.c_uint]
KIND, FOLDER, LOOP, DISK, IMAGE = sys.argv[1:6]
MIB = 1 << 20
CHUNK = 8 * MIB
BLOCK = os.urandom(CHUNK)
SMALL = 16384
BIG, SMALLS = {"held": (128 * MIB, 1200), "free": (1536 * MIB, 6000)}[KIND]
REPS = 5


def sfr(fd, at, n, flags=7):
    if libc.sync_file_range(fd, at, n, flags):
        raise OSError(ctypes.get_errno(), "sync_file_range")


def syncfs():
    fd = os.open(FOLDER, os.O_RDONLY)
    if libc.syncfs(fd):
        raise OSError(ctypes.get_errno(), "syncfs")
    os.close(fd)


def on_disk():
    return int(open(f"/sys/block/{DISK}/stat").read().split()[6]) * 512


def resident():
    """Bytes of the image that are in the outer cache (mincore)."""
    with open(IMAGE, "rb") as f:
        size = os.fstat(f.fileno()).st_size
        # A private mapping, never read or written: only asked about.
        at = libc.mmap(None, size, 1, 2, f.fileno(), 0)
        assert at != ctypes.c_void_p(-1).value, "mmap"
        vec = (ctypes.c_ubyte * ((size + 4095) // 4096))()
        assert not libc.mincore(at, size, vec), "mincore"
        libc.munmap(at, size)
    return (len(vec) - bytes(vec).count(0)) * 4096


def dirty():
    m = dict(l.split(":", 1) for l in open("/proc/meminfo"))
    return (int(m["Dirty"].split()[0]) + int(m["Writeback"].split()[0])) * 1024


class Peak:
    """The most the outer cache of the image and the machine's waiting pages were, sampled."""

    def __enter__(self):
        self.image = self.waiting = 0
        self.stop = threading.Event()
        self.t = threading.Thread(target=self.run)
        self.t.start()
        return self

    def run(self):
        while True:
            self.image = max(self.image, resident())
            self.waiting = max(self.waiting, dirty())
            if self.stop.wait(0.25):
                return

    def __exit__(self, *_):
        self.stop.set()
        self.t.join()


def drop():
    syncfs()
    subprocess.run(["sync"], check=True)
    open("/proc/sys/vm/drop_caches", "w").write("3")


def large(name, size):
    fd = os.open(f"{FOLDER}/{name}", os.O_WRONLY | os.O_CREAT | os.O_TRUNC, 0o600)
    at = 0
    while at < size:
        n = os.write(fd, BLOCK[: min(CHUNK, size - at)])
        sfr(fd, at, n)
        at += n
    os.close(fd)


def small(prefix, count):
    for i in range(count):
        fd = os.open(f"{FOLDER}/{prefix}.{i}", os.O_WRONLY | os.O_CREAT | os.O_TRUNC, 0o600)
        os.write(fd, BLOCK[i % 500 * 512 : i % 500 * 512 + SMALL])
        sfr(fd, 0, SMALL)
        os.close(fd)


def read(paths):
    for p in paths:
        with open(p, "rb", buffering=0) as f:
            while f.read(CHUNK):
                pass


def together(jobs):
    ts = [threading.Thread(target=f, args=a) for f, a in jobs]
    for t in ts:
        t.start()
    for t in ts:
        t.join()


def emit(**kw):
    print("R " + json.dumps(kw), flush=True)


def write_case(mode, rep, case, jobs, size):
    drop()
    d0, t0 = on_disk(), time.monotonic()
    with Peak() as p:
        together(jobs)
        told = time.monotonic() - t0
        at_told = on_disk() - d0
        syncfs()
        durable = time.monotonic() - t0
    emit(mode=mode, rep=rep, case=case, told_s=told, durable_s=durable, size=size, on_disk_at_told=at_told,
         on_disk=on_disk() - d0, peak_image=p.image, peak_waiting=p.waiting, image_after=resident())


def read_case(mode, rep, case, jobs, size):
    drop()
    before = resident()
    t0 = time.monotonic()
    together(jobs)
    emit(mode=mode, rep=rep, case=case, read_s=time.monotonic() - t0, size=size,
         image_before=before, image_after=resident())


def fsyncs(mode, rep):
    drop()
    fd = os.open(f"{FOLDER}/log", os.O_WRONLY | os.O_CREAT | os.O_TRUNC, 0o600)
    ts = []
    for _ in range(100):
        t0 = time.monotonic()
        os.write(fd, BLOCK[:4096])
        os.fdatasync(fd)
        ts.append(time.monotonic() - t0)
    os.close(fd)
    ts.sort()
    emit(mode=mode, rep=rep, case="fsync", median_ms=ts[50] * 1000, p90_ms=ts[90] * 1000)


def set_mode(mode):
    subprocess.run(["losetup", f"--direct-io={mode}", LOOP], check=True)
    got = subprocess.run(["losetup", "-n", "-O", "DIO,LOG-SEC", LOOP], capture_output=True, text=True).stdout.split()
    assert got[0] == ("1" if mode == "on" else "0"), got
    return got


for rep in range(REPS):
    for mode in ["off", "on"] if rep % 2 == 0 else ["on", "off"]:
        emit(mode=mode, rep=rep, case="loop", dio_logsec=set_mode(mode))
        write_case(mode, rep, "large1", [(large, ("big", BIG))], BIG)
        read_case(mode, rep, "read-large1", [(read, ([f"{FOLDER}/big"],))], BIG)
        os.unlink(f"{FOLDER}/big")
        write_case(mode, rep, "large4", [(large, (f"big{i}", BIG // 4)) for i in range(4)], BIG)
        read_case(mode, rep, "read-large4", [(read, ([f"{FOLDER}/big{i}"],)) for i in range(4)], BIG)
        for i in range(4):
            os.unlink(f"{FOLDER}/big{i}")
        for n, name in ((1, "small1"), (4, "small4")):
            write_case(mode, rep, name, [(small, (f"{name}-{i}", SMALLS // n)) for i in range(n)], SMALLS * SMALL)
            paths = [[f"{FOLDER}/{name}-{i}.{j}" for j in range(SMALLS // n)] for i in range(n)]
            read_case(mode, rep, f"read-{name}", [(read, (p,)) for p in paths], SMALLS * SMALL)
            for p in paths:
                for f in p:
                    os.unlink(f)
        fsyncs(mode, rep)
        os.unlink(f"{FOLDER}/log")
