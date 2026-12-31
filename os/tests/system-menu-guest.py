#!/usr/bin/env python3
"""The desktop's system menu on an image (task T2200): each row that can be tried with nobody at the
computer does what it says, by the keys alone and by the pointer, and a screen reader is told of
each by its name. Run as root on the TEST or dev image, in a virtual machine or on a computer:

    printf '%s\\n%s\\n' USER PASSWORD | system-menu-guest.py [--build 64] [--restart]
    … | system-menu-guest.py --alone --sleep | --shut-down        a virtual machine only

USER is an account made for this, signed out, and is signed out at the end: the caller makes it and
wipes it. The keyboard and the pointer are two devices of this program's own (/dev/uinput), so no
hand and no KVM is needed. It takes no picture, opens no other menu of the bar and prints nothing of
the bar but the system menu's mark, since the bar may hold the name of a network. The password is
not printed.

Two sessions, one for the keys and one for the pointer, each with:
- the menu's rows, as a screen reader finds them and as it is told of each in turn;
- Escape: the menu goes, and the window has the keyboard again (the keys' session);
- Settings: opens, and has the keyboard;
- Lock Screen: locked and shown; the password opens it;
- with work under way (a stand-in: a program of the person's, named as an app's, that holds the
  line an app of ours holds, setUnfinishedWork), Sign Out asks, a screen reader is told of the control
  that has the focus, and Cancel (by the keys: Tab to it, then the space bar) leaves everything there;
  by the keys the space bar on the box only unticks and ticks it, and Escape cancels too;
- with none, Sign Out signs the person out with no question.

Sleep, Restart and Shut Down are read and not chosen, unless asked for, each by the keys in a session
of its own:
- --restart: at the very end, and only if every check before held. The caller sees the computer go and
  come back;
- --sleep and --shut-down: refused but in a virtual machine, since a computer may need a hand after
  them. The caller wakes the machine, or sees it end. After a sleep the screen is locked, and the
  password opens it.
With --alone the two sessions above are left out.

The rows are those of the desktop's 63rd build and later. Two things came with the 65th: the mark
says that it opens something and whether it is open (T2427), and a question tells which of its
buttons has the keyboard (T2430). With `--build 64` these are printed as facts and not judged. The
79th gave the question a box, which has the focus as it opens (T1806). No
arrow to the side is pressed, which the 65th changed too (T1790).

Prints `check NAME: True|False ...` and `fact NAME: ...`, then what it left behind, then `end`. The
exit status is the number of checks that did not hold.
"""
import argparse
import fcntl
import json
import os
import pwd
import re
import socket
import struct
import subprocess
import sys
import threading
import time

ROWS = ["Settings…", "Sleep", "Restart", "Shut Down", "Lock Screen", "Sign Out"]
ASKS = {"Restart", "Shut Down", "Sign Out"}  # with an ellipsis while work is under way
SETTINGS = "com.rougeos.Settings"
AGAIN = "Open Them Again When You Sign In"  # the question's box, since the 79th build
SHELL = "/usr/lib/rouge/apps/shell"
WORK = "app-org.rouge.Test.Letter@7e22.service"
# What a sign-in is given for the trial, and has no more after it: no window of the TEST image's own
# (Tasks and the demo), and an accessibility bus that says from its start that a screen reader reads:
# an app that has started keeps what it found then.
MASK = "/run/systemd/user/rouge-dev-apps.service"
READS = "/run/systemd/user/at-spi-dbus-bus.service.d/90-trial.conf"
ACCESSIBLE = "org.a11y.atspi.Accessible"
# AT-SPI's numbers of roles and states.
DIALOG, MENU_ITEM = 16, 35
CHECKED, EXPANDABLE, EXPANDED = 4, 9, 10

failed = []
build = 79


def check(name, ok, seen=""):
    if not ok:
        failed.append(name)
    print(f"check {name}: {bool(ok)} {seen if isinstance(seen, str) else json.dumps(seen, ensure_ascii=False)}"[:900], flush=True)
    return bool(ok)


def fact(name, value):
    print(f"fact {name}: {value if isinstance(value, str) else json.dumps(value, ensure_ascii=False)}"[:900], flush=True)


def run(*cmd, env=None, timeout=120):
    p = subprocess.run(cmd, capture_output=True, text=True, timeout=timeout, env=dict(os.environ, **(env or {})))
    return p.returncode, (p.stdout + p.stderr).strip()


def until(ask, seconds, every=0.1):
    """What `ask` gives once it is true, or its last answer."""
    end = time.monotonic() + seconds
    while True:
        got = ask()
        if got or time.monotonic() > end:
            return got
        time.sleep(every)


# --- the keyboard and the pointer -----------------------------------------------------------------

EV_SYN, EV_KEY, EV_ABS, LEFT, MOST = 0, 1, 3, 0x110, 9999
CTRL, META, ESC, TAB, ENTER, SPACE, HOME, DOWN, W = 29, 125, 1, 15, 28, 57, 102, 108, 17
LETTERS = {c: 2 + i for i, c in enumerate("1234567890-")}
for first, row in ((16, "qwertyuiop"), (30, "asdfghjkl"), (44, "zxcvbnm")):
    LETTERS.update({c: first + i for i, c in enumerate(row)})


def ioc(nr, size=4):
    return 1 << 30 | size << 16 | ord("U") << 8 | nr


class Input:
    """A keyboard, and a pointer that goes to a place of the screen given as two fractions."""

    def __init__(self):
        run("modprobe", "uinput")
        self.keys = self.device(b"trial keyboard", range(1, 128), 0)
        self.mouse = self.device(b"trial pointer", [LEFT], MOST)
        time.sleep(1.5)  # the desktop takes them in

    def device(self, name, keys, most):
        fd = os.open("/dev/uinput", os.O_WRONLY | os.O_NONBLOCK)
        fcntl.ioctl(fd, ioc(100), EV_KEY)
        for k in keys:
            fcntl.ioctl(fd, ioc(101), k)
        if most:
            fcntl.ioctl(fd, ioc(100), EV_ABS)
            for axis in (0, 1):
                fcntl.ioctl(fd, ioc(103), axis)
                fcntl.ioctl(fd, ioc(4, 28), struct.pack("HHiiiiii", axis, 0, 0, 0, most, 0, 0, 10))
        fcntl.ioctl(fd, ioc(3, 92), struct.pack("HHHH80sI", 3, 0x1209, 0x2750 + bool(most), 1, name, 0))
        fcntl.ioctl(fd, 0x5501)
        return fd

    def event(self, fd, *events):
        for e in events + ((EV_SYN, 0, 0),):
            os.write(fd, struct.pack("llHHi", 0, 0, *e))
        time.sleep(0.015)

    def press(self, *keys):
        for k in keys:
            self.event(self.keys, (EV_KEY, k, 1))
        for k in reversed(keys):
            self.event(self.keys, (EV_KEY, k, 0))

    def to(self, x, y):
        self.event(self.mouse, *((EV_ABS, axis, round(max(0, min(1, at)) * MOST)) for axis, at in ((0, x), (1, y))))

    def click(self):
        self.event(self.mouse, (EV_KEY, LEFT, 1))
        self.event(self.mouse, (EV_KEY, LEFT, 0))

    def close(self):
        for fd in (self.keys, self.mouse):
            fcntl.ioctl(fd, 0x5502)
            os.close(fd)


# --- the person's session -------------------------------------------------------------------------

class Person:
    def __init__(self, name, password):
        self.name, self.password = name, password
        me = pwd.getpwnam(name)
        self.runtime = f"/run/user/{me.pw_uid}"
        self.bus = f"unix:path={self.runtime}/bus"
        self.prefix = ["setpriv", f"--reuid={me.pw_uid}", f"--regid={me.pw_gid}", "--init-groups", "--", "env", "-i",
                       "PATH=/usr/bin", f"HOME={me.pw_dir}", f"XDG_RUNTIME_DIR={self.runtime}", f"DBUS_SESSION_BUS_ADDRESS={self.bus}"]
        self.unit = f"rouge-session@{name}.service"
        self.home = me.pw_dir

    def run(self, *cmd, timeout=30):
        return run(*self.prefix, *cmd, timeout=timeout)

    def is_in(self):
        return run("systemctl", "is-active", self.unit)[1] == "active"

    def is_gone(self):
        return not self.is_in() and run("mountpoint", "-q", self.home)[0] != 0

    def call(self, address, dest, path, interface, member, *args):
        """A call on a bus, as the person; its answer's values, or None where it was refused."""
        rc, out = self.run("busctl", f"--address={address}", "--json=short", "--timeout=5", "call", dest, path, interface, member, *args)
        try:
            return json.loads(out)["data"] if rc == 0 and out else None
        except ValueError:
            return None

    def sign_in(self):
        """Signed in, and the desktop started. What went wrong, or nothing."""
        rc, out = run("rouge-accounts", "signin", self.name, env={"PASSWORD": self.password})
        if rc:
            return f"sign-in: {out[-300:]}"
        rc, out = run("rouge-session", "start", self.name)
        if rc:
            return f"the session: {out[-300:]}"
        said = self.call(self.bus, "org.a11y.Bus", "/org/a11y/bus", "org.freedesktop.DBus.Properties", "Get", "ss", "org.a11y.Status", "IsEnabled")
        return "" if said and said[0]["data"] is True else f"the accessibility bus does not say that a screen reader reads: {said}"


class Desk:
    """What the compositor says."""

    def __init__(self, person):
        self.person = person
        self.path = until(self.control, 30)
        out = self.ask("info")
        size, scale = out["output"]["size"], out["output"]["scale"]
        self.width, self.height = size[0] / scale, size[1] / scale
        self.shortcut = CTRL if out["shortcut_key"] in ("control", "ctrl") else META

    def control(self):
        names = [n for n in os.listdir(self.person.runtime) if n.endswith(".control")]
        return f"{self.person.runtime}/{sorted(names)[0]}" if names else None

    def ask(self, cmd):
        with socket.socket(socket.AF_UNIX) as s:
            s.settimeout(10)
            s.connect(self.path)
            s.sendall(json.dumps({"cmd": cmd}).encode() + b"\n")
            data = b""
            while not data.endswith(b"\n"):
                got = s.recv(65536)
                if not got:
                    raise RuntimeError(f"the control socket closed on {cmd}")
                data += got
        return json.loads(data)

    def windows(self):
        return [(w["app_id"], w["focused"]) for w in self.ask("windows")["windows"] if w.get("mapped")]

    def lock(self):
        r = self.ask("lock_state")["lock"]
        return r["stage"], r["shown"]


class Reader:
    """The desktop's one program, as a screen reader meets it: what it finds, and what it is told."""

    def __init__(self, person):
        self.person = person
        self.address = person.call(person.bus, "org.a11y.Bus", "/org/a11y/bus", "org.a11y.Bus", "GetAddress")[0]
        found = until(self.shell, 40, 1)
        if not found:
            raise RuntimeError("the desktop's program is not on the accessibility bus")
        self.dest, self.root = found
        self.told = []
        self.monitor = subprocess.Popen([*person.prefix, "gdbus", "monitor", "--address", self.address, "--dest", self.dest],
                                        stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True)
        threading.Thread(target=self.listen, daemon=True).start()
        time.sleep(0.5)  # its match rule is in place

    def shell(self):
        apps = self.person.call(self.address, "org.a11y.atspi.Registry", "/org/a11y/atspi/accessible/root", ACCESSIBLE, "GetChildren")
        for dest, path in (apps or [[]])[0]:
            pid = self.person.call(self.address, "org.freedesktop.DBus", "/org/freedesktop/DBus", "org.freedesktop.DBus",
                                   "GetConnectionUnixProcessID", "s", dest)
            try:
                with open(f"/proc/{pid[0]}/cmdline") as f:
                    if SHELL in f.read().split("\0"):
                        return dest, path
            except (OSError, TypeError):  # it has just gone
                continue
        return None

    def listen(self):
        for line in self.monitor.stdout:
            m = re.match(r"(\S+): org\.a11y\.atspi\.Event\.Object\.StateChanged \('focused', 1", line)
            if m:
                self.told.append(m.group(1))

    def close(self):
        self.monitor.terminate()
        self.monitor.wait(5)

    def get(self, path, member, *args):
        got = self.person.call(self.address, self.dest, path, ACCESSIBLE, member, *args)
        return got[0] if got else None

    def name(self, path):
        got = self.person.call(self.address, self.dest, path, "org.freedesktop.DBus.Properties", "Get", "ss", ACCESSIBLE, "Name")
        return got[0]["data"] if got else ""

    def children(self, path):
        return [p for _, p in self.get(path, "GetChildren") or []]

    def walk(self, path):
        yield path
        for p in self.children(path):
            yield from self.walk(p)

    def is_state(self, path, state):
        words = self.get(path, "GetState") or [0, 0]
        return bool(words[state // 32] >> state % 32 & 1)

    def place(self, path):
        """The middle of an object, in its surface's points, and the surface's own size there."""
        got = self.person.call(self.address, self.dest, path, "org.a11y.atspi.Component", "GetExtents", "u", "1")
        if not got:
            raise RuntimeError("an object does not say its place")
        x, y, w, h = got[0]
        return x + w / 2, y + h / 2, w, h

    def next_told(self, count, seconds=2.0):
        """The name of the last object told as having the focus after the first `count` of them."""
        until(lambda: len(self.told) > count, seconds, 0.02)
        return self.name(self.told[-1]) if len(self.told) > count else None


# --- the trial ------------------------------------------------------------------------------------

class Trial:
    def __init__(self, person, hands, how):
        self.person, self.hands, self.how = person, hands, how
        self.desk = Desk(person)
        self.reader = Reader(person)
        self.mark, self.bar_width = self.find_mark()

    def find_mark(self):
        def look():
            for surface in self.reader.children(self.reader.root):
                for path in self.reader.walk(surface):
                    if self.reader.name(path) == "System menu":
                        return path, self.reader.place(surface)[2]
            return None
        found = until(look, 30, 1)
        if not found:
            raise RuntimeError("no System menu in the bar")
        return found

    def check(self, name, ok, seen=""):
        return check(f"{self.how}: {name}", ok, seen)

    def check65(self, name, ok, seen=""):
        """A check of what the desktop's 65th build brought."""
        if build >= 65:
            return self.check(name, ok, seen)
        return fact(f"{self.how}: {name} (the 65th build)", {"holds": bool(ok), "seen": seen})

    def open(self):
        """The menu opened; its surface on the bus and its rows, name to path, in their order."""
        before, self.count = self.reader.children(self.reader.root), len(self.reader.told)
        if self.how == "keys":
            self.hands.press(CTRL, ESC)
        else:
            x, y, _, _ = self.reader.place(self.mark)
            unit = self.bar_width / self.desk.width or 1  # the bridge's points in one of the desktop's
            self.at = x / unit / self.desk.width, y / unit / self.desk.height
            self.hands.to(*self.at)
            self.hands.click()

        def rows():
            for surface in self.reader.children(self.reader.root):
                if surface not in before:
                    found = {self.reader.name(p): p for p in self.reader.walk(surface) if self.reader.get(p, "GetRole") == MENU_ITEM}
                    if found:
                        return surface, found
            return None
        return until(rows, 8) or (None, {})

    def is_away(self, surface):
        return until(lambda: surface not in self.reader.children(self.reader.root), 5)

    def along(self, rows, wanted=None):
        """Goes along the rows from the first, and stops on the one whose name begins with `wanted`,
        or after the last; the names a screen reader was told, in turn."""
        told = []

        def is_there(count, seconds):
            name = self.reader.next_told(count, seconds)
            if name in rows and told[-1:] != [name]:
                told.append(name)
            return wanted is not None and told[-1:] == [name] and name.startswith(wanted)

        if self.how == "keys":
            # The first row may have it since the menu opened, and is then not told again.
            if is_there(self.count, 0.3):
                return told
            for key in [HOME] + [DOWN] * (len(ROWS) - 1):
                count = len(self.reader.told)
                self.hands.press(key)
                if is_there(count, 1):
                    return told
        else:
            # The menu's place on the screen is not told: down from under the mark, a few points at a time.
            x, y = self.at[0] + 12 / self.desk.width, self.at[1]
            for step in range(100):
                count = len(self.reader.told)
                self.hands.to(x, y + (12 + step * 3) / self.desk.height)
                if is_there(count, 0.06):
                    self.hands.to(x, y + (12 + (step + 2) * 3) / self.desk.height)  # inside it, not at its edge
                    return told
        return told

    def choose(self, row):
        surface, rows = self.open()
        told = self.along(rows, row) if rows else []
        if not told or not told[-1].startswith(row):
            raise RuntimeError(f"{self.how}: {row} was not reached; rows {list(rows)}, told {told}")
        if self.how == "keys":
            self.hands.press(ENTER)
        else:
            self.hands.click()
        return surface

    def is_as_drawn(self, names, is_asking=False):
        want = [r + "…" if is_asking and r in ASKS else r for r in ROWS]
        last = names[-1] if names else ""
        return (names[:-1] == want[:-1] and last.startswith("Sign Out ") and last.endswith("…") == is_asking)

    def rows(self):
        says = [self.reader.is_state(self.mark, state) for state in (EXPANDABLE, EXPANDED)]
        surface, rows = self.open()
        self.check("the menu opens, and a screen reader finds its rows by their names", self.is_as_drawn(list(rows)), list(rows))
        says += [self.reader.is_state(self.mark, state) for state in (EXPANDABLE, EXPANDED)]
        self.check65("the mark says that it opens something, and whether it is open", says == [True, False, True, True], says)
        told = self.along(rows)
        self.check("it is told of each row in turn, by its name", self.is_as_drawn(told), told)
        self.hands.press(ESC)
        self.check("Escape closes it", self.is_away(surface))

    def settings(self):
        def is_front():
            return self.desk.windows() if (SETTINGS, True) in self.desk.windows() else None
        if any(app == SETTINGS for app, _ in self.desk.windows()):
            # It came back with the session, as an app that was open does.
            until(is_front, 10)
            self.hands.press(self.desk.shortcut, W)
            until(lambda: not any(app == SETTINGS for app, _ in self.desk.windows()), 10)
        before = self.desk.windows()
        began = time.monotonic()
        self.choose("Settings")
        came = until(is_front, 40)
        self.check("Settings opens and has the keyboard", came and not any(app == SETTINGS for app, _ in before),
                   {"before": before, "after": came or self.desk.windows(), "seconds": round(time.monotonic() - began, 1)})

    def escape_gives_back(self):
        surface, _ = self.open()
        during = self.desk.windows()
        self.hands.press(ESC)
        after = until(lambda: self.is_away(surface) and (SETTINGS, True) in self.desk.windows(), 5)
        self.check("the menu has the keyboard while it is open, and Escape gives it back to the window",
                   surface and not any(f for _, f in during) and after, {"open": during, "after": self.desk.windows()})

    def lock(self):
        self.choose("Lock Screen")
        locked = until(lambda: self.desk.lock() == ("locked", True), 10)
        self.check("Lock Screen locks, and the locked screen is shown", locked, list(self.desk.lock()))
        self.unlock()

    def unlock(self):
        for c in self.person.password:
            self.hands.press(LETTERS[c])
        self.hands.press(ENTER)
        opened = until(lambda: self.desk.lock()[0] == "open", 20)
        if not self.check("the password opens it again", opened, list(self.desk.lock())):
            raise RuntimeError("the screen stays locked")

    def question(self):
        """Sign Out with work under way, and Cancel."""
        manager = ["systemd-run", "--user", "--quiet", "--collect", "--slice=app.slice", f"--unit={WORK}"]
        rc, out = self.person.run(*manager, "systemd-inhibit", "--what=shutdown", "--mode=block-weak", "--who=A trial",
                                  "--why=A letter that is not saved", "sleep", "600")

        def lines():
            return [x for x in run("systemd-inhibit", "--list", "--no-legend", "--no-pager")[1].splitlines() if "A trial" in x]
        held = until(lines, 5)
        self.check("the stand-in's work is under way", rc == 0 and held, out or str(held))

        def asking():
            surface, rows = self.open()
            self.hands.press(ESC)
            self.is_away(surface)
            return list(rows) if self.is_as_drawn(list(rows), True) else None
        self.check("Restart, Shut Down and Sign Out then say that they will ask", until(asking, 10, 0.5))

        before, windows, count = self.reader.children(self.reader.root), self.desk.windows(), len(self.reader.told)
        self.choose("Sign Out")

        def question():
            for surface in self.reader.children(self.reader.root):
                if surface not in before:
                    parts = [(p, self.reader.get(p, "GetRole"), self.reader.name(p)) for p in self.reader.walk(surface)]
                    if any(role == DIALOG for _, role, _ in parts):
                        return surface, parts
            return None
        found = until(question, 10)
        if not self.check("Sign Out asks first", found):
            raise RuntimeError("no question")
        surface, parts = found
        fact(f"{self.how}: the question, each object's role and name", [f"{role} {name}" for _, role, name in parts if name or role == DIALOG])
        self.check("the question is a dialog with its name", any(role == DIALOG and name.startswith("Sign Out ") for _, role, name in parts))
        places = {name: p for p, _, name in parts}
        self.check("it has Wait, Sign Out Anyway and Cancel", {"Wait", "Sign Out Anyway", "Cancel"} <= set(places))
        if build >= 79:
            self.check("it has the box that opens the apps again", AGAIN in places)
        # The dialog gives the focus to its first control (kit/packages/components/src/dialog.tsx): the box,
        # where there is one. That is meant; Return presses Wait, which is not tried here.
        first = AGAIN if build >= 79 else "Cancel"
        heard = until(lambda: self.reader.next_told(count) == first, 5)
        self.check65("a screen reader is told of the control that has the focus, by its name", heard,
                     {"wanted": first, "told": [n for n in map(self.reader.name, self.reader.told[count:]) if n]})
        if self.how == "keys":
            if build >= 79 and heard and AGAIN in places:
                # The space bar on the box takes the tick out and puts it back; the question stays.
                is_ticked = [self.reader.is_state(places[AGAIN], CHECKED)]
                for _ in range(2):
                    self.hands.press(SPACE)
                    until(lambda: self.reader.is_state(places[AGAIN], CHECKED) != is_ticked[-1], 3)
                    is_ticked.append(self.reader.is_state(places[AGAIN], CHECKED))
                self.check("the space bar on the box unticks and ticks it, and the question stays",
                           is_ticked == [True, False, True] and surface in self.reader.children(self.reader.root), is_ticked)
            at = self.reader.next_told(count, 0)
            told = []
            for _ in range(3):  # the box, the second choice, Cancel
                if at == "Cancel":
                    break
                before_tab = len(self.reader.told)
                self.hands.press(TAB)
                at = self.reader.next_told(before_tab)
                told.append(at)
            self.check65("Tab reaches Cancel", at == "Cancel", told)
            self.hands.press(SPACE if at == "Cancel" else ESC)  # the space bar presses what has the focus
        else:
            x, y, _, _ = self.reader.place(places["Cancel"])
            _, _, w, h = self.reader.place(surface)  # the question's surface is the whole screen
            self.hands.to(x / w, y / h)
            self.hands.click()
        gone = self.is_away(surface)
        time.sleep(3)  # nothing begins after it: the menu's end closes the windows within a second
        self.check("Cancel: the question goes, and the session, its windows and the work are still there",
                   gone and self.person.is_in() and self.desk.windows() == windows and lines(),
                   {"before": windows, "after": self.desk.windows()})
        if self.how == "keys":
            count = len(self.reader.told)
            self.choose("Sign Out")
            again = until(question, 10)
            if self.check("Sign Out asks again", again):
                surface = again[0]
                until(lambda: self.reader.next_told(count) == first, 5)  # it has the keyboard
                self.hands.press(ESC)
                gone = self.is_away(surface)
                time.sleep(3)
                self.check("Escape at the question cancels it: the session, its windows and the work are still there",
                           gone and self.person.is_in() and self.desk.windows() == windows and lines(),
                           {"before": windows, "after": self.desk.windows()})
        self.person.run("systemctl", "--user", "stop", WORK)
        until(lambda: not lines(), 5)
        time.sleep(2.5)  # the desktop reads the list once a second

    def sign_out(self):
        began = time.monotonic()
        self.choose("Sign Out")
        gone = until(self.person.is_gone, 40, 0.2)
        self.check("Sign Out, with nothing under way, signs out with no question, and the person's folder is closed", gone,
                   f"{time.monotonic() - began:.1f} s")

    def sleep(self):
        def slept():
            with open("/sys/power/suspend_stats/success") as f:
                return int(f.read())
        before = slept()
        self.choose("Sleep")
        # This program sleeps too, and its clock with it.
        if self.check("Sleep puts the computer to sleep, and it wakes", until(lambda: slept() == before + 1, 60)):
            locked = until(lambda: self.desk.lock() == ("locked", True), 10)
            self.check("after the sleep the screen is locked", locked, list(self.desk.lock()))
            self.unlock()

    def restart(self):
        self.choose("Restart")
        time.sleep(90)
        self.check("Restart restarts the computer", False, "it is still here after 90 s")

    def shut_down(self):
        self.choose("Shut Down")
        time.sleep(90)
        self.check("Shut Down turns the computer off", False, "it is still here after 90 s")


def session(person, hands, how, steps):
    """One session: signed in, the steps, and whatever comes, no session left. A step that ends early
    does not keep the next ones from being tried, but on a screen that stays locked."""
    trial = None
    try:
        trouble = person.sign_in()
        if trouble:
            raise RuntimeError(trouble)
        trial = Trial(person, hands, how)
        for step in steps:
            try:
                getattr(trial, step)()
            except Exception as e:  # noqa: BLE001
                check(f"{how}: {step} ran to its end", False, f"{type(e).__name__}: {e}")
                fact(f"{how}: then", {"windows": trial.desk.windows(), "lock": trial.desk.lock()})
                if trial.desk.lock()[0] != "open":
                    break
                hands.press(ESC)
                hands.press(ESC)
                time.sleep(1)
    except Exception as e:  # noqa: BLE001 - told, and what is left is put away all the same
        check(f"{how}: ran to its end", False, f"{type(e).__name__}: {e}")
    finally:
        if trial:
            trial.reader.close()
        if not person.is_gone():
            run("rouge-accounts", "signout", person.name)


def prepare():
    """What the sign-ins are given; returns what puts it away and says what is still there."""
    made = []
    if not os.path.lexists(MASK):
        os.makedirs(os.path.dirname(MASK), exist_ok=True)
        os.symlink("/dev/null", MASK)
        made.append(MASK)
    os.makedirs(os.path.dirname(READS), exist_ok=True)
    with open(READS, "w") as f:
        # Written over the bus once the launcher has its name: at-spi2-core
        # 2.62 has no option for it at its start.
        f.write("[Service]\nExecStartPost=busctl --user set-property org.a11y.Bus /org/a11y/bus org.a11y.Status IsEnabled b true\n")
    made.append(READS)

    def put_away():
        for path in made:
            os.unlink(path)
        os.rmdir(os.path.dirname(READS))
        return [path for path in made if os.path.lexists(path)]
    return put_away


def main():
    p = argparse.ArgumentParser()
    p.add_argument("--restart", action="store_true", help="at the end, if all held, restart the computer by the menu")
    p.add_argument("--sleep", action="store_true", help="sleep by the menu, in a virtual machine only")
    p.add_argument("--shut-down", action="store_true", help="shut down by the menu, in a virtual machine only")
    p.add_argument("--alone", action="store_true", help="without the two sessions of the other rows")
    p.add_argument("--build", type=int, default=build, help="the desktop's build in the image, where it is older")
    a = p.parse_args()
    globals()["build"] = a.build
    if (a.sleep or a.shut_down) and run("systemd-detect-virt", "--vm", "--quiet")[0] != 0:
        sys.exit("system-menu-guest.py: refused: --sleep and --shut-down are for a virtual machine")
    name, password = (sys.stdin.readline().rstrip("\n") for _ in range(2))
    if not set(password) <= set(LETTERS):
        sys.exit("system-menu-guest.py: a password of small letters, digits and - only: it is typed")
    if "running" in run("systemctl", "list-units", "--no-legend", "--plain", "rouge-session@*")[1]:
        sys.exit("system-menu-guest.py: refused: somebody has a session")
    person, began = Person(name, password), time.monotonic()
    hands = Input()
    put_away = prepare()
    try:
        if not a.alone:
            session(person, hands, "keys", ["rows", "settings", "escape_gives_back", "lock", "question", "sign_out"])
            session(person, hands, "pointer", ["rows", "settings", "lock", "question", "sign_out"])
        if a.sleep:
            session(person, hands, "keys", ["sleep"])
        fact("seconds", round(time.monotonic() - began))
        if a.restart and not failed:
            print("restart: chosen in the menu now; the computer goes", flush=True)
            session(person, hands, "keys", ["restart"])
        elif a.restart:
            print(f"restart: not tried, {len(failed)} checks before it did not hold", flush=True)
        if a.shut_down:
            session(person, hands, "keys", ["shut_down"])
    finally:
        hands.close()
        left = put_away() + ([] if person.is_gone() else ["a session"])
    print(f"left behind: {', '.join(left) or 'nothing'}", flush=True)
    print("end", flush=True)
    sys.exit(len(failed))


if __name__ == "__main__":
    main()
