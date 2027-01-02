"""Image 46+47: what these checks share beside h.py."""
import os
import sys
import time

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from h import *  # noqa: E402,F401,F403

NOTES, PREVIEW, COSMOS = "com.rougeos.Notes", "com.rougeos.Preview", "com.rougeos.Cosmos"


PLAIN = {" ": "spc", ".": "dot", "-": "minus", "/": "slash", "\n": "ret", "=": "equal", ";": "semicolon", "'": "apostrophe",
         ",": "comma", "\\": "backslash", "[": "bracket_left", "]": "bracket_right", "`": "grave_accent"}
SHIFTED = {"_": "minus", ">": "dot", "<": "comma", "$": "4", "~": "grave_accent", "|": "backslash", ":": "semicolon",
           '"': "apostrophe", "?": "slash", "+": "equal", "!": "1", "@": "2", "#": "3", "%": "5", "^": "6", "&": "7",
           "*": "8", "(": "9", ")": "0", "{": "bracket_left", "}": "bracket_right"}


def _type(self, text):
    """Any character of a US keyboard (the shared one knows only a few)."""
    key = getattr(self, "d", self).key
    for ch in text:
        if ch in SHIFTED:
            key("shift+" + SHIFTED[ch], 0.03)
        elif ch.isupper():
            key("shift+" + ch.lower(), 0.03)
        else:
            key(PLAIN.get(ch, ch), 0.03)


Person.type = _type


def look(p, tag, app=None, n=60):
    """A picture, the windows and what APP's tree says."""
    p.ui()
    p.shot(tag)
    say(tag, "windows:", brief(p))
    if app:
        say(tag, "says:", [t for t in p.texts(TREE[app])][:n])


def ids(p, app, n=120):
    p.ui()
    say(app.split(".")[-1], "nodes:", [(x[0], x[1], x[2], x[3]) for x in nodes(p, app) if x[0]][:n])


def keys_mode(p, which):
    """The desktop's shortcut key, by the file the desktop writes at an account's first session (no page of
    Settings sets it). In this machine, with a PC keyboard, it starts as Control."""
    say("keyboard.json was:", p.sh("cat ~/config/desktop/keyboard.json 2>&1", check=False))
    p.sh('printf \'{"shortcutKey":"%s"}\\n\' ' + which + " > ~/config/desktop/keyboard.json")
    time.sleep(4)
    say("keyboard.json is:", p.sh("cat ~/config/desktop/keyboard.json", check=False))


def dev(p):
    p.open_settings()
    p.developer_mode_on()
    p.area("environments")
    p.wait_node(ENVS + "-new")
    say("environments:", p.envs())
    p.sh(f"{RE} run {p.envs()['Development']['id']} -- true 2>&1", check=False, timeout=900)


def front(p, app):
    w = wins(p, app)[-1]
    if not w["focused"]:
        p.dock(app)
        time.sleep(1.5)


def move(p, app, x):
    """By the title bar, so that the window's left edge is at X."""
    front(p, app)
    w = wins(p, app)[-1]
    gx, gy = w["x"] + w["width"] / 2, w["y"] + w["height"] / 2
    held = lambda down: [[{"type": "key", "data": {"down": down, "key": {"type": "qcode", "data": k}}}] for k in ("ctrl", "meta_l")]
    p.d.events(held(True), 0.1)
    drag(p, gx, gy, gx + (x - w["x"]), gy)
    p.d.events(held(False), 0.1)
    p.ui()
    say("moved", app.split(".")[-1], "to", wins(p, app, read=False)[-1]["x"], "asked", x)
