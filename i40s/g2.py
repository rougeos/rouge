"""Image 42: T3056 (the lock's background with reduced motion), T3044, T3058 and T3055 in Settings, Notes, Task Manager."""
import json
import os
import struct
import sys
import time
import zlib

H = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, H)
from common import *  # noqa: E402,F401,F403

d = D  # noqa: F821
p = start(d)
SETTINGS, TERM = "com.rougeos.Settings", "com.rougeos.Terminal"


def pixels_of(name):
    data = open(f"{OUT}/{name}.png", "rb").read()
    w, h = struct.unpack(">II", data[16:24])
    at, idat = 8, b""
    while at < len(data):
        n = struct.unpack(">I", data[at:at + 4])[0]
        if data[at + 4:at + 8] == b"IDAT":
            idat += data[at + 8:at + 8 + n]
        at += 12 + n
    raw = zlib.decompress(idat)
    return w, h, raw


def differ(a, b):
    """Sampled points below the bar that are not the same, and the box they lie in."""
    (w, h, x), (_, _, y) = pixels_of(a), pixels_of(b)
    stride = len(x) // h
    step = (stride - 1) // w
    hits = []
    for r in range(280, 660, 2):
        for c in range(0, w, 3):
            i = r * stride + 1 + c * step
            if x[i:i + 3] != y[i:i + 3]:
                hits.append((c, r))
    box = [min(h_[0] for h_ in hits), min(h_[1] for h_ in hits), max(h_[0] for h_ in hits), max(h_[1] for h_ in hits)] if hits else None
    return len(hits), box


def filmed(tag):
    names = []
    for i in range(4):
        p.shot(f"{tag}-{i}")
        names.append(f"{tag}-{i}")
        time.sleep(3)
    got = [differ(a, b) for a, b in zip(names, names[1:])]
    say(tag, "points that change between pictures 3 s apart:", got)
    return got


def lock(tag):
    d.key("ctrl+meta_l+q")
    time.sleep(1.5)
    names = []
    for i in range(12):
        p.shot(f"{tag}-early-{i:02}")
        names.append(f"{tag}-early-{i:02}")
        time.sleep(0.7)
    got = [differ(a, b) for a, b in zip(names, names[1:])]
    say(tag, "first seconds, points changed:", got)
    d.events([d.pointer(40, 500)], 0.2)
    time.sleep(2)
    p.type(d.password)
    d.key("ret")
    time.sleep(6)
    p.ui()
    say(tag, "unlocked, windows:", [(w["app_id"], w["focused"]) for w in p.u["windows"]])
    return got


def shell_press(test, what):
    p.ui()
    n = next((n for n in p.u["shell"] if test(n) and n[3]), None)
    if not n:
        say("not found:", what, [(x[0], x[2]) for x in p.u["shell"] if x[2]][-60:])
        p.shot("missing")
        raise LookupError(what)
    x, y, w, h = n[3]
    say("press", what, n[:3], n[3])
    d.click(x + w / 2, y + h / 2)
    time.sleep(2)


def reduce_motion(tag):
    shell_press(lambda n: str(n[2]).startswith("Controls and Notifications"), "controls")
    p.shot(tag + "-card")
    d.click(d.size[0] - 29, 68)
    time.sleep(2)
    p.shot(tag + "-menu")
    d.key("down")
    d.key("down")
    d.key("ret")
    time.sleep(2)
    p.shot(tag + "-pressed")
    p.ui()
    say(tag, "the tile says:", [x[2] for x in p.u["shell"] if x[2] and ("Reduce Motion" in str(x[2]) or str(x[2]) == "Off")])
    d.key("esc")
    time.sleep(1.5)


def t3056():
    before = lock("lock-motion-on")
    reduce_motion("set")
    reduced = lock("lock-reduced")
    reduce_motion("unset")
    again = lock("lock-again")
    moving = lambda got: sum(n for n, _ in got[3:])
    verdict("T3056 control: without the setting the lock's background moves", moving(before) > 200, got=before)
    verdict("T3056 with Reduce Motion, the next lock stands still, no restart", moving(reduced) < moving(before) / 10, got=reduced)
    verdict("T3056 turned off again, the next lock moves", moving(again) > 200, got=again)


def signin():
    """Reduce Motion on for the person, signed out: the sign-in screen's own background."""
    reduce_motion("set-2")
    lock("lock-reduced-2")
    p.sh("systemd-run --user --quiet --collect loginctl terminate-session $XDG_SESSION_ID; true", check=False)
    time.sleep(12)
    names = []
    for i in range(12):
        p.shot(f"signin-{i:02}")
        names.append(f"signin-{i:02}")
        time.sleep(0.7)
    say("sign-in screen, points changed:", [differ(a, b) for a, b in zip(names, names[1:])])


def find_in_settings():
    p.open_settings()
    d.key("ctrl+f")
    time.sleep(1)
    p.type("sound")
    time.sleep(1.5)
    w = p.window("com.rougeos.Settings")
    d.click(w["x"] + w["width"] - 60, w["y"] + w["height"] - 40)
    time.sleep(1)
    d.key("ctrl+f")
    time.sleep(1)
    p.type("z")
    time.sleep(1.5)
    p.ui()
    got = p.node("settings-search")
    p.shot("settings-find")
    verdict("T3055 Settings: Ctrl+F selects what is in the field; typing replaces it", got and got[2] == "z", field=got)


def texts(tree):
    p.ui()
    return p.texts(tree)


def terminal_says(tag):
    p.sh("flatpak kill com.rougeos.Terminal; true", check=False)
    time.sleep(3)
    p.dock(TERM)
    time.sleep(8)
    got = texts("Terminal")
    p.shot(tag)
    say(tag, "Terminal says:", got)
    return got


def t3044():
    p.sh(f"flatpak override --user --env=KIT_INSPECT=$XDG_RUNTIME_DIR/app/{TERM}/inspect.sock {TERM}")
    p.open_settings()
    p.developer_mode_on()
    p.area("environments")
    p.wait_node(ENVS + "-new")
    eid = p.envs()["Development"]["id"]
    say("remove:", p.sh(f"{RE} remove {eid} 2>&1", check=False, timeout=300)[-300:])
    time.sleep(8)
    say("environments:", list(p.envs()))
    got = terminal_says("terminal-none-on")
    verdict("T3044 Developer Mode on, no environment: Terminal leads to Settings, Environments", any("Settings → Environments" in str(t) for t in got) and not any("administrator" in str(t) for t in got), words=got)
    p.open_settings()
    p.area("account")
    p.press("settings-developer-mode")
    time.sleep(2)
    p.ui()
    say("turn off dialog:", p.texts()[-14:])
    if p.node("settings-developer-stop-confirm"):
        p.press("settings-developer-stop-confirm")
    time.sleep(8)
    p.ui()
    say("developer mode:", p.node("settings-developer-mode"), "environments area:", p.node("settings-area-environments"))
    got = terminal_says("terminal-none-off")
    verdict("T3044 Developer Mode off: today's words", any("administrator account" in str(t) for t in got), words=got)
    p.open_settings()
    p.developer_mode_on()
    p.area("environments")
    p.wait_node(ENVS + "-new")
    p.add_environment("Second", ["Projects"])


def settings_state():
    p.ui()
    return {"windows": [(w["app_id"], w["focused"]) for w in p.u["windows"]],
            "focused": [(n[0], n[2]) for n in p.nodes() if "focused" in (n[4] or [])],
            "field": p.node(ENVS + "-name"), "page": p.node("settings-back") is not None}


def t3058():
    p.open_settings()
    p.area("environments")
    p.wait_node(ENVS + "-new")
    eid = next(iter(p.envs().values()))["id"]
    p.open_environment(eid)
    p.press(ENVS + "-rename")
    time.sleep(1.5)
    before = settings_state()
    say("rename dialog:", before)
    p.shot("rename-dialog")
    for chord in ("ctrl+f", "ctrl+w", "ctrl+n", "alt+left", "ctrl+bracket_left"):
        d.key(chord)
        time.sleep(1.2)
    after = settings_state()
    say("after the window's shortcuts:", after)
    p.shot("rename-after-keys")
    verdict("T3058 Settings with a dialog open: its shortcuts do nothing", after["windows"] == before["windows"] and after["field"] and after["page"] and not any(i == "settings-search" for i, _ in after["focused"]), before=before, after=after)
    p.ui()
    bar_ = [n for n in p.u["shell"] if (n[0] or "").startswith("menu-bar-app-menu-") and n[2] == "File"]
    if bar_:
        x, y, w, h = bar_[0][3]
        d.click(x + w / 2, y + h / 2)
        time.sleep(1.5)
        p.ui()
        say("File menu with the dialog:", [(n[2], n[4]) for n in p.u["shell"] if n[1].startswith("menuitem")])
        p.shot("rename-file-menu")
        d.key("esc")
        time.sleep(1)
        p.ui()
    say("the dialog after the menu:", p.node(ENVS + "-name"))
    if p.node(ENVS + "-name"):
        p.press(ENVS + "-name")
        d.key("ctrl+a")
        p.type("abc")
        d.key("ctrl+a")
        d.key("ctrl+c")
        d.key("right")
        d.key("ctrl+v")
        time.sleep(1)
        p.ui()
        got = p.node(ENVS + "-name")
        p.shot("rename-pasted")
        verdict("T3058 copy, paste and select all work in the dialog's field", got and got[2] == "abcabc", field=got)
        d.key("esc")
        time.sleep(2)
    d.key("ctrl+f")
    time.sleep(1.5)
    after = settings_state()
    verdict("T3058 Settings: all is back when the dialog closes", any(i == "settings-search" for i, _ in after["focused"]), after=after)
    p.type("sound")
    time.sleep(1)
    p.press("settings-area-general") if p.node("settings-area-general") else None
    d.key("ctrl+f")
    time.sleep(1)
    p.type("z")
    time.sleep(1.5)
    p.ui()
    got = p.node("settings-search")
    p.shot("settings-find")
    verdict("T3055 Settings: Ctrl+F selects what is in the field; typing replaces it", got and got[2] == "z", field=got)


def launch_by_search(name, box_app):
    d.key("meta_l+spc")
    time.sleep(1.5)
    p.type(name)
    time.sleep(2)
    d.key("ret")
    p.until("window", lambda u: any(w["app_id"] == box_app for w in u["windows"]), 60)
    time.sleep(4)


def t3055():
    for name, app in (("notes", "com.rougeos.Notes"), ("task manager", "com.rougeos.TaskManager")):
        try:
            launch_by_search(name, app)
        except TimeoutError:
            say("windows:", [(w["app_id"], w["focused"]) for w in p.u["windows"]])
            continue
        tag = name.replace(" ", "-")
        if app.endswith("Notes"):
            d.key("ctrl+n")
            time.sleep(2)
            p.type("keep this note")
            time.sleep(1)
        d.key("ctrl+f")
        time.sleep(1)
        p.type("qq")
        time.sleep(1)
        w = p.window(app)
        d.click(w["x"] + w["width"] / 2, w["y"] + w["height"] - 60)
        time.sleep(1)
        p.shot(tag + "-typed")
        d.key("ctrl+f")
        time.sleep(1)
        p.type("z")
        time.sleep(1.5)
        p.shot(tag + "-find")
        say(name, "looked at in the picture")
        d.key("ctrl+q")
        time.sleep(3)


for name, fn in (("find", find_in_settings), ("t3056", t3056), ("signin", signin)):
    part(p, name, fn)
summary()
