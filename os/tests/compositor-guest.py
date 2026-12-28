#!/usr/bin/env python3
"""Guest side of G19, what our compositor offers a program and what it keeps of a person's windows
(task T426, step 1; desktop/compositor/README.md). Runs as root in the signed-in user's session,
with no window open. Standard library only.

    compositor-guest.py USER APP     APP is the tests' Flatpak app (flatpak-repo.sh)

The machine has no Wayland library for Python, so the client below speaks the wire form itself. In
`list` it says each global it is offered and its version; in `window` it also names one window
through xdg-session-management, maps it, and holds it until its input ends. The same `list` is run by
an ordinary program of the person's and inside APP's sandbox, with this machine's Python lent to it
as in now-playing-guest.py, which must be in the same folder.

Prints one JSON object on its last line: {"checks": {name: true or false}, "seen": {...}}.
"""
import importlib.util
import json
import os
import shutil
import stat
import subprocess
import sys
import time
import traceback

MANAGER, SHELL_ONLY, NOT_FOR_APPS = "xdg_session_manager_v1", "zwlr_layer_shell_v1", "zxdg_importer_v2"
TITLE, NAME = "g19-title-that-is-never-kept", "g19-window"

CLIENT = r'''
import json, os, socket, struct, sys, time
path = os.environ["WAYLAND_DISPLAY"]
if not path.startswith("/"): path = os.path.join(os.environ["XDG_RUNTIME_DIR"], path)
s = socket.socket(socket.AF_UNIX); s.settimeout(20); s.connect(path)
last, held = 1, b""
def new():
    global last
    last += 1
    return last
def text(t): b = t.encode() + b"\0"; return struct.pack("<I", len(b)) + b + bytes(-len(b) % 4)
def num(*n): return struct.pack("<%dI" % len(n), *n)
def send(obj, op, body=b"", fd=None):
    m = num(obj, (8 + len(body)) << 16 | op) + body
    if fd is None: s.sendall(m)
    else: s.sendmsg([m], [(socket.SOL_SOCKET, socket.SCM_RIGHTS, struct.pack("i", fd))])
def event():
    global held
    while len(held) < 8 or len(held) < struct.unpack_from("<I", held, 4)[0] >> 16:
        c = s.recv(65536)
        assert c, "the compositor closed the connection"
        held += c
    obj, word = struct.unpack_from("<II", held)
    body, held = held[8:word >> 16], held[word >> 16:]
    if obj == 1 and word & 0xffff == 0:
        sys.exit("protocol error: " + repr(body[12:]))
    return obj, word & 0xffff, body
def string(body, at):
    n, = struct.unpack_from("<I", body, at)
    return body[at + 4:at + 3 + n].decode(), at + 4 + (n + 3) // 4 * 4
def until(want):
    while True:
        got = event()
        if base and got[0] == base and got[1] == 0: send(base, 3, got[2])
        if want(*got[:2]): return got[2]
base = 0
registry, done, offered = new(), 0, {}
send(1, 1, num(registry))
done = new(); send(1, 0, num(done))
while True:
    obj, op, body = event()
    if obj == done: break
    if obj == registry and op == 0:
        interface, at = string(body, 4)
        offered[interface] = (struct.unpack_from("<I", body)[0], struct.unpack_from("<I", body, at)[0])
if sys.argv[1] == "list":
    print(json.dumps({i: v for i, (_, v) in offered.items()}))
    sys.exit()
def bind(interface):
    obj = new()
    send(registry, 0, num(offered[interface][0]) + text(interface) + num(1, obj))
    return obj
compositor, shm, base, manager = map(bind, ("wl_compositor", "wl_shm", "xdg_wm_base", "xdg_session_manager_v1"))
session, surface, xdg, top, named = new(), new(), new(), new(), new()
send(manager, 1, num(session, 1, 0))
made = until(lambda o, op: o == session and op == 0)
send(compositor, 0, num(surface))
send(base, 2, num(xdg, surface))
send(xdg, 1, num(top))
send(top, 2, text(sys.argv[2]))
send(session, 2, num(named, top) + text(sys.argv[3]))
send(surface, 6)
send(xdg, 4, until(lambda o, op: o == xdg and op == 0))
w, h = 320, 200
fd = os.memfd_create("g19")
os.ftruncate(fd, w * h * 4)
pool, buffer = new(), new()
send(shm, 0, num(pool, w * h * 4), fd)
send(pool, 0, num(buffer, 0, w, h, w * 4, 1))
send(surface, 1, num(buffer, 0, 0))
send(surface, 6)
done = new(); send(1, 0, num(done))
until(lambda o, op: o == done)
print("shown " + string(made, 0)[0], flush=True)
# It holds its window until its input ends, or for the seconds given where it has none (G21).
if len(sys.argv) > 4: time.sleep(float(sys.argv[4]))
else: sys.stdin.read()
'''


def main(user, app):
    here = os.path.dirname(os.path.abspath(__file__))
    spec = importlib.util.spec_from_file_location("lent", os.path.join(here, "now-playing-guest.py"))
    lent = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(lent)  # reads the same two arguments
    checks, seen = {}, {}
    # The person's state folder, as their manager has it (os/docs/service.md).
    folder = os.path.join(lent.HOME, "config/xdg/state/rouge-compositor")
    client, granted = None, None
    try:
        if os.path.exists(lent.GRANT):
            with open(lent.GRANT) as f:
                granted = f.read()
        at = os.lstat(folder)
        seen["the folder"] = [oct(at.st_mode), at.st_uid, sorted(os.listdir(folder))]
        checks["the compositor's state folder is a folder of the person's alone, mode 0700"] = (
            stat.S_ISDIR(at.st_mode) and stat.S_IMODE(at.st_mode) == 0o700 and at.st_uid == lent.UID)
        # The compositor's unit is the system's (spec 34 section 2).
        unit = subprocess.run(["systemctl", "show", "-P", "StateDirectory", "-P", "MainPID",
                               f"rouge-session@{user}.service"], capture_output=True, text=True, timeout=60).stdout.split("\n")
        pid = next((line for line in unit if line.isdigit()), "0")
        with open(f"/proc/{pid}/environ", "rb") as f:
            given = [e for e in f.read().split(b"\0") if e.startswith(b"STATE_DIRECTORY=")]
        seen["the unit's StateDirectory, its pid, STATE_DIRECTORY"] = [unit, pid, repr(given)]
        checks["no unit sets a state folder for it"] = pid != "0" and not given and not "".join(x for x in unit if not x.isdigit())

        lent.make_python()
        with open(f"{lent.WORK}/wayland.py", "w") as f:
            f.write(CLIENT)
        os.chmod(f"{lent.WORK}/wayland.py", 0o644)

        def listed(command):
            r = subprocess.run(command, capture_output=True, text=True, timeout=90)
            try:
                return json.loads(r.stdout.strip().splitlines()[-1])
            except (ValueError, IndexError):
                return {"failed": r.stdout[-300:] + r.stderr[-600:]}

        ordinary = seen["offered to a program"] = listed(
            [*lent.IN_MANAGER, "--", "python3", "-I", f"{lent.WORK}/wayland.py", "list"])
        sandboxed = seen["offered to a Flatpak app"] = listed(
            [*lent.in_app()[:-2], "--command=bash", app, *lent.THERE, f"{lent.WORK}/wayland.py", "list"])
        checks[f"a program is offered {MANAGER} version 1"] = ordinary.get(MANAGER) == 1
        checks[f"a Flatpak app is offered {MANAGER} version 1"] = sandboxed.get(MANAGER) == 1
        # Controls: the list is read through the compositor's table of who is offered what.
        checks["neither is offered what is the shell's alone"] = (
            "wl_compositor" in ordinary and "wl_compositor" in sandboxed
            and SHELL_ONLY not in ordinary and SHELL_ONLY not in sandboxed)
        checks["the sandbox is known as one"] = NOT_FOR_APPS in ordinary and NOT_FOR_APPS not in sandboxed

        client = subprocess.Popen([*lent.IN_MANAGER, "--", "python3", "-I", f"{lent.WORK}/wayland.py", "window", TITLE, NAME],
                                  stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
        said = seen["the named window"] = client.stdout.readline().strip()
        record = os.path.join(folder, "windows.json")
        # Windows opened before this one have made the file already, and it is
        # written at most every 2 s: it is read until this window is in it.
        end = time.monotonic() + 20
        while True:
            try:
                with open(record, "rb") as f:
                    named = NAME in [p.get("name") for p in json.load(f)["places"]]
            except FileNotFoundError:
                named = False
            if named or time.monotonic() >= end:
                break
            time.sleep(0.5)
        with open(record, "rb") as f:
            raw = f.read()
        kept, file = json.loads(raw), os.lstat(record)
        seen["windows.json"] = [oct(file.st_mode), file.st_uid, raw[:1500].decode(errors="replace")]
        checks["a window that is named has its place kept, in a file of the person's alone"] = (
            said.startswith("shown ") and stat.S_ISREG(file.st_mode) and stat.S_IMODE(file.st_mode) == 0o600
            and file.st_uid == lent.UID and kept.get("version") == 2 and NAME in [p.get("name") for p in kept["places"]])
        checks["it holds ids, names and numbers, and no title"] = (
            TITLE.encode() not in raw and set(kept) == {"version", "is_on", "entries", "places"} and kept["is_on"] is True
            and all(set(p) == {"app", "session", "name", "used", "place"} for p in kept["places"])
            and all(set(e) == {"app", "name", "place", "had_keyboard", "aside"} for e in kept["entries"]))
        # The mark of a session that came back, or did not (T426).
        guard = os.path.join(folder, "guard.json")
        with open(guard, "rb") as f:
            marks, file = json.loads(f.read()), os.fstat(f.fileno())
        seen["guard.json"] = [oct(file.st_mode), file.st_uid, marks]
        checks["the guard beside it is the person's alone and holds two marks and times"] = (
            stat.S_ISREG(file.st_mode) and stat.S_IMODE(file.st_mode) == 0o600 and file.st_uid == lent.UID
            and set(marks) == {"version", "is_restoring", "is_running", "faults"} and marks["is_running"] is True
            and all(type(t) is int for t in marks["faults"]))
        # One that is being written has its name with .new for a moment.
        names = seen["the folder, after"] = sorted(n for n in os.listdir(folder) if n not in ("guard.json.new", "windows.json.new"))
        checks["nothing but the two is in the folder"] = names == ["guard.json", "windows.json"]
    except Exception:  # noqa: BLE001
        checks["it ran to its end"] = False
        seen["stopped"] = traceback.format_exc()[-1500:]
    if client:
        client.stdin.close()
        try:
            client.wait(20)
        except subprocess.TimeoutExpired:
            client.kill()
        seen["what the window's program said after"] = client.stdout.read()[-600:]
    subprocess.run([*lent.AS_USER, "flatpak", "kill", app], capture_output=True, timeout=60)
    if os.path.exists(lent.GRANT):
        os.unlink(lent.GRANT)
    if granted is not None:
        with open(lent.GRANT, "w") as f:
            f.write(granted)
        os.chmod(lent.GRANT, 0o644)
    shutil.rmtree(lent.WORK, ignore_errors=True)
    print(json.dumps({"checks": checks, "seen": seen}))


if __name__ == "__main__":
    main(*sys.argv[1:3])
