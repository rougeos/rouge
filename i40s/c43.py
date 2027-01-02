"""Image 43: c.html (T3006's page of every cursor) opened as image 40's check opened its pages, and cut down."""
import base64
import os
import runpy
import struct
import sys
import time
import zlib

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from common import *  # noqa: E402,F401,F403
from moves import *  # noqa: E402,F401,F403
from evidence43 import watch  # noqa: E402

D.pin = "28792d7962"  # noqa: F821
p = start(D)  # noqa: F821
COSMOS = "com.rougeos.Cosmos"

# c.html exactly as i43/cursors.py made it.
KINDS = ("default pointer text vertical-text move grab grabbing n-resize e-resize s-resize w-resize ne-resize nw-resize se-resize sw-resize "
         "ew-resize ns-resize nesw-resize nwse-resize col-resize row-resize all-scroll not-allowed no-drop crosshair cell copy alias "
         "context-menu help wait progress zoom-in zoom-out none custom").split()
chunk = lambda n, b: struct.pack(">I", len(b)) + n + b + struct.pack(">I", zlib.crc32(n + b))
RED = (b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", 32, 32, 8, 2, 0, 0, 0))
       + chunk(b"IDAT", zlib.compress((b"\0" + bytes((230, 0, 0)) * 32) * 32)) + chunk(b"IEND", b""))
URL = "url(data:image/png;base64," + base64.b64encode(RED).decode() + ") 16 16, auto"


def page(custom=True, cursors=True, kinds=KINDS):
    html = "<!doctype html><meta charset=utf-8><title>cursors</title><body style='margin:0;background:#fff'>"
    for i, k in enumerate(kinds):
        css = URL if k == "custom" else k
        if k == "custom" and not custom:
            css = "auto"
        style = f"cursor:{css}" if cursors else ""
        html += (f"<div style='position:absolute;left:{(i % 6) * 120}px;top:{(i // 6) * 70}px;width:118px;height:68px;"
                 f"border:1px solid #bbb;font:12px sans-serif;{style}'>{k}</div>")
    return html


PAGES = {"c.html": page(), "nocustom.html": page(custom=False), "nocursor.html": page(cursors=False),
         "plainwhite.html": "<!doctype html><meta charset=utf-8><title>plainwhite</title><body style='margin:0;background:#fff'><h1>plain white page</h1>"}

# c.html ten times as image 40's check opens a page; then the three ways my white view differed; then the pointer shapes.
say("pages:", p.sh("python3 -I /run/g7/pages.py"))
p.sh(f"echo {base64.b64encode(page().encode()).decode()} | base64 -d > $XDG_RUNTIME_DIR/i40-pages/c.html && chmod a+r $XDG_RUNTIME_DIR/i40-pages/c.html")
p.sh(f"mkdir -p web && cp $XDG_RUNTIME_DIR/i40-pages/c.html web/c.html")
p.sh("systemd-run --user --quiet --collect --unit=i43-web --working-directory=$HOME/files/web python3 -m http.server 8000 --bind 0.0.0.0")
time.sleep(2)
ip = p.sh("ip -4 -o addr show scope global | awk '{print $4}' | cut -d/ -f1 | head -1").strip()
LOOP, OUTSIDE = "http://127.0.0.1:8767/c.html", f"http://{ip}:8000/c.html"


def fresh(tag, url, typed, marks):
    p.sh(f"flatpak kill {COSMOS} 2>/dev/null; true")
    time.sleep(3)
    since = p.sh("date +%s").strip()
    if typed:
        launch(p, COSMOS, "cosmos")
        p.until("the address field", lambda u: p.node("cosmos-address", "Cosmos"), 60)
        press(p, COSMOS, "cosmos-address")
        p.d.key("ctrl+a")
        p.d.type("http")
        p.d.key("shift+semicolon")
        p.d.type(url.split(":", 1)[1] + "\n")
    else:
        p.sh(f"systemctl --user set-environment KIT_INSPECT=$XDG_RUNTIME_DIR/app/{COSMOS}/inspect.sock")
        p.sh(f"systemd-run --user --quiet --collect --unit=i43-cosmos-{tag} flatpak run --env=COSMOS_START_URL={url} {COSMOS}")
        p.until("cosmos", lambda u: windows(p, COSMOS), 90)
        time.sleep(2)
        p.sh("systemctl --user unset-environment KIT_INSPECT")
    watch(p, OUT, tag, since, marks)  # noqa: F821
    say(tag, "server:", p.sh("journalctl --user -u i43-web -o cat | tail -2", check=False))


CASES = [(f"typed-loop-{n:02d}", LOOP, True, (8,)) for n in range(1, 11)]
CASES += [(f"{name}-{n}", url, typed, (8, 40)) for name, url, typed in
          (("typed-outside", OUTSIDE, True), ("starturl-loop", LOOP, False), ("starturl-outside", OUTSIDE, False)) for n in (1, 2)]
for tag, url, typed, marks in CASES:
    try:
        fresh(tag, url, typed, marks)
    except Exception as error:  # noqa: BLE001
        say(tag, "not done:", repr(error)[:300])

# The pointer shapes, over the page painted the way that works.
fresh("cursors", LOOP, True, (8,))
w = windows(p, COSMOS)[-1]
area = p.node("cosmos-page", "Cosmos")[3]
x0, y0 = w["x"] + area[0], w["y"] + area[1]
say("page at", x0, y0, area)
for i, k in enumerate(KINDS):
    x, y = int(x0 + (i % 6) * 120 + 60), int(y0 + (i // 6) * 70 + 45)
    p.d.events([p.d.pointer(x - 3, y)], 0.15)
    p.d.events([p.d.pointer(x, y)], 0.15)
    time.sleep(1.2)
    p.shot(f"cur-{i:02d}-{k}")
    say("cursor", i, k, "at", x, y)
p.d.events([p.d.pointer(w["x"] + w["width"] - 200, w["y"] + 14)], 0.2)
time.sleep(1.2)
p.shot("cur-left-to-bar")
summary()
