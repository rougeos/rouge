#!/usr/bin/env python3
"""How the real command-line tools copy and paste under our compositor (T1008),
by hand: wl-copy and wl-paste as Neovim, tmux and scripts call them, typed in
foot; the same in a sandbox of its own; and an X11 app through
xwayland-satellite. The check's step `copy_tools` has the protocol's side.

    TOOLKITS_EXTRA="foot wl-clipboard neovim tmux xwayland-satellite xclip libXmu" fetch.sh build/toolkits
    dbus-run-session -- python3 copy_tools.py --root build/toolkits/root --target target/checked

One JSON line for each case: `copied` or `pasted`, what another window then
finds or what the program printed; `ends`, whether the tool ended by itself
(wl-copy serves what it holds until something else is copied); `windows`, the
tools' own windows that are left; `keyboard_left`, how often the terminal lost
the keyboard; and of an editor whether it still `obeys`.

Everything typed goes in through the control socket's test input.
"""
import argparse
import json
import os
import re
import shutil
import socket
import struct
import subprocess
import sys
import tempfile
import time

import toolkits

SHIFT = 42
KEYS = {**dict(zip("qwertyuiop", range(16, 26))), **dict(zip("asdfghjkl", range(30, 39))), **dict(zip("zxcvbnm", range(44, 51))), "\n": 28, " ": 57}
SHIFTED = {'"': 40, "+": 13, "*": 9, ":": 39, "!": 2}


def sandbox(rt, name, path):
    """A sandbox's socket the compositor is told of (wp_security_context_v1),
    on the wire; what is returned keeps it open."""
    listen = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    listen.bind(os.path.join(rt, name))
    listen.listen(16)
    end, theirs = os.pipe()
    s = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    s.settimeout(5)
    s.connect(path)

    def text(t):
        b = t.encode() + b"\0"
        return struct.pack("<I", len(b)) + b + bytes(-len(b) % 4)

    def send(obj, op, body=b"", fds=()):
        socket.send_fds(s, [struct.pack("<IHH", obj, op, 8 + len(body)) + body], list(fds))

    def until_done(callback):
        """The globals told, up to that callback's answer."""
        buf, found = b"", {}
        while True:
            while len(buf) >= 8:
                obj, op, size = struct.unpack("<IHH", buf[:8])
                if len(buf) < size:
                    break
                b, buf = buf[8:size], buf[size:]
                if obj == 2 and op == 0:
                    n = struct.unpack("<I", b[4:8])[0]
                    found[b[8:7 + n].decode()] = struct.unpack("<I", b[:4])[0]
                elif obj == 1 and op == 0:
                    raise RuntimeError(f"the compositor refused the sandbox: {b!r}")
                elif obj == callback:
                    return found
            more = s.recv(1 << 16)
            if not more:
                raise RuntimeError("the compositor closed the sandbox's connection")
            buf += more

    send(1, 1, struct.pack("<I", 2))  # wl_display.get_registry
    send(1, 0, struct.pack("<I", 3))  # wl_display.sync
    manager = until_done(3)["wp_security_context_manager_v1"]
    send(2, 0, struct.pack("<I", manager) + text("wp_security_context_manager_v1") + struct.pack("<II", 1, 4))
    send(4, 1, struct.pack("<I", 5), (listen.fileno(), theirs))
    for op, said in ((1, "org.example.Sandbox"), (2, "org.example.DevEnvironment")):
        send(5, op, text(said))
    send(5, 4)  # commit
    send(1, 0, struct.pack("<I", 6))
    until_done(6)
    s.close()
    os.close(theirs)
    return listen, end


class Desk:
    """The compositor, a terminal at a time, and another window to paste in."""

    def __init__(self, args):
        self.root = os.path.abspath(args.root)
        self.bin = os.path.join(self.root, "usr/bin")
        self.work = tempfile.mkdtemp(prefix="toolkits-copy-")
        target = os.path.abspath(args.target)
        self.comp, self.rt, self.ctl = toolkits.start_compositor(os.path.join(target, "rouge-compositor"), self.work, 1)
        self.env = toolkits.client_env(self.root, self.rt, [])
        self.env.update(PATH=self.bin + ":" + os.environ["PATH"], VIMRUNTIME=os.path.join(self.root, "usr/share/nvim/runtime"),
                        XDG_CONFIG_HOME=os.path.join(self.work, "none"), LC_ALL="C.UTF-8", TERM="xterm-256color",
                        TERMINFO_DIRS=os.path.join(self.root, "usr/share/terminfo") + ":/usr/share/terminfo")
        with open(os.path.join(self.work, "lines.txt"), "w") as f:
            f.write("first line\nsecond line\n")

    def windows(self):
        return [w for w in self.ctl.ask({"cmd": "windows"})["windows"] if w["mapped"]]

    def typed(self, text, gap=0.09):
        for ch in text:
            code = SHIFTED.get(ch) or KEYS[ch]
            for c in ([SHIFT, code] if ch in SHIFTED else [code]):
                self.ctl.ask({"cmd": "test_key", "code": c, "state": "press"})
            time.sleep(0.03)
            for c in ([code, SHIFT] if ch in SHIFTED else [code]):
                self.ctl.ask({"cmd": "test_key", "code": c, "state": "release"})
            time.sleep(gap)

    def terminal(self, argv, **env):
        """foot, in front, running `argv`."""
        before = {w["id"] for w in self.windows()}
        self.log = os.path.join(self.work, "foot.log")
        with open(self.log, "w") as log:
            # (Its own log only: what a tool prints is what the editor pastes.)
            p = subprocess.Popen([os.path.join(self.bin, "foot"), "env", "-u", "WAYLAND_DEBUG"] + argv, env=dict(self.env, WAYLAND_DEBUG="client", **env), stdout=log, stderr=log,
                                 start_new_session=True)
        end = time.monotonic() + 20
        while time.monotonic() < end:
            new = [w for w in self.windows() if w["id"] not in before]
            if new:
                self.ctl.ask({"cmd": "test_focus", "id": new[0]["id"]})
                time.sleep(1.5)
                return p, new[0]["id"]
            time.sleep(0.05)
        raise RuntimeError("the terminal did not open: " + open(self.log, errors="replace").read()[-1500:])

    def tool(self, *argv, stdin=None, env=None, timeout=5):
        """What a tool prints; None if it does not end. (Given to a file: what
        wl-copy leaves behind keeps a pipe open.)"""
        with open(os.path.join(self.work, "out"), "w+") as out:
            try:
                subprocess.run([os.path.join(self.bin, argv[0]), *argv[1:]], env=dict(self.env, **(env or {})), input=stdin, text=True, stdout=out,
                               stderr=subprocess.STDOUT, timeout=timeout)
            except subprocess.TimeoutExpired:
                return None
            out.seek(0)
            return out.read().strip()

    def kept(self):
        """The tools' windows, and how often the terminal lost the keyboard."""
        left = len(re.findall(r"wl_keyboard[#@]\d+\.leave", open(self.log, errors="replace").read()))
        return {"windows": [w["title"] for w in self.windows() if "clipboard" in w["app_id"] + w["title"]], "keyboard_left": left}

    def end(self, *procs):
        for p in procs:
            toolkits.stop_window(p)
        for name in ("wl-copy", "wl-paste", "nvim", "xclip"):
            subprocess.run(["pkill", "-KILL", "-x", name], capture_output=True)

    def close(self):
        self.comp.terminate()
        try:
            self.comp.wait(10)
        except subprocess.TimeoutExpired:
            self.comp.kill()
        shutil.rmtree(self.work, ignore_errors=True)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--root", default="build/toolkits/root")
    ap.add_argument("--target", default="target/checked", help="where the compositor was built")
    d = Desk(ap.parse_args())
    lines = os.path.join(d.work, "lines.txt")
    editor = ["nvim", "-u", "NONE", lines]

    def say(case, **what):
        print(json.dumps({"case": case, **what}), flush=True)

    def obeys(window):
        """Whether the editor still does as it is told."""
        d.typed(":q!\n")
        end = time.monotonic() + 4
        while time.monotonic() < end and any(w["id"] == window for w in d.windows()):
            time.sleep(0.1)
        return not any(w["id"] == window for w in d.windows())

    def written():
        """What the editor has now, written out by itself."""
        d.typed(":w\n")
        time.sleep(0.5)
        return open(lines).read()

    def edit(case, keys, env, paste):
        with open(lines, "w") as f:
            f.write("first line\nsecond line\n")
        d.tool("wl-copy", "from outside")
        p, w = d.terminal(editor, **env)
        d.typed(keys)
        time.sleep(1.5)
        kept = d.kept()
        got = {"pasted": written()} if paste else {"copied": d.tool("wl-paste", "-n")}
        say(case, **got, **kept, obeys=obeys(w))
        d.end(p)

    def script(case, words, keys="\n", wait=1.5, env=None):
        d.tool("wl-copy", "from outside")
        p, _ = d.terminal(words, **(env or {}))
        d.typed(keys)
        time.sleep(wait)
        say(case, copied=d.tool("wl-paste", "-n"), **d.kept())
        d.end(p)

    held = None
    try:
        copies = "echo from the tool | wl-copy"
        tmux = ["tmux", "-S", os.path.join(d.work, "tmux"), "-f", "/dev/null", "new"]
        script("a command, after Return", ["sh", "-c", f"read x; {copies}; sleep 60"])
        script("the same, and two letters typed after it", ["sh", "-c", f"read x; sleep 0.3; {copies}; sleep 60"], keys="\nyy")
        both = ["sh", "-c", f"read x; {copies}; wl-paste | sed s/$/,pasted/ | wl-copy; sleep 60"]
        script("wl-copy and wl-paste in one line", both)
        script("12 s after Return", ["sh", "-c", f"read x; sleep 12; {copies}; sleep 60"], wait=14)
        script("in tmux", tmux + [f"read x; {copies}; sleep 60"])
        subprocess.run([os.path.join(d.bin, "tmux"), "-S", os.path.join(d.work, "tmux"), "kill-server"], env=d.env, capture_output=True)
        script("after setsid -f", ["sh", "-c", f"read x; setsid -f sh -c '{copies}'; sleep 60"])
        edit('Neovim, "+yy', '"+yy', {}, False)
        edit('Neovim, "+p', '"+p', {}, True)
        # The register of text that is only selected, which nobody has here.
        edit('Neovim, "*yy', '"*yy', {}, False)
        edit('Neovim, "*p', '"*p', {}, True)
        for selected in (["wl-paste", "-p"], ["wl-copy", "-p", "chosen"]):
            say(" ".join(selected), printed=d.tool(*selected), ends=d.tool(*selected) is not None)
        d.end()

        # The same tools in a sandbox: the window is their only way.
        held = sandbox(d.rt, "box", os.path.join(d.rt, "toolkits"))
        box = {"WAYLAND_DISPLAY": os.path.join(d.rt, "box")}
        script("in a sandbox: wl-copy and wl-paste in one line", both, env=box)
        for case, keys, paste in (('in a sandbox: Neovim, "+yy', '"+yy', False), ('in a sandbox: Neovim, "+p', '"+p', True)):
            edit(case, keys, box, paste)
        # Its window closed for it, as a person or a dock would.
        d.tool("wl-copy", "from outside")
        p, _ = d.terminal(["sleep", "60"])
        out = open(os.path.join(d.work, "closed"), "w")
        paste = subprocess.Popen([os.path.join(d.bin, "wl-paste")], env=dict(d.env, **box), stdout=out, stderr=out)
        time.sleep(1.5)
        waits = paste.poll() is None
        for w in d.windows():
            if "clipboard" in w["app_id"] + w["title"]:
                d.ctl.ask({"cmd": "close", "id": w["id"]})
        time.sleep(1)
        say("in a sandbox: wl-paste, its window then closed", waits=waits, ends=paste.poll() is not None, printed=open(out.name).read().strip())
        d.end(p)

        # X11 apps read what is copied only while one of them has the keyboard.
        x = open(os.path.join(d.work, "x11.log"), "w")
        bridge = subprocess.Popen([os.path.join(d.bin, "xwayland-satellite"), ":87"], env=dict(d.env, WAYLAND_DEBUG="client"), stdout=x, stderr=x,
                                  start_new_session=True)
        time.sleep(3)
        d.tool("wl-copy", "from outside")
        read = lambda: d.tool("xclip", "-selection", "clipboard", "-o", env={"DISPLAY": ":87"})
        p, _ = d.terminal(["sleep", "60"])
        behind = read()
        before = {w["id"] for w in d.windows()}
        app = subprocess.Popen([sys.executable, os.path.join(toolkits.HERE, "first_frame_app.py"), "gtk3"], stdin=subprocess.PIPE, stdout=x, stderr=x,
                               env=dict(d.env, GDK_BACKEND="x11", DISPLAY=":87"), start_new_session=True)
        end = time.monotonic() + 20
        while time.monotonic() < end and not (new := [w for w in d.windows() if w["id"] not in before]):
            time.sleep(0.1)
        d.ctl.ask({"cmd": "test_focus", "id": new[0]["id"]})
        time.sleep(1)
        asked = sorted(set(re.findall(r'bind\(\d+, (?:Some\()?"(\w*(?:data|selection)\w*)"', open(x.name, errors="replace").read())))
        say("X11 apps", with_none_in_front=behind, with_one_in_front=read(), bridge_uses=asked)
        d.end(p, app, bridge)
    finally:
        d.end()
        if held:
            held[0].close()
            os.close(held[1])
        d.close()


if __name__ == "__main__":
    main()
