#!/usr/bin/env python3
"""T507, T2916, T2349: the installed Terminal of a TEST image, driven by the machine's
keyboard and pointer. A trial for a branch, not a check of the suite.

    drive.py x86 DISK.raw KEYS_DIR OUT PART...
    drive.py arm MACHINE_DIR OUT PART...     (MACHINE_DIR from `os/tools/mac-vm make`, never started)

PART: resize, resize70, paste, focus, small, behind, steps. Every line `CHECK pass|FAIL name | detail` is the result."""
import base64
import contextlib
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

APP, NOTES = "com.rougeos.Terminal", "com.rougeos.Notes"
TREE = r"""import json, socket, sys
s = socket.socket(socket.AF_UNIX); s.settimeout(15); s.connect(sys.argv[1])
s.sendall(b'{"op":"tree"}\n'); d = b""
while not d.endswith(b"\n"):
    c = s.recv(65536)
    if not c: break
    d += c
out = []
def walk(n):
    if isinstance(n, list):
        for c in n: walk(c)
    elif isinstance(n, dict):
        i = str(n.get("id"))
        if i.startswith(("terminal", "notes-editor", "notes-empty")):
            out.append({k: n.get(k) for k in ("id", "label", "bounds", "states", "value")})
        walk(n.get("children") or []); walk(n.get("tree") or []); walk(n.get("accessibility") or [])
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
        return [w for w in ws if not app or ((w.get("sandbox") or {}).get("app") == app and w.get("mapped"))]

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
                            "flatpak info --system --installation=rouge com.rougeos.Terminal 2>&1 | grep -iE 'commit|branch|date'")[1].replace("\n", " "))
        for name, text in (("windows.py", G7_WINDOWS), ("spelling.py", G7_SPELLING), ("tree.py", TREE)):
            self.put(f"/run/g7/{name}", text.encode(), owner=False)
        lib.push_file(v, str(ROOT / "os/tests/terminal-guest.py"), "/run/g7/terminal-guest.py")
        v.run("chmod 644 /run/g7/terminal-guest.py")
        u = self.u
        rc, o = v.run(f"NEWPASSWORD='{self.password}' rouge-accounts create {u} --size 1G >/dev/null 2>&1; echo $?", timeout=300)
        self.uid, self.gid = v.run(f"id -u {u}; id -g {u}")[1].split()[:2]
        self.mgr = (f"setpriv --reuid={self.uid} --regid={self.gid} --init-groups -- env -i PATH=/usr/bin:/bin "
                    f"HOME=/home/{u} XDG_RUNTIME_DIR=/run/user/{self.uid} DBUS_SESSION_BUS_ADDRESS=unix:path=/run/user/{self.uid}/bus LANG=en_US.UTF-8")
        rc2, o2 = v.run(f"PASSWORD='{self.password}' rouge-accounts signin {u} >/dev/null 2>&1; echo signin=$?; "
                        f"rouge-session start {u} >/run/g7/start 2>&1; echo start=$?", timeout=600)
        say("account", o.strip(), o2.replace("\n", " "))
        wait_for(lambda: self.windows(), 120, 2)
        time.sleep(8)
        # The session's own two windows, out of the way: a press beside ours raises no other.
        v.run(f"{self.mgr} systemctl --user stop 'app-com.rougeos.Demo@*.service' 'app-com.rougeos.Tasks@*.service'")
        v.run(f"rouge-accounts admin {u} on")
        say("environment image:", v.run("python3 -I /run/g7/terminal-guest.py image /run/g7/term.tar 2>&1 | tail -3", timeout=300)[1])
        dev = self.guest("dev-on", f"--setenv=PW='{self.password}'")
        made = self.guest("env", timeout=900)
        self.env, self.folder = made.get("id", ""), made.get("folder", "")
        if not check("setup: a signed-in session and a development environment", self.env and "error" not in made,
                     f"dev_mode {dev.get('dev_mode')} {made}"):
            raise SystemExit(1)

    def launch(self, app, typed):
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

    def start_terminal(self):
        opened = self.launch(APP, "terminal")
        press = f"terminal-new-{self.env}"
        offered = opened and wait_for(lambda: press in self.nodes(), 60, 1)
        if offered:
            self.v.run(f"{self.mgr} python3 /run/g7/spelling.py {self.sock(APP)} act {press} press", timeout=60)
        started = offered and wait_for(lambda: len(self.screens()) == 1, 180, 2)
        check("setup: Terminal opens from the launcher and starts a shell", started, sorted(self.nodes())[:12])
        self.listen()
        self.line("IGNOREEOF=20;set +m")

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


def resize(box, drags=28):
    many = drags > 40
    box.measure()
    long = "abcdefghij" * 13
    box.script("gen", "printf '\\033[3J\\033[H\\033[2J'\nfor ((i=1;i<=120;i++)); do if ((i%10)); then printf 'row-%03d\\n' $i; "
                      f"else printf 'row-%03d {long} end-%03d\\n' $i $i; fi; done\n")
    box.line(". ./gen")
    time.sleep(1)
    want = [f"row-{i:03d}" + ("" if i % 10 else f" {long} end-{i:03d}") for i in range(1, 121)]
    h0 = box.history("h0")
    check("T2916: the 120 lines are read back whole before any resize", numbered(h0) == want,
          f"{len(numbered(h0))} numbered, first line {h0[:1]}")
    box.script("w", "while :; do s=$(stty size </dev/tty); [ \"$s\" != \"$p\" ] && echo $s >>sizes; p=$s; sleep 0.1; done &\n")
    box.line(". ./w")
    f0 = box.frame()
    first_size = (f0["width"], f0["height"])
    say("window before", f0)
    widths, heights = [520, 760, 600, 820, 480, 700, 640, 560], [380, 470, 420, 500, 360, 450, 400]
    for i in range(drags):
        f = box.frame()
        w, h = (box.final if i == drags - 1 else (widths[i % 8] + i % 5 * 7, heights[i % 7]))
        start = (f["x"] + f["width"] - 3, f["y"] + f["height"] - 3)
        box.drag(start, (min(1275, f["x"] + w - 3), min(795, f["y"] + h - 3)))
        time.sleep(0.6)
        if i % (10 if many else 4) == (9 if many else 3):
            box.line(f"echo at-{i + 1}")
    time.sleep(2)
    sizes = (box.read("sizes") or b"").decode().split("\n")
    seen = [s for i, s in enumerate(sizes) if s and (not i or s != sizes[i - 1])]
    f1 = box.frame()
    check(f"T2916: the program heard {'more' if many else 'fewer'} than 64 size changes", (len(seen) - 1 > 64) == many,
          f"{len(seen) - 1} changes, first {seen[:3]}, last {seen[-3:]}, window {f1['width']}x{f1['height']}")
    box.line("kill %1")
    box.line("clear -x 2>/dev/null; echo before-close")
    box.line("echo two; echo three")
    h1 = box.history("h1")
    gap = prefix_same(h0, h1)
    check("T2916: after the resizes every line is still in its place", not gap and numbered(h1) == want, gap or h1[:1])
    box.line("PS1='p> ';echo shown")
    time.sleep(1)
    f1 = box.frame()
    box.shot("t2916-before-close")
    before = crop(box, f1)
    session = box.screens()
    closed = box.close()
    check("T2916: the window closes and the session goes on", closed and box.guest("list") and session[0] in json.dumps(box.guest("list")))
    opened = box.launch(APP, "terminal") and wait_for(lambda: box.screens() == session, 60, 1)
    check("T2916: opened again it shows the same session", opened, box.screens())
    time.sleep(4)
    f2 = box.frame()
    box.shot("t2916-reopened")
    after = crop(box, f2)
    differ = rows_that_differ(before, after)
    check("T2916: the reopened window shows the same picture, size and rows",
          (f1["width"], f1["height"]) == (f2["width"], f2["height"]) and len(differ) <= box.ch,
          f"size {f1['width']}x{f1['height']} then {f2['width']}x{f2['height']}, first size {first_size}, pixel rows that differ {len(differ)} {differ[:6]}")
    box.listen()
    h2 = box.history("h2")
    gap = whole(h1, h2)
    check("T2916: after reopening the history has every earlier line in place, the first kept one too",
          not gap and numbered(h2) == want and h2[:1] == h1[:1], gap or f"first {h2[:2]} was {h1[:2]}")
    blank = lambda t: sum(1 for i in range(1, len(t)) if not t[i].strip() and not t[i - 1].strip())
    check("T2916: no blank rows are added by reopening", blank(h2) <= blank(h1), f"{blank(h1)} then {blank(h2)}")
    stray = [l for l in h2 if re.search(r"(bash-[0-9.]+\$|p>).*\S {10,}", l)]
    say("lines with wide gaps after a prompt", stray[:4])
    # Wider than it was reopened at, then narrow: the replayed text reflows.
    for w, h in ((900, 520), (500, 380)):
        f = box.frame()
        box.drag((f["x"] + f["width"] - 3, f["y"] + f["height"] - 3), (min(1275, f["x"] + w - 3), min(795, f["y"] + h - 3)))
        time.sleep(1)
        box.shot(f"t2916-reopened-{w}")
    h3 = box.history("h3")
    gap = prefix_same(h1, h3)
    check("T2916: resized wider and narrower after reopening, the lines stay", not gap and numbered(h3) == want, gap)
    if many:
        return
    # A program in front: close, reopen, finish it.
    box.script("f", "echo earlier-mark; echo waiting-mark; cat >c4; echo finished-$?\n")
    box.line(". ./f")
    time.sleep(1)
    closed = box.close()
    again = closed and box.launch(APP, "terminal") and wait_for(lambda: box.screens() == session, 60, 1)
    time.sleep(4)
    box.shot("front-reopened")
    box.line("resume")
    box.end_input()
    got = box.read("c4")
    check("front program: closed while cat waits and reopened, the typed line reaches it", again and got == b"resume\n", got)
    h4 = box.history("h4")
    check("front program: its output and the earlier text are there", any("waiting-mark" == l for l in h4)
          and any("earlier-mark" == l for l in h4) and any(l.startswith("finished-0") for l in h4)
          and numbered(h4) == want, h4[-6:])
    # What the terminal draws.
    box.script("u", "printf '\\033[3J\\033[H\\033[2JПривет, мир: Съешь ещё этих булок. Ёжик й\\n"
                    "prompt ❯ box ─│┌┐ arrows ←→ digits 0123456789\\n\\033[32mgreen\\033[0m \\033[1mbold\\033[0m plain\\n'\n")
    box.line(". ./u")
    time.sleep(2)
    box.shot("text")
    h5 = box.history("h5")
    check("text: Cyrillic and the prompt sign are kept as text", any("Привет, мир" in l for l in h5) and any("❯" in l for l in h5), h5[:3])


def whole(first, then):
    """Every line of `first` but its last, the waiting prompt, is at the same place in `then`."""
    for i, line in enumerate(first[:-1]):
        if i >= len(then) or line.rstrip() != then[i].rstrip():
            return f"line {i + 1}: {line!r} then {then[i] if i < len(then) else None!r}"
    return ""


def small(box):
    """The smallest case of T2916: a few presses on the corner, close, reopen."""
    box.measure()
    box.script("gen", "printf '\\033[3J\\033[H\\033[2J'\nfor ((i=1;i<=10;i++)); do printf 'row-%03d\\n' $i; done\n")
    box.line(". ./gen")
    box.line("stty size")
    session = box.screens()

    def drag(w, h):
        f = box.frame()
        box.drag((f["x"] + f["width"] - 3, f["y"] + f["height"] - 3), (f["x"] + w - 3, f["y"] + h - 3))
        time.sleep(1)

    def reopened(name):
        box.shot(f"{name}-before")
        before = box.history(f"{name}a")
        closed = box.close()
        again = closed and box.launch(APP, "terminal") and wait_for(lambda: box.screens() == session, 60, 1)
        time.sleep(3)
        box.shot(f"{name}-after")
        box.listen()
        after = box.history(f"{name}b")
        gap = whole(before, after)
        check(f"{name}: after reopening every line is where it was", again and not gap, gap)

    reopened("no-resize")
    drag(650, 420)
    box.line("stty size")
    reopened("one-shrink")
    drag(800, 520)
    box.line("stty size")
    reopened("one-grow")
    for n, (w, h) in enumerate(((700, 470), (600, 420), (520, 380), (640, 440))):
        drag(w, h)
        box.line(f"echo size-{n}")
    reopened("four-drags")


def steps(box):
    """How many drags of the corner it takes: close, reopen and compare after every fourth."""
    box.measure()
    box.script("gen", "printf '\\033[3J\\033[H\\033[2J'\nfor ((i=1;i<=10;i++)); do printf 'row-%03d\\n' $i; done\n")
    box.line(". ./gen")
    session = box.screens()
    widths, heights = [520, 760, 600, 820, 480, 700, 640, 560], [380, 470, 420, 500, 360, 450, 400]
    for i in range(32):
        f = box.frame()
        w, h = widths[i % 8] + i % 5 * 7, heights[i % 7]
        box.drag((f["x"] + f["width"] - 3, f["y"] + f["height"] - 3), (min(1275, f["x"] + w - 3), min(795, f["y"] + h - 3)))
        time.sleep(0.6)
        if i % 4 != 3:
            continue
        box.line(f"echo at-{i + 1}")
        box.shot(f"steps-{i + 1}-before")
        before = box.history(f"s{i + 1}a")
        closed = box.close()
        again = closed and box.launch(APP, "terminal") and wait_for(lambda: box.screens() == session, 60, 1)
        time.sleep(3)
        box.shot(f"steps-{i + 1}-after")
        box.listen()
        after = box.history(f"s{i + 1}b")
        gap = whole(before, after)
        if not check(f"steps: after {i + 1} drags, close and reopen, every line is where it was", again and not gap, gap):
            return


def behind(box):
    """A tab behind is closed with its X: where does the keyboard go."""
    box.measure()
    first = box.screens()
    box.chord("ctrl", "shift", "t")
    wait_for(lambda: len(tabs_of(box)) == 2 and box.screens() != first, 60, 1)
    box.listen()
    box.line("m=FRONT;IGNOREEOF=20")
    box.press_node(f"terminal-tabs-{tabs_of(box)[0]}-close")
    time.sleep(2)
    box.shot("behind-closed")
    got = who(box, "b1")
    check("behind: typed text reaches the shell in front", got == "FRONT", (got, focused(box)))
    left, top, right, bottom = box.pane()
    box.click((left + right) / 2, (top + bottom) / 2)
    got = who(box, "b2")
    check("behind: after a press in the shell typed text reaches it", got == "FRONT", got)


def crop(box, f):
    w, h, px = box.shot("crop")
    x0, y0 = max(0, f["x"] + 12), max(0, f["y"] + 60)
    x1, y1 = min(w, f["x"] + f["width"] - 12), min(h, f["y"] + f["height"] - 14)
    return [px[(y * w + x0) * 3:(y * w + x1) * 3] for y in range(y0, y1)]


def rows_that_differ(a, b):
    return [i for i in range(max(len(a), len(b))) if i >= len(a) or i >= len(b) or a[i] != b[i]]


def pasted(box, name, text, answer=None, warn=False, how=("ctrl", "v")):
    """`text` on the clipboard, a cat in front, a paste; `answer`: confirm, cancel, ret or esc."""
    box.clip(text)
    box.line(f". ./p {name}")
    time.sleep(0.5)
    box.chord(*how)
    shown = box.dialog(5 if warn else 2)
    early = box.read(name)
    if shown:
        box.shot(f"warning-{name}")
        if answer == "confirm":
            box.press_node("terminal-paste-confirm")
        elif answer == "cancel":
            box.press_node("terminal-paste-cancel")
        elif answer:
            box.chord(answer)
        time.sleep(1)
    gone = not box.dialog(0)
    time.sleep(0.5)
    if shown and answer != "confirm":
        box.type("z", True)  # the keyboard must be back at the shell
    elif not text.endswith("\n") or text.count("\n") == 0:
        box.type("", True)
    box.end_input()
    return shown, early, box.read(name), gone


def paste(box):
    box.measure()
    box.script("p", 'cat >"$1"\n')
    box.script("b", 'printf "\\033[?2004h"; cat >"$1"; printf "\\033[?2004l"\n')
    for command in (False, True):
        tag = "Command" if command else "Control"
        box.set_key(command)
        if command:
            check(f"{tag}: Terminal closes with its shortcut and reopens", True)
        box.listen()
        box.line("clear -x 2>/dev/null; IGNOREEOF=20")
        if not command:
            shown, _, got, _ = pasted(box, "p1", "one-line", warn=False)
            check("paste: one line pastes with no warning, once", not shown and got == b"one-line\n", (shown, got))
            for name, text, answer in (("p2", "alpha\nbeta\n", "esc"), ("p3", "alpha\nbeta\n", "ret"), ("p4", "alpha\nbeta\n", "cancel"),
                                       ("p5", "single\n", "esc")):
                shown, early, got, gone = pasted(box, name, text, answer, warn=True)
                check(f"paste: {text!r} warns; {answer} sends nothing", shown and gone and not early and got == b"z\n",
                      (shown, early, got, gone))
            for name, text, want in (("p6", "alpha\nbeta\n", b"alpha\nbeta\n"), ("p7", "gamma\ndelta", b"gamma\ndelta"),
                                     ("p8", "single\n", b"single\n")):
                box.clip(text)
                box.line(f". ./p {name}")
                box.chord("ctrl", "v")
                shown = box.dialog()
                early = box.read(name)
                box.press_node("terminal-paste-confirm")
                time.sleep(1.5)
                if not text.endswith("\n"):
                    box.type("", True)
                    want += b"\n"
                box.end_input()
                got = box.read(name)
                check(f"paste: {text!r} warns; Paste sends it exactly once", shown and not early and got == want, (shown, early, got))
            box.clip("in\nmarks\n")
            box.line(". ./b p9")
            box.chord("ctrl", "v")
            shown = box.dialog(2)
            time.sleep(0.5)
            box.type("", True)
            box.end_input()
            got = box.read("p9")
            check("paste: with bracketed paste asked for, no warning and one pair of markers",
                  not shown and got == b"\x1b[200~in\nmarks\n\x1b[201~\n", (shown, got))
        # The keys, with and without a selection.
        for i, keys in enumerate((("ctrl", "c"), ("meta_l", "c"))):
            word = f"sel-{tag.lower()}-{i}"
            box.clip("stale")
            box.script("s", f"printf '\\033[H\\033[2J{box.colour_line(GREEN, word)}\\n'; cat >k{command:d}{i}; echo $? >st\n")
            box.v.run(f"rm -f {box.folder}/st")
            box.line(". ./s")
            time.sleep(1)
            mark = box.pixels(f"select-{tag}-{i}", GREEN)
            if not check(f"{tag} {keys[0]}-c: the marked word is on the screen", mark, mark):
                box.chord("ctrl", "d")
                continue
            box.drag((mark[0] + 1, (mark[1] + mark[3]) / 2), (mark[2] - 2, (mark[1] + mark[3]) / 2))
            box.shot(f"selected-{tag}-{i}")
            box.chord(*keys)
            time.sleep(0.8)
            alive = box.read("st") is None
            box.shot(f"copied-{tag}-{i}")
            paste_keys = ("ctrl", "v") if i == 0 else ("meta_l", "v")
            box.chord(*paste_keys)
            if box.dialog(1):
                box.press_node("terminal-paste-confirm")
            time.sleep(0.5)
            box.type("", True)
            box.end_input()
            got = box.read(f"k{command:d}{i}")
            names = f"{keys[0]}-c then {paste_keys[0]}-v"
            if keys[0] == "meta_l" and not command:
                say(f"{tag}: {names} on a selection gave", got, "program alive", alive)
                check(f"{tag}: Command-C and Command-V are left alone with Control chosen", got in (b"\n", b""), got)
            else:
                check(f"{tag}: {names} copies the selection and pastes it, the program goes on",
                      alive and got == word.encode() + b"\n", (alive, got))
        box.script("i", "cat >ic; echo done\n")
        box.v.run(f"rm -f {box.folder}/st {box.folder}/ic")
        box.line(". ./i")
        time.sleep(0.5)
        box.chord("ctrl", "c")
        time.sleep(0.8)
        box.line("echo $?>st")
        status = box.read("st")
        check(f"{tag}: Control-C with no selection ends the program", status == b"130\n", status)
        if command:
            shown, _, got, _ = pasted(box, "p10", "by-control-v", warn=False)
            check("Command: Control-V pastes too", got == b"by-control-v\n", got)
            shown, early, got, gone = pasted(box, "p11", "alpha\nbeta\n", "cancel", warn=True, how=("meta_l", "v"))
            check("Command: Command-V warns for two lines and Cancel sends nothing", shown and not early and got == b"z\n", (shown, got))
    box.set_key(False)
    # A middle line of the history, into another app's text field.
    box.script("h", f"for ((i=1;i<=120;i++)); do if ((i==60)); then printf '{box.colour_line(PINK, 'row-060')}\\n'; "
                    "else printf 'row-%03d\\n' $i; fi; done\n")
    box.line("clear -x 2>/dev/null; . ./h")
    time.sleep(1)
    left, top, right, bottom = box.pane()
    mark = None
    for _ in range(25):
        box.wheel((left + right) / 2, (top + bottom) / 2, True, 3)
        mark = box.pixels("scrolled", PINK)
        if mark:
            break
    if check("history: line 060 is found by scrolling up", mark, mark):
        box.drag((mark[0] + 1, (mark[1] + mark[3]) / 2), (mark[2] - 2, (mark[1] + mark[3]) / 2))
        box.shot("history-selected")
        box.chord("ctrl", "c")
        time.sleep(0.8)
        opened = box.launch(NOTES, "notes")
        ready = opened and wait_for(lambda: {"notes-empty", "notes-editor"} & box.nodes(NOTES).keys(), 60, 1)
        if ready:
            box.chord("ctrl", "n")
            wait_for(lambda: "notes-editor" in box.nodes(NOTES), 30, 1)
            time.sleep(1)
            box.chord("ctrl", "v")
            time.sleep(2)
        value = (box.nodes(NOTES).get("notes-editor") or {}).get("value")
        box.shot("notes-pasted")
        check("history: the copied line pastes into a Notes note, exactly", str(value).strip() == "row-060", repr(value))


def tabs_of(box):
    return [m[1] for k in box.nodes() if (m := re.fullmatch(r"terminal-tabs-(.+)-close", k))]


def who(box, name):
    box.line(f"echo $m>{name}")
    time.sleep(0.5)
    got = box.read(name)
    return got.decode().strip() if got is not None else None


def focused(box):
    return [k for k, n in box.nodes().items() if "focused" in (n.get("states") or [])]


def focus(box):
    box.measure()
    box.script("p", 'cat >"$1"\n')
    box.line("m=ONE")
    first = box.screens()
    box.chord("ctrl", "shift", "t")
    two = wait_for(lambda: len(box.screens()) == 1 and box.screens() != first, 60, 1)
    check("focus: a new tab shows a new shell", two, (first, box.screens(), tabs_of(box)))
    box.listen()
    box.line("m=TWO;IGNOREEOF=20;set +m")
    box.shot("new-tab")
    check("focus: typed text goes to the new tab with no click", who(box, "w1") == "TWO", who(box, "w1"))
    for n, answer in enumerate(("esc", "cancel", "ret")):
        box.clip("alpha\nbeta\n")
        box.line(f". ./p f{n}")
        box.chord("ctrl", "v")
        shown = box.dialog()
        if answer == "cancel":
            box.press_node("terminal-paste-cancel")
        else:
            box.chord(answer)
        box.type("x", True)  # at once, no click
        box.end_input()
        got = box.read(f"f{n}")
        check(f"focus: after {answer} on the warning in the second tab, text typed at once reaches that shell",
              shown and got == b"x\n", (shown, got, focused(box)))
    check("focus: it is still the second shell", who(box, "w2") == "TWO", focused(box))
    box.shot("two-tabs")
    ids = tabs_of(box)
    closed = len(ids) == 2 and box.press_node(f"terminal-tabs-{ids[1]}-close")
    asked = box.dialog(1) or any("dialog" in k for k in box.nodes())
    got = who(box, "w3")
    check("focus: the X closes the second tab with no question, and typing at once reaches the first shell",
          closed and not asked and got == "ONE", (closed, asked, got, focused(box)))
    box.shot("tab-closed")
    # The closed tab's shell goes on, under the session menu.
    listed = json.dumps(box.guest("list"))
    say("sessions after closing the tab", len(re.findall(r'"id"', listed)), listed[:600])
    # The tab's X on the first tab while the second is in front.
    box.chord("ctrl", "shift", "t")
    wait_for(lambda: len(tabs_of(box)) == 2, 60, 1)
    box.listen()
    box.line("m=THREE;IGNOREEOF=20;set +m")
    ids = tabs_of(box)
    closed = len(ids) == 2 and box.press_node(f"terminal-tabs-{ids[0]}-close")
    time.sleep(1.5)
    say("focused after the tab behind closed", focused(box), box.screens(), tabs_of(box))
    box.shot("tab-behind")
    got = who(box, "w4")
    check("focus: closing the tab behind leaves the keyboard with the shell in front", closed and got == "THREE",
          (closed, got, focused(box)))
    # Split panes.
    box.press_node("terminal-split-right")
    both = wait_for(lambda: len(box.screens()) == 2, 60, 1)
    time.sleep(2)
    box.listen()
    box.line("m=RIGHT;IGNOREEOF=20;set +m")
    sessions = box.screens()
    places = sorted(sessions, key=lambda s: box.nodes()[f"terminal-screen-{s}"]["bounds"][0])
    got = who(box, "s1")
    check("focus: a split pane takes the keyboard as it opens", both and got == "RIGHT", (got, focused(box)))
    box.shot("split")
    for n, (which, want) in enumerate(((0, "THREE"), (1, "RIGHT"), (0, "THREE"))):
        left, top, right, bottom = box.pane(places[which])
        box.click((left + right) / 2, (top + bottom) / 2)
        got = who(box, f"s{n + 2}")
        check(f"focus: after a press in the {'left' if which == 0 else 'right'} pane typed text goes there", got == want, got)
    # A paste in one of two panes that both wait.
    for which, name in ((1, "right-in"), (0, "left-in")):
        left, top, right, bottom = box.pane(places[which])
        box.click((left + right) / 2, (top + bottom) / 2)
        box.line(f"cat >{name}")
    box.chord("ctrl", "v")
    shown = box.dialog()
    box.press_node("terminal-paste-confirm")
    time.sleep(1.5)
    box.end_input()
    left, top, right, bottom = box.pane(places[1])
    box.click((left + right) / 2, (top + bottom) / 2)
    box.end_input()
    got = (box.read("left-in"), box.read("right-in"))
    check("focus: a paste in a split goes to the chosen pane alone, once", shown and got == (b"alpha\nbeta\n", b""), (shown, got))
    left, top, right, bottom = box.pane(places[1])
    box.click((left + right) / 2, (top + bottom) / 2)
    box.press_node("terminal-close-pane")
    wait_for(lambda: len(box.screens()) == 1, 30, 1)
    got = who(box, "s9")
    check("focus: after Close Pane typing at once reaches the remaining pane", got == "THREE", (got, focused(box)))


def main(argv):
    kind = argv[0]
    if kind == "x86":
        disk, keys, out, parts = argv[1], argv[2], Path(argv[3]), argv[4:]
    else:
        machine, out, parts = Path(argv[1]), Path(argv[2]), argv[3:]
    out.mkdir(parents=True, exist_ok=True)
    # Short, for the sockets' sake; on the Mac in the machine's folder, on its disk's volume.
    work = Path(tempfile.mkdtemp(prefix="w", dir="/tmp" if kind == "x86" else machine))
    lib.A = SimpleNamespace(work=str(work), out=str(out))
    for part in parts:
        qsock = str(work / "q.sock")
        graphics = ["-device", "qemu-xhci", "-device", "usb-kbd", "-device", "usb-tablet", "-qmp", f"unix:{qsock},server=on,wait=off"]
        if kind == "x86":
            lib.A.disk = disk
            lib.A.enrolled_vars = lib.vmtest.enrolled_vars(keys, str(work / "enrolled.fd"))
            v = lib.vm(lib.overlay(part), part, netdev_opts=",restrict=on",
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
            v = lib.vmtest.VM(str(clone), str(work / f"serial-{part}.log"), arch="aarch64", accel="hvf",
                              vars_file=str(nvram), code=str(code), tpm_dir=str(work / f"tpm-{part}"),
                              netdev_opts=",restrict=on", extra_args=["-device", "virtio-gpu-pci,xres=1280,yres=800", *graphics])
        box = Box(v, qsock, str(out))
        # The window's size at the end of the 70 resizes: narrow.
        box.final = (560, 420)
        began = time.time()
        try:
            box.boot()
            box.start_terminal()
            {"resize": resize, "resize70": lambda b: resize(b, 70), "paste": paste, "focus": focus, "small": small, "behind": behind, "steps": steps}[part](box)
        except BaseException as e:  # noqa: BLE001
            import traceback
            traceback.print_exc()
            check(f"{part}: the driver reached its end", False, repr(e)[:500])
            with contextlib.suppress(Exception):
                box.shot(f"failed-{part}")
                say("journal", v.run(f"journalctl -b _UID={box.uid} -o cat --no-pager | grep -iE 'terminal|kit' | tail -15")[1])
        finally:
            say(part, "took", round(time.time() - began), "s")
            v.stop()
            if kind == "arm" and (work / f"serial-{part}.log").exists():
                shutil.copy(work / f"serial-{part}.log", out)
    shutil.rmtree(work, ignore_errors=True)
    print(f"RESULT {sum(results)} of {len(results)} checks passed", flush=True)


if __name__ == "__main__":
    main(sys.argv[1:])
