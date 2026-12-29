"""What an app may have here at once (T109, shares.rs; README, "What an app may have"): a program that makes
without end is ended at the limit, what it had goes, and every other app goes on. Its requests are written here
by hand, as no library of a real app would send them."""
import datetime
import multiprocessing
import os
import socket
import time

SECONDS = (18, 18)  # pixman and gles on a hosted runner, as the check prints them

SURFACES, WINDOWS, OBJECTS, WAITS, RECTS = 2048, 512, 16384, 4096, 4096
PICTURES_MB = 64
LOOK = 1024  # an app is looked at after so many requests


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


def parts(n):
    """One small picture in one window, and in each of its parts."""
    def does(hc, path):
        w = hc.HandWritten(path)
        picture = w.buffer(16, 16)
        window = w.window(picture)
        for _ in range(n):
            yield w.shows(w.part(window), picture)
        w.ask(window, 6)
        w.answered()
    return does


def windows_seen(n):
    def does(hc, path):
        w = hc.HandWritten(path)
        picture = w.buffer(200, 150)
        for _ in range(n):
            yield w.window(picture)
            w.events.clear()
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
        w.flush()
        thousand = b"".join(hc.wire_request(surface, 2, hc.wire_words(i % 500, i % 300, 1, 1)) for i in range(1000))
        for _ in range(n // 1000):
            yield w.s.sendall(thousand)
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
                place = w.new()
                w.ask(w.shell, 1, hc.wire_words(place))
                surface, xdg = w.surface(), w.new()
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
                yield w.answered()
    for turned in range(8):
        w.ask(window, 7, hc.wire_words(turned))
        for x in (lowest, 3 << 30, most):
            for on in (2, 9):
                w.ask(window, 1, hc.wire_words(picture, 0, 0))
                w.ask(window, on, hc.wire_words(x, x, most, most))
                yield w.ask(window, 6)
                w.answered()


def farthest_parts(hc, path):
    """A window with parts in parts, as deep as they may be, two in each, at the farthest places from the one they are
    in and shown as large as can be, and the window's edges as far."""
    lowest, most = 1 << 31, (1 << 31) - 1
    for x in (lowest, most):
        for edge in (lowest, most, 0):
            w = hc.HandWritten(path)
            picture, viewports = w.buffer(64, 64), w.bind("wp_viewporter", 1)
            window = w.window(picture)
            tree, others = [window], []
            for _ in range(32):
                # Two in the last one, as far apart as can be; the next two are in the second.
                for at, kept in ((x ^ 0xFFFFFFFF, others), (x, tree)):
                    part = w.part(tree[-1])
                    w.ask(w.last, 1, hc.wire_words(at, at))  # (the part's own object, made last)
                    sized = w.new()
                    w.ask(viewports, 1, hc.wire_words(sized, part))
                    w.ask(sized, 2, hc.wire_words(most, most))
                    w.shows(part, picture)
                    kept.append(part)
            w.ask(window + 1, 3, hc.wire_words(edge, edge, most, most))
            for each in others + tree[::-1]:
                w.ask(each, 6)
            yield w.answered()
            w.s.close()


def heavy(hc, path):
    """16 MB of pictures, within every limit, and then nothing but questions."""
    w = hc.HandWritten(path)
    picture = w.buffer(1024, 1024)
    window = w.window(picture)
    for _ in range(3):
        w.shows(w.part(window), picture)
    w.ask(window, 6)
    while True:
        yield w.answered()
        time.sleep(0.05)


MARK_MB = 2  # an eighth of it is a large part, 256 KB: the small app has 150, the heavy one 4 MB and more


def too_much_together(hc, renderer, target, work, say):
    """The desktop's own memory is past its mark, which here is under what it begins with, so that all that an app has
    came since: the app that has a large part of it is ended, and neither one that has little nor a program of the
    desktop's, whatever that has. (Who is ended among several, and who never is, is in the tests of shares.rs.)"""
    rt = os.path.join(work, f"{renderer}-together")
    folder = os.path.join(rt, "shell.d")
    os.makedirs(folder, 0o700)
    listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    listener.bind(os.path.join(rt, "piece.sock"))
    listener.listen(1)
    with open(os.path.join(folder, "piece.shell"), "w") as f:
        f.write(f"command = {os.path.abspath(target)}/examples/probe-client --connect {rt}/piece.sock\norder = 10\n")
    comp, ctl, cenv, log = hc.start(renderer, target, rt, "wayland-together", {"ROUGE_COMPOSITOR_TEST_HEAVY_MB": str(MARK_MB)}, ("--shell-folders", folder))
    lines = lambda word: [l for l in open(log.name, errors="replace").read().splitlines() if word in l]
    small, piece = hc.Probe(target, cenv), None
    try:
        piece = hc.ShellProbe(listener)
        piece("toplevel 1600 1200 996633")
        small("toplevel 200 150 336699")
        with open(f"/proc/{comp.pid}/status") as f:
            own = int(next(l for l in f if l.startswith("RssAnon:")).split()[1])
        say(own > MARK_MB << 10, f"all together too much: the desktop's own memory is past the mark: {own} KB of {MARK_MB << 10}")
        how, n, goes = ending(hc, os.path.join(rt, "wayland-together"), heavy)
        say(how is not None and how.startswith("the desktop has ") and how.endswith("MB for this"), f"all together too much: who has a large part is ended, and told why: {how!r} after {n}")
        goes()
        # Four more looks.
        end = time.monotonic() + 5
        while time.monotonic() < end:
            small("sync")
            time.sleep(0.05)
        its, none = lines(": disconnected"), lines("no app made it grow")
        say(len(its) == 1 and "process" in its[0], f"all together too much: one line in the log says who: {[l[-120:] for l in its]}")
        say(small("sync") == "synced" and piece("sync") == "synced" and comp.poll() is None, "all together too much: an app that has little and the desktop's own program go on")
        say(len(none) == 1, f"all together too much: with nobody left who has a large part, the log says so once: {len(none)}")
        # One comes past a limit of its own between two looks, and one with a large part beside it.
        path = os.path.join(rt, "wayland-together")
        over = hc.HandWritten(path)
        for _ in range(SURFACES + LOOK // 2):
            over.surface()
        over.flush()
        *_, goes = ending(hc, path, heavy)
        goes()
        try:
            over.answered()
            how = None
        except hc.WireEnded as e:
            how = str(e)
        when = [datetime.datetime.fromisoformat(l.split()[0]) for l in lines(": disconnected")[1:]]
        apart = (when[-1] - when[0]).total_seconds() if when else 0
        say(how == f"it has more than {SURFACES} surfaces" and len(when) == 2 and apart > 1.5,
            f"all together too much: where one was past its own limit, nobody else is ended before that one had time to go: {how!r}, {apart:.1f} s apart")
    finally:
        small.close()
        if piece:
            piece.close()
        hc.stop(comp, log)
        listener.close()


def step(hc, renderer, target, work):
    say = lambda ok, what: hc.check(ok, f"{renderer}: shares: {what} (T109)")
    too_much_together(hc, renderer, target, work, say)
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

        def draws():
            said = other("damages 1 20 40 60", 60)
            return int(said.split()[-1]) if said.startswith("ok") else 60_000
        alone = draws()

        def within(what, does, grows=60, beside=False):
            before = memory("VmRSS:")
            how, n, goes = ending(hc, path, does)
            grew = memory() - before
            say(how is None and n > 0, f"{what}: it goes on: {how!r} after {n}")
            say(grew < grows, f"{what}: the compositor grew by {grew} MB, less than {grows}")
            if beside:
                ms = draws()
                say(ms < 2 * alone + 200, f"{what}: another app draws beside it: 60 frames in {ms} ms, alone in {alone}")
            goes()
            hc.wait_for(lambda: len(its_own()) == 1)

        within("as many surfaces as there may be", surfaces(SURFACES))
        within("a window with as many parts as there may be, all seen", parts(SURFACES - 2), 200, beside=True)
        past("surfaces without end", surfaces(1_000_000), SURFACES, f"it has more than {SURFACES} surfaces", 60)
        past("the same over 64 connections", surfaces_over(64, 1000), SURFACES // 64, f"it has more than {SURFACES} surfaces", 60)
        within("as many windows as there may be", windows(WINDOWS), 200)
        within("the same, all seen", windows_seen(WINDOWS), 200, beside=True)
        past("windows without end", windows(20_000), WINDOWS, f"it has more than {WINDOWS} windows", 250)
        past("questions for the next picture without end", callbacks(1_000_000), OBJECTS - 100, f"it has more than {OBJECTS} objects", 120)
        within("as many commits that wait as there may be", commits_that_wait(WAITS))
        past("commits that wait without end", commits_that_wait(1_000_000), WAITS, f"more than {WAITS} of its commits wait", 60)
        within("damage without end and no commit", damage(5_000_000), 20)
        told = len(lines("the rest is not taken"))
        within("a region of a million rectangles", rectangles(1, 1_000_000), 20)
        within("a thousand regions of a thousand", rectangles(1000, 1000), 60)
        say(len(lines("the rest is not taken")) == told + 2, "a line in the log for each program whose rectangles were not all taken")
        w = hc.HandWritten(path)
        # (One that is let go of needs its surface's commit and the window's.)
        has = lambda: next(s["pictures"] for s in its_own() if s["who"] == f"process {os.getpid()}")
        picture, small = w.buffer(256, 256), w.buffer(64, 64)
        window = w.window(small)
        part = w.part(window)
        w.shows(part, picture)
        w.answered()
        before = has()
        w.ask(window, 6)
        w.answered()
        seen = has()
        w.shows(part, 0)
        w.ask(window, 6)
        w.answered()
        then = has()
        say([before, seen, then] == [1 << 14, (1 << 14) + (1 << 18), 1 << 14], f"a part's picture counts from its window's commit until that of its end: {before}, {seen}, {then} bytes")
        w.s.close()
        hc.wait_for(lambda: len(its_own()) == 1)
        within("as many pictures as there may be", pictures(PICTURES_MB // 4), 400)
        past("pictures without end", pictures(1000), PICTURES_MB // 4 - 1, f"its pictures in shared memory come to more than {PICTURES_MB} MB", 400)
        within("the farthest places there are", farthest, 60)
        within("parts in parts, each as far and as large as can be", farthest_parts, 60)
        say(other("sync") == "synced" and comp.poll() is None, "the other app is answered as before")
    finally:
        other.close()
        hc.stop(comp, log)
