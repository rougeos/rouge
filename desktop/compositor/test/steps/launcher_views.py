"""The launcher's panel shows the apps or the list of shortcuts, each at its own key (T741, launcher.rs)."""
import json
import os
import socket
import time

SECONDS = (7, 7)  # pixman and gles on a hosted runner

BAR, PANEL = "org.rouge.Shell.menu-bar", "org.rouge.Shell.launcher"
LOGO, SHIFT, SPACE, SLASH, KEY_A, TAB = 125, 42, 57, 53, 30, 15
APPS, LIST = (0xCC, 0x22, 0x22), (0x22, 0x44, 0xCC)
PICTURE = 0.6
BUTTON = 600


def step(hc, renderer, target, work):
    rt = os.path.join(work, f"{renderer}-launcher-views")
    folder = os.path.join(rt, "shell.d")
    os.makedirs(folder, 0o700)
    probe = os.path.abspath(os.path.join(target, "examples", "probe-client"))
    path = os.path.join(rt, "bar.sock")
    listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    listener.bind(path)
    listener.listen(4)
    with open(os.path.join(folder, "bar.shell"), "w") as f:
        f.write(f"command = {probe} --connect {path}\nfeed = yes\nlauncher = {PANEL}\n")
    comp, ctl, cenv, log = hc.start(renderer, target, rt, f"wayland-launcher-views-{renderer}",
                                    {"ROUGE_COMPOSITOR_TEST_INPUT": "1", "ROUGE_COMPOSITOR_TEST_OPENING_MS": str(int(PICTURE * 5000))}, ("--shell-folders", folder))
    bar = window = None
    say = lambda ok, what: hc.check(ok, f"{renderer}: {what} (T741)")

    def key(code, *states):
        for s in states or ("press", "release"):
            hc.told_to(ctl, {"cmd": "test_key", "code": code, "state": s})

    def apps_key():
        key(LOGO, "press"), key(SPACE), key(LOGO, "release")

    def list_key():
        key(LOGO, "press"), key(SHIFT, "press"), key(SLASH), key(SHIFT, "release"), key(LOGO, "release")

    def now():
        r = hc.ask(ctl, {"cmd": "launcher"})["launcher"]
        return r["open"], r["view"], r["turns"]

    def told():
        """Each state of the panel that the piece was told, once."""
        out = []
        for v in (json.loads(l) for l in json.loads(bar("feed"))["lines"]):
            if "launcherView" in v and (not out or out[-1] != (v["launcher"], v["launcherView"])):
                out.append((v["launcher"], v["launcherView"]))
        return out

    def shows(color):
        of = lambda: hc.pixel(hc.png_rgba(hc.ask(ctl, {"cmd": "picture"})["png"])[2], hc.SIZE[0] // 2, hc.SIZE[1] // 2)
        return bool(hc.wait_for(lambda: hc.close(of(), color), 2))

    def paints(color):
        bar(f"layer-draw {PANEL} 200 120 {'%02x%02x%02x' % color}")

    def says(n=None):
        """That the view it was told last is drawn."""
        lines = [json.loads(l) for l in json.loads(bar("feed"))["lines"]]
        n = next(l["launcherViews"] for l in reversed(lines) if "launcherViews" in l) if n is None else n
        bar("feed-write " + (json.dumps({"launcher": "drawn", "n": n}) + "\n").encode().hex())
        # (Read by the time the next question is answered.)
        now()

    def draws(color):
        paints(color)
        says()

    def opens(within):
        t = time.monotonic()
        return hc.wait_for(lambda: now()[0], within, 0.01) and time.monotonic() - t

    def button():
        for s in ("press", "release"):
            hc.told_to(ctl, {"cmd": "test_button", "x": BUTTON, "y": 10, "state": s})

    def asks(view):
        bar("feed-write " + (json.dumps({"launcher": "open", "view": view}) + "\n").encode().hex())

    keys = lambda p: int(p("keys").split()[1])
    try:
        bar = hc.ShellProbe(listener)
        bar(f"layer {BAR} top 0 28 222222 anchor=tlr exclusive=28 keyboard=none")
        bar(f"layer {PANEL} overlay 200 120 cc2222 anchor=t margin=50 keyboard=exclusive")
        window = hc.Probe(target, cenv)
        window("toplevel 300 200 3355aa")
        hc.ask(ctl, {"cmd": "test_motion", "x": 2, "y": 2})
        hc.wait_for(lambda: window("kfocus") == "kfocus main", 3)

        # The list's key: the piece hears of it, and the panel comes with its picture.
        n = len(told())
        list_key()
        waits, heard = now(), hc.wait_for(lambda: told()[n:] == [("closed", "shortcuts")], PICTURE / 2, 0.01)
        draws(LIST)
        came, first = now(), hc.ask(ctl, {"cmd": "picture"})["launcher_frames"]
        say(waits == (False, "shortcuts", True) and heard and came == (True, "shortcuts", False) and shows(LIST),
            f"the panel is told to show the list, and comes with it: {waits}, {told()[n:]}, {came}, {first} frames")

        # Each key goes to its own from the other, and puts its own away.
        apps_key()
        turned = now()
        draws(APPS)
        say(turned == (True, "apps", False) and shows(APPS) and told()[-1] == ("opened", "apps"), f"the launcher's key turns the list into the apps: {turned}, {told()[n:]}")
        list_key()
        back = now()
        draws(LIST)
        list_key()
        say(back == (True, "shortcuts", False) and now() == (False, "apps", False) and window("kfocus") == "kfocus main",
            f"and the list's key back, and then away: {back}, {now()}, {window('kfocus')}")

        # Away, it is drawn with the apps again before the launcher's key shows it.
        apps_key()
        waits = now()
        draws(APPS)
        say(waits == (False, "apps", True) and now() == (True, "apps", False), f"the launcher's key right after the list: not before the apps are drawn: {waits}, {now()}")
        apps_key()
        apps_key()
        say(now() == (True, "apps", False), f"and at once when they are: {now()}")
        apps_key()

        # Another picture comes before it: the caret that went with the keyboard.
        list_key()
        paints(APPS)
        time.sleep(0.1)
        early = now()
        says(0)
        old = now()
        draws(LIST)
        say(early == old == (False, "shortcuts", True) and now() == (True, "shortcuts", False) and shows(LIST),
            f"a picture that is not said to be the list is not taken for it: {early}, an older one said {old}, then {now()}")
        list_key()
        draws(APPS)

        # A piece that draws nothing.
        list_key()
        took = opens(2)
        say(took and PICTURE * 0.7 < took < PICTURE + 0.5, f"without a picture it comes as it is after {PICTURE} s: {took}")
        list_key()
        draws(APPS)

        # Typed before the picture is there.
        n = keys(window), keys(bar)
        list_key()
        mid = keys(window)
        key(KEY_A)
        say(now()[:2] == (True, "shortcuts") and keys(window) == mid and keys(bar) == n[1] + 1, f"a letter typed before its picture is the panel's: {now()}, the window's keys {mid} then {keys(window)}, the panel's {n[1]} then {keys(bar)}")
        list_key()
        draws(APPS)

        # A press before the picture is there: the panel does not come over what is pressed.
        list_key()
        button()
        gone = now()
        say(gone == (False, "apps", False) and not opens(PICTURE + 0.3), f"a press before its picture is the end of it: {gone}, {now()}")
        draws(APPS)

        # The panel's own button.
        key(KEY_A)
        asks("shortcuts")
        time.sleep(0.2)
        none = now()
        button()
        asks("shortcuts")
        hc.wait_for(lambda: now()[1] == "shortcuts", 2, 0.01)
        draws(LIST)
        came = now()
        # (The panel has this key: the piece's last press.)
        key(TAB)
        asks("shortcuts")
        time.sleep(0.2)
        stays = now()
        key(TAB)
        asks("apps")
        turned = hc.wait_for(lambda: now() == (True, "apps", False), 2, 0.01)
        say(none == (False, "apps", False) and came == stays == (True, "shortcuts", False) and turned,
            f"the panel's own button goes to the other, for a press on it: {none}, {came}, the same asked for again {stays}, then {now()}")
        draws(APPS)

        # A press outside.
        list_key()
        draws(LIST)
        hc.told_to(ctl, {"cmd": "test_button", "x": 5, "y": hc.SIZE[1] - 5, "state": "press"})
        hc.told_to(ctl, {"cmd": "test_button", "x": 5, "y": hc.SIZE[1] - 5, "state": "release"})
        say(now() == (False, "apps", False) and hc.wait_for(lambda: told()[-1] == ("closed", "apps"), 2), f"a press outside puts the list away, and the next picture is the apps': {now()}, {told()[-1]}")
        draws(APPS)

        # No panel yet: the key waits for it, and the other key changes what it is to be.
        bar(f"layer-unmap {PANEL}")
        list_key()
        waits = now()
        bar(f"layer-map {PANEL} 200 120 cc2222")
        draws(LIST)
        say(waits == (False, "shortcuts", False) and opens(2) and now()[1] == "shortcuts" and shows(LIST), f"with no panel yet the list's key waits for it: {waits}, {now()}")
        list_key()
        bar(f"layer-unmap {PANEL}")
        list_key()
        apps_key()
        other = now()
        bar(f"layer-map {PANEL} 200 120 cc2222")
        says()
        say(other == (False, "apps", False) and opens(2) and now()[1] == "apps", f"and the last key counts: {other}, {now()}")
        apps_key()

        # Locked: nothing.
        hc.ask(ctl, {"cmd": "lock"})
        hc.stage_is(ctl, "locked")
        list_key()
        time.sleep(PICTURE + 0.2)
        say(now() == (False, "apps", False), f"nothing of it on a locked screen: {now()}")
        hc.ask(ctl, {"cmd": "unlock"})
        hc.stage_is(ctl, "open")
    finally:
        for p in (window, bar):
            if p:
                p.close()
        listener.close()
        hc.stop(comp, log)
