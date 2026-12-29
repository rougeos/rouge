"""What an app may have here at once (T109, shares.rs; README, "What an app may have"): a program that makes
without end is ended at the limit, what it had goes, and every other app goes on. Its requests are written here
by hand, as no library of a real app would send them."""
import multiprocessing
import os
import time

SECONDS = (20, 24)  # pixman and gles on a hosted runner, as the check prints them

SURFACES, WINDOWS, OBJECTS, WAITS, RECTS = 8192, 2048, 65536, 4096, 4096
PICTURES_MB = 64


def ending(hc, path, does):
    """Another program does that, over and over: how it ended, None if it did not, and how many times it did."""
    ours, its = multiprocessing.get_context("fork").Pipe()

    def program():
        n = 0
        try:
            for n, _ in enumerate(does(hc, path), 1):
                pass
            its.send((None, n))
        except hc.WireEnded as e:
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
    def does(hc, path):
        w = hc.HandWritten(path)
        for _ in range(n):
            yield w.surface()
        w.answered()
    return does


def surfaces_over(connections, each):
    def does(hc, path):
        all = [hc.HandWritten(path) for _ in range(connections)]
        for _ in range(each):
            yield [w.surface() for w in all]
        for w in all:
            w.answered()
    return does


def windows(n):
    def does(hc, path):
        w = hc.HandWritten(path)
        for i in range(n):
            yield w.window()
            if i % 100 == 0:
                w.answered()
                w.events.clear()
        w.answered()
    return does


def callbacks(n):
    def does(hc, path):
        w = hc.HandWritten(path)
        surface = w.surface()
        for _ in range(n):
            yield w.ask(surface, 3, hc.wire_words(w.new()))
        w.answered()
    return does


def commits_that_wait(n):
    def does(hc, path):
        w = hc.HandWritten(path)
        part = w.part(w.surface())
        for _ in range(n):
            yield w.ask(part, 6)
        w.answered()
    return does


def damage(n):
    def does(hc, path):
        w = hc.HandWritten(path)
        surface = w.surface()
        for i in range(n):
            yield w.ask(surface, 2, hc.wire_words(i % 500, i % 300, 1, 1))
        w.answered()
    return does


def rectangles(regions, each):
    def does(hc, path):
        w = hc.HandWritten(path)
        for _ in range(regions):
            region = w.new()
            w.ask(w.compositor, 1, hc.wire_words(region))
            for i in range(each):
                yield w.ask(region, 1, hc.wire_words(i % 500, i % 300, 1, 1))
        w.answered()
    return does


def pictures(n):
    """Parts of one window that all show one picture of 4 MB."""
    def does(hc, path):
        w = hc.HandWritten(path)
        picture = w.buffer(1024, 1024)
        window = w.window(picture)
        for _ in range(n - 1):
            yield w.shows(w.part(window), picture)
            w.ask(window, 6)
            w.answered()
        w.answered()
    return does


def farthest(hc, path):
    """A menu's place and what is drawn again, at the ends of what a request can say, each with each."""
    w = hc.HandWritten(path)
    picture = w.buffer(64, 64)
    window = w.window(picture)
    lowest, most = 1 << 31, (1 << 31) - 1
    for edges in range(9):
        for x in (lowest, most):
            for offset in (lowest, most):
                place, surface, xdg, popup = w.new(), w.surface(), w.new(), None
                w.ask(w.shell, 1, hc.wire_words(place))
                w.ask(place, 1, hc.wire_words(most, most))
                w.ask(place, 2, hc.wire_words(x, x, most, most))
                w.ask(place, 3, hc.wire_words(edges))
                w.ask(place, 4, hc.wire_words(edges))
                w.ask(place, 5, hc.wire_words(63))
                w.ask(place, 6, hc.wire_words(offset, offset))
                w.ask(w.shell, 2, hc.wire_words(xdg, surface))
                popup = w.new()
                w.ask(xdg, 2, hc.wire_words(popup, window + 1, place))
                w.ask(surface, 6)
                w.answered()
                yield w.ask(popup, 0)
    for turned in range(8):
        w.ask(window, 7, hc.wire_words(turned))
        for x in (lowest, 3 << 30, most):
            for on in (2, 9):
                w.ask(window, 1, hc.wire_words(picture, 0, 0))
                w.ask(window, on, hc.wire_words(x, x, most, most))
                yield w.ask(window, 6)
                w.answered()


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
            how, n, goes = ending(hc, path, does)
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
            how, n, goes = ending(hc, path, does)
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
        within("the farthest places there are", farthest, 60)
        say(other("sync") == "ok" and comp.poll() is None, "the other app is answered as before")
    finally:
        other.close()
        hc.stop(comp, log)
