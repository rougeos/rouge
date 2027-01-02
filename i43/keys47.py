"""T3165, what of it is in desktop 97: Files, Software, Notes, Preview, Cosmos and Find in Settings and
Task Manager, with Command as the shortcut key, each key pressed on the machine's keyboard."""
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
    p.sh("cd ~/files/Documents && echo one > one.txt && mkdir -p inner && echo two > inner/two.txt")
    launch(p, "files", FILES, settle=8)
    keys_mode(p, "command")
    front(p, FILES)
    tap(p, FILES, lambda n: str(n[2]) == "Documents" and n[3][0] < 185, "documents")
    time.sleep(2)
    menus("files")
    seq(FILES, "files", (("icons", "meta_l+1"), ("columns", "meta_l+3"), ("list", "meta_l+2"), ("find", "meta_l+f")))
    d.key("esc")
    time.sleep(1)
    tap(p, FILES, lambda n: str(n[2]) == "inner" and n[3][0] > 185, "inner")
    seq(FILES, "files", (("open", "meta_l+o"), ("back", "meta_l+bracket_left"), ("forward", "meta_l+bracket_right"),
                         ("enclosing", "meta_l+up"), ("sidebar-hide", "meta_l+alt+s"), ("sidebar-show", "meta_l+alt+s"),
                         ("new-folder", "meta_l+shift+n")))
    say("Documents:", p.sh("ls ~/files/Documents", check=False))
    d.key("esc")
    time.sleep(1)
    d.key("meta_l+q")
    time.sleep(3)


def notes():
    launch(p, "notes", NOTES, settle=10)
    menus("notes")
    seq(NOTES, "notes", (("new", "meta_l+n"), ("find", "meta_l+f"), ("sidebar-hide", "meta_l+ctrl+s"), ("sidebar-show", "meta_l+ctrl+s")))
    d.key("meta_l+w")
    time.sleep(3)
    verdict("T3165 notes Command-W closes the window", not wins(p, NOTES), windows=brief(p))


def preview():
    p.sh("cd ~/files/Documents && printf '%s' iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8BQDwAEhQGAhWpMIQAAAABJRU5ErkJggg== | base64 -d > dot.png")
    p.sh("python3 - <<'PY'\nimport struct,zlib\npart=lambda n,d: struct.pack('>I',len(d))+n+d+struct.pack('>I',zlib.crc32(n+d))\n"
         "open('Documents/big.png','wb').write(b'\\x89PNG\\r\\n\\x1a\\n'+part(b'IHDR',struct.pack('>IIBBBBB',1600,1200,8,2,0,0,0))+part(b'IDAT',zlib.compress((b'\\0'+bytes((30,140,220))*1600)*1200))+part(b'IEND',b''))\nPY")
    p.sh("busctl --user --timeout=60 call com.rougeos.Files /com/rougeos/Files org.freedesktop.Application Activate 'a{sv}' 0")
    p.until("files", lambda u: wins(p, FILES, read=False), 60)
    time.sleep(3)
    front(p, FILES)
    tap(p, FILES, lambda n: str(n[2]) == "Documents" and n[3][0] < 185, "documents")
    time.sleep(2)
    n = find(p, FILES, lambda n: str(n[2]) in ("big", "big.png") and n[3][0] > 185)
    d.click(*at(p, FILES, n), count=2)
    p.until("preview", lambda u: wins(p, PREVIEW, read=False), 60)
    time.sleep(6)
    menus("preview")
    seq(PREVIEW, "preview", (("zoom-in", "meta_l+equal"), ("zoom-in-again", "meta_l+equal"), ("zoom-out", "meta_l+minus"),
                             ("actual", "meta_l+0"), ("fit", "meta_l+9")))
    keys_mode(p, "control")
    menus("preview-control")
    seq(PREVIEW, "preview-control", (("zoom-in", "ctrl+equal"), ("fit", "ctrl+9")))
    keys_mode(p, "command")
    d.key("meta_l+q")
    time.sleep(3)
    verdict("T3165 preview Command-Q quits", not wins(p, PREVIEW), windows=brief(p))


def software():
    launch(p, "software", STORE, settle=8)
    p.until("catalog", lambda u: len(p.texts("Store")) > 30, 240)
    menus("software")
    seq(STORE, "software", (("find", "meta_l+f"), ("sidebar-hide", "meta_l+ctrl+s"), ("sidebar-show", "meta_l+ctrl+s")))
    p.type("zed")
    time.sleep(4)
    p.shot("software-typed-after-find")
    say("software after typing:", texts(p, STORE)[:30])
    d.key("meta_l+q")
    time.sleep(3)


def cosmos():
    launch(p, "cosmos", COSMOS, settle=12)
    menus("cosmos")
    press(COSMOS, "meta_l+l", "cosmos-location")
    p.type("about:blank")
    time.sleep(1)
    p.shot("cosmos-typed-after-location")
    say("cosmos:", texts(p, COSMOS)[:30], [(n[0], n[2]) for n in nodes(p, COSMOS) if n[1] in ("textbox", "textinput", "searchbox")])
    d.key("ret")
    time.sleep(3)
    seq(COSMOS, "cosmos", (("back", "meta_l+bracket_left"), ("forward", "meta_l+bracket_right")))
    press(COSMOS, "meta_l+r", "cosmos-reload")
    d.key("meta_l+w")
    time.sleep(3)
    verdict("T3165 cosmos Command-W closes the window", not wins(p, COSMOS), windows=brief(p))


def others():
    launch(p, "settings", SETTINGS, settle=8)
    tap(p, SETTINGS, byid("settings-area-general"), "general")
    menus("settings")
    press(SETTINGS, "meta_l+f", "settings-find")
    p.type("sound")
    time.sleep(2)
    p.shot("settings-typed-after-find")
    say("settings:", texts(p, SETTINGS)[:25])
    d.key("meta_l+q")
    time.sleep(3)
    launch(p, "task manager", TM, settle=8)
    menus("taskmanager")
    press(TM, "meta_l+f", "tm-find")
    p.type("files")
    time.sleep(3)
    p.shot("tm-typed-after-find")
    say("task manager:", texts(p, TM)[:25])
    d.key("meta_l+q")
    time.sleep(3)


for name, fn in (("files", files), ("notes", notes), ("preview", preview), ("software", software), ("cosmos", cosmos), ("others", others)):
    part(p, name, fn)
summary()
