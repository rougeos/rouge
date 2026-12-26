#!/usr/bin/env python3
"""Guest side of X1 to X3, an X server of its own for each X11 app (os/docs/x11-apps.md, T919).
Inside the booted TEST image with a user signed in and ours as the compositor, standard library
only.

    x11-guest.py refused USER   as root: every start that must give no server
    x11-guest.py start USER     as root: two apps, A and then B, each in a scope
    x11-guest.py look USER      as root: what each saw of the other, after a key press
    x11-guest.py end USER A|B   as root: that app's scope ends
    x11-guest.py app ...        as the user, inside a scope: the stand-in for Flatpak and its app

Flatpak's part is played here by `app`: it makes the start's folder, gives the compositor a
listening socket in it as a security context, starts the X server's socket, and is then the app
itself, an X11 program that speaks the protocol by itself. Each root command prints one JSON
object on its last line: {"checks": {name: true or false}, "seen": {...}}.
"""
import array
import json
import os
import pwd
import select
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
        "B": ("com.rougeos.test.X11-b", "102", "x11-window-b")}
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
    os.makedirs(folder, mode=0o700, exist_ok=True)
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
        return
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
    scope = f"app-flatpak-{instance(app_id, n)}.scope"
    subprocess.Popen(user.head + ["systemd-run", "--user", "--scope", "--quiet", "--collect", "--slice=app.slice",
                                  f"--unit={scope}", "--", "python3", "-I", HERE, "app", which, how],
                     stdout=out, stderr=subprocess.STDOUT, stdin=subprocess.DEVNULL, start_new_session=True)
    return scope


def connect(which):
    open(f"{WORK}/{which}.connect", "w").close()


def end_app(user, which):
    app_id, n, _ = APPS[which]
    scope = f"app-flatpak-{instance(app_id, n)}.scope"
    user.run("systemctl", "--user", "stop", scope)
    user.run("systemctl", "--user", "reset-failed")


def journal(which):
    app_id, n, _ = APPS[which]
    r = run(["journalctl", "-b", "--no-pager", "-o", "cat", "-n", "30",
             f"_SYSTEMD_USER_UNIT=rouge-x11@{instance(app_id, n)}.service", "+",
             # A program that ends at once may be gone before the journal knows its unit.
             "SYSLOG_IDENTIFIER=context-check", "+",
             f"USER_UNIT=rouge-x11@{instance(app_id, n)}.service", "+",
             f"USER_UNIT=rouge-x11@{instance(app_id, n)}.socket"])
    return r.stdout[-2500:]


def gone(user, which):
    app_id, n, _ = APPS[which]
    return (not servers_of(which) and not os.path.exists(f"{user.runtime}/rouge-x11/{instance(app_id, n)}"))


def refused(user):
    """X3: nothing starts without the app's security context, or without its scope."""
    CHECKS["nothing runs and nothing listens with no app asking"] = (
        servers() == [] and not os.path.exists(f"{user.runtime}/rouge-x11")
        and "rouge-x11@" not in user.run("systemctl", "--user", "list-units", "--all", "--no-legend", "rouge-x11@*").stdout)
    CHECKS["no DISPLAY in the session"] = "DISPLAY" not in user.env and "XAUTHORITY" not in user.env

    start_app(user, "A", "none")
    until(lambda: any(line.startswith("socket ") for line in log("A")))
    SEEN["no context"] = log("A")
    CHECKS["no security context's socket: the socket does not start"] = (
        any(line.startswith("socket ") and not line.startswith("socket 0") for line in log("A"))
        and not os.path.exists(x_socket(user.runtime, *APPS["A"][:2])) and servers() == [])
    end_app(user, "A")

    start_app(user, "A", "session")
    until(lambda: "listening" in log("A"))
    connect("A")
    until(lambda: any(line.startswith("no server") for line in log("A")))
    time.sleep(1)
    SEEN["the session's socket"] = {"app": log("A"), "journal": journal("A")}
    CHECKS["the session's own socket: the check refuses, and no server starts"] = (
        "listening" in log("A") and any(line.startswith("no server") for line in log("A"))
        and "no app's security context" in journal("A") and servers() == [])
    end_app(user, "A")
    CHECKS["the refused starts leave nothing"] = bool(until(lambda: gone(user, "A"), 10))

    app_id, n, _ = APPS["A"]
    unit = f"rouge-x11@{instance(app_id, n)}.socket"
    folder = f"{user.runtime}/rouge-x11/{instance(app_id, n)}"
    user.run("sh", "-c", 'mkdir -p -m 700 "$1" && : > "$1/wayland"', "sh", folder)
    r = user.run("systemctl", "--user", "start", unit)
    SEEN["no scope"] = r.stderr.strip()
    CHECKS["no scope of the app's: the socket does not start"] = r.returncode != 0 and not os.path.exists(f"{folder}/X0")
    user.run("rm", "-rf", "--", folder)
    user.run("systemctl", "--user", "reset-failed")


def start(user):
    """A and then B, each asked for its window."""
    # The session's own windows would cover the two and keep the keyboard: a window that nobody
    # asked for opens under the one in use.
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
    front = [k for k, (_, _, title) in APPS.items() if windows.get(title, {}).get("focused")]
    SEEN["the window with the keyboard"] = front
    until(lambda: any(f"key {KEY_A}" in log(k) for k in APPS), 10)
    time.sleep(1)
    got = {k: log(k).count(f"key {KEY_A}") for k in APPS}
    SEEN["presses of the machine's key that each got"] = got
    CHECKS["a key press reaches the app in front, and no other"] = (
        len(front) == 1 and got[front[0]] == 1 and sum(got.values()) == 1)

    x = {k: X(x_socket(user.runtime, *APPS[k][:2])) for k in APPS}
    names = {k: x[k].names() for k in APPS}
    SEEN["window names on each server"] = names
    for k, other in (("A", "B"), ("B", "A")):
        CHECKS[f"{k}: its server lists its window and not the other's"] = (
            APPS[k][2] in names[k] and APPS[other][2] not in names[k])
    # Fake input, which any X client may make, stays on its own server.
    before = {k: log(k).count(f"key {KEY_A}") for k in APPS}
    x["A"].fake_key(True)
    down = {k: x[k].keys_down() for k in APPS}
    x["A"].fake_key(False)
    time.sleep(1)
    after = {k: log(k).count(f"key {KEY_A}") for k in APPS}
    SEEN["a key faked on A's server"] = {"held, by server": down, "presses": {k: after[k] - before[k] for k in APPS}}
    CHECKS["a key faked on one server is not held or seen on the other"] = (
        KEY_A in down["A"] and KEY_A not in down["B"] and after["B"] == before["B"])

    host = {ns: os.readlink(f"/proc/self/ns/{ns}") for ns in ("net", "ipc", "pid")}
    inside_ns = {f"{name} {p}": {ns: os.readlink(f"/proc/{p}/ns/{ns}") != host[ns] for ns in host}
                 for p, name, _ in servers()}
    SEEN["namespaces of their own"] = inside_ns
    CHECKS["both servers' programs have a network, IPC and process numbers of their own"] = (
        len(inside_ns) == 4 and all(all(v.values()) for v in inside_ns.values()))
    abstract = [n for pid in ["self"] + [p for p, _, _ in servers()] for n in unix_sockets(pid)
                if n.startswith("@") and "X11" in n]
    CHECKS["no abstract X socket, here or in a server's own network"] = servers() != [] and abstract == []
    SEEN["abstract X sockets"] = abstract
    CHECKS["no authority file"] = not any("Xauthority" in n or n.startswith(".Xauth")
                                          for d in (user.runtime, user.env.get("HOME", "/nonexistent"))
                                          if os.path.isdir(d) for n in os.listdir(d))
    # What the server's processes can see of the person's.
    pid = next((p for p, name, _ in servers() if name == "Xwayland"), 0)
    inside = run(["nsenter", "-t", str(pid), "-m", "-p", "-n", "--", "sh", "-c",
                  "ls /run /run/rouge-x11 /home /var 2>&1; ls /dev; ls /proc | grep -c '^[0-9]'"])
    user_runtime = run(["nsenter", "-t", str(pid), "-m", "--", "find", "/run/user", "-mindepth", "1"]).stdout
    SEEN["under /run/user, to an Xwayland"] = user_runtime.split()
    SEEN["what an Xwayland sees: /run, /run/rouge-x11, /home, /var, /dev, processes"] = inside.stdout.split("\n")
    lines = inside.stdout.split()
    CHECKS["Xwayland sees no session or system socket and no home"] = (
        pid != 0 and "X0" in lines and not {"bus", "dbus", "systemd", "dev:"} & set(lines)
        and all(p.count("/") < 3 or "/rouge-x11" in p for p in user_runtime.split()))


def end(user, which):
    """X2: the app's scope ends."""
    other = "B" if which == "A" else "A"
    other_before = servers_of(other)
    CHECKS[f"{which}: its server ran"] = servers_of(which) == ["Xwayland", "xwayland-satell"]
    end_app(user, which)
    ended = bool(until(lambda: gone(user, which), 10))
    SEEN[f"{which}: after its scope ended"] = {"processes": servers_of(which), "journal": journal(which)}
    CHECKS[f"{which}: its scope ended, and no process, socket or folder is left"] = ended
    CHECKS[f"{which}: the other app's server goes on"] = servers_of(other) == other_before
    units = user.run("systemctl", "--user", "list-units", "--all", "--no-legend", "--plain", "rouge-x11@*").stdout
    app_id, n, _ = APPS[which]
    CHECKS[f"{which}: no unit of it stays"] = f"rouge-x11@{instance(app_id, n)}." not in units
    if not servers_of(other):
        CHECKS["with no app left, no X process at all"] = servers() == []


def main():
    if sys.argv[1] == "app":
        app(sys.argv[2], sys.argv[3])
        return
    try:
        os.makedirs(WORK, exist_ok=True)
        os.chmod(WORK, 0o755)
        user = User(sys.argv[2])
        {"refused": refused, "start": start, "look": look}.get(sys.argv[1], lambda u: end(u, sys.argv[3]))(user)
    except Exception:  # noqa: BLE001
        CHECKS["the test ran"] = False
        SEEN["traceback"] = traceback.format_exc()[-3000:]
    print(json.dumps({"checks": CHECKS, "seen": SEEN}))


if __name__ == "__main__":
    main()
