#!/usr/bin/env python3
"""Two presses back to back, the first enabling the control the second lands on (T440, T444;
test/app/backToBack.tsx). Run in the session of packages/components/test/behaviour.sh, part
`back-to-back`.

The renderer hands a press to the app and draws the app's answer when it comes; until then its
tree is the one from before, where the second control is still disabled.

- By the inspect interface (`act`), as the checks drive the apps: the second act must land, the
  app answering at once and after 150 ms of work. An act waits for the app's answer to what came
  before it (crates/backend-rune/src/inspect.rs); before T440 it was refused ("target declined
  action").
- With real input, pointer and keyboard: a second click or a Tab that comes before the app's
  answer must land too. Before T444 it was judged against the old tree and lost
  (`pointer-burst`, `pointer-slow-app`, `keys-slow-app`); now it waits in the renderer until the
  app has answered (docs/threads.md, "Input in order"). The control (the second control already
  enabled) must pass.
  After real input the check waits for the answer itself, ANSWER_S at most, and says how long the
  slowest took (`slowest_ms`). An app asked whether it is idle knows nothing of a click still on
  its way to it: read 0.1 s after that, 18 of 1,500 second clicks were taken for lost, and each was
  chosen 7 to 40 ms later (T627).
"""
import os, subprocess, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.insert(0, HERE)
from kitapp import App, InspectError, centre, send_input  # noqa: E402
from checks import check, failures  # noqa: E402
from reading import focused, node  # noqa: E402

N = 15
ANSWER_S = 3.0
def main():
    a = App(bundle=os.path.join(HERE, "app", "dist", "backToBack.mjs"), size="600x300")
    try:
        a.wait_first_frame()
        a.wait_sockets()
        # The order of the presses is judged and not the segmented control's motion, whose end each
        # `settle` would wait for (43 s became 133 with it, T1893; 84 with the short fade that less
        # motion leaves, T1394).
        a.inspect.call("reduced_motion", on=True)
        a.inspect.idle(5)
        time.sleep(0.3)
        states = lambda id: node(a, id).get("states") or []

        def settle():
            a.inspect.idle(5)
            time.sleep(0.1)

        def until(pred, s=3.0):
            end = time.time() + s
            while not pred() and time.time() < end:
                time.sleep(0.02)

        def set_answer(mode):
            a.action(f"b2b-answer-{mode}")
            until(lambda: "checked" in states(f"b2b-answer-{mode}"))
            settle()

        def corner(c):
            a.action(f"b2b-corner-{c}")
            until(lambda: "checked" in states(f"b2b-corner-{c}"))
            settle()

        def next_bar(i):
            now = next((v for v in "abc" if "checked" in states(f"b2b-bar-{v}")), None)
            return next(v for v in "abc"[i % 3:] + "abc" if v != now)

        # By the inspect interface: the corner, then at once the bar.
        for mode, n in (("fast", 2 * N), ("slow", N)):
            set_answer(mode)
            refused = missed = 0
            errors = set()
            for i in range(n):
                corner("square")
                want = next_bar(i)
                a.action("b2b-corner-round")
                try:
                    a.action(f"b2b-bar-{want}")
                except InspectError as e:
                    refused += 1
                    errors.add(str(e)[:200])
                    continue
                settle()
                if "checked" not in states(f"b2b-bar-{want}"):
                    missed += 1
            check(f"back-to-back.act-{mode}", refused == 0 and missed == 0, {"tries": n, "refused": refused, "not_chosen": missed, "errors": sorted(errors)})

        # Real pointer clicks: the first click's lines written to the virtual pointer, then the
        # second's, in the same write (`gap` 0) or `gap` seconds later.
        round_at = centre(a, "b2b-corner-round")
        bars = {v: centre(a, f"b2b-bar-{v}") for v in "abc"}

        def send(text):
            send_input(text)

        def answered(pred):
            """The answer to the input just sent, in ms, if it comes within ANSWER_S."""
            at = time.time()
            until(pred, ANSWER_S)
            return round((time.time() - at) * 1000)

        def clicks(gap, start):
            lost = first_lost = slowest = 0
            for i in range(N):
                corner(start)
                want = next_bar(i)
                one = f"move {int(round_at[0])} {int(round_at[1])}\nclick\n"
                two = f"move {int(bars[want][0])} {int(bars[want][1])}\nclick\n"
                if gap:
                    send(one)
                    time.sleep(gap)
                    send(two)
                else:
                    send(one + two)
                slowest = max(slowest, answered(lambda: "checked" in states("b2b-corner-round") and "checked" in states(f"b2b-bar-{want}")))
                settle()
                if "checked" not in states("b2b-corner-round"):
                    first_lost += 1
                elif "checked" not in states(f"b2b-bar-{want}"):
                    lost += 1
            return {"tries": N, "gap_s": gap, "second_lost": lost, "first_lost": first_lost, "slowest_ms": slowest}

        set_answer("fast")
        # The control: the bar already enabled (the corner rounder first), the same burst.
        seen = clicks(0, "rounder")
        check("back-to-back.pointer-control", seen["second_lost"] == 0 and seen["first_lost"] == 0, seen)
        seen = clicks(0, "square")
        check("back-to-back.pointer-first-click", seen["first_lost"] == 0, seen)
        check("back-to-back.pointer-burst", seen["second_lost"] == 0, seen)
        set_answer("slow")
        # A person's pace against an app that takes 150 ms to answer.
        seen = clicks(0.05, "square")
        check("back-to-back.pointer-first-click-slow", seen["first_lost"] == 0, seen)
        check("back-to-back.pointer-slow-app", seen["second_lost"] == 0, seen)

        # The keyboard, the app still taking 150 ms: Space on the focused Round segment, then Tab
        # in the same burst, as a person types ahead. Tab goes to the bar, which the Space has just
        # enabled, or past it to the answer control. (With the app answering at once, this small
        # app answers before the Tab arrives; the screen corners prototype, which draws its whole
        # desktop again, did not, 16 times of 20.)
        skipped = elsewhere = slowest = 0
        where = []
        for _ in range(N):
            corner("square")
            a.action("b2b-corner-round", "focus")
            settle()
            subprocess.run(["wtype", "-k", "space", "-k", "Tab"], check=True, timeout=10)
            slowest = max(slowest, answered(lambda: any(str(x).startswith(("b2b-bar-", "b2b-answer-")) for x in focused(a))))
            settle()
            f = [str(x) for x in focused(a) if x]
            if not any(x.startswith("b2b-bar-") for x in f):
                if any(x.startswith("b2b-answer-") for x in f):
                    skipped += 1
                else:
                    elsewhere += 1
                    if len(where) < 3:
                        where.append(f)
        seen = {"tries": N, "tab_skipped_the_bar": skipped, "focus_elsewhere": elsewhere, "elsewhere": where, "slowest_ms": slowest}
        check("back-to-back.keys-focus", elsewhere == 0, seen)
        check("back-to-back.keys-slow-app", skipped == 0, seen)
        set_answer("fast")
    finally:
        a.stop()
    print(f"{len(failures)} failures", flush=True)
    sys.exit(len(failures))


if __name__ == "__main__":
    main()
