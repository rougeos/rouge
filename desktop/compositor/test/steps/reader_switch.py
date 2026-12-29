"""Turning the screen reader on and off (T2603, reader_switch.rs): Command-F5 and Command-Option-S, the unit at the
person's service manager, the lock, the kept choice, and a unit that does not stay up.

The session bus is a stand-in that also answers for the service manager: it starts nothing and says what the check
tells it to. As in screen_reader.py, the process that the file of ROUGE_COMPOSITOR_TEST_READER_PID names counts as one
in the reader's unit (a test build alone).

Each of these is a fault that was put back and seen here: the keys given to the app; the reader's grab taken before
the key; its grabs kept until the unit has stopped; the unit not stopped under the lock; started under the lock; an
off between two orders forgotten; no bound on the starts; a unit that ends not started again; the choice not kept.

Where nobody is signed in (the sign-in screen, the setup of a new computer, the installer's stick) the keys change the
wish, and the voice's units follow it (voice.rs): `TARGET` at the person's manager, on the stick at the system's.
Faults that were put back and seen there: no keys in such a session; a unit asked for by the keys themselves; what is
typed written to the log; the lock's line not told; the target not started, or not stopped; the variable read at
sign-in, or in a person's session; no wait for the farewell, one with no limit, one that nothing newer interrupts; a
unit that is not there said more than once."""

import json
import os
import socket
import struct
import subprocess
import threading
import time

SECONDS = (90, 0)  # pixman and gles on a hosted runner, as the check prints them
UNIT = "rouge-screen-reader.service"
TARGET, START, STOP = "rouge-voice.target", ("StartUnit", "rouge-voice.target"), ("StopUnit", "rouge-voice.target")
UNIT_PATH = "/org/freedesktop/systemd1/unit/rouge_2dscreen_2dreader_2eservice"
MANAGER_NAME, READER, US = ":1.2", ":1.50", ":1.7"
F5, S, A, META, ALT, SHIFT, CTRL = 63, 31, 30, 125, 56, 42, 29


def pad(b, n):
    return b + bytes(-len(b) % n)


def string(b, s):
    return pad(b, 4) + struct.pack("<I", len(s)) + s.encode() + b"\0"


STARTS = ("StartUnit", "RestartUnit")


def bus_with(hc):
    class ManagerBus(hc.LoginBus):
        def __init__(self, path):
            self.orders, self.conns, self.pids, self.replies, self.events, self.ours = [], [], {}, {}, [], None
            # What a start does: "active", "fails" (it starts and ends at once) or "missing" (there is no unit).
            self.does, self.state = "active", "inactive"
            # The order, of those two, that is not answered until `release`.
            self.holds, self.held = None, []
            # The order that is refused once, for a reason that passes.
            self.refuses = None
            super().__init__(path)

        def of(self, since=0):
            """What was ordered of the reader's unit."""
            return [member for member, unit, _ in self.orders[since:] if unit == UNIT]

        def serve(self, conn):
            # (A compositor that ends with something of ours unread resets the connection.)
            try:
                self.talks(conn)
            except ConnectionResetError:
                pass

        def talks(self, conn):
            f = conn.makefile("rb")
            f.read(1)
            while (line := f.readline().strip()) != b"BEGIN":
                if not line:
                    return
                conn.sendall({b"AUTH": b"OK " + b"0" * 32, b"NEGOTIATE_UNIX_FD": b"AGREE_UNIX_FD"}.get(line.split()[0], b"ERROR") + b"\r\n")
            self.conns.append(conn)
            while len(head := f.read(16)) == 16:
                _, kind, _, _, size_of_body, serial, size = struct.unpack("<cBBBIII", head)
                rest = f.read(size + -size % 8 + size_of_body)
                fields, body = hc_fields(rest[:size]), rest[size + -size % 8:]
                if kind in (2, 3):
                    self.replies[fields[5]] = fields.get(4)
                    continue
                if kind == 4:
                    if fields.get(3) == "KeyEvent":
                        self.events.append(body)
                    continue
                member = fields.get(3)
                back = [(5, "u", serial), (7, "s", MANAGER_NAME)]
                reply = lambda *more, **kw: self.message(2, back, *more, conn=conn, **kw)
                words = []
                at = 0
                while at + 4 < len(body) and len(words) < 2:
                    n = struct.unpack("<I", body[at:at + 4])[0]
                    words.append(body[at + 4:at + 4 + n].decode(errors="replace"))
                    at += 4 + n + 1
                    at += -at % 4
                if member == "Hello":
                    reply("s", string(b"", US))
                elif member == "RequestName":
                    if words[0] == "org.freedesktop.a11y.Manager":
                        self.ours = conn
                    reply("u", struct.pack("<I", 1))
                elif member == "GetNameOwner":
                    reply("s", string(b"", MANAGER_NAME))
                elif member == "GetConnectionCredentials" and words[0] in self.pids:
                    fd = os.pidfd_open(self.pids[words[0]])
                    entry = pad(string(bytes(8), "ProcessFD") + b"\x01h\0", 4) + struct.pack("<I", 0)
                    reply("a{sv}", struct.pack("<I", len(entry) - 8) + entry[4:], fds=[fd])
                    os.close(fd)
                elif member == "GetUnit":
                    reply("o", string(b"", UNIT_PATH))
                elif member == "Get" and b"MainPID" in body:
                    reply("v", b"\x01u\0\0" + struct.pack("<I", self.pids[READER]))
                elif member == "Get" and b"FragmentPath" in body:
                    reply("v", string(b"\x01s\0\0", f"/usr/lib/systemd/user/{UNIT}"))
                elif member == "Get" and b"DropInPaths" in body:
                    reply("v", b"\x02as\0" + struct.pack("<I", 0))
                elif member == "Get" and b"ActiveState" in body:
                    reply("v", string(b"\x01s\0\0", self.state))
                elif member == "Get" and words[1:] == ["Job"]:
                    reply("v", pad(b"\x04(uo)\0", 8) + string(struct.pack("<I", 0), "/"))
                elif member in STARTS + ("StopUnit",) and self.refuses == member:
                    self.orders.append((member, words[0], words[1]))
                    self.refuses = None
                    self.message(3, [*back, (4, "s", "org.freedesktop.DBus.Error.NoReply")], conn=conn)
                elif member in STARTS + ("StopUnit",):
                    self.orders.append((member, words[0], words[1]))
                    def done(reply=reply, member=member, back=back):
                        if member in STARTS and self.does == "missing":
                            self.message(3, [*back, (4, "s", "org.freedesktop.systemd1.NoSuchUnit")], conn=conn)
                            return
                        reply("o", string(b"", "/org/freedesktop/systemd1/job/1"))
                        self.turns("inactive" if member == "StopUnit" else "failed" if self.does == "fails" else "active")
                    if self.holds == member:
                        self.held.append(done)
                    else:
                        done()
                else:
                    reply()

        def release(self):
            self.holds = None
            while self.held:
                self.held.pop(0)()

        def turns(self, state):
            """The unit is in that state from now on, and whoever listens is told."""
            self.state = state
            entry = pad(string(bytes(8), "ActiveState") + b"\x01s\0", 4)
            entry = string(entry, state)
            body = string(b"", "org.freedesktop.systemd1.Unit")
            body = pad(body, 4) + struct.pack("<I", len(entry) - 8)
            body = pad(body, 8) + entry[8:]
            body = pad(body, 4) + struct.pack("<I", 0)
            for conn in list(self.conns):
                try:
                    self.message(4, [(1, "o", UNIT_PATH), (2, "s", "org.freedesktop.DBus.Properties"),
                                     (3, "s", "PropertiesChanged"), (7, "s", MANAGER_NAME)], "sa{sv}as", body, conn=conn)
                except OSError:  # that compositor has ended
                    self.conns.remove(conn)

        def call(self, member, signature="", body=b""):
            """A call of the reader's to the compositor: the error's name, None for none."""
            serial = self.serial + 1
            self.message(1, [(1, "o", "/org/freedesktop/a11y/Manager"), (2, "s", "org.freedesktop.a11y.KeyboardMonitor"),
                             (3, "s", member), (6, "s", US), (7, "s", READER)], signature, body, conn=self.ours)
            hc.wait_for(lambda: serial in self.replies)
            return self.replies.get(serial, "(no answer)")

    def hc_fields(data):
        out, at = {}, 0
        while at + 4 <= len(data):
            code, sign, at = data[at], data[at + 2:at + 3], at + 4
            if sign == b"u":
                out[code], at = struct.unpack("<I", data[at:at + 4])[0], at + 4
            else:
                n, at = (data[at], at + 1) if sign == b"g" else (struct.unpack("<I", data[at:at + 4])[0], at + 4)
                out[code], at = data[at:at + n].decode(), at + n + 1
            at += -at % 8
        return out

    return ManagerBus


class Bar:
    """The piece with the system's keys: it reads its feed, and says the reader on or off."""

    def __init__(self, hc, listener):
        self.probe = hc.ShellProbe(listener)

    def lines(self):
        answer = self.probe("feed")
        return json.loads(answer)["lines"] if answer.startswith("{") else []

    def reader(self):
        states = [json.loads(line) for line in self.lines() if line.startswith("{")]
        return next((s["reader"] for s in reversed(states) if "reader" in s), None)

    def says(self, word):
        assert self.probe("feed-write " + (json.dumps({"reader": word}) + "\n").encode().hex()) == "wrote"


SECRET = "vexqjypzwkbm"  # typed with the keys pressed: in no log and on no feed


def nobody(hc, renderer, target, work, say):
    """The sign-in screen, the setup of a new computer and that of the installer's stick: the wish in memory, no
    file, and the voice's units by it."""
    for name in ("sign-in", "setup", "stick"):
        rt = os.path.join(work, f"{renderer}-reader-{name}")
        shell, desktop = os.path.join(rt, "shell.d"), os.path.join(rt, "desktop")
        for d in (rt, shell, desktop, os.path.join(rt, "speech-dispatcher")):
            os.mkdir(d, 0o700)
        path = os.path.join(rt, "draws.sock")
        listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
        listener.bind(path)
        listener.listen(8)
        with open(os.path.join(shell, "draws.shell"), "w") as f:
            f.write(f"command = {os.path.abspath(os.path.join(target, 'examples', 'probe-client'))} --connect {path}\nlock = yes\n")
        bus, system = bus_with(hc)(os.path.join(rt, "bus")), bus_with(hc)(os.path.join(rt, "system-bus"))
        is_stick, is_setup = name == "stick", name != "sign-in"
        # The units are the system's on the stick, and the person's everywhere else.
        manager, other = (system, bus) if is_stick else (bus, system)
        voice = hc.Voice(os.path.join(rt, "speech-dispatcher", "speechd.sock"))
        named = hc.Voice(os.path.join(rt, "named.sock"))
        if is_stick:
            voice, named = named, voice
        # Somebody to sign in, so that there is a field.
        accounts = hc.Accounts(os.path.join(rt, "accounts"), SECRET, [{"user": "annwyl", "name": "Ann", "state": "inactive", "unsaved": False}])
        home = os.path.join(rt, "home")
        os.mkdir(home, 0o700)
        env = {"XDG_SESSION_CLASS": "greeter", "HOME": home, "DBUS_SESSION_BUS_ADDRESS": f"unix:path={rt}/bus",
               "DBUS_SYSTEM_BUS_ADDRESS": f"unix:path={rt}/system-bus",
               "ROUGE_COMPOSITOR_TEST_INPUT": "1", "ROUGE_SHORTCUT_KEY_FOLDER": desktop,
               "ROUGE_COMPOSITOR_TEST_CHECK": os.path.join(rt, "accounts"), "ROUGE_COMPOSITOR_LOG": "trace"}
        # On the stick its unit names the voice's socket. At sign-in the same words are there, and are not read.
        if name != "setup":
            env["ROUGE_VOICE_SOCKET"] = os.path.join(rt, "named.sock")
        args = ("--no-shell-folders",) if is_setup else ("--shell-folders", shell)
        comp, ctl, cenv, log = hc.lock_start(renderer, target, rt, f"wayland-reader-{name}", None, env, args, how="open" if is_setup else "locked")
        drawer = window = None
        orders = lambda since=0: [(member, unit) for member, unit, _ in manager.orders[since:]]
        logged = lambda: open(os.path.join(rt, f"wayland-reader-{name}.log"), errors="replace").read()
        try:
            if not is_setup:
                drawer = hc.LockDrawer(listener, 10)
                drawer.up()
                hc.wait_for(lambda: drawer.answers().get("stage") == "locked")

            def chord(code, *held):
                hc.press(ctl, code, held=held)

            def is_on(want):
                def now():
                    line = True if drawer is None else drawer.answers().get("reader", False) is want
                    return hc.ask(ctl, {"cmd": "lock_state"})["reader"] is want and line
                return bool(hc.wait_for(now, 5, 0.02))

            state = lambda: hc.ask(ctl, {"cmd": "lock_state"})
            typed = lambda: drawer.answers().get("typed")
            types = lambda text: hc.press(ctl, *(hc.KEYS[c] for c in text))
            if drawer:
                # A password half typed: the two keys leave it as it is.
                types(SECRET[:6])
                say(hc.wait_for(lambda: typed() == 6), f"{name}: six characters are in the field: {typed()}")
            else:
                window = hc.Probe(target, cenv)
                window("toplevel 300 200 3355aa")
                hc.wait_for(lambda: any(w["focused"] for w in hc.ask(ctl, {"cmd": "windows"})["windows"]))
                types(SECRET[:6])
            say(is_on(False), f"{name}: off at the start")
            chord(F5, META)
            say(is_on(True), f"{name}: Command-F5 turns it on, and the lock's line says so")
            say(hc.wait_for(lambda: orders() == [START]) and hc.wait_for(lambda: "Screen reader on" in voice.texts()),
                f"{name}: the voice's target is started and it says so: {orders()}, {voice.texts()}")
            chord(S, META, ALT)
            say(is_on(False), f"{name}: Command-Option-S turns it off")
            say(hc.wait_for(lambda: orders() == [START, STOP]) and voice.texts()[-1] == "Screen reader off",
                f"{name}: and it is stopped, after \"off\" was said: {orders()}, {voice.texts()}")
            chord(S, META, ALT)
            before = state()["lock"]
            rapid = len(manager.orders)
            for n in range(40):
                chord(F5, META)
                if drawer:
                    drawer.answers()
            chord(F5, META)
            time.sleep(0.3)
            after = state()["lock"]
            types(SECRET[6:])
            say(after["stage"] == before["stage"] and (drawer is None or typed() == len(SECRET)),
                f"{name}: many presses leave the field as it was and open nothing: {drawer and typed()}, {before['stage']} then {after['stage']}")
            if drawer:
                hc.press(ctl, hc.ENTER)
                sent = bool(hc.wait_for(lambda: accounts.tries, 5)) and accounts.tries[0].raw
                say(sent == SECRET.encode(), f"{name}: and the password that is sent is what was typed")
            say(hc.wait_for(lambda: orders(rapid)[-1:] == [STOP], 5), f"{name}: the last wish of the many holds: {orders(rapid)[-3:]}")
            told = json.dumps(drawer.lines()) if drawer else ""
            found = hc.never_said(voice, logged(), [SECRET])
            say(found == [] and not any(SECRET[i:i + 4] in told for i in range(len(SECRET) - 3)),
                f"{name}: what was typed is in no log, on no line and not told the voice: {found}")
            say({unit for _, unit in orders()} == {TARGET} and other.orders == [] and named.conns == [],
                f"{name}: no other unit and no other manager is asked, no other socket opened: {orders()[:4]}, {other.orders}, {len(named.conns)}")
            say(os.listdir(desktop) == [] and os.listdir(home) == [], f"{name}: nothing is written: {os.listdir(desktop)}, {os.listdir(home)}")
            if name == "setup":
                farewells(hc, say, chord, voice, manager, orders, logged)
        finally:
            voice.close()
            named.close()
            for p in (window, drawer and drawer.p):
                if p:
                    p.close()
            hc.stop(comp, log)
            accounts.stop()
            listener.close()


def farewells(hc, say, chord, voice, manager, orders, logged):
    """The voice's target goes after the farewell, two seconds at most from the keys; a start that comes meanwhile
    wins; an order that fails is given again, some times; a unit that is not there is one line in the log."""
    since_of = lambda: len(manager.orders)
    heard = lambda text, n: hc.wait_for(lambda: voice.texts().count(text) > n, 5, 0.01)
    waits = lambda want, since, within=5: bool(hc.wait_for(lambda: orders(since) == want, within, 0.01))

    def turns_on():
        since, n = since_of(), voice.texts().count("Screen reader on")
        chord(F5, META)
        is_on = heard("Screen reader on", n) and waits([START], since)
        say(is_on, f"setup: on: started, and said so: {orders(since)}")

    def turns_off(ends):
        """How long after the keys the stop was ordered."""
        voice.ends = ends
        since = since_of()
        began = time.monotonic()
        chord(F5, META)
        hc.wait_for(lambda: STOP in orders(since), 5, 0.01)
        return time.monotonic() - began if STOP in orders(since) else None

    turns_on()
    took = turns_off(0.6)
    say(took is not None and 0.55 < took < 1.5, f"the stop comes as the voice says that \"off\" ended: {took}")
    turns_on()
    took = turns_off(None)
    say(took is not None and 1.8 < took < 2.5, f"and two seconds after the keys where it never says so: {took}")
    turns_on()
    since, n, offs = since_of(), voice.texts().count("Screen reader on"), voice.texts().count("Screen reader off")
    chord(F5, META)
    is_saying = heard("Screen reader off", offs)
    began = time.monotonic()
    chord(F5, META)
    is_heard = heard("Screen reader on", n)
    took = time.monotonic() - began
    time.sleep(2.5)
    say(is_saying and is_heard and took < 1 and STOP not in orders(since),
        f"on again during the farewell: it is said at once and the target stays: {took:.2f} s, {orders(since)}")

    # Orders that the manager does not take, or does not answer.
    voice.ends = 0
    manager.holds, since = "StopUnit", since_of()
    chord(F5, META)
    is_held = bool(hc.wait_for(lambda: manager.held, 5))
    chord(F5, META)
    is_started = bool(hc.wait_for(lambda: orders(since)[-1:] == [START], 5))
    manager.release()
    time.sleep(2.5)
    say(is_held and is_started and orders(since) == [STOP, START],
        f"a start after a stop that was not answered is the last order: {is_held}, {is_started}, {orders(since)}")
    manager.refuses, since = "StopUnit", since_of()
    chord(F5, META)
    say(waits([STOP, STOP], since), f"a stop that is refused is ordered again: {orders(since)}")
    manager.refuses, since = "StartUnit", since_of()
    chord(F5, META)
    say(waits([START, START], since), f"a start that is refused is ordered again: {orders(since)}")
    time.sleep(1.5)
    say(orders(since) == [START, START], f"and no more once it is taken: {orders(since)}")
    manager.holds, since = "StopUnit", since_of()
    chord(F5, META)
    is_again = waits([STOP, STOP], since, 4)
    manager.release()
    say(is_again, f"a stop that is not answered is ordered again: {orders(since)}")
    time.sleep(1.5)

    voice.close()
    os.unlink(voice.path)
    manager.does = "missing"
    count = lambda line: sum(line in l for l in logged().splitlines())
    units, voices, since = count("the voice's unit is not ordered"), count("the voice does not say it"), since_of()
    chord(F5, META)
    time.sleep(7)
    say(orders(since) == [START] * 5, f"a unit that is not there is asked for five times and no more: {len(orders(since))}")
    for _ in range(2):
        chord(F5, META)
        time.sleep(0.3)
    say(hc.wait_for(lambda: orders(since).count(START) > 5), f"and anew at the next change: {orders(since)[5:]}")
    time.sleep(1.5)
    lines = count("the voice's unit is not ordered") - units, count("the voice does not say it") - voices
    say(lines == (1, 0), f"silence, and one line in the log: {lines}")


def step(hc, renderer, target, work):
    if renderer == "gles":  # nothing of it is drawn
        return
    nobody(hc, renderer, target, work, lambda ok, what: hc.check(bool(ok), f"{renderer}: {what} (T2603)"))
    rt = os.path.join(work, renderer + "-reader-switch")
    shell, desktop = os.path.join(rt, "shell.d"), os.path.join(rt, "desktop")
    for d in (rt, shell, desktop):
        os.mkdir(d, 0o700)
    kept = os.path.join(desktop, "screen-reader.json")
    path = os.path.join(rt, "bar.sock")
    listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    listener.bind(path)
    listener.listen(8)
    with open(os.path.join(shell, "bar.shell"), "w") as f:
        f.write(f"command = {os.path.abspath(os.path.join(target, 'examples', 'probe-client'))} --connect {path}\norder = 10\nfeed = yes\nkeys = system\n")
    bus = bus_with(hc)(os.path.join(rt, "bus"))
    sleeper = subprocess.Popen(["sleep", "600"])
    bus.pids = {READER: sleeper.pid}
    with open(os.path.join(rt, "reader.pid"), "w") as f:
        f.write(str(sleeper.pid))
    env = {"ROUGE_COMPOSITOR_TEST_INPUT": "1", "DBUS_SESSION_BUS_ADDRESS": f"unix:path={rt}/bus",
           "ROUGE_COMPOSITOR_TEST_READER_PID": os.path.join(rt, "reader.pid"), "ROUGE_SHORTCUT_KEY_FOLDER": desktop,
           "ROUGE_COMPOSITOR_TEST_CHECK": os.path.join(rt, "accounts")}
    hc.Accounts(env["ROUGE_COMPOSITOR_TEST_CHECK"], "right")
    # A person's environment does not choose whom the lock speaks to.
    named = hc.Voice(os.path.join(rt, "named.sock"))
    env["ROUGE_VOICE_SOCKET"] = named.path
    os.mkdir(os.path.join(rt, "speech-dispatcher"), 0o700)
    runs = hc.Voice(os.path.join(rt, "speech-dispatcher", "speechd.sock"))
    say = lambda ok, what: hc.check(bool(ok), f"{renderer}: {what} (T2603)")
    comps, apps, bars = [], [], []

    def begins(name, *args):
        comp, ctl, cenv, log = hc.start(renderer, target, rt, name, env, ("--shell-folders", shell, *args))
        comps.append((comp, log))
        bars.append(Bar(hc, listener))
        app = hc.Probe(target, cenv)
        apps.append(app)
        app("toplevel 300 200 3355aa")
        return comp, ctl, app, bars[-1]

    def ends(comp):
        apps.pop().close()
        bars.pop().probe.close()
        log = next(log for c, log in comps if c is comp)
        comps.remove((comp, log))
        hc.stop(comp, log)
        bus.state = "inactive"

    try:
        comp, ctl, app, bar = begins("wayland-reader-switch")

        def key(code, state=None):
            hc.told_to(ctl, {"cmd": "test_key", "code": code, **({"state": state} if state else {})})

        def got():
            return [k.split("+")[0] + "+" if "+" in k else k.split("-")[0] + "-" for k in app("keylog").split()[1:]]

        def chord(code, *held):
            """The keys pressed, and what the app got of the one that is pressed with them."""
            got()
            for h in held:
                key(h, "press")
            key(code)
            for h in reversed(held):
                key(h, "release")
            return [k for k in got() if k[:-1] == str(code)]

        f5 = lambda: chord(F5, META)
        opts = lambda: chord(S, META, ALT)
        typed = lambda: chord(A)
        ordered = lambda since, *members: hc.wait_for(lambda: bus.of(since)[:len(members)] == list(members), timeout=5)
        started = lambda since: sum(member in STARTS for member in bus.of(since))
        on_disk = lambda: json.load(open(kept))["isOn"] if os.path.exists(kept) else None
        reads = lambda want: hc.wait_for(lambda: bar.reader() is want, timeout=5)

        hc.wait_for(lambda: any(w["focused"] for w in hc.ask(ctl, {"cmd": "windows"})["windows"]))
        say(reads(False) and bus.of() == [] and typed() == [f"{A}+", f"{A}-"], f"off at first, and nothing is ordered: {bus.of()}")
        offered = set(app("globals").split())
        say("wl_seat" in offered and not any("shortcuts_inhibit" in g or "keyboard_grab" in g or "virtual_keyboard" in g for g in offered),
            "no app can hold the compositor's keys back or type them: no such protocol is offered")

        since = len(bus.orders)
        seen = f5()
        say(seen == [] and ordered(since, "RestartUnit") and bus.orders[since] == ("RestartUnit", UNIT, "replace") and reads(True),
            f"Command-F5 starts the unit, and the app gets no F5: {seen}, {bus.orders[since:]}")
        say(hc.wait_for(lambda: on_disk() is True), f"and the choice is kept: {on_disk()}")
        since = len(bus.orders)
        seen = opts()
        say(seen == [] and ordered(since, "StopUnit") and reads(False) and hc.wait_for(lambda: on_disk() is False),
            f"Command-Option-S stops it, and the app gets no S: {seen}, {bus.of(since)}, {on_disk()}")
        since = len(bus.orders)
        say(opts() == [] and ordered(since, "RestartUnit"), f"and starts it: {bus.of(since)}")

        other = (chord(F5), chord(S, META), chord(F5, META, SHIFT), chord(S, META, ALT, CTRL))
        say(all(len(k) == 2 for k in other) and reads(True), f"F5 alone, and the keys with other modifiers, are the app's: {other}")

        # A reader that hangs: it has every key, never reads what it is told, and its stop is not answered.
        error = bus.call("GrabKeyboard")
        hc.ask(ctl, {"cmd": "windows"})
        grabbed = typed()
        say(error is None and grabbed == [], f"the reader takes every key: {error}, {grabbed}")
        bus.holds, since = "StopUnit", len(bus.orders)
        seen = f5()
        freed = typed()
        say(seen == [] and freed == [f"{A}+", f"{A}-"] and reads(False),
            f"Command-F5 turns it off under its grab, and keys reach the app before the unit has stopped: {seen}, {freed}")
        bus.call("GrabKeyboard")
        hc.ask(ctl, {"cmd": "windows"})
        told, still = len(bus.events), typed()
        say(still == [f"{A}+", f"{A}-"] and len(bus.events) == told, f"what it asks for on its way out is given to nobody: {still}, {len(bus.events) - told} keys told")
        f5(), f5(), f5()
        time.sleep(0.5)
        say(bus.of(since) == ["StopUnit"], f"while that order is under way no other is given: {bus.of(since)}")
        bus.release()
        say(ordered(since, "StopUnit", "RestartUnit") and reads(True), f"and then the last wish holds: {bus.of(since)}")
        time.sleep(0.5)
        say(bus.of(since) == ["StopUnit", "RestartUnit"], f"with one order of each: {bus.of(since)}")
        f5()
        hc.wait_for(lambda: on_disk() is False)
        time.sleep(0.3)
        bus.holds, since = "RestartUnit", len(bus.orders)
        f5()
        hc.wait_for(lambda: bus.held)
        f5(), f5()  # off and on again, while the start is under way
        hc.ask(ctl, {"cmd": "windows"})
        bus.release()
        say(ordered(since, "RestartUnit", "RestartUnit") and reads(True),
            f"off and on again, while a start is under way, starts the reader anew: {bus.of(since)}")
        time.sleep(0.5)

        # A stop that the manager did not take.
        bus.refuses, since = "StopUnit", len(bus.orders)
        f5()
        say(ordered(since, "StopUnit", "StopUnit") and reads(False), f"a stop that fails is ordered again: {bus.of(since)}")
        f5()
        hc.wait_for(lambda: bus.of(since)[2:] == ["RestartUnit"])

        say(all(unit == UNIT for _, unit, _ in bus.orders), "on the open desktop nothing but the reader's unit is ordered")

        # The lock. The stop is ordered as the screen locks, and nothing is started under it.
        since = len(bus.orders)
        hc.told_to(ctl, {"cmd": "lock"})
        say(ordered(since, "StopUnit"), f"locking stops the unit: {bus.of(since)}")
        hc.wait_for(lambda: hc.lock_state(ctl)["stage"] == "locked")
        f5()
        off = reads(False)
        opts()
        on = reads(True)
        time.sleep(0.5)
        say(off and on and bus.of(since) == ["StopUnit"], f"at the locked screen the keys change the wish and start nothing: {off}, {on}, {bus.of(since)}")
        voice = ("StartUnit", "speech-dispatcher.socket", "replace")
        say(hc.wait_for(lambda: voice in bus.orders), f"and the voice's socket is started for what is said there: {bus.orders[since:]}")
        for what in ("does not answer", "refuses"):
            if what == "refuses":
                bus.does = "missing"
            else:
                bus.holds = "StartUnit"
            n = len(runs.texts())
            f5()
            say(hc.wait_for(lambda: len(runs.texts()) > n, 3), f"a voice that runs already is spoken to where the order for its unit {what}")
            bus.release()
            bus.does = "active"
        say(named.conns == [] and not any(unit == TARGET for _, unit, _ in bus.orders),
            f"in a person's session no target of nobody's, and no socket that the environment names: {len(named.conns)}")
        hc.told_to(ctl, {"cmd": "unlock"})
        say(hc.wait_for(lambda: hc.lock_state(ctl)["stage"] == "open") and ordered(since, "StopUnit", "RestartUnit"),
            f"the unlock starts it again: {bus.of(since)}")
        hc.told_to(ctl, {"cmd": "lock"})
        hc.wait_for(lambda: hc.lock_state(ctl)["stage"] == "locked")
        f5()
        since = len(bus.orders)
        hc.told_to(ctl, {"cmd": "unlock"})
        hc.wait_for(lambda: hc.lock_state(ctl)["stage"] == "open")
        time.sleep(0.7)
        say(not started(since) and reads(False), f"turned off at the locked screen it stays off after it: {bus.of(since)}")

        since = len(bus.orders)
        bar.says("on")
        say(ordered(since, "RestartUnit") and reads(True), f"the shell's piece turns it on: {bus.of(since)}")
        since = len(bus.orders)
        bar.says("off")
        say(ordered(since, "StopUnit") and reads(False), f"and off: {bus.of(since)}")
        # (The helper writes under the folder's lock, after the compositor's own write here.)
        hc.wait_for(lambda: on_disk() is False)
        since = len(bus.orders)
        with open(kept + ".new", "w") as f:
            f.write('{"isOn": true}\n')
        os.rename(kept + ".new", kept)
        say(ordered(since, "RestartUnit") and reads(True), f"a write of the settings' helper turns it on: {bus.of(since)}")

        since = len(bus.orders)
        bus.turns("failed")
        say(ordered(since, "StartUnit") and reads(True), f"a reader that ends by itself is started again: {bus.of(since)}")

        # A restart of the compositor.
        ends(comp)
        since = len(bus.orders)
        comp, ctl, app, bar = begins("wayland-reader-switch-again")
        say(ordered(since, "RestartUnit") and reads(True), f"on is kept over a restart, and the reader starts with it: {bus.of(since)}")
        ends(comp)
        runs.close()
        since = len(bus.orders)
        comp, ctl, app, bar = begins("wayland-reader-switch-locked", "--start", "locked")
        hc.wait_for(lambda: hc.lock_state(ctl)["stage"] == "locked")
        time.sleep(0.7)
        waits = bus.of(since)
        hc.told_to(ctl, {"cmd": "unlock"})
        say(not set(STARTS) & set(waits) and ordered(since, *waits, "RestartUnit"),
            f"started behind the lock it waits for the unlock: {waits}, {bus.of(since)}")
        hc.wait_for(lambda: hc.lock_state(ctl)["stage"] == "open")
        f5()
        reads(False)
        ends(comp)
        since = len(bus.orders)
        comp, ctl, app, bar = begins("wayland-reader-switch-off")
        time.sleep(0.7)
        say(reads(False) and bus.of(since) == [], f"off is kept too: {bus.of(since)}")

        # A reader that ends as it starts, and no unit at all.
        log = os.path.join(rt, "wayland-reader-switch-off.log")
        gave_up = lambda: open(log).read().count("the screen reader is off:")
        for n, does in enumerate(("fails", "missing"), 1):
            bus.does, since = does, len(bus.orders)
            f5()
            off = hc.wait_for(lambda: bar.reader() is False and started(since) == 5, timeout=20)
            time.sleep(1.5)
            starts = started(since)
            say(off and starts == 5 and gave_up() == n and on_disk() is True,
                f"a unit that {does}: 5 starts, then off with one line in the log, the choice kept: {starts}, {gave_up()}, {on_disk()}")
            say(typed() == [f"{A}+", f"{A}-"], f"and the desktop goes on ({does})")
        bus.does, since = "active", len(bus.orders)
        f5()
        say(ordered(since, "RestartUnit") and reads(True), f"asked again it is started again: {bus.of(since)}")
    finally:
        bus.release()
        for app in apps:
            app.close()
        for comp, log in comps:
            hc.stop(comp, log)
        sleeper.kill()
        sleeper.wait()
