#!/usr/bin/env python3
"""The desktop's program when it stops answering (T2211; docs/proposals/desktop-program.md, "A
program that does not answer"): it ends itself and our compositor starts it again. The program as
it ships, under our compositor, held by the checks' hook (KIT_TEST_HANG, crates/backend-rune's
hung.rs), each hold beginning just before a question of the program's to itself:

- the app's thread held for good, **with the shipped times** (a tick of 2.5 s, 10 s of limit): the
  program ends with a line that says which thread, and the bar is back; the window does not move;
- **with a tick of 1 s** (KIT_TEST_HANG_TICK_MS; a limit of 4 s, 24 s at the start), as all below:
  the same for the drawing thread, for a lock that both threads come to wait for, and for a start
  that hangs before the app has answered at all.

And nothing ends a program that works: a thread held for 2.5 s, the process stopped (SIGSTOP), the
compositor stopped across a turn of the clock, every processor busy, and a session that starts
locked, where no frame is ever shown. A hang during which the process is stopped is ended only
after the time it has had since: the stop counts as no time.

The cases run side by side, three at a time, each with a compositor and a folder of its own; the one
that keeps every processor busy runs last and alone.

    python3 ../desktop/apps/shell/test/hung.py

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures. Without
our compositor's binary it prints UNJUDGED, except on arm64 in the workflow (program.py's rule)."""
import concurrent.futures, os, re, shutil, signal, subprocess, sys, tempfile, threading, time, traceback

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", "..", "..", "kit"))
SHELL = os.path.join(KIT, "..", "desktop", "apps", "shell")
sys.path.insert(0, HERE)
from program import BUNDLE, CLI, COMPOSITOR, HEIGHT, NODE, ask, check as verdict, failures, near, pixel, png_rows, wait_for  # noqa: E402
from kitapp import App  # noqa: E402
from sway import APP_ID, BUNDLE as WINDOW  # noqa: E402

# The short tick, in seconds; the limits are 4 of it, and 24 at the start.
TICK = 1.0
# From a hold to the bar back, at most: the rest, the limit, and a loaded runner's start.
BACK_S = {"shipped": 45, "short": 30}
BACK_AT_START_S = 60
CHECKS = 12
done = []


def check(name, ok, seen):
    done.append(name)
    verdict(name, ok, seen)


def window(work, what):
    """An app's window under this desktop (shell.py's), each with an inspect socket of its own: they
    are open at once."""
    a = App(bundle=WINDOW, size="400x300", painter="cpu", n=f"hung-{what}", cwd=os.path.dirname(WINDOW),
            env={"SHELL_TEST_MODE": "window", "KIT_APP_ID": APP_ID, "XDG_RUNTIME_DIR": work, "WAYLAND_DISPLAY": "desktop"})
    a.wait_first_frame(60)
    a.wait_sockets()
    return a


class Desktop:
    """Our compositor with the desktop's program as its one piece."""

    def __init__(self, name, start_hold=None, args=(), is_shipped=False):
        self.name = name
        self.work = tempfile.mkdtemp(prefix="kit-hung-", dir="/tmp")
        self.hold_path = os.path.join(self.work, "hold")
        if start_hold:
            self.hold(start_hold)
        env = dict(os.environ, XDG_RUNTIME_DIR=self.work, ROUGE_COMPOSITOR_TEST_INPUT="1", KIT_SYSTEM_HELPER="/nonexistent",
                   KIT_TEST_HANG=self.hold_path)
        env.pop("KIT_TEST_HANG_TICK_MS", None)
        if not is_shipped:
            env["KIT_TEST_HANG_TICK_MS"] = str(round(TICK * 1000))
        env.setdefault("KIT_ADDON", os.path.join(KIT, "target", "addon", "kit_node_host.node"))
        env.pop("WAYLAND_DISPLAY", None)
        env.pop("NOTIFY_SOCKET", None)
        self.log_path = os.path.join(self.work, "compositor.log")
        self.comp = subprocess.Popen([COMPOSITOR, "--headless", "--size", "1200x800", "--scale", "1", "--renderer", "pixman", "--socket", "desktop",
                                      "--control", "--no-shell-folders", "--wallpaper", "none", *args,
                                      "--shell-reserving", f"{NODE} {CLI} start --app {SHELL} --bundle {BUNDLE}"],
                                     cwd=KIT, env=env, stdout=open(self.log_path, "w"), stderr=subprocess.STDOUT)
        self.ctl = os.path.join(self.work, "desktop.control")
        self.windows = []
        wait_for(lambda: os.path.exists(self.ctl), 15)

    def text(self):
        return open(self.log_path, errors="replace").read()

    def starts(self):
        return [int(p) for p in re.findall(r"started \(pid (\d+)\)", self.text())]

    def ends(self):
        return [l[l.index("ended ("):] for l in self.text().splitlines() if "ended (" in l]

    def hold(self, line):
        with open(self.hold_path + ".new", "w") as f:
            f.write(line + "\n")
        os.rename(self.hold_path + ".new", self.hold_path)

    def is_held(self):
        """Waits for the hold to have begun: the program asks itself at most every 10 s."""
        return wait_for(lambda: not os.path.exists(self.hold_path), 30)

    def is_bar_drawn(self):
        """Black between the bar's mark and its middle, which the desktop behind it is not."""
        row = HEIGHT // 2
        return near(pixel(png_rows(ask(self.ctl, {"cmd": "picture"})["png"], row + 1), 200, row), (0, 0, 0), 8)

    def places(self):
        return {x["id"]: [x["x"], x["y"], x["width"], x["height"]] for x in ask(self.ctl, {"cmd": "windows"})["windows"] if x["mapped"]}

    def is_sound(self):
        return len(self.starts()) == 1 and not self.ends() and "kit: hung" not in self.text()

    def saw(self):
        return {"starts": len(self.starts()), "ends": [e[:400] for e in self.ends()]}

    def stop(self):
        for w in self.windows:
            w.stop()
        self.comp.terminate()
        try:
            self.comp.wait(5)
        except subprocess.TimeoutExpired:
            self.comp.kill()
        if any(f.startswith(f"hung.{self.name}") for f in failures):
            print(self.text()[-3000:])
        shutil.rmtree(self.work, ignore_errors=True)


def held_for_good(what, who, times="short"):
    d = Desktop(what, is_shipped=times == "shipped")
    limit = 10 if times == "shipped" else round(4 * TICK)
    try:
        shown = wait_for(d.is_bar_drawn, 60)
        d.windows.append(window(d.work, what))
        wait_for(d.places, 10)
        time.sleep(0.5)
        before = d.places()
        d.hold(what)
        held = d.is_held()
        t0 = time.monotonic()
        moved = []

        def is_back():
            now = d.places()
            if now != before:
                moved.append(now)
            return len(d.starts()) == 2 and d.is_bar_drawn()

        back = wait_for(is_back, BACK_S[times])
        seconds = round(time.monotonic() - t0, 1)
        why = d.ends()[0] if d.ends() else ""
        check(f"hung.{what}.ended-and-back.{times}-times",
              bool(shown and held and back) and seconds >= limit - 1 and "exit status: 1" in why and f"kit: hung: {who} did not answer for {limit} s" in why
              and "system call" in why and before and not moved,
              {"back_s": seconds, "why": why[:400], "starts": len(d.starts()), "windows": before, "moved": moved[:2]})
    finally:
        d.stop()


def at_start():
    d = Desktop("at-start", start_hold="app")
    try:
        t0 = time.monotonic()
        back = wait_for(lambda: len(d.starts()) == 2 and d.is_bar_drawn(), BACK_AT_START_S)
        seconds = round(time.monotonic() - t0, 1)
        why = d.ends()[0] if d.ends() else ""
        check("hung.at-start.ended-and-back", bool(back) and seconds >= 24 * TICK - 1 and f"did not answer for {round(24 * TICK)} s" in why,
              {"back_s": seconds, "why": why[:400], "starts": len(d.starts())})
    finally:
        d.stop()


def starts_locked():
    d = Desktop("locked", args=("--start", "locked"))
    try:
        # Well past the start's limit.
        time.sleep(24 * TICK + 8)
        text = d.text()
        check("hung.locked.nothing-ends", "locked: the cover is on the screen" in text and d.is_sound() and "kit: the first frame" not in text,
              {**d.saw(), "cover": "locked: the cover" in text, "first_frame": "kit: the first frame" in text})
    finally:
        d.stop()


def compositor_stopped():
    """No frame callback and no answer from the compositor, while the bar's clock turns a minute and
    so draws."""
    d = Desktop("compositor")
    try:
        shown = wait_for(d.is_bar_drawn, 60)
        time.sleep((55 - time.time()) % 60)
        d.comp.send_signal(signal.SIGSTOP)
        time.sleep(12)
        d.comp.send_signal(signal.SIGCONT)
        time.sleep(3)
        check("hung.compositor.stopped-12s-over-a-minute", bool(shown) and d.is_sound() and bool(wait_for(d.is_bar_drawn, 10)), d.saw())
    finally:
        d.stop()


def works():
    """One program through what is no hang, and then a hang with a stop in it."""
    d = Desktop("sound")
    try:
        shown = wait_for(d.is_bar_drawn, 60)
        check("hung.sound.first-frame-told", bool(shown) and len(re.findall(r"kit: the first frame came \d+ ms after the start", d.text())) == 1, {})

        # Under two thirds of the limit of 4 s: a second that a loaded machine takes costs nothing.
        for what in ("app", "drawing"):
            d.hold(f"{what} 2500")
            held = d.is_held()
            time.sleep(5)
            check(f"hung.sound.{what}-held-2500ms", bool(held) and d.is_sound(), d.saw())

        os.kill(d.starts()[-1], signal.SIGSTOP)
        time.sleep(8)
        os.kill(d.starts()[-1], signal.SIGCONT)
        time.sleep(5)
        check("hung.sound.stopped-8s", d.is_sound(), d.saw())

        # A hang, and the process stopped in it for twice the limit: the stop is no time.
        d.hold("drawing")
        held = d.is_held()
        pid = d.starts()[-1]
        os.kill(pid, signal.SIGSTOP)
        time.sleep(8)
        os.kill(pid, signal.SIGCONT)
        t0 = time.monotonic()
        ended = wait_for(d.ends, 20)
        seconds = round(time.monotonic() - t0, 1)
        check("hung.sound.a-stop-counts-as-no-time", bool(held and ended) and seconds >= 2 * TICK and "kit: hung" in ended[0], {"ended_s_after_the_stop": seconds, **d.saw()})
    finally:
        d.stop()


def every_processor_busy():
    d = Desktop("busy")
    try:
        shown = wait_for(d.is_bar_drawn, 60)
        busy = [subprocess.Popen([sys.executable, "-c", "while True: pass"]) for _ in range(4 * os.cpu_count())]
        try:
            # Past twice the limit, with a question each 5 s.
            time.sleep(12)
        finally:
            for p in busy:
                p.kill()
                p.wait()
        check("hung.busy.every-processor-12s", bool(shown) and d.is_sound(), d.saw())
    finally:
        d.stop()


def main():
    if not os.access(COMPOSITOR, os.X_OK):
        if os.path.exists(os.path.join(KIT, "target", "compositor", "required")):
            check("hung.compositor", False, f"no compositor at {os.path.relpath(COMPOSITOR, KIT)}, and this run must have one")
        else:
            print(f"UNJUDGED hung: SKIPPED, no compositor at {os.path.relpath(COMPOSITOR, KIT)} (KIT_COMPOSITOR)", flush=True)
        return
    # Longest first, three at a time. The compositor's stop mostly waits for the clock, and takes
    # no place among them.
    cases = [(works,), (starts_locked,), (at_start,), (held_for_good, "app", "the app's thread", "shipped"),
             (held_for_good, "drawing", "the drawing thread"), (held_for_good, "lock", "the drawing thread")]
    waiting = threading.Thread(target=compositor_stopped)
    waiting.start()
    with concurrent.futures.ThreadPoolExecutor(3) as pool:
        for run in [pool.submit(case, *args) for case, *args in cases]:
            if run.exception():
                traceback.print_exception(run.exception())
    waiting.join()
    every_processor_busy()
    # A part of this that broke off printed no line of its own.
    seen = len(done)
    check("hung.every-check-ran", seen == CHECKS, {"checks": seen, "of": CHECKS})
    print(f"{len(failures)} failures", flush=True)


if __name__ == "__main__":
    main()
    sys.exit(len(failures))
