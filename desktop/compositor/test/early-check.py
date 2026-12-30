#!/usr/bin/env python3
"""The early start's picture until something finished is there (src/early.rs, T1631), on virtual
cards (vkms) with one screen each, made by configfs.

A stand-in for the boot stub lights the screen with the picture, as a computer has it when we
start. From then on every buffer that the card shows is read, and the kernel counts the commits and
the mode sets beside it (early-reader.py). So a black moment is seen, or it is known that one could
have been missed.

Needs what screens-check.py needs, and `sudo -n` with the kernel's trace. Ends 0 with PASS lines, 1
with a FAIL line, and 0 with one UNJUDGED line where no virtual card can be made. The last line
says which.
"""

import argparse
import contextlib
import importlib.machinery
import importlib.util
import json
import os
import re
import socket
import struct
import subprocess
import sys
import tempfile
import threading
import time

HERE = os.path.dirname(os.path.abspath(__file__))


def module(name, path):
    loader = importlib.machinery.SourceFileLoader(name, path)
    found = importlib.util.module_from_spec(importlib.util.spec_from_loader(name, loader))
    loader.exec_module(found)
    return found


sc = module("sc", os.path.join(HERE, "screens-check.py"))
hc, check, counts = sc.hc, sc.check, sc.counts
splash = module("splash", os.path.join(HERE, "../../../os/files/splash/make-splash"))

RIGHT = (1024, 768)  # what a virtual screen prefers
WRONG = (1280, 800)
REFRESH = 1 / 60
BLACK = bytes(4)
COVER = ("plain #0f0f11", "plain #0f0f12")  # as each renderer rounds it


def bmp24(rows):
    """A file of 24 bits a pixel, its last row first; `rows` have (blue, green, red)."""
    w, h = len(rows[0]), len(rows)
    data = b"".join(b"".join(map(bytes, row)).ljust((w * 3 + 3) & ~3, b"\0") for row in reversed(rows))
    return struct.pack("<2sIHHIIiiHHIIiiII", b"BM", 54 + len(data), 0, 0, 54, 40, w, h, 1, 24, 0, len(data), 2835, 2835, 0, 0) + data


def screen_of(rows, size):
    """A screen's pixels with the picture where the stub puts it: in the middle, rounded down, as it is."""
    (w, h), (pw, ph) = size, (len(rows[0]), len(rows))
    x, y = (w - pw) // 2, (h - ph) // 2
    side = BLACK * x
    lines = [side + b"".join(bytes((*p, 0)) for p in row) + BLACK * (w - pw - x) for row in rows]
    return BLACK * (w * y) + b"".join(lines) + BLACK * (w * (h - ph - y))


class Picture:
    """A picture's file, and what a screen of each size shows of it."""

    def __init__(self, folder, data, rows):
        os.mkdir(folder)
        self.file, self.raws = os.path.join(folder, "splash.bmp"), {}
        with open(self.file, "wb") as f:
            f.write(data)
        for size in (RIGHT, WRONG):
            self.raws[size] = os.path.join(folder, "{}x{}.raw".format(*size))
            with open(self.raws[size], "wb") as f:
                f.write(screen_of(rows, size))


def pictures(folder):
    grey = splash.pixels()
    # One with no two corners alike and an odd size, so that a turn, a flip or half a pixel shows.
    odd = [[(x * 2, y * 3, 255 - x) for x in range(101)] for y in range(67)]
    return (Picture(os.path.join(folder, "image"), splash.bmp(grey), [[(g, g, g) for g in row] for row in grey]),
            Picture(os.path.join(folder, "odd"), bmp24(odd), odd))


class Start:
    """One start of the compositor on a card of its own, with all that was seen of it. Of use after
    the `with` block: `seen`, `said` (the service manager's lines) and `log`."""

    def __init__(self, target, renderer, picture, lit=RIGHT, how="locked", args=(), is_in=True, has_manager=True, **env):
        self.target, self.renderer, self.picture, self.lit, self.how, self.args, self.is_in = target, renderer, picture, lit, how, args, is_in
        self.has_manager = has_manager
        self.more, self.said, self.code = env, [], None

    def __enter__(self):
        self.card = sc.Card(1)
        try:
            return self.start()
        except BaseException:
            self.card.remove()  # or no later start could make its own
            raise

    def start(self):
        self.rt = tempfile.mkdtemp()
        path = lambda name: os.path.join(self.rt, name)
        if not self.is_in:
            self.card.plug(0, False)
        self.stop, self.out = path("stop"), path("seen")
        raws = list(self.picture.raws.values())
        self.reader = None
        if self.is_in:
            light = self.picture.raws[self.lit] if self.lit else "-"
            self.reader = subprocess.Popen(["sudo", "-n", sys.executable, "-I", os.path.join(HERE, "early-reader.py"), self.card.path, self.out, self.stop, light, *raws],
                                           stdout=subprocess.PIPE, text=True)
            assert self.reader.stdout.readline() == "lit\n", "the screen cannot be lit or read"
        os.mkdir(path("bin"))
        with open(path("bin/systemctl"), "w") as f:
            f.write(f"#!/bin/sh\nexit {0 if self.has_manager else 1}\n")
        os.chmod(path("bin/systemctl"), 0o755)
        note = socket.socket(socket.AF_UNIX, socket.SOCK_DGRAM)
        note.bind(path("notify"))

        def listen():
            while True:
                lines = note.recv(4096).decode().splitlines()
                at = time.monotonic()
                self.said.extend((at, line) for line in lines)

        threading.Thread(target=listen, daemon=True).start()
        env = dict(os.environ, XDG_RUNTIME_DIR=self.rt, STATE_DIRECTORY=self.rt, LIBSEAT_BACKEND="seatd", XDG_SESSION_ID="1", XDG_SESSION_CLASS="greeter", NO_COLOR="1",
                   NOTIFY_SOCKET=path("notify"), PATH=path("bin") + ":" + os.environ["PATH"], DBUS_SYSTEM_BUS_ADDRESS=f"unix:path={path('none')}",
                   ROUGE_COMPOSITOR_TEST_EARLY_PICTURE=self.picture.file)
        for name in ("WAYLAND_DISPLAY", "ROUGE_COMPOSITOR_SCREENS"):
            env.pop(name, None)
        env.update(self.more)
        self.began = time.monotonic()
        self.process = subprocess.Popen([f"{self.target}/rouge-compositor", "--renderer", self.renderer, "--drm-device", self.card.path, "--socket", "wayland-e",
                                         "--start", self.how, *(self.args or ["--no-shell-folders"])], env=env, stdout=open(path("log"), "w"), stderr=subprocess.STDOUT)
        self.failed = counts["FAIL"]
        return self

    def log(self):
        return open(os.path.join(self.rt, "log"), errors="replace").read()

    def at(self, line):
        """When the service manager was told this."""
        return next((at for at, said in self.said if said == line), None)

    def has(self, line, timeout=60):
        """No promise about time: a machine's first start reads the whole program from its disk: 3 s on one
        of GitHub's, and not there after 10 on another. What it did until then is printed where it never comes."""
        is_said = bool(hc.wait_for(lambda: self.at(line) is not None, timeout, 0.01))
        if not is_said:
            print(f"   {line} did not come in {timeout} s; the compositor {'runs' if self.process.poll() is None else f'ended with {self.process.returncode}'}")
            for said in self.log().splitlines()[-25:]:
                print("   log:", said[:300])
        return is_said

    def __exit__(self, kind, error, _trace):
        # The reading first: what the end of the compositor does to the screen is not looked at.
        open(self.stop, "w").close()
        if self.reader:
            self.reader.wait(60)
            with open(self.out) as f:
                self.seen = json.load(f)
        self.process.terminate()
        try:
            self.code = self.process.wait(15)
        except subprocess.TimeoutExpired:
            self.process.kill()
            self.process.wait()
        self.card.remove()
        if error is not None:
            for line in self.log().splitlines()[-25:]:
                print("   log:", line[:300])

    # What was seen, from the start of the compositor on. (`pictures` has what was there before too.)

    def shows(self):
        return [what for _, what in self.seen["pictures"]]

    def since(self, key):
        return [t for t in self.seen[key] if t >= self.began]

    def missed(self):
        """The commits after which no look ended before the next one: their picture may not have been
        seen. And the longest time between two looks, in ms."""
        ends = [to for _, to, _, _ in self.seen["looks"]]
        commits = [t for t in self.since("commits") if t < ends[-1]] + [float("inf")]
        unseen = sum(not any(a < t < b for t in ends) for a, b in zip(commits, commits[1:]))
        return unseen, max(b - a for a, b in zip(ends, ends[1:])) * 1e3

    def dark(self):
        """For how long the screen was off or had no picture, from the first one on, in ms."""
        looks = self.seen["looks"]
        first = next((i for i, look in enumerate(looks) if look[2] and look[3]), len(looks))
        return sum(b[0] - a[0] for a, b in zip(looks[first:], looks[first + 1:]) if not a[2] or not a[3]) * 1e3

    def finished(self):
        """When the first picture came that is not the early one's."""
        return next((at for at, what in self.seen["pictures"] if at >= self.began and what != "picture"), None)


def is_kept(start, name, first, modes):
    """The picture is there from first to last, and then something else, for good: no black, no dark."""
    shows = start.shows()
    later = shows[len(first):]
    check(shows[:len(first)] == first and later and not [s for s in later if s in ("picture", "black", "unread") or s.startswith("plain")],
          f"{name}: the picture, pixel for pixel, and then the finished frame: {shows[:6]}")
    check(start.dark() == 0, f"{name}: the screen was never dark in between ({start.dark():.1f} ms)")
    unseen, longest = start.missed()
    check(unseen == 0, f"{name}: each of the kernel's {len(start.since('commits'))} commits was looked at (the longest time between two looks: {longest:.1f} ms)")
    check(len(start.since("modes")) == modes, f"{name}: the card set a mode {modes} times ({len(start.since('modes'))})")


def is_ready_with_frame(start, name):
    first = (start.since("commits") or [None])[0]
    shown, ready, finished = start.at("STATUS=shown 1"), start.at("READY=1"), start.finished()
    check(None not in (shown, ready, finished) and finished - 1 / 60 <= shown <= ready,
          f"{name}: READY=1 with the first finished frame, not before "
          f"({', '.join(f'{n} {(t - start.began) * 1e3:.0f} ms' if t else f'{n}: never' for n, t in (('our first commit', first), ('that frame', finished), ('shown 1', shown), ('READY=1', ready)))})")


def sign_in(target, renderer, image, odd):
    # The screen is lit in the right mode, as after a driver that took the firmware's over.
    name = f"{renderer}, lit"
    with Start(target, renderer, image) as s:
        s.has("READY=1")
        time.sleep(0.5)
    is_kept(s, name, ["picture", "picture"], 0)
    is_ready_with_frame(s, name)
    check("the first commit sets no mode" in s.log(), f"{name}: and the log says that no mode was set")

    # In another mode, and at a scale: the picture is still the file's own pixels.
    name = f"{renderer}, lit in another mode, scale 2"
    with Start(target, renderer, odd, lit=WRONG, args=("--no-shell-folders", "--scale", "2")) as s:
        s.has("READY=1")
        time.sleep(0.5)
    is_kept(s, name, ["picture", "picture"], 1)
    check(re.search(r"the first commit sets the mode 1024x768@\d+: it is lit in 1280x800", s.log()), f"{name}: and the log says why it was set")

    # A dark screen: the picture is the first thing on it.
    name = f"{renderer}, dark"
    with Start(target, renderer, image, lit=None) as s:
        s.has("READY=1")
        time.sleep(0.5)
    is_kept(s, name, ["picture"], 1)
    check("it is dark" in s.log(), f"{name}: and the log says why the mode was set")


@contextlib.contextmanager
def listener(rt_name):
    with tempfile.TemporaryDirectory() as d, socket.socket(socket.AF_UNIX, socket.SOCK_STREAM) as s:
        path = os.path.join(d, rt_name)
        s.bind(path)
        s.listen(4)
        yield s, path, d


def setup(target, renderer, image, order):
    """The setup: its program draws late, or never."""
    name = f"{renderer}, setup"
    probe = os.path.abspath(f"{target}/examples/probe-client")
    with listener("program") as (s, path, _):
        with Start(target, renderer, image, how="open", args=("--no-shell-folders", "--shell", f"{probe} --connect {path}")) as c:
            program = hc.ShellProbe(s, 20)
            c.has("READY=1")
            time.sleep(1)
            asked = time.monotonic()
            said = program(order)
            time.sleep(1)
        program.close()
    is_kept(c, name, ["picture"] * 3, 0)
    first = c.finished()
    check(first is not None and first >= asked, f"{name}: the picture stood until its program drew ({said}; {((first or 0) - asked) * 1e3:.0f} ms after it was told to)")
    shown = next((what for what in c.shows() if what.startswith("other")), "nothing")
    check("#30a060" in shown, f"{name}: its first picture is there whole, not on its way in: {shown}")
    ready = (c.at("READY=1") or 0) - c.began
    check(1.9 < ready < 3, f"{name}: ready at the limit of 2 s all the same ({ready:.1f} s after the start)")
    commits = [t for t in c.since("commits") if t < asked]
    check(len(commits) == 2, f"{name}: and it was not drawn again and again meanwhile ({len(commits)} commits: a second buffer is always filled)")

    # Its window comes at once, as on the stick that installs: ready as that is on the screen (T2522).
    name = f"{renderer}, setup with a window"
    with listener("program") as (s, path, _):
        with Start(target, renderer, image, how="open", args=("--no-shell-folders", "--shell", f"{probe} --connect {path}")) as c:
            program = hc.ShellProbe(s, 20)
            said = program(f"toplevel {RIGHT[0]} {RIGHT[1]} 30a060 fullscreen")
            c.has("READY=1")
            time.sleep(0.5)
        program.close()
    is_ready_with_frame(c, name)
    first = next((what for what in c.shows() if what != "picture"), "nothing")
    check("#30a060" in first, f"{name}: that frame is its window: {first}")
    why = [line[-90:] for line in c.log().splitlines() if "READY=1 " in line]
    check(len(why) == 1 and "every shell process is in" in why[0], f"{name}: and that is why it is ready, not the bound: {why} ({said})")

    name = f"{renderer}, setup with nothing to show"
    with Start(target, renderer, image, how="open", args=("--no-shell-folders", "--shell", "sleep 600"), ROUGE_COMPOSITOR_TEST_SETUP_DRAWS_MS="3000") as c:
        ended = hc.wait_for(lambda: c.process.poll() is not None, 10, 0.02)
        took = time.monotonic() - c.began
        code = c.process.poll()
    check(ended and code == 1 and 2.9 < took < 5 and "no frame in 3 s" in c.log(), f"{name}: it ends by itself, and says why (status {code}, after {took:.1f} s)")
    check(set(c.shows()) == {"picture"}, f"{name}: and only the picture was seen: {c.shows()}")

    # On the stick that installs nobody answers `systemctl --user` (T2512).
    name = f"{renderer}, setup with no service manager of its own"
    with listener("program") as (s, path, _):
        with Start(target, renderer, image, how="open", has_manager=False, args=("--no-shell-folders", "--shell", f"{probe} --connect {path}")) as c:
            program = hc.ShellProbe(s, 20)
            said = program(order)
            shown, ready = c.has("STATUS=shown 1"), c.has("READY=1")
            runs = c.process.poll() is None
        program.close()
    check(shown and ready and runs and "the setup goes on with no service manager" in c.log(), f"{name}: it starts all the same, and says so in the log: {said}, shown {shown}, ready {ready}, runs {runs}")
    name = f"{renderer}, a person's desktop with none"
    with Start(target, renderer, image, has_manager=False, XDG_SESSION_CLASS="user") as c:
        ended = hc.wait_for(lambda: c.process.poll() is not None, 10, 0.02)
        code = c.process.poll()
    check(ended and code == 1 and "systemctl --user set-environment" in c.log(), f"{name}: it ends, as its apps could not be started (status {code})")


def drawn_by_program(target, renderer, image):
    """A program draws the sign-in screen: the picture stays for its first one, a second at the most."""
    probe = os.path.abspath(f"{target}/examples/probe-client")
    for name, draws in ((f"{renderer}, a program that draws the sign-in screen", True), (f"{renderer}, one that never does", False)):
        with listener("draws") as (s, path, folder):
            pieces = os.path.join(folder, "shell.d")
            os.mkdir(pieces)
            with open(os.path.join(pieces, "draws.shell"), "w") as f:
                f.write(f"command = {probe} --connect {path}\nlock = yes\n" if draws else "command = /usr/bin/sleep 600\nlock = yes\n")
            with Start(target, renderer, image, args=("--shell-folders", pieces)) as c:
                if draws:
                    d = hc.LockDrawer(s, 20)
                    hc.wait_for(d.told, 5, 0.01)
                    d.up()
                    hc.wait_for(lambda: d.answers() and c.at("READY=1"), 5, 0.01)
                c.has("READY=1")
                time.sleep(0.5)
        is_kept(c, name, ["picture"] * 3, 0)
        is_ready_with_frame(c, name)
        if not draws:
            stood = c.finished() - next(at for at, _ in c.seen["pictures"] if at >= c.began)
            check(0.8 < stood < 2, f"{name}: the picture stands a second and no longer ({stood:.2f} s)")


def no_picture(target, renderer, image):
    """Files that are no picture: a start all the same, and still nothing black."""
    with tempfile.TemporaryDirectory() as d:
        wide = os.path.join(d, "wide.bmp")
        with open(wide, "wb") as f:
            f.write(bmp24([[(9, 9, 9)] * (RIGHT[0] + 1)]))
        pipe = os.path.join(d, "pipe")
        os.mkfifo(pipe)
        for what, path in (("no file", os.path.join(d, "none")), ("one wider than the screen", wide), ("a pipe that nobody writes to", pipe)):
            name = f"{renderer}, {what}"
            with Start(target, renderer, image, ROUGE_COMPOSITOR_TEST_EARLY_PICTURE=path) as c:
                ready = c.has("READY=1")
                time.sleep(0.3)
            shows = c.shows()
            check(ready and "is not shown" in c.log() and shows[0] == "picture" and shows[1] in COVER and "black" not in shows and len(shows) > 2 and c.dark() == 0,
                  f"{name}: the start goes on, with the cover's color in its place: {shows[:5]}")


def ready(target, renderer, image):
    """READY=1 where no frame can come, and where the card says no."""
    name = f"{renderer}, the picture is refused"
    with Start(target, renderer, image, ROUGE_COMPOSITOR_TEST_FIRST_REFUSE="1") as c:
        is_ready = c.has("READY=1")
        time.sleep(0.3)
    check(is_ready and c.code == 0 and "tried with nothing in it" in c.log(), f"{name}: the start goes on without it: {c.shows()[:5]}")

    name = f"{renderer}, every first commit is refused"
    with Start(target, renderer, image, ROUGE_COMPOSITOR_TEST_FIRST_REFUSE="2") as c:
        hc.wait_for(lambda: c.process.poll() is not None, 10, 0.02)
        code = c.process.poll()
    check(code == 1 and c.at("READY=1") is None, f"{name}: we end, and were never ready (status {code})")

    name = f"{renderer}, no screen connected"
    with Start(target, renderer, image, is_in=False) as c:
        hc.wait_for(lambda: c.process.poll() is not None, 10, 0.02)
        code = c.process.poll()
    check(code == 1 and c.at("READY=1") is None and "no connected connector" in c.log(), f"{name}: we end, and were never ready (status {code})")

    # The cable of the only screen goes before the first finished frame, for which a program is waited.
    name = f"{renderer}, the screen goes first"
    with tempfile.TemporaryDirectory() as d:
        with open(os.path.join(d, "draws.shell"), "w") as f:
            f.write("command = /usr/bin/sleep 600\nlock = yes\n")
        with Start(target, renderer, image, args=("--shell-folders", d), ROUGE_COMPOSITOR_SCREENS="all", ROUGE_COMPOSITOR_TEST_LOCK_STARTS_MS="30000") as c:
            hc.wait_for(lambda: "rouge-compositor: ready on" in c.log(), 10, 0.01)
            time.sleep(0.4)  # the picture is on the screen, and the program has six tenths of a second left
            early = c.at("READY=1")
            pulled = time.monotonic()
            c.card.plug(0, False)
            is_ready = c.has("READY=1", 5)
            at = c.at("READY=1")
    check(early is None and is_ready and at >= pulled and "(no screen is lit)" in c.log(),
          f"{name}: ready as it goes, not before and not never ({(at - pulled) * 1e3 if at else -1:.0f} ms after the cable)")


def main():
    args = argparse.ArgumentParser()
    args.add_argument("--target", default="target/checked")
    args.add_argument("--only", help="one of the parts, by its name")
    a = args.parse_args()
    target = os.path.abspath(a.target)
    parts = {
        "sign-in": lambda r: sign_in(target, r, image, odd),
        "setup": lambda r: setup(target, r, image, "layer all overlay 0 0 30a060 anchor=tlbr" if r == "pixman" else "toplevel 640 480 30a060"),
        "program": lambda r: drawn_by_program(target, r, image),
        "no-picture": lambda r: r == "pixman" and no_picture(target, r, image),
        "ready": lambda r: r == "pixman" and ready(target, r, image),
    }
    if a.only:
        hc.only_known([a.only], list(parts), "part")
    if subprocess.run(["sudo", "-n", "test", "-d", sc.CONFIG]).returncode != 0:
        print("UNJUDGED early: no virtual card can be made here, nothing was checked")
        return 0
    with tempfile.TemporaryDirectory() as d:
        os.chmod(d, 0o755)
        image, odd = pictures(d)
        for name, part in parts.items():
            for renderer in ("pixman", "gles"):
                if not a.only or a.only == name:
                    try:
                        part(renderer)
                    except Exception as e:
                        check(False, f"{renderer}, {name}: {type(e).__name__}: {e}")
    ok = counts["FAIL"] == 0 and counts["PASS"] > 0
    print(f"{'PASS' if ok else 'FAIL'} early: {counts['PASS']} PASS, {counts['FAIL']} FAIL")
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
