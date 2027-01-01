"""Image 43: T3006, every CSS cursor over a web page in Cosmos."""
import base64
import os
import sys
import time

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from h import *  # noqa: E402,F401,F403

d = D  # noqa: F821
p = boot(d)
COSMOS = "com.rougeos.Cosmos"
KINDS = ("default pointer text vertical-text move grab grabbing n-resize e-resize s-resize w-resize ne-resize nw-resize se-resize sw-resize "
         "ew-resize ns-resize nesw-resize nwse-resize col-resize row-resize all-scroll not-allowed no-drop crosshair cell copy alias "
         "context-menu help wait progress zoom-in zoom-out none custom").split()
W, H, COLS = 120, 70, 6
HTML = "<!doctype html><meta charset=utf-8><title>cursors</title><body style='margin:0;background:#fff'>"
# A 32x32 red square with its hotspot in the middle, as the page's own picture.
for i, k in enumerate(KINDS):
    css = k
    if k == "custom":
        css = "url(/red.png) 16 16, auto"
    HTML += (f"<div style='position:absolute;left:{(i % COLS) * W}px;top:{(i // COLS) * H}px;width:{W - 2}px;height:{H - 2}px;"
             f"border:1px solid #bbb;font:12px sans-serif;cursor:{css}'>{k}</div>")
import struct, zlib  # noqa: E402
part_ = lambda n, b: struct.pack(">I", len(b)) + n + b + struct.pack(">I", zlib.crc32(n + b))
RED = (b"\x89PNG\r\n\x1a\n" + part_(b"IHDR", struct.pack(">IIBBBBB", 32, 32, 8, 2, 0, 0, 0))
       + part_(b"IDAT", zlib.compress((b"\0" + bytes((230, 0, 0)) * 32) * 32)) + part_(b"IEND", b""))
HTML = HTML.replace("url(/red.png)", "url(data:image/png;base64," + base64.b64encode(RED).decode() + ")")
p.sh("mkdir -p web && echo " + base64.b64encode(HTML.encode()).decode() + " | base64 -d > web/c.html")
p.sh("systemd-run --user --quiet --collect --unit=i43-web --working-directory=$HOME/files/web python3 -m http.server 8000 --bind 0.0.0.0")
time.sleep(2)
ip = p.sh("ip -4 -o addr show scope global | awk '{print $4}' | cut -d/ -f1 | head -1").strip()
say("page served at", ip, p.sh(f"curl -s -o /dev/null -w '%{{http_code}}' http://{ip}:8000/c.html; true", check=False))
p.sh(f"systemd-run --user --quiet --collect --unit=i43-cosmos flatpak run --env=COSMOS_START_URL=http://{ip}:8000/c.html " + COSMOS)
p.until("cosmos", lambda u: wins(p, COSMOS, read=False), 90)
time.sleep(12)
p.ui()
w = wins(p, COSMOS)[-1]
p.shot("cosmos-open")
say("server log:", p.sh("journalctl --user -u i43-web -o cat | tail -5", check=False))
say("window", w, "tree", [(n[0], n[1], n[2], n[3]) for n in p.nodes("Cosmos") if n[0]][:30])
# The page's own place in the window: below the browser's toolbar; set by I43_TOP if the picture shows otherwise.
toolbar = next((n for n in p.nodes("Cosmos") if str(n[0]).endswith("-toolbar")), None)
top = (toolbar[3][1] + toolbar[3][3]) if toolbar else 44
say("page top taken as", top)
x0, y0 = w["x"], w["y"] + top
for i, k in enumerate(KINDS):
    if (i % COLS) * W + 60 > w["width"] or (i // COLS) * H + 40 > w["height"] - top:
        say("outside the window:", k)
        continue
    x, y = x0 + (i % COLS) * W + 60, y0 + (i // COLS) * H + 45
    d.events([d.pointer(x - 3, y)], 0.15)
    d.events([d.pointer(x, y)], 0.15)
    time.sleep(1.2)
    p.shot(f"cur-{i:02d}-{k}")
    say("cursor", i, k, "at", x, y)
# Out to the window's bar and back: no stale shape.
d.events([d.pointer(x0 + 60, y0 + 45 + 0)], 0.2)
d.events([d.pointer(x0 + W + 60, y0 + 45)], 0.2)
time.sleep(0.5)
d.events([d.pointer(w["x"] + w["width"] - 200, w["y"] + 14)], 0.2)
time.sleep(1.2)
p.shot("cur-left-to-bar")
say("left to the bar at", w["x"] + w["width"] - 200, w["y"] + 14)
d.events([d.pointer(x0 + 2 * W + 60, y0 + 45)], 0.2)
time.sleep(1.2)
p.shot("cur-back-on-text")
summary()
