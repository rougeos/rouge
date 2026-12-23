#!/usr/bin/env python3
"""A key and a click made while something moves reach the app at once (T908;
test/app/inputAtOnce.tsx). Run in the session of packages/components/test/behaviour.sh, part
`input-at-once`.

The renderer can give a key or a press to the app when it arrives, or with the window's next
frame. With the next frame, an input made while a ring turns waits half a refresh on average, and
the frame that takes it leaves without the app's answer (docs/threads.md, "Input at once").

The same app is started as we ship it, and with the renderer told to wait for the frame
(`RUNE_KEYBOARD_DISPATCH` and `RUNE_POINTER_DISPATCH`, `batched`). In each, `COUNT` keys and
`COUNT` clicks are made with the session's virtual devices, at moments spread evenly over the
refresh. What is judged is the difference of the two medians, from an input made to the app's
handler: what a slow runner adds is in both.

- `input-at-once.keys`, `input-at-once.clicks`: as shipped, an input reaches the app at least
  `SOONER_MS` sooner. FAIL too when an input never came. UNJUDGED, not FAIL, on a runner the speed
  gauge finds slow (docs/ci.md, "Unjudged by speed"), and when the ring did not keep the window
  drawing (nothing was tested).
"""
import json, os, statistics, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.insert(0, os.path.join(KIT, "tests", "conformance"))
from kitapp import App, centre, send_input  # noqa: E402
from speed import runner_speed, too_slow  # noqa: E402

COUNT = 34
REFRESH_S = 1 / 60
# From one input to the next: six refreshes, and a part of one that spreads the moments evenly
# over the refresh whatever the count (the golden ratio's).
GAP_S = (6 + 0.618) * REFRESH_S
# Half a refresh is 8.3 ms; half of that is far from both answers.
SOONER_MS = 4
# Frames a second under which the ring did not keep the window drawing.
MIN_FRAMES = 40
# The key `a` (its evdev code).
KEY = 30


def noted(a, kind):
    """When each input of a kind reached the app, as the app wrote it."""
    out = []
    with open(a.err_path, errors="replace") as f:
        for line in f:
            if line.startswith('{"atOnce"'):
                n = json.loads(line)
                if n["atOnce"] == kind:
                    out.append(n["at"])
    return out


def series(a, kind, text):
    """How long each of COUNT inputs took to reach the app, in ms; None when one never came."""
    before, sent, start = len(noted(a, kind)), [], time.time()
    for i in range(COUNT):
        time.sleep(max(0, start + i * GAP_S - time.time()))
        sent.append(time.time() * 1000)
        send_input(text)
    time.sleep(0.5)
    got = noted(a, kind)[before:]
    return [round(g - s, 1) for s, g in zip(sent, got)] if len(got) == COUNT else None


def measure(n, env):
    a = App(bundle=os.path.join(HERE, "app", "dist", "inputAtOnce.mjs"), size="600x420", n=n, env=env)
    try:
        a.wait_first_frame()
        a.wait_sockets()
        time.sleep(0.5)
        # vinput reads whole numbers only.
        (fx, fy), (tx, ty) = ([int(v) for v in centre(a, id)] for id in ("once-field", "once-tap"))
        send_input(f"move {fx} {fy}\nclick\n")
        time.sleep(0.5)
        f0, t0 = a.frame(), time.time()
        keys = series(a, "key", f"key {KEY} down\nkey {KEY} up\n")
        send_input(f"move {tx} {ty}\n")
        time.sleep(0.3)
        clicks = series(a, "click", "click\n")
        return {"keys": keys, "clicks": clicks, "frames_per_s": round((a.frame() - f0) / (time.time() - t0), 1)}
    finally:
        a.stop()


def main():
    shipped = measure(0, {"RUNE_KEYBOARD_DISPATCH": None, "RUNE_POINTER_DISPATCH": None})
    waiting = measure(1, {"RUNE_KEYBOARD_DISPATCH": "batched", "RUNE_POINTER_DISPATCH": "batched"})
    frames = min(shipped["frames_per_s"], waiting["frames_per_s"])
    failed = 0
    for kind in ("keys", "clicks"):
        now, then = shipped[kind], waiting[kind]
        line = {"count": COUNT, "sooner_bound_ms": SOONER_MS, "frames_per_s": frames}
        if now is None or then is None:
            failed += 1
            print(f"FAIL input-at-once.{kind}: an input never reached the app: {json.dumps({**line, 'shipped': now, 'with_the_frame': then})}", flush=True)
            continue
        a, b = statistics.median(now), statistics.median(then)
        line.update(shipped_ms=round(a, 1), with_the_frame_ms=round(b, 1), sooner_ms=round(b - a, 1))
        ok = b - a >= SOONER_MS
        why = None if ok else too_slow(runner_speed())
        if frames < MIN_FRAMES:
            why = f"the window drew {frames} frames a second, under {MIN_FRAMES}"
        if why:
            print(f"UNJUDGED input-at-once.{kind}: {why}: {json.dumps(line)}", flush=True)
            continue
        failed += not ok
        print(f"{'PASS' if ok else 'FAIL'} input-at-once.{kind}: {json.dumps(line)}", flush=True)
    return failed


if __name__ == "__main__":
    sys.exit(1 if main() else 0)
