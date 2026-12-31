"""The screen reader's keys (T2603, reader.rs): org.freedesktop.a11y.KeyboardMonitor.

The session bus is a stand-in that also answers for the service manager. A caller is a name on it and a process of
the check's own, whose pidfd the bus gives. No check can make a unit where there is no service manager, so the
process that the file of ROUGE_COMPOSITOR_TEST_READER_PID names counts as one in the reader's unit (a test build
alone); every other process is asked of the kernel, as in the image, and is in no such unit.

Each of these is a fault that was put back and seen here: any process taken for one in the unit; unit files not
looked at; any process of the unit taken for its main one; a main process that changes not heeded; a
caller that goes not forgotten; keys told under the lock; a release told whose press was not; the
reader's modifier shown to the seat; no second press; the interface served at the sign-in screen; more than
one call of a caller waiting; no bound on the calls that wait; a change during a check not heeded; a caller
watched for leaving only after its check, or every name watched; a unit at another path taken; the key that
lights a dark screen taken."""

import os
import re
import socket
import struct
import subprocess
import threading
import time

SECONDS = (12, 0)
MANAGER, PATH, IFACE = "org.freedesktop.a11y.Manager", "/org/freedesktop/a11y/Manager", "org.freedesktop.a11y.KeyboardMonitor"
READER, OTHER, NOFD, INSIDE, MANAGER_NAME = ":1.50", ":1.60", ":1.70", ":1.80", ":1.2"
UNIT_FILE = "/usr/lib/systemd/user/rouge-screen-reader.service"
A, Q, G, H, J, CTRL, SHIFT, CAPS, META = 30, 16, 34, 35, 36, 29, 42, 58, 125
CAPS_SYM = 0xffe5
UNIT_PATH = "/org/freedesktop/systemd1/unit/rouge_2dscreen_2dreader_2eservice"


def pad(b, n):
    return b + bytes(-len(b) % n)


def string(b, s):
    return pad(b, 4) + struct.pack("<I", len(s)) + s.encode() + b"\0"


def fields_of(data):
    """A message's header fields: code -> value."""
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


def bus_with(hc):
    class ReaderBus(hc.LoginBus):
        def __init__(self, path):
            self.pids, self.replies, self.signals_seen, self.requested = {}, {}, [], []
            self.fragment, self.drop_ins, self.main, self.ours = UNIT_FILE, [], 0, None
            # The unit's object, and in their order the rules that are set and dropped and the callers asked about.
            self.unit_path, self.asked = UNIT_PATH, []
            # While `holding`, what a caller's check asks first is answered at `release`; `then_main`: the manager
            # says that the main process is another just before it answers with the one it was.
            self.holding, self.held, self.then_main = False, [], None
            # How many times it was asked to tell of changes, and how many of the next it refuses.
            self.subscribed, self.not_yet = 0, 0
            super().__init__(path)

        def serve(self, conn):
            f = conn.makefile("rb")
            f.read(1)
            while (line := f.readline().strip()) != b"BEGIN":
                if not line:
                    return
                conn.sendall({b"AUTH": b"OK " + b"0" * 32, b"NEGOTIATE_UNIX_FD": b"AGREE_UNIX_FD"}.get(line.split()[0], b"ERROR") + b"\r\n")
            while len(head := f.read(16)) == 16:
                _, kind, _, _, size_of_body, serial, size = struct.unpack("<cBBBIII", head)
                rest = f.read(size + -size % 8 + size_of_body)
                fields, body = fields_of(rest[:size]), rest[size + -size % 8:]
                member = fields.get(3)
                if kind in (2, 3):
                    self.replies[fields[5]] = fields.get(4)
                    continue
                if kind == 4:
                    if member == "KeyEvent":
                        released, state, sym, unichar, code = struct.unpack("<IIIIH", body[:18])
                        self.signals_seen.append((fields.get(6), bool(released), state, sym, unichar, code))
                    continue
                back = [(5, "u", serial), (7, "s", "org.freedesktop.DBus")]
                reply = lambda *more, **kw: self.message(2, back, *more, conn=conn, **kw)
                first = body[4:4 + struct.unpack("<I", body[:4])[0]].decode(errors="replace") if len(body) > 4 else ""
                if member == "Hello":
                    reply("s", string(b"", ":1.7"))
                elif member == "RequestName":
                    self.requested.append(first)
                    if first == MANAGER:
                        self.ours = conn
                    reply("u", struct.pack("<I", 1))
                elif member == "Subscribe":
                    self.subscribed += 1
                    if self.not_yet:
                        self.not_yet -= 1
                        self.message(3, [*back, (4, "s", "org.freedesktop.DBus.Error.NoReply")], conn=conn)
                    else:
                        reply()
                elif member in ("AddMatch", "RemoveMatch"):
                    self.asked.append((member, first))
                    reply()
                elif member == "GetConnectionCredentials" and first in self.pids:
                    self.asked.append((member, first))
                    if self.holding:
                        self.held.append(lambda reply=reply, first=first: self.credentials(reply, first))
                    else:
                        self.credentials(reply, first)
                elif member == "GetNameOwner":
                    reply("s", string(b"", MANAGER_NAME))
                elif member == "Get" and b"MainPID" in body:
                    was = self.main
                    if self.then_main is not None:
                        self.says_main(self.then_main)
                        self.then_main = None
                    reply("v", b"\x01u\0\0" + struct.pack("<I", was))
                elif member == "GetUnit":
                    reply("o", string(b"", self.unit_path))
                elif member == "Get" and b"FragmentPath" in body:
                    reply("v", string(b"\x01s\0\0", self.fragment))
                elif member == "Get" and b"DropInPaths" in body:
                    files = b""
                    for name in self.drop_ins:
                        files = string(files, name)
                    reply("v", b"\x02as\0" + struct.pack("<I", len(files)) + files)
                else:
                    reply()

        def credentials(self, reply, name):
            fd = None if name == NOFD else os.pidfd_open(self.pids[name])
            entry = string(bytes(8), "ProcessFD" if fd is not None else "UnixUserID")
            entry = pad(entry + (b"\x01h\0" if fd is not None else b"\x01u\0"), 4) + struct.pack("<I", 0 if fd is not None else os.getuid())
            value = struct.pack("<I", len(entry) - 8) + entry[4:]
            reply("a{sv}", value, fds=[fd] if fd is not None else ())
            if fd is not None:
                os.close(fd)

        def release(self):
            hc.wait_for(lambda: self.held)
            self.holding = False
            while self.held:
                self.held.pop(0)()

        def send(self, sender, member, signature="", body=b""):
            """A method call whose answer is not waited for: its serial."""
            serial = self.serial + 1
            self.message(1, [(1, "o", PATH), (2, "s", IFACE), (3, "s", member), (6, "s", ":1.7"), (7, "s", sender)],
                         signature, body, conn=self.ours)
            return serial

        def call(self, sender, member, signature="", body=b""):
            """A method call from `sender` to the compositor: the error's name, None for none."""
            serial = self.send(sender, member, signature, body)
            hc.wait_for(lambda: serial in self.replies)
            return self.replies.get(serial, "(no answer)")

        def grabs(self, sender, modifiers, strokes):
            body = struct.pack("<I", 4 * len(modifiers)) + b"".join(struct.pack("<I", m) for m in modifiers)
            body = pad(body, 4) + struct.pack("<I", 8 * len(strokes))
            body = pad(body, 8) + b"".join(struct.pack("<II", *s) for s in strokes)
            return self.call(sender, "SetKeyGrabs", "aua(uu)", body)

        def main_is(self, pid):
            """The unit's main process is another from now on, and whoever listens is told."""
            self.main = pid
            self.says_main(pid)

        def says_main(self, pid):
            entry = string(bytes(8), "MainPID") + b"\x01u\0"
            entry = pad(entry, 4) + struct.pack("<I", pid)
            body = string(b"", "org.freedesktop.systemd1.Service")
            body = pad(body, 4) + struct.pack("<I", len(entry) - 8)
            body = pad(body, 8) + entry[8:]
            body = pad(body, 4) + struct.pack("<I", 0)
            self.message(4, [(1, "o", UNIT_PATH), (2, "s", "org.freedesktop.DBus.Properties"),
                             (3, "s", "PropertiesChanged"), (7, "s", MANAGER_NAME)], "sa{sv}as", body, conn=self.ours)

        def manager_came(self):
            body = string(string(string(b"", "org.freedesktop.systemd1"), ":1.90"), ":1.91")
            self.message(4, [(1, "o", "/org/freedesktop/DBus"), (2, "s", "org.freedesktop.DBus"), (3, "s", "NameOwnerChanged"),
                             (7, "s", "org.freedesktop.DBus")], "sss", body, conn=self.ours)

        def gone(self, name):
            del self.pids[name]
            self.says_gone(name)

        def says_gone(self, name):
            body = string(string(string(b"", name), name), "")
            self.message(4, [(1, "o", "/org/freedesktop/DBus"), (2, "s", "org.freedesktop.DBus"), (3, "s", "NameOwnerChanged"),
                             (7, "s", "org.freedesktop.DBus")], "sss", body, conn=self.ours)

    return ReaderBus


def step(hc, renderer, target, work):
    if renderer == "gles":  # nothing of it is drawn
        return
    rt = os.path.join(work, renderer + "-screen-reader")
    os.mkdir(rt, 0o700)
    say = lambda ok, what: hc.check(bool(ok), f"{renderer}: {what} (T2603)")
    bus = bus_with(hc)(os.path.join(rt, "bus"))
    sleepers = [subprocess.Popen(["sleep", "600"]) for _ in range(3)]
    bus.pids = {READER: sleepers[0].pid, OTHER: sleepers[1].pid, NOFD: sleepers[0].pid, INSIDE: sleepers[2].pid}
    bus.main = sleepers[0].pid
    with open(os.path.join(rt, "reader.pid"), "w") as f:
        f.write(f"{sleepers[0].pid} {sleepers[2].pid}")  # both in the unit; the first is its main one
    env = {"ROUGE_COMPOSITOR_TEST_INPUT": "1", "DBUS_SESSION_BUS_ADDRESS": f"unix:path={rt}/bus",
           "ROUGE_COMPOSITOR_TEST_READER_PID": os.path.join(rt, "reader.pid"),
           # A service that checks passwords, without which the screen is not locked by its key.
           "ROUGE_COMPOSITOR_TEST_CHECK": os.path.join(rt, "accounts")}
    hc.Accounts(env["ROUGE_COMPOSITOR_TEST_CHECK"], "right")
    comps, app = [], None
    try:
        comp, ctl, cenv, log = hc.start(renderer, target, rt, "wayland-screen-reader", env)
        comps.append((comp, log))
        app = hc.Probe(target, cenv)
        app("toplevel 300 200 3355aa")
        hc.wait_for(lambda: any(w["focused"] for w in hc.ask(ctl, {"cmd": "windows"})["windows"]))
        say(hc.wait_for(lambda: MANAGER in bus.requested and bus.ours), f"the compositor has the name {MANAGER}")

        key = lambda code, state=None: hc.told_to(ctl, {"cmd": "test_key", "code": code, **({"state": state} if state else {})})
        got = lambda: app("keylog").split()[1:]
        keys = lambda log: [k.split("+")[0] + "+" if "+" in k else k.split("-")[0] + "-" for k in log]
        press = lambda *codes: [f"{c}{s}" for c in codes for s in "+-"]

        def typed(*codes):
            """What the app gets of these keys, each pressed and let go."""
            got()
            for code in codes:
                key(code)
            return keys(got())

        def told(since, n):
            """The signals from `since` on, once there are `n` of them."""
            hc.wait_for(lambda: len(bus.signals_seen) >= since + n, timeout=3)
            return bus.signals_seen[since:]

        def asks(member, sender=READER):
            error = bus.call(sender, member)
            hc.ask(ctl, {"cmd": "windows"})  # what the call asked has reached the compositor's thread
            return error

        def grabs(modifiers, strokes, sender=READER):
            error = bus.grabs(sender, modifiers, strokes)
            hc.ask(ctl, {"cmd": "windows"})
            return error

        denied = "org.freedesktop.DBus.Error.AccessDenied"
        refused = [asks("WatchKeyboard", OTHER), asks("GrabKeyboard", OTHER), grabs([CAPS_SYM], [(0x68, 0)], OTHER)]
        say(refused == [denied] * 3 and typed(H) == press(H) and not bus.signals_seen,
            f"a program in another unit is refused and gets no key: {refused}, {bus.signals_seen}")
        say(asks("WatchKeyboard", NOFD) == denied, "a caller whose process the bus gives no pidfd for is refused")
        error = asks("WatchKeyboard", INSIDE)
        say(error == denied, f"a process in the unit that is not its main one is refused: {error}")
        for where, fragment, drop_ins in (("a unit file of the person's own", "/home/x/.config/systemd/user/rouge-screen-reader.service", []),
                                          ("a unit made at run time", "/run/user/1/systemd/transient/rouge-screen-reader.service", []),
                                          ("a drop-in of the person's own", UNIT_FILE, ["/usr/lib/systemd/user/service.d/a.conf",
                                                                                       "/home/x/.config/systemd/user/rouge-screen-reader.service.d/b.conf"])):
            bus.fragment, bus.drop_ins = fragment, drop_ins
            error = asks("WatchKeyboard")
            say(error == denied, f"with {where} the reader is refused: {error}")
        bus.fragment, bus.drop_ins = UNIT_FILE, ["/usr/lib/systemd/user/service.d/a.conf"]
        bus.unit_path = UNIT_PATH + "_2d"
        error = asks("WatchKeyboard")
        say(error == denied, f"a unit at another path than the one listened to is refused: {error}")
        bus.unit_path = UNIT_PATH

        since = len(bus.signals_seen)
        error = asks("WatchKeyboard")
        app_got = typed(A)
        seen = told(since, 2)
        say(error is None and app_got == press(A) and seen == [(READER, False, 0, 0x61, 0x61, A + 8), (READER, True, 0, 0x61, 0x61, A + 8)],
            f"the reader watches: it is told a key, to it alone, and the app gets it too: {error}, {app_got}, {seen}")

        # As libatspi asks: the reader's modifier, a key, and the same key with its own modifier as a high bit.
        error = grabs([CAPS_SYM], [(0x68, 0), (0x6a, 0x8000)])
        since = len(bus.signals_seen)
        app_got = typed(H, J, G)
        say(error is None and app_got == press(J, G) and len(told(since, 6)) == 6,
            f"a grabbed key is the reader's and every other goes on: {error}, {app_got}")
        got()
        key(SHIFT, "press"), key(H), key(SHIFT, "release")
        app_got = keys(got())
        say(app_got == [f"{SHIFT}+", f"{H}+", f"{H}-", f"{SHIFT}-"], f"with other modifiers than it was asked with it is the app's: {app_got}")

        got()
        since = len(bus.signals_seen)
        key(CAPS, "press"), key(A), key(SHIFT), key(CAPS, "release")
        app_got, seen = keys(got()), told(since, 6)
        say(app_got == press(SHIFT) and [s[5] - 8 for s in seen] == [CAPS, A, A, SHIFT, SHIFT, CAPS] and not any(s[2] & 2 for s in seen),
            f"while the reader's modifier is held keys are its own, Shift goes on, and Caps Lock does not turn: {app_got}, {seen}")

        app_got = typed(CAPS)
        say(app_got == [], f"pressed alone it is the reader's (also after it was used with another key): {app_got}")
        app_got = typed(CAPS)
        say(app_got == press(CAPS), f"pressed again at once it goes on: {app_got}")
        got()
        key(A)
        lock = [k for k in got() if k.startswith(f"{A}+")]
        say(lock and app("typed").split()[3] == "2", f"and Caps Lock has turned: {lock}")
        app_got = typed(CAPS)
        time.sleep(0.8)  # past the key repeat delay, which is what is tried
        app_got += typed(CAPS)
        say(app_got == [], f"a press after the key repeat delay is a first one again: {app_got}")
        typed(CAPS, CAPS)  # (Caps Lock off again)

        asks("GrabKeyboard")
        app_got = typed(A, CAPS)
        say(app_got == [], f"GrabKeyboard takes every key: {app_got}")
        hc.told_to(ctl, {"cmd": "lock"})
        hc.wait_for(lambda: hc.lock_state(ctl)["stage"] == "locked")
        since = len(bus.signals_seen)
        key(H), key(A), key(CAPS), key(CAPS)
        key(G, "press")
        hc.told_to(ctl, {"cmd": "unlock"})
        hc.wait_for(lambda: hc.lock_state(ctl)["stage"] == "open")
        key(G, "release")
        key(B := 48)
        seen = told(since, 2)
        say([s[5] - 8 for s in seen] == [B, B], f"locked, the reader is told nothing, nor of a key let go after it was typed there: {seen}")

        asks("UngrabKeyboard")
        app_got = typed(H, J)
        say(app_got == press(J), f"after UngrabKeyboard the grabs that were set stand: {app_got}")
        bus.main_is(sleepers[2].pid)
        say(hc.wait_for(lambda: typed(H) == press(H), timeout=3), "what was asked is forgotten as the unit's main process changes")
        bus.main_is(sleepers[0].pid)
        asks("WatchKeyboard"), grabs([CAPS_SYM], [(0x68, 0)])
        # A manager that comes and does not take our asking at once: the main process changed with nothing told.
        asked_before, bus.not_yet, bus.main = bus.subscribed, 2, sleepers[2].pid
        bus.manager_came()
        freed = hc.wait_for(lambda: typed(H) == press(H), timeout=8)
        say(freed and bus.subscribed - asked_before == 3,
            f"a manager that came is asked until it takes it, and the main process is then read: {bool(freed)}, {bus.subscribed - asked_before}")
        bus.main = sleepers[0].pid
        asks("WatchKeyboard"), grabs([CAPS_SYM], [(0x68, 0)])
        bus.gone(READER)
        freed = hc.wait_for(lambda: typed(H) == press(H), timeout=3)
        since = len(bus.signals_seen)
        app_got = typed(H, A)
        time.sleep(0.2)
        say(freed and app_got == press(H, A) and len(bus.signals_seen) == since,
            f"a reader that goes loses its grabs and its watch: {app_got}, {bus.signals_seen[since:]}")

        def rules(member, name):
            return [i for i, (m, rule) in enumerate(bus.asked) if m == member and "NameOwnerChanged" in rule and f"arg0='{name}'" in rule]

        added, checked = rules("AddMatch", OTHER), bus.asked.index(("GetConnectionCredentials", OTHER))
        every = [rule for m, rule in bus.asked if m == "AddMatch" and "NameOwnerChanged" in rule and "arg0=" not in rule]
        dropped = hc.wait_for(lambda: rules("RemoveMatch", OTHER) and rules("RemoveMatch", READER), timeout=3)
        say(added and added[0] < checked and not every and dropped,
            f"a caller alone is watched for leaving, from before its check until it is refused or gone: {added}, {checked}, {every}, {bool(dropped)}")

        bus.pids[READER] = sleepers[0].pid
        # It leaves between the watch and the answer about its process.
        bus.holding = True
        bus.send(READER, "GrabKeyboard")
        hc.wait_for(lambda: bus.held)
        bus.says_gone(READER)
        bus.release()
        say(hc.wait_for(lambda: typed(H) == press(H), timeout=3), "a caller that leaves while it is checked is seen as gone")

        def answers(serials):
            hc.wait_for(lambda: all(s in bus.replies for s in serials))
            hc.ask(ctl, {"cmd": "windows"})
            return [bus.replies.get(s, "(no answer)") for s in serials]

        # Three calls, the last two behind the first one's check: each is done in its turn.
        bus.holding = True
        calls = [bus.send(READER, m) for m in ("WatchKeyboard", "GrabKeyboard", "UngrabKeyboard")]
        time.sleep(0.3)  # they have reached the compositor
        bus.release()
        done, app_got = answers(calls), typed(H)
        say(done == [None, None, denied] and app_got == [],
            f"one call of a caller waits behind the checked one, in its order: {done}, {app_got}")
        asks("UngrabKeyboard")

        # One checked, four of others behind it: the other three are refused while the check waits.
        others = [f":1.5{i}" for i in range(1, 8)]
        bus.pids.update({name: sleepers[0].pid for name in others})
        bus.holding = True
        calls = [bus.send(name, "WatchKeyboard") for name in [READER] + others]
        hc.wait_for(lambda: sum(c in bus.replies for c in calls) >= 3, timeout=3)
        early = [bus.replies[c] for c in calls if c in bus.replies]
        bus.release()
        done = answers(calls)
        say(early == [denied] * 3 and done.count(None) == 5, f"calls past the few are refused at once: {early}, {done}")
        for name in others:
            bus.gone(name)

        bus.then_main = sleepers[2].pid
        error = asks("GrabKeyboard")
        app_got = typed(H)
        say(error == denied and app_got == press(H), f"a caller of the former main process is refused: {error}, {app_got}")
        bus.main = sleepers[0].pid

        asks("WatchKeyboard"), grabs([CAPS_SYM], [(0x68, 0)])

        def flood():
            for n in range(5000):
                name = f":9.{n}"
                body = string(string(string(b"", name), name), "")
                bus.message(4, [(1, "o", "/org/freedesktop/DBus"), (2, "s", "org.freedesktop.DBus"), (3, "s", "NameOwnerChanged"),
                                (7, "s", "org.freedesktop.DBus")], "sss", body, conn=bus.ours)

        flooding = threading.Thread(target=flood)
        flooding.start()
        since, began = len(bus.signals_seen), time.monotonic()
        app_got = typed(A)
        seen, took = told(since, 2), time.monotonic() - began
        during = flooding.is_alive()
        flooding.join()
        say(app_got == press(A) and len(seen) == 2 and took < 3,
            f"while names come and go a key arrives in time: {app_got}, {len(seen)} told, {took:.2f} s, flood still on: {during}")

        asks("GrabKeyboard")
        key(CTRL, "press"), key(META, "press"), key(Q), key(META, "release"), key(CTRL, "release")
        say(hc.stage_is(ctl, "locked"), f"Control-Command-Q stays the compositor's under GrabKeyboard: the screen locks: {hc.lock_state(ctl)['stage']}")

        # The sign-in screen: the same program, the same bus, and nothing served.
        before = bus.requested.count(MANAGER)
        other = os.path.join(rt, "greeter")
        os.mkdir(other, 0o700)
        comp, _, _, log = hc.start(renderer, target, other, "wayland-screen-reader-greeter", dict(env, XDG_SESSION_CLASS="greeter"))
        comps.append((comp, log))
        time.sleep(1.0)  # the person's session had the name well within this
        say(before == 1 and bus.requested.count(MANAGER) == 1, f"at the sign-in screen the name is not taken: {bus.requested}")

        # A screen that is dark and not locked (no service checks passwords here): the press only lights it.
        dim = os.path.join(rt, "dim")
        os.mkdir(dim, 0o700)
        with open(os.path.join(dim, "screen.json"), "w") as f:
            f.write('{"lockAfter": 30}')
        comp, ctl, _, log = hc.start(renderer, target, dim, "wayland-screen-reader-dim", {
            **{k: v for k, v in env.items() if k != "ROUGE_COMPOSITOR_TEST_CHECK"},
            "ROUGE_SHORTCUT_KEY_FOLDER": dim, "ROUGE_COMPOSITOR_TEST_SCREEN_SECOND_MS": "100"})
        comps.append((comp, log))
        hc.wait_for(lambda: bus.requested.count(MANAGER) == 2)
        error = grabs([CAPS_SYM], [])
        is_dark = hc.wait_for(lambda: hc.ask(ctl, {"cmd": "test_idle"})["screen"]["is_off"], 8)
        since = len(bus.signals_seen)
        key(CAPS)
        time.sleep(0.3)
        say(error is None and is_dark and len(bus.signals_seen) == since,
            f"the press that lights a dark screen is not the reader's: {error}, {is_dark}, {bus.signals_seen[since:]}")
    finally:
        if app:
            app.close()
        for comp, log in comps:
            hc.stop(comp, log)
        for p in sleepers:
            p.kill()
            p.wait()
