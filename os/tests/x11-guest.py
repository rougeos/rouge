#!/usr/bin/env python3
"""Guest side of X1 to X3, an X server of its own for each X11 app (os/docs/x11-apps.md, T919).
Inside the booted TEST image with a user signed in and ours as the compositor, standard library
only.

    x11-guest.py refused USER   as root: every start that must give no server
    x11-guest.py start USER     as root: two apps, A and then B, each in a scope
    x11-guest.py look USER      as root: what each saw of the other, after a key press
    x11-guest.py end USER A|B   as root: that app's scope ends
    x11-guest.py killed USER    as root: a third app's server is killed while the app runs
    x11-guest.py never USER     as root: a fourth app ends before anything connected
    x11-guest.py app ...        as the user, inside a scope: the stand-in for Flatpak and its app

Flatpak's part is played here by `app`: it makes the start's folder, gives the compositor a
listening socket in it as a security context, starts the X server's socket, and is then the app
itself, an X11 program that speaks the protocol by itself. Each root command prints one JSON
object on its last line: {"checks": {name: true or false}, "seen": {...}}.
"""
import array
import errno
import json
import os
import pwd
import select
import shutil
import signal
import socket
import struct
import subprocess
import sys
import time
import traceback

HERE = os.path.abspath(__file__)
WORK = "/run/x11-test"
# The second id holds a hyphen, which a scope's name writes as \x2d.
APPS = {"A": ("com.rougeos.test.X11A", "101", "x11-window-a"),
        "B": ("com.rougeos.test.X11-b", "102", "x11-window-b"),
        "C": ("com.rougeos.test.X11C", "103", "x11-window-c"),
        "D": ("com.rougeos.test.X11D", "104", "x11-window-d"),
        # The starts that must give no server, each on an instance of its own.
        "R1": ("com.rougeos.test.X11R", "111", ""), "R2": ("com.rougeos.test.X11R", "112", ""),
        "R3": ("com.rougeos.test.X11R", "113", ""), "R4": ("com.rougeos.test.X11R", "114", "")}
PROGRAMS = ["Xwayland", "xwayland-satell"]
# What a server's program may see in each folder: what it must, and what it may at most. /home,
# /root, /mnt, /media and the control groups hold nothing of the machine's; /var holds the empty
# folders that stand for the homes.
SEES = {
    "/home": (set(), set()), "/root": (set(), set()), "/var": (set(), {"tmp", "home", "roothome"}), "/mnt": (set(), set()),
    "/media": (set(), set()), "/sys/fs/cgroup": (set(), set()), "/run/user": (set(), set()),
    "/run": ({"rouge-x11"}, {"rouge-x11", "user"}), "/run/rouge-x11": ({"X0", "wayland"}, {"X0", "wayland"}),
    "/dev": ({"null", "shm"}, {"char", "core", "dri", "fd", "full", "hugepages", "log", "mqueue", "null", "nvidia0",
                               "nvidia1", "nvidia2", "nvidia3", "nvidiactl", "nvidia-modeset", "ptmx", "pts", "random",
                               "shm", "stderr", "stdin", "stdout", "tty", "urandom", "zero"}),
}
KEY_A = 38  # X's keycode for the key 'a' (evdev 30, and 8).
CHECKS, SEEN = {}, {}


def instance(app_id, n):
    """The unit's instance: the scope's name without "app-flatpak-" and ".scope"."""
    return f"{app_id.replace('-', chr(92) + 'x2d')}-{n}"


# ---------------------------------------------------------------- Wayland, as Flatpak speaks it

def wl_message(obj, opcode, args=b""):
    return struct.pack("=II", obj, ((8 + len(args)) << 16) | opcode) + args


def wl_string(s):
    b = s.encode() + b"\0"
    return struct.pack("=I", len(b)) + b + b"\0" * (-len(b) % 4)


def wl_events(s, until):
    """Events from the compositor, until the callback `until` is done."""
    buf = b""
    while True:
        while len(buf) >= 8:
            obj, second = struct.unpack_from("=II", buf)
            size, opcode = second >> 16, second & 0xffff
            if size < 8 or len(buf) < size:
                break
            body, buf = buf[8:size], buf[size:]
            if obj == 1 and opcode == 0:
                raise OSError(f"the compositor answered with an error: {body!r}")
            yield obj, opcode, body
            if obj == until:
                return
        chunk = s.recv(65536)
        if not chunk:
            raise OSError("the compositor closed the connection")
        buf += chunk


def security_context(display, listen, close, app_id, inst):
    """create_listener, the three names and commit, as flatpak does."""
    s = socket.socket(socket.AF_UNIX)
    s.settimeout(10)
    s.connect(display)
    s.sendall(wl_message(1, 1, struct.pack("=I", 2)) + wl_message(1, 0, struct.pack("=I", 3)))
    name = None
    for obj, opcode, body in wl_events(s, 3):
        if obj == 2 and opcode == 0:
            number, length = struct.unpack_from("=II", body)
            if body[8:8 + length - 1] == b"wp_security_context_manager_v1":
                name = number
    if name is None:
        raise OSError("the compositor offers no security context")
    s.sendall(wl_message(2, 0, struct.pack("=I", name) + wl_string("wp_security_context_manager_v1")
                         + struct.pack("=II", 1, 4)))
    s.sendmsg([wl_message(4, 1, struct.pack("=I", 5))],
              [(socket.SOL_SOCKET, socket.SCM_RIGHTS, array.array("i", [listen.fileno(), close]))])
    s.sendall(wl_message(5, 1, wl_string("org.flatpak")) + wl_message(5, 2, wl_string(app_id))
              + wl_message(5, 3, wl_string(inst)) + wl_message(5, 4) + wl_message(5, 0)
              + wl_message(1, 0, struct.pack("=I", 6)))
    list(wl_events(s, 6))
    s.close()


# ---------------------------------------------------------------- X11, as an app speaks it

class X:
    def __init__(self, path):
        self.s = socket.socket(socket.AF_UNIX)
        self.s.settimeout(20)
        self.s.connect(path)
        self.s.sendall(struct.pack("<BxHHHHxx", ord("l"), 11, 0, 0, 0))
        head = self.read(8)
        body = self.read(4 * struct.unpack_from("<H", head, 6)[0])
        if head[0] != 1:
            raise OSError(f"X refused the connection: {body[:head[1]]!r}")
        _, base, _, _, vendor, _, _, formats = struct.unpack_from("<IIIIHHBB", body)
        screen = 32 + vendor + (-vendor % 4) + 8 * formats
        self.root = struct.unpack_from("<I", body, screen)[0]
        self.next = base + 1
        self.events = []

    def read(self, n):
        b = b""
        while len(b) < n:
            c = self.s.recv(n - len(b))
            if not c:
                raise OSError("X closed the connection")
            b += c
        return b

    def send(self, opcode, data, rest=b""):
        rest += b"\0" * (-len(rest) % 4)
        self.s.sendall(struct.pack("<BBH", opcode, data, 1 + len(rest) // 4) + rest)

    def packet(self):
        p = self.read(32)
        if p[0] == 0:
            raise OSError(f"X error {p[1]} of request {p[10]}")
        if p[0] == 1 or p[0] & 0x7f == 35:
            p += self.read(4 * struct.unpack_from("<I", p, 4)[0])
        return p

    def reply(self):
        while True:
            p = self.packet()
            if p[0] == 1:
                return p
            self.events.append(p)

    def window(self, title):
        wid = self.next
        # InputOutput, the parent's depth and visual; a background, so that something is
        # drawn and the window reaches the compositor; KeyPress and Exposure.
        self.send(1, 0, struct.pack("<IIhhHHHHIIII", wid, self.root, 40, 40, 400, 300, 0, 1, 0,
                                    0x2 | 0x800, 0x336699, 0x1 | 0x8000))
        self.send(18, 0, struct.pack("<IIIB3xI", wid, 39, 31, 8, len(title)) + title.encode())
        self.send(8, 0, struct.pack("<I", wid))

    def names(self):
        """The WM_NAME of every window of this server, at any depth."""
        found, left = [], [self.root]
        while left:
            w = left.pop()
            self.send(15, 0, struct.pack("<I", w))
            r = self.reply()
            count = struct.unpack_from("<H", r, 16)[0]
            left += struct.unpack_from(f"<{count}I", r, 32)
            self.send(20, 0, struct.pack("<IIIII", w, 39, 0, 0, 256))
            r = self.reply()
            length = struct.unpack_from("<I", r, 16)[0]
            if length:
                found.append(r[32:32 + length].decode("utf-8", "replace"))
        return found

    def keys_down(self):
        self.send(44, 0)
        r = self.reply()
        return [i * 8 + bit for i, byte in enumerate(r[8:40]) for bit in range(8) if byte >> bit & 1]

    def fake_key(self, down):
        """XTEST's FakeInput, to this server."""
        self.send(98, 0, struct.pack("<H2x", 5) + b"XTEST")
        major = self.reply()[9]
        self.send(major, 2, struct.pack("<BB2xII8xhh7xB", 2 if down else 3, KEY_A, 0, self.root, 0, 0, 0))


def x_socket(runtime, app_id, n):
    return f"{runtime}/rouge-x11/{instance(app_id, n)}/X0"


# ---------------------------------------------------------------- the stand-in and its app

def app(which, how):
    """Flatpak's part and then the app. `how`: "context" (as it must be), "none" (no security
    context's socket) or "session" (the session's own socket in its place)."""
    app_id, n, title = APPS[which]
    runtime = os.environ["XDG_RUNTIME_DIR"]
    folder = f"{runtime}/rouge-x11/{instance(app_id, n)}"
    unit = f"rouge-x11@{instance(app_id, n)}.socket"
    display = os.path.join(runtime, os.environ["WAYLAND_DISPLAY"])
    os.makedirs(os.path.dirname(folder), mode=0o700, exist_ok=True)
    os.chmod(os.path.dirname(folder), 0o700)
    # Exclusively: a folder that is there is another start's.
    try:
        os.mkdir(folder, 0o700)
    except FileExistsError:
        print("no X11: the folder is there", flush=True)
        while True:
            time.sleep(60)
    os.chmod(folder, 0o700)
    # A socket's path has a limit of 107 bytes; from inside the folder the name is short.
    os.chdir(folder)
    keep = []
    if how == "context":
        listen = socket.socket(socket.AF_UNIX)
        listen.bind("wayland")
        listen.listen()
        read, write = os.pipe()
        keep = [write]
        security_context(display, listen, read, app_id, n)
        listen.close()
        os.close(read)
    elif how == "session":
        os.link(display, "wayland")
    r = subprocess.run(["systemctl", "--user", "start", unit], capture_output=True, text=True, timeout=30)
    print(f"socket {r.returncode} {r.stderr.strip()!r}", flush=True)
    if r.returncode:
        # As the contract says: the unit stopped, then what this start made removed.
        print(f"left {sorted(os.listdir(folder))}", flush=True)
        subprocess.run(["systemctl", "--user", "stop", unit], capture_output=True, timeout=30)
        os.chdir("/")
        shutil.rmtree(folder)
        print("cleaned", flush=True)
        while True:
            time.sleep(60)
    print("listening", flush=True)
    # The app does not connect before it is told to: with nobody connected there is no server.
    while not os.path.exists(f"{WORK}/{which}.connect"):
        time.sleep(0.1)
    try:
        x = X(x_socket(runtime, app_id, n))
        x.window(title)
        print("window", flush=True)
        while True:
            p = x.events.pop(0) if x.events else x.packet()
            if p[0] & 0x7f == 2:
                print(f"key {p[1]}", flush=True)
    except OSError as e:
        print(f"no server: {e}", flush=True)
    # The scope stays until it is ended, as an app's does.
    while keep or True:
        time.sleep(60)


# ---------------------------------------------------------------- root's side

def run(cmd, **kw):
    return subprocess.run(cmd, capture_output=True, text=True, timeout=kw.pop("timeout", 60), **kw)


class User:
    def __init__(self, name):
        p = pwd.getpwnam(name)
        self.runtime = f"/run/user/{p.pw_uid}"
        head = ["setpriv", f"--reuid={p.pw_uid}", f"--regid={p.pw_gid}", "--init-groups", "--", "env", "-i",
                "PATH=/usr/bin:/bin", f"HOME={p.pw_dir}", f"XDG_RUNTIME_DIR={self.runtime}",
                f"DBUS_SESSION_BUS_ADDRESS=unix:path={self.runtime}/bus"]
        env = run(head + ["systemctl", "--user", "show-environment"]).stdout
        self.env = dict(line.split("=", 1) for line in env.splitlines() if "=" in line)
        self.head = head + [f"WAYLAND_DISPLAY={self.env['WAYLAND_DISPLAY']}"]

    def run(self, *cmd, **kw):
        return run(self.head + list(cmd), **kw)

    def windows(self):
        """Ours' windows, from its control socket."""
        r = self.run("python3", "-I", "-c",
                     "import os,socket\n"
                     f"s=socket.socket(socket.AF_UNIX); s.settimeout(10); s.connect('{self.runtime}/{self.env['WAYLAND_DISPLAY']}.control')\n"
                     "s.sendall(b'{\"cmd\":\"windows\"}\\n')\n"
                     "d=b''\n"
                     "while not d.endswith(b'\\n'):\n"
                     "    c=s.recv(65536)\n"
                     "    if not c: break\n"
                     "    d+=c\n"
                     "print(d.decode())")
        return json.loads(r.stdout)["windows"]


def log(which):
    try:
        with open(f"{WORK}/{which}.log") as f:
            return f.read().splitlines()
    except FileNotFoundError:
        return []


def until(what, seconds=20):
    end = time.time() + seconds
    while True:
        v = what()
        if v or time.time() >= end:
            return v
        time.sleep(0.2)


def servers():
    """The processes of the X servers there are: [(pid, name, control group)]."""
    found = []
    for pid in filter(str.isdigit, os.listdir("/proc")):
        try:
            with open(f"/proc/{pid}/comm") as f:
                name = f.read().strip()
            if name in ("Xwayland", "xwayland-satell"):
                with open(f"/proc/{pid}/cgroup") as f:
                    found.append((int(pid), name, f.read().strip().split("::", 1)[1]))
        except OSError:
            pass
    return found


def servers_of(which):
    app_id, n, _ = APPS[which]
    return sorted(name for _, name, group in servers() if group.endswith(f"/rouge-x11@{instance(app_id, n)}.service"))


def start_app(user, which, how="context"):
    app_id, n, _ = APPS[which]
    for name in (f"{which}.connect", f"{which}.log"):
        with open(f"{WORK}/{name}", "w") as f:
            pass
        os.unlink(f.name)
    out = open(f"{WORK}/{which}.log", "w")
    # Where the journal ends now: what is read for this start begins here.
    cursor = run(["journalctl", "-b", "-n", "0", "--show-cursor", "--no-pager"]).stdout.rpartition("-- cursor: ")[2].strip()
    with open(f"{WORK}/{which}.cursor", "w") as f:
        f.write(cursor)
    scope = f"app-flatpak-{instance(app_id, n)}.scope"
    subprocess.Popen(user.head + ["systemd-run", "--user", "--scope", "--quiet", "--collect", "--slice=app.slice",
                                  f"--unit={scope}", "--", "python3", "-I", HERE, "app", which, how],
                     stdout=out, stderr=subprocess.STDOUT, stdin=subprocess.DEVNULL, start_new_session=True)
    return scope


def connect(which):
    open(f"{WORK}/{which}.connect", "w").close()


def end_app(user, which):
    app_id, n, _ = APPS[which]
    user.run("systemctl", "--user", "stop", f"app-flatpak-{instance(app_id, n)}.scope")


def journal(which):
    """What the units of this start wrote, from where its cursor stands."""
    app_id, n, _ = APPS[which]
    with open(f"{WORK}/{which}.cursor") as f:
        cursor = f.read()
    r = run(["journalctl", "-b", "--no-pager", "-o", "cat", f"--after-cursor={cursor}",
             f"_SYSTEMD_USER_UNIT=rouge-x11@{instance(app_id, n)}.service", "+",
             # A program that ends at once may be gone before the journal knows its unit.
             "SYSLOG_IDENTIFIER=context-check", "+",
             f"USER_UNIT=rouge-x11@{instance(app_id, n)}.service", "+",
             f"USER_UNIT=rouge-x11@{instance(app_id, n)}.socket"])
    return r.stdout[-2500:]


def units_of(user, which):
    """Its units that the manager still holds, one that failed among them."""
    app_id, n, _ = APPS[which]
    listed = user.run("systemctl", "--user", "list-units", "--all", "--no-legend", "--plain", "rouge-x11@*").stdout
    return [line for line in listed.splitlines() if line.startswith(f"rouge-x11@{instance(app_id, n)}.")]


def folder_of(user, which):
    app_id, n, _ = APPS[which]
    return f"{user.runtime}/rouge-x11/{instance(app_id, n)}"


def gone(user, which):
    """No process, socket, folder or unit of this start."""
    return not servers_of(which) and not os.path.exists(folder_of(user, which)) and not units_of(user, which)


def logged(which, start):
    return until(lambda: [line for line in log(which) if line.startswith(start)])


def refused(user):
    """X3: nothing starts without the app's security context, or without its scope; a folder that
    is there is left alone. What each leaves is looked at before the next."""
    CHECKS["nothing runs and nothing listens with no app asking"] = (
        servers() == [] and not os.path.exists(f"{user.runtime}/rouge-x11")
        and "rouge-x11@" not in user.run("systemctl", "--user", "list-units", "--all", "--no-legend", "rouge-x11@*").stdout)
    CHECKS["no DISPLAY in the session"] = "DISPLAY" not in user.env and "XAUTHORITY" not in user.env

    start_app(user, "R1", "none")
    logged("R1", "cleaned")
    SEEN["no context"] = {"app": log("R1"), "journal": journal("R1")}
    CHECKS["no security context's socket: the socket does not start, and no server"] = (
        any(line.startswith("socket ") and not line.startswith("socket 0") for line in log("R1"))
        and "left []" in log("R1") and servers() == [])
    CHECKS["no security context's socket: nothing is left, with the scope still there"] = gone(user, "R1")
    end_app(user, "R1")

    start_app(user, "R2", "session")
    logged("R2", "listening")
    connect("R2")
    logged("R2", "no server")
    time.sleep(1)
    SEEN["the session's socket"] = {"app": log("R2"), "journal": journal("R2")}
    CHECKS["the session's own socket: the check refuses, and no server starts"] = (
        "listening" in log("R2") and any(line.startswith("no server") for line in log("R2"))
        and "no app's security context" in journal("R2") and servers() == [])
    end_app(user, "R2")
    CHECKS["the session's own socket: the end of the scope leaves nothing"] = bool(until(lambda: gone(user, "R2"), 10))

    folder = folder_of(user, "R3")
    app_id, n, _ = APPS["R3"]
    user.run("sh", "-c", 'mkdir -p -m 700 "$1" && : > "$1/wayland"', "sh", folder)
    r = user.run("systemctl", "--user", "start", f"rouge-x11@{instance(app_id, n)}.socket")
    SEEN["no scope"] = r.stderr.strip()
    CHECKS["no scope of the app's: the socket does not start"] = (
        r.returncode != 0 and not os.path.exists(f"{folder}/X0") and servers() == [])
    user.run("systemctl", "--user", "stop", f"rouge-x11@{instance(app_id, n)}.socket")
    user.run("rm", "-rf", "--", folder)

    folder = folder_of(user, "R4")
    user.run("sh", "-c", 'mkdir -p -m 700 "$1" && : > "$1/another-start"', "sh", folder)
    start_app(user, "R4")
    logged("R4", "no X11")
    CHECKS["a folder that is there: no X11, and nothing of it is removed"] = (
        "no X11: the folder is there" in log("R4") and os.listdir(folder) == ["another-start"]
        and not units_of(user, "R4") and servers() == [])
    end_app(user, "R4")
    user.run("rm", "-rf", "--", folder)


def start(user):
    """A and then B, each asked for its window."""
    # Windows of Tasks or of the demo, where any are up, would cover the two and keep the keyboard:
    # a window that nobody asked for opens under the one in use.
    user.run("systemctl", "--user", "stop", "app-com.rougeos.Tasks@*.service", "app-com.rougeos.Demo@*.service")
    for which in "AB":
        start_app(user, which)
        until(lambda: "listening" in log(which))
        time.sleep(0.5)
        SEEN[f"{which}: servers before its first connection"] = servers_of(which)
        CHECKS[f"{which}: no server before the first connection"] = "listening" in log(which) and servers_of(which) == []
        t = time.monotonic()
        connect(which)
        until(lambda: "window" in log(which))
        title = APPS[which][2]
        window = until(lambda: [w for w in user.windows() if w["title"] == title and w["mapped"]])
        SEEN[f"{which}: from its first connection to its window in the compositor, s"] = round(time.monotonic() - t, 2)
        SEEN[f"{which}: log"] = log(which)
        SEEN[f"{which}: journal"] = journal(which)
        CHECKS[f"{which}: its window is in the compositor"] = bool(window)
        if window:
            f = window[0].get("frame") or window[0]
            SEEN[f"{which}: the middle of its window"] = [f["x"] + f["width"] // 2, f["y"] + f["height"] // 2]
        CHECKS[f"{which}: a satellite and an Xwayland of its own, in its own unit"] = servers_of(which) == [
            "Xwayland", "xwayland-satell"]
        app_id, n, _ = APPS[which]
        CHECKS[f"{which}: the compositor knows its window as the app's"] = bool(window) and window[0]["sandbox"] == {
            "engine": "org.flatpak", "app": app_id, "instance": n}


def unix_sockets(pid="self"):
    with open(f"/proc/{pid}/net/unix") as f:
        return [line.split()[-1] for line in f.read().splitlines()[1:] if len(line.split()) == 8]


def look(user):
    """X1, after a key was pressed on the machine's keyboard."""
    windows = {w["title"]: w for w in user.windows()}
    front = [k for k, (_, _, title) in APPS.items() if title and windows.get(title, {}).get("focused")]
    SEEN["the window with the keyboard"] = front
    until(lambda: any(f"key {KEY_A}" in log(k) for k in "AB"), 10)
    time.sleep(1)
    got = {k: log(k).count(f"key {KEY_A}") for k in "AB"}
    SEEN["presses of the machine's key that each got"] = got
    CHECKS["a key press reaches the app in front, and no other"] = (
        len(front) == 1 and got[front[0]] == 1 and sum(got.values()) == 1)

    x = {k: X(x_socket(user.runtime, *APPS[k][:2])) for k in "AB"}
    names = {k: x[k].names() for k in x}
    SEEN["window names on each server"] = names
    for k, other in (("A", "B"), ("B", "A")):
        CHECKS[f"{k}: its server lists its window and not the other's"] = (
            APPS[k][2] in names[k] and APPS[other][2] not in names[k])
    # Fake input, which any X client may make, stays on its own server: made on the one whose
    # window has not the keyboard.
    faker, other = ("A", "B") if front == ["B"] else ("B", "A")
    before = {k: log(k).count(f"key {KEY_A}") for k in APPS if k in x}
    x[faker].fake_key(True)
    down = {k: x[k].keys_down() for k in x}
    x[faker].fake_key(False)
    time.sleep(1)
    after = {k: log(k).count(f"key {KEY_A}") for k in x}
    SEEN["a key faked on the server without the keyboard"] = {
        "server": faker, "held, by server": down, "presses": {k: after[k] - before[k] for k in x}}
    CHECKS["a key faked on the server without the keyboard is not held or seen on the other"] = (
        KEY_A in down[faker] and KEY_A not in down[other] and after[other] == before[other])

    kinds = ("net", "ipc", "pid", "mnt")
    host = {ns: os.readlink(f"/proc/self/ns/{ns}") for ns in kinds}
    spaces, sees = {}, {}
    for which in x:
        app_id, n, _ = APPS[which]
        mine = [(p, name) for p, name, group in servers() if group.endswith(f"/rouge-x11@{instance(app_id, n)}.service")]
        spaces[which] = [{ns: os.readlink(f"/proc/{p}/ns/{ns}") for ns in kinds} for p, _ in mine]
        for p, name in mine:
            sees[f"{which} {name}"] = inside(p)
    SEEN["namespaces"] = spaces
    CHECKS["each server's two programs share a network, IPC, process numbers and mounts of their own"] = all(
        len(v) == 2 and v[0] == v[1] and all(v[0][ns] != host[ns] for ns in kinds) for v in spaces.values())
    CHECKS["the two apps' servers share none of them"] = all(
        spaces["A"] and spaces["B"] and spaces["A"][0][ns] != spaces["B"][0][ns] for ns in kinds)
    SEEN["what each program sees"] = sees
    for folder, expected in SEES.items():
        CHECKS[f"a server's programs see in {folder} what they should and no more"] = len(sees) == 4 and all(
            set(v[folder]) <= expected[1] and expected[0] <= set(v[folder]) for v in sees.values())
    CHECKS["a server's programs see two processes, their own"] = len(sees) == 4 and all(
        v["processes"] == 2 for v in sees.values())
    CHECKS["/tmp is in memory, of the server's own"] = len(sees) == 4 and all(v["/tmp is"] == "tmpfs /" for v in sees.values())
    CHECKS["no new privileges and a system-call filter, on each program"] = len(sees) == 4 and all(
        v["NoNewPrivs"] == "1" and v["Seccomp"] == "2" for v in sees.values())
    CHECKS["/run and the start's folder are read-only to them"] = len(sees) == 4 and all(
        v["a file made in /run"] == "EROFS" and v["a file made in /run/rouge-x11"] == "EROFS" for v in sees.values())

    modes = {}
    for which in x:
        folder = folder_of(user, which)
        modes[which] = [oct(os.lstat(path).st_mode & 0o7777) for path in (os.path.dirname(folder), folder, f"{folder}/X0")]
    SEEN["modes of rouge-x11, of the start's folder and of X0"] = modes
    CHECKS["the folders are 0700 and the socket 0600"] = all(v == ["0o700", "0o700", "0o600"] for v in modes.values())
    abstract = [n for pid in ["self"] + [p for p, _, _ in servers()] for n in unix_sockets(pid)
                if n.startswith("@") and "X11" in n]
    CHECKS["no abstract X socket, here or in a server's own network"] = servers() != [] and abstract == []
    SEEN["abstract X sockets"] = abstract
    CHECKS["no authority file"] = not any("Xauthority" in n or n.startswith(".Xauth")
                                          for d in (user.runtime, user.env.get("HOME", "/nonexistent"))
                                          if os.path.isdir(d) for n in os.listdir(d))


def inside(pid):
    """What the process `pid` sees: each folder by itself, through its own root, and the kernel's
    word on it."""
    root = f"/proc/{pid}/root"
    seen = {}
    for folder in SEES:
        try:
            seen[folder] = sorted(os.listdir(root + folder))
        except FileNotFoundError:
            seen[folder] = []
    seen["processes"] = sum(n.isdigit() for n in os.listdir(f"{root}/proc"))
    with open(f"/proc/{pid}/status") as f:
        status = dict(line.split(":", 1) for line in f.read().splitlines() if ":" in line)
    seen["NoNewPrivs"] = status.get("NoNewPrivs", "").strip()
    seen["Seccomp"] = status.get("Seccomp", "").strip()
    with open(f"/proc/{pid}/mountinfo") as f:
        # The kind of file system, and which folder of it is mounted: "/" is a whole one of
        # its own, where PrivateTmp=yes would give a folder of the machine's /tmp.
        seen["/tmp is"] = next((f"{line.split(' - ')[1].split()[0]} {line.split()[3]}" for line in f.read().splitlines()
                                if line.split()[4] == "/tmp"), "no mount of its own")
    for folder in ("/run", "/run/rouge-x11"):
        try:
            os.close(os.open(f"{root}{folder}/probe", os.O_CREAT | os.O_EXCL | os.O_WRONLY))
            os.unlink(f"{root}{folder}/probe")
            seen[f"a file made in {folder}"] = "made"
        except OSError as e:
            seen[f"a file made in {folder}"] = errno.errorcode.get(e.errno, str(e.errno))
    return seen


def end(user, which):
    """X2: the app's scope ends."""
    other = "B" if which == "A" else "A"
    other_before = servers_of(other)
    CHECKS[f"{which}: its server ran"] = servers_of(which) == PROGRAMS
    end_app(user, which)
    ended = bool(until(lambda: gone(user, which), 10))
    words = journal(which)
    SEEN[f"{which}: after its scope ended"] = {"processes": servers_of(which), "units": units_of(user, which), "journal": words}
    CHECKS[f"{which}: its scope ended, and no process, socket, folder or unit is left"] = ended
    CHECKS[f"{which}: its service did not end as failed"] = "Failed with result" not in words
    CHECKS[f"{which}: the other app's server goes on"] = servers_of(other) == other_before
    if not servers_of(other):
        CHECKS["with no app left, no X process at all"] = servers() == []


def pids_of(which):
    app_id, n, _ = APPS[which]
    return sorted(p for p, _, group in servers() if group.endswith(f"/rouge-x11@{instance(app_id, n)}.service"))


def killed(user):
    """X2: a server that dies under its app is not started again, and is nobody else's business."""
    start_app(user, "C")
    logged("C", "listening")
    connect("C")
    logged("C", "window")
    others = pids_of("B")
    victim = [p for p, name, group in servers() if name == "xwayland-satell" and p in pids_of("C")]
    CHECKS["a server to be killed was there, and another app's beside it"] = len(victim) == 1 and len(others) == 2
    if victim:
        os.kill(victim[0], signal.SIGKILL)
    CHECKS["the server's two programs are gone after the satellite is killed"] = bool(until(lambda: not servers_of("C"), 10))
    path = x_socket(user.runtime, *APPS["C"][:2])
    # A connection made before the manager has seen the server's end waits at
    # the socket and is dropped with it (FlushPending=): only the next one
    # meets the limit of one server and closes the socket. So it is tried
    # until then, and no try may get a server.
    answers_c = []

    def closed():
        try:
            X(path)
            answers_c.append("a server answered")
        except OSError as e:
            answers_c.append(str(e))
        return not os.path.exists(path)
    gone_socket = bool(until(closed, 10))
    answer = "a server answered" if "a server answered" in answers_c else ", ".join(dict.fromkeys(answers_c))
    time.sleep(1)
    SEEN["a new connection after the server was killed"] = {
        "answer": answer, "tries": len(answers_c), "units": units_of(user, "C"), "journal": journal("C")}
    CHECKS["a new connection gets no second server"] = answer != "a server answered" and servers_of("C") == []
    CHECKS["the killed server's socket is gone"] = gone_socket
    answers = False
    try:
        answers = APPS["B"][2] in X(x_socket(user.runtime, *APPS["B"][:2])).names()
    except OSError as e:
        SEEN["B's server after"] = str(e)
    CHECKS["the other app's server is untouched"] = pids_of("B") == others and answers
    end_app(user, "C")
    CHECKS["the end of the killed server's scope leaves no process, socket or folder"] = bool(
        until(lambda: not servers_of("C") and not os.path.exists(folder_of(user, "C")), 10))
    user.run("systemctl", "--user", "reset-failed", "rouge-x11@*")


def never(user):
    """X2: an app's scope ends before anything connected."""
    start_app(user, "D")
    logged("D", "listening")
    CHECKS["before the end: the socket, and no server"] = (
        os.path.exists(x_socket(user.runtime, *APPS["D"][:2])) and servers_of("D") == [])
    end_app(user, "D")
    ended = bool(until(lambda: gone(user, "D"), 10))
    SEEN["a scope ended before any connection"] = {"units": units_of(user, "D"), "journal": journal("D")}
    CHECKS["a scope that ends before anything connected leaves no socket, folder or unit"] = ended
    CHECKS["and no server was started for it"] = servers_of("D") == [] and "Failed" not in journal("D")


def main():
    if sys.argv[1] == "app":
        app(sys.argv[2], sys.argv[3])
        return
    try:
        os.makedirs(WORK, exist_ok=True)
        os.chmod(WORK, 0o755)
        user = User(sys.argv[2])
        {"refused": refused, "start": start, "look": look, "killed": killed, "never": never}.get(sys.argv[1], lambda u: end(u, sys.argv[3]))(user)
    except Exception:  # noqa: BLE001
        CHECKS["the test ran"] = False
        SEEN["traceback"] = traceback.format_exc()[-3000:]
    print(json.dumps({"checks": CHECKS, "seen": SEEN}))


if __name__ == "__main__":
    main()
