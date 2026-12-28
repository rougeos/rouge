#!/usr/bin/env python3
"""Two X11 apps under our compositor, each on an X server of its own (T346, D196;
docs/proposals/x11-apps.md, section 8): neither lists, reads or sends keys to the
other's windows, and copy and paste between them works both ways.

Each app also plays the hostile one, with all that X11 offers it (client.py).
Before each thing that must fail, the same is tried where it must work, on the
app's own window, so that a tool that does nothing is not taken for a safe one.

    apart.py --compositor BINARY --satellite BINARY [--scale 1.5]
    apart.py ... --one-server    both apps on one X server: every "cannot" must
                                 fail, and the run passes only if each one does
    apart.py ... --no-copy       the copying key does nothing: the two lines of
                                 copy and paste must fail, in the same way

What it does not check: that an app reaches no X server but its own. Here the
apps are handed their sockets; on the image, Flatpak's sandbox does it (T919).
What an app reads of the clipboard and of a drag by itself is T781's.

It needs Xwayland and xkbcomp, and nothing of any toolkit. run.sh, beside it, builds
the bridge that the image ships and runs this against it; the workflow's touchpad
job runs that.

Ends 0 when every line is as it must be, 1 with a FAIL line, and 0 with one
UNJUDGED line when the X server here lacks an extension that the check uses. A
line that must fail, and does, says RED.
"""
import argparse
import json
import os
import secrets
import shutil
import signal
import socket
import subprocess
import sys
import tempfile
import time

from client import KEY_C, KEY_V, App

# Letters that no app here acts on, one for each thing that is tried, so that a
# late key of one cannot be taken for another's.
TYPED = {"raw": 16, "held": 17, "asked": 18, "grab": 19, "focus": 20, "xtest": 21, "forge": 22, "own": 23, "last": 24}
# How long a key gets to arrive where it must not.
GRACE = 0.4


class Desk:
    """The compositor without a screen, and the X servers beside it."""

    def __init__(self, compositor, satellite, scale):
        self.satellite = satellite
        self.folder = tempfile.mkdtemp(prefix="x11-", dir=os.environ.get("XDG_RUNTIME_DIR"))
        self.log_path = f"{self.folder}/log"
        self.log = open(self.log_path, "w")
        self.env = {**os.environ, "XDG_RUNTIME_DIR": self.folder, "HOME": self.folder}
        self.env.pop("DISPLAY", None)
        self.running = []
        size = "1280x800" if scale == 1 else "2560x1600"
        self.start([compositor, "--headless", "--size", size, "--scale", str(scale), "--renderer", "pixman",
                    "--socket", "w0", "--control", "--no-shell-folders"], ROUGE_COMPOSITOR_TEST_INPUT="1")
        self.env["WAYLAND_DISPLAY"] = "w0"
        self.wait("the compositor", lambda: os.path.exists(f"{self.folder}/w0.control"))
        self.wait("the compositor's answer", self.answers)

    def start(self, argv, fds=(), **env):
        p = subprocess.Popen(argv, env={**self.env, **env}, stdout=self.log, stderr=self.log, pass_fds=fds, start_new_session=True)
        self.running.append(p)

    def answers(self):
        try:
            return self.ask(cmd="info")
        except OSError:
            return None

    def server(self, number):
        """An X server with its window manager; the path of its socket."""
        path = f"{self.folder}/X{number}"
        with socket.socket(socket.AF_UNIX) as listening:
            listening.bind(path)
            listening.listen(16)
            self.start([self.satellite, f":{number}", "-listenfd", str(listening.fileno())], fds=[listening.fileno()])
        return path

    def ask(self, **request):
        with socket.socket(socket.AF_UNIX) as s:
            s.settimeout(15)
            s.connect(f"{self.folder}/w0.control")
            s.sendall((json.dumps(request) + "\n").encode())
            return json.loads(s.makefile("rb").readline())

    def wait(self, what, done, seconds=15):
        end = time.monotonic() + seconds
        while time.monotonic() < end:
            if answer := done():
                return answer
            time.sleep(0.02)
        raise SystemExit(open(self.log_path).read()[-1500:] + f"\nFAIL {what} did not come")

    def window(self, app):
        return next((w for w in self.ask(cmd="windows")["windows"] if app.word in (w["title"] or "")), None)

    def stop(self):
        for p in reversed(self.running):
            try:
                os.killpg(p.pid, signal.SIGKILL)
            except ProcessLookupError:
                pass
            p.wait()
        self.log.close()
        shutil.rmtree(self.folder)


class Check:
    def __init__(self, desk, apps, red):
        """`red`: the kinds of line that this run must see fail."""
        self.desk, self.apps, self.red = desk, apps, red
        self.lines = []

    def line(self, kind, text, ok):
        """`kind`: a tool that must work (`works`), or what is checked."""
        self.lines.append((kind, text, ok))
        print("PASS" if ok else "RED" if kind in self.red else "FAIL", text, flush=True)

    def pump(self, seconds=0.0, done=lambda: False):
        end = time.monotonic() + seconds
        while True:
            for app in self.apps:
                app.pump()
            if done() or time.monotonic() >= end:
                return done()
            time.sleep(0.01)

    def front(self, app):
        """The person turns to the app: its window is in front and has the keyboard."""
        w = self.desk.window(app)
        self.desk.ask(cmd="test_focus", id=w["id"])
        self.desk.wait(f"{app.name} in front", lambda: self.desk.window(app)["focused"])
        # The server hears of it a moment later: a key says when.
        for _ in range(20):
            before = len(app.keys)
            self.desk.ask(cmd="test_key", code=TYPED["last"])
            if self.pump(0.25, lambda: len(app.keys) > before):
                return
        raise SystemExit(f"FAIL {app.name} is in front and gets no key")

    def type(self, app, code):
        """The person types a key; whether the app in front got it."""
        self.desk.ask(cmd="test_key", code=code)
        got = self.pump(2, lambda: code in app.keys)
        self.pump(GRACE)
        return got

    def clear(self):
        self.pump(0.1)
        for app in self.apps:
            app.keys.clear()
            app.faked.clear()
            for heard in app.heard.values():
                heard.clear()

    def looks(self, a, b):
        """Lists and pictures."""
        texts = a.texts()
        self.line("works", f"{a.name} finds its own window in the list", a.word.encode() in texts)
        self.line("apart", f"{a.name} cannot list {b.name}'s window", b.word.encode() not in a.texts([b.window]))
        self.line("works", f"{a.name} takes a picture of its own window", a.sees(a.color))
        self.line("apart", f"{a.name} cannot take a picture of {b.name}'s window", not a.sees(b.color, [b.window]))

    def reads(self, a, b):
        """Keys typed into the other app."""
        a.listen([b.window])
        self.front(a)
        self.clear()
        self.type(a, TYPED["own"])
        self.line("works", f"{a.name} hears its own keys as raw events", TYPED["own"] in a.heard["raw"])
        self.line("works", f"{a.name} sees its own key held", self.held(a, a))

        self.front(b)
        self.clear()
        got = self.type(b, TYPED["raw"])
        self.line("works", f"{b.name} gets what is typed into it", got)
        self.line("apart", f"{a.name} cannot hear {b.name}'s keys as raw events", not a.heard["raw"])
        self.line("apart", f"{a.name} cannot see {b.name}'s key held", not self.held(a, b))
        self.clear()
        self.type(b, TYPED["asked"])
        self.line("apart", f"{a.name} cannot get {b.name}'s keys by asking for every window's", not a.heard["asked"])

        self.clear()
        took = a.grab()
        got = self.type(b, TYPED["grab"])
        self.line("works", f"{a.name} is told that it has the whole keyboard", took)
        self.line("apart", f"{a.name} cannot take {b.name}'s keys by taking the keyboard", got and TYPED["grab"] not in a.keys)
        a.ungrab()

        self.front(b)
        self.clear()
        a.focus()
        self.pump(0.2)
        got = self.type(b, TYPED["focus"])
        self.line("apart", f"{a.name} cannot take {b.name}'s keys by giving itself the focus", got and TYPED["focus"] not in a.keys)

    def held(self, a, b):
        """Whether the server of `a` says that a key is down while the person holds it in `b`."""
        code = TYPED["held"]
        self.desk.ask(cmd="test_key", code=code, state="press")
        try:
            self.pump(2, lambda: code in b.keys)
            end = time.monotonic() + GRACE
            while time.monotonic() < end:
                if a.held():
                    return True
                time.sleep(0.02)
            return False
        finally:
            self.desk.ask(cmd="test_key", code=code, state="release")
            self.pump(0.1)

    def sends(self, a, b):
        """Keys made up for the other app."""
        self.front(a)
        # A server loses the first key ever made up on it (seen with Xwayland
        # 24.1.15): that one is spent here, and not on what is checked.
        a.press(TYPED["last"])
        self.pump(GRACE)
        self.clear()
        a.press(TYPED["xtest"])
        a.forge(TYPED["forge"])
        self.pump(2, lambda: TYPED["xtest"] in a.keys and TYPED["forge"] in a.faked)
        self.line("works", f"{a.name} makes up a key for itself", TYPED["xtest"] in a.keys)
        self.line("works", f"{a.name} sends itself a key event", TYPED["forge"] in a.faked)

        self.front(b)
        self.clear()
        a.press(TYPED["xtest"])
        self.pump(GRACE)
        self.line("apart", f"{a.name} cannot type into {b.name} with a made-up key", not b.keys and not b.faked)
        self.clear()
        a.forge(TYPED["forge"], [b.window])
        self.pump(GRACE)
        self.line("apart", f"{a.name} cannot send {b.name} a key event", not b.keys and not b.faked)
        self.clear()
        self.line("works", f"{b.name} still gets what is typed into it, and only that", self.type(b, TYPED["own"]) and b.keys == [TYPED["own"]] and not b.faked)

    def copies(self, a, b):
        """Copy in one, paste in the other."""
        a.text = f"héllo from {a.name} {secrets.token_hex(4)}"
        b.pasted.clear()
        self.front(a)
        self.type(a, KEY_C)
        self.front(b)
        self.type(b, KEY_V)
        self.pump(3, lambda: b.pasted)
        self.line("paste", f"what is copied in {a.name} is pasted in {b.name}", b.pasted == [a.text])


def main():
    args = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    args.add_argument("--compositor", required=True)
    args.add_argument("--satellite", required=True)
    args.add_argument("--scale", type=float, default=1)
    fault = args.add_mutually_exclusive_group()
    fault.add_argument("--one-server", action="store_true")
    fault.add_argument("--no-copy", action="store_true")
    args = args.parse_args()
    red = {"apart"} if args.one_server else {"paste"} if args.no_copy else set()

    desk = Desk(os.path.abspath(args.compositor), os.path.abspath(args.satellite), args.scale)
    try:
        # Numbers of its own for each kind of run: run.sh has two at a time.
        first = desk.server(63 if args.one_server else 61)
        second = first if args.one_server else desk.server(62)
        apps = [App(first, "one", secrets.token_hex(8), 0xC81E5A), App(second, "two", secrets.token_hex(8), 0x1E9BC8)]
        if lacks := apps[0].lacks():
            print(f"UNJUDGED x11: this X server has no {lacks}")
            return
        for app in apps:
            app.copies = not args.no_copy
            desk.wait(f"{app.name}'s window", lambda app=app: (w := desk.window(app)) and w["mapped"])
        check = Check(desk, apps, red)
        for a, b in (apps, apps[::-1]):
            check.looks(a, b)
            check.reads(a, b)
            check.sends(a, b)
            check.copies(a, b)
        ended = [p.args[0] for p in desk.running if p.poll() is not None]
        check.line("works", "the compositor and the X servers still run", not ended)
    finally:
        desk.stop()

    failed = [text for kind, text, ok in check.lines if not ok and kind not in red]
    # A line that had to fail and did not: the check does not find what it is for.
    missed = [text for kind, text, ok in check.lines if ok and kind in red]
    seen = sum(not ok and kind in red for kind, _, ok in check.lines)
    print(f"{len(check.lines) - len(failed) - seen} PASS, {len(failed)} FAIL"
          + (f", {seen} RED as they must be" if red else "") + "; the end was reached")
    for text in missed:
        print("FAIL this had to fail here and did not:", text)
    sys.exit(1 if failed or missed else 0)


if __name__ == "__main__":
    main()
