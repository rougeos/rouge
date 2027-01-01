"""Image 43: the daily walk through the apps, light and dark."""
import base64
import os
import sys
import time

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from h import *  # noqa: E402,F401,F403

d = D  # noqa: F821
p = boot(d)
NOTES, PREVIEW = "com.rougeos.Notes", "com.rougeos.Preview"
APPS = (("files", FILES, "files"), ("notes", NOTES, "notes"), ("terminal", TERM, "terminal"), ("software", STORE, "software"),
        ("preview", PREVIEW, "preview"), ("task manager", TM, "taskmanager"), ("settings", SETTINGS, "settings"))
p.sh("python3 - <<'PY'\nimport struct,zlib\npart=lambda n,d: struct.pack('>I',len(d))+n+d+struct.pack('>I',zlib.crc32(n+d))\n"
     "open('Documents/walk.png','wb').write(b'\\x89PNG\\r\\n\\x1a\\n'+part(b'IHDR',struct.pack('>IIBBBBB',300,200,8,2,0,0,0))+part(b'IDAT',zlib.compress((b'\\0'+bytes((30,140,220))*300)*200))+part(b'IEND',b''))\nPY")


def open_preview():
    if not wins(p, FILES):
        launch(p, "files", FILES)
    else:
        p.dock(FILES)
    tap(p, FILES, lambda n: str(n[0]).startswith("files-sidebar") and str(n[2]) == "Documents", "documents")
    time.sleep(2)
    n = find(p, FILES, lambda n: str(n[2]) == "walk.png" and "sidebar" not in str(n[0]))
    d.click(*at(p, FILES, n), count=2)
    p.until("preview", lambda u: wins(p, PREVIEW, read=False), 60)
    time.sleep(5)
    p.ui()


def bar_menus():
    p.ui()
    got = [(n[2], n[3], n[5]) for n in p.u["shell"] if str(n[0]).startswith("menu-bar-app-menu-") and n[3]]
    return got


def menus(tag):
    got = bar_menus()
    say(tag, "menus:", [g[0] for g in got])
    for i, (title, b, _) in enumerate(got):
        x, y, w, h = b
        d.click(x + w / 2, y + h / 2)
        time.sleep(1.3)
        p.ui()
        items = [(n[2], "off" if "disabled" in (n[4] or []) else "") for n in p.u["shell"] if n[1].startswith("menuitem") and n[3] and n[3][1] >= 26 and not str(n[0]).startswith("dock")]
        say(tag, "menu", title, items)
        p.shot(f"{tag}-menu-{i}")
        d.key("esc")
        time.sleep(0.6)


def quit_keys(app):
    d.key("ctrl+shift+q" if app == TERM else "ctrl+q")


def opening(words, app, preview):
    if app == PREVIEW:
        open_preview()
    else:
        launch(p, words, app, seconds=90, settle=8)


def cycle(words, app, mode):
    tag = f"{mode}-{words.replace(' ', '-')}"
    opening(words, app, app == PREVIEW)
    say(tag, "windows:", brief(p))
    p.shot(tag + "-open")
    say(tag, "says:", texts(p, app)[:30] if TREE[app] in p.u["trees"] else "(no tree)")
    menus(tag)
    # Quit and the next opening inside one second.
    for again in (1, 2):
        if not wins(p, app)[-1]["focused"]:
            p.dock(app)
        t = time.monotonic()
        quit_keys(app)
        time.sleep(0.3)
        d.key("meta_l+spc")
        time.sleep(0.25)
        p.type(words or "preview")
        time.sleep(0.1)
        d.key("ret")
        say(tag, "reopen", again, "keys within", round(time.monotonic() - t, 2), "s")
        time.sleep(8)
        got = wins(p, app)
        p.shot(f"{tag}-reopen{again}")
        verdict(f"walk {tag}: opens again right after Quit, try {again}", len(got) >= 1, windows=brief(p))
        if not got:
            opening(words, app, app == PREVIEW)
    if not wins(p, app)[-1]["focused"]:
        p.dock(app)
    quit_keys(app)
    time.sleep(4)
    verdict(f"walk {tag}: quits", not wins(p, app), windows=brief(p))
    if app == PREVIEW and wins(p, FILES):
        p.dock(FILES)
        quit_(p, FILES)


def developer():
    p.open_settings()
    p.developer_mode_on()
    p.area("environments")
    p.wait_node(ENVS + "-new")
    p.sh(f"{RE} run {p.envs()['Development']['id']} -- true 2>&1", check=False, timeout=900)
    quit_(p, SETTINGS)


def run(mode):
    for words, app, _ in APPS:
        words = "task manager" if app == TM else words
        part(p, f"walk {mode} {words}", lambda w=words, a=app: cycle(w, a, mode))
        p.ui()
        for w in wins(p, read=False):
            say("left open:", w["app_id"])


part(p, "developer mode", developer)
run("light")
part(p, "dark on", lambda: dark(p, True))
run("dark")
part(p, "dark off", lambda: dark(p, False))
summary()
