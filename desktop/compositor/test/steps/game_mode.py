"""Game mode, the desktop's half (T1961, game.rs): which window's app has its unit started, that it is on when the
service manager says so and not before, and that it is stopped in every case: out of the front for two seconds, turned
off, quit, locked, the piece that shows it gone, and the connection to the service manager lost.

The service manager is a stand-in on a bus of its own, which starts nothing: it says what the check tells it to. The
base's own unit is tried on an image (os/tests/game-mode-guest.py)."""
import json
import os
import re
import socket
import struct
import threading
import time

SECONDS = (32, 0)  # pixman and gles on a hosted runner, as the check prints them
GAME, SECOND, X_GAME, BROKEN = (f"org.example.{name}" for name in ("Game", "Second", "XGame", "Broken"))
FILM, FAKE = "org.example.Film", "org.example.Fake"
SLICE = "/user.slice/user-1000.slice/user@1000.service/app.slice/"
GLANCE = 2.0  # game.rs
PANEL = "org.rouge.Shell.menu-bar"


def service(unit):
    """As `systemd-escape --template=rouge-game@.service` writes it."""
    return "rouge-game@" + re.sub(r"[^A-Za-z0-9:_.]", lambda m: f"\\x{ord(m.group()):02x}", unit) + ".service"


def bus_with(hc):
    class ManagerBus(hc.LoginBus):
        """A bus with the person's service manager on it."""

        def __init__(self, path):
            self.calls, self.states, self.conns = [], {}, []
            # What a start does: "active" at once, "held" until `turns`, or "failed".
            self.does = "active"
            super().__init__(path)

        def of(self, member, since=0.0):
            """What was asked by that call, the units' names in order."""
            return [name for at, m, name in list(self.calls) if m == member and at >= since]

        def path(self, name):
            return "/org/freedesktop/systemd1/unit/" + re.sub(r"[^A-Za-z0-9]", lambda m: f"_{ord(m.group()):02x}", name)

        def turns(self, name, state):
            """The unit is in that state from now on, and whoever listens is told."""
            self.states[name] = state
            word = lambda b, s: b + bytes(-len(b) % 4) + struct.pack("<I", len(s)) + s.encode() + b"\0"
            entry = word(word(b"", "ActiveState") + b"\x01s\0", state)
            head = word(b"", "org.freedesktop.systemd1.Unit")
            head += bytes(-len(head) % 4) + struct.pack("<I", len(entry))
            body = head + bytes(-len(head) % 8) + entry
            body += bytes(-len(body) % 4) + struct.pack("<I", 0)
            for conn in list(self.conns):
                try:
                    self.message(4, [(1, "o", self.path(name)), (2, "s", "org.freedesktop.DBus.Properties"), (3, "s", "PropertiesChanged"), (7, "s", ":1.2")],
                                 "sa{sv}as", body, conn=conn)
                except OSError:  # one that has left, as the screen reader's, which finds no reader's unit here
                    self.conns = [c for c in self.conns if c is not conn]

        def cut(self):
            """The connections end, and what was started runs on."""
            for conn in self.conns:
                try:
                    conn.shutdown(socket.SHUT_RDWR)
                except OSError:
                    pass
            self.conns = []

        def rows(self):
            align = lambda b, n: b + bytes(-len(b) % n)
            word = lambda b, s: align(b, 4) + struct.pack("<I", len(s)) + s.encode() + b"\0"
            out = b""
            for name, state in self.states.items():
                if state not in ("active", "activating", "reloading"):
                    continue
                out = align(out, 8)
                for text in (name, "", "loaded", state, state, "", self.path(name)):
                    out = word(out, text)
                out = word(word(align(out, 4) + struct.pack("<I", 0), ""), "/")
            return struct.pack("<I", len(out)) + bytes(4) + out

        def serve(self, conn):
            f = conn.makefile("rb")
            f.read(1)
            while (line := f.readline().strip()) != b"BEGIN":
                if not line:
                    return
                conn.sendall({b"AUTH": b"OK " + b"0" * 32, b"NEGOTIATE_UNIX_FD": b"AGREE_UNIX_FD"}.get(line.split()[0], b"ERROR") + b"\r\n")
            self.conns.append(conn)
            string = lambda s: struct.pack("<I", len(s)) + s.encode() + b"\0"
            while len(head := f.read(16)) == 16:
                _, _, _, _, size_of_body, serial, size = struct.unpack("<cBBBIII", head)
                rest = f.read(size + -size % 8 + size_of_body)
                body = rest[size + -size % 8:]
                member = re.search(rb"\x03\x01s\0....([A-Za-z]+)\0", rest[:size], re.S).group(1).decode()
                back = [(5, "u", serial), (7, "s", ":1.2")]
                reply = lambda *more: self.message(2, back, *more, conn=conn)
                first = body[4:4 + struct.unpack("<I", body[:4])[0]].decode(errors="replace") if len(body) > 4 else ""
                if member in ("ListUnitsByPatterns", "LoadUnit", "StartUnit", "StopUnit"):
                    self.calls.append((time.monotonic(), member, first))
                if member == "Hello":
                    reply("s", string(self.US))
                elif member == "ListUnitsByPatterns":
                    reply("a(ssssssouso)", self.rows())
                elif member == "LoadUnit":
                    reply("o", string(self.path(first)))
                elif member == "Get":
                    path = re.search(rb"\x01\x01o\0....([^\0]+)\0", rest[:size], re.S).group(1).decode()
                    state = next((s for n, s in self.states.items() if self.path(n) == path), "inactive")
                    reply("v", b"\x01s\0\0" + string(state))
                elif member == "StartUnit":
                    reply("o", string("/org/freedesktop/systemd1/job/1"))
                    self.turns(first, "activating")
                    if self.does != "held":
                        self.turns(first, self.does)
                elif member == "StopUnit":
                    reply("o", string("/org/freedesktop/systemd1/job/2"))
                    self.turns(first, "deactivating")
                    self.turns(first, "inactive")
                else:
                    reply()

    return ManagerBus


class Bar:
    """The piece that shows the mode, which reads its feed all the time, as the desktop's program does: the compositor
    lets nothing be on that a piece has not read of."""

    def __init__(self, hc, listener):
        self.probe, self.lock, self.is_there = hc.ShellProbe(listener), threading.Lock(), True
        threading.Thread(target=self.reads, daemon=True).start()

    def __call__(self, line):
        with self.lock:
            return self.probe(line)

    def reads(self):
        while self.is_there:
            self("feed")
            time.sleep(0.03)

    def lines(self):
        return [json.loads(line) for line in json.loads(self("feed"))["lines"]]

    def goes(self, line):
        self.is_there = False
        self(line)

    def close(self):
        self.is_there = False
        with self.lock:
            self.probe.close()


def step(hc, renderer, target, work):
    if renderer == "gles":  # nothing of it is drawn
        return
    rt = os.path.join(work, renderer + "-game-mode")
    folder, flatpak = os.path.join(rt, "shell.d"), os.path.join(rt, "flatpak")
    for d in (rt, folder):
        os.mkdir(d, 0o700)
    for app, categories, metadata in (
            (GAME, "Game;ArcadeGame;", ""), (SECOND, "Network;Game;", "[X-Rouge]\nfollows-shortcut-key=true\n"), (X_GAME, "Game;", ""),
            (BROKEN, "Game;", ""), (FILM, "AudioVideo;Video;Player;", ""), (FAKE, "Utility;GameTool;", "")):
        active = os.path.join(flatpak, "app", app, "current", "active")
        os.makedirs(os.path.join(active, "export", "share", "applications"))
        with open(os.path.join(active, "metadata"), "w") as f:
            f.write(f"[Application]\nname={app}\n{metadata}")
        with open(os.path.join(active, "export", "share", "applications", f"{app}.desktop"), "w") as f:
            f.write(f"[Desktop Entry]\nType=Application\nCategories={categories}\n")

    path = os.path.join(rt, "bar.sock")
    listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    listener.bind(path)
    listener.listen(4)
    with open(os.path.join(folder, "bar.shell"), "w") as f:
        f.write(f"command = {os.path.abspath(os.path.join(target, 'examples', 'probe-client'))} --connect {path}\norder = 10\nfeed = yes\nawake = yes\n")
    with open(os.path.join(folder, "bar.shell"), "a") as f:
        f.write(f"menu = {PANEL}\n")
    bus = bus_with(hc)(os.path.join(rt, "bus"))
    name = "wayland-game-mode"
    comp, ctl, cenv, log = hc.start(renderer, target, rt, name, {
        "ROUGE_COMPOSITOR_TEST_INPUT": "1", "DBUS_SESSION_BUS_ADDRESS": f"unix:path={rt}/bus",
        "FLATPAK_USER_DIR": flatpak, "FLATPAK_SYSTEM_DIR": os.path.join(rt, "none")}, ("--shell-folders", folder))
    opened, boxes = [], []

    def say(ok, what):
        hc.check(bool(ok), f"{renderer}: {what} (T1961)")

    def do(cmd, **words):
        return hc.told_to(ctl, {"cmd": cmd, **words})

    def unit(app, n):
        return f"app-flatpak-{app}-{n}.scope"

    def window(app, group, says=None, instance=None):
        """A window of the app `app` in a sandbox (None: of no sandbox), whose program came from that unit."""
        do("test_units", entries="/none", group=SLICE + group)
        env = cenv
        if app:
            boxes.append(hc.Sandbox(rt, f"box-{len(boxes)}", os.path.join(rt, name), engine="org.flatpak", app=app, instance=str(len(boxes) if instance is None else instance)))
            env = dict(cenv, WAYLAND_DISPLAY=boxes[-1].path)
        p = hc.Probe(target, env)
        opened.append(p)
        width = 200 + len(opened)
        p(f"toplevel {width} 120 3355aa")
        if says:
            p(f"app-id {says}")
        assert hc.wait_for(lambda: any(w["width"] == width and w["focused"] for w in hc.ask(ctl, {"cmd": "windows"})["windows"]), 5), "no window"
        return p

    def told():
        """What the bar was told last: the game, and the apps that keep the screen on."""
        states = [line for line in bar.lines() if "awake" in line]
        last = states[-1] if states else {}
        return last.get("game"), [a["id"] for a in last.get("awake", [])]

    def is_told(want, within=3):
        hc.wait_for(lambda: told() == want, within)
        got = told()
        return got == want, got

    def on(app):
        return {"id": app, "on": True, "stopped": False}, [app]

    def off(app, stopped=False):
        return {"id": app, "on": False, "stopped": stopped}, []

    def stopped(name_, since, within=GLANCE + 2):
        """How long after `since` the unit was asked to stop, or None."""
        asked = lambda: [at - since for at, m, n in list(bus.calls) if m == "StopUnit" and n == name_ and at >= since]
        return (hc.wait_for(asked, within, 0.02) or [None])[0]

    def says(word, app):
        assert bar("feed-write " + (json.dumps({"game": word, "id": app}) + "\n").encode().hex()) == "wrote"

    bar = None
    try:
        bar = Bar(hc, listener)
        assert hc.wait_for(lambda: any("awake" in line for line in bar.lines()), 5), "the bar has no state line"

        # On, by the service manager's word.
        ours = service(unit(GAME, 7))
        bus.does = "held"
        game = window(GAME, unit(GAME, 7))
        time.sleep(0.4)
        say(not bus.calls, f"a game in a window starts nothing: {bus.calls}")
        game("fullscreen on")
        hc.wait_for(lambda: bus.of("StartUnit"), 3)
        time.sleep(0.3)
        say(bus.of("StartUnit") == [ours] and told() == (None, []), f"full screen, its unit is started, and nothing says that it is on yet: {bus.of('StartUnit')}, {told()}")
        bus.turns(ours, "active")
        ok, got = is_told(on(GAME))
        say(ok, f"it is on once the service manager says so, and the game keeps the screen on: {got}")
        bus.does = "active"

        # The desktop's corners over it and the menu bar (T1639): none of the corners while the mode is on, and the
        # menu's key brings the bar as over any full screen app.
        game(f"buffer {hc.SIZE[0]} {hc.SIZE[1]}")

        def corner():
            rows = hc.png_rgba(do("picture")["png"])[2]
            return tuple(hc.pixel(rows, 0, 0))[:3], do("desktop_corners")["desktop_corners"]["drawn"]

        hc.wait_for(lambda: hc.close(corner()[0], (0x33, 0x55, 0xaa)), 3)
        say(hc.close(corner()[0], (0x33, 0x55, 0xaa)) and corner()[1] is False, f"while the mode is on, no round corners over the game: {corner()}")
        bar(f"layer {PANEL} top 0 28 cc2222 anchor=tlr exclusive=28 keyboard=none")
        for code, state in ((29, "press"), (1, None), (29, "release")):
            do("test_key", code=code, **({"state": state} if state else {}))
        bar(f"popup-of {PANEL} 40 100 100 2222cc grab last")
        bar_told = lambda: do("full_screen_bar")["full_screen_bar"]
        hc.wait_for(lambda: bar_told()["down"] == 28, 3, 0.02)
        rows = hc.png_rgba(do("picture")["png"])[2]
        got = tuple(hc.pixel(rows, 400, 5))[:3], tuple(hc.pixel(rows, 0, 28))[:3]
        say(bar_told()["down"] == 28 and hc.close(got[0], (0xcc, 0x22, 0x22)) and hc.close(got[1], (0x33, 0x55, 0xaa)),
            f"in a game the menu's key brings the bar, with no corners under it: {bar_told()}, {got}")
        bar("popup-destroy")
        say(hc.wait_for(lambda: bar_told()["down"] == 0, 3, 0.02), f"and it goes as its menu closes: {bar_told()}")
        bar(f"layer-destroy {PANEL}")

        # A glance at something else.
        t0 = time.monotonic()
        other = window(None, "app-org.example.Other-1.scope")
        time.sleep(1)
        other.close()
        time.sleep(GLANCE + 0.5)
        say(not bus.of("StopUnit", t0) and told() == on(GAME), f"another window in front for a second changes nothing: {bus.of('StopUnit', t0)}, {told()}")

        # Out of the front.
        t0 = time.monotonic()
        game("fullscreen off")
        took = stopped(ours, t0)
        ok, got = is_told(off(GAME))
        say(took and GLANCE - 0.1 <= took <= GLANCE + 1.5 and ok, f"no longer full screen, it is stopped after {GLANCE} s: {took}, {got}")
        # Which app: with nothing in its way, as was seen above.
        for app, group, claim, what in (
                (FILM, unit(FILM, 1), GAME, "a film player's window that calls itself a game"),
                (FAKE, unit(FAKE, 1), None, "an app that is a tool for games"),
                (None, unit(GAME, 1), GAME, "a program in no sandbox, in the game's unit"),
                (GAME, unit(FILM, 9), None, "a game whose program came from another app's unit")):
            t0 = time.monotonic()
            p = window(app, group, claim)
            p("fullscreen on")
            time.sleep(0.6)
            say(not bus.of("StartUnit", t0) and told() == off(GAME), f"{what}, full screen, starts nothing: {bus.of('StartUnit', t0)}, {told()}")
            p.close()

        game("fullscreen on")
        ok, got = is_told(on(GAME))
        say(ok, f"full screen again, it is on again: {got}")

        # Turned off by the person.
        t0 = time.monotonic()
        says("stop", GAME)
        took = stopped(ours, t0)
        ok, got = is_told(off(GAME, stopped=True))
        say(took is not None and took < 1 and ok, f"turned off, it is stopped at once: {took}, {got}")
        hc.wait_for(lambda: hc.close(corner()[0], (0, 0, 0)), 3)
        say(hc.close(corner()[0], (0, 0, 0)) and corner()[1] is True, f"and the round corners are over it again: {corner()}")
        game("fullscreen off")
        game("fullscreen on")
        time.sleep(0.5)
        say(told() == off(GAME, stopped=True), f"and stays off as the game leaves full screen and comes back: {told()}")
        says("allow", GAME)
        ok, got = is_told(on(GAME))
        say(ok, f"turned on again, it is on: {got}")

        # Another game in front, an X11 app: its connection came from its X server's unit.
        t0 = time.monotonic()
        x_game = window(X_GAME, f"rouge-x11@{X_GAME}-3.service", instance=3)
        x_game("fullscreen on")
        ok, got = is_told(on(X_GAME))
        started = bus.of("StartUnit", t0)
        say(ok and started == [service(unit(X_GAME, 3))] and stopped(ours, t0, 1), f"another game takes it over, by its own unit: {started}, {got}")

        # Quit.
        t0 = time.monotonic()
        x_game.close()
        took = stopped(service(unit(X_GAME, 3)), t0)
        ok, got = is_told(on(GAME))
        say(took is not None and ok, f"as it quits, its unit is stopped and the one behind it is in front: {took}, {got}")

        # Locked.
        t0 = time.monotonic()
        do("lock")
        took = stopped(ours, t0)
        do("unlock")
        ok, got = is_told(on(GAME))
        say(took and ok, f"behind the lock it is stopped, and is on again after it: {took}, {got}")

        # The piece that shows it.
        t0 = time.monotonic()
        bar.goes("quit")
        bar = Bar(hc, listener)
        time.sleep(GLANCE + 0.5)
        say(not bus.of("StopUnit", t0) and told() == on(GAME), f"the bar starts again, and nothing changes: {bus.of('StopUnit', t0)}, {told()}")

        # The connection is lost, with another game's unit running that nobody wants.
        left = service(unit(SECOND, 2))
        bus.states[left] = "active"
        t0 = time.monotonic()
        bus.cut()
        ok = hc.wait_for(lambda: bus.of("StartUnit", t0) == [ours], 5)
        good, got = is_told(on(GAME))
        say(ok and good and bus.of("StopUnit", t0) == [left], f"on a new connection what nobody wants is stopped, and the game's is on: {bus.of('StopUnit', t0)}, {got}")

        # A start that fails.
        game.close()
        ok, got = is_told((None, []), 5)
        say(ok and stopped(ours, t0) is not None, f"as the last game quits, nothing is left of it: {got}")
        bus.does = "failed"
        t0 = time.monotonic()
        broken = window(BROKEN, unit(BROKEN, 4))
        broken("fullscreen on")
        time.sleep(3)
        started = bus.of("StartUnit", t0)
        say(started == [service(unit(BROKEN, 4))] and told() == (None, []), f"a start that fails shows nothing, and is not tried again and again: {started}, {told()}")
        broken.close()

        # Nobody can turn it off.
        bus.does = "active"
        second = window(SECOND, unit(SECOND, 5))
        second("fullscreen on")
        ok, got = is_told(on(SECOND))
        t0 = time.monotonic()
        bar.goes("exit 69 gone")
        took = stopped(service(unit(SECOND, 5)), t0)
        say(ok and took, f"with no piece to show it, it is stopped: {got}, {took}")
        say(not [n for n, s in bus.states.items() if s != "inactive" and s != "failed"], f"no unit is left: {bus.states}")
    finally:
        for p in (*opened, bar, *boxes):
            if p:
                p.close()
        listener.close()
        hc.stop(comp, log)
