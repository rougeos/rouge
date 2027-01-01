#!/usr/bin/env python3
"""Guest side of F35 and F36 (os/docs/x11-apps.md, T919): our Flatpak gives an app that may use
X11 an X server of its own, and no other app one. Inside the booted TEST image, run as root,
beside flatpak-repo.sh and client.py (desktop/compositor/test/x11, the desktop's test client),
standard library only.

    x11-flatpak-guest.py             as root: everything; prints {"F35": .., "F36": ..} last
    x11-flatpak-guest.py app         in the sandbox: an app that speaks X11, one command a line
    x11-flatpak-guest.py wayland     as the person: a Wayland program with a window and the clipboard
    x11-flatpak-guest.py manager HOW as the person: stands in front of their service manager, and
                                     does HOW to what our Flatpak asks it about an X server

The session is a compositor without a screen, whose keys and focus the test gives it.
"""
import array
import ctypes
import importlib.util
import json
import mmap
import os
import pwd
import select
import shlex
import shutil
import socket
import struct
import subprocess
import sys
import time
import traceback

HERE = os.path.dirname(os.path.abspath(__file__))
USER, PASSWORD = os.environ.get("X11_USER", "x11u"), "x11-flatpak-Check-1"
WAYLAND = "w-x11"
# The apps of the test's own repository, and what each asks for. A asks for the
# graphics card too, B does not.
CARD = ("A",)
APPS = {"A": ("org.rouge.Test.X11A", "x11;"),
        "B": ("org.rouge.Test.X11-b", "fallback-x11;"),
        "BOTH": ("org.rouge.Test.X11Both", "wayland;fallback-x11;"),
        "NONE": ("org.rouge.Test.X11None", "wayland;")}
KEY_C, KEY_V = 46, 47  # the kernel's key codes
COLORS = {"A": 0x336699, "B": 0x993366}
WORDS = {"A": "alpha-window", "B": "bravo-window"}
CHECKS = {"F35": {}, "F36": {}}
SEEN = {"F35": {}, "F36": {}}
TEXT = "text/plain;charset=utf-8"
SPAWNED = 97  # seconds a sub-sandbox waits: what it is found by
# What a start may take whose server cannot be had: the 10 s of Flatpak's limit, and the rest.
STARTS_IN = 20
CEILING = "/usr/share/rouge/flatpak/ceiling"


def check(test, name, ok):
    CHECKS[test][name] = bool(ok)


# ---------------------------------------------------------------- the app, in its sandbox

def shm_attach(app):
    """X11's shared memory of the old kind: the app's segment is not the server's."""
    libc = ctypes.CDLL(None, use_errno=True)
    shmid = libc.shmget(0, ctypes.c_size_t(65536), 0o1600)
    if shmid < 0:
        return f"no segment: {ctypes.get_errno()}"
    try:
        major = app.extension("MIT-SHM")
        app.send(major, 1, struct.pack("<IIBxxx", app.base + 77, shmid, 0))
        attach = app.seq
        app.send(43)  # a question, so that the attach's error is here before its answer
        while True:
            packet = app._packet()
            number = struct.unpack("<H", packet[2:4])[0]
            if packet[0] == 0 and number == attach:
                return f"refused: error {packet[1]}"
            if packet[0] == 1 and number == app.seq:
                return "attached"
            if packet[0] > 1:
                app.queue.append(packet)
    except Exception as e:  # noqa: BLE001
        return f"refused: {e}"
    finally:
        libc.shmctl(shmid, 0, None)


def in_sandbox():
    sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
    import client

    def listing(path):
        try:
            return sorted(os.listdir(path))
        except OSError as e:
            return [f"! {e.errno}"]

    app, gave = None, []

    class App(client.App):
        def _give(self, event):
            name = self.ask(17, 0, event[20:24])
            gave.append(name[32:32 + struct.unpack_from("<H", name, 8)[0]].decode("utf-8", "replace"))
            super()._give(event)

    while True:
        # Between commands it answers for what it has copied, as any app does.
        if app is not None:
            app.pump()
        if not select.select([sys.stdin], [], [], 0.05)[0]:
            continue
        line = sys.stdin.readline()
        if not line:
            return
        word, _, rest = line.strip().partition(" ")
        try:
            if word == "report":
                before = listing("/tmp/.X11-unix")
                try:
                    os.close(os.open("/tmp/.X11-unix/made", os.O_CREAT | os.O_WRONLY))
                    made = True
                except OSError:
                    made = False
                answer = {"display": os.environ.get("DISPLAY"), "xauthority": os.environ.get("XAUTHORITY"),
                          "x11_dir": before, "made_in_x11_dir": made,
                          "x0": os.stat("/tmp/.X11-unix/X0").st_ino if "X0" in before else None,
                          "runtime_dir": listing(f"/run/user/{os.getuid()}")}
            elif word == "spawn":
                # A sub-sandbox through the portal, which only waits, to be looked at.
                flags, share = rest.split()
                # The folder and the command go byte by byte: gdbus has sent other
                # bytes than were written for b'...', and the sub-sandbox then ends
                # at once (no such folder, or an empty program).
                def raw(word):
                    return "[byte " + ", ".join(map(str, word.encode() + b"\0")) + "]"
                command = ", ".join(map(raw, ("python3", "-c", f"import time; time.sleep({SPAWNED})")))
                r = subprocess.run(
                    ["gdbus", "call", "--session", "--dest", "org.freedesktop.portal.Flatpak",
                     "--object-path", "/org/freedesktop/portal/Flatpak",
                     "--method", "org.freedesktop.portal.Flatpak.Spawn", raw("/"),
                     f"[{command}]", "@a{uh} {}", "@a{ss} {}",
                     flags, f"{{'sandbox-flags': <uint32 {share}>}}"], capture_output=True, text=True, timeout=30)
                answer = {"rc": r.returncode, "out": (r.stdout + r.stderr).strip()}
            elif word == "connect":
                name, color = rest.split()
                app = App("/tmp/.X11-unix/X0", name, name, int(color))
                answer = {"window": app.window}
            elif word == "glx":
                answer = {"glx": app.extension("GLX")}
            elif word == "shm":
                answer = {"attach": shm_attach(app)}
            elif word == "draws":
                answer = {"own": app.sees(app.color)}
            elif word == "others":
                color = int(rest.split()[1])
                answer = {"lists": rest.split()[0].encode() in app.texts(), "pictures": app.sees(color)}
            elif word == "text":
                app.text = rest
                answer = {}
            elif word == "pump":
                end = time.monotonic() + float(rest)
                while time.monotonic() < end:
                    app.pump()
                    time.sleep(0.02)
                answer = {"keys": app.keys, "pasted": app.pasted, "asked_for": gave}
            elif word == "clear":
                app.pump()
                app.keys.clear()
                app.pasted.clear()
                answer = {}
            else:
                answer = {"error": f"no command {word}"}
        except Exception as e:  # noqa: BLE001
            answer = {"error": f"{type(e).__name__}: {e}"}
        print("X11 " + json.dumps(answer), flush=True)


# ---------------------------------------------------------------- a Wayland program

class Wayland:
    """A window and the seat's clipboard, on the wire."""

    def __init__(self):
        self.s = socket.socket(socket.AF_UNIX)
        self.s.connect(os.path.join(os.environ["XDG_RUNTIME_DIR"], os.environ["WAYLAND_DISPLAY"]))
        self.buf, self.fds = b"", []
        self.next = 2
        self.handlers = {}
        self.serial = None
        self.offers, self.offer = {}, None
        self.source_text = None
        self.configured = False
        globals_ = {}
        registry = self.new()
        self.handlers[registry] = lambda op, body: op == 0 and globals_.update(
            {body[8:8 + struct.unpack_from("=I", body, 4)[0] - 1].decode(): struct.unpack_from("=I", body)[0]})
        self.send(1, 1, struct.pack("=I", registry))
        self.roundtrip()

        def bind(interface, version):
            new = self.new()
            name = interface.encode() + b"\0"
            self.send(registry, 0, struct.pack("=II", globals_[interface], len(name)) + name
                      + b"\0" * (-len(name) % 4) + struct.pack("=II", version, new))
            return new

        compositor, shm = bind("wl_compositor", 4), bind("wl_shm", 1)
        wm, seat, manager = bind("xdg_wm_base", 1), bind("wl_seat", 5), bind("wl_data_device_manager", 3)
        self.handlers[wm] = lambda op, body: self.send(wm, 3, body)
        keyboard = self.new()
        self.send(seat, 1, struct.pack("=I", keyboard))
        self.handlers[keyboard] = self.on_keyboard
        self.device, self.manager = self.new(), manager
        self.send(manager, 1, struct.pack("=II", self.device, seat))
        self.handlers[self.device] = self.on_device
        surface, xdg, top = self.new(), self.new(), self.new()
        self.send(compositor, 0, struct.pack("=I", surface))
        self.send(wm, 2, struct.pack("=II", xdg, surface))
        self.handlers[xdg] = lambda op, body: (self.send(xdg, 4, body), setattr(self, "configured", True))
        self.send(xdg, 1, struct.pack("=I", top))
        title = b"wayland-window\0"
        self.send(top, 2, struct.pack("=I", len(title)) + title + b"\0" * (-len(title) % 4))
        self.send(surface, 6)
        while not self.configured:
            self.pump(5)
        fd = os.memfd_create("x11-test")
        os.ftruncate(fd, 200 * 150 * 4)
        with mmap.mmap(fd, 200 * 150 * 4) as m:
            m.write(b"\x40\x80\x40\xff" * (200 * 150))
        pool, buffer = self.new(), self.new()
        self.send(shm, 0, struct.pack("=Ii", pool, 200 * 150 * 4), fds=[fd])
        os.close(fd)
        self.send(pool, 0, struct.pack("=IiiiiI", buffer, 0, 200, 150, 800, 1))
        self.send(surface, 1, struct.pack("=Iii", buffer, 0, 0))
        self.send(surface, 6)
        self.roundtrip()

    def new(self):
        self.next += 1
        return self.next - 1

    def send(self, obj, opcode, args=b"", fds=()):
        data = struct.pack("=II", obj, ((8 + len(args)) << 16) | opcode) + args
        ancillary = [(socket.SOL_SOCKET, socket.SCM_RIGHTS, array.array("i", fds))] if fds else []
        self.s.sendmsg([data], ancillary)

    def pump(self, seconds, until=lambda: False):
        end = time.monotonic() + seconds
        while not until():
            left = end - time.monotonic()
            if left <= 0 or not select.select([self.s], [], [], left)[0]:
                return
            chunk, ancillary, _, _ = self.s.recvmsg(65536, socket.CMSG_SPACE(64))
            if not chunk:
                raise OSError("the compositor closed the connection")
            for level, kind, data in ancillary:
                if level == socket.SOL_SOCKET and kind == socket.SCM_RIGHTS:
                    self.fds += array.array("i", data[:len(data) - len(data) % 4])
            self.buf += chunk
            while len(self.buf) >= 8:
                obj, second = struct.unpack_from("=II", self.buf)
                size = second >> 16
                if size < 8 or len(self.buf) < size:
                    break
                body, self.buf = self.buf[8:size], self.buf[size:]
                if obj == 1 and second & 0xffff == 0:
                    raise OSError(f"the compositor answered with an error: {body!r}")
                if obj in self.handlers:
                    self.handlers[obj](second & 0xffff, body)

    def roundtrip(self):
        done = []
        callback = self.new()
        self.handlers[callback] = lambda op, body: done.append(1)
        self.send(1, 0, struct.pack("=I", callback))
        self.pump(5, lambda: done)

    def on_keyboard(self, op, body):
        if op == 0:  # the keymap, with its file
            if self.fds:
                os.close(self.fds.pop(0))
        elif op == 1:
            self.serial = struct.unpack_from("=I", body)[0]

    def on_device(self, op, body):
        if op == 0:
            offer = struct.unpack("=I", body)[0]
            self.offers[offer] = []
            self.handlers[offer] = lambda o, b, offer=offer: o == 0 and self.offers[offer].append(
                b[4:4 + struct.unpack_from("=I", b)[0] - 1].decode())
        elif op == 5:
            self.offer = struct.unpack("=I", body)[0] or None

    def paste(self):
        self.pump(3, lambda: self.offer)
        self.roundtrip()
        if not self.offer:
            return None
        kind = next((m for m in (TEXT, "UTF8_STRING", "text/plain") if m in self.offers[self.offer]), None)
        if kind is None:
            return None
        read, write = os.pipe()
        name = kind.encode() + b"\0"
        self.send(self.offer, 1, struct.pack("=I", len(name)) + name + b"\0" * (-len(name) % 4), fds=[write])
        os.close(write)
        out = b""
        end = time.monotonic() + 5
        while time.monotonic() < end:
            self.pump(0.1)
            if select.select([read], [], [], 0)[0]:
                part = os.read(read, 4096)
                if not part:
                    break
                out += part
        os.close(read)
        return out.decode("utf-8", "replace")

    def copy(self, text):
        source = self.new()
        self.source_text = text
        self.send(self.manager, 0, struct.pack("=I", source))

        def on_source(op, body):
            if op == 1 and self.fds:  # send
                fd = self.fds.pop(0)
                os.write(fd, self.source_text.encode())
                os.close(fd)
        self.handlers[source] = on_source
        for kind in (TEXT, "text/plain", "UTF8_STRING"):
            name = kind.encode() + b"\0"
            self.send(source, 0, struct.pack("=I", len(name)) + name + b"\0" * (-len(name) % 4))
        self.send(self.device, 1, struct.pack("=II", source, self.serial or 0))
        self.roundtrip()


def wayland():
    w = None
    while True:
        if w is not None:
            w.pump(0.05)
        if not select.select([sys.stdin], [], [], 0.05)[0]:
            continue
        line = sys.stdin.readline()
        if not line:
            return
        word, _, rest = line.strip().partition(" ")
        try:
            if word == "connect":
                w = Wayland()
                answer = {}
            elif word == "paste":
                text = w.paste()
                answer = {"text": text, "offered": w.offers.get(w.offer)}
            elif word == "copy":
                w.pump(2, lambda: w.serial is not None)
                w.copy(rest)
                answer = {"serial": w.serial}
            else:
                answer = {"error": f"no command {word}"}
        except Exception as e:  # noqa: BLE001
            answer = {"error": f"{type(e).__name__}: {e}"}
        print("X11 " + json.dumps(answer), flush=True)


# ---------------------------------------------------------------- root's side

def run(cmd, timeout=600, env=None):
    r = subprocess.run(cmd, capture_output=True, text=True, timeout=timeout, env=env)
    return r.returncode, (r.stdout + r.stderr).strip()


def must(cmd, env=None, timeout=900):
    rc, out = run(["sh", "-c", cmd], env={**os.environ, **env} if env else None, timeout=timeout)
    if rc != 0:
        raise RuntimeError(f"{cmd}: {rc}: {out[-1500:]}")
    return out


class Person:
    def __init__(self, name):
        p = pwd.getpwnam(name)
        self.uid, self.home = p.pw_uid, p.pw_dir
        self.runtime = f"/run/user/{p.pw_uid}"
        self.drop = ["setpriv", f"--reuid={p.pw_uid}", f"--regid={p.pw_gid}", "--init-groups", "--"]
        self.env = {"PATH": "/usr/bin:/bin", "XDG_RUNTIME_DIR": self.runtime, "HOME": self.home,
                    "DBUS_SESSION_BUS_ADDRESS": f"unix:path={self.runtime}/bus"}

    def command(self, cmd):
        """CMD as a service of the person's manager: the session's environment."""
        return self.drop + ["systemd-run", "--user", "--wait", "--pipe", "--quiet", "--collect", "--", "sh", "-c", cmd]

    def run(self, cmd, timeout=600):
        return run(self.command(cmd), env=self.env, timeout=timeout)

    def must(self, cmd):
        rc, out = self.run(cmd)
        if rc != 0:
            raise RuntimeError(f"{cmd}: {rc}: {out[-1500:]}")
        return out

    def ask(self, **request):
        with socket.socket(socket.AF_UNIX) as s:
            s.settimeout(15)
            s.connect(f"{self.runtime}/{WAYLAND}.control")
            s.sendall((json.dumps(request) + "\n").encode())
            return json.loads(s.makefile("rb").readline())

    def windows(self):
        return self.ask(cmd="windows")["windows"]

    def window(self, word):
        return next((w for w in self.windows() if word in (w["title"] or "")), None)

    def front(self, word):
        """WORD's window in front; with no such window nothing happens, and the rows that need
        it fail by what they see."""
        w = until(lambda: self.window(word))
        if w:
            self.ask(cmd="test_focus", id=w["id"])
            until(lambda: (self.window(word) or {}).get("focused"))
            time.sleep(0.5)


class Talk:
    """An app, or the Wayland program, that answers one line for a command."""

    def __init__(self, person, command, name):
        self.errors = f"/run/x11-flatpak-{name}.err"
        with open(self.errors, "w") as err:
            self.p = subprocess.Popen(person.command(command), env=person.env, stdin=subprocess.PIPE,
                                      stdout=subprocess.PIPE, stderr=err)
        self.buf = b""

    def __call__(self, command, seconds=40):
        try:
            self.p.stdin.write((command + "\n").encode())
            self.p.stdin.flush()
        except OSError:
            return {"error": "it ended", "log": self.log()}
        end = time.monotonic() + seconds
        while True:
            while b"\n" in self.buf:
                line, self.buf = self.buf.split(b"\n", 1)
                if line.startswith(b"X11 "):
                    return json.loads(line[4:])
            left = end - time.monotonic()
            if left <= 0 or not select.select([self.p.stdout], [], [], left)[0]:
                return {"error": "no answer", "log": self.log()}
            chunk = os.read(self.p.stdout.fileno(), 65536)
            if not chunk:
                return {"error": "it ended", "log": self.log()}
            self.buf += chunk

    def log(self):
        with open(self.errors, errors="replace") as f:
            return f.read()[-1500:]

    def close(self):
        try:
            self.p.stdin.close()
            self.p.wait(30)
        except (OSError, subprocess.TimeoutExpired):
            self.p.kill()


def until(what, seconds=20):
    end = time.monotonic() + seconds
    while True:
        value = what()
        if value or time.monotonic() >= end:
            return value
        time.sleep(0.2)


def servers():
    """[(name, control group, pid)] of every X server's program there is."""
    found = []
    for pid in filter(str.isdigit, os.listdir("/proc")):
        try:
            with open(f"/proc/{pid}/comm") as f:
                name = f.read().strip()
            if name in ("Xwayland", "xwayland-satell"):
                with open(f"/proc/{pid}/cgroup") as f:
                    found.append((name, f.read().strip().split("::", 1)[1], pid))
        except OSError:
            pass
    return found


def scopes(person):
    """{app id: unit instance} of the apps that run: from their scopes' names."""
    _, out = person.run("systemctl --user list-units --no-legend --plain 'app-flatpak-*.scope'")
    found = {}
    for line in out.splitlines():
        unit = line.split()[0]
        instance = unit[len("app-flatpak-"):-len(".scope")]
        found[instance.rsplit("-", 1)[0].replace("\\x2d", "-")] = instance
    return found


def left(person):
    """What there is of any start's X server: processes, units, folders."""
    _, units = person.run("systemctl --user list-units --all --no-legend --plain 'rouge-x11*@*'")
    folder = f"{person.runtime}/rouge-x11"
    return {"servers": servers(), "units": [u.split()[0] for u in units.splitlines() if u.split()],
            "folders": sorted(os.listdir(folder)) if os.path.isdir(folder) else []}


def nothing(state):
    return not state["servers"] and not state["units"] and not state["folders"]


def no_window(person, which, answer):
    """What the units of an app that got no window say."""
    unit = shlex.quote(f"rouge-x11*@{scopes(person).get(APPS[which][0])}.*")
    SEEN["F35"][f"no window: {which}"] = {
        "answer": answer,
        "units": person.run(f"systemctl --user status --no-pager -l {unit}")[1][-2500:],
        "journal": person.run(f"journalctl --user -b --no-pager -o cat -n 30 -u {unit}")[1][-2500:]}


def attempt(what, part, *args):
    """A part that cannot go on fails as itself, and the next is tried."""
    try:
        part(*args)
    except Exception:  # noqa: BLE001
        check("F35", f"{what}: could not be tried", False)
        SEEN["F35"][f"{what}: traceback"] = traceback.format_exc()[-2000:]


def setup():
    must(f"rouge-accounts create {USER} --size {os.environ.get("X11_SIZE", "1G")}", {"NEWPASSWORD": PASSWORD})
    must(f"rouge-accounts signin {USER}", {"PASSWORD": PASSWORD})
    must(f"systemctl start user@{pwd.getpwnam(USER).pw_uid}.service")
    person = Person(USER)
    work = "/run/x11-flatpak"
    must(f"rm -rf {work}; mkdir -p -m 755 {work}; bash {HERE}/flatpak-repo.sh {work}/repo-dir net")
    repo = f"{work}/repo-dir"
    arch = must("flatpak --default-arch")
    key = must(f"GNUPGHOME={repo}/gnupg gpg --batch --with-colons --list-secret-keys | awk -F: '/^fpr:/ {{ print $10; exit }}'")
    for app, sockets in APPS.values():
        d = f"{work}/app"
        must(f"rm -rf {d}; mkdir -p {d}/files/bin {d}/export")
        shutil.copy(os.path.abspath(__file__), f"{d}/files/bin/x11app.py")
        shutil.copy(f"{HERE}/client.py", f"{d}/files/bin/client.py")
        with open(f"{d}/files/bin/start", "w") as f:
            f.write("#!/bin/sh\nexec python3 -B -u /app/bin/x11app.py app\n")
        os.chmod(f"{d}/files/bin/start", 0o755)
        with open(f"{d}/metadata", "w") as f:
            f.write(f"[Application]\nname={app}\nruntime=org.rouge.Test.Platform/{arch}/1\n"
                    f"sdk=org.rouge.Test.Platform/{arch}/1\ncommand=start\n\n[Context]\nsockets={sockets}\n"
                    + ("devices=dri;\n" if app in [APPS[c][0] for c in CARD] else "")
                    + "filesystems=~/files;\n")
        must(f"chmod -R a+rX {d}; flatpak build-export --gpg-sign={key} --gpg-homedir={repo}/gnupg {repo}/repo {d} stable")
    must(f"flatpak build-update-repo --gpg-sign={key} --gpg-homedir={repo}/gnupg {repo}/repo && chmod -R a+rX {repo}/repo {repo}/key.gpg")
    person.must(f"flatpak remote-add --user --gpg-import={repo}/key.gpg x11-test file://{repo}/repo")
    person.must("flatpak install --user -y --noninteractive x11-test " + " ".join(a for a, _ in APPS.values()))
    # The person's yes to their files, which the image asks about before a first start.
    spec = importlib.util.spec_from_file_location("fg", next(p for p in (f"{HERE}/flatpak-guest.py", f"{HERE}/fg.py")
                                                           if os.path.exists(p)))
    fg = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(fg)
    fg.allow(USER, *(a for a, _ in APPS.values()))
    shutil.copy(os.path.abspath(__file__), f"{work}/x11-flatpak-guest.py")
    os.chmod(f"{work}/x11-flatpak-guest.py", 0o644)
    person.must(f"systemd-run --user --unit=x11-compositor -E ROUGE_COMPOSITOR_TEST_INPUT=1 /usr/libexec/rouge-compositor "
                f"--headless --size 1280x800 --renderer pixman --socket {WAYLAND} --control --no-shell-folders")
    if not until(lambda: os.path.exists(f"{person.runtime}/{WAYLAND}.control")):
        raise RuntimeError("no compositor: " + person.run("journalctl --user -n 30 --no-pager -u x11-compositor")[1])
    person.must(f"systemctl --user set-environment WAYLAND_DISPLAY={WAYLAND}")
    return person, work


def start(person, which, options=""):
    app = APPS[which][0]
    return Talk(person, f"flatpak run --user {options} {app}", which)


def none_given(person, which, name, options=""):
    """An app that may not: no display, an empty folder, nothing made for it."""
    app = start(person, which, options)
    r = app("report")
    SEEN["F35"][name] = r
    check("F35", f"{name}: no DISPLAY, nothing at /tmp/.X11-unix, no folder of the sockets",
          "display" in r and r["display"] is None and r["xauthority"] is None and r["x11_dir"] == []
          and "rouge-x11" not in r["runtime_dir"] and nothing(left(person)))
    app.close()


def test(person, work):
    check("F35", "with no app running, no X process, unit or folder", nothing(left(person)))
    a = start(person, "A")
    r = a("report")
    SEEN["F35"]["A in its sandbox"] = r
    check("F35", "x11: DISPLAY is :0, and no authority file", r.get("display") == ":0" and r.get("xauthority") is None)
    check("F35", "x11: /tmp/.X11-unix holds its own socket and nothing else, read-only",
          r.get("x11_dir") == ["X0"] and r.get("made_in_x11_dir") is False)
    check("F35", "x11: the folder of the sockets is not in its sandbox", "rouge-x11" not in r.get("runtime_dir", ["rouge-x11"]))
    state = left(person)
    SEEN["F35"]["before the first connection"] = state
    check("F35", "no server before the app connects", state["servers"] == [] and state["folders"] != [])
    instance = scopes(person).get(APPS["A"][0])
    r = a(f"connect {WORDS['A']} {COLORS['A']}")
    window = until(lambda: (lambda w: w if w and w["mapped"] else None)(person.window(WORDS["A"])))
    SEEN["F35"]["A connected"] = {"answer": r, "window": window, "journal": person.run(
        f"journalctl --user -b --no-pager -o cat -n 30 -u {shlex.quote(f'rouge-x11@{instance}.service')}")[1]}
    if not window:
        no_window(person, "A", r)
    check("F35", "its window is in the compositor, as the app's", window and window["sandbox"] == {
        "engine": "org.flatpak", "app": APPS["A"][0], "instance": instance.rsplit("-", 1)[1]})
    check("F35", "it draws: its picture of its window has its color", a("draws").get("own") is True)
    state = left(person)
    check("F35", "a satellite and an Xwayland of its own, in its own unit",
          sorted(n for n, g, _ in state["servers"] if g.endswith(f"/rouge-x11@{instance}.service")) == ["Xwayland", "xwayland-satell"]
          and len(state["servers"]) == 2)
    r = a("shm")
    SEEN["F35"]["shared memory of the old kind"] = r
    check("F35", "the shared memory of the old kind is refused to it, and it goes on drawing",
          str(r.get("attach", "")).startswith("refused") and a("draws").get("own") is True)

    b = start(person, "B")
    r = b("report")
    SEEN["F35"]["B in its sandbox"] = r
    check("F35", "fallback-x11 without wayland: a server too", r.get("display") == ":0" and r.get("x11_dir") == ["X0"])
    r = b(f"connect {WORDS['B']} {COLORS['B']}")
    if not until(lambda: (person.window(WORDS["B"]) or {}).get("mapped")):
        no_window(person, "B", r)
    check("F35", "two apps, two servers", len(left(person)["servers"]) == 4)
    state = left(person)
    cards = {}
    for _, group, pid in state["servers"]:
        cards.setdefault(group.rsplit("/", 1)[1], []).append(os.path.exists(f"/proc/{pid}/root/dev/dri"))
    other = scopes(person).get(APPS["B"][0])
    SEEN["F35"]["the card"] = {"of the machine": os.path.exists("/dev/dri"), "seen by each server": cards}
    check("F35", "an app given the graphics card: its server has it",
          os.path.exists("/dev/dri") and cards.get(f"rouge-x11@{instance}.service") == [True, True])
    check("F35", "an app not given the graphics card: neither has its server",
          cards.get(f"rouge-x11-nocard@{other}.service") == [False, False])
    r = b("glx")
    SEEN["F35"]["GLX without the card"] = r
    check("F35", "an app not given the graphics card: its server still has GLX, to draw with in software",
          isinstance(r.get("glx"), int) and r["glx"] > 0)
    for app, other, mine in ((a, "B", "A"), (b, "A", "B")):
        r = app(f"others {WORDS[other]} {COLORS[other]}")
        SEEN["F35"][f"{mine} looks for {other}"] = r
        check("F35", f"{mine} neither lists nor pictures {other}'s window", r.get("lists") is False and r.get("pictures") is False)
    for front, app, other in (("B", b, a), ("A", a, b)):
        a("clear"), b("clear")
        person.front(WORDS[front])
        person.ask(cmd="test_key", code=30)
        got, not_got = app("pump 1.5"), other("pump 0.5")
        SEEN["F35"][f"a key with {front} in front"] = {"front": got, "other": not_got}
        check("F35", f"a key with {front} in front reaches {front} and not the other",
              30 in got.get("keys", []) and not_got.get("keys") == [])

    # F36: what is copied crosses, both ways, between an X11 app and a Wayland program.
    w = Talk(person, f"WAYLAND_DISPLAY={WAYLAND} exec python3 -B -u {work}/x11-flatpak-guest.py wayland", "wayland")
    b("text copied in an X11 app é")
    person.front(WORDS["B"])
    person.ask(cmd="test_key", code=KEY_C)
    b("pump 1")
    w("connect")
    person.front("wayland-window")
    # A program gets what is copied right after the person presses a key in it, and not before (T781).
    person.ask(cmd="test_key", code=KEY_V)
    r = w("paste")
    SEEN["F36"]["X11 to Wayland"] = r
    SEEN["F36"]["the X11 app, asked for its text"] = b("pump 1")
    SEEN["F36"]["its server's journal"] = person.run(
        f"journalctl --user -b --no-pager -o cat -n 15 -u {shlex.quote(f'rouge-x11-nocard@{scopes(person).get(APPS[chr(66)][0])}.service')}")[1]
    check("F36", "what an X11 app copies is pasted in a Wayland program", r.get("text") == "copied in an X11 app é")
    r = w("copy copied in a Wayland program é")
    SEEN["F36"]["Wayland copies"] = r
    a("clear")
    person.front(WORDS["A"])
    person.ask(cmd="test_key", code=KEY_V)
    end = time.monotonic() + 8
    pasted = []
    while time.monotonic() < end and not pasted:
        pasted = a("pump 0.3").get("pasted", [])
    SEEN["F36"]["Wayland to X11"] = pasted
    check("F36", "what a Wayland program copies is pasted in another X11 app", pasted == ["copied in a Wayland program é"])
    w.close()

    # A killed app leaves nothing, and the other goes on.
    person.must(f"systemctl --user kill --signal=SIGKILL {shlex.quote(f'app-flatpak-{instance}.scope')}")
    gone = until(lambda: (lambda s: s if not any(instance in x for x in s["folders"] + s["units"])
                          and not any(instance in g for _, g, _ in s["servers"]) else None)(left(person)), 15)
    SEEN["F35"]["after A was killed"] = left(person)
    check("F35", "a killed app leaves no server, unit or folder of its own", gone)
    check("F35", "the other app's server goes on", len(left(person)["servers"]) == 2 and b("draws").get("own") is True)
    a.close()
    person.run("systemctl --user stop " + shlex.quote(f"app-flatpak-{scopes(person).get(APPS['B'][0])}.scope"))
    b.close()
    check("F35", "with both gone, no X process, unit or folder", until(lambda: nothing(left(person)), 15))

    # What may not: none, by any way the ceiling names.
    none_given(person, "NONE", "no permission")
    none_given(person, "BOTH", "wayland and only fallback-x11")
    none_given(person, "A", "x11 taken away on the command line", "--nosocket=x11")
    person.must(f"flatpak override --user --nosocket=x11 {APPS['A'][0]}")
    none_given(person, "A", "x11 taken away by the person's override")
    person.must(f"flatpak override --user --reset {APPS['A'][0]}")
    none_given(person, "NONE", "asked by file system permissions and a DISPLAY of its own",
               "--filesystem=xdg-run/rouge-x11 --filesystem=/tmp/.X11-unix --filesystem=host "
               "--env=DISPLAY=:0 --env=XAUTHORITY=/tmp/x")

    none_given(person, "B", "fallback-x11 with x11 taken away on the command line", "--nosocket=x11")
    person.must(f"flatpak override --user --nosocket=x11 {APPS['B'][0]}")
    none_given(person, "B", "fallback-x11 with x11 taken away by the person's override")
    b = start(person, "B")
    b("report")
    child = spawned(person, b, 4, 1)
    SEEN["F35"]["a sub-sandbox of an app x11 was taken from"] = child
    check("F35", "a sub-sandbox of an app that x11 was taken from has none either",
          child is not None and child["display"] is None and child["x11_dir"] == [])
    end_spawned(person)
    b.close()
    person.must(f"flatpak override --user --reset {APPS['B'][0]}")
    attempt("the system's list", ceilings, person, work)
    attempt("sub-sandboxes", sub_sandboxes, person)
    attempt("a stopped socket", stopped_socket, person)

    # A server that cannot start: the app starts without X11, and the log says why.
    person.must("systemctl --user mask --runtime rouge-x11@.socket")
    app = start(person, "A")
    r = app("report")
    SEEN["F35"]["the socket unit masked"] = {"inside": r, "log": app.log()}
    check("F35", "a server that cannot start: the app starts without DISPLAY and socket, and the log says why",
          "display" in r and r["display"] is None and r["x11_dir"] == [] and f"No X11 for {APPS['A'][0]}" in app.log())
    check("F35", "a server that cannot start leaves no folder", left(person)["folders"] == [])
    app.close()
    person.must("systemctl --user unmask --runtime rouge-x11@.socket")


    # A service manager that does not do its part, in each way it may: the app
    # starts all the same, without X11, soon, and nothing is left.
    dropin = f"{person.runtime}/systemd/user/rouge-x11@.socket.d"
    person.must(f"mkdir -p {dropin} && printf '[Socket]\\nExecStartPre=/usr/bin/sleep 60\\n' > {dropin}/50-test.conf"
                " && systemctl --user daemon-reload")
    attempt("the socket's start never ends", without, person, "the socket's start never ends")
    attempt("the connection is closed while the start is waited for", without, person, "the connection is closed while the start is waited for", work, "cut")
    person.must(f"rm -r {dropin} && systemctl --user daemon-reload")
    attempt("the units are not there", without, person, "the units are not there", work, "missing")
    attempt("the manager goes as it is asked", without, person, "the manager goes as it is asked", work, "gone")
    attempt("the manager never answers what is asked", without, person, "the manager never answers what is asked", work, "never")
    attempt("the manager never answers the connection", without, person, "the manager never answers the connection", work, "silent")
    _, kind = person.run("systemctl --user show -p Type --value rouge-x11@any.service")
    check("F35", "the server's start counts until its program runs", kind == "exec")


def clean(person):
    """What a row that failed may leave, so that the next is judged by itself."""
    person.run("systemctl --user stop 'rouge-x11*@*'; systemctl --user reset-failed 'rouge-x11*@*'; "
               f"rm -rf {person.runtime}/rouge-x11/*")


def without(person, what, work=None, how=None):
    manager = None
    if how:
        manager = Talk(person, f"exec python3 -B -u {work}/x11-flatpak-guest.py manager {how}", "manager")
        if manager("ready") != {}:
            raise RuntimeError(f"no stand-in: {manager.log()}")
    began = time.monotonic()
    app = start(person, "A")
    r = app("report")
    took = round(time.monotonic() - began, 1)
    folders = left(person)["folders"]
    SEEN["F35"][what] = {"inside": r, "seconds": took, "folders": folders, "log": app.log()}
    check("F35", f"{what}: the app starts without X11, within {STARTS_IN} s, and the log says why",
          "display" in r and r["display"] is None and r["x11_dir"] == [] and took < STARTS_IN
          and f"No X11 for {APPS['A'][0]}" in app.log())
    check("F35", f"{what}: no folder is left", folders == [])
    if manager:
        manager.close()
    app.close()
    clean(person)


def sleepers():
    """The waiting programs of sub-sandboxes, from outside."""
    found = []
    for pid in filter(str.isdigit, os.listdir("/proc")):
        try:
            with open(f"/proc/{pid}/cmdline", "rb") as f:
                args = f.read().split(b"\0")
            if any(f"time.sleep({SPAWNED})".encode() in a for a in args) and os.path.exists(f"/proc/{pid}/root/.flatpak-info") \
                    and os.path.basename(args[0]).startswith(b"python"):
                found.append(pid)
        except OSError:
            pass
    return found


def spawned(person, app, flags, share):
    """What a sub-sandbox that `app` starts has of X11, or None if none started."""
    answer = app(f"spawn {flags} {share}")
    pids = until(sleepers)
    if not pids:
        SEEN["F35"].setdefault("spawns that did not start", []).append(answer)
        return None
    root = f"/proc/{pids[0]}/root/tmp/.X11-unix"
    with open(f"/proc/{pids[0]}/environ", "rb") as f:
        env = dict(e.split(b"=", 1) for e in f.read().split(b"\0") if b"=" in e)
    listing = sorted(os.listdir(root))
    return {"display": env.get(b"DISPLAY", b"").decode() or None, "x11_dir": listing,
            "x0": os.stat(f"{root}/X0").st_ino if "X0" in listing else None}


def end_spawned(person):
    for pid in sleepers():
        try:
            os.kill(int(pid), 9)
        except OSError:
            pass
    until(lambda: not sleepers())


def sub_sandboxes(person):
    """A copy of an app, and one with fewer rights: a server of its own, or none, never the parent's."""
    a = start(person, "A")
    parent = a("report")
    for what, flags, share in (("a copy", 0, 0), ("a sandboxed copy that shares the display", 4, 1),
                               ("a sandboxed copy that shares nothing", 4, 0)):
        child = spawned(person, a, flags, share)
        SEEN["F35"][f"{what}, started through the portal"] = {"parent": parent, "child": child}
        own = child is not None and child["display"] == ":0" and child["x11_dir"] == ["X0"] and child["x0"] != parent.get("x0")
        none = child is not None and child["display"] is None and child["x11_dir"] == []
        check("F35", f"{what}: a server of its own or none, never the parent's",
              parent.get("x0") is not None and (none if (flags, share) == (4, 0) else own or none))
        end_spawned(person)
    a.close()
    check("F35", "after the sub-sandboxes, no X process, unit or folder", until(lambda: nothing(left(person)), 15))


def ceilings(person, work):
    """The system's list gives x11 and fallback-x11 only as a pair: without x11 neither gives any."""
    with open(CEILING) as f:
        lines = f.read().splitlines(True)
    for gone, a_gets in (("x11", False), ("fallback-x11", True)):
        path = f"{work}/ceiling-without-{gone}"
        with open(path, "w") as f:
            f.writelines(line for line in lines if line.strip() != f"socket {gone}")
        os.chmod(path, 0o644)
        must(f"mount --bind {path} {CEILING}")
        try:
            none_given(person, "B", f"fallback-x11 under a system list without {gone}")
            app = start(person, "A")
            r = app("report")
            SEEN["F35"][f"A under a system list without {gone}"] = r
            check("F35", f"a system list without {gone}: an app with x11 gets {'a server' if a_gets else 'none'}",
                  r.get("display") == (":0" if a_gets else None) and "x11_dir" in r)
            app.close()
            until(lambda: nothing(left(person)), 15)
        finally:
            must(f"umount {CEILING}")


def stopped_socket(person):
    a = start(person, "A")
    a("report")
    instance = scopes(person).get(APPS["A"][0])
    a(f"connect {WORDS['A']} {COLORS['A']}")
    until(lambda: len(left(person)["servers"]) == 2)
    person.run("systemctl --user stop " + shlex.quote(f"rouge-x11@{instance}.socket"))
    gone = until(lambda: not left(person)["servers"], 10)
    SEEN["F35"]["after its socket was stopped"] = left(person)
    check("F35", "a server whose socket is stopped ends with it", gone)
    a.close()
    until(lambda: nothing(left(person)), 15)
    clean(person)


# ---------------------------------------------------------------- the manager that does not do its part

def manager(how):
    """In front of the person's service manager: what every program says goes through, but for
    what Flatpak says about an X server."""
    path = f"{os.environ['XDG_RUNTIME_DIR']}/systemd/private"
    os.rename(path, path + ".real")
    server = socket.socket(socket.AF_UNIX)
    server.bind(path)
    server.listen(64)
    peers, cut, count, held = {}, set(), {}, []

    def close(one):
        other = peers.pop(one, None)
        if other is not None:
            peers.pop(other, None)
            other.close()
        one.close()

    try:
        flatpaks = set()
        while True:
            ready = select.select([sys.stdin, server, *peers], [], [])[0]
            for s in ready:
                if s is sys.stdin:
                    if not sys.stdin.readline():
                        return
                    print("X11 {}", flush=True)
                elif s is server:
                    client = server.accept()[0]
                    pid = struct.unpack("3i", client.getsockopt(socket.SOL_SOCKET, socket.SO_PEERCRED, 12))[0]
                    with open(f"/proc/{pid}/comm") as f:
                        flatpak = f.read().strip() == "flatpak"
                    count[pid] = count.get(pid, 0) + 1
                    # A start's first connection makes its scope, its second asks for the server.
                    if flatpak and how == "silent" and count[pid] > 1:
                        held.append(client)
                        continue
                    upstream = socket.socket(socket.AF_UNIX)
                    upstream.connect(path + ".real")
                    peers[client], peers[upstream] = upstream, client
                    if flatpak:
                        flatpaks.add(client)
                elif s in peers:
                    other = peers[s]
                    try:
                        data = s.recv(65536)
                        if data and s in flatpaks and b"rouge-x11" in data:
                            if how == "never":
                                continue
                            if how == "gone":
                                data = b""
                            elif how == "missing":
                                data = data.replace(b"rouge-x11", b"rouge-y11")
                            elif how == "cut":
                                cut.add(other)
                        if data:
                            other.sendall(data)
                    except OSError:
                        data = b""
                    # The answer has gone through: now the connection ends.
                    if not data or s in cut:
                        cut.discard(s)
                        flatpaks.discard(s)
                        flatpaks.discard(other)
                        close(s)
    finally:
        os.rename(path + ".real", path)


def main():
    if sys.argv[1:] == ["app"]:
        return in_sandbox()
    if sys.argv[1:] == ["wayland"]:
        return wayland()
    if sys.argv[1:2] == ["manager"]:
        return manager(sys.argv[2])
    try:
        person, work = setup()
        test(person, work)
    except Exception:  # noqa: BLE001
        for name in CHECKS:
            check(name, "the test ran", False)
            SEEN[name]["traceback"] = traceback.format_exc()[-3000:]
    print(json.dumps({name: {"checks": CHECKS[name], "seen": SEEN[name]} for name in CHECKS}))


if __name__ == "__main__":
    main()
