#!/usr/bin/env python3
"""A drag whose every motion sends the app an event, with the input hold and without it (T444;
test/app/backToBack.tsx, the slow slider: 12 ms of work a change). Run in the session of
packages/components/test/behaviour.sh, part `held-drag`.

The pointer goes down on the slider's knob, moves across it in steps of 3 pt every 8 ms (a
mouse's pace), and goes up. The app falls behind: each change takes it longer than the next
motion takes to come, so an answer is outstanding when the release comes, and the hold keeps
the release (and what follows it) until the app has answered. Each launch makes the drags with
the hold on, or off (`KIT_INPUT_HOLD=0`), launches alternating.

- `held-drag.no-jump`: with the hold, the largest step the slider took between two changes of
  a drag (the app's own readout, in thousandths of its range) is no larger than without it, but
  for one motion step. Motion the hold coalesced would make the knob jump.
- `held-drag.release-in-stall`: with the slider stalling the app for 1.6 s as it passes the
  middle (past the busy limit), the pointer goes up during the stall: once the app is back, the
  pointer moving with no button down leaves the slider where it was let go. A guard, not a proof
  of the renderer's rule that a release is never dropped: it passed with that rule taken out too
  (T444's log), because the busy layer, drawn over the window, ends the drag itself.
- `held-drag.release`: the release's delay, from its arrival to the first frame that shows the
  app's answer to it (the backend's drag trace, `drags`), and the frames drawn meanwhile,
  with the hold and without: the numbers, not judged.
"""
import json, os, statistics, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.insert(0, HERE)
from kitapp import SESSION, App, find, window_rect  # noqa: E402
from behaviour import check, failures  # noqa: E402

LAUNCHES = 4
DRAGS = 3
STEP = 3
GAP_S = 0.008


def send(text):
    with open(os.path.join(SESSION, "vinput"), "w") as f:
        f.write(text)


def readout(a):
    n = find(a.tree(), "b2b-slide")
    label = (n or {}).get("label") or ""
    if not label.startswith("b2b-slide="):
        return None
    changes, step, value = (int(x) for x in label[len("b2b-slide="):].split())
    return {"changes": changes, "step": step, "value": value}


def spread(xs):
    xs = sorted(x for x in xs if x is not None)
    if not xs:
        return None
    q = lambda p: round(xs[round((len(xs) - 1) * p)], 1)
    return {"n": len(xs), "median": q(0.5), "p95": q(0.95), "worst": q(1.0)}


def launch(hold):
    env = {} if hold else {"KIT_INPUT_HOLD": "0"}
    a = App(bundle=os.path.join(HERE, "app", "dist", "backToBack.mjs"), size="600x360", env=env)
    out = {"steps": [], "changes": [], "releases": [], "intervals": [], "lost": 0}
    try:
        a.wait_first_frame()
        a.wait_sockets()
        a.inspect.idle(5)
        time.sleep(0.3)
        # The knob, at the slider's start (value 0): the drag grabs it there and goes past the
        # slider's end, which it stops at. The knob's travel is read after the first drag.
        k = find(a.tree(), "b2b-slider-knob")["bounds"]
        o = window_rect(a.p.pid)
        x0, y = o["x"] + k[0] + k[2] / 2, o["y"] + k[1] + k[3] / 2
        x1 = o["x"] + o["width"] - 20
        for i in range(DRAGS):
            send(f"move {int(x0)} {int(y)}\n")
            time.sleep(0.2)
            a.inspect.idle(5)
            send("down\n")
            x = x0
            while x < x1:
                time.sleep(GAP_S)
                x = min(x1, x + STEP)
                send(f"move {int(x)} {int(y)}\n")
            send("up\n")
            # The app answers what it was sent, then is idle.
            end = time.time() + 10
            r = readout(a)
            while time.time() < end:
                time.sleep(0.2)
                a.inspect.idle(5)
                n = readout(a)
                if n == r:
                    break
                r = n
            if i == 0:
                k1 = find(a.tree(), "b2b-slider-knob")["bounds"]
                out["travel"] = k1[0] - k[0]
            out["steps"].append(r and r["step"])
            out["changes"].append(r and r["changes"])
            if not r or r["value"] < 990:
                out["lost"] += 1
            d = a.inspect.call("drags", wait=5)
            ups = [m for m in d.get("inputs", []) if m.get("phase") == "up"]
            out["releases"].append(ups[-1].get("presented") if ups else None)
        d = a.inspect.call("drags", wait=5)
        f = d.get("frames") or {}
        out["intervals"] = f.get("interval")
        out["hz"] = f.get("hz")
        out["delay"] = (d.get("all") or {}).get("delay")
    finally:
        a.stop()
    return out


def release_in_stall():
    a = App(bundle=os.path.join(HERE, "app", "dist", "backToBack.mjs"), size="600x360")
    try:
        a.wait_first_frame()
        a.wait_sockets()
        a.inspect.idle(5)
        time.sleep(0.3)
        a.action("b2b-answer-slow")
        a.inspect.idle(5)
        k = find(a.tree(), "b2b-slider-knob")["bounds"]
        o = window_rect(a.p.pid)
        x0, y = o["x"] + k[0] + k[2] / 2, o["y"] + k[1] + k[3] / 2
        x1 = o["x"] + o["width"] - 20
        send(f"move {int(x0)} {int(y)}\n")
        time.sleep(0.2)
        a.inspect.idle(5)
        send("down\n")
        x = x0
        while x < x1:
            time.sleep(GAP_S)
            x = min(x1, x + 6)
            send(f"move {int(x)} {int(y)}\n")
        # The stall began as the knob passed the middle; the window is drawn busy a second later.
        time.sleep(1.1)
        send("up\n")
        a.inspect.idle(8)
        time.sleep(0.3)
        after_up = readout(a)
        # The pointer back to the start, no button down: a drag still held would follow it.
        x = x1
        while x > x0:
            time.sleep(GAP_S)
            x = max(x0, x - 12)
            send(f"move {int(x)} {int(y)}\n")
        a.inspect.idle(5)
        time.sleep(0.3)
        after_move = readout(a)
        seen = {"after_release": after_up, "after_moving_back": after_move}
        check("held-drag.release-in-stall", bool(after_up and after_move) and after_move["value"] == after_up["value"] and after_up["value"] >= 500, seen)
    finally:
        a.stop()


def main():
    runs = {True: [], False: []}
    for i in range(LAUNCHES):
        hold = i % 2 == 0
        runs[hold].append(launch(hold))

    def total(rs):
        return {
            "largest_step": max((s for r in rs for s in r["steps"] if s is not None), default=None),
            "steps": [s for r in rs for s in r["steps"]],
            "changes": spread([c for r in rs for c in r["changes"]]),
            "release_ms": spread([x for r in rs for x in r["releases"]]),
            "delay_ms": [r.get("delay") for r in rs],
            "frame_interval_ms": [r.get("intervals") for r in rs],
            "short_of_the_end": sum(r["lost"] for r in rs),
            "travel": rs[0].get("travel") if rs else None,
        }

    on, off = total(runs[True]), total(runs[False])
    # One motion step, in thousandths of the slider's range.
    step = round(1000 * STEP / max(1, on["travel"] or 200))
    seen = {"hold": on, "without": off, "one_step": step}
    ok = on["largest_step"] is not None and off["largest_step"] is not None and on["largest_step"] <= off["largest_step"] + step
    check("held-drag.no-jump", ok and on["short_of_the_end"] == 0, seen)
    print(f"PASS held-drag.release: the numbers: {json.dumps(seen)}", flush=True)
    release_in_stall()


if __name__ == "__main__":
    main()
    sys.exit(len(failures))
