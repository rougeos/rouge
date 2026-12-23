# What it costs to count the bytes of a copy that reached the disk, and whether such a count is true
# (copy-count.sh). A copy written plainly and flushed at its end, against one that starts the writing
# of each step and waits for the step before it. The device's own statistics judge the count: of data
# that cannot be compressed, no more may be counted than the device has written since the copy began.
#
#   copy-count.py NAME FOLDER DEVICE random|text MIB SECONDS     # the source is made in memory
import ctypes, os, statistics, sys, time

libc = ctypes.CDLL(None, use_errno=True)
WAIT_BEFORE, WRITE, WAIT_AFTER = 1, 2, 4
MIB = 1 << 20
name, folder, device, kind, size, seconds = sys.argv[1], sys.argv[2], sys.argv[3], sys.argv[4], int(sys.argv[5]) * MIB, float(sys.argv[6])
target = os.path.join(folder, "copy")
ways = [0, 4 * MIB, 16 * MIB]
place = os.open(folder, os.O_RDONLY | os.O_DIRECTORY)


def sync(fd, at, n, flags):
    if libc.sync_file_range(fd, ctypes.c_int64(at), ctypes.c_int64(n), flags) != 0:
        raise OSError(ctypes.get_errno(), "sync_file_range")


def written():
    # The seventh number: sectors of 512 bytes whose writing has ended.
    with open(f"/sys/block/{device}/stat") as f:
        return int(f.read().split()[6]) * 512


def copy(source, step):
    """How long it took, its last flush, the longest time the count stood still, and by how much the
    count was ahead of the device at most."""
    before, ahead, still = written(), 0, 0.0
    out = os.open(target, os.O_WRONLY | os.O_CREAT | os.O_EXCL)
    start = last = time.perf_counter()

    def count(n):
        nonlocal ahead, still, last
        now = time.perf_counter()
        still, last = max(still, now - last), now
        ahead = max(ahead, n - (written() - before))

    for at in range(0, size, MIB):
        os.write(out, source[at:at + MIB])
        end = at + MIB
        if not step:
            count(end)
        elif end % step == 0:
            sync(out, end - step, step, WRITE)
            if end > step:
                sync(out, end - 2 * step, step, WAIT_BEFORE | WRITE | WAIT_AFTER)
                count(end - step)
    flush = time.perf_counter()
    os.fsync(out)
    done = time.perf_counter()
    os.close(out)
    os.unlink(target)
    libc.syncfs(place)
    return done - start, done - flush, max(still, flush - last), ahead


if kind == "random":
    source = memoryview(os.urandom(size))
else:
    line = b"".join(b"%08x the quick brown fox %d\n" % (i * 2654435761 % 2**32, i) for i in range(MIB // 16))
    source = memoryview((line * (size // len(line) + 1))[:size])
seen = {w: [] for w in ways}
begun, rounds = time.perf_counter(), 0
while rounds < 3 or time.perf_counter() - begun < seconds:
    for w in ways[rounds % 3:] + ways[:rounds % 3]:
        seen[w].append(copy(source, w))
    rounds += 1
plain = statistics.median(t for t, *_ in seen[0])
print(f"COUNT {name}: {size // MIB} MiB of {kind} data, {rounds} rounds, in {time.perf_counter() - begun:.0f} s")
for w in ways:
    took, flush, still, ahead = ([r[i] for r in seen[w]] for i in range(4))
    m = statistics.median(took)
    cost = statistics.median(a[0] / b[0] - 1 for a, b in zip(seen[w], seen[0]))
    print(f"COUNT {name}: {'plain' if not w else f'steps of {w // MIB} MiB':>15}: {m * 1000:6.0f} ms ({min(took) * 1000:.0f} to {max(took) * 1000:.0f}), "
          f"{(m / plain - 1) * 100:+.0f}% (by rounds {cost * 100:+.0f}%), last flush {statistics.median(flush) * 1000:.0f} ms ({statistics.median(flush) / m * 100:.0f}%), "
          f"count still for {statistics.median(still) * 1000:.0f} ms, ahead of the device by {max(ahead) / MIB:.1f} MiB at most")
