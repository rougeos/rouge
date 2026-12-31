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
Faults that were put back and seen there: a voice that died not ordered again; no keys in such a session; a unit asked for by the keys themselves; what is
typed written to the log; the lock's line not told; the target not started, or not stopped, or stopped at once; an
order that fails not given again, or given without end; a unit that is not there said twice; the variable read at
sign-in, or in a person's session; the voice's socket waiting for its unit's order."""

import contextlib
import fcntl
import json
import os
import socket
import struct
import subprocess
import threading
import time

SECONDS = (170, 0)  # pixman and gles on a hosted runner, as the check prints them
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
            # The connection that gave each order.
            self.froms = []
            # What a start does: "active", "fails" (it starts and ends at once) or "missing" (there is no unit).
            self.does, self.state = "active", "inactive"
            # The order, of those two, that is not answered until `release`.
            self.holds, self.held = None, []
            # The order that is refused once, for a reason that passes.
            self.refuses = None
            # A unit whose orders are neither refused, held nor missing; how long a connection waits for its
            # first answer (None: it gets none).
            self.spares, self.delay = None, 0
            super().__init__(path)

        def voices(self, since=0):
            """Orders but the reader's own thread's: that one's connection is the one that orders the reader."""
            theirs = {c for c, (_, unit, _) in zip(self.froms, self.orders) if unit == UNIT}
            return [(member, unit) for c, (member, unit, _) in zip(self.froms[since:], self.orders[since:]) if c not in theirs]

        def of(self, since=0):
            """What was ordered of the reader's unit."""
            return [member for member, unit, _ in self.orders[since:] if unit == UNIT]

        def serve(self, conn):
            # (A compositor that ends with something of ours unread resets the connection, and one that has ended
            # takes no answer.)
            try:
                self.talks(conn)
            except ConnectionError:
                pass

        def talks(self, conn):
            if self.delay is None:
                self.conns.append(conn)
                return
            time.sleep(self.delay)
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
                elif member in STARTS + ("StopUnit",) and self.refuses == member and words[0] != self.spares:
                    self.froms.append(conn)
                    self.orders.append((member, words[0], words[1]))
                    self.refuses = None
                    self.message(3, [*back, (4, "s", "org.freedesktop.DBus.Error.NoReply")], conn=conn)
                elif member in STARTS + ("StopUnit",):
                    self.froms.append(conn)
                    self.orders.append((member, words[0], words[1]))
                    def done(reply=reply, member=member, back=back):
                        if self.does == "missing" and words[0] != self.spares and (member in STARTS or words[0] == TARGET):
                            self.message(3, [*back, (4, "s", "org.freedesktop.systemd1.NoSuchUnit")], conn=conn)
                            return
                        reply("o", string(b"", "/org/freedesktop/systemd1/job/1"))
                        # (The voice's target is no unit whose state anybody reads.)
                        if words[0] == UNIT:
                            self.turns("inactive" if member == "StopUnit" else "failed" if self.does == "fails" else "active")
                    if self.holds == member and words[0] != self.spares:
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
                    # (The thread of another of its connections tells this too, and may have taken it out.)
                    with contextlib.suppress(ValueError):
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


FAILED = "The screen reader is not working."
# What the compositor says as the keys turn it on in the two setups: the reader itself says "on", once it is.
STARTING = "Starting the screen reader"
VOLUME_UP, A_KEY = 115, 30
VOLUME_TOOL = """#!/bin/sh
[ "$1" = get-volume ] && echo "Volume: 0.50"
[ "$1" = inspect ] && echo 'device.api = "bluez5"'
exit 0
"""


LINGERS = 0.7


class ReaderSocket:
    """The stick's stand-in for the reader's socket: each connection, and whether the compositor closed it."""

    def __init__(self, path):
        self.conns, self.closes, self.left, self.refused = [], False, 0.0, 0
        self.listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
        self.listener.bind(path)
        self.listener.listen(8)
        threading.Thread(target=self.accepts, daemon=True).start()

    def accepts(self):
        while True:
            try:
                conn, _ = self.listener.accept()
            except OSError:
                return
            one = {"conn": conn, "came": time.monotonic(), "gone": False}
            self.conns.append(one)
            # The base's holds one at a time, and the one that was closed takes a moment to be over: what
            # comes meanwhile is closed at once.
            is_early = time.monotonic() - self.left < LINGERS
            self.refused += is_early
            if self.closes or is_early:
                conn.close()
                one["gone"] = True
            else:
                threading.Thread(target=self.reads, args=(one,), daemon=True).start()

    def reads(self, one):
        try:
            while one["conn"].recv(64):
                pass
        except OSError:
            pass
        self.left = time.monotonic()
        one["gone"] = True

    def open(self):
        return [c for c in self.conns if not c["gone"]]


def setups(hc, renderer, target, work, say):
    """The setup of a new computer and the installer's stick, where the reader itself runs (T2710)."""
    for name in ("computer", "stick"):
        is_stick = name == "stick"
        rt = os.path.join(work, f"{renderer}-reader-runs-{name}")
        desktop, home = os.path.join(rt, "desktop"), os.path.join(rt, "home")
        for d in (rt, desktop, home, os.path.join(rt, "speech-dispatcher")):
            os.mkdir(d, 0o700)
        bus, system = bus_with(hc)(os.path.join(rt, "bus")), bus_with(hc)(os.path.join(rt, "system-bus"))
        voice = hc.Voice(os.path.join(rt, "speech-dispatcher", "speechd.sock"))
        line = ReaderSocket(os.path.join(rt, "reader.sock"))
        sleeper = subprocess.Popen(["sleep", "600"])
        # On the stick the system's manager says which process the reader's unit runs.
        bus.pids = system.pids = {READER: sleeper.pid}
        pids, tool = os.path.join(rt, "reader.pid"), os.path.join(rt, "wpctl")
        with open(pids, "w") as f:
            f.write(str(sleeper.pid))
        with open(tool, "w") as f:
            f.write(VOLUME_TOOL)
        os.chmod(tool, 0o700)
        env = {"XDG_SESSION_CLASS": "greeter", "HOME": home, "ROUGE_SETUP": name, "LANG": "C.UTF-8", "LC_ALL": "", "LC_MESSAGES": "",
               "DBUS_SESSION_BUS_ADDRESS": f"unix:path={rt}/bus", "DBUS_SYSTEM_BUS_ADDRESS": f"unix:path={rt}/system-bus",
               "ROUGE_COMPOSITOR_TEST_INPUT": "1", "ROUGE_SHORTCUT_KEY_FOLDER": desktop, "ROUGE_COMPOSITOR_LOG": "trace",
               "ROUGE_COMPOSITOR_TEST_READER_PID": pids, "ROUGE_COMPOSITOR_TEST_WPCTL": tool,
               "ROUGE_COMPOSITOR_TEST_READER_LATE_MS": "2500"}
        if is_stick:
            env.update(ROUGE_READER_SOCKET=os.path.join(rt, "reader.sock"), ROUGE_VOICE_SOCKET=voice.path)
        comp, ctl, cenv, log = hc.lock_start(renderer, target, rt, f"wayland-reader-runs-{name}", None, env, how="open")
        logged = lambda: open(os.path.join(rt, f"wayland-reader-runs-{name}.log"), errors="replace").read()
        app = None
        try:
            app = hc.Probe(target, cenv)
            app("toplevel 300 200 3355aa")
            chord = lambda: hc.press(ctl, F5, held=(META,))
            is_on = lambda: hc.ask(ctl, {"cmd": "lock_state"})["reader"]
            count = lambda text: voice.texts().count(text)
            heard = lambda text, n=1, within=5: bool(hc.wait_for(lambda: count(text) >= n, within, 0.02))
            # What starts and ends the reader, in each place.
            orders = lambda since=0: [member for member, unit, _ in bus.orders[since:] if unit == UNIT]
            starts = (lambda: len(line.conns)) if is_stick else (lambda: sum(m in STARTS for m in orders()))
            runs = (lambda: len(line.open()) == 1) if is_stick else (lambda: orders()[-1:] == ["RestartUnit"] or orders()[-1:] == ["StartUnit"])
            ended = (lambda: line.open() == []) if is_stick else (lambda: orders()[-1:] == ["StopUnit"])

            def key_of(code=A_KEY):
                """A key pressed: whether the app got it, and whether the reader was told it."""
                app("keylog")
                told = len(bus.events)
                hc.press(ctl, code)
                time.sleep(0.2)
                return f"{code}+" in app("keylog"), len(bus.events) > told

            if is_stick:
                time.sleep(0.5)
                say(line.conns == [] and not is_on(), f"{name}: off at the start, and no connection is made: {len(line.conns)}")
            else:
                say(hc.wait_for(lambda: orders() == ["StopUnit"]) and not is_on(), f"{name}: a reader from before is stopped at the start: {orders()}")
            say(hc.wait_for(lambda: bus.ours is not None), f"{name}: the keyboard's interface is served")
            chord()
            say(hc.wait_for(runs) and heard(STARTING) and count("Screen reader on") == 0, f"{name}: the keys start the reader, and the voice says that it starts, not that it is on: {orders()}, {len(line.conns)}, {voice.texts()}")
            error = bus.call("GrabKeyboard")
            said = key_of()
            say(error is None and said == (False, True), f"{name}: the reader that was started gets the keys, and no app: {error}, {said}")
            time.sleep(3)
            say(count(FAILED) == 0, f"{name}: a reader that came is not said to fail: {voice.texts()}")
            # The volume keys beside the reader: said with the lowest priority. (A reader that grabs every key
            # has these too, as in a person's session.)
            bus.call("UngrabKeyboard")
            hc.press(ctl, VOLUME_UP)
            is_said = heard("55")
            say(is_said and voice.asked("SET self PRIORITY notification") == 1, f"{name}: the volume's figure cuts no other off: {is_said}, {voice.texts()}")
            # A password typed while the reader grabs: nothing of it in our log or our voice.
            bus.call("GrabKeyboard")
            hc.press(ctl, *(hc.KEYS[c] for c in SECRET))
            time.sleep(0.3)
            found = hc.never_said(voice, logged(), [SECRET])
            say(found == [], f"{name}: of what is typed nothing is told the voice or the log: {found}")
            chord()
            say(hc.wait_for(ended) and heard("Screen reader off"), f"{name}: the keys end it: {orders()}, {line.open()}")
            said = key_of()
            bus.call("GrabKeyboard")
            after = key_of()
            say(said == after == (True, False), f"{name}: ended, it has no key and asking gives it none: {said}, {after}")

            # One that does not ask for its keys: one sentence, once.
            chord()
            say(heard(FAILED, 1, 6), f"{name}: a reader that does not come is said: {voice.texts()}")
            time.sleep(3.5)
            say(count(FAILED) == 1 and is_on(), f"{name}: once, and it is still waited for: {count(FAILED)}, {is_on()}")
            chord()
            hc.wait_for(ended)
            heard("Screen reader off", 2)

            # Not the one that was started: no key.
            with open(pids, "w") as f:
                f.write("1")
            chord()
            hc.wait_for(runs)
            error = bus.call("GrabKeyboard")
            said = key_of()
            say(error is not None and said == (True, False), f"{name}: another process gets no key: {error}, {said}")
            chord()
            hc.wait_for(ended)
            # (The voice hears it on a connection of its own, perhaps later than the reader ends. The next part
            # counts what is said.)
            is_off_said = heard("Screen reader off", 3)
            say(is_off_said, f"{name}: each end by the keys is said: {count('Screen reader off')}")
            with open(pids, "w") as f:
                f.write(str(sleeper.pid))

            # One that keeps ending: five starts, one sentence, and off.
            if is_stick:
                line.closes = True
            else:
                bus.does = "fails"
            began, offs, failures = starts(), count("Screen reader off"), count(FAILED)
            chord()
            cancels = lambda: sum(c["asked"].count("CANCEL self") for c in voice.conns)
            # (It is said not to work while it is still being started.)
            is_told = heard(FAILED, failures + 1, 10) and is_on()
            before = cancels()
            is_given_up = bool(hc.wait_for(lambda: not is_on(), 30, 0.1))
            time.sleep(2)
            say(is_given_up and starts() - began == 5 and count(FAILED) == failures + 1 and count("Screen reader off") == offs and hc.wait_for(ended),
                f"{name}: a reader that keeps ending is started five times, said to fail once and is off: {is_given_up}, {starts() - began}, said {count(FAILED) - failures}, off said {count('Screen reader off') - offs}, {ended()}, {voice.texts()[-3:]}")
            say(is_told and cancels() == before, f"{name}: giving it up does not cut that sentence off: {is_told}, {cancels() - before} cancels")
            if is_stick:
                line.closes = False
                say(orders() == [] and system.orders == [], f"stick: no service manager is asked for the reader: {orders()}, {system.orders}")
                chord()
                say(hc.wait_for(runs), "stick: and asked again, it is connected to again")
                # Off and on at once: the first try finds the old one still there.
                early = line.refused
                chord()
                time.sleep(0.05)
                chord()
                is_back = bool(hc.wait_for(lambda: line.refused > early and len(line.open()) == 1, 4, 0.05))
                time.sleep(1.5)
                say(is_back and len(line.open()) == 1 and is_on(), f"stick: off and on at once ends on, after a second try: {line.refused - early}, {len(line.open())}, {is_on()}")
                chord()
                chord()
                chord()
                time.sleep(2.5)
                say(line.open() == [] and not is_on(), f"stick: off, on and off at once ends off: {len(line.open())}, {is_on()}")
                time.sleep(LINGERS)
                chord()
                hc.wait_for(runs)
                # Not the process that the system's manager has for the unit.
                system.pids = {READER: 1}
                bus.call("UngrabKeyboard")
                error = bus.call("GrabKeyboard")
                said = key_of()
                say(error is not None and said == (True, False), f"stick: a process that is not the unit's main one gets no key: {error}, {said}")
                system.pids = {READER: sleeper.pid}
                line.conns[-1]["conn"].shutdown(socket.SHUT_RDWR)
                said = hc.wait_for(lambda: len(line.open()) == 1 and line.open()[0] is line.conns[-1] and len(line.conns) > began + 6, 5)
                say(said, f"stick: one that dies is connected to again: {len(line.conns)}")
            say(os.listdir(desktop) == [] and os.listdir(home) == [], f"{name}: nothing is written: {os.listdir(desktop)}, {os.listdir(home)}")
        finally:
            sleeper.kill()
            voice.close()
            line.listener.close()
            if app:
                app.close()
            hc.stop(comp, log)


def late_managers(hc, renderer, target, work, say):
    """A session bus that answers two seconds late, and one that never does, with a service manager's tool that is
    as slow: nothing of the compositor waits for either."""
    for name, delay in (("late", 2), ("never", None)):
        for place in ("computer", "stick"):
            rt = os.path.join(work, f"{renderer}-reader-{name}-{place}")
            home, tools = os.path.join(rt, "home"), os.path.join(rt, "bin")
            for d in (rt, home, tools):
                os.mkdir(d, 0o700)
            with open(os.path.join(tools, "systemctl"), "w") as f:
                f.write(f"#!/bin/sh\nexec sleep {2 if delay else 30}\n")
            os.chmod(os.path.join(tools, "systemctl"), 0o700)
            bus = bus_with(hc)(os.path.join(rt, "bus"))
            bus.delay = delay
            notify = socket.socket(socket.AF_UNIX, socket.SOCK_DGRAM)
            notify.bind(os.path.join(rt, "notify"))
            notify.settimeout(10)
            env = {"XDG_SESSION_CLASS": "greeter", "HOME": home, "ROUGE_SETUP": place, "PATH": f"{tools}:{os.environ['PATH']}",
                   "NOTIFY_SOCKET": os.path.join(rt, "notify"), "DBUS_SESSION_BUS_ADDRESS": f"unix:path={rt}/bus",
                   "DBUS_SYSTEM_BUS_ADDRESS": f"unix:path={rt}/no-bus", "ROUGE_COMPOSITOR_TEST_INPUT": "1",
                   "ROUGE_READER_SOCKET": os.path.join(rt, "no-reader.sock")}
            began = time.monotonic()
            comp, ctl, cenv, log = hc.lock_start(renderer, target, rt, f"wayland-reader-{name}-{place}", None, env, how="open")
            app = None
            try:
                word = b""
                while b"READY=1" not in word:
                    word = notify.recv(4096)
                ready = time.monotonic() - began
                app = hc.Probe(target, cenv)
                app("toplevel 300 200 3355aa")
                focused = bool(hc.wait_for(lambda: any(w["focused"] for w in hc.ask(ctl, {"cmd": "windows"})["windows"]), 3))
                before = time.monotonic()
                hc.press(ctl, F5, held=(META,))
                is_on = bool(hc.wait_for(lambda: hc.ask(ctl, {"cmd": "lock_state"})["reader"], 2))
                keys = time.monotonic() - before
                say(ready < 1.5 and focused and is_on and keys < 0.5,
                    f"{place}, a manager that answers {name}: ready in {ready:.2f} s, the window has the keyboard {focused}, the keys count {is_on} in {keys:.2f} s")
            finally:
                if app:
                    app.close()
                hc.stop(comp, log)
                notify.close()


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
        # A stick that names no socket for a reader has none; the setup's reader is this file's `setups`.
        if is_stick:
            env["ROUGE_SETUP"] = "stick"
        env["ROUGE_COMPOSITOR_TEST_READER_LATE_MS"] = "600000"
        manager.spares = UNIT
        args = ("--no-shell-folders",) if is_setup else ("--shell-folders", shell)
        comp, ctl, cenv, log = hc.lock_start(renderer, target, rt, f"wayland-reader-{name}", None, env, args, how="open" if is_setup else "locked")
        drawer = window = None
        # (The voice's thread's: the reader's has its own orders in the setup, the target's among them.)
        orders = manager.voices
        # On the stick nothing is ordered of anybody.
        want = lambda *asked: [] if is_stick else list(asked)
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
                    line = True if drawer is None else ("reader" in drawer.answers()) is want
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
            # (On the stick connecting starts the voice, and its first answer takes its time.)
            voice.slow = 1.5 if is_stick else 0
            chord(F5, META)
            say(is_on(True), f"{name}: Command-F5 turns it on, and the lock's line says so")
            # (A stick that names no socket is a setup whose reader does not come.)
            word = STARTING if is_setup else "Screen reader on"
            say(hc.wait_for(lambda: word in voice.texts(), 4) and hc.wait_for(lambda: orders() == want(START)),
                f"{name}: the voice says so, after a start that is ordered but on the stick: {orders()}, {voice.texts()}")
            chord(S, META, ALT)
            say(is_on(False), f"{name}: Command-Option-S turns it off")
            voice.slow = 0
            say(hc.wait_for(lambda: voice.texts()[-1:] == ["Screen reader off"]) and orders() == want(START),
                f"{name}: \"off\" is said, and the target stays for now: {orders()}, {voice.texts()}")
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
            say(after["stage"] == before["stage"] and (drawer is None or bool(hc.wait_for(lambda: typed() == len(SECRET)))),
                f"{name}: many presses leave the field as it was and open nothing: {drawer and typed()}, {before['stage']} then {after['stage']}")
            if drawer:
                hc.press(ctl, hc.ENTER)
                sent = bool(hc.wait_for(lambda: accounts.tries, 5)) and accounts.tries[0].raw
                say(sent == SECRET.encode(), f"{name}: and the password that is sent is what was typed")
            began = time.monotonic()
            say(orders(rapid) == [], f"{name}: press after press starts and stops nothing: {orders(rapid)}")
            readers = [member for member, unit, _ in manager.orders if unit == UNIT]
            say(bool(readers) is (name == "setup"), f"{name}: the reader's unit is asked for in setup alone: {readers[:4]}")
            # Ten seconds after the keys the connection goes, and at sign-in the target is stopped: in the
            # setup it stays.
            conn = voice.conns[-1]
            stops = [STOP] if name == "sign-in" else []
            is_over = hc.wait_for(lambda: (conn["gone"] and orders(rapid) == stops), 12)
            took = time.monotonic() - began
            time.sleep(1)
            say(is_over and took > 8 and orders(rapid) == stops, f"{name}: the last wish holds, ten seconds after the keys: {orders(rapid)}, {took:.1f} s")
            told = json.dumps(drawer.lines()) if drawer else ""
            found = hc.never_said(voice, logged(), [SECRET])
            say(found == [] and not any(SECRET[i:i + 4] in told for i in range(len(SECRET) - 3)),
                f"{name}: what was typed is in no log, on no line and not told the voice: {found}")
            say({unit for _, unit in orders()} == set() if is_stick else {unit for _, unit in orders()} == {TARGET}, f"{name}: no other unit is ordered: {orders()[:4]}")
            say(other.orders == [] and named.conns == [] and (not is_stick or manager.orders == []),
                f"{name}: no other unit and no other manager is asked, no other socket opened: {orders()[:4]}, {other.orders}, {len(named.conns)}")
            say(os.listdir(desktop) == [] and os.listdir(home) == [], f"{name}: nothing is written: {os.listdir(desktop)}, {os.listdir(home)}")
            if is_stick:
                stick_again(hc, say, chord, voice, logged)
            if name == "sign-in":
                voice_dies(hc, say, chord, ctl, voice, manager, orders, logged)
        finally:
            voice.close()
            named.close()
            for p in (window, drawer and drawer.p):
                if p:
                    p.close()
            hc.stop(comp, log)
            accounts.stop()
            listener.close()


def stick_again(hc, say, chord, voice, logged):
    """On the stick every new connection may have to start the voice; one that has answered has a second."""
    n = len(voice.texts())
    voice.slow = 1.5
    chord(F5, META)
    is_heard = hc.wait_for(lambda: voice.texts()[n:] == [STARTING], 4)
    say(is_heard, f"stick: a first answer after a second and a half is still heard: {voice.texts()[n:]}")
    voice.slow = 0
    voice.held.clear()
    lines = logged().count("the voice does not say it")
    n = len(voice.texts())
    chord(F5, META)
    time.sleep(1.5)
    voice.held.set()
    time.sleep(0.5)
    say(voice.texts()[n:] == [] and logged().count("the voice does not say it") == lines + 1,
        f"stick: a later sentence on the same connection has a second, with one line: {voice.texts()[n:]}")


def voice_dies(hc, say, chord, ctl, voice, manager, orders, logged):
    """A voice that ends while nothing is asked of it: its target is ordered again (T2675), once, and no
    connection is made before there is something to say."""
    since, n = len(manager.orders), len(voice.texts())
    chord(F5, META)
    is_on = hc.wait_for(lambda: voice.texts()[n:] == ["Screen reader on. annwyl"] and orders(since) == [START], 5)
    say(is_on, f"sign-in: on, before the voice dies: {orders(since)}, {voice.texts()[n:]}")
    since, conns = len(manager.orders), len(voice.conns)
    lines = logged().count("the voice does not say it")
    voice.drop()
    is_asked = hc.wait_for(lambda: orders(since) == [START], 5)
    time.sleep(3)
    say(is_asked and orders(since) == [START] and len(voice.conns) == conns,
        f"sign-in: a voice that dies while idle has its target ordered once, and nothing connects: {orders(since)}, {len(voice.conns) - conns}")
    n = len(voice.texts())
    hc.told_to(ctl, {"cmd": "voice_say", "text": "once more", "lang": "en"})
    is_heard = hc.wait_for(lambda: voice.texts()[n:] == ["once more"], 5)
    say(is_heard and logged().count("the voice does not say it") == lines, f"sign-in: and the next sentence is said: {voice.texts()[n:]}")
    chord(F5, META)
    hc.wait_for(lambda: voice.texts()[-1:] == ["Screen reader off"], 5)
    since = len(manager.orders)
    voice.drop()
    time.sleep(3)
    say(START not in orders(since), f"sign-in: with the reader off a voice that ends orders no start: {orders(since)}")


def farewells(hc, renderer, target, work, say):
    """At sign-in the voice's target goes ten seconds after the reader is turned off, not if it is on again by then;
    an order that fails is given again, some times; a unit that is not there is one line in the log. (No program
    draws and there is nobody to name, so that the two keys' sentences are all that is said.)"""
    rt = os.path.join(work, f"{renderer}-reader-farewells")
    home = os.path.join(rt, "home")
    for d in (rt, home, os.path.join(rt, "speech-dispatcher")):
        os.mkdir(d, 0o700)
    manager = bus_with(hc)(os.path.join(rt, "bus"))
    voice = hc.Voice(os.path.join(rt, "speech-dispatcher", "speechd.sock"))
    env = {"XDG_SESSION_CLASS": "greeter", "HOME": home, "LANG": "C.UTF-8", "LC_ALL": "", "LC_MESSAGES": "",
           "DBUS_SESSION_BUS_ADDRESS": f"unix:path={rt}/bus", "DBUS_SYSTEM_BUS_ADDRESS": f"unix:path={rt}/no-bus",
           "ROUGE_COMPOSITOR_TEST_INPUT": "1", "ROUGE_COMPOSITOR_LOG": "trace"}
    comp, ctl, cenv, log = hc.lock_start(renderer, target, rt, "wayland-reader-farewells", None, env, ("--no-shell-folders",), how="locked")
    try:
        hc.wait_for(lambda: hc.ask(ctl, {"cmd": "lock_state"})["reader"] is False)
        chord = lambda code, *held: hc.press(ctl, code, held=held)
        logged = lambda: open(os.path.join(rt, "wayland-reader-farewells.log"), errors="replace").read()
        farewell_words(hc, say, chord, voice, manager, manager.voices, logged)
    finally:
        voice.close()
        hc.stop(comp, log)


def farewell_words(hc, say, chord, voice, manager, orders, logged):
    on = "Screen reader on"
    since_of = lambda: len(manager.orders)
    waits = lambda want, since, within=5: bool(hc.wait_for(lambda: orders(since) == want, within, 0.01))

    def turns(word, want):
        since, n = since_of(), voice.texts().count(word)
        chord(F5, META)
        is_said = hc.wait_for(lambda: voice.texts().count(word) > n, 5, 0.01)
        say(is_said and waits(want, since), f"sign-in: {word}: said, with {want}: {is_said}, {orders(since)}")

    turns(on, [START])
    began, since = time.monotonic(), since_of()
    turns("Screen reader off", [])
    is_stopped = waits([STOP], since, 12)
    took = time.monotonic() - began
    say(is_stopped and 9.5 < took < 11.5, f"the target is stopped ten seconds after the keys: {took:.1f} s")
    turns(on, [START])
    since = since_of()
    turns("Screen reader off", [])
    time.sleep(5)
    turns(on, [])
    time.sleep(7)
    say(orders(since) == [], f"on again in time, the target is neither stopped nor started: {orders(since)}")

    # Orders that the manager does not take, or does not answer.
    manager.refuses, since = "StopUnit", since_of()
    turns("Screen reader off", [])
    say(waits([STOP, STOP], since, 15), f"a stop that is refused is ordered again: {orders(since)}")
    time.sleep(3)
    say(orders(since) == [STOP, STOP], f"and no more once it is taken: {orders(since)}")
    turns(on, [START])
    manager.holds, since = "StopUnit", since_of()
    turns("Screen reader off", [])
    is_held = bool(hc.wait_for(lambda: manager.held, 12))
    chord(F5, META)
    is_started = bool(hc.wait_for(lambda: orders(since)[-1:] == [START], 6))
    manager.release()
    time.sleep(3)
    say(is_held and is_started and orders(since)[0] == STOP and orders(since)[-1] == START,
        f"a start after a stop that was not answered is the last order: {is_held}, {is_started}, {orders(since)}")

    turns("Screen reader off", [])
    time.sleep(11)
    voice.close()
    os.unlink(voice.path)
    manager.does = "missing"
    count = lambda line: sum(line in l for l in logged().splitlines())
    units, voices, since = count("the voice's unit is not ordered"), count("the voice does not say it"), since_of()
    chord(F5, META)
    time.sleep(13)
    say(orders(since) == [START] * 5, f"a unit that is not there is asked for five times and no more: {len(orders(since))}")
    for _ in range(2):
        chord(F5, META)
        time.sleep(0.3)
    say(hc.wait_for(lambda: orders(since).count(START) > 5, 6), f"and anew at the next change: {orders(since)[5:]}")
    time.sleep(6)
    lines = count("the voice's unit is not ordered") - units, count("the voice does not say it") - voices
    say(lines == (1, 0), f"silence, and one line in the log: {lines}")
    # A stop that finds no unit ends that failure: the next one has its line.
    since = since_of()
    chord(F5, META)
    is_stopped = hc.wait_for(lambda: orders(since)[-1:] == [STOP], 14)
    time.sleep(3)
    say(is_stopped and orders(since).count(STOP) == 1 and orders(since)[-1] == STOP,
        f"off: the target that is not there is stopped once: {orders(since)}")
    chord(F5, META)
    is_told = hc.wait_for(lambda: count("the voice's unit is not ordered") - units == 2, 6)
    now = count("the voice's unit is not ordered") - units
    say(is_told, f"and the next order that fails has a line again: {now}")


def target_first(hc, renderer, target, work, say):
    """In the setup of a new computer the voice's target is ordered before the reader, on the reader's own
    connection, whatever the voice's thread does: that one is held back here."""
    rt = os.path.join(work, f"{renderer}-reader-target-first")
    home = os.path.join(rt, "home")
    for d in (rt, home, os.path.join(rt, "speech-dispatcher")):
        os.mkdir(d, 0o700)
    bus = bus_with(hc)(os.path.join(rt, "bus"))
    voice = hc.Voice(os.path.join(rt, "speech-dispatcher", "speechd.sock"))
    env = {"XDG_SESSION_CLASS": "greeter", "HOME": home, "ROUGE_SETUP": "computer", "DBUS_SESSION_BUS_ADDRESS": f"unix:path={rt}/bus",
           "DBUS_SYSTEM_BUS_ADDRESS": f"unix:path={rt}/no-bus", "ROUGE_COMPOSITOR_TEST_INPUT": "1", "ROUGE_COMPOSITOR_LOG": "trace",
           "ROUGE_COMPOSITOR_TEST_READER_LATE_MS": "600000", "ROUGE_COMPOSITOR_TEST_VOICE_UNIT_DELAY_MS": "700"}
    comp, ctl, cenv, log = hc.lock_start(renderer, target, rt, "wayland-reader-target-first", None, env, ("--no-shell-folders",), how="open")
    logged = lambda: open(os.path.join(rt, "wayland-reader-target-first.log"), errors="replace").read()
    try:
        first, then = ("StartUnit", TARGET), ("RestartUnit", UNIT)
        # (A reader that was ours is started, and any other restarted.)
        is_start = lambda order: order[1] == UNIT and order[0] in STARTS
        chord = lambda: hc.press(ctl, F5, held=(META,))
        arrived = lambda since: [(member, unit) for member, unit, _ in bus.orders[since:]]

        def readers(since):
            """The reader's thread's, in the order that they arrived."""
            theirs = {c for c, (_, unit, _) in zip(bus.froms, bus.orders) if unit == UNIT}
            return [(member, unit) for c, (member, unit, _) in zip(bus.froms[since:], bus.orders[since:]) if c in theirs]

        def is_led(said):
            """Every start of the reader has the target's just before it."""
            starts = [n for n, order in enumerate(said) if is_start(order)]
            return bool(starts) and all(n > 0 and said[n - 1] == first for n in starts)

        def keys(presses):
            since = len(bus.orders)
            for _ in range(presses):
                chord()
                time.sleep(0.05)
            time.sleep(2)
            return since

        hc.wait_for(lambda: bus.orders)
        since = keys(1)
        say(arrived(since)[:1] == [first] and is_start(arrived(since)[1]) and bus.froms[since] is bus.froms[since + 1],
            f"setup: the target's start arrives first, the reader's next on the same connection: {arrived(since)}")
        since = keys(1)
        time.sleep(10)  # past the ten seconds after which sign-in stops the target
        said = arrived(since)
        say(("StopUnit", UNIT) in said and ("StopUnit", TARGET) not in said, f"setup: off, the reader is stopped and the target stays: {said}")
        keys(1)
        since = keys(2)
        say(is_led(readers(since)) and is_start(readers(since)[-1]), f"setup: off and on at once: {readers(since)}")
        keys(1)
        since = keys(3)
        say(is_led(readers(since)) and is_start(readers(since)[-1]), f"setup: on, off and on at once: {readers(since)}")
        keys(1)
        # The first order of the target, the reader's own, is refused.
        bus.spares, bus.refuses = UNIT, "StartUnit"
        since = keys(1)
        hc.wait_for(lambda: len(readers(since)) >= 4, 6)
        time.sleep(1)
        said = readers(since)
        say(len(said) == 4 and said[0] == said[2] == first and is_start(said[1]) and said[3] == then and "the voice's target is not ordered before the reader" in logged(),
            f"setup: a target that is refused: the reader starts, and anew once the target is taken: {readers(since)}")
        # And where that restart is refused, the next start is a restart too: the reader still runs without a voice.
        keys(1)
        bus.spares, bus.refuses = UNIT, "StartUnit"
        since = len(bus.orders)
        chord()
        hc.wait_for(lambda: len(readers(since)) >= 2 and bus.refuses is None, 3, 0.02)
        bus.spares, bus.refuses = TARGET, "RestartUnit"
        hc.wait_for(lambda: len(readers(since)) >= 6, 10)
        time.sleep(1)
        say(readers(since) == [first, then] * 3, f"setup: a restart that is refused is a restart again: {readers(since)}")
    finally:
        voice.close()
        hc.stop(comp, log)


def remembered(hc, renderer, target, work, say):
    """The sign-in screen where the reader is kept as on: the voice's target is ordered at the start, though
    nothing is there to be said (no program draws, and there is nobody to name)."""
    rt = os.path.join(work, f"{renderer}-reader-remembered")
    home = os.path.join(rt, "home")
    for d in (rt, home, os.path.join(rt, "speech-dispatcher")):
        os.mkdir(d, 0o700)
    kept = os.path.join(rt, "kept")
    with open(kept, "w") as f:
        f.write("on\n")
    bus = bus_with(hc)(os.path.join(rt, "bus"))
    voice = hc.Voice(os.path.join(rt, "speech-dispatcher", "speechd.sock"))
    env = {"XDG_SESSION_CLASS": "greeter", "HOME": home, "DBUS_SESSION_BUS_ADDRESS": f"unix:path={rt}/bus",
           "DBUS_SYSTEM_BUS_ADDRESS": f"unix:path={rt}/no-bus", "ROUGE_COMPOSITOR_LOG": "trace", "ROUGE_COMPOSITOR_TEST_READER_KEPT": kept}
    comp, ctl, cenv, log = hc.lock_start(renderer, target, rt, "wayland-reader-remembered", None, env, ("--no-shell-folders",), how="locked")
    try:
        is_ordered = hc.wait_for(lambda: ("StartUnit", TARGET) in [(member, unit) for member, unit, _ in bus.orders], 5)
        say(is_ordered and voice.texts() == [], f"sign-in, kept on: the voice's target is ordered with nothing to say: {bool(is_ordered)}, {voice.texts()}")
    finally:
        voice.close()
        hc.stop(comp, log)


def step(hc, renderer, target, work):
    if renderer == "gles":  # nothing of it is drawn
        return
    setups(hc, renderer, target, work, lambda ok, what: hc.check(bool(ok), f"{renderer}: {what} (T2710)"))
    remembered(hc, renderer, target, work, lambda ok, what: hc.check(bool(ok), f"{renderer}: {what} (T2709)"))
    farewells(hc, renderer, target, work, lambda ok, what: hc.check(bool(ok), f"{renderer}: {what} (T2675)"))
    target_first(hc, renderer, target, work, lambda ok, what: hc.check(bool(ok), f"{renderer}: {what} (T2710)"))
    late_managers(hc, renderer, target, work, lambda ok, what: hc.check(bool(ok), f"{renderer}: {what} (T2710)"))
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
    keeper = hc.ReaderService(os.path.join(rt, "reader.sock"))
    env["ROUGE_COMPOSITOR_TEST_READER_KEEPER"] = keeper.path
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
        # With no socket it tries for a second, and the unit is ordered once for the sentence all the same.
        os.rename(runs.path, runs.path + ".gone")
        runs.drop()
        time.sleep(1.2)
        for _ in range(2):
            n = bus.orders.count(voice)
            f5()
            time.sleep(1.5)
            say(bus.orders.count(voice) == n + 1, f"the voice's socket unit is ordered once for a sentence: {bus.orders.count(voice) - n}")
        os.rename(runs.path + ".gone", runs.path)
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
        folder = os.open(os.path.dirname(kept), os.O_RDONLY | os.O_DIRECTORY | os.O_CLOEXEC)
        fcntl.flock(folder, fcntl.LOCK_EX)  # Without it, this write can be taken for the compositor's own.
        with open(kept + ".new", "w") as f:
            f.write('{"isOn": true}\n')
        os.rename(kept + ".new", kept)
        os.close(folder)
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
            told = len(keeper.lines)
            f5()
            off = hc.wait_for(lambda: bar.reader() is False and started(since) == 5, timeout=20)
            time.sleep(1.5)
            starts = started(since)
            say(off and starts == 5 and gave_up() == n and on_disk() is True,
                f"a unit that {does}: 5 starts, then off with one line in the log, the choice kept: {starts}, {gave_up()}, {on_disk()}")
            say(typed() == [f"{A}+", f"{A}-"], f"and the desktop goes on ({does})")
            # (It is the computer's word, and the person pressed for it on: the reader ending is no press.)
            say(keeper.words()[told:] == [True], f"a reader that ends by itself ({does}) is not told as turned off: {keeper.words()[told:]} (T2709)")
        bus.does, since = "active", len(bus.orders)
        f5()
        say(ordered(since, "RestartUnit") and reads(True), f"asked again it is started again: {bus.of(since)}")
    finally:
        keeper.stop()
        bus.release()
        for app in apps:
            app.close()
        for comp, log in comps:
            hc.stop(comp, log)
        sleeper.kill()
        sleeper.wait()
