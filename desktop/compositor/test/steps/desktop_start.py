"""T2803: a start the person made from the desktop counts for a minute for the app's first window,
while it is still the last press, and the app may put one window of its in place of another meanwhile,
also from a new sandbox of itself (a launcher that updates itself). An app of X11 shows no token: here,
a sandbox's window with none."""
import json
import os
import socket
import time

SECONDS = (45, 45)

APP = "org.example.Game"
OTHER = "org.example.Other"
# How long a press counts in this check: what a slow start is slower than.
SHORT = 2.0


def step(hc, renderer, target, work):
    rt = os.path.join(work, f"{renderer}-desktop-start")
    folder, entries = (os.path.join(rt, d) for d in ("shell.d", "entries"))
    for d in (rt, folder, entries):
        os.mkdir(d, 0o700)
    for app in (APP, OTHER):
        open(os.path.join(entries, app + ".desktop"), "w").close()
    probe = os.path.abspath(os.path.join(target, "examples", "probe-client"))
    path = os.path.join(rt, "desk.sock")
    listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    listener.bind(path)
    listener.listen(4)
    with open(os.path.join(folder, "desk.shell"), "w") as f:
        f.write(f"command = {probe} --connect {path}\nfeed = yes\napps = yes\nquestions = question\n")
    env = {"ROUGE_COMPOSITOR_TEST_INPUT": "1", "ROUGE_COMPOSITOR_TEST_PRESS_MS": str(int(SHORT * 1000))}
    comp, ctl, cenv, log = hc.start(renderer, target, rt, "desktop-start", env, ("--shell-folders", folder))
    boxes, opened = [], []

    def windows():
        return hc.ask(ctl, {"cmd": "windows"})["windows"]

    def click(x, y):
        hc.ask(ctl, {"cmd": "test_click", "x": x, "y": y})

    def press_on_bar():
        before = int(desk("pointer").split()[3])
        click(10, 10)
        hc.check(bool(hc.wait_for(lambda: int(desk("pointer").split()[3]) > before, 5)), f"{renderer}: the bar has the press (set-up) (T2803)")

    def start(app=APP):
        """As the launcher does, at the person's press: a token that names the app."""
        press_on_bar()
        return desk(f"token last {app}").split()[1]

    def told():
        r = desk("feed")
        states = [s for s in (json.loads(x) for x in json.loads(r)["lines"]) if "question" in s] if r.startswith("{") else []
        return (states[-1].get("question") or {}) if states else {}

    def say(**line):
        desk("feed-write " + (json.dumps(line, separators=(",", ":")) + "\n").encode().hex())

    asked = [0]

    def yes(token=None):
        """The question Open New App of the app's start, and the person's press on Open."""
        asked[0] += 1
        number = str(asked[0])
        say(question="up", number=number, app=APP, **({"token": token} if token else {}))
        hc.wait_for(lambda: told().get("up") == number, 5)
        time.sleep(0.6)
        click(400, 300)
        say(question="answered", number=number, press=asked[0])
        hc.wait_for(lambda: (told().get("judged") or {}).get("press") == asked[0], 5)
        hc.check((told().get("judged") or {}).get("counts") is True, f"{renderer}: the press on Open counts (set-up) (T2803)")
        say(question="down", number=number, saved=True)
        hc.wait_for(lambda: "up" not in told(), 5)

    def sandbox(app=APP):
        """A new sandbox of the app: another instance."""
        n = len(boxes)
        box = hc.Sandbox(rt, f"box-{n}", os.path.join(rt, "desktop-start"), engine="org.flatpak", app=app, instance=str(n))
        boxes.append(box)
        return dict(cenv, WAYLAND_DISPLAY=box.path)

    def window(of=None, token=None):
        """A program with a window, in a new sandbox of the app if none is said: it, and what the
        window is once it has the keyboard or asks."""
        before = {w["id"] for w in windows()}
        p = hc.Probe(target, of or sandbox())
        opened.append(p)
        p("asked off")
        p("toplevel 200 150 aa5533")
        if token:
            p(f"activate {token}")
        new = lambda: next((w for w in windows() if w["id"] not in before), None)
        hc.wait_for(lambda: new() and (new()["focused"] or new()["attention"]), 2)
        return p, new()

    def gone(p):
        count = len(windows())
        p.close()
        opened.remove(p)
        hc.check(bool(hc.wait_for(lambda: len(windows()) < count, 5)), f"{renderer}: the window is gone (set-up) (T2803)")

    def in_front(w):
        return bool(w and w["focused"] and not w["attention"])

    def behind(w):
        return bool(w and w["attention"] and not w["focused"])

    def clear():
        """All of the app's are gone, and the person is in their own window."""
        for p in [p for p in opened if p is not other]:
            gone(p)
        click(400, 390)
        hc.check(bool(hc.wait_for(lambda: any(w["focused"] for w in windows()), 5)), f"{renderer}: the person is in a window (set-up) (T2803)")

    def check(ok, what):
        hc.check(ok, f"{renderer}: {what} (T2803)")

    def slow():
        time.sleep(SHORT + 0.5)

    try:
        desk = hc.ShellProbe(listener)
        desk("layer bar top 800 28 336699 anchor=tlr")
        desk("layer question overlay 200 100 993366")
        other = hc.Probe(target, cenv)
        opened.append(other)
        other("toplevel 300 200 33aa55")

        clear()
        start()
        slow()
        _, w = window()
        check(in_front(w), f"a slow start from the desktop, a window with no token: in front: {w}")

        clear()
        token = start()
        slow()
        _, w = window(token=token)
        check(in_front(w), f"a slow start from the desktop, a window with its token: in front: {w}")

        clear()
        start()
        click(400, 390)
        _, w = window()
        check(behind(w), f"the person pressed elsewhere since the start: behind: {w}")

        clear()
        start()
        hc.ask(ctl, {"cmd": "lock"})
        hc.ask(ctl, {"cmd": "unlock"})
        _, w = window()
        check(behind(w), f"the screen was locked since the start: behind: {w}")

        clear()
        start(OTHER)
        slow()
        _, w = window()
        check(behind(w), f"a slow start of another app: this one's window is behind: {w}")

        # Tokens that apps ask for.
        clear()
        other_app, w = window(sandbox(OTHER))
        click(w["x"] + 20, w["y"] + 40) if w else None
        token = other_app(f"token last {APP}").split()[1]
        slow()
        _, w = window(token=token)
        check(behind(w), f"an app's own token for the app, shown late: behind: {w}")

        clear()
        window()
        click(400, 390)
        start()
        slow()
        _, w = window()
        check(behind(w), f"an app that has a window already: a second one, late, is behind: {w}")

        # The question Open New App, answered long after the start.
        for shown in (False, True):
            clear()
            token = start()
            slow()
            yes(token)
            slow()
            _, w = window(token=token if shown else None)
            check(in_front(w), f"a late yes to the question of a desktop start, and a slow window {'with' if shown else 'with no'} token: in front: {w}")

        clear()
        yes()
        slow()
        _, w = window()
        check(behind(w), f"a yes to the question of a start that was not the desktop's: a slow window is behind: {w}")

        clear()
        token = start()
        slow()
        yes(token)
        _, w = window()
        check(in_front(w), f"a late yes, and a window at once: in front: {w}")

        # A splash that goes, and a window a second later.
        clear()
        yes(start())
        box = sandbox()
        splash, w = window(box)
        gone(splash)
        time.sleep(1)
        _, w = window(box)
        check(in_front(w), f"the window a second after the splash went: in front: {w}")

        # A launcher that updates itself: a splash, then a new sandbox of itself, a splash, its window.
        clear()
        yes(start())
        nothing = sandbox()
        first, w = window()
        check(nothing and in_front(w), f"the first window of an app that began twice: in front: {w}")
        gone(first)
        second, w = window()
        check(in_front(w), f"its new self's window, after the first went: in front: {w}")
        gone(second)
        splash, w = window()
        check(in_front(w), f"the next one, after that went too: in front: {w}")
        _, w = window()
        check(behind(w), f"one of another sandbox of it, while the one before is up: a second window, behind: {w}")

        clear()
        start()
        first, w = window()
        click(400, 390)
        _, w = window()
        check(behind(w), f"after a press elsewhere its new self's window is behind: {w}")
    finally:
        for p in opened:
            p.close()
        for box in boxes:
            box.close()
        hc.stop(comp, log)
