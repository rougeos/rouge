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

# The pages of image 40's check, served its way, and these beside them from the same folder.
say("pages:", p.sh("python3 -I /run/g7/pages.py"))
for name, html in PAGES.items():
    p.sh(f"echo {base64.b64encode(html.encode()).decode()} | base64 -d > $XDG_RUNTIME_DIR/i40-pages/{name} && chmod a+r $XDG_RUNTIME_DIR/i40-pages/{name}")


def fresh(tag, name, marks):
    p.sh(f"flatpak kill {COSMOS} 2>/dev/null; true")
    time.sleep(3)
    since = p.sh("date +%s").strip()
    launch(p, COSMOS, "cosmos")
    p.until("the address field", lambda u: p.node("cosmos-address", "Cosmos"), 60)
    press(p, COSMOS, "cosmos-address")
    p.d.key("ctrl+a")
    p.d.type("http")
    p.d.key("shift+semicolon")
    p.d.type(f"//127.0.0.1:8767/{name}\n")
    watch(p, OUT, tag, since, marks)  # noqa: F821


for tag, name, marks in (("c-start1", "c.html", (5, 20, 60)), ("first", "first.html", (5, 20)), ("c-start2", "c.html", (5, 20, 60)),
                         ("nocustom", "nocustom.html", (5, 20)), ("nocursor", "nocursor.html", (5, 20)),
                         ("plainwhite", "plainwhite.html", (5, 20)), ("c-start3", "c.html", (5, 20))):
    try:
        fresh(tag, name, marks)
    except Exception as error:  # noqa: BLE001
        say(tag, "not done:", repr(error)[:300])
summary()
