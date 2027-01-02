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

# T3006: a page's own pointer picture, which c.html's one look showed as the arrow. Two cells of it, the
# picture inside the page and the same picture as a file of the server, each come to from several sides, with moves.
say("pages:", p.sh("python3 -I /run/g7/pages.py"))
put = lambda name, data: p.sh(f"echo {base64.b64encode(data).decode()} | base64 -d > $XDG_RUNTIME_DIR/i40-pages/{name} && chmod a+r $XDG_RUNTIME_DIR/i40-pages/{name}")
cell = lambda left, label, css: (f"<div style='position:absolute;left:{left}px;top:200px;width:200px;height:150px;"
                                 f"border:1px solid #bbb;font:12px sans-serif;cursor:{css}'>{label}</div>")
put("red.png", RED)
put("u.html", ("<!doctype html><meta charset=utf-8><title>own</title><body style='margin:0;background:#fff'>"
               + cell(100, "inside", URL) + cell(500, "file", "url(red.png) 16 16, auto") + cell(750, "plain text", "text")).encode())
# The framed window has a rim drawn over all of it (`kit-rim`); a window that fills the screen has none.
launch(p, COSMOS, "cosmos")
p.until("the address field", lambda u: p.node("cosmos-address", "Cosmos"), 60)
press(p, COSMOS, "cosmos-address")
p.d.key("ctrl+a")
p.d.type("http")
p.d.key("shift+semicolon")
p.d.type("//127.0.0.1:8767/u.html\n")
time.sleep(8)


def look(tag):
    p.ui()
    w = windows(p, COSMOS)[-1]
    area = p.node("cosmos-page", "Cosmos")[3]
    x0, y0 = w["x"] + area[0], w["y"] + area[1]
    say(tag, "window", [w["x"], w["y"], w["width"], w["height"]], "rim in the tree:", bool(p.node("kit-rim", "Cosmos")))
    for label, cx in (("inside", 200), ("file", 600)):
        for x, y in ((cx, 450), (cx, 400), (cx - 20, 280), (cx, 275)):
            p.d.events([p.d.pointer(int(x0 + x), int(y0 + y))], 0.2)
            time.sleep(0.3)
        for n in range(6):
            p.d.events([p.d.pointer(int(x0 + cx + (n % 2) * 4), int(y0 + 275))], 0.1)
            time.sleep(0.4)
        p.shot(f"{tag}-{label}")
        say(tag, label, "at", int(x0 + cx + 4), int(y0 + 275))


def green():
    """The window's third round button."""
    p.ui()
    w = windows(p, COSMOS)[-1]
    p.d.click(w["x"] + 62, w["y"] + 22)
    time.sleep(4)


for turn in (1, 2):
    look(f"framed-{turn}")
    green()
    look(f"filled-{turn}")
    green()
summary()
