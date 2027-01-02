"""Image 46+47: what these checks share beside h.py."""
import os
import sys
import time

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from h import *  # noqa: E402,F401,F403

NOTES, PREVIEW, COSMOS = "com.rougeos.Notes", "com.rougeos.Preview", "com.rougeos.Cosmos"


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
    gx = w["x"] + min(w["width"] / 2, 300)
    drag(p, gx, w["y"] + 14, gx + (x - w["x"]), w["y"] + 14)
    p.ui()
