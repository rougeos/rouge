"""T3165, again where the first script pressed the wrong key or had no history: Files' sidebar, Cosmos'
back and forward, and Software's sidebar in a narrow window."""
import os
import sys
import time

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from l47 import *  # noqa: E402,F401,F403

d = D  # noqa: F821
p = boot(d)


def menus(tag):
    p.ui()
    got = [(n[2], n[3]) for n in p.u["shell"] if str(n[0]).startswith("menu-bar-app-menu-") and n[3]]
    for i, (title, b) in enumerate(got):
        x, y, w, h = b
        d.click(x + w / 2, y + h / 2)
        time.sleep(1.5)
        p.shot(f"{tag}-menu-{i}")
        p.ui()
        say(tag, "menu", title, [n[2] for n in p.u["shell"] if n[1].startswith("menuitem") and n[3] and n[3][1] >= 26 and not str(n[0]).startswith("dock")])
        d.key("esc")
        time.sleep(0.6)


def state(app):
    p.ui()
    return [(n[0], n[2], n[4], [round(v) for v in n[3]] if n[3] else None) for n in nodes(p, app)]


def press(app, key, tag, pause=2.5):
    """KEY, and what of APP's tree changed."""
    before = state(app)
    d.key(key)
    time.sleep(pause)
    p.shot(tag)
    after = state(app) if wins(p, app) else []
    new = [x for x in after if x not in before]
    gone = [x for x in before if x not in after]
    say(tag, key, "new:", str([(x[0], x[1], x[2]) for x in new][:12]), "gone:", str([(x[0], x[1]) for x in gone][:12]))
    return bool(new or gone)


def seq(app, tag, keys):
    for name, key in keys:
        changed = press(app, key, f"{tag}-{name}")
        verdict(f"T3165 {tag} {name} ({key}) changes the window", changed)


def files():
    launch(p, "files", FILES, settle=8)
    keys_mode(p, "command")
    front(p, FILES)
    seq(FILES, "files", (("sidebar-hide", "meta_l+ctrl+s"), ("sidebar-show", "meta_l+ctrl+s")))
    d.key("meta_l+q")
    time.sleep(3)


def cosmos():
    keys_mode(p, "command")
    launch(p, "cosmos", COSMOS, settle=12)
    for address in ("https://example.com", "https://example.org"):
        d.key("meta_l+l")
        time.sleep(1.5)
        p.type(address + "\n")
        time.sleep(15)
        p.shot("cosmos-" + address.split(".")[-1])
    seq(COSMOS, "cosmos", (("back", "meta_l+bracket_left"), ("forward", "meta_l+bracket_right")))
    menus("cosmos-two-pages")
    d.key("meta_l+q")
    time.sleep(3)


def software():
    launch(p, "software", STORE, settle=8)
    p.until("catalog", lambda u: len(p.texts("Store")) > 30, 240)
    w = wins(p, STORE)[-1]
    before = w["width"]
    for off in (1, -2, 3, -5, 6):
        x, y = w["x"] + w["width"] + off, w["y"] + w["height"] * 0.75
        drag(p, x, y, x - 500, y)
        time.sleep(2)
        w = wins(p, STORE)[-1]
        if w["width"] != before:
            break
    say("software width", before, "->", w["width"])
    p.shot("software-narrow")
    menus("software-narrow")
    seq(STORE, "software-narrow", (("sidebar", "meta_l+ctrl+s"), ("sidebar-again", "meta_l+ctrl+s")))


for name, fn in (("cosmos", cosmos),):
    part(p, name, fn)
summary()
