"""T851 on image 39, a real source (Flathub): install, permissions, update, remove.
From software.py: Install does what it says, no room is said with its second sentence, and what
was installed opens. The source is the tests' signed repository, served inside the machine."""
import json
import os
import sys
import time

sys.path.insert(0, os.path.join(os.getcwd(), "i39") if os.path.isdir("i39") else os.path.dirname(os.path.abspath(__file__)))
from steps import *  # noqa: E402,F401,F403
from start import start  # noqa: E402

d = D  # noqa: F821
STORE, KEEPER = "com.rougeos.Store", "org.rouge.Test.Keeper"
SIZE = "2G" if globals().get("__file__", "").endswith("software_small.py") else "8G"
NOROOM = "There isn’t enough space on the disk. Free up space, then try again."
p = Steps(start(d, "8G").d)


def store():
    got = d.call("store")
    return [] if isinstance(got, dict) else [n for n in got if n[3]]


def words():
    return [n[2] for n in store() if n[2]]


def see(name):
    d.shot(name)
    print(f"-- {name}: {json.dumps(words())[:1800]}", flush=True)


def window(app=STORE):
    return next((w for w in p.ui()["windows"] if w["app_id"] == app), None)


def find(label, role=None):
    got = [n for n in store() if n[2] == label and (role is None or n[1] == role)]
    return got[-1] if got else None


def starts(text):
    got = [n for n in store() if str(n[2] or "").startswith(text) and n[1] not in ("text", "window", "heading")]
    return got[0] if got else None


def press(node, wait=2):
    if not node:
        see("stopped-here")
        raise RuntimeError("what was to be pressed is not there (stopped-here.png)")
    w = window()
    x, y, width, height = node[3]
    d.click(w["x"] + x + width / 2, w["y"] + y + height / 2)
    time.sleep(wait)


def wait(fn, seconds, every=2):
    end = time.monotonic() + seconds
    while True:
        got = fn()
        if got or time.monotonic() > end:
            return got
        time.sleep(every)


installed = lambda: d.sh("FLATPAK_USER_DIR=/home/g38/config/flatpak flatpak list --user --app --columns=application 2>&1 | grep Keeper; true").strip() == KEEPER


def room():
    return d.sh("df -h . | tail -1").strip()


APP = "org.gnome.Calculator"
FP = "FLATPAK_USER_DIR=/home/g38/config/flatpak flatpak"


def listed():
    return d.sh(f"{FP} list --user --app --columns=application,origin 2>&1; true").strip()


def commit():
    return d.sh(f"{FP} info --user --show-commit {APP} 2>&1; true").strip()


def buttons():
    return [n[2] for n in store() if n[1] in ("button", "link")]


def open_software():
    d.sh("systemctl --user set-environment KIT_INSPECT=$XDG_RUNTIME_DIR/app/com.rougeos.Store/inspect.sock")
    d.key("meta_l+spc")
    time.sleep(1.5)
    d.type("software")
    time.sleep(1.5)
    d.key("ret")
    p.until("Software", lambda u: any(w["app_id"] == STORE for w in u["windows"]), 60)
    time.sleep(5)
    d.sh("systemctl --user unset-environment KIT_INSPECT")


def go():
    t = time.monotonic()
    open_software()
    see("f0-open")
    gone = wait(lambda: not any("sources are unavailable" in str(x) for x in words()), 300, 10)
    print("source list: sentence gone =", gone, "after", round(time.monotonic() - t), "s", flush=True)
    press(find("Search apps") or starts("Search apps"), 1)
    d.type("calculator")
    time.sleep(6)
    see("f1-search")
    tile = wait(lambda: starts("Calculator"), 120, 5)
    print("buttons in search:", buttons(), flush=True)
    press(tile, 6)
    see("f2-page")
    install = wait(lambda: find("Install", "button"), 180, 5)
    time.sleep(5)
    see("f3-before-install")
    press(install, 2)
    t = time.monotonic()
    wait(lambda: find("Remove…"), 900, 10)
    time.sleep(5)
    see("f4-installed")
    global APP
    APP = next(line.split()[0] for line in listed().splitlines() if "flathub" in line)
    first = commit()
    verdict("Flathub: one press on Install installs the app and the page offers Remove…",
            APP in listed() and bool(find("Remove…")), app=APP, seconds=round(time.monotonic() - t), listed=listed(), commit=first)
    log = d.sh(f"{FP} remote-info --user --log flathub {APP} 2>&1 | grep -E 'Commit:|Date:|Runtime:' | head -12; true")
    print("source history:", log, flush=True)
    commits = [line.split()[-1] for line in log.splitlines() if line.strip().startswith("Commit:")]
    older = next((c for c in commits if not first.startswith(c) and not c.startswith(first)), None)
    # An older build, put there from the command line, so that the source has an update.
    print("downgrade:", d.sh(f"{FP} update --user -y --noninteractive --commit={older} {APP} 2>&1 | tail -4; true"), flush=True)
    old = commit()
    print("commit now", old, flush=True)
    part_update(first, old)
    part_remove()


def part_update(first, old):
    press(starts("Updates") or find("Updates"), 5)
    see("f5-updates")
    press(find("Reload") or starts("Reload"), 5)
    button = wait(lambda: find("Update", "button") or starts("Update All"), 300, 10)
    see("f6-updates-found")
    if not verdict("Flathub: Software offers the update", bool(button) and old != first, buttons=buttons(), old=old, first=first):
        return
    press(button, 3)
    see("f7-updating")
    wait(lambda: commit() != old, 600, 10)
    time.sleep(8)
    see("f8-updated")
    verdict("Flathub: one press on Update updates the app", commit() == first, commit=commit(), buttons=buttons())


def part_remove():
    press(find("Library") or starts("Library"), 4)
    see("f9-library")
    press(wait(lambda: starts("Calculator"), 60), 5)
    see("f10-page")
    press(wait(lambda: find("Remove…"), 60), 3)
    see("f11-confirm")
    confirm = [n for n in store() if n[1] == "button" and str(n[2]).startswith("Remove") and n[2] != "Remove…"]
    press(confirm[-1] if confirm else None, 3)
    wait(lambda: APP not in listed(), 180, 5)
    time.sleep(8)
    see("f12-removed")
    verdict("Flathub: Remove… and its confirmation remove the app and the page offers Install again",
            APP not in listed() and bool(find("Install", "button")), listed=listed(), buttons=buttons())
    time.sleep(60)
    see("f13-a-minute-later")
    print("a minute later, Install:", bool(find("Install", "button")), flush=True)
    press(find("Back") or starts("Back"), 4)
    see("f14-back")
    again = wait(lambda: starts("Calculator"), 30)
    if not again:
        press(find("Discover") or starts("Discover"), 3)
        press(find("Search apps") or starts("Search apps"), 1)
        d.type("calculator")
        time.sleep(6)
        again = starts("Calculator")
    press(again, 8)
    see("f15-page-again")
    print("the page opened again, Install:", bool(find("Install", "button")), flush=True)


try:
    part(p, "flathub", go)
finally:
    summary()
