#!/usr/bin/env python3
"""A frame somebody waits on is drawn once (T1377). An app may ask when a change of its is on the screen,
and make the next one then. Drawn on the graphics card, a window used to draw the same picture once more as
the word came; the desktop took that for the window's next frame, and the change made in between came to the
screen a refresh later, every time.

Under our compositor, for each painter (`gpu`: the card's way, over whatever driver there is; `cpu`), a
window and a shell surface (`strip`). A frame here is one the desktop drew for it: the processor's painter
makes the second one too and hands nothing over, so the app's own count would say two.

- **presented.<painter>.<which>.still**: what nothing changes draws nothing.
- **presented.<painter>.<which>.asked**: asked for one more frame (the inspect request `present`), ASKED times,
  the desktop gets one for each, and each is answered.
- **presented.<painter>.<which>.chain**: CHAIN changes, each made as the one before is on the screen: as many
  words as changes and as many frames, not twice as many. The time between two is reported, not judged: one
  refresh where the machine keeps up.
- **presented.<painter>.<which>.meanwhile**: a change that is asked about, and another one a little later that
  is not, before the word, around it and after it: the later one is what the desktop shows. What drew too
  little would keep the first one's color.

The app is test/app/presented.tsx. Needs our compositor's binary, as the painter's check (painter.py):
UNJUDGED without it, except where the run must have one.

    python3 packages/components/test/presented.py

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import os, shutil, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
import shape  # noqa: E402
from checks import check, failures  # noqa: E402
from kitapp import App, line_call  # noqa: E402
from painter import COMPOSITOR, ask, near, pixel, png_rows, wait_for  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "presented.mjs")
# As the app has them (app/presented.tsx).
COLORS = [(0xC0, 0x20, 0x20), (0x20, 0xA0, 0x20), (0x20, 0x40, 0xC0), (0xD0, 0xB0, 0x20)]
STILL_S = 0.5
# More than any frame that a word sets off takes to come.
AFTER_S = 0.15
ASKED, CHAIN = 10, 30
# Around the refresh of 16.7 ms at which the first of the two is shown.
MEANWHILE_MS = [0, 1, 3, 5, 7, 9, 11, 13, 15, 17, 20, 30]


def drawn_by(ctl, act):
    """What `act` answers, and the frames the desktop drew until it has been left alone for a while."""
    drawn = lambda: ask(ctl, {"cmd": "frames"})["frames"]["drawn"]
    before = drawn()
    said = act()
    time.sleep(AFTER_S)
    return said, drawn() - before


def judge(painter, which, work, rt, ctl):
    sock, name = os.path.join(work, f"{painter}-{which}.sock"), f"presented.{painter}.{which}"
    env = {"XDG_RUNTIME_DIR": rt, "WAYLAND_DISPLAY": "presented", "PRESENTED_SOCK": sock, "PRESENTED_STRIP": "1" if which == "strip" else ""}
    a = App(bundle=BUNDLE, size="300x200", painter=painter, env=env)
    try:
        a.wait_first_frame(90)
        a.wait_sockets()
        if which == "strip":
            of_it = [shape.OUTPUT[0] // 2, 30, 1, 1]
        else:
            # Not its middle: that is the screen's, where the pointer's picture is.
            window = wait_for(lambda: shape.the_window(ctl), 10, 0.02)
            of_it = [int(window["x"] + 40), int(window["y"] + window["height"] - 40), 1, 1]
        shown = lambda: pixel(png_rows(ask(ctl, {"cmd": "picture", "rect": of_it})["png"]), 0, 0)
        # What the start set off has ended by then.
        time.sleep(1)

        _, drawn = drawn_by(ctl, lambda: time.sleep(STILL_S))
        check(f"{name}.still", drawn == 0, {"frames": drawn, "seconds": STILL_S + AFTER_S})

        answers, frames = [], []
        for _ in range(ASKED):
            answer, drawn = drawn_by(ctl, a.inspect.present)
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
        check(f"{name}.meanwhile", not wrong, {"wrong": wrong, "after_ms": MEANWHILE_MS, "at": of_it[:2]})
    finally:
        a.stop()
        for line in open(a.err_path, errors="replace"):
            if "the window is drawn on" in line:
                print(f"INFO {name}: {line.strip()[:200]}", flush=True)


def main():
    if not os.path.exists(COMPOSITOR):
        if os.path.exists(os.path.join(os.path.dirname(COMPOSITOR), "required")):
            check("presented", False, {"missing": "the compositor's binary, which this run must have"})
        else:
            print("UNJUDGED presented: no compositor binary (KIT_COMPOSITOR)", flush=True)
        return len(failures)
    work = tempfile.mkdtemp(prefix="kit-presented-")
    comp, log, log_path, rt, ctl = shape.start(1, work, "presented")
    try:
        for painter in ("gpu", "cpu"):
            for which in ("window", "strip"):
                judge(painter, which, work, rt, ctl)
    finally:
        shape.stop(comp, log, log_path, "presented.log")
        shutil.rmtree(work, ignore_errors=True)
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
