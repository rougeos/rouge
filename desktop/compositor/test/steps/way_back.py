"""The way back to the desktop that always works (T107; D84, D575; way_back.rs): Command-Escape, or a swipe up
with three or four fingers. No app can hold it back, whatever it holds or however it hangs; the same again
brings back what was. docs/proposals/way-back.md has the rules.

The client that holds things is examples/hold-client.rs (pointer_hold.py)."""
import importlib.util
import json
import os
import shutil
import signal
import socket
import time

SECONDS = (44, 44)  # pixman and gles on a hosted runner, as the check prints them

ESC, A, SPACE, TAB, META, CTRL = 1, 30, 57, 15, 125, 29
PANEL, DOCK = "org.rouge.Shell.launcher", "org.rouge.Shell.dock"
APP = "org.example.Mail"


def step(hc, renderer, target, work):
    say = lambda ok, what: hc.check(bool(ok), f"{renderer}: way_back: {what} (T107)")
    here = os.path.dirname(os.path.abspath(__file__))

    def load(name):
        spec = importlib.util.spec_from_file_location(name, os.path.join(here, name + ".py"))
        module = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(module)
        return module

    holds = load("pointer_hold")
    parts = (basics, swipes, held, stopped, typing_method, windows_and_screens, comes_and_goes, pieces_go_along, over_the_bar, what_ends_it, session_end, the_end_order)
    for part in parts:
        part(Way(hc, holds, say, renderer, target, work))
    locked_and_asked(Way(hc, holds, say, renderer, target, work), load("question_stands"))


class Way:
    """What every part needs."""

    def __init__(self, hc, holds, say, renderer, target, work):
        self.hc, self.holds, self.say, self.renderer, self.target, self.work = hc, holds, say, renderer, target, work

    def desk(self, name, **more):
        return self.holds.Desk(self.hc, self.renderer, self.target, self.work, "way-" + name, **more)


def report(ask):
    return ask("way_back")["way_back"]


def rests(hc, ask, shown):
    """The desktop is shown, or not, and nothing moves."""
    hc.wait_for(lambda: (lambda r: r["shown"] == shown and not r["sliding"])(report(ask)), 5, 0.01)
    r = report(ask)
    return r["shown"] == shown and not r["sliding"]


def places(windows):
    """Where each window is, from the lowest up."""
    return [(w["id"], w["x"], w["y"], w["width"], w["height"]) for w in windows if w["mapped"]]


def back(d):
    d.chord(META, ESC)


def away(windows):
    return [(w["in_sight"], w["suspended"], w["focused"], w["active"]) for w in windows if w["mapped"]]


def swipe(d, fingers=3, up=40.0, steps=8, ms=20, lift=True, cancelled=False, start=1_000_000):
    """`up` millimeters upwards (less than 0: down) in `steps`, so many ms apart."""
    d.ask("test_swipe", phase="begin", fingers=fingers, time_us=start)
    for i in range(1, steps + 1):
        d.ask("test_swipe", phase="change", dx=0.0, dy=-up / steps, time_us=start + i * ms * 1000)
    if lift:
        d.ask("test_swipe", phase="end", cancelled=cancelled, time_us=start + (steps + 1) * ms * 1000)


def color_at(d, at):
    rows = d.hc.png_rgba(d.ask("picture")["png"])[2]
    return tuple(d.hc.pixel(rows, int(at["x"]), int(at["y"])))[:3]


def basics(w):
    say, hc = w.say, w.hc
    d = w.desk("basics")
    try:
        a = d.client()
        d.drag(a, 40, 60)
        b = d.client()
        d.drag(b, 440, 320)
        was = places(d.windows())
        middle = d.at(b, 220, 150)
        d.ask("test_motion", x=10, y=590)
        # (A new window fades in.)
        hc.wait_for(lambda: color_at(d, middle) == (0x33, 0x44, 0xaa), 5)
        colored = color_at(d, middle)
        mark_a, mark = a.mark(), b.mark()
        back(d)
        say(rests(hc, d.ask, True), f"Command-Escape shows the desktop: {report(d.ask)}")
        got = away(d.windows())
        say([x["desktop"] for x in d.windows()] == [1, 1], f"each still counts as of its desktop: {[x['desktop'] for x in d.windows()]}")
        say(got == [(False, True, False, False)] * 2, f"each window is out of sight, told that nobody sees it, and neither has the keyboard: {got}")
        say(places(d.windows()) == was, f"each keeps its place, order and size: {places(d.windows())}, was {was}")
        say(color_at(d, middle) != colored, f"and is not on the screen: {color_at(d, middle)}, was {colored}")
        say(b.wait("kbleave", mark) is not None and not b.since(mark, "key") == [["key", str(ESC)]] and ["key", str(ESC)] not in b.since(mark),
            f"the keyboard leaves the app, which is sent no Escape: {b.since(mark)}")
        d.key(A)
        say(not a.since(mark_a, "key") and ["key", str(A)] not in b.since(mark), f"and what is typed then is no app's: {a.since(mark_a)}, {b.since(mark)}")
        d.ask("test_click", **middle)
        say(not b.since(mark, "button"), f"nor is a click where a window was: {b.since(mark)}")
        d.ask("test_motion", x=10, y=590)

        mark = b.mark()
        back(d)
        say(rests(hc, d.ask, False), f"the same again brings them back: {report(d.ask)}")
        say(places(d.windows()) == was and color_at(d, middle) == colored, f"as they were: {places(d.windows())}, {color_at(d, middle)}")
        say(d.focused() and d.focused()["id"] == b.w["id"] and b.wait("kbenter", mark) is not None, f"and the one that had the keyboard has it: {d.focused()}")
        say(all(not x[1] for x in away(d.windows())), f"and they are told that they are seen: {away(d.windows())}")

        # Command let go before Escape: neither the press nor the release is a window's.
        mark = b.mark()
        d.key(META, "press")
        d.key(ESC, "press")
        d.key(META, "release")
        d.key(ESC, "release")
        say(rests(hc, d.ask, True), f"also with Command let go first: {report(d.ask)}")
        d.key(META, "press")
        d.key(ESC, "press")
        d.key(META, "release")
        rests(hc, d.ask, False)
        d.key(ESC, "release")
        keys = b.since(mark, "key")
        say(["key", str(ESC)] not in keys, f"and Escape's release reaches no window when it is back under it: {keys}")

        # Twice quickly, and three times: no wait between them.
        back(d)
        back(d)
        say(rests(hc, d.ask, False) and places(d.windows()) == was, f"twice quickly is as before: {report(d.ask)}, {places(d.windows())}")
        back(d)
        back(d)
        back(d)
        say(rests(hc, d.ask, True), f"three times shows the desktop: {report(d.ask)}")

        # Turned round midway.
        back(d)
        rests(hc, d.ask, False)
        back(d)
        midway = hc.wait_for(lambda: (lambda r: r if 0.05 < r["at"] < 0.9 else None)(report(d.ask)), 2, 0.002)
        back(d)
        r = report(d.ask)
        say(midway and not r["shown"] and r["at"] > 0, f"pressed again on the way, they turn round from where they are: {midway}, {r}")
        say(rests(hc, d.ask, False) and places(d.windows()) == was, f"and end where they were: {places(d.windows())}")
    finally:
        d.close()


def swipes(w):
    say, hc = w.say, w.hc
    d = w.desk("swipes")
    try:
        a = d.client()
        was = places(d.windows())
        swipe(d, lift=False, up=30)
        r = report(d.ask)
        say(0.4 < r["at"] < 0.6 and r["sliding"] and not r["shown"], f"the windows follow three fingers upwards: 30 mm is half the way: {r}")
        d.ask("test_swipe", phase="end", time_us=3_000_000)
        rests(hc, d.ask, report(d.ask)["shown"])
        for fingers in (3, 4):
            if report(d.ask)["shown"]:
                back(d)
                rests(hc, d.ask, False)
            mark = a.mark()
            swipe(d, fingers=fingers, up=45)
            say(rests(hc, d.ask, True), f"a swipe up with {fingers} fingers shows the desktop: {report(d.ask)}")
            swipe(d, fingers=fingers, up=45)
            say(rests(hc, d.ask, False) and places(d.windows()) == was, f"and another brings the windows back: {report(d.ask)}")
        swipe(d, up=8, ms=200)
        say(rests(hc, d.ask, False), f"a short slow one goes back: {report(d.ask)}")
        swipe(d, up=-45)
        say(rests(hc, d.ask, False) and report(d.ask)["at"] == 0, f"downwards is nothing: {report(d.ask)}")
        swipe(d, up=45, cancelled=True)
        say(rests(hc, d.ask, False), f"one that the input library cancels goes back: {report(d.ask)}")

        # A game holds the pointer: with a touchpad alone this is the way out (T1672).
        d.lock(a)
        mark = a.mark()
        swipe(d, up=45)
        say(rests(hc, d.ask, True) and a.wait("unlocked", mark) is not None, f"a game that holds the pointer lets go: {a.since(mark)}")
        swipe(d, up=45)
        rests(hc, d.ask, False)

        # While a button is held, and during a drag of the app's own.
        d.front(a)
        mark = a.mark()
        d.button("press", **d.at(a))
        assert a.wait("button", mark), a.events[mark:]
        a("drag")
        swipe(d, up=45)
        say(rests(hc, d.ask, True), f"a drag of an app's own does not hold it back: {report(d.ask)}")
        d.button("release", x=5, y=5)
    finally:
        d.close()


def held(w):
    """Full screen with the pointer locked, a menu's grab."""
    say, hc = w.say, w.hc
    d = w.desk("held")
    try:
        width, height = hc.SIZE
        a = d.client()
        a(f"full {width} {height}")
        d.lock(a)
        full = places(d.windows())
        mark = a.mark()
        back(d)
        say(rests(hc, d.ask, True) and a.wait("unlocked", mark) is not None and a.wait("kbleave", mark) is not None,
            f"full screen with the pointer locked: the desktop is shown, and the app has neither pointer nor keyboard: {a.since(mark)}")
        got = away(d.windows())
        say(got == [(False, True, False, False)] and places(d.windows()) == full, f"its app is told no more than that nobody sees it; it keeps the mode: {got}, {places(d.windows())}")
        before = d.ask("scale")["outputs"][0]["pointer"]
        d.move(40)
        after = d.ask("scale")["outputs"][0]["pointer"]
        say(before != after, f"the pointer goes where the mouse says: {before} to {after}")
        back(d)
        say(rests(hc, d.ask, False) and places(d.windows()) == full, f"the same again, and it is in full screen as before: {places(d.windows())}")

        a("free")
        d.front(a)
        # A button held down in it: what the mouse does from then on is not the app's.
        mark = a.mark()
        d.button("press", **d.at(a))
        assert a.wait("button", mark), a.events[mark:]
        back(d)
        rests(hc, d.ask, True)
        mark = a.mark()
        d.ask("test_motion", x=40, y=60)
        d.ask("test_motion", x=90, y=90)
        say(not a.since(mark, "motion"), f"a button held down in it gives it the pointer no more: {a.since(mark)}")
        d.button("release", x=90, y=90)
    finally:
        d.close()
    d = w.desk("menu")
    try:
        a = d.client()
        mark = a.mark()
        d.click(a)
        assert a.wait("button", mark), a.events[mark:]
        a("popup")
        mark = a.mark()
        back(d)
        say(rests(hc, d.ask, True) and a.wait("dismissed", mark) is not None, f"a menu with a grab is dismissed: {a.since(mark)}")
        b = hc.Probe(w.target, d.cenv)
        try:
            offered = b("globals", 5)
            say("shortcuts_inhibit" not in offered and "keyboard_grab" not in offered, f"no app is offered a way to keep shortcuts or to grab the keyboard: {offered[:300]}")
        finally:
            b.close()
    finally:
        d.close()


def shell_desk(w, name, lines, env=None):
    """A compositor with one piece, which `desk` speaks for."""
    hc = w.hc
    rt = os.path.join(w.work, f"{w.renderer}-way-{name}")
    folder = os.path.join(rt, "shell.d")
    os.makedirs(folder, 0o700)
    path = os.path.join(rt, "desk.sock")
    listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    listener.bind(path)
    listener.listen(4)
    probe = os.path.abspath(os.path.join(w.target, "examples", "probe-client"))
    with open(os.path.join(folder, "desk.shell"), "w") as f:
        f.write(f"command = {probe} --connect {path}\n{lines}")
    comp, ctl, cenv, log = hc.start(w.renderer, w.target, rt, "wayland-way-" + name, {"ROUGE_COMPOSITOR_TEST_INPUT": "1", **(env or {})}, ("--shell-folders", folder))
    desk = hc.ShellProbe(listener)
    listener.close()
    return rt, comp, ctl, cenv, log, desk


def stopped(w):
    """The app that is stopped and in full screen: the whole way to ending it."""
    say, hc = w.say, w.hc
    rt, comp, ctl, cenv, log, desk = shell_desk(w, "stopped", f"feed = yes\napps = yes\ndock = dock\nlauncher = {PANEL}\n",
                                                {"ROUGE_COMPOSITOR_TEST_PING_MS": "600"})
    app = None
    try:
        ask = lambda cmd, **q: hc.told_to(ctl, {"cmd": cmd, **q})
        windows = lambda: ask("windows")["windows"]
        key = lambda code, *state: ask("test_key", code=code, **({"state": state[0]} if state else {}))
        chord = lambda: (key(META, "press"), key(ESC), key(META, "release"))

        def takes(times=10):
            """How long after the key the windows are seen to have moved, in ms: the middle of `times`."""
            got = []
            for i in range(times):
                key(META, "press")
                t = time.monotonic()
                key(ESC)
                hc.wait_for(lambda: report(ask)["at"] not in (0.0, 1.0), 2, 0.001)
                got.append((time.monotonic() - t) * 1000)
                key(META, "release")
                rests(hc, ask, i % 2 == 0)
            return sorted(got)[len(got) // 2], max(got)

        desk(f"layer {DOCK} bottom 300 40 224466 anchor=b keyboard=none")
        desk(f"layer {PANEL} overlay 200 120 778899 keyboard=exclusive")
        app = hc.Probe(w.target, cenv)
        width, height = hc.SIZE
        app("toplevel 300 200 33aa55")
        app("title Stubborn")
        live = takes()
        app("fullscreen on")
        app(f"buffer {width} {height}")
        time.sleep(0.2)
        os.kill(app.p.pid, signal.SIGSTOP)
        hung = takes()
        say(hung[0] < 100, f"over a stopped app in full screen it acts as fast as over a live one: key to the first moved frame {live[0]:.0f} ms (worst {live[1]:.0f}), stopped {hung[0]:.0f} (worst {hung[1]:.0f})")
        chord()
        say(rests(hc, ask, True), f"the desktop is shown: {report(ask)}")
        at = (width // 2, height - 10)
        presses = lambda: int(desk("pointer").split()[3])
        before = presses()
        ask("test_click", x=at[0], y=at[1])
        say(hc.wait_for(lambda: presses() > before, 3), f"the dock takes a press, where the full screen app was: {before} to {presses()}")
        key(META, "press")
        key(SPACE)
        key(META, "release")
        time.sleep(0.2)
        time.sleep(0.5)
        before = presses()
        ask("test_click", x=width // 2, y=height // 2)
        say(hc.wait_for(lambda: presses() > before, 3), f"so does the launcher: {before} to {presses()}")
        key(ESC)

        def programs():
            desk("feed-write " + b'{"apps":"ask"}\n'.hex())
            r = desk("feed")
            states = [s for s in (json.loads(x) for x in json.loads(r)["lines"]) if "programs" in json.dumps(s)] if r.startswith("{") else []
            found = []

            def walk(v):
                if isinstance(v, dict):
                    if v.get("title") == "Stubborn" and "program" in v:
                        found.append(v["program"])
                    for x in v.values():
                        walk(x)
                elif isinstance(v, list):
                    for x in v:
                        walk(x)
            walk(states[-1] if states else None)
            return found[0] if found else None

        number = hc.wait_for(programs, 5, 0.2)
        say(number is not None, f"Force Quit lists it: {number}")
        if number is not None:
            desk("feed-write " + (json.dumps({"apps": "end", "program": number}, separators=(",", ":")) + "\n").encode().hex())
            hc.wait_for(lambda: app.p.poll() is not None, 8)
        say(app.p.poll() is not None, f"and ends it from the dock: {app.p.poll()}")
        hc.wait_for(lambda: not windows(), 5)
        chord()
        say(rests(hc, ask, False) and not windows(), f"and the same again brings back what is left: {windows()}")
    finally:
        if app:
            try:
                os.kill(app.p.pid, signal.SIGCONT)
            except OSError:
                pass
            app.close()
        desk.close()
        hc.stop(comp, log)


def typing_method(w):
    """A typing method that is stopped: the key waits for no answer."""
    say, hc = w.say, w.hc
    rt = os.path.join(w.work, f"{w.renderer}-way-typing")
    beside = os.path.join(rt, "stand-in")
    os.makedirs(beside, 0o700)
    os.chmod(rt, 0o700)
    program = os.path.join(beside, "bwrap")
    shutil.copy(os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "engine-stand-in.py"), program)
    os.chmod(program, 0o700)
    with open(os.path.join(beside, "how"), "w") as f:
        json.dump({"start": "at once", "keys": "answers"}, f)
    env = {"ROUGE_COMPOSITOR_TEST_INPUT": "1", "ROUGE_COMPOSITOR_TEST_ENGINE": program, "XDG_DATA_HOME": os.path.join(rt, "data"),
           "DBUS_SYSTEM_BUS_ADDRESS": f"unix:path={rt}/none"}
    comp, ctl, cenv, log = hc.start(w.renderer, w.target, rt, "wayland-way-typing", env)
    a, pid = None, None
    try:
        ask = lambda cmd, **q: hc.told_to(ctl, {"cmd": cmd, **q})
        method = lambda **q: ask("test_typing", **q)
        key = lambda code, *state: ask("test_key", code=code, **({"state": state[0]} if state else {}))
        path = os.path.join(rt, "libgdk-3.so.0")
        with open(path, "wb") as f:
            f.write(b"x" * 4096)
        ask("test_typing", added=True)
        a = hc.Probe(w.target, dict(cenv, PROBE_MAPS=path))
        a("toplevel 300 200 3355aa")
        a("t new 1")
        method(on=True, method="korean")
        ready = hc.wait_for(lambda: method()["is_ready"], 8, 0.01)
        a("t 0 enable commit")
        a("t heard")
        with open(os.path.join(beside, "starts")) as f:
            pid = [row for row in map(json.loads, f) if "pid" in row][-1]["pid"]
        os.kill(pid, signal.SIGSTOP)
        key(A)
        waits = method()["waiting"], method()["is_busy"]
        key(META, "press")
        t = time.monotonic()
        key(ESC, "press")
        r = report(ask)
        took = (time.monotonic() - t) * 1000
        key(ESC, "release")
        key(META, "release")
        say(ready and waits[1] and r["shown"] and took < 100,
            f"a typing method that is stopped, with a letter waiting for it: Command-Escape acts {took:.0f} ms after the key: {waits}, {r}")
        say(rests(hc, ask, True), f"and the desktop is shown: {report(ask)}")
        heard = json.loads(a("t heard"))
        say("gone" in heard and "0:finished:a" in heard[:heard.index("gone")],
            f"the letter stays in the window that it was typed in, which has it before the keyboard leaves: {heard}")
    finally:
        if pid:
            try:
                os.kill(pid, signal.SIGCONT)
            except OSError:
                pass
        if a:
            a.close()
        hc.stop(comp, log)


def windows_and_screens(w):
    say, hc = w.say, w.hc
    d = w.desk("screens")
    try:
        a = d.client()
        d.ask("test_screen_add", width=hc.SIZE[0], height=hc.SIZE[1])
        b = d.client()
        d.drag(b, hc.SIZE[0] + 200, 150)
        a("dialog 200 100")
        was = places(d.windows())
        focus = d.focused()["id"]
        back(d)
        got = away(d.windows())
        say(rests(hc, d.ask, True) and len(got) == 3 and not any(x[0] for x in got), f"every screen's windows go, a dialog with its window: {got}")
        back(d)
        say(rests(hc, d.ask, False) and places(d.windows()) == was and d.focused()["id"] == focus, f"and all come back: {places(d.windows())}, was {was}")

        back(d)
        rests(hc, d.ask, True)
        outputs = [o["output"] for o in d.ask("desktops")["rows"]]
        d.ask("test_screen_remove", output=outputs[1])
        d.ask("test_screen_add", width=hc.SIZE[0], height=hc.SIZE[1])
        say(report(d.ask)["shown"] and not any(x[0] for x in away(d.windows())), f"a screen that goes and comes changes nothing of it: {away(d.windows())}")
        back(d)
        got = d.windows()
        say(rests(hc, d.ask, False) and all(x["in_sight"] for x in got) and len(got) == 3, f"and they all come back: {[(x['id'], x['x'], x['y'], x['in_sight']) for x in got]}")
    finally:
        d.close()


def comes_and_goes(w):
    """Windows that leave or come while they slide."""
    say, hc = w.say, w.hc
    d = w.desk("slides", pieces="dock = dock\n")
    try:
        d.piece("layer dock bottom 300 40 224466 anchor=b keyboard=none")
        a = d.client()
        d.drag(a, 40, 60)
        b = d.client()
        d.drag(b, 440, 320)
        back(d)
        rests(hc, d.ask, True)

        # One is minimized while they come back, and the key pressed again before they rest.
        back(d)
        b("minimize")
        was = report(d.ask)
        gone = next(x for x in d.windows() if x["id"] == b.w["id"])["minimized"]
        back(d)
        rests(hc, d.ask, True)
        back(d)
        rests(hc, d.ask, False)
        r = report(d.ask)
        say(gone and was["sliding"] and r["slid"] == [], f"a window that goes while they slide keeps no slide: {gone}, {was}, then {r}")

        def app(name):
            """A window that nobody asked for, in a color of its own, once told."""
            p = hc.Probe(w.target, {k: v for k, v in d.cenv.items() if k != "PROBE_CONTROL"})
            d.clients.append(p)
            p("globals")
            return p

        def newest(before):
            return next((x for x in d.windows() if x["id"] not in before and x["mapped"]), None)

        # One comes while they slide out.
        late = app("late")
        before = {x["id"] for x in d.windows()}
        back(d)
        late("toplevel 200 150 aa5533")
        new = newest(before)
        r = report(d.ask)
        slid = dict((i, dx) for i, dx in r["slid"])
        say(new and r["sliding"] and slid.get(new["id"]), f"a window that comes while they slide goes with them: {new and new['id']}, {r}")
        rests(hc, d.ask, True)
        back(d)
        rests(hc, d.ask, False)
        say(report(d.ask)["slid"] == [], f"and stands at its place once all are back: {report(d.ask)}")

        # One comes while fingers hold them: what a frame shows.
        held = app("held")
        before = {x["id"] for x in d.windows()}
        swipe(d, up=30, lift=False)
        held("toplevel 200 150 aa5533")
        new = newest(before)
        r = report(d.ask)
        dx = dict((i, dx) for i, dx in r["slid"]).get(new["id"], 0) if new else 0
        if new:
            y = new["y"] + new["height"] // 2
            # A point that is in it where it is drawn, and one that is in its place only.
            at_drawn = {"x": max(2, min(hc.SIZE[0] - 3, new["x"] + dx + new["width"] // 2)), "y": y}
            at_place = {"x": new["x"] + 4 if dx > 0 else new["x"] + new["width"] - 4, "y": y}
            drawn = hc.wait_for(lambda: color_at(d, at_drawn) == (0xaa, 0x55, 0x33), 3)
            left = color_at(d, at_place)
        say(new and dx and drawn and left != (0xaa, 0x55, 0x33), f"a window that comes while fingers hold them is drawn with them: {r}, {new and (new['x'], new['width'])}, {new and (drawn, left)}")
        d.ask("test_swipe", phase="end", cancelled=True, time_us=4_000_000)
        rests(hc, d.ask, False)
    finally:
        d.close()


def rows_of(hc, ask, waits=0.3):
    """What is on the screen, once a frame has been drawn of what was asked for."""
    time.sleep(waits)
    return hc.png_rgba(ask("picture")["png"])[2]


def pieces_go_along(w):
    """In the middle of the slide, all that is drawn of a window is where the window is drawn: a frame of ours
    and its buttons, the buttons of one that draws its own."""
    say, hc = w.say, w.hc
    d = w.desk("pieces")
    try:
        def app(line, *then):
            p = hc.Probe(w.target, {k: v for k, v in d.cenv.items() if k != "PROBE_CONTROL"})
            d.clients.append(p)
            p("globals")
            before = {x["id"] for x in d.windows()}
            p(line)
            for c in then:
                p(c)
            return next(x for x in d.windows() if x["id"] not in before)

        def move(win, x, y):
            win = next(o for o in d.windows() if o["id"] == win["id"])
            d.ask("test_focus", id=win["id"])
            d.ask("test_take_out", on=True)
            d.ask("test_drag", x=win["x"] + 100, y=win["y"] + 75, to_x=x + 100, to_y=y + 75)
            d.ask("test_take_out", on=False)

        framed = app("toplevel 200 150 aa5533", "decoration server", "frame 300")
        move(framed, 500, 100)
        own = app("toplevel 200 150 3355aa", "shape controls 10 10", "shape commit", "frame 300")
        move(own, 60, 330)
        d.ask("test_motion", x=2, y=597)
        time.sleep(0.5)  # (a new window fades in)

        def boxes():
            """Each window's whole, its frame if it has ours."""
            got = {}
            for o in d.windows():
                f = o.get("frame") or o
                got[o["id"]] = (f["x"], f["y"], f["width"], f["height"])
            return got

        was, at_rest = boxes(), rows_of(hc, d.ask)
        back(d)
        rests(hc, d.ask, True)
        empty = rows_of(hc, d.ask)
        back(d)
        rests(hc, d.ask, False)
        swipe(d, up=30, lift=False)
        slid = dict(report(d.ask)["slid"])
        now = rows_of(hc, d.ask)
        # (`reach`: how far past its edge its shadow goes.)
        for win, what, reach in ((framed, "a window that we frame", 40), (own, "a window that draws its own frame", 1)):
            x0, y0, width, height = was[win["id"]]
            dx = slid.get(win["id"], 0)
            # (Not its round corners.)
            its = [(x, y) for y in range(y0 + 1, y0 + height - 1) for x in range(x0 + 1, x0 + width - 1)
                   if min(x - x0, x0 + width - 1 - x) > 20 or min(y - y0, y0 + height - 1 - y) > 20]
            off = [(x, y) for x, y in its if 0 <= x + dx < hc.SIZE[0] and not hc.close(hc.pixel(now, x + dx, y), hc.pixel(at_rest, x, y), 4)]
            stays = [(x, y) for x, y in its if not x0 + dx - reach <= x < x0 + dx + width + reach and not hc.close(hc.pixel(now, x, y), hc.pixel(empty, x, y), 4)]
            say(dx and not off and not stays, f"{what} takes all of itself with it: by {dx}, {len(off)} of {len(its)} points not with it {[(p, hc.pixel(now, p[0] + dx, p[1]), hc.pixel(at_rest, *p)) for p in off[:3]]}, {len(stays)} left behind {[(p, hc.pixel(now, *p), hc.pixel(empty, *p)) for p in stays[:3]]}")
        d.ask("test_swipe", phase="end", cancelled=True, time_us=4_000_000)
        rests(hc, d.ask, False)
    finally:
        d.close()


def over_the_bar(w):
    """A full screen window slides over the bar and the dock, which it uncovers as it goes and covers as it
    comes; they take a press from the moment the desktop is shown."""
    say, hc = w.say, w.hc
    d = w.desk("over", pieces="apps = yes\n")  # (not `dock =`: that one hides for a full screen window)
    try:
        BAR, DOCK_C, WIN = (0x22, 0x44, 0x66), (0xaa, 0xaa, 0x22), (0x33, 0xaa, 0x55)
        d.piece("layer bar top 800 30 224466 anchor=tlr exclusive=30")
        d.piece("layer shelf top 300 40 aaaa22 anchor=b keyboard=none exclusive=-1")

        def opens(d, line, *then):
            p = hc.Probe(w.target, {k: v for k, v in d.cenv.items() if k != "PROBE_CONTROL"})
            d.clients.append(p)
            p("globals")
            before = {x["id"] for x in d.windows()}
            p(line)
            for c in then:
                p(c)
            return p, next(x for x in d.windows() if x["id"] not in before)

        def full_screen(d):
            front, full = opens(d, "toplevel 300 200 33aa55")
            d.ask("test_focus", id=full["id"])
            # (Refused for ten seconds after a take-out, until the person presses in it.)
            full = next(x for x in d.windows() if x["id"] == full["id"])
            d.ask("test_click", x=full["x"] + 20, y=full["y"] + 20)
            for line in ("fullscreen on", "frame 500", "buffer 800 600", "frame 500"):
                front(line)
            full = next(x for x in d.windows() if x["id"] == full["id"])
            say(full["mode"]["mode"] == "fullscreen" and full["focused"], f"(set-up) a window is in full screen, in front: {full['mode']}")

        # One behind, over the dock's place.
        _, low = opens(d, "toplevel 600 200 aa5533", "frame 300")
        d.ask("test_focus", id=low["id"])
        low = next(x for x in d.windows() if x["id"] == low["id"])
        d.ask("test_take_out", on=True)
        d.ask("test_drag", x=low["x"] + 100, y=low["y"] + 75, to_x=190, to_y=475)
        d.ask("test_take_out", on=False)
        full_screen(d)
        d.ask("test_motion", x=2, y=300)
        time.sleep(0.5)

        def at(rows, x, y):
            return tuple(hc.pixel(rows, x, y))[:3]

        dock_from = [270, 530]  # where the window's left edge is for the dock to lie on both sides of it

        def seen(rows):
            """Where the full screen window begins across, and what is at the bar's and the dock's height
            on both sides of that."""
            left = next((x for x in range(hc.SIZE[0]) if hc.close(at(rows, x, 300), WIN, 3)), None)
            if left is None or not 40 <= left <= hc.SIZE[0] - 40:
                return left, None
            got = [(at(rows, left - 15, 15), BAR), (at(rows, left + 15, 15), WIN)]
            if dock_from[0] <= left <= dock_from[1]:
                got += [(at(rows, left - 15, 590), DOCK_C), (at(rows, left + 15, 590), WIN)]
            return left, [(a, b) for a, b in got if not hc.close(a, b, 3)]

        def says(what, rows=None):
            left, wrong = seen(rows or rows_of(hc, d.ask))
            say(wrong == [], f"{what}: the full screen window is over the bar and the dock where it still is, and they are uncovered beside it: from {left}, wrong: {wrong}")

        def midway(what):
            """A picture while the spring has them."""
            got = hc.wait_for(lambda: (lambda rows: rows if seen(rows)[1] is not None else None)(rows_of(hc, d.ask, 0)), 2, 0.002)
            says(what, got)

        def covers():
            rows = rows_of(hc, d.ask)
            return [at(rows, 20, 15), at(rows, 400, 590)] == [WIN, WIN]

        say(covers(), "a full screen window covers the bar and the dock at rest")
        swipe(d, up=30, lift=False)
        says("held on its way out")
        d.ask("test_swipe", phase="end", cancelled=True, time_us=4_000_000)
        midway("let go before half")
        rests(hc, d.ask, False)
        say(covers(), "and back, it covers them again")

        back(d)
        midway("on its way out by the key")
        rests(hc, d.ask, True)
        back(d)
        rests(hc, d.ask, False)

        presses = lambda: int(d.piece("pointer").split()[3])
        before = presses()
        back(d)
        d.ask("test_click", x=400, y=580)
        hc.wait_for(lambda: presses() > before, 2)
        d.ask("test_motion", x=2, y=300)
        say(presses() > before, f"the dock takes a press as the desktop is shown: {before}, then {presses()}")
        rests(hc, d.ask, True)
        rows = rows_of(hc, d.ask)
        say([at(rows, 20, 15), at(rows, 400, 590)] == [BAR, DOCK_C], f"with the desktop shown they are uncovered: {at(rows, 20, 15)}, {at(rows, 400, 590)}")
        swipe(d, up=30, lift=False, start=8_000_000)
        says("held on its way back")
        d.ask("test_swipe", phase="end", cancelled=True, time_us=11_000_000)
        rests(hc, d.ask, True)
        back(d)
        midway("on its way back")
        back(d)
        midway("turned midway")
        rests(hc, d.ask, True)
        back(d)
        rests(hc, d.ask, False)
        say(covers(), "and at the end it covers them")
    finally:
        d.close()

    # A dock that hides, out on the desktop: it is not taken away before the window has covered it.
    d = w.desk("over-hiding", pieces="dock = dock\n")
    try:
        dock_from = [65, 735]
        d.piece("layer bar top 800 30 224466 anchor=tlr exclusive=30")
        d.piece("layer dock top 700 40 aaaa22 anchor=b keyboard=none")
        full_screen(d)
        back(d)
        rests(hc, d.ask, True)
        d.ask("test_motion", x=400, y=599)
        out = hc.wait_for(lambda: at(rows_of(hc, d.ask, 0), 400, 590) == DOCK_C, 3)
        say(out, "(set-up) the dock that hides is out on the desktop")
        # (By the key: the windows are back in sight at once, and full screen sends such a dock away.)
        back(d)

        def over_both():
            rows = rows_of(hc, d.ask, 0)
            left = seen(rows)[0]
            return rows if left is not None and dock_from[0] <= left <= dock_from[1] else None

        says("on its way back, with a dock that hides", hc.wait_for(over_both, 2, 0.002))
    finally:
        d.close()


def the_end_order(w):
    """The desktop's program ends the session while the desktop is shown: an app that has something to save
    is asked, and its question is seen."""
    say, hc = w.say, w.hc
    rt, comp, ctl, cenv, log, desk = shell_desk(w, "order", "feed = yes\nends = yes\n")
    app = None
    try:
        ask = lambda cmd, **q: hc.told_to(ctl, {"cmd": cmd, **q})
        windows = lambda: ask("windows")["windows"]
        desk("layer bar top 800 30 224466 anchor=tlr")
        app = hc.Probe(w.target, cenv)
        app("toplevel 300 200 33aa55")
        hc.wait_for(lambda: windows() and windows()[0]["focused"], 5)
        for code in (META, ESC):
            ask("test_key", code=code, state="press")
        for code in (ESC, META):
            ask("test_key", code=code, state="release")
        rests(hc, ask, True)
        closes = lambda: int(app("pings").split()[3])
        ask("test_click", x=20, y=15)
        time.sleep(0.2)
        desk("feed-write " + (json.dumps({"end": "begins"}) + "\n").encode().hex())
        hc.wait_for(lambda: closes() == 1, 5)
        # An app may ask inside its window, so the windows are back before any question is.
        at_once = windows()[0]["in_sight"]
        say(at_once, f"the desktop's program ends the session: the windows are back as the apps are asked: {report(ask)}")
        app("d open ask 200 100 aa5533 over=main modal")
        hc.wait_for(lambda: len(windows()) == 2 and all(x["mapped"] for x in windows()), 5)
        rests(hc, ask, False)
        got = [(x["in_sight"], x["focused"]) for x in windows()]
        say(closes() == 1 and len(got) == 2 and all(x[0] for x in got) and any(x[1] for x in got),
            f"the desktop's program ends the session: the app is asked, and its window and its question are in sight: {closes()}, {got}, {report(ask)}")
    finally:
        if app:
            app.close()
        desk.close()
        hc.stop(comp, log)


def what_ends_it(w):
    """A person's act that leads to a window brings all back; an app's own wish does not."""
    say, hc = w.say, w.hc
    d = w.desk("ends")
    try:
        a = d.client()
        d.drag(a, 40, 60)
        b = d.client()
        d.drag(b, 440, 320)
        back(d)
        rests(hc, d.ask, True)
        c = w.holds.Client(w.target, d.cenv)
        d.clients.append(c)
        c("window 200 150 unasked")
        r = report(d.ask)
        new = [x for x in d.windows() if x["id"] not in (a.w["id"], b.w["id"])]
        say(r["shown"] and new and not new[0]["in_sight"] and new[0]["attention"],
            f"a window that an app opens by itself joins those away, and asks for attention: {new}")
        d.chord(META, TAB)
        say(rests(hc, d.ask, False) and all(x["in_sight"] for x in d.windows()), f"the switcher brings all back: {away(d.windows())}")
        back(d)
        rests(hc, d.ask, True)
        c = d.client()
        say(rests(hc, d.ask, False) and d.focused()["id"] == c.w["id"] and all(x["in_sight"] for x in d.windows()),
            f"so does a window that the person asks for after it, which is in front: {away(d.windows())}")
    finally:
        d.close()


def session_end(w):
    """A session that ends while the desktop is shown keeps the windows with their places."""
    say, hc = w.say, w.hc
    state = os.path.join(w.work, f"{w.renderer}-way-state")
    os.makedirs(state, 0o700)
    record = os.path.join(state, "windows.json")
    entries = os.path.join(state, "entries")
    os.mkdir(entries)
    open(os.path.join(entries, APP + ".desktop"), "w").close()
    rt, comp, ctl, cenv, log, desk = shell_desk(w, "session", "feed = yes\nrestores = yes\n",
                                                {"ROUGE_COMPOSITOR_TEST_PLACES_MS": "50", "STATE_DIRECTORY": state})
    app = None
    try:
        ask = lambda cmd, **q: hc.told_to(ctl, {"cmd": cmd, **q})
        ask("test_units", entries=entries, group=f"/user.slice/user-1000.slice/user@1000.service/app.slice/app-{APP}-1.scope")
        app = hc.Probe(w.target, cenv)
        app("s told")
        app("s get one - 1")
        app("s open m 300 200 3355aa in=one server name=main")

        def saved():
            if not os.path.exists(record):
                return None
            with open(record) as f:
                r = json.load(f)
            return ([(e["app"], e.get("desktop"), e["aside"]) for e in r["entries"]], [k["place"] for k in r["places"]])

        was = hc.wait_for(lambda: saved() if saved() and saved()[1] else None, 5)
        for i in (META, ESC):
            ask("test_key", code=i, state="press")
        for i in (ESC, META):
            ask("test_key", code=i, state="release")
        rests(hc, ask, True)
        time.sleep(0.5)
        hc.stop(comp, log)
        say(was and saved() == was, f"a session that ends while the desktop is shown keeps the windows with their places, none as minimized or lost: {saved()}, was {was}")
    finally:
        if app:
            app.close()
        desk.close()
        if comp.poll() is None:
            hc.stop(comp, log)


def locked_and_asked(w, stands):
    """Nothing over the locked screen; a question of the system stays, and holds nothing back."""
    say, hc = w.say, w.hc
    rt = os.path.join(w.work, w.renderer + "-way-locked")
    os.mkdir(rt, 0o700)
    with open(stands.LINES, encoding="utf-8") as f:
        ask_line = next(l["to_compositor"] for l in map(json.loads, f) if l.get("to_compositor", {}).get("say") == "ask")
    with hc.lock_draws(w.renderer, w.target, rt, "wayland-way-locked", "vexqjypzwkbm") as (c, born):
        q = stands.Question(hc, c, born, say)
        q.service()
        q.program()
        ask = lambda cmd, **words: hc.told_to(c.ctl, {"cmd": cmd, **words})
        key = lambda code, *state: ask("test_key", code=code, **({"state": state[0]} if state else {}))
        chord = lambda: (key(META, "press"), key(ESC), key(META, "release"))
        windows = lambda: ask("windows")["windows"]
        c.click_window()
        was = places(windows())

        ask("lock")
        chord()
        say(not report(ask)["shown"], f"on the locked screen it does nothing: {report(ask)}")
        ask("unlock")
        hc.wait_for(lambda: ask("lock_state")["lock"]["stage"] == "open", 8)
        say(places(windows()) == was and all(x["in_sight"] for x in windows()), f"and unlocked all is as it was: {places(windows())}")

        chord()
        rests(hc, ask, True)
        ask("lock")
        ask("unlock")
        hc.wait_for(lambda: ask("lock_state")["lock"]["stage"] == "open", 8)
        say(report(ask)["shown"] and not any(x["in_sight"] for x in windows()), f"the shown desktop is still shown after a lock and an unlock: {report(ask)}")
        chord()
        say(rests(hc, ask, False) and places(windows()) == was, f"and the windows come back: {places(windows())}")

        n = q.stands(ask_line)
        chord()
        say(rests(hc, ask, True) and q.state("stands") and q.state("input"), f"a question of the system stays, with the input, over the shown desktop: {ask('lock_state')['question']}")
        chord()
        rests(hc, ask, False)
        swipe_d = type("D", (), {"ask": staticmethod(ask)})
        swipe(swipe_d, up=45)
        say(rests(hc, ask, True) and q.state("stands"), f"and so under the swipe up, which `input_is_taken` does not hold back: {report(ask)}")
        swipe(swipe_d, up=45)
        rests(hc, ask, False)
        say(q.told().get("typed", 0) == 0, f"nothing of the key is typed into it: {q.told()}")
        q.ended(n)
