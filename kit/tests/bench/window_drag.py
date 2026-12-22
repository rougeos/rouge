#!/usr/bin/env python3
"""How far a dragged window's frames trail the pointer (T115): the Materials desktop example
(apps/prototypes/test/app/materials.tsx, the app on its worker as always), its Files window dragged
by its title bar with real pointer input, one move of `--step` px every 1/60 s for `--seconds`,
there and back. Each drawn frame's window place says which move it shows; the delay is from when
that move was sent to the session's virtual pointer to when the frame showing it was drawn (the
frame's end in the backend, before the compositor shows it). Reported in ms and in frames of
60 Hz, median, 95th percentile and worst, one JSON line. Runs inside a headless session
(tests/lib/session.sh), with the test apps built (apps/prototypes/test/behaviour.sh --build-only).

    tests/bench/window_drag.py [--seconds 3] [--step 2] [--answer-ms 0] [--plain] [--chrome a] [--dark]

`--dark` draws the desktop in the dark appearance (the windows' dark shadows, T127). `--chrome`
names the windows' material (desktop.ts's choices: today, a, b, c, ...; T061's frost round).
"""
import argparse, json, os, statistics, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from kitapp import App, SESSION, bar_grab, find, pointer, window_rect, loadavg  # noqa: E402

FRAME = 1000 / 60


def raw(*cmd):
    with open(os.path.join(SESSION, "vinput"), "w") as f:
        f.write(" ".join(str(c) for c in cmd) + "\n")


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--seconds", type=float, default=3)
    ap.add_argument("--step", type=int, default=2)
    ap.add_argument("--answer-ms", type=int, default=0, help="the app holds each move this long (test-slow gives 40)")
    ap.add_argument("--plain", action="store_true", help="the windows' opaque chrome, no material (a baseline)")
    ap.add_argument("--through-app", action="store_true", help="the windows do not follow the pointer (no `follow`): they move through the app only, as before T135")
    ap.add_argument("--dark", action="store_true", help="the dark appearance")
    ap.add_argument("--chrome", default="a", help="the windows' material: desktop.ts's choices (today, a, b, c, ...)")
    args = ap.parse_args()
    a = App(bundle=os.path.join(KIT, "apps", "prototypes", "test", "app", "dist", "materials.mjs"), size="1200x760",
            env={"KIT_WATCH_DRAWN": "mat-desk-files", "MAT_PLAIN_CHROME": "1" if args.plain else "0", "MAT_CHROME": args.chrome,
                 "MAT_FOLLOW": "0" if args.through_app else "1"})
    try:
        a.wait_first_frame()
        a.wait_sockets()
        a.inspect.idle(5)
        time.sleep(0.5)
        if args.dark:
            a.inspect.call("appearance", dark=True)
            a.inspect.idle(5)
            time.sleep(0.3)
        if args.answer_ms:
            a.action("test-slow")
            a.inspect.idle(5)
        tree = a.tree()
        b = find(tree, "mat-desk-files")["bounds"]
        # Pressed on the title bar where nothing of the bar's own is (kitapp.bar_grab), and Messages,
        # in front where it starts, is not.
        grab = bar_grab(tree, "mat-desk-files", avoid=[find(tree, "mat-desk-messages")["bounds"]])
        if grab is None:
            sys.exit("window_drag: no free stretch on the Files window's title bar to press")
        o = window_rect(a.p.pid)
        x, y = int(o["x"] + grab[0]), int(o["y"] + grab[1])
        x0 = b[0]
        pointer("move", x, y)
        raw("down")
        time.sleep(0.2)
        a.inspect.call("lists", record=True)
        n = int(args.seconds * 60)
        half = n // 2
        sent = []  # (time ms, travel px) per move, in order
        t0 = time.time()
        for i in range(1, n + 1):
            travel = args.step * (i if i <= half else 2 * half - i)
            due = t0 + i / 60
            while time.time() < due:
                time.sleep(0.0005)
            raw("move", x + travel, y)
            sent.append((time.time() * 1000, travel))
        time.sleep(0.3)
        rec = a.inspect.call("lists", record=False)
        raw("up")
        delays = []
        last_i = 0
        for f in rec.get("drawn", []):
            r = f["nodes"].get("mat-desk-files", {}).get("rect")
            if not r:
                continue
            travel = round(r[0] - x0)
            # The latest move, from the last one matched on, whose travel the frame shows.
            for i in range(last_i, len(sent)):
                if sent[i][1] == travel and sent[i][0] <= f["at"]:
                    last_i = i
            if sent[last_i][1] == travel and sent[last_i][0] <= f["at"]:
                delays.append(f["at"] - sent[last_i][0])
        if not delays:
            # No drawn frame showed the window at a place a move put it: the press missed the
            # title bar's drag region, or the window did not move. Zeros would read as a result.
            sys.exit(f"window_drag: no frame showed the Files window moved ({len(rec.get('drawn', []))} frames recorded, "
                     f"pressed at {round(grab[0])},{round(grab[1])} in the window); the bench measured nothing")
        delays.sort()
        q = lambda p: delays[min(len(delays) - 1, int(round(p * (len(delays) - 1))))] if delays else None
        work = lambda k: sorted(f[k] for f in rec.get("frames", []) if f.get(k) is not None)
        med = lambda xs: round(statistics.median(xs), 2) if xs else None
        out = {"moves": len(sent), "frames": len(delays), "answer_ms": args.answer_ms, "plain": args.plain, "chrome": args.chrome, "follow": not args.through_app, "dark": args.dark, "load": loadavg(),
               "update_ms": med(work("update")), "encode_ms": med(work("encode")),
               "delay_ms": {"median": round(statistics.median(delays), 1) if delays else None, "p95": round(q(0.95), 1) if delays else None, "worst": round(delays[-1], 1) if delays else None},
               "frames_behind": {"median": round(statistics.median(delays) / FRAME, 2) if delays else None, "p95": round(q(0.95) / FRAME, 2) if delays else None, "worst": round(delays[-1] / FRAME, 2) if delays else None}}
        # What the window recorded itself of the same gesture (the `drags` request,
        # docs/protocol.md, "Drag delay"), to compare with the measure above, made from outside.
        time.sleep(0.3)
        try:
            d = a.inspect.call("drags")
        except Exception:  # a window from before the record (T135)
            d = {}
        g = d.get("last") or {}
        out["recorded"] = {"clock": d.get("clock"), "inputs": g.get("inputs"), "shown": g.get("shown"), "merged": g.get("merged"),
                           "delay_ms": g.get("delay"), "display_time": g.get("displayTime"),
                           "stages_median_ms": {k: v and v["median"] for k, v in (g.get("stages") or {}).items()},
                           "frame_interval_ms": (d.get("frames") or {}).get("interval"), "hz": (d.get("frames") or {}).get("hz"),
                           # Each held frame's own parts on the interface thread (median ms).
                           "frame_parts_median_ms": {k: ((d.get("frames") or {}).get(k) or {}).get("median") for k in ("busy", "idle", "update", "encode", "present", "gpu")},
                           "slowest_frames": (d.get("frames") or {}).get("slowest")}
        print(json.dumps(out), flush=True)
    finally:
        a.stop()


if __name__ == "__main__":
    main()
