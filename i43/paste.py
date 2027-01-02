"""Files, Copy and Paste (T3072, desktop 95): by keys and by the menu, a taken name, a long copy stopped, Quit right after Paste."""
import os
import sys
import time

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from h import *  # noqa: E402,F401,F403

d = D  # noqa: F821
p = boot(d)


def ls(folder):
    return p.sh(f"cd ~/files/{folder} && find . -mindepth 1 | LC_ALL=C sort | head -60", check=False)


def digest(path):
    return p.sh(f"cd ~/files && sha256sum '{path}' 2>&1 | cut -c1-16", check=False).strip()


def seen(tag):
    p.ui()
    p.shot(tag)
    say(tag, "windows:", brief(p))
    say(tag, "Files says:", texts(p, FILES)[:80])


def row(name, button="left"):
    n = find(p, FILES, lambda n: str(n[2]) == name and n[3][0] > 190)
    if not n:
        say("no row", name, texts(p, FILES)[:60])
        p.shot("no-row-" + name)
        raise LookupError(name)
    d.click(*at(p, FILES, n), button=button)
    time.sleep(1)
    return n


def place(name):
    tap(p, FILES, lambda n: str(n[2]) == name and n[3][0] < 190, "place " + name)
    time.sleep(2)


def empty_menu(item):
    w = wins(p, FILES)[-1]
    d.click(w["x"] + w["width"] * 0.6, w["y"] + w["height"] - 60, button="right")
    time.sleep(1.5)
    menu(item)


def menu(item):
    p.ui()
    p.shot("menu-" + item.lower())
    inside = find(p, FILES, lambda n: str(n[2]) == item and n[1].startswith("menuitem"), read=False)
    if inside:
        d.click(*at(p, FILES, inside))
    else:
        shell(p, lambda n: str(n[2]) == item and n[1].startswith("menuitem"), "menu item " + item)
    time.sleep(2)


def ids(prefix):
    p.ui()
    return [n for n in nodes(p, FILES) if str(n[0]).startswith(prefix) and n[3]]


p.sh("cd ~/files/Documents && echo holiday > plan.txt && mkdir -p pile/deep && echo a > pile/a.txt && echo b > pile/deep/b.txt "
     "&& echo list > reading.txt && echo other > ../Downloads/reading.txt")
launch(p, "files", FILES, settle=8)
place("Documents")


def keys_copy():
    for name, made in (("plan", "plan 2.txt"), ("pile", "pile 2")):
        row(name)
        d.key("ctrl+c")
        time.sleep(1)
        d.key("ctrl+v")
        time.sleep(5)
        seen("paste-keys-" + name)
        verdict(f"T3072 keys: {name} copied beside itself", made in ls("Documents"), documents=ls("Documents"))
    verdict("T3072 keys: the copy has the same bytes", digest("Documents/plan.txt") == digest("Documents/plan 2.txt"))
    time.sleep(6)
    seen("after-quick-pastes")


def by_menu():
    row("plan", button="right")
    menu("Copy")
    place("Downloads")
    empty_menu("Paste")
    time.sleep(3)
    seen("paste-menu")
    verdict("T3072 menu: Copy on an item, Paste in another folder", "plan.txt" in ls("Downloads") and digest("Downloads/plan.txt") == digest("Documents/plan.txt"), downloads=ls("Downloads"))


def taken():
    place("Documents")
    row("reading")
    d.key("ctrl+c")
    place("Downloads")
    d.key("ctrl+v")
    time.sleep(5)
    seen("taken")
    keep = ids("keep-")
    verdict("T3072 a taken name asks, and nothing is replaced", bool(keep) and digest("Downloads/reading.txt") != digest("Documents/reading.txt"), downloads=ls("Downloads"))
    if keep:
        d.click(*at(p, FILES, keep[0]))
        time.sleep(5)
        seen("kept-both")
        verdict("T3072 Keep Both keeps both", "reading 2.txt" in ls("Downloads") and digest("Downloads/reading 2.txt") == digest("Documents/reading.txt"), downloads=ls("Downloads"))


def long_copy():
    p.sh("cd ~/files/Documents && mkdir -p big && for i in 1 2 3 4 5 6; do head -c 400M /dev/urandom > big/part$i; done", timeout=600)
    for n in (1, 2):
        place("Documents")
        row("big")
        d.key("ctrl+c")
        place("Projects")
        d.key("ctrl+v")
        time.sleep(1.2)
        seen(f"long-{n}")
        stop = ids("stop-")
        say("stop buttons:", [x[:4] for x in stop], "progress:", [x[:4] for x in ids("progress-")])
        if stop:
            d.click(*at(p, FILES, stop[0]))
        time.sleep(8)
        seen(f"stopped-{n}")
        left = p.sh("cd ~/files/Projects && find . -mindepth 1 -printf '%P %s\\n' | head -20; du -sh . ", check=False)
        say("left after Stop:", left)
        verdict(f"T3072 a long copy shows progress and stops ({n})", bool(stop) and left.count("part") < 6, left=left)
        p.sh("rm -rf ~/files/Projects/*", check=False)


def quit_after_paste():
    place("Documents")
    row("big")
    d.key("ctrl+c")
    place("Projects")
    d.keys("ctrl+v", "ctrl+q", gap=0.05)
    time.sleep(3)
    seen("quit-after-paste")
    time.sleep(45)
    seen("quit-after-paste-later")
    say("Projects after Quit:", p.sh("cd ~/files/Projects && find . -mindepth 1 -printf '%P %s\\n' | head -20", check=False))
    if not wins(p, FILES):
        launch(p, "files", FILES, settle=8)
    seen("files-again")
    say("Projects at the end:", p.sh("cd ~/files/Projects && find . -mindepth 1 -printf '%P %s\\n' | head -20", check=False))


part(p, "keys", keys_copy)
part(p, "menu", by_menu)
part(p, "taken", taken)
part(p, "long copy", long_copy)
part(p, "quit after paste", quit_after_paste)
summary()
