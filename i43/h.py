"""What the image 43 checks share."""
import base64
import json
import os
import sys
import time

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from common import *  # noqa: E402,F401,F403

STORE, TERM, SETTINGS, FILES, TM = ("com.rougeos.Store", "com.rougeos.Terminal", "com.rougeos.Settings",
                                    "com.rougeos.Files", "com.rougeos.TaskManager")
TREE = {STORE: "Store", TERM: "Terminal", SETTINGS: "Settings", FILES: "Files", TM: "TaskManager",
        "com.rougeos.Notes": "Notes", "com.rougeos.Preview": "Preview", "com.rougeos.Cosmos": "Cosmos"}


def boot(d):
    p = start(d)
    for app in (STORE, TERM, "com.rougeos.Notes", "com.rougeos.Preview", "com.rougeos.Cosmos"):
        p.sh(f"flatpak override --user --env=KIT_INSPECT=$XDG_RUNTIME_DIR/app/{app}/inspect.sock {app}")
    say("apps:", p.sh("flatpak list --app --columns=application,version,installation", check=False))
    return p


def wins(p, app=None, read=True):
    if read:
        p.ui()
    got = [w for w in p.u["windows"] if app is None or w["app_id"] == app]
    return sorted(got, key=lambda w: w["id"])


def brief(p):
    return [(w["app_id"].split(".")[-1], w["title"], w["focused"], w["x"], w["y"], w["width"], w["height"]) for w in wins(p)]


def nodes(p, app):
    return p.nodes(TREE[app])


def find(p, app, test, read=True):
    if read:
        p.ui()
    return next((n for n in nodes(p, app) if n[3] and test(n)), None)


def at(p, app, n, w=None):
    w = w or wins(p, app, read=False)[-1]
    x, y, wd, h = n[3]
    return w["x"] + x + wd / 2, w["y"] + y + h / 2


def tap(p, app, test, what, seconds=25, w=None):
    end = time.monotonic() + seconds
    while True:
        n = find(p, app, test)
        if n and "disabled" not in (n[4] or []):
            xy = at(p, app, n, w)
            p.d.click(*xy)
            time.sleep(1)
            return n
        if time.monotonic() > end:
            say("not found:", what, brief(p), [(x[0], x[2]) for x in nodes(p, app) if x[2] or x[0]][:90])
            p.shot("missing-" + what.replace(" ", "-")[:30])
            raise LookupError(what)
        time.sleep(0.7)


def byid(i):
    return lambda n: n[0] == i


def bytext(t, role=None):
    return lambda n: str(n[2]) == t and (role is None or n[1] == role)


def shell(p, test, what, pause=1.5, seconds=15):
    end = time.monotonic() + seconds
    while True:
        p.ui()
        n = next((n for n in p.u["shell"] if n[3] and test(n)), None)
        if n:
            break
        if time.monotonic() > end:
            say("not found:", what, [(x[0], x[2]) for x in p.u["shell"] if x[2]][-70:])
            p.shot("missing-" + what.replace(" ", "-")[:30])
            raise LookupError(what)
        time.sleep(0.7)
    x, y, w, h = n[3]
    p.d.click(x + w / 2, y + h / 2)
    time.sleep(pause)
    return n


def launch(p, words, app, seconds=60, settle=3):
    """By the launcher, as a person."""
    p.d.key("meta_l+spc")
    time.sleep(1.2)
    p.type(words)
    time.sleep(1.5)
    p.d.key("ret")
    p.until("a window of " + app, lambda u: wins(p, app, read=False), seconds)
    time.sleep(settle)
    p.ui()


def quit_(p, app, seconds=20):
    p.d.key("ctrl+q")
    end = time.monotonic() + seconds
    while time.monotonic() < end:
        time.sleep(1)
        if not wins(p, app):
            return True
    say("did not quit:", app, brief(p))
    p.shot("did-not-quit-" + app.split(".")[-1])
    return False


DOCKED = (FILES, SETTINGS, TERM, "com.rougeos.Notes")


def reopen_fast(p, words, app, settle=5, wait=0.2):
    """Control-Q and the next opening inside one second: a press on its dock icon, else the launcher's keys,
    sent on one connection. Returns the seconds between."""
    p.ui()
    icon = next((n for n in p.u["shell"] if n[0] == "dock-" + app and n[3]), None) if app in DOCKED else None
    chords = ["spc" if c == " " else c for c in words]
    t = time.monotonic()
    p.d.key("ctrl+shift+q" if app == TERM else "ctrl+q", 0.02)
    time.sleep(wait)
    if icon:
        x, _, w, _ = icon[3]
        p.d.click(x + w / 2, p.d.size[1] - 44)
    else:
        p.d.key("meta_l+spc", 0.02)
        time.sleep(0.25)
        p.d.keys(*chords, gap=0.008)
        time.sleep(0.1)
        p.d.key("ret", 0.02)
    took = time.monotonic() - t
    say("reopen of", app, "by", "the dock" if icon else "the launcher", "sent", round(took, 2), "s after Control-Q")
    p.until("a window again of " + app, lambda u: wins(p, app, read=False), 60)
    time.sleep(settle)
    p.ui()
    return took


def drag(p, x0, y0, x1, y1):
    b = lambda down: [{"type": "btn", "data": {"down": down, "button": "left"}}]
    p.d.events([p.d.pointer(x0, y0)], 0.15)
    p.d.events([b(True)], 0.15)
    for i in range(1, 9):
        p.d.events([p.d.pointer(x0 + (x1 - x0) * i / 8, y0 + (y1 - y0) * i / 8)], 0.05)
    p.d.events([b(False)], 0.3)
    time.sleep(0.8)


def dark(p, on, tag=""):
    shell(p, lambda n: str(n[2]).startswith("Controls and Notifications"), "controls")
    n = next((n for n in p.u["shell"] if str(n[2]).startswith("Dark Mode") and n[3]), None)
    say("dark tile:", n and n[:5])
    shell(p, lambda n: str(n[2]).startswith("Dark Mode"), "dark mode")
    p.shot(f"dark-{'on' if on else 'off'}-card{tag}")
    p.d.key("esc")
    time.sleep(1.5)
    p.ui()


def texts(p, app):
    p.ui()
    return [t for t in p.texts(TREE[app])]
