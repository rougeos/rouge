"""T2878: an app that shows a loading window, closes it, shows another, closes that and then opens its
own, as the Minecraft launcher does, all from one connection (an X11 app's bridge is one connection for
all its windows). While the person's start from the desktop stands, each takes the keyboard from the
window that got it back in between. Not once the person has pressed something, nor long after, nor for
an app that nobody started."""
import os
import socket
import time

SECONDS = (80, 0)

APP = "org.example.Game"
# How long a press counts in this check: less than the loading takes.
SHORT = 2.0
# How long a start counts (activation.rs, START_LIFE).
START = 60


def step(hc, renderer, target, work):
    # (Who has the keyboard is the same with either.)
    if renderer == "gles":
        return
    rt = os.path.join(work, f"{renderer}-loading-windows")
    folder, entries = (os.path.join(rt, d) for d in ("shell.d", "entries"))
    for d in (rt, folder, entries):
        os.mkdir(d, 0o700)
    open(os.path.join(entries, APP + ".desktop"), "w").close()
    probe = os.path.abspath(os.path.join(target, "examples", "probe-client"))
    path = os.path.join(rt, "desk.sock")
    listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    listener.bind(path)
    listener.listen(4)
    with open(os.path.join(folder, "desk.shell"), "w") as f:
        f.write(f"command = {probe} --connect {path}\nfeed = yes\napps = yes\n")
    env = {"ROUGE_COMPOSITOR_TEST_INPUT": "1", "ROUGE_COMPOSITOR_TEST_PRESS_MS": str(int(SHORT * 1000))}
    comp, ctl, cenv, log = hc.start(renderer, target, rt, "loading-windows", env, ("--shell-folders", folder))
    boxes, probes = [], []

    def windows():
        return [w for w in hc.ask(ctl, {"cmd": "windows"})["windows"] if w["mapped"]]

    def check(ok, what):
        hc.check(ok, f"{renderer}: {what} (T2878)")

    def click(x, y):
        hc.ask(ctl, {"cmd": "test_click", "x": x, "y": y})

    def press_on_own():
        """The person presses in their maximized window, low in a corner that no other covers."""
        click(20, 580)
        check(bool(hc.wait_for(lambda: has_keyboard(own), 5)), "the person is in their own window (set-up)")

    def has_keyboard(i):
        return any(w["id"] == i and w["focused"] for w in windows())

    def start():
        """As the launcher does, at the person's press: a token that names the app."""
        before = int(desk("pointer").split()[3])
        click(10, 10)
        hc.check(bool(hc.wait_for(lambda: int(desk("pointer").split()[3]) > before, 5)), f"{renderer}: the bar has the press (set-up) (T2878)")
        desk(f"token last {APP}")

    def bridge():
        """The app's one connection, in its sandbox."""
        n = len(boxes)
        box = hc.Sandbox(rt, f"box-{n}", os.path.join(rt, "loading-windows"), engine="org.flatpak", app=APP, instance=str(n))
        boxes.append(box)
        p = hc.Probe(target, dict(cenv, WAYLAND_DISPLAY=box.path))
        probes.append(p)
        p("asked off")
        return p

    def shows(p, name):
        """One more window of the app's, with no token: what it is once it has the keyboard or asks."""
        before = {w["id"] for w in windows()}
        p(f"toplevel 250 100 aa5533 app={name}")
        new = lambda: next((w for w in windows() if w["id"] not in before), None)
        hc.wait_for(lambda: new() and (new()["focused"] or new()["attention"]), 2)
        return new()

    def closes(p):
        count = len(windows())
        p("close")
        check(bool(hc.wait_for(lambda: len(windows()) < count, 5)), "the window is gone (set-up)")

    def in_front(w):
        return bool(w and w["focused"] and not w["attention"] and windows()[-1]["id"] == w["id"])

    def behind(w):
        return bool(w and w["attention"] and not w["focused"] and has_keyboard(own) and windows()[-1]["id"] == own)

    def clear():
        """All of the app's are gone, and the person is in their own window."""
        for p in list(probes[1:]):
            p.close()
            probes.remove(p)
        check(bool(hc.wait_for(lambda: len(windows()) == 1, 5)), "the app is gone (set-up)")
        press_on_own()

    try:
        desk = hc.ShellProbe(listener)
        desk("layer bar top 800 28 336699 anchor=tlr")
        person = hc.Probe(target, cenv)
        probes.append(person)
        person("toplevel 300 200 33aa55 maximized")
        own = windows()[-1]["id"]

        # The sequence as measured.
        clear()
        start()
        app = bridge()
        w = shows(app, "minecraft-launcher")
        check(in_front(w), f"the loading window is in front: {w}")
        time.sleep(SHORT + 0.5)
        closes(app)
        check(bool(hc.wait_for(lambda: has_keyboard(own), 2)), "and the keyboard goes back as it closes")
        w = shows(app, "minecraft-launcher")
        check(in_front(w), f"a second loading window is in front: {w}")
        closes(app)
        w = shows(app, "Minecraft-Launcher")
        check(in_front(w), f"the app's own window, after two loading windows, is in front: {w}")

        # The person goes elsewhere between two of them.
        clear()
        start()
        app = bridge()
        shows(app, "minecraft-launcher")
        closes(app)
        press_on_own()
        w = shows(app, "minecraft-launcher")
        check(behind(w), f"after a press elsewhere the next window is behind: {w}")
        closes(app)
        w = shows(app, "Minecraft-Launcher")
        check(behind(w), f"and so is the app's own: {w}")

        # And while a loading window is up.
        clear()
        start()
        app = bridge()
        shows(app, "minecraft-launcher")
        press_on_own()
        closes(app)
        w = shows(app, "Minecraft-Launcher")
        check(behind(w), f"after a press elsewhere while it loaded, its window is behind: {w}")

        # Its own window while the loading one is still up, as some apps do: the same connection.
        clear()
        start()
        app = bridge()
        shows(app, "minecraft-launcher")
        w = shows(app, "Minecraft-Launcher")
        check(in_front(w), f"its own window, opened before the loading one goes, is in front: {w}")
        second = bridge()
        w = shows(second, "another")
        check(bool(w and w["attention"] and not w["focused"]), f"a window of another connection of the app, while one is up, is behind: {w}")

        # Long after: the start is over.
        clear()
        start()
        app = bridge()
        shows(app, "minecraft-launcher")
        closes(app)
        time.sleep(START + 1)
        w = shows(app, "Minecraft-Launcher")
        check(behind(w), f"a window long after the start is behind: {w}")

        # Nobody started it.
        clear()
        app = bridge()
        for name in ("minecraft-launcher", "Minecraft-Launcher"):
            w = shows(app, name)
            check(behind(w), f"an app that nobody started stays behind: {name}: {w}")
            closes(app)
    finally:
        for p in probes:
            p.close()
        for box in boxes:
            box.close()
        hc.stop(comp, log)
