#!/usr/bin/env python3
"""The desktop's program when it stops answering (T2211; docs/proposals/desktop-program.md, "A
program that does not answer"): it ends itself and our compositor starts it again. The program as
it ships, under our compositor, held by the checks' hook (KIT_TEST_HANG, crates/backend-rune's
hung.rs), each hold from the program's next question to itself on:

- the app's thread, the drawing thread, and a lock that both come to wait for, each held for good:
  the program ends with a line that says which, and the bar is back; the window does not move;
- the same as the program starts, before it has answered at all: ended at the longer limit.

And nothing ends a program that works: a thread held for 9 s, the process stopped (SIGSTOP), the
compositor stopped, every processor busy, and a session that starts locked, where no frame is ever
shown. A hang during which the process is stopped is ended only after the time it has had since:
the stop counts as no time.

    python3 apps/shell/test/hung.py

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures. Without
our compositor's binary it prints UNJUDGED, except on arm64 in the workflow (program.py's rule)."""
import os, re, shutil, signal, subprocess, sys, tempfile, threading, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
SHELL = os.path.join(KIT, "apps", "shell")
sys.path.insert(0, HERE)
from program import BUNDLE, CLI, COMPOSITOR, HEIGHT, NODE, ask, check as verdict, failures, near, pixel, png_rows, wait_for  # noqa: E402
from shell import APP_ID, BUNDLE as WINDOW, App  # noqa: E402

# From a hold to the bar back: 10 s of ticks after a rest of 10 s, and a loaded runner's start.
BACK_S = 45
BACK_AT_START_S = 110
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

    def __init__(self, name, start_hold=None, args=()):
        self.name = name
        self.work = tempfile.mkdtemp(prefix="kit-hung-", dir="/tmp")
        self.hold_path = os.path.join(self.work, "hold")
        if start_hold:
            self.hold(start_hold)
        env = dict(os.environ, XDG_RUNTIME_DIR=self.work, ROUGE_COMPOSITOR_TEST_INPUT="1", KIT_SYSTEM_HELPER="/nonexistent",
                   KIT_TEST_HANG=self.hold_path)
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


def held_for_good(what, who):
    d = Desktop(what)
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

        back = wait_for(is_back, BACK_S)
        seconds = round(time.monotonic() - t0, 1)
        why = d.ends()[0] if d.ends() else ""
        check(f"hung.{what}.ended-and-back",
              bool(shown and held and back) and seconds >= 9 and "exit status: 1" in why and f"kit: hung: {who} did not answer for 10 s" in why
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
        check("hung.at-start.ended-and-back", bool(back) and seconds >= 55 and "did not answer for 60 s" in why,
              {"back_s": seconds, "why": why[:400], "starts": len(d.starts())})
    finally:
        d.stop()


def starts_locked():
    d = Desktop("locked", args=("--start", "locked"))
    try:
        time.sleep(75)
        text = d.text()
        check("hung.locked.nothing-ends", "locked: the cover is on the screen" in text and d.is_sound() and "kit: the first frame" not in text,
              {**d.saw(), "cover": "locked: the cover" in text, "first_frame": "kit: the first frame" in text})
    finally:
        d.stop()


def works():
    """One program through everything that is no hang, and then a hang with a stop in it."""
    d = Desktop("sound")
    try:
        shown = wait_for(d.is_bar_drawn, 60)
        check("hung.sound.first-frame-told", bool(shown) and len(re.findall(r"kit: the first frame came \d+ ms after the start", d.text())) == 1, {})

        def held_for_9s(what):
            d.hold(f"{what} 9000")
            held = d.is_held()
            time.sleep(13)
            check(f"hung.sound.{what}-held-9s", bool(held) and d.is_sound(), d.saw())

        held_for_9s("app")
        held_for_9s("drawing")

        os.kill(d.starts()[-1], signal.SIGSTOP)
        time.sleep(25)
        os.kill(d.starts()[-1], signal.SIGCONT)
        time.sleep(12)
        check("hung.sound.stopped-25s", d.is_sound(), d.saw())

        # No frame callback and no answer from the compositor, past a minute's turn of the clock.
        d.comp.send_signal(signal.SIGSTOP)
        time.sleep(65)
        d.comp.send_signal(signal.SIGCONT)
        time.sleep(3)
        check("hung.sound.compositor-stopped-65s", d.is_sound() and bool(wait_for(d.is_bar_drawn, 10)), d.saw())

        busy = [subprocess.Popen([sys.executable, "-c", "while True: pass"]) for _ in range(4 * os.cpu_count())]
        try:
            time.sleep(30)
        finally:
            for p in busy:
                p.kill()
                p.wait()
        check("hung.sound.every-processor-busy-30s", d.is_sound(), d.saw())

        # A hang, and the process stopped in it for longer than the limit: the stop is no time.
        d.hold("drawing")
        held = d.is_held()
        pid = d.starts()[-1]
        os.kill(pid, signal.SIGSTOP)
        time.sleep(25)
        os.kill(pid, signal.SIGCONT)
        t0 = time.monotonic()
        ended = wait_for(d.ends, 20)
        seconds = round(time.monotonic() - t0, 1)
        check("hung.sound.a-stop-counts-as-no-time", bool(held and ended) and seconds >= 5 and "kit: hung" in ended[0], {"ended_s_after_the_stop": seconds, **d.saw()})
    finally:
        d.stop()


def main():
    if not os.access(COMPOSITOR, os.X_OK):
        if os.path.exists(os.path.join(KIT, "target", "compositor", "required")):
            check("hung.compositor", False, f"no compositor at {os.path.relpath(COMPOSITOR, KIT)}, and this run must have one")
        else:
            print(f"UNJUDGED hung: SKIPPED, no compositor at {os.path.relpath(COMPOSITOR, KIT)} (KIT_COMPOSITOR)", flush=True)
        return
    threads = [threading.Thread(target=held_for_good, args=a) for a in (("app", "the app's thread"), ("drawing", "the drawing thread"), ("lock", "the drawing thread"))]
    threads += [threading.Thread(target=at_start), threading.Thread(target=starts_locked)]
    for t in threads:
        t.start()
    for t in threads:
        t.join()
    works()
    # A part of this that broke off printed no line of its own.
    seen = len(done)
    check("hung.every-check-ran", seen == CHECKS, {"checks": seen, "of": CHECKS})
    print(f"{len(failures)} failures", flush=True)


if __name__ == "__main__":
    main()
    sys.exit(len(failures))
