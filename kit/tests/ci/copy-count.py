# What it costs to count the bytes of a copy that reached the disk, and whether such a count is true
# (copy-count.sh). A copy written plainly and flushed at its end, against one that starts the writing
# of each step, waits for the step before it, a mebibyte at a time, and counts what it waited for. The
# device's own statistics judge the count: the part of the file that is counted may not be larger than
# the part the device has written by then of all it writes for the copy. The data is alike from its
# beginning to its end, so this holds for data that the file system compresses too.
#
# A step is 16 MiB, or follows the disk (T914): what it writes in AIM seconds, 1 to 16 MiB, by the
# slower of two speeds, the last step's and the whole copy's. The last step's alone is too high where a
# disk ends newer writes first: the count catches up, and the next step comes out too large.
#
#   copy-count.py NAME FOLDER DEVICE random|text MIB SECONDS     # the source is made in memory
import ctypes, json, os, statistics, sys, time

libc = ctypes.CDLL(None, use_errno=True)
WAIT_BEFORE, WRITE, WAIT_AFTER = 1, 2, 4
MIB = 1 << 20
name, folder, device, kind, size, seconds = sys.argv[1], sys.argv[2], sys.argv[3], sys.argv[4], int(sys.argv[5]) * MIB, float(sys.argv[6])
target = os.path.join(folder, "copy")
AIM, FOLLOW, MOST = 0.2, -1, 16 * MIB
ways = [0, MOST, FOLLOW]
place = os.open(folder, os.O_RDONLY | os.O_DIRECTORY)


def sync(fd, at, n, flags):
    if libc.sync_file_range(fd, ctypes.c_int64(at), ctypes.c_int64(n), flags) != 0:
        raise OSError(ctypes.get_errno(), "sync_file_range")


def written():
    # The seventh number: sectors of 512 bytes whose writing has ended.
    with open(f"/sys/block/{device}/stat") as f:
        return int(f.read().split()[6]) * 512


def copy(source, step):
    """How long it took, its last flush, the longest time the count stood still, by how much the count
    was ahead of the device at most, and when each count came."""
    before, counts, still, series = written(), [], 0.0, []
    out = os.open(target, os.O_WRONLY | os.O_CREAT | os.O_EXCL)
    start = last = time.perf_counter()

    def count(n):
        nonlocal still, last
        now = time.perf_counter()
        still, last = max(still, now - last), now
        counts.append((n, written() - before))
        series.append((round((now - start) * 1000), n // MIB, round(counts[-1][1] / MIB)))

    def wait(begin, end):
        for at in range(begin, end, MIB):
            sync(out, at, MIB, WAIT_BEFORE | WRITE | WAIT_AFTER)
            count(at + MIB)

    # Up to where the system was told to write, up to where that is counted, and since when.
    now_step = MIB if step == FOLLOW else step
    told, done, since = 0, 0, start
    for at in range(0, size, MIB):
        os.write(out, source[at:at + MIB])
        end = at + MIB
        if not step:
            count(end)
        elif end - told >= now_step:
            sync(out, told, end - told, WRITE)
            if told > done:
                wait(done, told)
                now = time.perf_counter()
                if step == FOLLOW:
                    speed = min((told - done) / (now - since), told / (now - start))
                    now_step = int(min(max(speed * AIM, MIB), MOST))
                done, since = told, now
            else:
                since = time.perf_counter()
            told = end
    if step:
        if size > told:
            sync(out, told, size - told, WRITE)
        wait(done, size)
    flush = time.perf_counter()
    os.fsync(out)
    finished = time.perf_counter()
    everything = written() - before
    ahead = max(n / size - w / everything for n, w in counts)
    os.close(out)
    os.unlink(target)
    libc.syncfs(place)
    return finished - start, finished - flush, max(still, flush - last), ahead, series


if kind == "random":
    source = memoryview(os.urandom(size))
else:
    line = b"".join(b"%08x the quick brown fox %d\n" % (i * 2654435761 % 2**32, i) for i in range(MIB // 16))
    source = memoryview((line * (size // len(line) + 1))[:size])
seen = {w: [] for w in ways}
begun, rounds = time.perf_counter(), 0
while rounds < 2 or time.perf_counter() - begun < seconds:
    for w in ways[rounds % 3:] + ways[:rounds % 3]:
        seen[w].append(copy(source, w))
    rounds += 1
plain = statistics.median(t for t, *_ in seen[0])
print(f"COUNT {name}: {size // MIB} MiB of {kind} data, {rounds} rounds, in {time.perf_counter() - begun:.0f} s")
for w in ways:
    took, flush, still, ahead = ([r[i] for r in seen[w]] for i in range(4))
    m = statistics.median(took)
    cost = statistics.median(a[0] / b[0] - 1 for a, b in zip(seen[w], seen[0]))
    print(f"COUNT {name}: {'plain' if not w else 'steps by speed' if w == FOLLOW else f'steps of {w // MIB} MiB':>15}: {m * 1000:6.0f} ms ({min(took) * 1000:.0f} to {max(took) * 1000:.0f}), "
          f"{(m / plain - 1) * 100:+.0f}% (by rounds {cost * 100:+.0f}%), last flush {statistics.median(flush) * 1000:.0f} ms ({statistics.median(flush) / m * 100:.0f}%), "
          f"count still for {statistics.median(still) * 1000:.0f} ms, ahead of the device by {max(ahead) * 100:.1f}% of the file at most")
    if w and "MB/s" in name:
        # Milliseconds since the copy began, the MiB counted then, and what the disk had written: the last round.
        print(f"SERIES {name}, {'steps by speed' if w == FOLLOW else 'steps of 16 MiB'}: {json.dumps(seen[w][-1][4], separators=(',', ':'))}")
