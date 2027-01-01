"""A file dialog for a request that names no window (rouge_parent_v1, T2844): the portal service asks
which window of the app it goes over, and the handle it is given makes the dialog that window's. So
it takes the keyboard from that window, and from no other; where the app is not in front it opens
behind with the mark, and comes with its window.

A program outside a sandbox has no id of the compositor's: the service says which process asked, and
its own windows count (T3005). One with no window, or not in front, takes the keyboard from nobody."""
import json
import os
import socket
import time

SECONDS = (4, 4)  # pixman and gles on a hosted runner, as the check prints them

APP, OTHER = "org.example.Mail", "org.example.Film"
MANAGER = "/user.slice/user-1000.slice/user@1000.service"
DOCK = "org.rouge.Shell.dock"
LIFE = 1.5


def step(hc, renderer, target, work):
    say = lambda ok, what: hc.check(ok, f"{renderer}: a dialog that names no window: {what} (T2844)")
    rt = os.path.join(work, f"{renderer}-dialog-no-parent")
    os.mkdir(rt, 0o700)
    name = "wayland-dialog-no-parent"
    folder, sock = os.path.join(rt, "shell.d"), os.path.join(rt, "dock.sock")
    os.mkdir(folder)
    listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    listener.bind(sock)
    listener.listen(4)
    probe_path = os.path.abspath(os.path.join(target, "examples", "probe-client"))
    with open(os.path.join(folder, "dock.shell"), "w") as f:
        f.write(f"command = {probe_path} --connect {sock}\norder = 10\nfeed = yes\ndock = {DOCK}\n")
    comp, ctl, asked, log = hc.start(renderer, target, rt, name,
                                     {"ROUGE_COMPOSITOR_TEST_INPUT": "1", "ROUGE_COMPOSITOR_TEST_PRESS_MS": str(int(LIFE * 1000))},
                                     ("--shell-folders", folder))
    plain = {k: v for k, v in asked.items() if k != "PROBE_CONTROL"}
    probes, boxes = [], []
    dock = hc.ShellProbe(listener)

    def do(cmd, **args):
        r = hc.ask(ctl, dict(args, cmd=cmd))
        assert r.get("ok"), (cmd, args, r)
        return r

    def windows():
        return [w for w in do("windows")["windows"] if w["mapped"]]

    def win(i):
        return next(w for w in do("windows")["windows"] if w["id"] == i)

    def focused():
        return [w["id"] for w in do("windows")["windows"] if w["focused"]]

    def order():
        return [w["id"] for w in windows()]

    def client(env):
        p = hc.Probe(target, env)
        probes.append(p)
        return p

    def gone(p):
        p.close()
        probes.remove(p)

    def sandbox(app, engine="org.flatpak"):
        box = hc.Sandbox(rt, f"box-{len(boxes)}", os.path.join(rt, name), engine=engine, app=app, instance=str(len(boxes) + 1))
        boxes.append(box)
        return client(dict(asked, WAYLAND_DISPLAY=box.path))

    def new_window(p, words):
        before = set(order())
        r = p(words)
        new = hc.wait_for(lambda: next((i for i in order() if i not in before), None), 5)
        assert new is not None, (words, r)
        return new

    def point(i):
        """A point of window `i` that no window covers."""
        ws = windows()
        at = next(n for n, w in enumerate(ws) if w["id"] == i)
        w, over = ws[at], ws[at + 1:]
        inside = lambda o, x, y: o["x"] <= x < o["x"] + o["width"] and o["y"] <= y < o["y"] + o["height"]
        points = ((w["x"] + dx, w["y"] + dy) for dx in range(4, w["width"], 8) for dy in range(4, w["height"], 8))
        return next(p for p in points if not any(inside(o, *p) for o in over))

    def click(i):
        x, y = point(i)
        do("test_click", x=x, y=y)

    def ask(app=APP, process=None):
        r = service(f"parent-ask {app}" + ("" if process is None else f" {process}"))
        return r.split()[1] if r.startswith("parent ") else r

    def dialog(handle):
        """Files, started for one request, and its dialog: over the window of `handle`, if it is one."""
        files = client(plain)
        via = ""
        if len(handle) == 32:
            files(f"d import i {handle}")
            via = " via=i"
        return files, new_window(files, f"d open ask 260 160 aa5533 modal{via}")

    def attention():
        said = [x for x in map(json.loads, json.loads(dock("feed")).get("lines") or []) if "focus" in x]
        return [a["app_id"] for a in said[-1].get("attention", [])] if said else None

    def bring(number):
        """The person presses the app's icon in the dock."""
        before = dock("pointer").split()[3]
        do("test_click", x=hc.SIZE[0] // 2, y=hc.SIZE[1] - 30)
        hc.wait_for(lambda: dock("pointer").split()[3] != before, 3)
        r = dock("feed-write " + (json.dumps({"bring": number}) + "\n").encode().hex())
        assert r == "wrote", r

    def is_in_front(what, d, a):
        ok = hc.wait_for(lambda: focused() == [d] and order()[-2:] == [a, d], 3)
        w, over = win(d), win(a)
        say(ok and w["dialog"]["parent"] == a and over["dialog"]["held_by"] == d and not w["attention"],
            f"{what}: in front of the app's window with the keyboard, and holds it: keyboard {focused()}, order {order()[-3:]}, "
            f"parent {w['dialog']['parent']}, want {d} over {a}")

    def is_behind(what, d, a, front):
        w = win(d)
        ok = focused() == [front] and order()[-1] == front and w["dialog"]["parent"] == a and w["attention"]
        say(ok, f"{what}: behind what is in front, over its own window, marked: keyboard {focused()}, order {order()}, "
                f"parent {w['dialog']['parent']}, marked {w['attention']}; want {front} on top, parent {a}")

    def closed(files, d):
        gone(files)
        hc.wait_for(lambda: d not in order(), 3)

    try:
        dock(f"layer {DOCK} top 400 60 222222 anchor=b exclusive=60 keyboard=none")
        person = client(plain)
        r = person(f"parent-ask {APP}")
        say(r.startswith("refused"), f"an ordinary program is offered nothing to ask with: {r[:60]}")
        unit = lambda group: do("test_units", entries="/usr/share/applications", group=group)
        unit(f"{MANAGER}/session.slice/rouge-portal.service")
        service = client(plain)
        service("globals")
        unit(None)
        app, film = sandbox(APP), sandbox(OTHER)
        r = app(f"parent-ask {APP}")
        say(r.startswith("refused"), f"an app in a sandbox is offered nothing to ask with: {r[:60]}")
        r = ask()
        say(r == "none", f"an app with no window has none: {r}")
        # (Wider than the app's windows, and lower: neither covers all of the other.)
        f = new_window(film, "toplevel 700 100 55aa33")
        foreign = sandbox(APP, "org.example.Sandbox")
        o = new_window(foreign, "toplevel 250 180 33aaaa")
        r = ask()
        say(r == "none", f"nor one that is not Flatpak's, by the same id: {r[:8]}")
        gone(foreign)
        hc.wait_for(lambda: o not in order(), 3)
        a = new_window(app, "toplevel 500 350 aa3355")

        # In front, right after a press and long after any.
        for what, wait in (("after a press in the app a moment ago", 0), ("with no press for longer than one counts", LIFE + 0.3)):
            click(a)
            time.sleep(wait)
            files, d = dialog(ask())
            is_in_front(what, d, a)
            closed(files, d)
            say(focused() == [a], f"{what}: the keyboard goes back as it closes: {focused()}, want {[a]}")
        service("parent-drop")

        # Not in front: the dock's icon brings it, and a press on its window does.
        for how in ("the dock's icon", "a press on its window"):
            click(a)
            click(f)
            files, d = dialog(ask())
            is_behind(f"the app is not in front ({how} next)", d, a, f)
            say(hc.wait_for(lambda: attention() == ["org.rouge.CompositorProbe"], 3), f"and the feed says that it asks: {attention()}")
            bring(a) if how == "the dock's icon" else click(a)
            is_in_front(f"then {how}", d, a)
            closed(files, d)
        service("parent-drop")

        # Two windows: the one with the keyboard, also while the other is over it; else the one last used.
        a2 = new_window(app, "extra 1 100 420 3355aa")
        click(a)
        click(f)
        files, d = dialog(ask())
        say(win(d)["dialog"]["parent"] == a, f"of two windows, the app not in front: the one last used, not the newest: {win(d)['dialog']['parent']}, want {a} of {a}, {a2}")
        closed(files, d)
        click(a2)
        # (The keyboard alone: the other window stays over it.)
        do("test_focus", id=a)
        hc.wait_for(lambda: focused() == [a], 3)
        under = focused(), order()[-1]
        files, d = dialog(ask())
        say(under == ([a], a2) and win(d)["dialog"]["parent"] == a,
            f"the window with the keyboard, under the app's other one: {under}, parent {win(d)['dialog']['parent']}, want {a}")
        # A second request while its dialog has the keyboard: the same window.
        files2, d2 = dialog(ask())
        say(win(d2)["dialog"]["parent"] == a and focused() == [d],
            f"asked while its dialog has the keyboard: over the same window, and the first keeps the keyboard: parent {win(d2)['dialog']['parent']}, keyboard {focused()}")
        closed(files2, d2)
        closed(files, d)
        service("parent-drop")
        app("extra-gone")
        hc.wait_for(lambda: a2 not in order(), 3)

        # The handle is the request's: gone with it, with the window, and with the service.
        counts = lambda: do("test_handles")["given"]
        click(a)
        start = counts()
        handle = ask()
        files, d = dialog(handle)
        one = counts()
        service("parent-drop")
        hc.wait_for(lambda: win(d)["dialog"]["parent"] is None, 3)
        say((start, one, counts(), win(d)["dialog"]["parent"]) == (0, 1, 0, None),
            f"withdrawn with the request's end, and the window put there is let go: {(start, one, counts())}, parent {win(d)['dialog']['parent']}")
        closed(files, d)
        files, d = dialog(handle)
        say(win(d)["dialog"]["parent"] is None, f"and it opens nothing after that: parent {win(d)['dialog']['parent']}")
        closed(files, d)
        got = [ask() for _ in range(65)]
        say(len([g for g in got if len(g) == 32]) == 64 and got[-1] == "none", f"64 stand at most: {len([g for g in got if len(g) == 32])}, the 65th {got[-1][:8]}")
        service("parent-drop")
        new_window(app, "extra 1 200 150 888888")
        ask()
        app("extra-gone")
        hc.wait_for(lambda: counts() == 0, 3)
        say(counts() == 0, f"gone with the window: {counts()}")
        service("parent-drop")
        unit(f"{MANAGER}/session.slice/rouge-portal.service")
        second = client(plain)
        second("globals")
        unit(None)
        r = second(f"parent-ask {APP}")
        had = counts()
        gone(second)
        hc.wait_for(lambda: counts() == 0, 3)
        say((r[:6], had, counts()) == ("parent", 1, 0), f"gone with the service's connection: {r[:6]}, {had}, {counts()}")

        # A program outside a sandbox (T3005): by the process that asked, and that one alone.
        host = client(plain)
        h = new_window(host, "toplevel 450 300 7755aa")
        pid = host.p.pid
        click(h)
        r = ask("-", pid)
        files, d = dialog(r)
        is_in_front(f"a program outside a sandbox that is in front ({r[:4]}...)", d, h)
        closed(files, d)
        say(focused() == [h], f"its keyboard goes back as the dialog closes: {focused()}, want {[h]}")
        service("parent-drop")

        # The same program, not in front: over its own window, behind, and it comes with that window.
        click(f)
        files, d = dialog(ask("-", pid))
        is_behind("the program is not in front", d, h, f)
        click(h)
        is_in_front("then a press on its window", d, h)
        closed(files, d)
        service("parent-drop")

        # A program with no window: the one in front keeps the keyboard, and the dialog is under it, marked.
        quiet = client(plain)
        quiet("globals")
        for who, front in (("the program in front is outside a sandbox", h), ("the app in front is sandboxed", f)):
            click(front)
            r = ask("-", quiet.p.pid)
            files, d = dialog(r)
            ok = r == "none" and focused() == [front] and order()[-1] == front and win(d)["attention"] and win(d)["dialog"]["parent"] is None
            say(ok, f"a program with no window, {who}: nothing to go over, behind with the mark, the keyboard stays: {r[:8]}, "
                    f"keyboard {focused()}, order {order()[-3:]}, parent {win(d)['dialog']['parent']}, marked {win(d)['attention']}")
            closed(files, d)
        # A sandboxed client is never taken by a number, nor is no number a process.
        click(f)
        r = ask("org.example.Nobody", film.p.pid)
        say(r == "none", f"a sandboxed app's windows are not found by its process: {r[:8]}")
        r = ask("-", 0)
        say(r == "none", f"no number is no process: {r[:8]}")
        r = ask("org.example.Nobody", pid)
        say(len(r) == 32, f"a program outside a sandbox that the front end gave an id is found by its process: {r[:8]}")
        service("parent-drop")
        gone(host)
        hc.wait_for(lambda: h not in order(), 3)

        # Minimized: there is no window to go over, and going to the app does not bring the dialog.
        click(a)
        app("minimize")
        ok = hc.wait_for(lambda: win(a)["minimized"], 3)
        click(f)
        r = ask()
        files, d = dialog(r)
        say(ok and r == "none" and win(d)["dialog"]["parent"] is None and focused() == [f],
            f"an app whose window is minimized has none, and the dialog opens behind as any: {r[:8]}, keyboard {focused()}")
        bring(a)
        ok = hc.wait_for(lambda: focused() == [a], 3)
        say(ok, f"and going to the app then brings its window alone: keyboard {focused()}, want {[a]}")
        closed(files, d)

        # Hidden (Command-H): the same.
        click(a)
        for code, state in ((125, "press"), (35, "press"), (35, "release"), (125, "release")):
            do("test_key", code=code, state=state)
        ok = hc.wait_for(lambda: win(a)["minimized"], 3)
        r = ask()
        say(ok and r == "none", f"an app that is hidden has none: {r[:8]}")
        bring(a)
        hc.wait_for(lambda: focused() == [a], 3)

        # One in sight before one that is not, however lately used; one out of sight where there is no other.
        one = do("desktops")["rows"][0]["in_sight"]
        two = do("test_desktop_add")["desktop"]
        do("test_desktop_go", desktop=two)
        a3 = new_window(app, "extra 1 200 150 888888")
        do("test_desktop_go", desktop=one)
        click(f)
        files, d = dialog(ask())
        say(win(d)["dialog"]["parent"] == a, f"a window on the desktop in sight before one on another, used since: {win(d)['dialog']['parent']}, want {a} of {a}, {a3}")
        closed(files, d)
        click(a)
        app("minimize")
        hc.wait_for(lambda: win(a)["minimized"], 3)
        click(f)
        files, d = dialog(ask())
        say(win(d)["dialog"]["parent"] == a3, f"and one on another desktop where no other can be named: {win(d)['dialog']['parent']}, want {a3}")
        closed(files, d)
    finally:
        for p in probes:
            p.close()
        dock.close()
        for box in boxes:
            box.close()
        hc.stop(comp, log)
