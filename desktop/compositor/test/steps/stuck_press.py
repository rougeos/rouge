"""T2857: a click in a window whose app does not answer is told to the piece that draws the system's
questions (questions.rs): which app, one at a time. Its message is a question of its own, whose card the
compositor puts over the window. A drag still moves the window, the frame works as before, the click
never reaches the app, and it goes when the app answers, ends, or the screen locks."""
import json
import os
import socket
import time

SECONDS = (50, 50)

APP = "org.example.Mail"


def step(hc, renderer, target, work):
    rt = os.path.join(work, f"{renderer}-stuck-press")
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
        f.write(f"command = {probe} --connect {path}\nfeed = yes\napps = yes\nquestions = question\ndock = dock\n")
    env = {"ROUGE_COMPOSITOR_TEST_INPUT": "1", "ROUGE_COMPOSITOR_TEST_PING_MS": "600"}
    comp, ctl, cenv, log = hc.start(renderer, target, rt, "stuck-press", env, ("--shell-folders", folder))
    probes, boxes = [], []

    def told():
        r = desk("feed")
        states = [s for s in (json.loads(x) for x in json.loads(r)["lines"]) if "question" in s] if r.startswith("{") else []
        return states[-1]["question"] if states else {}

    def stuck():
        return told().get("stuck")

    def becomes(want, what):
        hc.wait_for(lambda: what() == want, 5)
        return what()

    def stays_none():
        time.sleep(0.5)
        return stuck() is None

    def say(**line):
        return desk("feed-write " + (json.dumps(line, separators=(",", ":")) + "\n").encode().hex())

    def click(x, y):
        hc.check(hc.ask(ctl, {"cmd": "test_click", "x": x, "y": y}).get("ok"), f"{renderer}: a click at {x},{y} (set-up) (T2857)")

    def window(i):
        return next((w for w in hc.ask(ctl, {"cmd": "windows"})["windows"] if w["id"] == i), None)

    def middle(i):
        w = window(i)
        return w["x"] + w["width"] // 2, w["y"] + w["height"] // 2

    def click_in(i):
        click(*middle(i))

    def drag(i, dx, dy):
        x, y = middle(i)
        hc.ask(ctl, {"cmd": "test_drag", "x": x, "y": y, "to_x": x + dx, "to_y": y + dy})

    def new(env=None, decorated=False):
        before = {w["id"] for w in hc.ask(ctl, {"cmd": "windows"})["windows"]}
        app = hc.Probe(target, env or cenv)
        probes.append(app)
        app("toplevel 300 200 3355aa")
        if decorated:
            app("decoration server")
        app("frame 500")
        return app, next(w["id"] for w in hc.ask(ctl, {"cmd": "windows"})["windows"] if w["id"] not in before)

    def freeze(app, i):
        """It stops reading, and a click pings it. (One ping a second at most.)"""
        time.sleep(1.1)
        app("freeze")
        click_in(i)
        return bool(hc.wait_for(lambda: window(i).get("answering") is False, 3))

    def thaw(app, i):
        app("thaw")
        return bool(hc.wait_for(lambda: window(i).get("answering") is True, 3))

    def buttons(app):
        return int(app("pointer").split()[3])

    presses = [0]

    def counts(number):
        presses[0] += 1
        say(question="answered", number=number, press=presses[0])
        hc.wait_for(lambda: (told().get("judged") or {}).get("press") == presses[0], 5)
        return (told().get("judged") or {}).get("counts")

    def shown(of):
        """As the program does: it says the message, and draws the card, here over the middle of the
        screen, taking the pointer there alone."""
        say(question="stuck", number=f"stuck-{of}", of=of)
        desk("layer question overlay 800 600 993366 anchor=tblr")
        desk("layer-input question 250 220 300 160")
        hc.wait_for(lambda: told().get("up") == f"stuck-{of}", 5)
        time.sleep(0.3)

    def gone():
        desk("layer-destroy question")

    starts = os.path.join(rt, "starts")
    os.mkdir(starts, 0o700)

    def unit(name, n):
        """Who connects from now on is in this unit of the person's, which is its `n`th start of all."""
        link = os.path.join(starts, f"invocation:{name}")
        os.symlink(f"{n:032x}", link + ".new")
        os.replace(link + ".new", link)
        group = f"/user.slice/user-1000.slice/user@1000.service/app.slice/{name}"
        hc.check(hc.ask(ctl, {"cmd": "test_units", "entries": entries, "group": group, "starts": starts}).get("ok"), f"{renderer}: the unit {name} (set-up) (T2857)")

    def boxed(app, n, group, start, engine="org.flatpak"):
        unit(group, start)
        boxes.append(hc.Sandbox(rt, f"box-{len(boxes)}", os.path.join(rt, "stuck-press"), engine=engine, app=app, instance=str(n)))
        return new(dict(cenv, WAYLAND_DISPLAY=boxes[-1].path))

    def told_of(app, i):
        """The click in it, once it is stuck: what is told."""
        freeze(app, i)
        click_in(i)
        return becomes(True, lambda: stuck() is not None) and stuck() or {}

    def answered(said):
        shown(said.get("n", 0))
        say(question="closed", number=f"stuck-{said.get('n', 0)}")
        gone()

    def which_copy():
        """Which copy of an app the window is of: by the unit that its program connected from, and of an
        X11 app by its app's scope, not by its X server's unit."""
        film = "org.example.Film"
        k = lambda n: "org.example.Film-%d" % n
        scope = lambda n: f"app-flatpak-{k(n)}.scope"
        unit(scope(3), 30)
        # Each is moved aside before the next comes, once a drag moves it.
        one, ione = boxed(film, 1, scope(1), 10)
        freeze(one, ione)
        drag(ione, -230, -120)
        two, itwo = boxed(film, 2, scope(2), 20)
        freeze(two, itwo)
        drag(itwo, 230, -120)
        x, ix = boxed(film, 3, f"rouge-x11@{k(3)}.service", 40)
        click_in(ione)
        first = becomes(True, lambda: stuck() is not None) and stuck() or {}
        click_in(itwo)
        time.sleep(0.3)
        hc.check(first.get("id") == film and first.get("start") == f"{10:032x}" and stuck() == first,
                 f"{renderer}: the copy is told by its unit's start: {first} {stuck()} (T2857)")
        answered(first)
        second = becomes(True, lambda: (stuck() or {}).get("start") == f"{20:032x}") and stuck()
        hc.check(bool(second), f"{renderer}: another stuck copy of the app has a message of its own: {stuck()} (T2857)")
        answered(second or {})
        becomes(None, stuck)
        third = told_of(x, ix)
        hc.check(third.get("start") == f"{30:032x}", f"{renderer}: an X11 app's copy is told by its app's start, not its X server's: {third} (T2857)")
        answered(third)
        becomes(None, stuck)
        for app, i in ((one, ione), (two, itwo), (x, ix)):
            thaw(app, i)
        # A unit that is not named after the app says nothing of a copy.
        other, io = boxed(film, 4, "app-flatpak-org.example.Other-4.scope", 50)
        said = told_of(other, io)
        hc.check(said.get("id") == film and "start" not in said, f"{renderer}: with no unit of the app's own no copy is told: {said} (T2857)")
        answered(said)
        becomes(None, stuck)
        thaw(other, io)
        for app in (one, two, x, other):
            app.close()
            probes.remove(app)
        time.sleep(0.5)

    try:
        desk = hc.ShellProbe(listener)
        # (With no dock on the screen nothing is minimized.)
        desk("layer dock top 200 40 222222 anchor=b keyboard=none")
        which_copy()
        hc.ask(ctl, {"cmd": "test_units", "entries": entries, "group": "/system.slice/none.service", "starts": starts})
        a, ia = new()
        click_in(ia)
        hc.check(stays_none(), f"{renderer}: a click in a window that answers is its own: {stuck()} (T2857)")

        had = buttons(a)
        marked = freeze(a, ia)
        hc.check(marked and stays_none(), f"{renderer}: the click that finds it out asks nothing yet: {marked} {stuck()} (T2857)")
        x, y = middle(ia)
        drag(ia, -150, -100)
        moved = middle(ia)
        hc.check(moved == (x - 150, y - 100) and stays_none(), f"{renderer}: a drag in it moves it, and asks nothing: {(x, y)} {moved} {stuck()} (T2857)")
        click_in(ia)
        first = becomes(True, lambda: stuck() is not None) and stuck()
        hc.check(bool(first) and set(first) == {"n", "program"}, f"{renderer}: a click in it is told, of a program by its number: {first} (T2857)")
        n = (first or {}).get("n", 0)
        click_in(ia)
        time.sleep(0.3)
        hc.check(stuck() == first, f"{renderer}: a second click brings nothing new: {stuck()} (T2857)")

        sandbox = hc.Sandbox(rt, "mail", os.path.join(rt, "stuck-press"), engine="org.example.Sandbox", app=APP)
        boxes.append(sandbox)
        b, ib = new(dict(cenv, WAYLAND_DISPLAY=sandbox.path))
        had_b = buttons(b)
        freeze(b, ib)
        drag(ib, 180, 120)
        click_in(ib)
        time.sleep(0.3)
        hc.check(stuck() == first, f"{renderer}: another app's waits its turn: {stuck()} (T2857)")

        shown(n)
        asked = told()
        hc.check(asked.get("up") == f"stuck-{n}", f"{renderer}: the message is up: {asked} (T2857)")
        gone()
        # (A click on the other window took the message's ask: a new one for the first.)
        say(question="closed", number=f"stuck-{n}")
        second = becomes(True, lambda: (stuck() or {}).get("id") == APP) and stuck()
        hc.check(bool(second) and second.get("id") == APP, f"{renderer}: then it has its turn, by its id: {second} (T2857)")
        m = (second or {}).get("n", 0)
        say(question="closed", number=f"stuck-{m}")
        hc.check(stuck() is not None, f"{renderer}: an answer for a message that is not up is none: {stuck()} (T2857)")
        shown(m)
        say(question="closed", number=f"stuck-{m}")
        gone()
        becomes(None, stuck)

        click_in(ib)
        hc.check(stays_none(), f"{renderer}: at once after Wait a click brings none: {stuck()} (T2857)")
        time.sleep(5.2)
        click_in(ib)
        again = becomes(True, lambda: stuck() is not None) and stuck()
        hc.check(bool(again) and again.get("id") == APP, f"{renderer}: 5 seconds on it does: {again} (T2857)")
        k = (again or {}).get("n", 0)
        shown(k)
        fresh = told()
        hc.check(fresh.get("asked") is True, f"{renderer}: asked while the click is the last press: the message takes the keyboard: {fresh} (T2857)")
        # The card is over the window, not where the program drew it.
        time.sleep(0.6)
        x, y = middle(ib)
        click(x, y)
        over = counts(f"stuck-{k}")
        time.sleep(0.6)
        # A point of where the program drew it that is on no window now.
        boxes_of = [window(i) for i in (ia, ib)]
        covered = lambda p: any(w["x"] - 20 <= p[0] <= w["x"] + w["width"] + 20 and w["y"] - 20 <= p[1] <= w["y"] + w["height"] + 20 for w in boxes_of)
        empty = next(p for p in ((540, 230), (260, 370), (540, 370), (260, 230), (400, 230), (260, 300)) if not covered(p))
        click(*empty)
        away = counts(f"stuck-{k}")
        hc.check(over is True and away is False, f"{renderer}: its card is over the middle of the window: a press there counts {over}, where it was drawn {away} (T2857)")
        # It follows the window, which a drag beside the card still moves.
        w = window(ib)
        hc.ask(ctl, {"cmd": "test_drag", "x": w["x"] + 5, "y": w["y"] + 5, "to_x": w["x"] - 195, "to_y": w["y"] - 95})
        time.sleep(0.8)
        x, y = middle(ib)
        click(x + 100, y)
        follows = counts(f"stuck-{k}")
        hc.check((window(ib)["x"], window(ib)["y"]) == (w["x"] - 200, w["y"] - 100) and follows is True,
                 f"{renderer}: the card goes with the window: {window(ib)['x'] - w['x']},{window(ib)['y'] - w['y']}, {follows} (T2857)")

        woke = thaw(b, ib)
        hc.check(woke and becomes(None, stuck) is None and "up" not in told(), f"{renderer}: it goes when the app answers: {woke} {told()} (T2857)")
        gone()
        extra = buttons(b) - had_b
        hc.check(extra == 2, f"{renderer}: the app got only the press that found it out, none of the clicks after: {extra} buttons, 2 wanted (T2857)")

        # An app that answered may be asked about at once the next time, also just after a Wait.
        freeze(b, ib)
        click_in(ib)
        j = (becomes(True, lambda: stuck() is not None) and stuck() or {}).get("n", 0)
        shown(j)
        say(question="closed", number=f"stuck-{j}")
        gone()
        thaw(b, ib)
        freeze(b, ib)
        click_in(ib)
        hc.check(becomes(True, lambda: stuck() is not None), f"{renderer}: stuck again, a click brings it at once: {stuck()} (T2857)")
        hc.ask(ctl, {"cmd": "lock"})
        shut = becomes(None, stuck)
        hc.ask(ctl, {"cmd": "unlock"})
        hc.check(shut is None and stays_none(), f"{renderer}: none behind the lock, and none left of it after: {shut} {stuck()} (T2857)")
        click_in(ib)
        becomes(True, lambda: stuck() is not None)
        probes.pop().close()
        hc.check(becomes(None, stuck) is None, f"{renderer}: it goes with the app: {stuck()} (T2857)")

        thaw(a, ia)
        extra = buttons(a) - had
        hc.check(extra == 2, f"{renderer}: nor did the first: {extra} buttons, 2 wanted (the click that found it out) (T2857)")

        # A frame of ours: its bar and its close button ask nothing.
        c, ic = new(decorated=True)
        freeze(c, ic)
        w = window(ic)
        click(w["x"] + 16, w["y"] - 16)
        time.sleep(0.3)
        click(w["x"] + w["width"] // 2, w["y"] - 14)
        hc.check(window(ic) is not None and stays_none(), f"{renderer}: its close button and its bar ask nothing: {stuck()} (T2857)")
        click_in(ic)
        hc.check(becomes(True, lambda: stuck() is not None), f"{renderer}: its content does: {stuck()} (T2857)")
        thaw(c, ic)
        becomes(None, stuck)
        c("fullscreen on")
        c("frame 500")
        freeze(c, ic)
        click(400, 300)
        hc.check(becomes(True, lambda: stuck() is not None), f"{renderer}: so does a click in a fullscreen one: {stuck()} (T2857)")
        thaw(c, ic)

        # It goes with its window out of sight: the desktop left, or the window minimized.
        def up_again():
            d, i = new(decorated=True)
            freeze(d, i)
            click_in(i)
            number = (becomes(True, lambda: stuck() is not None) and stuck() or {}).get("n", 0)
            shown(number)
            return d, i, told().get("up") == f"stuck-{number}"

        d, i, was = up_again()
        one = window(i)["desktop"]
        two = hc.ask(ctl, {"cmd": "test_desktop_add"})["desktop"]
        hc.ask(ctl, {"cmd": "test_desktop_go", "desktop": two})
        left = becomes(None, stuck)
        hc.check(was and not window(i)["in_sight"] and left is None and "up" not in told(), f"{renderer}: it goes when the window's desktop is left: {was} {told()} (T2857)")
        gone()
        hc.ask(ctl, {"cmd": "test_desktop_go", "desktop": one})
        thaw(d, i)

        d, i, was = up_again()
        w = window(i)
        click(w["x"] + 36, w["y"] - 16)
        left = becomes(None, stuck)
        hc.check(was and window(i)["minimized"] and left is None and "up" not in told(), f"{renderer}: it goes when the window is minimized: {was} {window(i)['minimized']} {told()} (T2857)")
        gone()
    finally:
        for p in probes:
            p.close()
        for box in boxes:
            box.close()
        hc.stop(comp, log)
