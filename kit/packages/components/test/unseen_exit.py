#!/usr/bin/env python3
"""What was not seen before it was removed (T442), read from every frame that test/app/unseenExit.tsx
draws (the inspect request `lists`, KIT_WATCH_DRAWN).

An element that leaves is let go at once when the last frame drew nothing of it: nobody would see it
go. An animated number's new digit has no ink for the first third of its way. When the screen stands
still for over about 100 ms there, the next digit comes in the first frame after it, where the motion
is caught up and the digit nearly whole; let go by the frame before, it left its place blank.

- `unseen-exit.stood-still`: a number changed twice, 60 ms apart, with the drawing thread held for
  150 ms after the fourth frame of the first roll (KIT_TEST_STAND_STILL, rows.rs), before that digit
  has ink. The last place has ink in every frame (0.2 or more in all), and the digit is drawn leaving.
  Three times. When the hold did not come before the digit's ink, a repetition is not judged.
- `unseen-exit.seen`: a plain element removed is drawn leaving, for its second. Without this the
  checks below could not tell a removal at once from a page that has no exits.
- `unseen-exit.clear`, `.inside`, `.early`: one with no opacity of its own, one in a box with none,
  and one removed 30 ms into an entrance that has no ink yet are let go at once: at most one frame
  shows them leaving, where the exit would take a second. The first two fail as soon as the
  renderer's rule lets them stay. The third is held by two rules, and fails only without both: the
  scene also ends an exit whose own look is under one visible step.
- `unseen-exit.rest` (T2506): a plain one is drawn leaving, and is gone once the page comes to rest
  (`atRest`, with nothing changed by it) 100 ms later, where its exit takes a second."""
import json, os, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from kitapp import App  # noqa: E402

REPEATS = 3
STOOD_STILL_MS = 120
INK = 0.2

failures = 0


def check(name, ok, seen):
    global failures
    failures += not ok
    print(("PASS " if ok else "FAIL ") + f"unseen-exit.{name}" + ("" if ok else f": {json.dumps(seen)[:1500]}"), flush=True)


def app(env):
    a = App(bundle=os.path.join(HERE, "app", "dist", "unseenExit.mjs"), size="640x420", env={"KIT_WATCH_DRAWN": "ue-number-0-*,ue-seen-*,ue-clear-*,ue-inside-*,ue-early-*,ue-rest-*", **env})
    a.wait_first_frame()
    a.wait_sockets()
    a.inspect.idle(5)
    time.sleep(0.3)
    return a


def play(a, button, seconds):
    """Every frame drawn from the press on: [[ms, {element: [ink, is leaving]}]]."""
    a.inspect.call("lists", record=True)
    a.inspect.present()
    a.inspect.act(button, "press")
    time.sleep(seconds)
    a.inspect.idle(5)
    drawn = (a.inspect.call("lists", record=False) or {}).get("drawn") or []
    return [[round(f["at"] - drawn[0]["at"], 1), {k: [round(v["opacity"], 3), bool(v["exiting"])] for k, v in f["nodes"].items()}] for f in drawn]


def stood_still():
    a = app({"KIT_TEST_STAND_STILL": "4,150"})
    judged, bad = 0, []
    try:
        for rep in range(REPEATS):
            frames = play(a, "ue-twice", 1.0)
            at = next((i for i in range(1, len(frames)) if frames[i][0] - frames[i - 1][0] >= STOOD_STILL_MS), None)
            before = frames[at - 1][1] if at else {}
            coming = [k for k, (ink, leaving) in before.items() if not leaving]
            if len(coming) != 1 or before[coming[0]][0] >= 0.002:
                print(f"MEASURE unseen-exit.stood-still: repetition {rep + 1} not judged, before the hold {json.dumps(before)}", flush=True)
                continue
            judged += 1
            blank = [f for f in frames if sum(ink for ink, _ in f[1].values()) < INK]
            left = [f[1][coming[0]][0] for f in frames if f[1].get(coming[0], [0, False])[1]]
            print(f"MEASURE unseen-exit.stood-still: repetition {rep + 1}, held {frames[at][0] - frames[at - 1][0]:.0f} ms, frames with a blank place {len(blank)}, the digit drawn leaving in {len(left)}, from {max(left, default=0)} of its ink", flush=True)
            if blank or not left:
                bad.append({"repetition": rep + 1, "frames around the hold": frames[at - 1:at + 8]})
    finally:
        a.stop()
    if judged:
        check("stood-still", not bad, bad)
    else:
        print("UNJUDGED unseen-exit.stood-still: in no repetition was the thread held before the new digit had ink", flush=True)


def removed():
    a = app({})
    try:
        for look in ("seen", "clear", "inside", "early", "rest"):
            if look == "early":
                frames = play(a, "ue-early", 0.7)
            else:
                a.inspect.act(f"ue-swap-{look}", "press")
                time.sleep(0.5)
                a.inspect.idle(5)
                frames = play(a, "ue-rest" if look == "rest" else f"ue-swap-{look}", 0.7)
            name = f"ue-{look}-0"
            there = [f for f in frames if name in f[1]]
            leaving = [f for f in there if f[1][name][1]]
            seen = {"frames": len(frames), "with it": len(there), "leaving": len(leaving), "first of them": leaving[:4], "last before": [f for f in there if not f[1][name][1]][-2:]}
            print(f"MEASURE unseen-exit.{look}: {json.dumps(seen)}", flush=True)
            if look == "rest":
                # (A frame of a slow painter may come late, and the 100 ms run on the app's own clock.)
                seen["ms from its first to its last"] = took = leaving[-1][0] - leaving[0][0] if leaving else None
                check(look, took is not None and took < 400 and name not in frames[-1][1], seen)
                continue
            check(look, bool(there) and (len(leaving) > 10 if look == "seen" else len(leaving) <= 1), seen)
    finally:
        a.stop()


stood_still()
removed()
sys.exit(1 if failures else 0)
