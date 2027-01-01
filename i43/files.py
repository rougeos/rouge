"""Image 43: T3065 (the sidebar's places), T3070 and T3071 (a Save dialog of a program with no window)."""
import base64
import json
import os
import shlex
import sys
import time

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from h import *  # noqa: E402,F401,F403

d = D  # noqa: F821
p = boot(d)
HOME = "/home/g38/files"
PICS = r'''
python3 - <<'PY'
import struct, zlib
def png(w, h, c):
    part = lambda n, d: struct.pack(">I", len(d)) + n + d + struct.pack(">I", zlib.crc32(n + d))
    return b"\x89PNG\r\n\x1a\n" + part(b"IHDR", struct.pack(">IIBBBBB", w, h, 8, 2, 0, 0, 0)) + part(b"IDAT", zlib.compress((b"\0" + bytes(c) * w) * h)) + part(b"IEND", b"")
for folder, names in (("Documents", ("doc-a", "doc-b", "doc-c")), ("Downloads", ("down-a", "down-b", "down-c")), ("Projects", ("proj-a", "proj-b", "proj-c"))):
    import os
    os.makedirs(folder, exist_ok=True)
    for i, n in enumerate(names):
        open(f"{folder}/{n}.png", "wb").write(png(200, 150, (60 + 80 * i, 200 - 60 * i, 90)))
os.makedirs("Documents/Inside", exist_ok=True)
PY
'''
p.sh(PICS)
time.sleep(5)
PLACES = {"Documents": "doc-a.png", "Downloads": "down-a.png", "Projects": "proj-a.png"}


def fwin():
    return wins(p, FILES)[-1]


def side(name):
    return lambda n: str(n[0]).startswith("files-sidebar") and str(n[2]) == name


def open_files():
    if not wins(p, FILES):
        p.sh("busctl --user --timeout=60 call com.rougeos.Files /com/rougeos/Files org.freedesktop.Application Activate 'a{sv}' 0")
        p.until("files", lambda u: wins(p, FILES, read=False), 60)


def visit(tag, delay):
    """Right after a Files window opens, each place once, with a picture soon after the press."""
    time.sleep(delay)
    p.ui()
    say(tag, "sidebar:", [(n[0], n[2]) for n in nodes(p, FILES) if str(n[0]).startswith("files-sidebar")])
    points = {}
    for name in PLACES:
        n = find(p, FILES, side(name), read=False)
        if not n:
            p.shot(tag + "-no-sidebar")
            return verdict(f"{tag}: place {name} is in the sidebar", False)
        points[name] = at(p, FILES, n)
    good = {}
    for name, file in PLACES.items():
        t = time.monotonic()
        d.click(*points[name])
        time.sleep(0.25)
        p.shot(f"{tag}-{name}")
        got = texts(p, FILES)
        good[name] = any(file in str(x) for x in got) and not any("Loading" in str(x) for x in got)
        if not good[name]:
            say(tag, name, "says", got[:40])
    return verdict(f"T3065 {tag}: each place shows its files at the first visit", all(good.values()), got=good)


def t3065():
    open_files()
    visit("first-start", 2.5)
    # Back to the first place after the others.
    for i, delay in ((1, 0.8), (2, 4)):
        p.d.key("ctrl+w")
        time.sleep(2)
        open_files()
        visit(f"window-again-{i}", delay)
    for i, delay in ((1, 1), (2, 5)):
        quit_(p, FILES)
        time.sleep(3)
        open_files()
        visit(f"after-quit-{i}", delay)
    # Coming back: another app in front, files changed meanwhile, then Files.
    for i in (1, 2):
        launch(p, "settings", SETTINGS, settle=3)
        p.sh(f"cp Documents/doc-a.png Documents/new-{i}.png")
        time.sleep(3)
        p.dock(FILES)
        time.sleep(1.5)
        visit(f"back-{i}", 0)
        p.ui()
        front_tree = texts(p, FILES)
        quit_(p, SETTINGS) if wins(p, SETTINGS)[-1:] and wins(p, SETTINGS)[-1]["focused"] else None
    quit_(p, FILES) if wins(p, FILES) else None


ASK = open("os/tests/dialogs-guest.py").read().split("APP = r'''", 1)[1].split("'''", 1)[0]
d.call("root", f"mkdir -p /run/g7; echo {base64.b64encode(ASK.encode()).decode()} | base64 -d > /run/g7/ask.py; chmod 644 /run/g7/ask.py")


def ask(token, name, folder="Documents"):
    """A program with no window asks for a place to save."""
    job = json.dumps({"method": "SaveFile", "token": token, "options": {"current_name": name, "current_folder": f"{HOME}/{folder}"}})
    p.sh(f"systemd-run --user --quiet --collect --unit=i43-{token} sh -c {shlex.quote(f'timeout 500 python3 /run/g7/ask.py {shlex.quote(job)} > $XDG_RUNTIME_DIR/{token}.log 2>&1')}")
    p.until("the dialog", lambda u: wins(p, FILES, read=False) and find(p, FILES, lambda n: str(n[2]) == "Cancel", read=False), 60)
    time.sleep(2.5)
    p.ui()


def answer(token):
    return p.sh(f"cat $XDG_RUNTIME_DIR/{token}.log; true", check=False)


def buttons(tag):
    p.ui()
    w = fwin()
    got = {}
    for n in nodes(p, FILES):
        if n[1] == "button" and str(n[2]) in ("Cancel", "Save", "Browse", "Open") and n[3]:
            x, y, wd, h = n[3]
            got[str(n[2])] = [w["x"] + x, w["y"] + y, wd, h]
    say(tag, "window", [w["x"], w["y"], w["width"], w["height"]], "buttons (screen)", got)
    return w, got


def browse(tag):
    p.shot(tag + "-small")
    w, got = buttons(tag + " before Browse")
    n = find(p, FILES, lambda n: str(n[2]) == "Browse" or str(n[0]).endswith("browse"))
    if not n:
        say("no Browse:", [(x[0], x[1], x[2]) for x in nodes(p, FILES)][:80])
        raise LookupError("Browse")
    d.click(*at(p, FILES, n))
    time.sleep(3)
    p.shot(tag + "-browse")
    w, got = buttons(tag + " after Browse")
    good = all(k in got and got[k][0] >= 0 and got[k][1] >= 0 and got[k][0] + got[k][2] <= 1280 and got[k][1] + got[k][3] <= 800 for k in ("Cancel", "Save"))
    verdict(f"T3070 {tag}: Cancel and Save are on the screen after Browse", good, window=[w["x"], w["y"], w["width"], w["height"]], buttons=got)
    say("focused:", [(x[0], x[1], x[2]) for x in nodes(p, FILES) if "focused" in (x[4] or [])])
    say("picked:", [(x[0], x[2]) for x in nodes(p, FILES) if "selected" in (x[4] or [])])


def close_dialog():
    if wins(p, FILES):
        d.key("esc")
        time.sleep(2)


def gone():
    end = time.monotonic() + 15
    while time.monotonic() < end and wins(p, FILES):
        time.sleep(1)
    return not wins(p, FILES)


def check_saved(token, name, folder, tag):
    log = answer(token)
    have = p.sh(f"cat {shlex.quote(folder + '/' + name)}; ls -la {shlex.quote(folder)}; true", check=False)
    good = '"code": 0' in log and f"{HOME}/{folder}/{name}" in log and have.startswith(token)
    verdict(f"T3071 {tag}: saved as {folder}/{name}", good and gone(), answer=log[-300:], folder=have[-300:])


def t3071():
    for i in (1, 2, 3):
        tok = f"ret{i}"
        ask(tok, f"saved-{i}.txt")
        browse(tok)
        d.key("ret")
        time.sleep(3)
        p.shot(tok + "-returned")
        check_saved(tok, f"saved-{i}.txt", "Documents", f"Return with nothing picked, try {i}")
        close_dialog()
    for i in (1, 2):
        tok = f"file{i}"
        ask(tok, f"beside-file-{i}.txt")
        browse(tok)
        row = find(p, FILES, lambda n: str(n[2]) == "doc-b.png" and str(n[0]) and "sidebar" not in str(n[0]))
        d.click(*at(p, FILES, row))
        time.sleep(1)
        p.shot(tok + "-picked")
        p.ui()
        say("name field:", [(x[0], x[2]) for x in nodes(p, FILES) if x[1] in ("textbox", "textinput", "searchbox")])
        d.key("ret")
        time.sleep(3)
        p.shot(tok + "-returned")
        log = answer(tok)
        say(tok, "answer:", log[-400:], "dialog open:", bool(wins(p, FILES)), "words:", texts(p, FILES)[:30] if wins(p, FILES) else [])
        say("folder:", p.sh("ls Documents; head -c 60 Documents/doc-b.png | od -c | head -2", check=False))
        close_dialog()
        say("after Escape:", answer(tok)[-200:])
    for i in (1, 2):
        tok = f"dir{i}"
        ask(tok, f"in-folder-{i}.txt")
        browse(tok)
        row = find(p, FILES, lambda n: str(n[2]) == "Inside")
        d.click(*at(p, FILES, row))
        time.sleep(1)
        d.key("ret")
        time.sleep(3)
        p.shot(tok + "-went-in")
        log = answer(tok)
        open_ = bool(wins(p, FILES))
        verdict(f"T3071 Return with a folder picked goes into it and saves nothing, try {i}", open_ and '"answered"' not in log, answer=log[-200:])
        d.key("ret")
        time.sleep(3)
        check_saved(tok, f"in-folder-{i}.txt", "Documents/Inside", f"a second Return inside the folder, try {i}")
        close_dialog()
    # Escape and the Cancel button still cancel.
    for i, how in ((1, "esc"), (2, "button")):
        tok = f"cancel{i}"
        ask(tok, f"never-{i}.txt")
        browse(tok)
        if how == "esc":
            d.key("esc")
        else:
            n = find(p, FILES, bytext("Cancel", "button"))
            d.click(*at(p, FILES, n))
        time.sleep(3)
        log = answer(tok)
        verdict(f"Cancel by {how} after Browse saves nothing", '"code": 1' in log and gone() and "never" not in p.sh("ls Documents"), answer=log[-200:])


for name, fn in (("t3065", t3065), ("t3071", t3071)):
    part(p, name, fn)
summary()
