"""A press at rest (T2515): a pass that draws nothing, as the press's is, uses up no refresh, so the
app's answer to it is drawn at once; and nobody is told of frames faster than one a refresh."""
import os
import re
import statistics
import time

SECONDS = (15, 15)  # pixman and gles on a hosted runner

# A frame at 60 Hz, in ms. What an answer at rest must come well within.
FRAME = 16.7
AT_ONCE = 8


def step(hc, renderer, target, work):
    rt = os.path.join(work, f"{renderer}-press-at-rest")
    os.mkdir(rt, 0o700)
    comp, ctl, cenv, log = hc.start(renderer, target, rt, f"wayland-press-{renderer}", {"ROUGE_COMPOSITOR_TEST_INPUT": "1"})
    probes = []
    say = lambda ok, what: hc.check(ok, f"{renderer}: {what} (T2515)")

    def window(color):
        p = hc.Probe(target, cenv)
        probes.append(p)
        p(f"toplevel 200 150 {color}")
        return p

    def answered(a, at):
        """Eight presses on the window, each after a rest: the ms from the answer's commit to its
        frame callback."""
        took = []
        hc.told_to(ctl, {"cmd": "test_motion", "x": at["x"] + 50, "y": at["y"] + 50})
        for _ in range(8):
            time.sleep(0.3)
            a.p.stdin.write("press-answer 1\n")
            a.p.stdin.flush()
            time.sleep(0.05)
            for state in ("press", "release"):
                hc.told_to(ctl, {"cmd": "test_button", "x": 0, "y": 0, "state": state, "still": True})
            got = a.p.stdout.readline().strip()
            m = re.match(r"pressed 1 callback (-?[\d.]+) presented (-?[\d.]+)$", got)
            assert m, got
            took.append(float(m[1]))
        return took

    try:
        a = window("3355aa")
        time.sleep(0.5)
        at = next(w for w in hc.ask(ctl, {"cmd": "windows"})["windows"] if w["focused"])
        rest = answered(a, at)
        say(statistics.median(rest) < AT_ONCE, f"at rest, what an app draws in answer to a press is shown at once: callbacks after {rest} ms (median below {AT_ONCE})")
        frames = lambda: (lambda f: f["drawn"] + f["empty"])(hc.ask(ctl, {"cmd": "frames"})["frames"])
        time.sleep(0.5)
        f0 = frames()
        time.sleep(1)
        say(frames() - f0 <= 1, f"at rest again, nothing is composed: {frames() - f0} passes in a second")
        for how in ("none", "damage", "outside"):
            got = a(f"callback-loop {how} 1000")
            n = int(got.split()[1])
            say(20 <= n <= 62, f"a window that asks for each frame and commits {how}: {n} callbacks in a second, no faster than one a refresh")
        # Something plays in another window: the answer waits for the refresh as it did, no longer.
        b = window("aa5533")
        b.p.stdin.write("callback-loop damage 6000\n")
        b.p.stdin.flush()
        time.sleep(0.2)
        a_at = next(w for w in hc.ask(ctl, {"cmd": "windows"})["windows"] if w["id"] == at["id"])
        hc.told_to(ctl, {"cmd": "test_motion", "x": a_at["x"] + 5, "y": a_at["y"] + 5})
        for state in ("press", "release"):
            hc.told_to(ctl, {"cmd": "test_button", "x": 0, "y": 0, "state": state, "still": True})
        time.sleep(0.2)
        playing = answered(a, a_at)
        say(statistics.median(playing) <= FRAME + 3, f"with another window playing, an answer waits no longer than for the refresh: {playing} ms")
        played = b.p.stdout.readline().strip()
        say(int(played.split()[1]) <= 6 * 62, f"and that window draws no faster than the screen: {played} in 6 s")
    finally:
        for p in probes:
            p.close()
        hc.stop(comp, log)
