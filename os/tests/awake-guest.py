#!/usr/bin/env python3
"""Guest side of G18, an app that keeps the screen on through the portal (T1119,
desktop/portal/docs/screen-on.md). Standard library only.

    awake-guest.py USER APP     as root, the user's session in front with no window;
                                APP is the tests' Flatpak app (flatpak-repo.sh)
    awake-guest.py piece        a piece of the shell, started by the compositor

An app that keeps the screen on is named by the compositor to one piece of the
shell, the first whose file says `awake = yes`; with none, no app keeps it on.
The desktop's own program does not ask to be told yet, so the test brings a
piece, which writes down each line it reads. The app asks from inside its
sandbox, with this machine's Python lent to it as in now-playing-guest.py,
which must be in the same folder.

The older way to ask, the name org.freedesktop.ScreenSaver, is not an app's
(D451). A stand-in program of the user's takes the name, and the app, asking to
talk to it, is told that nobody has it; with a grant file for the app it is told
the truth, which shows that the question and the stand-in work.

Prints one JSON object on its last line: {"checks": {name: true or false}, "seen": {...}}.
"""
import contextlib
import importlib.util
import json
import os
import shutil
import subprocess
import sys
import time
import traceback

LOG = "awake-piece"  # in the session's runtime folder
CLIENT = "rouge-gfx-client"
OLD = "org.freedesktop.ScreenSaver"

# A connection to the bus, with no library for it.
BUS = r'''
import os, socket, struct, sys
bus = socket.socket(socket.AF_UNIX); bus.settimeout(20)
bus.connect(os.environ["DBUS_SESSION_BUS_ADDRESS"].split("path=", 1)[1].split(",")[0])
bus.sendall(b"\0AUTH EXTERNAL " + str(os.getuid()).encode().hex().encode() + b"\r\n")
assert bus.recv(4096).startswith(b"OK")
bus.sendall(b"BEGIN\r\n")
def text(s): return struct.pack("<I", len(s)) + s.encode() + b"\0"
def pad(b, n): return b + bytes(-len(b) % n)
def call(serial, path, to, interface, member, sig="", body=b""):
    fields = b""
    for code, kind, value in ((1, "o", path), (6, "s", to), (2, "s", interface), (3, "s", member), (8, "g", sig)):
        if value:
            fields = pad(fields, 8) + bytes([code, 1]) + kind.encode() + b"\0"
            fields += bytes([len(value)]) + value.encode() + b"\0" if kind == "g" else text(value)
    bus.sendall(pad(struct.pack("<cBBBIII", b"l", 1, 0, 1, len(body), serial, len(fields)) + fields, 8) + body)
def whole(n):
    b = b""
    while len(b) < n:
        c = bus.recv(n - len(b)); assert c, "the bus went"; b += c
    return b
def answer(serial):
    while True:
        head = whole(16)
        size, _, fields = struct.unpack("<III", head[4:])
        rest = whole((fields + 7) // 8 * 8); body = whole(size)
        # The field "answers this serial" (5), an unsigned number.
        if head[1] in (2, 3) and b"\x05\x01u\0" + struct.pack("<I", serial) in rest:
            return head[1], body
bus_name = "org.freedesktop.DBus"
call(1, "/org/freedesktop/DBus", bus_name, bus_name, "Hello"); answer(1)
'''

# Asks as an app does (Inhibit, the flag "idle"), says the request's path or the
# error, and holds its connection to the bus until its input ends.
ASKS = BUS + r'''
desktop = "org.freedesktop.portal.Desktop"
body = pad(text(""), 4) + struct.pack("<I", 8)       # no window named; idle
body = pad(body + struct.pack("<I", 0), 8)            # no options
call(2, "/org/freedesktop/portal/desktop", desktop, "org.freedesktop.portal.Inhibit", "Inhibit", "sua{sv}", body)
kind, said = answer(2)
n, = struct.unpack_from("<I", said) if said else (0,)
print(("taken " if kind == 2 else "error ") + said[4:4 + n].decode(), flush=True)
sys.stdin.read()
'''

# Takes the name that is its argument and holds it until its input ends: "2 1"
# when the name is its own.
HOLDS = BUS + r'''
call(2, "/org/freedesktop/DBus", bus_name, bus_name, "RequestName", "su", pad(text(sys.argv[1]), 4) + struct.pack("<I", 4))
kind, said = answer(2)
print(kind, *struct.unpack_from("<I", said), flush=True)
sys.stdin.read()
'''

# Whether somebody has the name that is its argument: "2 1" yes, "2 0" no.
HAS = BUS + r'''
call(2, "/org/freedesktop/DBus", bus_name, bus_name, "NameHasOwner", "s", text(sys.argv[1]))
kind, said = answer(2)
print(kind, *struct.unpack_from("<I", said), flush=True)
'''


def piece():
    """Writes each line of the feed to LOG, until the compositor goes."""
    with os.fdopen(int(os.environ["ROUGE_SHELL_FEED"]), "rb") as feed, \
            open(os.path.join(os.environ["XDG_RUNTIME_DIR"], LOG), "wb", buffering=0) as log:
        for line in feed:
            log.write(line)


def main(user, app):
    here = os.path.dirname(os.path.abspath(__file__))
    spec = importlib.util.spec_from_file_location("lent", os.path.join(here, "now-playing-guest.py"))
    lent = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(lent)  # reads the same two arguments
    checks, seen = {}, {}

    def listed():
        """The apps in the last state the piece was told; None: no such line."""
        try:
            with open(os.path.join(lent.RUNTIME, LOG)) as f:
                states = [s for s in map(json.loads, f.read().splitlines()) if "awake" in s]
        except (OSError, ValueError) as e:
            return f"{type(e).__name__}: {e}"
        return states[-1]["awake"] if states else None

    def comes(want, seconds=20):
        end = time.monotonic() + seconds
        while listed() != want and time.monotonic() < end:
            time.sleep(0.2)
        return listed()

    def starts(*what, **more):
        return subprocess.Popen([*lent.in_app()[:-2], *what], stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, **more)

    def window():
        return starts(f"--command={CLIENT}", app, "shm", "--size", "480x300", "--seconds", "120")

    held = [{"id": app, "stopped": False}]
    procs, granted = [], None
    try:
        if os.path.exists(lent.GRANT):
            with open(lent.GRANT) as f:
                granted = f.read()
        lent.make_python()
        for name, script in (("asks.py", ASKS), ("holds.py", HOLDS), ("has.py", HAS)):
            with open(f"{lent.WORK}/{name}", "w") as f:
                f.write(script)
            os.chmod(f"{lent.WORK}/{name}", 0o644)
        seen["at first"] = listed()
        checks["the piece is told, and no app keeps the screen on"] = comes([]) == []
        procs.append(window())
        time.sleep(5)
        seen["a window that asks for nothing"] = listed()
        checks["a window of the app that asks for nothing does not"] = listed() == []
        procs.append(starts("--command=bash", app, *lent.THERE, f"{lent.WORK}/asks.py"))
        said = seen["the portal's answer"] = procs[-1].stdout.readline().strip()
        checks["the portal takes the sandboxed app's request"] = said.startswith("taken /org/freedesktop/portal/desktop/request/")
        got = seen["asked, with a window seen"] = comes(held)
        checks["the compositor names that app, by its sandbox's id"] = got == held
        rc = subprocess.run([*lent.AS_USER, "flatpak", "kill", app], capture_output=True, text=True, timeout=60)
        got = seen["the app ended"] = comes([])
        seen["flatpak kill"] = [rc.returncode, rc.stderr[-300:]]
        checks["once the app has ended it is gone from there"] = got == []
        # Asked, with no window of it: taken, and counts for nothing.
        procs.append(starts("--command=bash", app, *lent.THERE, f"{lent.WORK}/asks.py"))
        said = procs[-1].stdout.readline().strip()
        time.sleep(3)
        seen["asked, with no window"] = [said, listed()]
        checks["with no window of the app its request counts for nothing"] = said.startswith("taken ") and listed() == []
        # The older way (D451). The app asks to talk to the name each time, as a
        # package does; what differs is what the system lets it have.
        procs.append(subprocess.Popen([*lent.AS_USER, "python3", "-I", f"{lent.WORK}/holds.py", OLD],
                                      stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True))
        held_by = seen["the stand-in takes the old name"] = procs[-1].stdout.readline().strip()

        def has_old():
            r = subprocess.run([*lent.in_app(f"--talk-name={OLD}")[:-1], app, *lent.THERE, f"{lent.WORK}/has.py", OLD],
                               capture_output=True, text=True, timeout=120)
            return (r.stdout + r.stderr).strip()[-300:]

        got = seen["the app and the old name"] = has_old()
        checks["the old way, by its own name on the bus, is not the app's"] = held_by == "2 1" and got == "2 0"
        with open(lent.GRANT, "a") as f:  # beside the line that lends the app its Python
            f.write(f"talk {OLD}\n")
        got = seen["the app and the old name, granted to it"] = has_old()
        checks["granted to the app, the same question finds the name"] = got == "2 1"
    except Exception:  # noqa: BLE001
        checks["it ran to its end"] = False
        seen["stopped"] = traceback.format_exc()[-1500:]
    subprocess.run([*lent.AS_USER, "flatpak", "kill", app], capture_output=True, timeout=60)
    for p in procs:
        p.stdin.close()
        try:
            p.wait(20)
        except subprocess.TimeoutExpired:
            p.kill()
    seen["what the parts said"] = [p.stdout.read()[-300:] for p in procs]
    with contextlib.suppress(FileNotFoundError):
        os.unlink(lent.GRANT)
    if granted is not None:
        with open(lent.GRANT, "w") as f:
            f.write(granted)
        os.chmod(lent.GRANT, 0o644)
    shutil.rmtree(lent.WORK, ignore_errors=True)
    print(json.dumps({"checks": checks, "seen": seen}))


if __name__ == "__main__":
    piece() if sys.argv[1:] == ["piece"] else main(*sys.argv[1:3])
