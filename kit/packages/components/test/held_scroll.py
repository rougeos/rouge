#!/usr/bin/env python3
"""A click held behind a slow answer, then a flick at once (T444; test/app/heldScroll.tsx). Run in
the session of packages/components/test/behaviour.sh, part `held-scroll`.

The renderer's hold lets the pointer's movement pass held keys, but not a held click: a click fed
after the list scrolled would land on what is there then, another row. A held scroll keeps the
times it was made at, so its glide is the same as an unheld one's.

Each trial, in one launch with the hold on, alternating:

- `alone`: a flick on the list (a two-finger touchpad swipe of the session's virtual pointer,
  then the fingers lift, each event stamped with the compositor's clock at exactly MOVE_MS
  apart, so that every flick has the same speed whenever it is read: `flick` in
  tests/tools/vinput), with nothing held. Not `swipe`, which stamps its events with vinput's own
  clock: the renderer reads that as no time and uses the moment each event arrived, so a swipe's
  speed varies with how late its events are read (8 ms apart became 8 to 12 on a loaded
  machine), and every other part's numbers are made with it;
- `held`: a click on the stall box (150 ms of the app's work), then at once a click on a row and
  the same flick, all in one write: the row's click is held until the app answers the stall,
  and the flick waits behind it.

- `held-scroll.row`: in every `held` trial the row pressed is the one that was under the pointer
  when the click was made, before the flick moved the list.
- `held-scroll.glides`: an `alone` flick glides (goes more than GLIDES times its stroke), so that
  the comparison is between glides.
- `held-scroll.numbers`: every trial's travel and row, not judged.
- `held-scroll.travel`: each `held` flick's travel, stroke and glide, is within TOLERANCE of the
  `alone` flicks' median (the flick check's tolerance, test/flick.py).
"""
import json, os, statistics, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.insert(0, HERE)
from kitapp import SESSION, App, find, window_rect  # noqa: E402
from behaviour import check, failures  # noqa: E402

TRIALS = 6
ROW_PT = 40
# The swipe: MOVES moves of DY points, MOVE_MS apart, then the fingers lift.
DY, MOVES, MOVE_MS = 40, 6, 8
TOLERANCE = 0.10
GLIDES = 1.5


def send(text):
    with open(os.path.join(SESSION, "vinput"), "w") as f:
        f.write(text)


def top(a):
    n = find(a.tree(), "hs-content")
    return n["bounds"][1] if n and n.get("bounds") else None


def pressed(a):
    label = (find(a.tree(), "hs-pressed") or {}).get("label") or ""
    return int(label[len("hs-pressed="):]) if label.startswith("hs-pressed=") else None


def settle(a):
    a.inspect.idle(8)
    time.sleep(0.3)
    a.inspect.idle(8)


def main():
    a = App(bundle=os.path.join(HERE, "app", "dist", "heldScroll.mjs"), size="500x600", env={"KIT_HOLD_TRACE": "1"})
    alone, held, rows = [], [], []
    try:
        a.wait_first_frame()
        a.wait_sockets()
        a.inspect.idle(5)
        time.sleep(0.3)
        o = window_rect(a.p.pid)
        s = find(a.tree(), "hs-stall")["bounds"]
        lst = find(a.tree(), "hs-scroll")["bounds"]
        sx, sy = int(o["x"] + s[0] + s[2] / 2), int(o["y"] + s[1] + s[3] / 2)
        # A point in the list's upper third, a row's middle away from a row's edge.
        wy = lst[1] + lst[3] / 3
        px, py = int(o["x"] + lst[0] + lst[2] / 2), int(o["y"] + wy)
        swipe = f"flick {DY} {MOVES} {MOVE_MS}\n"
        for i in range(2 * TRIALS):
            send(f"move {px} {py}\n")
            time.sleep(0.3)
            settle(a)
            before = top(a)
            if i % 2 == 0:
                send(swipe)
                settle(a)
                alone.append(None if before is None or top(a) is None else before - top(a))
                continue
            # The row under the point now, from the content's top (window points).
            under = int((py - o["y"] - before) // ROW_PT)
            send(f"move {sx} {sy}\nclick\nmove {px} {py}\nclick\n" + swipe)
            settle(a)
            after = top(a)
            held.append(None if after is None else before - after)
            rows.append({"under": under, "pressed": pressed(a)})
    finally:
        a.stop()
    stroke = DY * MOVES
    ref = statistics.median(x for x in alone if x is not None) if any(x is not None for x in alone) else None
    seen = {"stroke": stroke, "alone": [x and round(x, 1) for x in alone], "held": [x and round(x, 1) for x in held],
            "alone_median": ref and round(ref, 1), "rows": rows}
    print(f"PASS held-scroll.numbers: {json.dumps(seen)}", flush=True)
    check("held-scroll.row", all(r["under"] == r["pressed"] for r in rows), seen)
    check("held-scroll.glides", ref is not None and ref > GLIDES * stroke, seen)
    check("held-scroll.travel", ref is not None and all(x is not None and abs(x / ref - 1) <= TOLERANCE for x in held), seen)
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
