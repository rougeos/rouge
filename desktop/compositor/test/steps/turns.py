"""Each app has its turn (T109, main.rs `CLIENTS_TURN`, crates/wayland-backend): while programs write without a
pause, the desktop answers, another app is answered, and every one of them goes on. Their requests are written by
hand: nothing else is as fast. And nobody is waited for who should take the log (lines.rs)."""
import multiprocessing
import os
import threading
import time

SECONDS = (40, 42)  # pixman and gles, as the check prints them (on the build machine)

LASTS = 3.0
PARTS, EACH = 2000, 16  # a window of many parts, and its commits before each question
KEY, APP = 0.15, 0.4  # seconds: far above what is seen, far under `LASTS`
FRAMES = 60  # a second's


def of_parts(hc, w, app_id):
    """A window of many parts, mapped."""
    surface = w.window(w.buffer(200, 150))
    w.ask(surface + 2, 3, hc.wire_text(app_id))
    for _ in range(PARTS):
        w.part(surface)
    w.answered()
    return surface


def writes(hc, path, until, count, ready, parts):
    """Commits with nothing in them, and after so many of them a question whose answers are counted."""
    w = hc.HandWritten(path)
    surface = of_parts(hc, w, "org.example.Parts") if parts else w.surface()
    w.flush()
    ready.release()
    commits = hc.wire_request(surface, 6) * (EACH if parts else 510)
    first = w.last

    def reads():
        got = 0
        while more := len(w.s.recv(1 << 16)):
            got += more
            count.value = got // 24  # the answer and the number's release
    threading.Thread(target=reads, daemon=True).start()
    until.wait()
    end, n = time.monotonic() + LASTS, first
    while time.monotonic() < end:
        many = []
        for _ in range(32):
            n += 1
            many.append(commits + hc.wire_request(1, 0, hc.wire_words(n)))
        w.s.sendall(b"".join(many))
    os._exit(0)


def in_order(hc, path, ctl, say):
    """Commits of a window of many parts, each with a picture of its own and a frame asked for: stopped between them,
    they are done in their order, each with its own file."""
    w = hc.HandWritten(path)
    surface = of_parts(hc, w, "org.example.Order")
    frames, said = [], None
    try:
        for i in range(40):
            frames.append(w.new())
            w.ask(surface, 3, hc.wire_words(frames[-1]))
            color = (i * 6, 255 - i * 6, 128)
            pool, buffer = w.new(), w.new()
            file = os.memfd_create("picture", os.MFD_CLOEXEC)
            os.write(file, bytes((*color[::-1], 255)) * (200 * 150))
            w.ask(w.shm, 0, hc.wire_words(pool, 200 * 150 * 4), [file])
            os.close(file)
            w.ask(pool, 0, hc.wire_words(buffer, 0, 200, 150, 800, 1))
            w.ask(pool, 1)
            w.shows(surface, buffer)
        w.answered(30)
        at = next(x for x in hc.ask(ctl, {"cmd": "windows"})["windows"] if x["app_id"] == "org.example.Order")

        seen = []

        def shown():
            rows = hc.png_rgba(hc.ask(ctl, {"cmd": "picture"})["png"])[2]
            seen[:] = [hc.pixel(rows, at["x"] + 30, at["y"] + 30)]  # (away from the pointer in the middle)
            return hc.close(seen[0], color)
        last = hc.wait_for(shown)
        end = time.monotonic() + 10
        while len(said := [on for on, what, _ in w.events if on in frames and what == 0]) < len(frames) and time.monotonic() < end:
            w.read(1)
        say(said == frames and bool(last), f"stopped between its commits, it is answered in order, {len(said)} of {len(frames)} frames, and the last picture is shown: {seen} for {color} at {at}")
    except (hc.WireEnded, TimeoutError) as e:
        say(False, f"stopped between its commits, it is answered in order: {e!r}")
    w.s.close()


def leaves(hc, path, ctl, app, comp, say):
    """One that closes, one that we end and one that takes no answer, each with requests left: nothing of it stays."""
    def spent():
        with open(f"/proc/{comp.pid}/stat") as f:
            t = f.read().rsplit(")", 1)[1].split()
        return (int(t[11]) + int(t[12])) / os.sysconf("SC_CLK_TCK")

    def rests():
        was = spent()
        time.sleep(1)
        return spent() - was < 0.3

    def there():
        return any(x["app_id"] == "org.example.Leaves" for x in hc.ask(ctl, {"cmd": "windows"}, timeout=60)["windows"])
    for who in ("closes", "is ended for what it asks", "takes no answer"):
        w = hc.HandWritten(path)
        try:
            commit = hc.wire_request(of_parts(hc, w, "org.example.Leaves"), 6)
        except (hc.WireEnded, TimeoutError) as e:
            say(False, f"one that {who}: its window is not made: {e!r}")
            break
        try:
            if who == "takes no answer":
                first = w.last
                w.s.settimeout(30)
                for k in range(100):
                    w.s.sendall(commit + b"".join(hc.wire_request(1, 0, hc.wire_words(first + 1 + k * 500 + i)) for i in range(500)))
            elif who == "closes":
                w.s.setblocking(False)
                while True:  # until no more fits: minutes of work, if all of it were done
                    w.s.send(commit * 512)
            else:
                w.s.sendall(commit * 200 + hc.wire_request(1, 9))
        except OSError:
            pass  # ended while it wrote
        if who == "closes":
            w.s.close()
        gone = hc.wait_for(lambda: not there(), 30)
        rested = hc.wait_for(rests, 10)
        t = time.monotonic()
        app("sync", 60)
        say(bool(gone and rested) and time.monotonic() - t < APP, f"one that {who} with requests left is let go of ({bool(gone)}), and the compositor rests ({bool(rested)})")
        w.s.close()


class Asked:
    """How long something takes to answer, asked over and over beside it all."""

    def __init__(self, ask):
        self.times, self.on, self.ask = [], True, ask
        self.thread = threading.Thread(target=self.run)
        self.thread.start()

    def run(self):
        while self.on:
            t = time.monotonic()
            self.ask()
            self.times.append(time.monotonic() - t)
            time.sleep(0.005)

    def ends(self):
        self.on = False
        self.thread.join()
        return sorted(self.times)


def log_not_read(hc, renderer, target, work, say):
    """Whoever keeps the log takes no line of it any more: the desktop does not wait for it."""
    rt = os.path.join(work, f"{renderer}-log")
    os.mkdir(rt, 0o700)
    reads, writes = os.pipe()
    comp, ctl, cenv, log = hc.start(renderer, target, rt, "wayland-log", {"ROUGE_COMPOSITOR_LOG": "trace"}, preexec_fn=lambda: os.dup2(writes, 2))
    os.close(writes)
    app = None
    try:
        os.set_blocking(reads, False)
        slowest, answered = 0, 0
        try:
            app = hc.Probe(target, cenv)
            app("toplevel 200 150 336699")
            for _ in range(200):
                t = time.monotonic()
                app("sync", 10)
                hc.ask(ctl, {"cmd": "info"})
                slowest, answered = max(slowest, time.monotonic() - t), answered + 1
        except Exception as e:
            print(f"NOTE {renderer}: turns: the log: {e!r}")
        say(answered == 200 and slowest < APP, f"nobody reads the log: the desktop and an app are answered, {answered} times of 200, {slowest * 1000:.0f} ms at the longest")
        got = b""

        def said():
            nonlocal got
            if comp.poll() is None and answered:
                hc.ask(ctl, {"cmd": "info"})
            try:
                got += os.read(reads, 1 << 20)
            except BlockingIOError:
                pass
            return b" lines of the log were left out" in got
        hc.wait_for(said)
        note = next((l for l in got.decode(errors="replace").splitlines() if "left out" in l), None)
        say(note is not None and int(note.split()[0]) > 0 and got.count(b"\n") > 10, f"read again, the log says how many are missing: {note!r}, after {got.count(10)} lines")
    finally:
        if app:
            app.close()
        os.close(reads)
        hc.stop(comp, log)


def step(hc, renderer, target, work):
    say = lambda ok, what: hc.check(ok, f"{renderer}: turns: {what} (T109)")
    log_not_read(hc, renderer, target, work, say)
    rt = os.path.join(work, f"{renderer}-turns")
    os.mkdir(rt, 0o700)
    comp, ctl, cenv, log = hc.start(renderer, target, rt, "wayland-turns", {"ROUGE_COMPOSITOR_TEST_INPUT": "1"})
    in_order(hc, os.path.join(rt, "wayland-turns"), ctl, say)  # its window is the only one yet
    app, film = hc.Probe(target, cenv), hc.Probe(target, cenv)
    fork = multiprocessing.get_context("fork")

    def draws():
        """How long an app's frames take, each drawn when it is told that the last one was."""
        said = film(f"damages 1 20 40 {FRAMES}", 60)
        return int(said.split()[-1]) if said.startswith("ok") else 60_000

    def keys():
        app("sync"), film("sync")
        return sum(int(a("keys").split()[1]) for a in (app, film))
    try:
        app("toplevel 200 150 336699")
        film("toplevel 300 200 996633")
        alone = draws()
        for n, parts in ((1, False), (4, False), (40, False), (1, True), (2, True)):
            go, ready, counts = fork.Event(), fork.Semaphore(0), [fork.Value("L", 0) for _ in range(n)]
            programs = [fork.Process(target=writes, args=(hc, os.path.join(rt, "wayland-turns"), go, c, ready, parts), daemon=True) for c in counts]
            for p in programs:
                p.start()
            for _ in programs:
                ready.acquire(timeout=30)
            time.sleep(0.5)
            before = keys()
            typed, other = Asked(lambda: hc.ask(ctl, {"cmd": "test_key", "code": 30}, timeout=60)), Asked(lambda: app("sync", 60))
            go.set()
            t = time.monotonic()
            drawn = draws()
            time.sleep(max(0, t + LASTS - time.monotonic()))
            seen = sorted(c.value for c in counts)
            typed, other = typed.ends(), other.ends()
            for p in programs:
                p.join(30)
            came = keys() - before
            who = f"{n} program{'s' if n > 1 else ''} that write{'' if n > 1 else 's'} without a pause" + (", of a window of many parts," if parts else "")
            say(typed[-1] < KEY and len(typed) > 20 and came == len(typed), f"{who}: a key is taken: {len(typed)} times, {typed[len(typed) // 2] * 1000:.1f} ms, {typed[-1] * 1000:.0f} at the longest, and {came} came to the app")
            if n < 40:
                # Of a window of many parts one commit is a turn, and no request is cut: 5 ms where it was
                # measured, and 2 to 5 to draw its parts. A frame of the other app waits for these and may miss
                # a refresh (30 ms a frame). With no turns it is 150 ms and more.
                say(drawn < (3 if parts else 1.5) * alone + 200, f"{who}: another app draws on: {FRAMES} frames in {drawn} ms, alone in {alone}")
            # Beside 40 each of its frames waits until all of them had their turn, which is what an answer waits for too:
            # 47 ms a frame where four processors are for them all. So the longest answer is judged, not the frames.
            say(other[-1] < APP and len(other) > 10, f"{who}: another app is answered: {len(other)} times, {other[len(other) // 2] * 1000:.1f} ms, {other[-1] * 1000:.0f} at the longest, and draws {FRAMES} frames in {drawn} ms")
            say(seen[0] * 2 > seen[-1] > 0, f"{who}: each of them has its turn: from {seen[0]} to {seen[-1]} answers, {seen[n // 2]} in the middle")
        path = os.path.join(rt, "wayland-turns")
        leaves(hc, path, ctl, app, comp, say)
        say(comp.poll() is None, "the compositor goes on")
    finally:
        app.close()
        film.close()
        hc.stop(comp, log)
