"""What the window's drag region costs while a long list scrolls under the bar (T3014): the app's
processor time for the same scroll, on our compositor, in the window of
packages/components/test/app/overBar.tsx.

  long, list              under the bar: no node of theirs can be over it;
  long-strip, list-strip  starting 8 points inside it, so that their nodes are looked at.

Each figure is the app's processor time (all threads, /proc) in microseconds for one scroll step of
8 points, the median of RUNS runs of STEPS steps down and back, with the least and the most. Build
the app first; KIT_ADDON picks the module (an A/B), KIT_COMPOSITOR the compositor.

    python3 tests/bench/over_bar.py [MODE...]
"""
import os
import statistics
import sys
import tempfile
import time

KIT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.insert(0, os.path.join(KIT, "packages", "components", "test"))
from compositor import COMPOSITOR, ask, wait_for  # noqa: E402
from kitapp import App, CLK  # noqa: E402
from shape import start, stop, the_window  # noqa: E402

BUNDLE = os.path.join(KIT, "packages", "components", "test", "app", "dist", "overBar.mjs")
MODES = ("long", "long-strip", "list", "list-strip")
RUNS = 5
STEPS = 300
STEP = 8


def ticks(pid):
    with open(f"/proc/{pid}/stat") as f:
        fields = f.read().rsplit(")", 1)[1].split()
    return int(fields[11]) + int(fields[12])


def scroll(ctl, dy):
    for _ in range(STEPS):
        ask(ctl, {"cmd": "test_scroll", "source": "continuous", "dy": dy})
        time.sleep(1 / 60)


def run(work, mode, n):
    name = "bench-" + mode
    comp, log, log_path, rt, ctl = start(1, work, name)
    app = None
    try:
        token = ask(ctl, {"cmd": "test_token"})["token"]
        app = App(bundle=BUNDLE, size="640x400", n=n, painter="cpu", args=("--title-bar", "hidden"), cwd=KIT,
                  env={"XDG_RUNTIME_DIR": rt, "WAYLAND_DISPLAY": name, "XDG_ACTIVATION_TOKEN": token, "OVER_BAR": mode})
        app.wait_first_frame(60)
        app.wait_sockets()
        window = wait_for(lambda: the_window(ctl), 10)
        ask(ctl, {"cmd": "test_motion", "x": window["x"] + 320, "y": window["y"] + 200})
        app.inspect.idle(10)
        # Once unmeasured: what is built on the way is built.
        scroll(ctl, STEP)
        scroll(ctl, -STEP)
        time.sleep(2)
        got = []
        for _ in range(RUNS):
            before = ticks(app.p.pid)
            scroll(ctl, STEP)
            scroll(ctl, -STEP)
            got.append((ticks(app.p.pid) - before) / CLK / (2 * STEPS) * 1e6)
        print(f"FIGURE over-bar.{mode}: median {statistics.median(got):.0f} us a step (least {min(got):.0f}, most {max(got):.0f})", flush=True)
    finally:
        if app:
            app.stop()
        stop(comp, log, log_path, name + "-compositor.log")


def main():
    if not os.path.exists(COMPOSITOR):
        raise SystemExit(f"no compositor at {COMPOSITOR}")
    with tempfile.TemporaryDirectory(prefix="ob-") as work:
        for n, mode in enumerate(sys.argv[1:] or MODES):
            run(work, mode, 70 + n)


main()
