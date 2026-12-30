#!/usr/bin/env python3
"""The installer by ear alone, with the real screen reader (T2710): what Orca says on arrival and at each key, page
by page, as text and with no sound. A list for a person to read; the lines `FAIL` are the two things it judges
(the marker typed as a password, and that the reader came).

Our compositor runs headless as on the stick: nobody signed in, the installer over its service's stand-in, and a
stand-in of the base's socket for the reader (ROUGE_READER_SOCKET): a connection starts Orca, its end ends it.
Command-F5 starts it, so the program is already on the screen as it is on a computer. Each Orca speaks to a
speech service that is not there; what it gave to speech is read from its debug file.

Linux, on a test machine, inside a session bus with the accessibility bus (orca-walk.sh):

    python3 -I test/orca-walk.py COMPOSITOR PLACE...     # or: all"""
import gzip, importlib.util, json, os, re, socket, subprocess, sys, tempfile, threading, time, traceback

HERE = os.path.dirname(os.path.abspath(__file__))
APP = os.path.dirname(HERE)
ROOT = os.path.dirname(os.path.dirname(os.path.dirname(APP)))
CLI = os.path.join(ROOT, "kit", "packages", "cli", "node", "cli.mjs")
sys.path[:0] = [os.path.join(ROOT, "kit", "tests", "lib"), HERE]
from gi.repository import Gio, GLib  # noqa: E402

import check as installer  # noqa: E402  (the stand-in and the relay)

spec = importlib.util.spec_from_file_location("headless", os.path.join(ROOT, "desktop", "compositor", "test", "headless-check.py"))
hc = importlib.util.module_from_spec(spec)
spec.loader.exec_module(hc)
# The check's stand-in for a service manager: the stick's compositor asks the system's one which process the
# reader is.
spec = importlib.util.spec_from_file_location("reader_switch", os.path.join(ROOT, "desktop", "compositor", "test", "steps", "reader_switch.py"))
switch = importlib.util.module_from_spec(spec)
spec.loader.exec_module(switch)

ESC, TAB, ENTER, SPACE, UP, DOWN, SHIFT, META, F5 = 1, 15, 28, 57, 103, 108, 42, 125, 63
NAMES = {ESC: "Escape", TAB: "Tab", ENTER: "Return", SPACE: "Space", UP: "Up", DOWN: "Down"}
FOCUSED, SHOWING = 12, 25
MARKER = "vexqjypzwkbm"
COMPOSITOR = None
FAILS = []


class Tree:
    """The accessibility bus, read in this process."""

    def __init__(self):
        flags = Gio.DBusConnectionFlags.AUTHENTICATION_CLIENT | Gio.DBusConnectionFlags.MESSAGE_BUS_CONNECTION
        session = Gio.DBusConnection.new_for_address_sync(os.environ["DBUS_SESSION_BUS_ADDRESS"], flags, None, None)
        address = session.call_sync("org.a11y.Bus", "/org/a11y/bus", "org.a11y.Bus", "GetAddress", None, None, 0, 5000, None).unpack()[0]
        self.bus = Gio.DBusConnection.new_for_address_sync(address, flags, None, None)

    def call(self, dest, path, iface, method, args=None):
        try:
            return self.bus.call_sync(dest, path, iface, method, args, None, 0, 2000, None).unpack()
        except GLib.Error:
            return None

    def get(self, dest, path, iface, name):
        r = self.call(dest, path, "org.freedesktop.DBus.Properties", "Get", GLib.Variant("(ss)", (f"org.a11y.atspi.{iface}", name)))
        return None if r is None else r[0]

    def focused(self):
        """The objects that say they have the focus, not the reader's own."""
        out, seen, acc = [], set(), "org.a11y.atspi.Accessible"

        def go(dest, path, depth):
            if (dest, path) in seen or len(seen) > 1500:
                return
            seen.add((dest, path))
            words = (self.call(dest, path, acc, "GetState") or ([0, 0],))[0]
            states = {i + 32 * w for w, s in enumerate(words) for i in range(32) if s >> i & 1}
            name = self.get(dest, path, "Accessible", "Name") or ""
            if depth == 1 and "orca" in name.lower():
                return
            if FOCUSED in states:
                # (Our apps' adapter has no `GetRoleName`.)
                role = (self.call(dest, path, acc, "GetRoleName") or self.call(dest, path, acc, "GetLocalizedRoleName") or ("?",))[0]
                marks = [w for bit, w in ((23, "selected"), (4, "checked"), (10, "expanded")) if bit in states]
                out.append(f"{role} {json.dumps(name, ensure_ascii=False)}{' ' + ','.join(marks) if marks else ''}")
            for child in (self.call(dest, path, acc, "GetChildren") or ([],))[0]:
                go(child[0], child[1], depth + 1)

        go("org.a11y.atspi.Registry", "/org/a11y/atspi/accessible/root", 0)
        return out[-1:]


# Orca keeps its debug file in a buffer: read while it runs, it is seconds behind, and what is in the buffer
# when it is ended is lost. So it is started with that one file written line by line.
UNBUFFERED = """import builtins, os, runpy, sys
orca, log = sys.argv[1], sys.argv[-1]
real = builtins.open
builtins.open = lambda f, *a, **k: real(f, *a, **({**k, "buffering": 1} if f == log else k))
sys.argv = sys.argv[1:]
sys.path[0] = os.path.dirname(orca)
runpy.run_path(orca, run_name="__main__")
"""


class Reader:
    """The base's half, stood in: the socket that is the reader."""

    def __init__(self, work, env, system):
        self.work, self.env, self.system, self.p, self.debugs = work, env, system, None, []
        self.path = os.path.join(work, "reader.sock")
        self.pid = os.path.join(work, "reader.pid")
        self.listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
        self.listener.bind(self.path)
        self.listener.listen(4)
        threading.Thread(target=self.serves, daemon=True).start()

    def serves(self):
        while True:
            try:
                conn, _ = self.listener.accept()
            except OSError:
                return
            debug = os.path.join(self.work, f"orca-{len(self.debugs)}.log")
            self.debugs.append(debug)
            env = dict(os.environ, **self.env, GSETTINGS_BACKEND="memory", HOME=os.environ["ORCA_HOME"], GDK_BACKEND="wayland")
            self.p = subprocess.Popen([sys.executable, "-c", UNBUFFERED, os.environ["ORCA"], "--replace", "--enable", "speech", "--debug-file", debug],
                                      env=env, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, cwd="/tmp")
            self.system.pids = {switch.READER: self.p.pid}
            with open(self.pid, "w") as f:
                f.write(str(self.p.pid))
            try:
                while conn.recv(64):
                    pass
            except OSError:
                pass
            self.end()

    def end(self):
        if self.p:
            self.p.terminate()
            try:
                self.p.wait(10)
            except subprocess.TimeoutExpired:
                self.p.kill()

    def wrote(self):
        return "".join(open(d, errors="replace").read() for d in self.debugs if os.path.exists(d))

    def said(self):
        # (What is said can be of several lines; the voice's words after it are of one.)
        return re.findall(r"^\d\d:\d\d:\d\d\.\d+ - SPEECH OUTPUT: '(.*?)'(?:[ \t][^\n]*)?$", self.wrote(), re.M | re.S)

    def close(self):
        self.listener.close()
        self.end()


class Stick:
    """One start of the stick: the service's stand-in, the compositor, a program on it."""

    def __init__(self, place, ending="installed", seconds=8, options=(), bundle=None, extra=None):
        self.place, self.n = place, 0
        self.work = tempfile.mkdtemp(prefix="walk-", dir="/tmp")
        real = os.path.join(self.work, "service")
        self.service = subprocess.Popen([sys.executable, installer.STANDIN, real, ending, "--seconds", str(seconds), *options],
                                        stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        assert hc.wait_for(lambda: os.path.exists(real), 100), "the stand-in did not start"
        self.relay = installer.Relay(os.path.join(self.work, "relay"), real)
        rt = os.path.join(self.work, "rt")
        os.mkdir(rt, 0o700)
        name = "wayland-walk"
        bus = os.environ["DBUS_SESSION_BUS_ADDRESS"]
        system = switch.bus_with(hc)(os.path.join(rt, "system-bus"))
        self.reader = Reader(self.work, {"XDG_RUNTIME_DIR": rt, "WAYLAND_DISPLAY": name, "DBUS_SESSION_BUS_ADDRESS": bus}, system)
        os.mkdir(os.path.join(rt, "speech-dispatcher"), 0o700)
        self.voice = hc.Voice(os.path.join(rt, "speech-dispatcher", "speechd.sock"))
        bundle = bundle or installer.BUNDLE
        program = os.path.join(self.work, "program")
        with open(program, "w") as f:
            f.write(f"#!/bin/sh\ncd {APP} && exec {os.environ.get('KIT_NODE', 'node')} {CLI} start --app {APP} --bundle {bundle}\n")
        os.chmod(program, 0o700)
        env = {"XDG_SESSION_CLASS": "greeter", "ROUGE_SETUP": "stick", "HOME": self.work, "KIT_LANG": "en", "LANG": "C.UTF-8",
               "DBUS_SESSION_BUS_ADDRESS": bus, "DBUS_SYSTEM_BUS_ADDRESS": f"unix:path={rt}/system-bus",
               "ROUGE_INSTALLER_SOCKET": self.relay.path, "ROUGE_READER_SOCKET": self.reader.path, "ROUGE_VOICE_SOCKET": self.voice.path,
               "ROUGE_COMPOSITOR_TEST_READER_PID": self.reader.pid, "ROUGE_COMPOSITOR_LOG": "trace", **(extra or {})}
        self.comp, self.ctl, _, self.log = hc.lock_start("pixman", COMPOSITOR, rt, name, None, env,
                                                        ("--no-shell-folders", "--shell", program), how="open")
        self.logpath = os.path.join(rt, name + ".log")
        self.tree = Tree()
        shown = hc.wait_for(lambda: hc.ask(self.ctl, {"cmd": "windows"})["windows"], 40)
        assert shown, "no window: " + open(self.logpath, errors="replace").read()[-800:]
        time.sleep(2)

    def step(self, what, act, wait=2.0, until=None):
        """`act` done, and what was said until then: by the reader, and by the compositor's own voice."""
        said, spoke = len(self.reader.said()), len(self.voice.texts())
        act()
        if until:
            hc.wait_for(lambda: any(until in w for w in self.reader.said()[said:]), 40, 0.3)
        time.sleep(wait)
        heard, own = self.reader.said()[said:], self.voice.texts()[spoke:]
        focus = self.tree.focused()
        print(f"HEARD {self.place} {self.n:02} | {what} | {json.dumps(heard, ensure_ascii=False)}"
              + (f" | voice: {json.dumps(own, ensure_ascii=False)}" if own else "") + f" | focus: {focus[0] if focus else '-'}", flush=True)
        self.n += 1
        return heard

    def on(self):
        heard = self.step("Command-F5", lambda: hc.press(self.ctl, F5, held=(META,)), wait=15)
        if not heard:
            FAILS.append(self.place)
            print(f"FAIL {self.place}: the reader says nothing: {self.reader.wrote()[-1200:]}", flush=True)

    def key(self, *codes, held=(), wait=2.0, until=None):
        for code in codes:
            self.step(("Shift-" if held else "") + NAMES.get(code, str(code)), lambda: hc.press(self.ctl, code, held=held), wait, until)

    def tabs(self, n):
        self.key(*[TAB] * n)

    def stop(self):
        keep = os.environ.get("KIT_JOB_FILES")
        if keep:
            for i, d in enumerate(self.reader.debugs):
                if os.path.exists(d):
                    with open(d, "rb") as src, gzip.open(os.path.join(keep, f"orca-{self.place}-{i}.log.gz"), "wb") as out:
                        out.write(src.read())
        try:
            hc.stop(self.comp, self.log)
        finally:
            self.reader.close()
            self.voice.close()
            self.relay.stop()
            self.service.kill()


def way():
    s = Stick("way", seconds=30)
    try:
        s.on()
        s.tabs(7)
        s.key(TAB, held=(SHIFT,))
        s.tabs(2)
        s.step("(on the language's list)", lambda: None)
        s.key(SPACE, DOWN, DOWN, UP, ESC, TAB, SPACE, DOWN, ENTER, TAB, SPACE, SPACE, TAB, TAB, TAB, ENTER)
        s.step("(the disks' page, settled)", lambda: None, 3)
        s.tabs(5)
        s.key(TAB, held=(SHIFT,))
        # Back, and forward again: where the keys are.
        back = lambda name: s.step(name, lambda: (hc.press(s.ctl, ENTER)), 3)
        s.tabs(1)
        back("Return (on what has the keys)")
        s.tabs(3)
        s.relay.hides = {13}
        s.step("(a disk goes while the list stands)", lambda: None, 6)
        s.tabs(1)
        s.key(SPACE, wait=4)
        s.step("(the last question, settled)", lambda: None, 3)
        s.tabs(3)
        s.key(SPACE, wait=4)
        s.tabs(1)
        s.key(SPACE, wait=4)
        s.tabs(2)
        s.step("Space on Erase and Install", lambda: hc.press(s.ctl, SPACE), 2)
        for i in range(6):
            s.step(f"(installing, {i})", lambda: None, 5)
        s.step("(the end page)", lambda: None, 3, until="Rouge is installed")
        s.tabs(3)
    finally:
        s.stop()


def to_the_question(s):
    """By the keys to Continue, the first disk, and there."""
    s.on()
    s.tabs(6)
    s.key(ENTER, wait=3)
    s.tabs(1)
    s.key(SPACE, wait=4)


def failed():
    s = Stick("failed", ending="failed_late", seconds=6)
    try:
        to_the_question(s)
        s.tabs(2)
        s.step("Space on Erase and Install", lambda: hc.press(s.ctl, SPACE), 4)
        s.step("(the end page)", lambda: None, 10)
        s.tabs(3)
    finally:
        s.stop()


def disks():
    """The disks' page by Tab, the disk that shares with others and its checkbox, and a disk that goes."""
    s = Stick("disks")
    try:
        s.on()
        s.tabs(6)
        s.key(ENTER, wait=4)
        s.tabs(4)
        s.key(TAB, held=(SHIFT,))
        s.tabs(2)
        s.key(SPACE, wait=5)
        s.tabs(4)
        s.relay.hides = {13}
        s.step("(a disk goes while the question stands)", lambda: None, 8)
        said = " ".join(s.reader.said())
        for words in ("too small", "not as they were"):
            ok = words in said
            print(f"{'PASS' if ok else 'FAIL'} disks: said without a key to it: {words!r}", flush=True)
            if not ok:
                FAILS.append("disks")
    finally:
        s.stop()


def refused():
    s = Stick("refused", ending="stick_early")
    try:
        s.on()
        s.step("(the refusal comes by itself)", lambda: None, 8)
        s.tabs(2)
    finally:
        s.stop()


def blocked():
    s = Stick("blocked", options=("--windows", "active"))
    try:
        to_the_question(s)
        s.tabs(2)
    finally:
        s.stop()


def lost():
    s = Stick("lost", seconds=60)
    try:
        to_the_question(s)
        s.tabs(2)
        s.step("Space on Erase and Install", lambda: hc.press(s.ctl, SPACE), 4)
        s.step("(the service stops answering)", s.relay.stop, 8)
        s.tabs(1)
    finally:
        s.stop()


def password(plain):
    place = "password-plain" if plain else "password"
    s = Stick(place, bundle=os.path.join(APP, "dist", "passwordField.mjs"), extra={"WALK_PLAIN": "1"} if plain else None)
    try:
        s.on()
        types = lambda text: hc.press(s.ctl, *(hc.KEYS[c] for c in text))
        s.step("the marker typed", lambda: types(MARKER), 6)
        s.step("Backspace twice", lambda: hc.press(s.ctl, 14, 14), 4)
        s.tabs(1)
        s.step("the marker typed again", lambda: types(MARKER), 6)
        s.key(TAB, held=(SHIFT,))
        s.tabs(3)
        time.sleep(3)
        said = s.reader.said()
        words = [w for text in said for w in re.split(r"[^\w]+", text.lower())]
        log = open(s.logpath, errors="replace").read()
        wrote = s.reader.wrote()
        pieces = [MARKER[i:i + 3] for i in range(len(MARKER) - 2)]
        found = []
        found += ["a piece of the marker in speech"] if any(p in w.lower() for w in said for p in pieces) else []
        letters = sorted({w for w in words if len(w) == 1 and w in MARKER})
        found += [f"letters said by themselves: {letters}"] if len(letters) > 3 else []
        found += ["a piece of the marker in what the reader wrote"] if any(p in wrote.lower() for p in pieces) else []
        # (The keys' names in the reader's lines of each key.)
        keys = re.findall(r"(?:keyval_name|event_string|string)=\(?'?([a-z])\b", wrote)
        found += [f"the reader wrote letters of keys: {len(keys)}"] if len(keys) > 3 else []
        found += ["a piece of the marker in our log or told to our voice"] if any(p in log.lower() or p in s.voice.told().decode(errors="replace").lower() for p in pieces) else []
        for line in [l for l in wrote.splitlines() if re.search(r"(?i)\bkey", l) and re.search(r"'[vexqjypzwkbm]'", l)][:4]:
            print(f"NOTE {place}: a line of the reader's: {line[:200]}", flush=True)
        if plain:
            ok = bool(found)
            print(f"{'PASS' if ok else 'FAIL'} {place}: the check of the marker can fail: {found}", flush=True)
        else:
            # A reader that says nothing keeps every password: it has to have named both fields and echoed dots.
            heard = [w for w in ("Password password", "Password again password", "•") if not any(w in t for t in said)]
            found += [f"not heard, so nothing is shown: {heard}"] if heard else []
            ok = not found
            print(f"{'PASS' if ok else 'FAIL'} {place}: the password is not said, nor a letter of it: {found}", flush=True)
        if not ok:
            FAILS.append(place)
    finally:
        s.stop()


PLACES = {"way": way, "disks": disks, "failed": failed, "refused": refused, "blocked": blocked, "lost": lost,
          "password": lambda: password(False), "password-plain": lambda: password(True)}

if __name__ == "__main__":
    COMPOSITOR = os.path.abspath(sys.argv[1])
    wanted = list(PLACES) if sys.argv[2:] == ["all"] else sys.argv[2:]
    for place in wanted:
        try:
            PLACES[place]()
        except Exception:
            FAILS.append(place)
            print(f"BROKEN {place}: {traceback.format_exc()[-1500:]}", flush=True)
    print(f"WALKED: {len(wanted)} places, failed: {FAILS}", flush=True)
    os._exit(1 if FAILS else 0)
