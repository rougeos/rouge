"""T1735 on image 40: List thumbnails kept across restart and sign-out; the 100 MB budget and what goes first."""
import json
import os
import sys
import time

sys.path.insert(0, os.path.join(os.getcwd(), "i40") if os.path.isdir("i40") else os.path.dirname(os.path.abspath(__file__)))
from sweep import *  # noqa: E402,F401,F403

d = D  # noqa: F821
p = begin(d, OUT)  # noqa: F821
d.sh(r"""set -e; mkdir -p Documents/Pics Documents/More
python3 - <<'PY'
import struct, zlib
def png(path, w, h, rows):
    part = lambda n, x: struct.pack(">I", len(x)) + n + x + struct.pack(">I", zlib.crc32(n + x))
    open(path, "wb").write(b"\x89PNG\r\n\x1a\n" + part(b"IHDR", struct.pack(">IIBBBBB", w, h, 8, 2, 0, 0, 0)) + part(b"IDAT", zlib.compress(rows, 1)) + part(b"IEND", b""))
png("Documents/Pics/a-first.png", 6000, 4000, (b"\0" + bytes((255, 0, 255)) * 6000) * 4000)
for i in range(1, 12):
    png("Documents/Pics/b%02d.png" % i, 3000, 2000, (b"\0" + bytes((i * 20, 90, 200 - i * 10)) * 3000) * 2000)
for i in range(40):
    png("Documents/More/m%02d.png" % i, 400, 300, (b"\0" + bytes((i * 6, 200, 40)) * 400) * 300)
PY
""")
CACHE = APPFOLDER + "/cache/thumbnails.sqlite"


def query(sql):
    return d.sh(f"cp {CACHE} /tmp/t.db && python3 -c \"import sqlite3; c=sqlite3.connect('/tmp/t.db'); print({sql})\"; rm -f /tmp/t.db").strip()


def cache():
    return query("c.execute('select count(*), max(rowid), coalesce(sum(length(rgba)),0), min(width), max(width) from pictures').fetchone()")


def first_picture(tag):
    """From the double press on Pics to its row, and to the first picture's colour."""
    p.close_all(); p.open_files(); p.sidebar_to("Documents")
    tap(p, "files-toolbar-view-list"); time.sleep(1)
    base = pixels(p, f"{tag}-before", (255, 0, 255))
    win = p.win(); n = p.row(win, "Pics")
    at = p.centre(win, n, 60)
    t0 = time.monotonic()
    p.d.click(*at, count=2)
    listed = shown = None
    while time.monotonic() - t0 < 40:
        if pixels(p, f"{tag}-now", (255, 0, 255)) > base + 15:
            shown = round(time.monotonic() - t0, 2)
            break
    d.shot(f"{tag}-shown")
    time.sleep(4)
    print(tag, "first picture after seconds", shown, "cache", cache(), flush=True)
    return shown


def run():
    p.open_files()
    d.sh(f"ls -l {APPFOLDER}/cache 2>&1; true")
    cold = first_picture("cold")
    c1 = cache()
    verdict("List thumbnails are kept in Files' own cache", c1.startswith("(12,"), cache=c1, ls=d.sh(f"ls -l {APPFOLDER}/cache; true"))
    d.sh("systemctl --user stop app-com.rougeos.Files.service; true"); time.sleep(3)
    d.call("root", "sync; echo 3 > /proc/sys/vm/drop_caches")
    warm = first_picture("warm")
    c2 = cache()
    verdict("a new Files reuses them: no picture is saved again", c2 == c1, before=c1, after=c2, seconds={"cold": cold, "warm": warm})
    p.close_all()
    sign_out_and_in(p, "thumbs")
    after_in = first_picture("signed-in")
    c3 = cache()
    verdict("after sign-out and sign-in the same pictures are used: none saved again", c3 == c1, before=c1, after=c3, seconds=after_in)
    # The budget: fill the store to just under it with old rows of our own, then look at new pictures.
    p.close_all()
    d.sh("systemctl --user stop app-com.rougeos.Files.service; true"); time.sleep(3)
    d.sh(f"""python3 - <<'PY'
import sqlite3
c = sqlite3.connect('{CACHE}')
i = 0
pages = lambda: c.execute('pragma page_count').fetchone()[0]
for size, upto in ((20000, 97200), (3000, 97550), (1000, 97650)):
    while pages() < upto:
        i += 1
        c.execute('insert into pictures values (?,?,?,?,?,?)', (b'filler%06d' % i, 1, 1, bytes(size), b'x', i))
c.commit(); print('filler', i, c.execute('pragma page_count').fetchone()[0]); c.close()
PY""")
    size0 = d.sh(f"stat -c %s {CACHE}").strip()
    f0 = query("c.execute('select count(*), min(recent), max(recent) from pictures where length(digest)=1').fetchone()")
    print("filled", size0, f0, cache(), flush=True)
    p.open_files(); p.sidebar_to("Documents")
    p.pick(p.win(), "More", count=2); time.sleep(4)
    for _ in range(6):
        p.wheel(p.win(), 8); time.sleep(2)
    d.shot("more-scrolled")
    size1 = d.sh(f"stat -c %s {CACHE}").strip()
    f1 = query("c.execute('select count(*), min(recent), max(recent) from pictures where length(digest)=1').fetchone()")
    real = query("c.execute('select count(*) from pictures where length(digest)>1').fetchone()")
    left, low, high = eval(f1)
    n0 = eval(f0)[0]
    print("after", size1, f1, "real", real, flush=True)
    verdict("the store stays within 100 MB", int(size1) <= 100_000_000, before=size0, after=size1)
    verdict("new pictures push out the longest unused, and only those", left < n0 and low == n0 - left + 1 and high == n0 and eval(real)[0] > 12, before=f0, after=f1, real=real)


step(p, "thumbnails", run)
summary()
