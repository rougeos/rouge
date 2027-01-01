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
    print(tag, "first picture after seconds", shown, flush=True)
    return shown


def run():
    p.open_files()
    for tag, spoil, mend in (
        ("read-only", f"chmod 400 {CACHE}", f"chmod 644 {CACHE}"),
        ("not a database", f"head -c 5000 /dev/urandom > {CACHE}", f"rm -f {CACHE}"),
        ("a folder in its place", f"rm -f {CACHE}; mkdir {CACHE}", f"rmdir {CACHE}"),
    ):
        p.close_all()
        d.sh("systemctl --user stop app-com.rougeos.Files.service; true"); time.sleep(3)
        if tag == "read-only":
            p.open_files(); p.close_all()
            d.sh("systemctl --user stop app-com.rougeos.Files.service; true"); time.sleep(3)
            d.sh(f"ls -l {APPFOLDER}/cache; true")
        d.sh(spoil + "; true")
        shown = first_picture(tag.split()[0] + tag[-3:])
        verdict(f"store {tag}: the folder still lists and shows its picture", shown is not None and shown < 10, seconds=shown)
        d.sh("systemctl --user stop app-com.rougeos.Files.service; true"); time.sleep(3)
        d.sh(mend + "; true")


step(p, "spoilt", run)
summary()
