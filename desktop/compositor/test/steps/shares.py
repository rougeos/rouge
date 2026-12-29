"""What an app may have here at once (T109, shares.rs; README, "What an app may have"): a program that makes
without end is ended at the limit, what it had goes, and every other app goes on. Its requests are written here
by hand, as no library of a real app would send them."""
import array
import multiprocessing
import os
import socket
import struct
import time

SECONDS = (20, 24)  # pixman and gles on a hosted runner, as the check prints them

SURFACES, WINDOWS, OBJECTS, WAITS, RECTS = 8192, 2048, 65536, 4096, 4096
PICTURES_MB = 64


def words(*values):
    return struct.pack(f"<{len(values)}I", *[v & 0xFFFFFFFF for v in values])


def text(s):
    b = s.encode() + b"\0"
    return words(len(b)) + b + b"\0" * (-len(b) % 4)


def request(on, what, body=b""):
    return words(on, (8 + len(body)) << 16 | what) + body


class Ended(Exception):
    """The compositor ended the connection: why, as it told."""


class Wire:
    """A connection whose requests are written by hand."""

    def __init__(self, path):
        self.s = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
        self.s.connect(path)
        self.last, self.got, self.events, self.out = 1, b"", [], b""
        registry = self.new()
        self.ask(1, 1, words(registry))
        self.answered()
        self.globals, self.registry = {}, registry
        for on, what, body in self.events:
            if (on, what) == (registry, 0):
                name, n = struct.unpack_from("<II", body)
                self.globals[body[8:8 + n - 1].decode()] = (name, struct.unpack_from("<I", body, 8 + (n + 3 & ~3))[0])
        self.compositor, self.shm = self.bind("wl_compositor", 4), self.bind("wl_shm", 1)
        self.shell, self.subs = self.bind("xdg_wm_base", 1), self.bind("wl_subcompositor", 1)

    def new(self):
        self.last += 1
        return self.last

    def ask(self, on, what, body=b"", files=()):
        self.out += request(on, what, body)
        if files:
            self.flush(files)
        elif len(self.out) > 1 << 16:
            self.flush()

    def flush(self, files=()):
        out, self.out = self.out, b""
        try:
            if files:
                self.s.sendmsg([out], [(socket.SOL_SOCKET, socket.SCM_RIGHTS, array.array("i", files))])
            else:
                self.s.sendall(out)
        except OSError:
            self.read(2)
            raise Ended("no word")

    def read(self, within):
        """What it was sent. Raises `Ended` at an error's event or the end."""
        self.s.settimeout(within)
        try:
            more = self.s.recv(1 << 16)
        except TimeoutError:
            return
        except OSError:
            raise Ended("no word") from None
        finally:
            self.s.settimeout(None)
        if not more:
            raise Ended("no word")
        self.got += more
        while len(self.got) >= 8:
            on, rest = struct.unpack_from("<II", self.got)
            if len(self.got) < rest >> 16:
                break
            self.events.append((on, rest & 0xFFFF, self.got[8:rest >> 16]))
            self.got = self.got[rest >> 16:]
            if self.events[-1][:2] == (1, 0):
                raise Ended(self.events[-1][2][12:].split(b"\0")[0].decode())

    def answered(self, within=60):
        """All that was asked is done."""
        done, end = self.new(), time.monotonic() + within
        self.ask(1, 0, words(done))
        self.flush()
        while not any(e[0] == done for e in self.events):
            if time.monotonic() > end:
                raise TimeoutError
            self.read(1)

    def bind(self, name, version):
        new, (number, _) = self.new(), self.globals[name]
        self.ask(self.registry, 0, words(number) + text(name) + words(version, new))
        return new

    def surface(self):
        new = self.new()
        self.ask(self.compositor, 0, words(new))
        return new

    def buffer(self, width, height):
        pool, new, size = self.new(), self.new(), width * height * 4
        file = os.memfd_create("picture", os.MFD_CLOEXEC)
        os.ftruncate(file, size)
        self.ask(self.shm, 0, words(pool, size), [file])
        os.close(file)
        self.ask(pool, 0, words(new, 0, width, height, width * 4, 1))
        self.ask(pool, 1)
        return new

    def shows(self, surface, buffer):
        self.ask(surface, 1, words(buffer, 0, 0))
        self.ask(surface, 2, words(0, 0, 0x7FFFFFFF, 0x7FFFFFFF))
        self.ask(surface, 6)

    def window(self, buffer=None):
        surface, x = self.surface(), self.new()
        self.ask(self.shell, 2, words(x, surface))
        self.ask(x, 1, words(self.new()))
        self.ask(surface, 6)
        if buffer:
            self.answered()
            serial = next(body for on, what, body in self.events if (on, what) == (x, 0))
            self.ask(x, 4, serial)
            self.shows(surface, buffer)
        return surface

    def part(self, of):
        """A subsurface, whose commits wait for its parent's."""
        surface = self.surface()
        self.ask(self.subs, 1, words(self.new(), surface, of))
        return surface


def ending(path, does):
    """Another program does that, over and over: how it ended, None if it did not, and how many times it did."""
    ours, its = multiprocessing.get_context("fork").Pipe()

    def program():
        n = 0
        try:
            for n, _ in enumerate(does(path), 1):
                pass
            its.send((None, n))
        except Ended as e:
            its.send((str(e), n))
        # (It stays until it is asked to go: what it has stays with it.)
        its.recv()
    p = multiprocessing.get_context("fork").Process(target=program, daemon=True)
    p.start()
    try:
        return (*(ours.recv() if ours.poll(90) else ("nothing in 90 s", 0)), lambda: (ours.send(0), p.join(10)))
    except EOFError:
        return "it fell", 0, lambda: p.join(10)


def surfaces(n):
    def does(path):
        w = Wire(path)
        for _ in range(n):
            yield w.surface()
        w.answered()
    return does


def surfaces_over(connections, each):
    def does(path):
        all = [Wire(path) for _ in range(connections)]
        for _ in range(each):
            yield [w.surface() for w in all]
        for w in all:
            w.answered()
    return does


def windows(n):
    def does(path):
        w = Wire(path)
        for i in range(n):
            yield w.window()
            if i % 100 == 0:
                w.answered()
                w.events.clear()
        w.answered()
    return does


def callbacks(n):
    def does(path):
        w = Wire(path)
        surface = w.surface()
        for _ in range(n):
            yield w.ask(surface, 3, words(w.new()))
        w.answered()
    return does


def commits_that_wait(n):
    def does(path):
        w = Wire(path)
        part = w.part(w.surface())
        for _ in range(n):
            yield w.ask(part, 6)
        w.answered()
    return does


def damage(n):
    def does(path):
        w = Wire(path)
        surface = w.surface()
        for i in range(n):
            yield w.ask(surface, 2, words(i % 500, i % 300, 1, 1))
        w.answered()
    return does


def rectangles(regions, each):
    def does(path):
        w = Wire(path)
        for _ in range(regions):
            region = w.new()
            w.ask(w.compositor, 1, words(region))
            for i in range(each):
                yield w.ask(region, 1, words(i % 500, i % 300, 1, 1))
        w.answered()
    return does


def pictures(n):
    """Parts of one window that all show one picture of 4 MB."""
    def does(path):
        w = Wire(path)
        picture = w.buffer(1024, 1024)
        window = w.window(picture)
        for _ in range(n - 1):
            yield w.shows(w.part(window), picture)
            w.ask(window, 6)
            w.answered()
        w.answered()
    return does


def step(hc, renderer, target, work):
    say = lambda ok, what: hc.check(ok, f"{renderer}: shares: {what} (T109)")
    rt = os.path.join(work, f"{renderer}-shares")
    os.mkdir(rt, 0o700)
    comp, ctl, cenv, log = hc.start(renderer, target, rt, "wayland-shares", {"ROUGE_COMPOSITOR_TEST_PICTURES_MB": str(PICTURES_MB)})
    path = os.path.join(rt, "wayland-shares")
    lines = lambda word: [l for l in open(log.name, errors="replace").read().splitlines() if word in l]
    other = hc.Probe(target, cenv)
    try:
        other("toplevel 200 150 336699")
        shown = lambda: [w["app_id"] for w in hc.ask(ctl, {"cmd": "windows"})["windows"]]
        mine = shown()
        its_own = lambda: hc.ask(ctl, {"cmd": "shares"})["shares"]

        def memory(of="VmHWM:"):
            """The most it had since `memory("VmRSS:")` was asked, which is what it has."""
            if of == "VmRSS:":
                with open(f"/proc/{comp.pid}/clear_refs", "w") as f:
                    f.write("5")
            with open(f"/proc/{comp.pid}/status") as f:
                return int(next(l for l in f if l.startswith(of)).split()[1]) // 1024

        def past(what, does, limit, why, grows):
            before, told, t = memory("VmRSS:"), len(lines(": disconnected")), time.monotonic()
            how, n, goes = ending(path, does)
            took, grew = time.monotonic() - t, memory() - before
            goes()
            hc.wait_for(lambda: len(its_own()) == 1)
            its = lines(": disconnected")[told:]
            say(how == why, f"{what}: ended, and told why: {how!r}")
            say(limit <= n, f"{what}: not before {limit}: at {n} at the latest")
            say(grew < grows, f"{what}: the compositor grew by {grew} MB, less than {grows}, in {took:.1f} s")
            say(len(its) == 1 and why in its[0] and "process" in its[0], f"{what}: one line in the log says who and why: {[l[-120:] for l in its]}")
            say(len(mine) == 1 and shown() == mine and len(its_own()) == 1, f"{what}: the other app's window stands, and nothing of its own is left: {shown()}")

        def within(what, does, grows=60):
            before = memory("VmRSS:")
            how, n, goes = ending(path, does)
            grew = memory() - before
            say(how is None and n > 0, f"{what}: it goes on: {how!r} after {n}")
            say(grew < grows, f"{what}: the compositor grew by {grew} MB, less than {grows}")
            goes()
            hc.wait_for(lambda: len(its_own()) == 1)

        within("as many surfaces as there may be", surfaces(SURFACES))
        past("surfaces without end", surfaces(1_000_000), SURFACES, f"it has more than {SURFACES} surfaces", 60)
        past("the same over 64 connections", surfaces_over(64, 1000), SURFACES // 64, f"it has more than {SURFACES} surfaces", 60)
        within("as many windows as there may be", windows(WINDOWS), 200)
        past("windows without end", windows(20_000), WINDOWS, f"it has more than {WINDOWS} windows", 250)
        past("questions for the next picture without end", callbacks(1_000_000), OBJECTS - 100, f"it has more than {OBJECTS} objects", 120)
        within("as many commits that wait as there may be", commits_that_wait(WAITS))
        past("commits that wait without end", commits_that_wait(1_000_000), WAITS, f"more than {WAITS} of its commits wait", 60)
        within("damage without end and no commit", damage(1_000_000), 20)
        told = len(lines("the rest is not taken"))
        within("a region of a million rectangles", rectangles(1, 1_000_000), 20)
        within("a thousand regions of a thousand", rectangles(1000, 1000), 60)
        say(len(lines("the rest is not taken")) == told + 2, "a line in the log for each program whose rectangles were not all taken")
        within("as many pictures as there may be", pictures(PICTURES_MB // 4), 400)
        past("pictures without end", pictures(1000), PICTURES_MB // 4 - 1, f"its pictures in shared memory come to more than {PICTURES_MB} MB", 400)
        say(other("sync") == "ok" and comp.poll() is None, "the other app is answered as before")
    finally:
        other.close()
        hc.stop(comp, log)
