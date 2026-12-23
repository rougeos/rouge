# What it costs to count the bytes of a copy that reached the disk, and whether such a count is true
# (copy-count.sh). A copy written plainly and flushed at its end, against one that starts the writing
# of each step, waits for the step before it, a mebibyte at a time, and counts what it waited for. The
# device's own statistics judge the count: the part of the file that is counted may not be larger than
# the part the device has written by then of all it writes for the copy. The data is alike from its
# beginning to its end, so this holds for data that the file system compresses too.
#
#   copy-count.py NAME FOLDER DEVICE random|text MIB SECONDS     # the source is made in memory
import ctypes, os, statistics, sys, time

libc = ctypes.CDLL(None, use_errno=True)
WAIT_BEFORE, WRITE, WAIT_AFTER = 1, 2, 4
MIB = 1 << 20
name, folder, device, kind, size, seconds = sys.argv[1], sys.argv[2], sys.argv[3], sys.argv[4], int(sys.argv[5]) * MIB, float(sys.argv[6])
target = os.path.join(folder, "copy")
ways = [0, 4 * MIB, 8 * MIB, 16 * MIB]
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
    before, counts, still = written(), [], 0.0
    out = os.open(target, os.O_WRONLY | os.O_CREAT | os.O_EXCL)
    start = last = time.perf_counter()

    def count(n):
        nonlocal still, last
        now = time.perf_counter()
        still, last = max(still, now - last), now
        counts.append((n, written() - before))

    def wait(begin, end):
        for at in range(begin, end, MIB):
            sync(out, at, MIB, WAIT_BEFORE | WRITE | WAIT_AFTER)
            count(at + MIB)

    for at in range(0, size, MIB):
        os.write(out, source[at:at + MIB])
        end = at + MIB
        if not step:
            count(end)
        elif end % step == 0:
            sync(out, end - step, step, WRITE)
            if end > step:
                wait(end - 2 * step, end - step)
    if step:
        wait(size - step, size)
    flush = time.perf_counter()
    os.fsync(out)
    done = time.perf_counter()
    everything = written() - before
    ahead = max(n / size - w / everything for n, w in counts)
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
    for w in ways[rounds % 4:] + ways[:rounds % 4]:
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
          f"count still for {statistics.median(still) * 1000:.0f} ms, ahead of the device by {max(ahead) * 100:.1f}% of the file at most")
