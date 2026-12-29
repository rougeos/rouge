#!/usr/bin/env python3
"""TEMPORARY (T2644): what Orca says, with its keys from our compositor, at the places of the second round."""
import importlib.util, os, shutil, signal, subprocess, sys, tempfile, time, traceback

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
APPS = os.path.join(KIT, "..", "desktop", "apps")
spec = importlib.util.spec_from_file_location("orca_walk", os.environ["ORCA_WALK"])
O = importlib.util.module_from_spec(spec)
spec.loader.exec_module(O)
for folder in (os.path.join(KIT, "tests", "lib"), HERE, *(os.path.join(APPS, a, "test") for a in ("shell-launcher", "shell-controls", "shell-questions", "shell-dock", "installer"))):
    sys.path.insert(0, os.path.abspath(folder))
from compositor import COMPOSITOR, ask, wait_for  # noqa: E402
from kitapp import App, find  # noqa: E402

TAB, ENTER, SPACE, SHIFT, CTRL, LOGO, ESC, F3, N, A, UP, LEFT, RIGHT, DOWN, HOME, END, M, D = 15, 28, 57, 42, 29, 125, 1, 61, 49, 30, 103, 105, 106, 108, 102, 107, 50, 32


def heard_keys():
    return open("/tmp/bus.log", errors="replace").read().count("member=KeyEvent")


def done(w):
    print(f"READER {w.place}: KeyEvent signals so far {heard_keys()}", flush=True)
    w.end()
    shutil.copy(w.debug, os.path.join(O.OUT, f"{w.place}.debug.log"))


def walker(w, key):
    def step(what, act, wait=1.8):
        w.do(what, act, wait)
    def press(code, what, held=(), wait=1.8):
        def act():
            for h in held:
                key(h, "press")
            key(code)
            for h in reversed(held):
                key(h, "release")
        w.do(what, act, wait)
    return step, press


def choice(control, chosen):
    name = f"{control}-{len([c for c in chosen.split(',') if c])}chosen"
    place = tempfile.mkdtemp(prefix="so-")
    env = dict(os.environ, XDG_RUNTIME_DIR=place, ROUGE_COMPOSITOR_TEST_INPUT="1")
    env.pop("WAYLAND_DISPLAY", None)
    log = open(os.path.join(O.OUT, f"{name}.compositor.log"), "w")
    comp = subprocess.Popen([COMPOSITOR, "--headless", "--size", "1100x800", "--renderer", "pixman", "--socket", "walk", "--control",
                             "--no-shell-folders", "--wallpaper", "none"], env=env, stdout=log, stderr=log)
    ctl, app = os.path.join(place, "walk.control"), None
    try:
        wait_for(lambda: os.path.exists(ctl))
        app = App(bundle=os.path.join(HERE, "app", "dist", "listened.mjs"), size="700x560", cwd=KIT,
                  env={"XDG_RUNTIME_DIR": place, "WAYLAND_DISPLAY": "walk", "XDG_CURRENT_DESKTOP": "Rouge", "KIT_CHOICE": control, "KIT_CHOSEN": chosen})
        app.wait_first_frame(30)
        app.wait_sockets()
        time.sleep(2)
        w = O.Walk(name, {"WAYLAND_DISPLAY": "walk", "XDG_RUNTIME_DIR": place})
        key = lambda code, state=None: ask(ctl, {"cmd": "test_key", "code": code, **({"state": state} if state else {})})
        step, press = walker(w, key)
        ahead, back = (RIGHT, LEFT) if control == "grid" else (DOWN, UP)
        press(TAB, "Tab (to the button before)")
        press(TAB, "Tab into it")
        press(ahead, "first arrow")
        press(ahead, "second arrow")
        press(back, "arrow back")
        press(TAB, "Shift-Tab out", (SHIFT,))
        press(TAB, "Tab back")
        press(ahead, "Shift-arrow", (SHIFT,))
        press(TAB, "Shift-Tab out, two chosen", (SHIFT,))
        press(TAB, "Tab back, two chosen")
        press(A, "Select All", (LOGO,))
        press(TAB, "Shift-Tab out, all chosen", (SHIFT,))
        press(TAB, "Tab back, all chosen")
        done(w)
    finally:
        if app:
            app.stop()
        comp.send_signal(signal.SIGTERM)
        comp.wait(10)


def question(how):
    import questions as Q
    from shell import window
    q = Q.Questions("rouge-flatpak-ceiling 1\nask files\nask notifications\nask microphone\n")
    d = q.d
    try:
        wait_for(lambda: d.node("menu-bar-clock"), 30), wait_for(lambda: q.service.watcher, 10)
        q.opened.append(window(d.ours))
        wait_for(q.focused, 10)
        w = O.Walk(f"question-{how}", d.ours)
        step, press = walker(w, d.key)
        risks = dict(maker="not_confirmed", publisher=None, risks=["maker-not-confirmed", "unknown-source"], source="")
        if how == "alone":
            step("one thing asked alone, with warnings", lambda: q.service.ask(Q.question("2", kind="alone", maker="not_confirmed", risks=["maker-not-confirmed"], permissions=[{"word": "microphone", "on": False, "reason": "For calls"}])), 4)
            press(N, "Control-Command-N", (CTRL, LOGO), 3)
        elif how == "plain":
            token = q.token()
            step("a plain question of an app that runs, asked for by a press", lambda: q.service.ask(Q.question("2", token, running=True)), 5)
        elif how == "asked":
            token = q.token()
            step("a question with warnings, asked for by a press", lambda: q.service.ask(Q.question("2", token, **risks)), 5)
        else:
            step("a question with warnings comes by itself", lambda: q.service.ask(Q.question("2", **risks)), 5)
            press(N, "Control-Command-N", (CTRL, LOGO), 3)
        w.show("the card")
        for i in range(5):
            press(TAB, f"Tab {i + 1}")
        press(TAB, "Shift-Tab", (SHIFT,))
        press(ESC, "Escape")
        done(w)
    finally:
        q.stop("listen-question")


def column():
    from column import Column
    from shell import window
    from upower import UPower
    upower = UPower()
    upower.start()
    import column as col
    made = col.Desktop
    col.Desktop = lambda bundle, env, **more: made(bundle, {**env, "DBUS_SYSTEM_BUS_ADDRESS": upower.address}, **more)
    c = Column(services=True)
    d = c.d
    try:
        wait_for(lambda: d.node("menu-bar-clock"), 30)
        c.opened.append(window(d.ours))
        wait_for(d.focused, 10)
        w = O.Walk("column", d.ours)
        step, press = walker(w, d.key)
        press(N, "Control-Command-N", (CTRL, LOGO), 4)
        w.show("the column")
        for i in range(4):
            press(RIGHT, f"Right {i + 1}")
        press(TAB, "Tab")
        press(TAB, "Shift-Tab", (SHIFT,))
        press(ESC, "Escape")
        press(N, "Control-Command-N again", (CTRL, LOGO), 4)
        press(ESC, "Escape")
        press(ESC, "Control-Escape", (CTRL,))
        for i in range(10):
            if d.node("control-center"):
                break
            press(RIGHT, f"Right along the bar {i + 1}", wait=2.5)
        w.show("the column from the bar")
        press(DOWN, "Down into it", wait=3)
        press(ESC, "Escape")
        press(ESC, "Escape")
        done(w)
    finally:
        c.stop("listen-column")
        upower.close()


def dock():
    import dock as K

    def downloads(desktop):
        for name in ("first.txt", "second.txt"):
            with open(os.path.join(desktop.downloads(), name), "w") as f:
                f.write("x")

    d = K.Dock(downloads=downloads)
    try:
        wait_for(d.is_there, 40)
        other = d.open(K.OTHER)
        notes = d.open(K.NOTES, "-first")
        wait_for(lambda: d.front() == K.NOTES, 5)
        d.hold(LOGO, M)
        time.sleep(2)
        w = O.Walk("dock", d.ours)
        step, press = walker(w, d.key)
        press(F3, "Control-F3", (CTRL,), 3)
        w.show("the dock with the keyboard")
        for i in range(9):
            press(RIGHT, f"Right {i + 1}")
        press(LEFT, "Left")
        press(HOME, "Home")
        press(RIGHT, "Right to the first app")
        press(UP, "Up (the item's menu)", wait=2.5)
        press(DOWN, "Down in the menu")
        press(ESC, "Escape")
        press(D, "d (to Downloads)")
        press(ENTER, "Return on the folder", wait=3)
        w.show("the folder open")
        press(RIGHT, "Right in the folder")
        press(TAB, "Tab in the folder")
        press(ESC, "Escape", wait=2.5)
        press(UP, "Up (the folder's menu)", wait=2.5)
        press(ESC, "Escape")
        press(ESC, "Escape out of the dock", wait=2.5)
        press(F3, "Control-F3 again", (CTRL,), 3)
        press(F3, "Control-F3 to leave", (CTRL,), 3)
        done(w)
        other.close()
        notes.close()
    finally:
        d.stop("listen-dock")


def installer(how):
    import check as I
    place = tempfile.mkdtemp(prefix="in-")
    env = dict(os.environ, XDG_RUNTIME_DIR=place, ROUGE_COMPOSITOR_TEST_INPUT="1")
    env.pop("WAYLAND_DISPLAY", None)
    log = open(os.path.join(O.OUT, f"installer-{how}.compositor.log"), "w")
    comp = subprocess.Popen([COMPOSITOR, "--headless", "--size", "1100x800", "--renderer", "pixman", "--socket", "walk", "--control",
                             "--no-shell-folders", "--wallpaper", "none"], env=env, stdout=log, stderr=log)
    ctl = os.path.join(place, "walk.control")
    wait_for(lambda: os.path.exists(ctl))

    class Stick(I.Stick):
        def run(self):
            self.a = App(bundle=I.BUNDLE, size=None, cwd=I.APP, n=self.n,
                         env={"ROUGE_SETUP": "stick", "ROUGE_INSTALLER_SOCKET": self.relay.path, "XDG_RUNTIME_DIR": place, "WAYLAND_DISPLAY": "walk"})
            self.a.wait_first_frame(30)
            self.a.wait_sockets()

    s = Stick(ending={"failed": "failed_late"}.get(how, "installed"), seconds=25)
    try:
        if how == "nokeys":
            s.relay.ends = {"protection": "failed", "protection_note": {"code": "windows_would_not_start", "names": {}, "sentence": "Not shown."}}
        time.sleep(2)
        w = O.Walk(f"installer-{how}", {"WAYLAND_DISPLAY": "walk", "XDG_RUNTIME_DIR": place})
        key = lambda code, state=None: ask(ctl, {"cmd": "test_key", "code": code, **({"state": state} if state else {})})
        step, press = walker(w, key)

        def on(id):
            return "focused" in ((find(s.a.tree(), id) or {}).get("states") or [])

        def tab_to(id):
            for i in range(14):
                if on(id):
                    return
                press(TAB, f"Tab (to {id})", wait=1.2)

        tab_to("installer-continue")
        press(SPACE, "Space on Continue", wait=3)
        tab_to("installer-choose-11")
        press(SPACE, "Space on the empty disk", wait=5)
        w.show("the last question")
        for i in range(3):
            press(TAB, f"Tab {i + 1} on the last question")
        tab_to("installer-erase")
        press(SPACE, "Space on Erase and Install", wait=5)
        w.show("the progress")
        press(TAB, "Tab on the progress")
        step("waiting while it installs", lambda: s.comes("installer-failed" if how == "failed" else "installer-installed", 400), 5)
        step("waiting on the end page", lambda: None, 3)
        w.show("the end page")
        for i in range(3):
            press(TAB, f"Tab {i + 1} on the end page")
        done(w)
    finally:
        s.stop()
        comp.send_signal(signal.SIGTERM)
        comp.wait(10)


PLACES = {"question-plain": lambda: question("plain"), "question-alone": lambda: question("alone"), "question-unasked": lambda: question("unasked"), "question-asked": lambda: question("asked"), "column": column, "dock": dock,
          **{f"installer-{h}": (lambda h=h: installer(h)) for h in ("keys", "nokeys", "failed")},
          **{f"{c}-{n}": (lambda c=c, v=v: choice(c, v)) for c in ("table", "list", "grid") for n, v in (("none", ""), ("one", "cedar"), ("two", "bravo,delta"))}}

try:
    PLACES[sys.argv[1]]()
except Exception:  # noqa: BLE001
    print(f"BROKEN {sys.argv[1]}: {traceback.format_exc()[-1200:]}", flush=True)
os._exit(0)
