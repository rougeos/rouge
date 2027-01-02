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

# What reaches what: the computer's own address, and another machine of a private network (a second network
# namespace behind a cable of its own in this VM), from the person's session and from the person's network.
ENTER = "/usr/libexec/rouge-person-net/enter"
root = lambda code: p.d.call("root", code, timeout=150)["out"].strip()
say("pages:", p.sh("python3 -I /run/g7/pages.py"))
PAGE = "<!doctype html><meta charset=utf-8><title>peer page</title><body style='margin:0;background:#fd0'><h1>peer page</h1>"
enc = base64.b64encode(PAGE.encode()).decode()
root(f"mkdir -p /run/peer && echo {enc} | base64 -d > /run/peer/index.html && chmod -R a+rX /run/peer")
root("ip netns add peer && ip link add cable0 type veth peer name cable1 && ip link set cable1 netns peer && ip addr add 10.77.0.1/24 dev cable0 "
     "&& ip link set cable0 up && ip -n peer addr add 10.77.0.2/24 dev cable1 && ip -n peer link set cable1 up && ip -n peer link set lo up")
for port in (80, 8000):
    root(f"systemd-run --quiet --collect --unit=i43-peer{port} ip netns exec peer python3 -u -m http.server {port} --bind 10.77.0.2 -d /run/peer")
p.sh(f"mkdir -p web && echo {enc} | base64 -d > web/index.html")
p.sh("systemd-run --user --quiet --collect --unit=i43-web --working-directory=$HOME/files/web python3 -u -m http.server 8000 --bind 0.0.0.0")
time.sleep(3)
own = p.sh("ip -4 -o addr show scope global | awk '{print $4}' | cut -d/ -f1 | grep -v 10.77 | head -1").strip()
OWN, PEER, PEER80 = f"http://{own}:8000/", "http://10.77.0.2:8000/", "http://10.77.0.2/"
say("namespaces: this shell", p.sh("readlink /proc/self/ns/net"), "the person's network", p.sh(ENTER + " /usr/bin/readlink /proc/self/ns/net"))
curl = "/usr/bin/curl -sS -o /dev/null -m 200 -w '%{http_code} after %{time_total} s' "
for where, pre in (("the person's session", ""), ("the person's network", ENTER + " ")):
    for url in (OWN, PEER, PEER80):
        say("curl from", where, "to", url, "->", p.sh(pre + curl + url + " 2>&1; true", timeout=260, check=False))


def visit(tag, url, marks):
    p.sh(f"flatpak kill {COSMOS} 2>/dev/null; true")
    time.sleep(3)
    since = p.sh("date +%s").strip()
    launch(p, COSMOS, "cosmos")
    p.until("the address field", lambda u: p.node("cosmos-address", "Cosmos"), 60)
    press(p, COSMOS, "cosmos-address")
    p.d.key("ctrl+a")
    p.d.type("http")
    p.d.key("shift+semicolon")
    p.d.type(url.split(":", 1)[1] + "\n")
    watch(p, OUT, tag, since, marks)  # noqa: F821
    say(tag, "Cosmos says:", p.texts("Cosmos"))


visit("peer-port", PEER, (5, 20))
visit("peer-80", PEER80, (5, 20))
visit("own", OWN, (5, 20, 60, 150, 200))
say("peer servers saw:", root("journalctl -o cat -u i43-peer80 -u i43-peer8000 | grep GET | cut -c1-120"))
say("own server saw:", p.sh("journalctl --user -u i43-web -o cat | grep GET | cut -c1-120; true", check=False))
summary()
