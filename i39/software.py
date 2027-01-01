"""T851 on image 39: Install does what it says, no room is said with its second sentence, and what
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
p = Steps(start(d, SIZE).d)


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


def to_the_page():
    r = d.call("root", "python3 -I /run/g7/repo.py serve 2>&1 | tail -4", timeout=700)
    print("repository:", r, flush=True)
    print("source:", d.sh("systemd-run --user --quiet --collect --pipe --wait python3 -I /run/g7/software-guest.py fetch 2>&1 | tail -2")[-400:], flush=True)
    d.sh("systemctl --user set-environment KIT_INSPECT=$XDG_RUNTIME_DIR/app/com.rougeos.Store/inspect.sock")
    d.key("meta_l+spc")
    time.sleep(1.5)
    d.type("software")
    time.sleep(1.5)
    d.key("ret")
    p.until("Software", lambda u: any(w["app_id"] == STORE for w in u["windows"]), 60)
    time.sleep(6)
    d.sh("systemctl --user unset-environment KIT_INSPECT")
    see("s0-open")
    press(find("Search apps") or starts("Search apps"), 1)
    d.type("aardvark")
    time.sleep(4)
    see("s1-search")
    press(wait(lambda: starts("Aardvark Keeper"), 60), 5)
    see("s2-page")
    choose = find("Choose a Source") or starts("Choose a Source")
    if choose:
        print("the page asks for a source first", flush=True)
        press(choose, 2)
        press(find("A test source") or starts("A test source"), 5)
        see("s2c-chosen")
    install = wait(lambda: find("Install", "button"), 60)
    see("s2d-before-install")
    verdict(f"{SIZE}: the app's page offers one Install button",
            bool(install) and len([n for n in store() if n[2] == "Install" and n[1] == "button"]) == 1,
            words=words()[:60], room=room())
    return install


def normal():
    install = to_the_page()
    press(install, 1)
    t = time.monotonic()
    wait(lambda: find("Remove…"), 180)
    seconds = round(time.monotonic() - t)
    see("s3-installed")
    ok = installed()
    verdict("8G: one press on Install installs the app and the page then offers Remove…",
            ok and bool(find("Remove…")) and not find("Install", "button"), seconds=seconds, installed=ok)
    buttons = [n[2] for n in store() if n[1] in ("button", "link")]
    print("buttons on the installed app's page:", buttons, flush=True)
    verdict("8G: Software's page of the installed app has a way to open it", any(str(b).startswith("Open") for b in buttons), buttons=buttons)
    press(find("Library") or starts("Library"), 3)
    see("s4-library")
    tile = starts("Aardvark Keeper")
    print("Library tile:", tile, [n[2] for n in store() if n[1] in ("button", "link")], flush=True)
    if tile:
        press(tile, 4)
        see("s4b-from-library")
    opener = find("Open", "button")
    if opener:
        press(opener, 5)
        verdict("8G: Open in Software starts it", bool(wait(lambda: window(KEEPER), 30)))
    d.key("ctrl+w")
    p.until("Software closed", lambda u: not any(w["app_id"] == STORE for w in u["windows"]), 30)
    d.key("meta_l+spc")
    time.sleep(1.5)
    d.type("aardvark")
    time.sleep(2)
    d.shot("s5-launcher")
    d.key("ret")
    wait(lambda: window(KEEPER), 15)
    time.sleep(3)
    d.shot("s6-first-start")
    if not window(KEEPER):
        button = p.shell_named(lambda n: n[1] == "button" and n[2] == "Open")
        print("the question at a first start:", [n[2] for n in p.u["shell"] if n[2]][-14:], flush=True)
        if button:
            p.press_shell(button)
        wait(lambda: window(KEEPER), 40)
        time.sleep(3)
    d.shot("s7-started")
    verdict("8G: the installed app starts from the launcher", bool(window(KEEPER)), window=window(KEEPER))


def small():
    install = to_the_page()
    for number in (1, 2):
        press(install, 1)
        said = wait(lambda: NOROOM in words() or any("couldn" in str(x) for x in words()), 180)
        time.sleep(3)
        see(f"s3-no-room-{number}")
        install = find("Install", "button")
        message = [x for x in words() if "space" in str(x) or "couldn" in str(x)]
        verdict(f"2G press {number}: too little room is said with both sentences, Install stays, nothing installed",
                NOROOM in words() and bool(install) and not installed(), said=message, install_stays=bool(install),
                installed=installed(), room=room(),
                service=d.call("root", "journalctl -b -o cat --no-pager | grep -a 'install org.rouge.Test.Keeper' | tail -2")["out"].strip()[-300:])
        if not install:
            break


try:
    part(p, "software " + SIZE, small if SIZE == "2G" else normal)
finally:
    summary()
