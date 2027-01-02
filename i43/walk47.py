"""Image 46+47: the daily walk through the apps, light and dark; Preview's size (T3150); Settings' language (T3130)."""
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
    n = find(p, FILES, lambda n: str(n[2]) in ("walk", "walk.png") and "sidebar" not in str(n[0]))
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
    for again in (1,):
        if not wins(p, app)[-1]["focused"]:
            p.dock(app)
        reopen_fast(p, words, app, settle=0)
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


def card_press():
    """The card is a surface of its own at the screen's right: its pieces' places are told from its own corner."""
    shell(p, lambda n: str(n[2]).startswith("Controls and Notifications"), "controls", pause=2.5)
    p.ui()
    tile = next(n for n in p.u["shell"] if str(n[2]).startswith("Dark Mode") and n[3])
    same = [n for n in p.u["shell"] if n[-1] == tile[-1] and n[3]]
    wide = max(n[3][0] + n[3][2] for n in same)
    tall = max(n[3][1] + n[3][3] for n in same)
    p.shot("card-open")
    x, y, w, h = tile[3]
    left, top = d.size[0] - 392, 28
    say("dark tile", tile[:5], "card", wide, tall, "pressed at", left + x + w / 2, top + y + h / 2)
    d.click(left + x + w / 2, top + y + h / 2)
    time.sleep(2)
    p.shot("card-pressed")
    p.ui()
    say("tile says:", [n[2] for n in p.u["shell"] if str(n[2]).startswith("Dark Mode")])
    d.key("esc")
    time.sleep(2)
    p.shot("after-card")


def developer():
    p.open_settings()
    p.developer_mode_on()
    p.area("environments")
    p.wait_node(ENVS + "-new")
    p.sh(f"{RE} run {p.envs()['Development']['id']} -- true 2>&1", check=False, timeout=900)
    quit_(p, SETTINGS)


def run(mode, apps):
    for words, app, _ in apps:
        words = "task manager" if app == TM else words
        part(p, f"walk {mode} {words}", lambda w=words, a=app: cycle(w, a, mode))
        p.ui()
        for w in wins(p, read=False):
            say("left open:", w["app_id"])


def preview_sizes():
    def size():
        w = wins(p, PREVIEW)[-1]
        return [w["width"], w["height"]]
    got = []
    for i, how in enumerate(("ctrl+q", "ctrl+q", "ctrl+w", "ctrl+q", "empty-then-open", "ctrl+q"), 1):
        if how == "empty-then-open":
            launch(p, "preview", PREVIEW, settle=5)
            say("empty window:", size())
            d.key("ctrl+q")
            time.sleep(4)
        open_preview()
        got.append((i, how, size()))
        p.shot(f"preview-size-{i}")
        say("preview opened", i, "size", size(), "then", how)
        d.key(how if how.startswith("ctrl") else "ctrl+q")
        time.sleep(5)
    verdict("Preview opens a picture in the same size each time", len({tuple(g[2]) for g in got}) == 1, got=got)


def dark_walk():
    for words, app, _ in APPS:
        words = "task manager" if app == TM else words
        opening(words, app, app == PREVIEW)
        time.sleep(2)
        tag = f"dark-{words.replace(' ', '-')}"
        p.shot(tag + "-open")
        say(tag, "windows:", brief(p))
        menus(tag)
        if not wins(p, app)[-1]["focused"]:
            p.dock(app)
        quit_keys(app)
        time.sleep(3)
    opening("settings", SETTINGS, False)
    tap(p, SETTINGS, byid("settings-area-general"), "general")
    p.shot("dark-settings-general")



def language():
    p.open_settings()
    for area in ("general", "keyboard"):
        tap(p, SETTINGS, byid("settings-area-" + area), area)
        time.sleep(2)
        p.ui()
        p.shot("settings-" + area)
        say("settings", area, p.texts())
    n = find(p, SETTINGS, byid("settings-search"))
    d.click(*at(p, SETTINGS, n))
    p.type("language")
    time.sleep(2)
    p.ui()
    p.shot("settings-search-language")
    say("search language:", p.texts())
    for _ in range(8):
        d.key("backspace")
    quit_(p, SETTINGS)


part(p, "developer mode", developer)
part(p, "preview sizes", preview_sizes)
part(p, "light walk", lambda: run("light", APPS))
part(p, "language", language)
part(p, "dark on", card_press)
part(p, "dark walk", dark_walk)
part(p, "dark off", card_press)
p.shot("light-again")
summary()
