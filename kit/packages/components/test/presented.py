#!/usr/bin/env python3
"""A frame somebody waits on is drawn once (T1377). An app may ask when a change of its is on the screen,
and make the next one then. Drawn on the graphics card, a window used to draw the same picture once more as
the word came; the desktop took that for the window's next frame, and the change made in between came to the
screen a refresh later, every time.

Under our compositor: a window drawn by each painter (`gpu.window`: the card's way, over whatever driver
there is; `cpu.window`), and a shell surface (`strip`, in a program the compositor starts, as only its own
get one). A frame here is one the desktop drew for it: the processor's painter makes the second one too and
hands nothing over, so the app's own count would say two.

- **presented.<which>.still**: what nothing changes draws nothing.
- **presented.<which>.asked**: asked for one more frame (the inspect request `present`), ASKED times,
  the desktop gets one for each, and each is answered.
- **presented.<which>.chain**: CHAIN changes, each made as the one before is on the screen: as many
  words as changes and as many frames, not twice as many. The time between two is reported, not judged: one
  refresh where the machine keeps up.
- **presented.<which>.meanwhile**: a change that is asked about, and another one a little later that
  is not, before the word, around it and after it: the later one is what the desktop shows. What drew too
  little would keep the first one's color.
- **presented.<which>.picture**: a picture of ready pixels, put there PICTURES times as a new element, gets
  one frame each. A second, with the same pixels, came of asking where the element was laid out (T1506).

The app is test/app/presented.tsx. Needs our compositor's binary, as the painter's check (painter.py):
UNJUDGED without it, except where the run must have one.

    python3 packages/components/test/presented.py

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import os, shutil, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
import compositor  # noqa: E402
import shape  # noqa: E402
from checks import check, failures  # noqa: E402
from kitapp import CLI, NODE, App, Inspect, line_call  # noqa: E402
from painter import COMPOSITOR, ask, near, pixel, png_rows, wait_for  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "presented.mjs")
# As the app has them (app/presented.tsx).
COLORS = [(0xC0, 0x20, 0x20), (0x20, 0xA0, 0x20), (0x20, 0x40, 0xC0), (0xD0, 0xB0, 0x20)]
STILL_S = 0.5
# More than any frame that a word sets off takes to come.
AFTER_S = 0.15
ASKED, CHAIN, PICTURES = 10, 30, 5
PICTURE = (0xC0, 0x20, 0xC0)
# Around the refresh of 16.7 ms at which the first of the two is shown.
MEANWHILE_MS = [0, 1, 3, 5, 7, 9, 11, 13, 15, 17, 20, 30]


def drawn_by(ctl, act):
    """What `act` answers, and the frames the desktop drew until it has been left alone for a while."""
    drawn = lambda: ask(ctl, {"cmd": "frames"})["frames"]["drawn"]
    before = drawn()
    said = act()
    time.sleep(AFTER_S)
    return said, drawn() - before


def judge(name, inspect, sock, ctl, of_it):
    """The five checks of what is drawn at the point `of_it`, by the app that serves `inspect` and `sock`."""
    shown = lambda: pixel(png_rows(ask(ctl, {"cmd": "picture", "rect": [*of_it, 1, 1]})["png"]), 0, 0)
    if not wait_for(lambda: near(shown(), COLORS[0]), 10, 0.05):
        check(name, False, {"shown at first": shown(), "not": COLORS[0], "at": of_it})
        return
    # What the start set off has ended by then.
    time.sleep(1)

    _, drawn = drawn_by(ctl, lambda: time.sleep(STILL_S))
    check(f"{name}.still", drawn == 0, {"frames": drawn, "seconds": STILL_S + AFTER_S})

    answers, frames = [], []
    for _ in range(ASKED):
        answer, drawn = drawn_by(ctl, inspect.present)
        answers.append(answer.get("shown"))
        frames.append(drawn)
    check(f"{name}.asked", frames == [1] * ASKED and all(answers), {"frames": frames, "answers": answers})

    said, drawn = drawn_by(ctl, lambda: line_call(sock, {"cmd": "chain", "times": CHAIN}))
    between = sorted(said["between"])
    check(f"{name}.chain", said["words"] == drawn == CHAIN, {"changes": CHAIN, "words": said["words"], "frames": drawn, "ms": [between[0], between[len(between) // 2], between[-1]]})

    wrong = {}
    for after in MEANWHILE_MS:
        last = line_call(sock, {"cmd": "meanwhile", "after": after})["changes"]
        if not wait_for(lambda: near(shown(), COLORS[last % len(COLORS)]), 1, 0.02):
            wrong[after] = {"shown": shown(), "not": COLORS[last % len(COLORS)]}
    check(f"{name}.meanwhile", not wrong, {"wrong": wrong, "after_ms": MEANWHILE_MS, "at": of_it})

    frames = [drawn_by(ctl, lambda: line_call(sock, {"cmd": "picture"}))[1] for _ in range(PICTURES)]
    # 28 points to the right of the point that shows the color.
    at = pixel(png_rows(ask(ctl, {"cmd": "picture", "rect": [of_it[0] + 28, of_it[1], 1, 1]})["png"]), 0, 0)
    check(f"{name}.picture", frames == [1] * PICTURES and near(at, PICTURE), {"frames": frames, "shown": at, "not": PICTURE})


def window(painter, work):
    name, sock = f"presented.{painter}.window", os.path.join(work, f"{painter}-window.sock")
    comp, log, log_path, rt, ctl = shape.start(1, work, f"window-{painter}")
    a = None
    try:
        a = App(bundle=BUNDLE, size="300x200", painter=painter, env={"XDG_RUNTIME_DIR": rt, "WAYLAND_DISPLAY": f"window-{painter}", "PRESENTED_SOCK": sock})
        a.wait_first_frame(90)
        a.wait_sockets()
        # Not its middle: that is the screen's, where the pointer's picture is.
        w = wait_for(lambda: shape.the_window(ctl), 10, 0.02)
        judge(name, a.inspect, sock, ctl, [int(w["x"] + 40), int(w["y"] + w["height"] - 40)])
    finally:
        if a:
            a.stop()
            for line in open(a.err_path, errors="replace"):
                if "the window is drawn on" in line:
                    print(f"INFO {name}: {line.strip()[:200]}", flush=True)
        shape.stop(comp, log, log_path, f"presented-window-{painter}.log")


def strip(work):
    name, sock, insp = "presented.strip", os.path.join(work, "strip.sock"), os.path.join(work, "strip.inspect")
    comp, log, log_path, ctl = compositor.start(1, work, "strip", f"{NODE} {CLI} start --bundle {BUNDLE}",
                                                {"KIT_SHELL": "1", "KIT_INSPECT": insp, "PRESENTED_SOCK": sock, "PRESENTED_STRIP": "1"})
    try:
        if not wait_for(lambda: all(os.path.exists(p) for p in (ctl, insp, sock)), 90):
            check(name, False, {"never served": open(log_path, errors="replace").read()[-1500:]})
            return
        judge(name, Inspect(insp), sock, ctl, [40, 30])
    finally:
        compositor.stop(comp, log, log_path, "presented-strip.log")


def main():
    if not os.path.exists(COMPOSITOR):
        if os.path.exists(os.path.join(os.path.dirname(COMPOSITOR), "required")):
            check("presented", False, {"missing": "the compositor's binary, which this run must have"})
        else:
            print("UNJUDGED presented: no compositor binary (KIT_COMPOSITOR)", flush=True)
        return len(failures)
    work = tempfile.mkdtemp(prefix="kit-presented-")
    try:
        for painter in ("gpu", "cpu"):
            window(painter, work)
        strip(work)
    finally:
        shutil.rmtree(work, ignore_errors=True)
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
