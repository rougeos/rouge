#!/usr/bin/env python3
"""T2872, T2916, T507: the installed Terminal of a TEST image, driven by the machine's
keyboard and pointer. A trial for a branch, not a check of the suite.

    drive.py x86 DISK.raw KEYS_DIR OUT PART...
    drive.py arm MACHINE_DIR OUT PART...     (MACHINE_DIR from `os/tools/mac-vm make`, never started)

PART: main, close, cut, offline, resize. Every line `CHECK pass|FAIL name | detail` is the result."""
import base64
import contextlib
import importlib.machinery
import importlib.util
import json
import os
import random
import re
import shutil
import socket
import subprocess
import sys
import tempfile
import time
from pathlib import Path
from types import SimpleNamespace

ROOT = Path(__file__).resolve().parents[3]
sys.path[:0] = [str(ROOT / "os/tools"), str(ROOT / "os/tests")]
import integrity_lib as lib  # noqa: E402
from integrity_play import G7_SHELL_KEYS, G7_SPELLING, G7_WINDOWS  # noqa: E402

APP, SETTINGS = "com.rougeos.Terminal", "com.rougeos.Settings"
TREE = r"""import json, socket, sys
s = socket.socket(socket.AF_UNIX); s.settimeout(15); s.connect(sys.argv[1])
s.sendall(b'{"op":"tree"}\n'); d = b""
while not d.endswith(b"\n"):
    c = s.recv(65536)
    if not c: break
    d += c
out = []
def kids(n):
    return (n.get("children") or []), (n.get("tree") or []), (n.get("accessibility") or [])
def texts(n, into):
    if isinstance(n, list):
        for c in n: texts(c, into)
    elif isinstance(n, dict):
        for k in ("label", "value", "name", "text", "description"):
            v = n.get(k)
            if isinstance(v, (str, int, float)) and v != "" and v not in into: into.append(v)
        for c in kids(n): texts(c, into)
def walk(n):
    if isinstance(n, list):
        for c in n: walk(c)
    elif isinstance(n, dict):
        i = str(n.get("id"))
        if i.startswith(("terminal", "settings")):
            e = {k: n.get(k) for k in ("id", "label", "bounds", "states", "value")}
            if i.startswith(("terminal-download", "terminal-environment-", "terminal-error", "terminal-empty", "terminal-loading", "settings-development")):
                e["texts"] = []; texts(n, e["texts"])
            out.append(e)
        for c in kids(n): walk(c)
walk(json.loads(d).get("ok"))
print(json.dumps(out))
"""
GREEN = (46, 167, 109)
PINK = (183, 55, 155)
results = []


def check(name, good, detail=""):
    results.append(bool(good))
    print(f"CHECK {'pass' if good else 'FAIL'} {name} | {str(detail)[:900]}", flush=True)
    return bool(good)


def say(*words):
    print("note:", *words, flush=True)


def wait_for(ok, seconds=30, every=0.5):
    end = time.time() + seconds
    while True:
        got = ok()
        if got or time.time() >= end:
            return got
        time.sleep(every)


class Box:
    def __init__(self, v, qsock, out):
        self.v, self.qsock, self.out = v, qsock, out
        self.password = f"t-{random.getrandbits(32):08x}"
        self.u, self.uid, self.mgr, self.folder, self.env = "s1", "", "", "", ""
        self.command_key = False  # which key the person chose for shortcuts

    # ---- the guest
    def put(self, path, data, owner=True, mode="644"):
        text = base64.b64encode(data).decode()
        self.v.run(f": > {path}.b64")
        for i in range(0, len(text), 3000):
            self.v.run(f"printf %s '{text[i:i + 3000]}' >> {path}.b64")
        self.v.run(f"base64 -d {path}.b64 > {path} && rm {path}.b64 && chmod {mode} {path}"
                   + (f" && chown {self.uid}:{self.gid} {path}" if owner else ""), check=True)

    def read(self, name):
        """The exact bytes of a file of the environment's folder; None if it is not there."""
        rc, o = self.v.run(f"test -e {self.folder}/{name} && base64 -w0 {self.folder}/{name}; echo \" rc=$?\"")
        m = re.search(r"([A-Za-z0-9+/=]*) rc=0\s*$", o)
        return base64.b64decode(m[1]) if m else None

    def guest(self, what, variables="", timeout=300):
        _, o = self.v.run(f"{self.mgr} systemd-run --user --quiet --collect --pipe --wait --expand-environment=no {variables} "
                          f"python3 -I /run/g7/terminal-guest.py {what} 2>&1 | tail -1 | cut -c1-6000", timeout=timeout)
        try:
            return json.loads(o.strip().splitlines()[-1])
        except (ValueError, IndexError):
            return {"error": o.strip()[-600:]}

    def windows(self, app=None):
        _, o = self.v.run(f"{self.mgr} python3 /run/g7/windows.py 2>&1 | tail -1", timeout=60)
        try:
            ws = json.loads(o.strip().splitlines()[-1])
        except (ValueError, IndexError):
            return []
        return [w for w in ws if not app or (((w.get("sandbox") or {}).get("app") == app or w.get("app_id") == app) and w.get("mapped"))]

    def frame(self, app=APP):
        w = self.windows(app)
        return (w[0].get("frame") or w[0]) if w else None

    def sock(self, app):
        return f"/run/user/{self.uid}/app/{app}/inspect.sock"

    def nodes(self, app=APP):
        _, o = self.v.run(f"{self.mgr} python3 /run/g7/tree.py {self.sock(app)} 2>&1 | tail -1", timeout=60)
        try:
            return {n["id"]: n for n in json.loads(o.strip().splitlines()[-1])}
        except (ValueError, IndexError):
            return {}

    # ---- the machine's keyboard and pointer
    def qmp(self, steps, pause=0.012):
        s = socket.socket(socket.AF_UNIX)
        s.settimeout(30)
        s.connect(self.qsock)
        with contextlib.closing(s), s.makefile("rw") as f:
            f.readline()
            for c in [{"execute": "qmp_capabilities"}] + [{"execute": "input-send-event", "arguments": {"events": e}} for e in steps]:
                f.write(json.dumps(c) + "\n")
                f.flush()
                while not {"return", "error"} & json.loads(f.readline()).keys():
                    pass
                time.sleep(pause)

    @staticmethod
    def key(k, down):
        return [{"type": "key", "data": {"down": down, "key": {"type": "qcode", "data": k}}}]

    def chord(self, *keys):
        self.qmp([self.key(k, True) for k in keys] + [self.key(k, False) for k in reversed(keys)], 0.03)
        time.sleep(0.15)

    def type(self, text, enter=False):
        table = {**G7_SHELL_KEYS, ".": ("dot",), "/": ("slash",), "-": ("minus",), "_": ("shift", "minus"), "?": ("shift", "slash"), "+": ("shift", "equal")}
        steps = []
        for ch in text + ("\n" if enter else ""):
            names = ("ret",) if ch == "\n" else table.get(ch) or (("shift", ch.lower()) if ch.isupper() else (ch,))
            steps += [self.key(k, True) for k in names] + [self.key(k, False) for k in reversed(names)]
        self.qmp(steps)

    def line(self, text):
        self.type(text, True)
        time.sleep(0.4)

    def end_input(self):
        """Control-D twice: ends a cat whether or not its last line has a line break."""
        self.chord("ctrl", "d")
        self.chord("ctrl", "d")
        time.sleep(0.4)

    def at(self, x, y):
        return [{"type": "abs", "data": {"axis": a, "value": round(c * 32767 / (n - 1))}}
                for a, c, n in (("x", x, 1280), ("y", y, 800))]

    @staticmethod
    def button(down, name="left"):
        return [{"type": "btn", "data": {"down": down, "button": name}}]

    def click(self, x, y, shift=False):
        steps = [self.at(x, y), self.button(True), self.button(False)]
        if shift:
            steps = [self.key("shift", True), *steps, self.key("shift", False)]
        self.qmp(steps, 0.05)
        time.sleep(0.3)

    def drag(self, start, end):
        self.qmp([self.at(*start), self.button(True),
                  self.at(start[0] + 1, start[1]), self.at(start[0] + 3, start[1]),
                  *[self.at(*(s + (e - s) * i / 4 for s, e in zip(start, end))) for i in range(1, 5)],
                  self.button(False)], 0.03)
        time.sleep(0.3)

    def wheel(self, x, y, up, times):
        name = "wheel-up" if up else "wheel-down"
        self.qmp([self.at(x, y)] + [s for _ in range(times) for s in (self.button(True, name), self.button(False, name))], 0.02)
        time.sleep(0.5)

    def press_node(self, node, app=APP):
        """A real press in the middle of a node of the app's tree."""
        f, n = self.frame(app), self.nodes(app).get(node)
        if not f or not n:
            say("no node to press", node, f, n)
            return False
        x, y, w, h = n["bounds"]
        self.click(f["x"] + x + w / 2, f["y"] + y + h / 2)
        return True

    def shot(self, name):
        return lib.screendump(self.qsock, name)

    def pixels(self, name, rgb):
        """The box (left, top, right, bottom) of the screen's pixels of that colour."""
        w, h, data = self.shot(name)
        want, xs, ys, i = bytes(rgb), [], [], 0
        while (i := data.find(want, i)) >= 0:
            if i % 3 == 0:
                y, x = divmod(i // 3, w)
                xs.append(x)
                ys.append(y)
            i += 1
        return (min(xs), min(ys), max(xs) + 1, max(ys) + 1) if xs else None

    # ---- the desktop
    def boot(self):
        v = self.v
        v.start()
        v.login(300)
        v.run("mkdir -p /run/g7 && chmod 755 /run/g7", check=True)
        say("image:", v.run("uname -m; getconf PAGE_SIZE; cat /usr/lib/rouge/kit/source-commit; "
                            "flatpak info --system --installation=rouge com.rougeos.Terminal 2>&1 | grep -iE 'commit|branch|date'; "
                            "grep -E '^(IMAGE_VERSION|VERSION_ID|BUILD_ID)=' /etc/os-release; fc-list 2>/dev/null | grep -ic commitmono")[1].replace("\n", " "))
        for name, text in (("windows.py", G7_WINDOWS), ("spelling.py", G7_SPELLING), ("tree.py", TREE)):
            self.put(f"/run/g7/{name}", text.encode(), owner=False)
        lib.push_file(v, str(ROOT / "os/tests/terminal-guest.py"), "/run/g7/terminal-guest.py")
        v.run("chmod 644 /run/g7/terminal-guest.py")
        u = self.u
        # Nothing these two print is shown.
        rc, o = v.run(f"NEWPASSWORD='{self.password}' rouge-accounts create {u} --size 12G >/dev/null 2>&1; echo made=$?", timeout=300)
        made = re.findall(r"made=\d+", o)
        self.uid, self.gid = v.run(f"id -u {u}; id -g {u}")[1].split()[:2]
        self.mgr = (f"setpriv --reuid={self.uid} --regid={self.gid} --init-groups -- env -i PATH=/usr/bin:/bin "
                    f"HOME=/home/{u} XDG_RUNTIME_DIR=/run/user/{self.uid} DBUS_SESSION_BUS_ADDRESS=unix:path=/run/user/{self.uid}/bus LANG=en_US.UTF-8")
        rc2, o2 = v.run(f"PASSWORD='{self.password}' rouge-accounts signin {u} >/dev/null 2>&1; echo signin=$?; "
                        f"rouge-session start {u} >/run/g7/start 2>&1; echo start=$?", timeout=600)
        say("account", made, re.findall(r"(?:signin|start)=\d+", o2))
        wait_for(lambda: self.windows(), 120, 2)
        time.sleep(8)
        self.shot("signed-in")
        say("windows at sign-in", [(w.get("app_id"), w.get("title")) for w in self.windows()])
        # The session's own windows, out of the way: a press beside ours raises no other.
        v.run(f"{self.mgr} systemctl --user stop 'app-com.rougeos.Demo@*.service' 'app-com.rougeos.Tasks@*.service'")
        v.run(f"rouge-accounts admin {u} on >/dev/null 2>&1")
        self.folder = f"/home/{u}/user/Projects"

    def records(self):
        """The person's environments, read from the files: a call of List would make the first."""
        _, o = self.v.run(f"ls /home/{self.u}/config/environments 2>/dev/null | tr '\\n' ' '")
        return [n for n in o.split() if re.fullmatch(r"[0-9a-f]{12}", n)]

    def developer_mode(self, by_settings):
        how = "the Accounts service, as Settings calls it"
        if by_settings:
            opened = self.launch(SETTINGS, "settings")
            nodes = lambda: self.nodes(SETTINGS)
            area = opened and wait_for(lambda: "settings-area-account" in nodes(), 40, 1)
            if area:
                self.press_node("settings-area-account", SETTINGS)
                if wait_for(lambda: "settings-developer-mode" in nodes(), 30, 1):
                    time.sleep(1)
                    self.press_node("settings-developer-mode", SETTINGS)
                    if wait_for(lambda: "settings-developer-password" in nodes(), 20, 1):
                        time.sleep(1)
                        self.shot("settings-turn-on")
                        self.type(self.password, True)
                        if wait_for(lambda: self.records(), 40, 2):
                            how = "Settings, by the pointer and the keyboard"
                            time.sleep(3)
                            self.shot("settings-on")
                            say("Settings says", (nodes().get("settings-development") or {}).get("texts"))
            if how.startswith("the Accounts"):
                self.shot("settings-not-driven")
                say("Settings could not be driven; opened", opened, sorted(nodes())[:30], "windows", [(w.get("app_id"), w.get("title")) for w in self.windows()])
                # Without the inspection socket, as a person opens it: does it open at all?
                self.chord("esc")
                time.sleep(1)
                self.chord("meta_l", "spc")
                time.sleep(1.5)
                self.type("settings")
                time.sleep(1.5)
                self.chord("ret")
                time.sleep(15)
                self.shot("settings-plain")
                say("plain Settings: windows", [(w.get("app_id"), w.get("title")) for w in self.windows()],
                    self.v.run(f"journalctl -b _UID={self.uid} -o cat --no-pager | grep -i settings | tail -8")[1][-1500:])
                self.chord("esc")
            self.v.run(f"{self.mgr} flatpak kill {SETTINGS} 2>&1")
            time.sleep(3)
            say("windows after Settings", [w.get("app_id") for w in self.windows()])
        if not self.records():
            self.guest("dev-on", f"--setenv=PW='{self.password}'")
        got = wait_for(lambda: self.records(), 30, 2)
        say("Developer Mode turned on by", how)
        if not check("first: Developer Mode on makes one environment", got and len(got) == 1, got):
            raise SystemExit(1)
        self.env = got[0]
        say("record", self.v.run(f"cat /home/{self.u}/config/environments/{self.env}/environment.json; echo; "
                                 f"ls /home/{self.u}/config/environments/{self.env}")[1].replace("\n", " ")[:600])

    def launch(self, app, typed):
        # The socket's folder first: an app that is not sandboxed may have none.
        self.v.run(f"install -d -o {self.uid} -g {self.gid} -m 700 /run/user/{self.uid}/app /run/user/{self.uid}/app/{app}")
        self.v.run(f"{self.mgr} systemctl --user set-environment KIT_INSPECT={self.sock(app)}")
        self.chord("meta_l", "spc")
        time.sleep(1.5)
        self.type(typed)
        time.sleep(1.5)
        self.chord("ret")
        got = wait_for(lambda: any(w.get("focused") for w in self.windows(app)), 90, 1)
        self.v.run(f"{self.mgr} systemctl --user unset-environment KIT_INSPECT")
        time.sleep(2)
        return bool(got)

    def gone(self, app=APP):
        return not self.windows(app) and app not in self.v.run(f"{self.mgr} flatpak ps --columns=application")[1]

    def close(self):
        self.chord("meta_l" if self.command_key else "ctrl", "shift", "w")
        return wait_for(lambda: self.gone(), 45, 1)

    def screens(self):
        return [m[1] for k in self.nodes() if (m := re.fullmatch(r"terminal-screen-([0-9a-f]+)", k))]

    def set_key(self, command):
        """The person's key for shortcuts, as the file Settings writes."""
        self.v.run(f"{self.mgr} mkdir -p /home/{self.u}/config/desktop")
        self.put(f"/home/{self.u}/config/desktop/keyboard.json",
                 json.dumps({"shortcutKey": "command" if command else "control"}).encode() + b"\n")
        self.command_key = command
        time.sleep(3)

    def start_terminal(self, dev=True):
        """For the parts that are not about the first download: one press, and wait for the shell."""
        if dev:
            self.developer_mode(False)
        opened = self.launch(APP, "terminal")
        press = f"terminal-new-{self.env}"
        offered = opened and wait_for(lambda: press in self.nodes(), 60, 1)
        if offered:
            self.press_node(press)
        started = offered and wait_for(lambda: len(self.screens()) == 1, 900, 5)
        if not check("setup: Terminal opens from the launcher and starts a shell", started, sorted(self.nodes())[:12]):
            self.shot("no-shell")
            raise SystemExit(1)
        time.sleep(3)
        if not check("setup: typed text reaches the shell", self.listen(), ""):
            self.shot("not-listening")
            raise SystemExit(1)
        self.line("IGNOREEOF=20;set +m")

    # ---- the network, as the machine's cable
    def cable(self, up):
        self.v.qmp("set_link", name="n0", up=up)
        time.sleep(1)
        say("cable", "in" if up else "out", "carrier", self.v.run("cat /sys/class/net/e*/carrier 2>&1 | tr '\\n' ' '")[1].strip())

    def slow(self, mbit):
        """What arrives is held to `mbit`, so that a download has a middle."""
        _, o = self.v.run("i=$(ip -o route show default | sed -n 's/.* dev \\([^ ]*\\).*/\\1/p' | head -1); echo if=$i; "
                          "tc qdisc add dev $i handle ffff: ingress 2>&1; "
                          f"tc filter add dev $i parent ffff: protocol all u32 match u32 0 0 police rate {mbit}mbit burst 256k drop 2>&1; echo tc=$?")
        say("network slowed to", mbit, "Mbit/s:", o.replace("\n", " "))

    def setup_state(self):
        """What the service says of the image, read beside the window."""
        got = self.guest("list")
        try:
            return [(e.get("name"), e.get("state"), e.get("setup")) for e in got["parameters"]["environments"]]
        except (KeyError, TypeError):
            return str(got)[:300]

    def look(self):
        n = self.nodes()
        def said(prefix):
            return [v for k, e in sorted(n.items()) if k.startswith(prefix) for v in (e.get("label"), e.get("value")) if v not in (None, "")]
        spin = n.get("terminal-download") or {}
        err = n.get("terminal-error") or {}
        return {"row": said("terminal-download-row"), "ring": spin.get("value") if spin else "none", "env": said(f"terminal-environment-{self.env}"),
                "notice": err.get("texts"), "screen": bool(self.screens_of(n)),
                "window": bool(n)}

    @staticmethod
    def screens_of(n):
        return [m[1] for k in n if (m := re.fullmatch(r"terminal-screen-([0-9a-f]+)", k))]

    def follow(self, tag, seconds, until=None, service=True):
        """What the window says, each change with its time."""
        began, last, shots, seen = time.time(), None, 0, []
        while time.time() - began < seconds:
            got = self.look()
            t = round(time.time() - began, 1)
            if got != last:
                say(f"{tag} +{t}s window", got, *(["service", self.setup_state()] if service else []))
                if shots < 12:
                    shots += 1
                    self.shot(f"{tag}-{shots:02d}-{int(t)}s")
                last = got
                seen.append((t, got))
            if until and until(got):
                return seen, True
            time.sleep(1.5)
        say(f"{tag}: after {seconds}s the window says", last, "service", self.setup_state())
        self.shot(f"{tag}-end")
        return seen, False

    def listen(self, mark="ready"):
        """Typed text before a window is attached is lost: type until a file shows it."""
        name = f"{mark}{random.getrandbits(20)}"

        def typed():
            self.chord("ctrl", "u")
            self.line(f":>{name}")
            time.sleep(0.6)
            return self.read(name) is not None
        return bool(wait_for(typed, 60))

    # ---- shell files
    def script(self, name, text):
        self.put(f"{self.folder}/{name}", text.encode())

    def colour_line(self, rgb, text):
        return f"\\033[48;2;{';'.join(map(str, rgb))}m{text}\\033[0m"

    def measure(self):
        """The cell's size and the text's place in the window, from a marked first cell."""
        self.script("m", f"printf '\\033[H\\033[2J{self.colour_line(PINK, ' ')}\\n'\n")
        self.line(". ./m")
        time.sleep(1)
        box = wait_for(lambda: self.pixels("measure", PINK), 15)
        f, n = self.frame(), self.nodes()[f"terminal-screen-{self.screens()[0]}"]
        if not check("setup: the terminal's grid is found on the screen", box, box):
            raise SystemExit(1)
        self.cw, self.ch = box[2] - box[0], box[3] - box[1]
        self.off = (box[0] - f["x"] - n["bounds"][0], box[1] - f["y"] - n["bounds"][1])
        say("cell", self.cw, self.ch, "text inset", self.off, "frame", f, "pane", n["bounds"])

    def pane(self, session=None):
        """The screen's rectangle of a pane's text on the screen."""
        f, n = self.frame(), self.nodes()[f"terminal-screen-{session or self.screens()[0]}"]
        x, y, w, h = n["bounds"]
        return f["x"] + x + self.off[0], f["y"] + y + self.off[1], f["x"] + x + w, f["y"] + y + h

    def clip(self, text):
        """`text` on the desktop's clipboard, by the shell's own OSC 52."""
        self.script("c", f"printf '\\033]52;c;{base64.b64encode(text.encode()).decode()}\\a'\n")
        self.line(". ./c")
        time.sleep(0.8)

    def dialog(self, seconds=6):
        return bool(wait_for(lambda: "terminal-paste" in self.nodes(), seconds, 0.5))

    def copy_all(self):
        """All the history to the clipboard: Shift-Home, a press at the first cell, Shift-End, a
        Shift press at the last, then Control-C."""
        left, top, right, bottom = self.pane()
        self.chord("shift", "home")
        time.sleep(0.5)
        self.drag((left + 1, top + self.ch / 2), (left + 2 * self.cw + 2, top + self.ch / 2))
        self.chord("shift", "end")
        time.sleep(0.5)
        left, top, right, bottom = self.pane()
        self.click(right - 4, bottom - 4, shift=True)
        self.chord("ctrl", "c")
        time.sleep(0.8)

    def history(self, name):
        """The history's text, through the clipboard into a file."""
        self.copy_all()
        self.script("g", 'stty -echo; cat >"$1"; stty echo\n')
        self.line(f". ./g {name}")
        time.sleep(0.5)
        self.chord("ctrl", "v")
        if self.dialog():
            self.press_node("terminal-paste-confirm")
        time.sleep(1.5)
        self.end_input()
        time.sleep(0.5)
        data = self.read(name) or b""
        with open(os.path.join(self.out, f"history-{name}.txt"), "wb") as f:
            f.write(data)
        return data.decode("utf-8", "replace").split("\n")


def numbered(lines):
    return [l for l in lines if l.startswith("row-")]


def prefix_same(first, then):
    """Every line of `first`, up to its last numbered line, is at the same place in `then`."""
    end = max((i for i, l in enumerate(first) if l.startswith("row-")), default=-1) + 1
    for i in range(end):
        if i >= len(then) or first[i].rstrip() != then[i].rstrip():
            return f"line {i + 1}: {first[i]!r} then {then[i] if i < len(then) else None!r}"
    return ""


def whole(first, then):
    """Every line of `first` but its last, the waiting prompt, is at the same place in `then`."""
    for i, line in enumerate(first[:-1]):
        if i >= len(then) or line.rstrip() != then[i].rstrip():
            return f"line {i + 1}: {line!r} then {then[i] if i < len(then) else None!r}"
    return ""


def crop(box, f):
    w, h, px = box.shot("crop")
    x0, y0 = max(0, f["x"] + 12), max(0, f["y"] + 60)
    x1, y1 = min(w, f["x"] + f["width"] - 12), min(h, f["y"] + f["height"] - 14)
    return [px[(y * w + x0) * 3:(y * w + x1) * 3] for y in range(y0, y1)]


def rows_that_differ(a, b):
    return [i for i in range(max(len(a), len(b))) if i >= len(a) or i >= len(b) or a[i] != b[i]]


def focused(box):
    return [k for k, n in box.nodes().items() if "focused" in (n.get("states") or [])]


def joined(lines):
    """Lines that look like several rows in one: wider than any window here, or text far apart."""
    return [l[:400] for l in lines if re.search(r"\S {20,}\S", l.rstrip())]


def first_shell(box):
    """T2872: a fresh account, Developer Mode on in Settings, one press, the real download."""
    box.developer_mode(True)
    say("before the press: service", box.setup_state())
    opened = box.launch(APP, "terminal")
    press = f"terminal-new-{box.env}"
    offered = opened and wait_for(lambda: press in box.nodes(), 60, 1)
    time.sleep(2)
    box.shot("first-before-press")
    say("before the press: window", box.look())
    if not check("first: Terminal offers the first shell", offered, sorted(box.nodes())):
        raise SystemExit(1)
    say("free before", box.v.run(f"df -h /home/{box.u} | tail -1")[1].strip())
    box.press_node(press)  # the one press
    seen, came = box.follow("first", 900, until=lambda g: g["screen"])
    check("first: one press and no second: the shell opens by itself", came, seen[-1:] )
    values = [g["ring"] for _, g in seen if g["ring"] not in (None, "none")]
    texts = [str(g["row"]) for _, g in seen if g["row"]]
    say("ring values", values, "row texts", len(set(texts)), "download took", seen[-1][0] if seen else None, "s")
    check("first: the window says it is downloading", any("Download" in x for x in texts), texts[:3])
    if not came:
        raise SystemExit(1)
    time.sleep(4)
    box.shot("first-shell")
    say("focused when the shell opened", focused(box))
    # No click: typed at once.
    box.line("pwd>where; echo $0 $SHELL $TERM>which; id -un>>which")
    time.sleep(2)
    got, which = box.read("where"), box.read("which")
    check("first: the new shell has the keyboard with no press, in Projects",
          got is not None and got.decode().strip().endswith("Projects"), (got, which, focused(box)))
    if got is None:
        box.shot("first-typed-nothing")
        box.listen()
    box.line("IGNOREEOF=20;set +m")
    box.shot("first-typed")
    session = box.screens()
    closed = box.close()
    again = closed and box.launch(APP, "terminal")
    seen, back = box.follow("again", 60, until=lambda g: g["screen"], service=False)
    check("first: reopened, the same shell is there and nothing is downloaded again",
          again and back and box.screens() == session and not any(g["row"] for _, g in seen), (session, box.screens()))
    time.sleep(3)
    box.shot("first-reopened")
    box.listen()
    box.chord("ctrl", "shift", "t")
    started = time.time()
    two = wait_for(lambda: box.screens() and box.screens() != session, 90, 1)
    check("first: a second shell opens with no download", two and "terminal-download-row" not in box.nodes(),
          f"{round(time.time() - started, 1)} s")
    box.shot("second-shell")


def close_midway(box, quick=False):
    box.developer_mode(False)
    opened = box.launch(APP, "terminal")
    press = f"terminal-new-{box.env}"
    if not check("close: Terminal offers the first shell", opened and wait_for(lambda: press in box.nodes(), 60, 1), sorted(box.nodes())):
        return
    box.press_node(press)
    seen, shown = box.follow("close-before", 60, until=lambda g: g["screen"] or "ownloading" in str(g["row"]) if quick else g["screen"] or "of about" in str(g["row"]), service=False)
    say("at the close: window", box.look(), "service", box.setup_state())
    box.shot("close-at-close")
    closed = box.close()
    check("close: the window closes in the middle of the download", closed, seen[-1:])
    time.sleep(0 if quick else 8)
    say("window closed: service", box.setup_state())
    again = box.launch(APP, "terminal")
    say("reopened: focused", focused(box))
    seen, came = box.follow("close-reopened", 60 if quick else 420, until=lambda g: g["screen"] or (g["env"] and "download" not in str(g["env"]).lower()))
    say("close: after reopening, shell by itself:", came and seen[-1][1]["screen"], "opened", again)
    got = box.look()
    box.shot("close-late")
    say("close: before a second press", got, "service", box.setup_state())
    if not got["screen"]:
        box.press_node(press)
        seen, came = box.follow("close-second-press", 420, until=lambda g: g["screen"])
        time.sleep(3)
        box.shot("close-shell")
        check("close: a press after reopening reaches the shell", came and box.listen("c"), seen[-1:])


def cut(box):
    box.developer_mode(False)
    opened = box.launch(APP, "terminal")
    press = f"terminal-new-{box.env}"
    if not check("cut: Terminal offers the first shell", opened and wait_for(lambda: press in box.nodes(), 60, 1), sorted(box.nodes())):
        return
    box.press_node(press)
    box.follow("cut-before", 60, until=lambda g: g["screen"] or "of about" in str(g["row"]), service=False)
    box.cable(False)
    seen, failed = box.follow("cut-away", 240, until=lambda g: g["row"] and re.search("reach|failed|interrupted", str(g["row"])))
    say("cut: network away, a failure was said:", failed, "after", seen[-1][0] if seen else None)
    box.shot("cut-away-end")
    box.cable(True)
    seen, came = box.follow("cut-back", 120 if failed else 420, until=lambda g: g["screen"] or (not failed and re.search("reach|failed|interrupted", str(g["row"]))))
    if came and seen[-1][1]["screen"]:
        check("cut: with the network back the shell opens by itself, no second press", True, seen[-1][0])
    else:
        say("cut: no shell by itself with the network back", seen[-1:])
        retry = "terminal-retry" if "terminal-retry" in box.nodes() else press
        if box.press_node(retry):
            seen, came = box.follow("cut-retry", 420, until=lambda g: g["screen"])
        check("cut: after the network is back, Retry reaches the shell", came and box.screens(), seen[-1:])
    if box.screens():
        time.sleep(3)
        box.shot("cut-shell")
        check("cut: typed text reaches the shell", box.listen("c"), focused(box))


def offline(box):
    box.developer_mode(False)
    box.cable(False)
    opened = box.launch(APP, "terminal")
    press = f"terminal-new-{box.env}"
    if not check("offline: Terminal offers the first shell", opened and wait_for(lambda: press in box.nodes(), 60, 1), sorted(box.nodes())):
        return
    box.shot("offline-before")
    box.press_node(press)
    seen, failed = box.follow("offline", 180, until=lambda g: g["screen"] or "reach" in str(g["row"]) or g["notice"])
    check("offline: a press with no network says why", failed and "internet" in str(seen[-1][1]), seen[-1:])
    box.cable(True)
    time.sleep(5)
    say("offline: network back, window", box.look())
    if "terminal-retry" in box.nodes():
        box.press_node("terminal-retry")
        seen, came = box.follow("offline-retry", 600, until=lambda g: g["screen"])
        check("offline: Retry with the network back opens the shell", came, seen[-1:])
        if came:
            time.sleep(3)
            box.shot("offline-shell")
            check("offline: typed text reaches the shell", box.listen("o"), focused(box))


def drag_to(box, w, h):
    f = box.frame()
    box.drag((f["x"] + f["width"] - 3, f["y"] + f["height"] - 3), (min(1275, f["x"] + w - 3), min(795, f["y"] + h - 3)))


def resize_case(box, drags):
    """T2916 in a shell of its own: 120 lines, `drags` of the corner with a command every 4, close, reopen."""
    tag = f"d{drags}"
    box.measure()
    long = "abcdefghij" * 13
    box.script("gen", "printf '\\033[3J\\033[H\\033[2J'\nfor ((i=1;i<=120;i++)); do if ((i%10)); then printf 'row-%03d\\n' $i; "
                      f"else printf 'row-%03d {long} end-%03d\\n' $i $i; fi; done\n")
    box.line(". ./gen")
    time.sleep(1)
    want = [f"row-{i:03d}" + ("" if i % 10 else f" {long} end-{i:03d}") for i in range(1, 121)]
    h0 = box.history(f"{tag}-h0")
    check(f"{tag}: the 120 lines are read back whole before any resize", numbered(h0) == want,
          f"{len(numbered(h0))} numbered, first {h0[:1]}")
    widths, heights = [520, 760, 600, 820, 480, 700, 640, 560], [380, 470, 420, 500, 360, 450, 400]
    for i in range(drags):
        drag_to(box, *((560, 420) if i == drags - 1 else (widths[i % 8] + i % 5 * 7, heights[i % 7])))
        time.sleep(0.6)
        if i % 4 == 3:
            box.line(f"echo at-{i + 1}")
    time.sleep(2)
    box.line("echo before-close; stty size; echo three")
    h1 = box.history(f"{tag}-h1")
    gap = prefix_same(h0, h1)
    check(f"{tag}: after the drags, before closing, every line is in its place", not gap and numbered(h1) == want, gap or h1[:1])
    time.sleep(1)
    f1 = box.frame()
    box.shot(f"{tag}-before-close")
    before = crop(box, f1)
    session = box.screens()
    closed = box.close()
    again = closed and box.launch(APP, "terminal") and wait_for(lambda: box.screens() == session, 60, 1)
    time.sleep(5)
    f2 = box.frame()
    box.shot(f"{tag}-reopened")
    after = crop(box, f2)
    differ = rows_that_differ(before, after)
    check(f"{tag}: closed and opened again, the same picture", again and (f1["width"], f1["height"]) == (f2["width"], f2["height"])
          and len(differ) <= box.ch, f"size {f1['width']}x{f1['height']} then {f2['width']}x{f2['height']}, pixel rows that differ {len(differ)}")
    box.listen()
    h2 = box.history(f"{tag}-h2")
    gap = whole(h1, h2)
    check(f"{tag}: reopened, every earlier line is where it was", not gap and numbered(h2) == want, gap or f"first {h2[:2]}")
    for w, h in ((900, 520), (500, 380)):
        drag_to(box, w, h)
        time.sleep(1)
        box.shot(f"{tag}-reopened-{w}")
    h3 = box.history(f"{tag}-h3")
    gap = prefix_same(h1, h3)
    check(f"{tag}: wider and narrower after reopening, the lines stay", not gap and numbered(h3) == want, gap)
    say(f"{tag}: lines with wide gaps: before close", joined(h1)[:3], "reopened", joined(h2)[:3], "resized", joined(h3)[:3])


def new_shell(box):
    """A tab of its own for the next case, with the others closed behind the window's back."""
    before = box.screens()
    box.chord("ctrl", "shift", "t")
    ok = wait_for(lambda: box.screens() and box.screens() != before, 60, 1)
    time.sleep(2)
    box.listen()
    box.line("IGNOREEOF=20;set +m")
    return ok


def resize(box):
    box.start_terminal()
    for n, drags in enumerate((20, 28, 70, 120)):
        began = time.time()
        try:
            if n:
                drag_to(box, 800, 520)
                time.sleep(1)
                if not check(f"d{drags}: setup: a new tab for this case", new_shell(box), box.screens()):
                    return
            resize_case(box, drags)
        except (Exception, SystemExit) as e:  # noqa: BLE001
            import traceback
            traceback.print_exc()
            check(f"d{drags}: the driver reached the end of this case", False, repr(e)[:400])
            box.shot(f"failed-d{drags}")
        say(f"d{drags} took", round(time.time() - began), "s")


def tabs_of(box):
    return [m[1] for k in box.nodes() if (m := re.fullmatch(r"terminal-tabs-(.+)-close", k))]


def who(box, name):
    """Which shell typed text reaches, without a press first: the value of `m` there."""
    box.v.run(f"rm -f {box.folder}/{name}")
    box.line(f"echo $m>{name}")
    time.sleep(0.8)
    got = box.read(name)
    return got.decode().strip() if got is not None else None


def into_shell(box):
    left, top, right, bottom = box.pane()
    box.click((left + right) / 2, (top + bottom) / 2)


def new_tab(box, name, by):
    before = box.screens()
    if by == "button":
        box.press_node("terminal-tabs-new")
    else:
        box.chord("ctrl", "shift", "t")
    wait_for(lambda: box.screens() and box.screens() != before, 60, 1)
    time.sleep(2.5)
    got = focused(box)
    box.v.run(f"rm -f {box.folder}/t-{name}")
    box.line(f"m={name};IGNOREEOF=20;set +m;:>t-{name}")
    time.sleep(1)
    typed = box.read(f"t-{name}") is not None
    check(f"tabs: a new tab by {by} shows a new shell that has the keyboard at once", typed, (name, got))
    if not typed:
        into_shell(box)
        box.line(f"m={name};IGNOREEOF=20;set +m")
    return box.screens()[0]


def tabs(box):
    drag_to(box, 800, 520)
    time.sleep(1)
    box.measure()
    # Only the one tab's shell in front: start from where the part before left off.
    into_shell(box)
    box.line("m=ONE")
    one = box.screens()[0]
    two = new_tab(box, "TWO", "button")
    three = new_tab(box, "THREE", "shortcut")
    box.shot("tabs-three")
    say("tabs", tabs_of(box), "one", one, "two", two, "three", three)
    for tab, name in ((one, "ONE"), (two, "TWO")):
        box.press_node(f"terminal-tabs-{tab}")
        time.sleep(1.5)
        got = who(box, "p1")
        check(f"tabs: a press on the tab {name}, and typed text reaches its shell", got == name, (got, focused(box)))
        if got != name:
            into_shell(box)
    box.press_node(f"terminal-tabs-{two}")  # the tab already in front
    time.sleep(1.5)
    got = who(box, "p2")
    box.shot("tabs-pressed-selected")
    check("tabs: after a press on the tab already in front, typed text still reaches its shell", got == "TWO", (got, focused(box)))
    if got != "TWO":
        into_shell(box)
    box.press_node(f"terminal-tabs-{two}-close")
    time.sleep(2.5)
    box.shot("tabs-closed-front")
    got = who(box, "p3")
    check("tabs: the X of the tab in front, and typed text reaches the shell then shown", got in ("ONE", "THREE"), (got, focused(box)))
    if got is None:
        into_shell(box)
    front = who(box, "p4")
    behind_tab = one if front == "THREE" else three
    had = len(tabs_of(box))
    box.press_node(f"terminal-tabs-{behind_tab}-close")
    time.sleep(2.5)
    box.shot("tabs-closed-behind")
    check("tabs: the X of the tab behind closes it", len(tabs_of(box)) == had - 1, (had, tabs_of(box)))
    got = who(box, "p5")
    check("tabs: the X of a tab behind leaves the keyboard with the shell in front",
          got == front, (front, got, focused(box), tabs_of(box)))
    into_shell(box)
    got = who(box, "p6")
    check("tabs: and a press in the shell gives it back", got == front, got)
    # Many tabs, then a narrow window.
    for i in range(7):
        before = box.screens()
        box.chord("ctrl", "shift", "t")
        wait_for(lambda: box.screens() and box.screens() != before, 60, 1)
        time.sleep(1)
    time.sleep(2)
    box.shot("tabs-many")
    say("many tabs", len(tabs_of(box)))
    for w, h in ((620, 460), (500, 420), (360, 360)):
        drag_to(box, w, h)
        time.sleep(1.5)
        f, n = box.frame(), box.nodes()
        box.shot(f"tabs-many-{w}")
        new = (n.get("terminal-tabs-new") or {}).get("bounds")
        say("narrow: asked", w, "window", f["width"], "New Tab button", new, "split",
            (n.get("terminal-split-right") or {}).get("bounds"), "close pane", (n.get("terminal-close-pane") or {}).get("bounds"))
        check(f"tabs: at {f['width']} wide the New Tab button is inside the window",
              new and new[0] + new[2] <= f["width"] and new[0] >= 0, new)
    drag_to(box, 500, 420)
    time.sleep(1.5)
    latest = new_tab(box, "NARROW", "button")
    box.shot("tabs-narrow-new")
    box.press_node(f"terminal-tabs-{latest}-close")
    time.sleep(2.5)
    box.shot("tabs-narrow-closed")
    box.line("m=AFTER")
    box.v.run(f"rm -f {box.folder}/p7")
    box.line("echo $m>p7")
    time.sleep(1)
    check("tabs: in the narrow window, after the X of the tab in front typed text reaches a shell", box.read("p7"), focused(box))
    drag_to(box, 800, 520)
    time.sleep(1)


TEXT = ("printf '\\033[3J\\033[H\\033[2JThe quick brown fox jumps over the lazy dog. 0O 1lI| {}[]() != => <= -> ===\\n"
        "Привет, мир: Съешь ещё этих мягких французских булок, да выпей чаю. Ёжик Йод ЪЫЭ\\n"
        "ABCDEFGHIJKLMNOPQRSTUVWXYZ abcdefghijklmnopqrstuvwxyz 0123456789\\n"
        "❯ prompt sign  ➜ arrow  ←↑→↓  • … — €\\n"
        "┌────────┬────────┐\\n│ box    │ lines  │\\n├────────┼────────┤\\n│ ██▓▒░  │ ╭──╮   │\\n└────────┴────────┘\\n╔═══╗ ║ ╚═══╝ ▏▎▍▌▋▊▉█\\n"
        "\\033[31mred \\033[32mgreen \\033[33myellow \\033[34mblue \\033[35mmagenta \\033[36mcyan \\033[37mwhite \\033[0m\\n"
        "\\033[1mbold\\033[0m \\033[3mitalic\\033[0m \\033[4munderline\\033[0m \\033[2mdim\\033[0m plain\\n'\n")


def font(box):
    drag_to(box, 800, 520)
    time.sleep(1)
    new_shell(box)
    box.measure()
    box.script("u", TEXT)
    box.line(". ./u")
    time.sleep(2)
    box.shot("text-light")
    h = box.history("text")
    check("text: Cyrillic, box drawing and the prompt's sign are kept as text",
          all(any(x in l for l in h) for x in ("Привет, мир", "❯", "├────────┼")), h[:2])
    box.line(". ./u")
    box.v.run(f"{box.mgr} mkdir -p /home/{box.u}/config/desktop")
    box.put(f"/home/{box.u}/config/desktop/appearance.json", b'{"colorScheme":"dark"}\n')
    time.sleep(5)
    box.shot("text-dark")
    box.put(f"/home/{box.u}/config/desktop/appearance.json", b'{"colorScheme":"light"}\n')
    time.sleep(3)
    box.shot("text-light-again")
    say("fonts", box.v.run("fc-list 2>/dev/null | grep -i commit | head -3; fc-match monospace 2>&1")[1].replace("\n", " "))


def main_part(box):
    first_shell(box)
    box.measure()
    for step in (tabs, font):
        try:
            step(box)
        except (Exception, SystemExit) as e:  # noqa: BLE001
            import traceback
            traceback.print_exc()
            check(f"{step.__name__}: the driver reached its end", False, repr(e)[:400])
            box.shot(f"failed-{step.__name__}")


def joined_part(box):
    """Fault 4 of image 37: rows copied after a close, a reopen and resizes, with a program waiting."""
    box.start_terminal()
    box.measure()
    session = box.screens()
    box.script("g", 'stty -echo; cat >"$1"; stty echo\n')
    box.script("f", "echo earlier-mark; echo waiting-mark; cat >c4; echo finished-$?\n")
    box.line("PS1='p> ';clear")
    box.line("echo one; echo two")
    box.line(". ./f")
    time.sleep(1)
    closed = box.close()
    again = closed and box.launch(APP, "terminal") and wait_for(lambda: box.screens() == session, 60, 1)
    time.sleep(4)
    box.line("resume")
    box.end_input()
    check("front program: closed while cat waits and reopened, the typed line reaches it", again and box.read("c4") == b"resume\n", box.read("c4"))
    for n, (w, h) in enumerate(((900, 520), (500, 380), (760, 470))):
        drag_to(box, w, h)
        box.line(f"echo size-{n}")
    lines = box.history("joined")
    box.shot("joined")
    check("fault 4: copied rows are not joined", not joined(lines) and "earlier-mark" in [l.rstrip() for l in lines]
          and "waiting-mark" in [l.rstrip() for l in lines], joined(lines) or lines[:12])


def behind_drags(box):
    """Seen once on arm64: corner drags of a nine-tab window with Settings open behind did not resize it."""
    box.developer_mode(False)
    opened = box.launch(SETTINGS, "settings")
    say("Settings open", opened)
    box.start_terminal(dev=False)
    for _ in range(8):
        before = box.screens()
        box.chord("ctrl", "shift", "t")
        wait_for(lambda: box.screens() and box.screens() != before, 60, 1)
        time.sleep(1)
    for round_ in (1, 2, 3):
        for w, h in ((620, 460), (500, 420), (360, 360)):
            was = box.frame()
            drag_to(box, w, h)
            time.sleep(1.5)
            now = box.frame()
            front = [x.get("app_id") for x in box.windows() if x.get("focused")]
            box.shot(f"behind-{round_}-{w}")
            check(f"behind {round_}: the corner drag to {w} resizes Terminal",
                  (now["width"], now["height"]) != (was["width"], was["height"]),
                  f"from {was['x']},{was['y']} {was['width']}x{was['height']} to {now['width']}x{now['height']}, focused {front}")
        drag_to(box, 800, 520)
        time.sleep(1.5)


# ---- image 39
def keyboard_again(box):
    """The two that failed on image 38, twice more, from a fresh tab each time."""
    for n in (2, 3):
        front = new_tab(box, f"F{n}", "shortcut")
        box.press_node(f"terminal-tabs-{front}")
        time.sleep(1.5)
        got = who(box, f"k{n}")
        check(f"keyboard {n}: a press on the tab in front, typed text still reaches its shell", got == f"F{n}", (got, focused(box)))
        if got is None:
            into_shell(box)
        last = new_tab(box, f"G{n}", "shortcut")
        had = len(tabs_of(box))
        box.press_node(f"terminal-tabs-{front}-close")
        time.sleep(2.5)
        got = who(box, f"b{n}")
        box.shot(f"keyboard-behind-{n}")
        check(f"keyboard {n}: the X of a tab behind closes it and the tab in front keeps the keyboard",
              got == f"G{n}" and len(tabs_of(box)) == had - 1 and last == box.screens()[0], (got, had, len(tabs_of(box)), focused(box)))
        if got is None:
            into_shell(box)


def bar(box, name):
    """The words in the desktop's bar, left of the middle: each one's left and right edge."""
    box.v.run("true")
    w, h, px = box.shot(name)
    lit = [x for x in range(0, 640) if any(min(px[(y * w + x) * 3:(y * w + x) * 3 + 3]) > 140 for y in range(4, 24))]
    words = []
    for x in lit:
        if words and x - words[-1][1] <= 11:
            words[-1][1] = x
        else:
            words.append([x, x])
    return [tuple(a) for a in words]


def popup(box, open_it, name):
    """Opens a menu and finds its rows of text: [(x, y)] of each, top to bottom."""
    w, h, before = box.shot("before-menu")
    open_it()
    time.sleep(1.2)
    w, h, after = box.shot(name)
    def differs(x, y):
        i = (y * w + x) * 3
        return abs(after[i] - before[i]) + abs(after[i + 1] - before[i + 1]) + abs(after[i + 2] - before[i + 2]) > 24
    changed = [(x, y) for y in range(28, h, 3) for x in range(0, w, 3) if differs(x, y)]
    if not changed:
        return []
    # The largest block of changed lines is the menu; elsewhere a cursor may blink.
    ys = sorted({y for _, y in changed})
    blocks = [[ys[0]]]
    for y in ys[1:]:
        if y - blocks[-1][-1] <= 12:
            blocks[-1].append(y)
        else:
            blocks.append([y])
    block = max(blocks, key=len)
    top, bottom = block[0], block[-1]
    xs = sorted({x for x, y in changed if top <= y <= bottom})
    left, right = xs[0], xs[-1]
    inner_left, inner_right = left + 16, min(right - 16, left + 150)
    rows = []
    for y in range(top + 2, bottom - 1):
        line = [after[(y * w + x) * 3:(y * w + x) * 3 + 3] for x in range(inner_left, inner_right)]
        ground = max(set(line), key=line.count)
        ink = sum(1 for c in line if sum(abs(c[k] - ground[k]) for k in range(3)) > 60)
        if 0 < ink < len(line) * 0.6:
            if rows and y - rows[-1][1] <= 2:
                rows[-1][1] = y
            else:
                rows.append([y, y])
    found = [((left + right) // 2, (a + b) // 2) for a, b in rows if b - a >= 6]
    say("menu", name, "box", (left, top, right, bottom), "rows", [y for _, y in found])
    return found


def pick(box, title, item, name, count):
    """A command from the bar: the word at `title`, then row `item` of a menu of `count` rows."""
    words = bar(box, f"bar-{name}")
    if len(words) <= title:
        check(f"menus: the bar has the menu for {name}", False, words)
        return False
    x = sum(words[title]) // 2
    rows = popup(box, lambda: box.click(x, 14), f"menu-{name}")
    if len(rows) != count:
        check(f"menus: the menu for {name} shows {count} rows", False, (len(rows), rows))
        box.chord("esc")
        return False
    box.click(*rows[item])
    time.sleep(1.5)
    return True


def marked(box, word):
    """`word` on a colour at the top of the screen, selected by a drag; the clipboard holds other text."""
    box.clip("stale")
    box.script("s", f"printf '\\033[H\\033[2J{box.colour_line(GREEN, word)}\\n'\n")
    box.line(". ./s")
    time.sleep(1)
    mark = box.pixels(f"mark-{word}", GREEN)
    if mark:
        box.drag((mark[0] + 1, (mark[1] + mark[3]) / 2), (mark[2] - 2, (mark[1] + mark[3]) / 2))
        time.sleep(0.5)
    return mark


def pasted_now(box, name):
    """The clipboard's text, through a waiting cat; typed with no press first."""
    box.line(f". ./g {name}")
    time.sleep(0.5)
    box.chord("ctrl", "v")
    if box.dialog(1):
        box.press_node("terminal-paste-confirm")
    time.sleep(0.5)
    box.type("", True)
    box.end_input()
    return (box.read(name) or b"").decode("utf-8", "replace").strip()


def clear_history(box):
    """Edit, Clear History takes what has scrolled off the screen; the screen itself stays."""
    box.measure()
    box.script("r", "for i in $(seq 100 250); do echo row-$i; done\n")
    box.line(". ./r")
    time.sleep(2)
    before = [l.rstrip() for l in box.history("before-clear")]
    if not check("menus: before Clear History the history holds the first row", "row-100" in before, before[:4]):
        return
    into_shell(box)
    if not pick(box, 4, 3, "edit-clear", 4):
        return
    box.v.run(f"rm -f {box.folder}/cl")
    box.line(":>cl")
    time.sleep(0.8)
    kept = box.read("cl") is not None
    if not kept:
        into_shell(box)
    after = [l.rstrip() for l in box.history("after-clear")]
    check("menus: Edit, Clear History in the bar empties the history; the keyboard stays",
          kept and "row-100" not in after and "row-250" in after, (kept, len(before), len(after), after[:4]))


def menus39(box):
    box.start_terminal()
    menus(box)


def menus(box):
    """T2981 and T507: the bar's menus and the menu over the shell."""
    drag_to(box, 800, 520)
    time.sleep(1)
    new_shell(box)
    box.measure()
    box.script("g", 'stty -echo; cat >"$1"; stty echo\n')
    words = bar(box, "bar-terminal")
    say("bar with Terminal in front", words)
    check("menus: the bar holds the app's name and three menus (Terminal, File, Edit)", len(words) == 5, words)
    for round_ in (1,):
        before = box.screens()
        if pick(box, 3, 1, "file", 4):
            new = wait_for(lambda: box.screens() and box.screens() != before, 30, 1)
            time.sleep(2)
            box.v.run(f"rm -f {box.folder}/mt")
            box.line(":>mt")
            time.sleep(1)
            check("menus: File, New Tab in the bar opens a tab with the keyboard",
                  new and box.read("mt") is not None, (before, box.screens(), focused(box)))
            if box.read("mt") is None:
                into_shell(box)
        box.line("IGNOREEOF=20;set +m")
        box.measure()
        if marked(box, "from-the-bar") and pick(box, 4, 0, "edit-copy", 4):
            got = pasted_now(box, "mc")
            check("menus: Edit, Copy in the bar copies the selection; the keyboard stays", got == "from-the-bar", got)
        clear_history(box)
    # Another app in front, and back.
    box.launch(SETTINGS, "settings")
    time.sleep(2)
    other = bar(box, "bar-settings")
    check("menus: with another app in front the bar holds that app's menus", other != words and len(other) != 5, (words, other))
    # Settings' window closed as a person closes it; Terminal's is then the one in front.
    box.chord("ctrl", "w")
    closed = wait_for(lambda: not box.windows(SETTINGS), 20, 1)
    say("Settings closed by Control-W", closed)
    time.sleep(2)
    back = bar(box, "bar-back")
    check("menus: Terminal in front again, its menus are back", len(back) == 5, back)
    box.chord("meta_l", "spc")
    time.sleep(1.5)
    box.type("new tab")
    time.sleep(2)
    box.shot("launcher-new-tab")
    box.chord("esc")
    time.sleep(1)
    context(box)


def context(box):
    into_shell(box)
    box.measure()
    left, top, right, bottom = box.pane()
    at = ((left + right) // 2, (top + bottom) // 2)

    def right_press():
        box.qmp([box.at(*at), box.button(True, "right"), box.button(False, "right")], 0.08)

    if marked(box, "from-the-shell"):
        rows = popup(box, right_press, "context")
        check("context menu: a right press in the shell shows four commands", len(rows) == 4, rows)
        if len(rows) == 4:
            box.click(*rows[0])
            time.sleep(1.2)
            got = pasted_now(box, "cc")
            check("context menu: Copy copies the selection, and typing goes on with no press", got == "from-the-shell", got)
    rows = popup(box, right_press, "context-escape")
    box.chord("esc")
    time.sleep(1.2)
    box.v.run(f"rm -f {box.folder}/ce")
    box.line(":>ce")
    time.sleep(0.8)
    check("context menu: after Escape typed text reaches the shell", rows and box.read("ce") is not None, focused(box))
    if box.read("ce") is None:
        into_shell(box)


def account_shell(box):
    """T2988: the account's own name has a shell in the environment. Only true or false is printed."""
    box.script("a", 's=$(getent passwd "$1" | cut -d: -f7); if [ -n "$s" ] && [ -x "$s" ]; then echo true; else echo false; fi >t2988\n')
    box.line(f". ./a {box.u}")
    time.sleep(1.5)
    got = (box.read("t2988") or b"").decode().strip()
    check("T2988: getent passwd for the account's name gives a shell that is there", got == "true", got or "not read")


def received(box):
    o = box.v.run("cat /sys/class/net/e*/statistics/rx_bytes")[1].split()
    return sum(int(x) for x in o if x.isdigit())


def image_ready(box):
    return "yes" in box.v.run(f"test -e /home/{box.u}/config/environments/{box.env}/image-ready && echo y''es || echo no")[1]


def fetching(box):
    return box.v.run(f"cat $(find /run/user/{box.uid} -name 'fetch-{box.env}' 2>/dev/null) /dev/null 2>/dev/null | "
                     "grep -o '\"state\":\"[a-z_]*\"' ")[1].strip()


def tab_count(box):
    return len([k for k in box.nodes() if re.fullmatch(r"terminal-tabs-[0-9a-f]+-place", k)])


def after_done(box):
    """T2986: Developer Mode on in Settings, nobody opens Terminal, the download ends by itself."""
    began = time.time()
    rx = received(box)
    box.developer_mode(True)
    done = wait_for(lambda: image_ready(box), 600, 3)
    check("early: the download starts and ends by itself, with Terminal never opened", done,
          (round(time.time() - began), "s", fetching(box)))
    say("received since Developer Mode", round((received(box) - rx) / 1e6), "MB")
    opened = box.launch(APP, "terminal")
    press = f"terminal-new-{box.env}"
    offered = opened and wait_for(lambda: press in box.nodes(), 60, 1)
    box.shot("after-before-press")
    say("after: window before the press", box.look())
    if not check("after: Terminal offers the shell", offered, sorted(box.nodes())):
        raise SystemExit(1)
    t = time.time()
    box.press_node(press)
    shown = wait_for(lambda: box.screens(), 120, 0.3)
    at_screen = round(time.time() - t, 1)
    typed = shown and box.listen("p")
    check("after: one press gives the shell", shown and typed, f"screen after {at_screen} s, typed text taken by {round(time.time() - t, 1)} s")
    time.sleep(1)
    box.shot("after-shell")
    check("after: nothing more was downloaded for it", received(box) - rx < 600e6, f"{round((received(box) - rx) / 1e6)} MB in all")
    box.line("IGNOREEOF=20;set +m")


def early(box):
    """T2986: Terminal opened while the download made by Developer Mode runs. The cable is out while
    the window is opened and pressed, so that it does run then."""
    rx = received(box)
    box.developer_mode(False)
    going = wait_for(lambda: received(box) - rx > 40e6, 120, 0.5)
    box.cable(False)
    held = fetching(box)
    say("before Terminal is opened:", held, "received", round((received(box) - rx) / 1e6), "MB")
    if not check("early: the download runs before Terminal is opened", going and "fetching" in held and not image_ready(box), held):
        box.cable(True)
        return
    opened = box.launch(APP, "terminal")
    press = f"terminal-new-{box.env}"
    offered = opened and wait_for(lambda: press in box.nodes(), 60, 1)
    box.shot("early-before-press")
    say("early: window before the press", box.look())
    if not check("early: Terminal opened during the download offers the shell", offered, sorted(box.nodes())):
        box.cable(True)
        return
    box.press_node(press)
    time.sleep(3)
    say("early: pressed, network still out", box.look())
    box.shot("early-pressed")
    box.cable(True)
    seen, came = box.follow("early", 420, until=lambda g: g["screen"])
    check("early: one press joins the running download and the shell opens by itself", came, seen[-1:])
    if not came:
        return
    time.sleep(4)
    box.shot("early-shell")
    check("early: one shell, one tab", len(box.screens()) == 1 and tab_count(box) == 1, (box.screens(), tab_count(box)))
    check("early: nothing is downloaded twice", received(box) - rx < 600e6, f"{round((received(box) - rx) / 1e6)} MB received in all")
    check("early: typed text reaches the shell with no press", box.listen("e"), focused(box))


def all39(box):
    after_done(box)
    account_shell(box)
    box.measure()
    for step in (tabs, keyboard_again, menus):
        try:
            step(box)
        except (Exception, SystemExit) as e:  # noqa: BLE001
            import traceback
            traceback.print_exc()
            check(f"{step.__name__}: the driver reached its end", False, repr(e)[:400])
            box.shot(f"failed-{step.__name__}")


PARTS = {"menus39": menus39, "all39": all39, "early": early, "behind": behind_drags, "joined": joined_part, "reopen": lambda box: close_midway(box, True), "main": main_part, "close": close_midway, "cut": cut, "offline": offline, "resize": resize}


class Scrub:
    """Whatever is printed, never the account's password: the log of a hosted job is public."""
    secrets = []

    def __init__(self, to):
        self.to = to

    def write(self, text):
        for s in self.secrets:
            text = text.replace(s, "***")
        return self.to.write(text)

    def flush(self):
        self.to.flush()


def main(argv):
    sys.stdout, sys.stderr = Scrub(sys.stdout), Scrub(sys.stderr)
    kind = argv[0]
    if kind == "x86":
        disk, keys, out, parts = argv[1], argv[2], Path(argv[3]), argv[4:]
    else:
        machine, out, parts = Path(argv[1]), Path(argv[2]), argv[3:]
        # A place among the Mac's machines, as mac-vm's own tests take one.
        loader = importlib.machinery.SourceFileLoader("mac_vm", str(ROOT / "os/tools/mac-vm"))
        mac = importlib.util.module_from_spec(importlib.util.spec_from_loader("mac_vm", loader))
        loader.exec_module(mac)
        place = mac.take_room("i38-terminal", 4096, room=str(Path(os.environ["MAIN_CHECKOUT"]) / "build/locks/vm-room"))
        say("room for the machine taken", place.name.rsplit("/", 1)[1])
    out.mkdir(parents=True, exist_ok=True)
    # Short, for the sockets' sake; on the Mac in the machine's folder, on its disk's volume.
    short = None if kind == "x86" else Path(os.environ["MAIN_CHECKOUT"]) / "build/i38t"
    if short: short.mkdir(parents=True, exist_ok=True)
    work = Path(tempfile.mkdtemp(prefix="w", dir="/tmp" if kind == "x86" else short))
    lib.A = SimpleNamespace(work=str(work), out=str(out))
    for part in parts:
        qsock = str(work / "q.sock")
        graphics = ["-device", "qemu-xhci", "-device", "usb-kbd", "-device", "usb-tablet", "-qmp", f"unix:{qsock},server=on,wait=off"]
        # The serial console's log holds what was typed at it: it stays in `work`, which is removed.
        log = str(work / f"serial-{part}.log")
        if kind == "x86":
            lib.A.disk = disk
            variables = str(work / f"vars-{part}.fd")
            shutil.copyfile(lib.vmtest.enrolled_vars(keys, str(work / "enrolled.fd")), variables)
            code, _ = lib.vmtest.firmware_x86(True)
            v = lib.vmtest.VM(lib.overlay(part), log, vars_file=variables, code=code, secure_boot=True,
                              tpm_dir=str(work / f"tpm-{part}"),
                              extra_args=["-vga", "none", "-device", "virtio-vga,xres=1280,yres=800", *graphics])
        else:
            clone, nvram = work / f"{part}.qcow2", work / f"vars-{part}.fd"
            subprocess.run(["cp", "-c", str(machine / "disk.qcow2"), str(clone)], check=True)
            code = work / "efi-code.fd"
            qemu = Path(os.path.realpath(shutil.which("qemu-system-aarch64"))).parents[1]
            shutil.copyfile(qemu / "share/qemu/edk2-aarch64-code.fd", code)
            for f in (code, nvram):
                with open(f, "ab") as pad:
                    pad.truncate(64 << 20)
            v = lib.vmtest.VM(str(clone), log, arch="aarch64", accel="hvf",
                              vars_file=str(nvram), code=str(code), tpm_dir=str(work / f"tpm-{part}"),
                              extra_args=["-device", "virtio-gpu-pci,xres=1280,yres=800", *graphics])
        box = Box(v, qsock, str(out))
        Scrub.secrets += [box.password, base64.b64encode(box.password.encode()).decode()]
        began = time.time()
        try:
            box.boot()
            PARTS[part](box)
        except BaseException as e:  # noqa: BLE001
            import traceback
            traceback.print_exc()
            check(f"{part}: the driver reached its end", False, repr(e)[:500])
            with contextlib.suppress(Exception):
                box.shot(f"failed-{part}")
        finally:
            with contextlib.suppress(Exception):
                say("journal", v.run(f"journalctl -b -o cat --no-pager | grep -iE 'rouge-env|terminal.*(error|panic|fail)' | tail -25")[1][-3000:])
            say(part, "took", round(time.time() - began), "s")
            v.stop()
            with contextlib.suppress(OSError):
                clone_of = work / f"{part}.qcow2"
                clone_of.unlink()
    shutil.rmtree(work, ignore_errors=True)
    print(f"RESULT {sum(results)} of {len(results)} checks passed", flush=True)


if __name__ == "__main__":
    main(sys.argv[1:])
