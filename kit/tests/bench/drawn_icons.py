#!/usr/bin/env python3
"""What icons drawn in colors cost beside signs in one ink (T2386), in test/app/drawnIcons.tsx.

- `scroll`: two tables of 10,000 rows, one with six signs and one with six drawings, glided in turn
  (truncate_fade.py's `compare`): the frames drawn and the processor's time a frame.
- `open`: a grid of 24 items at 96 pt, of six kinds, that opens where nothing was. Its pictures stay from
  the round before (src/useDrawnIcons.ts), so what drawing them takes is not in it (docs/images.md has
  that): the milliseconds from the press to the frame with the first tiles, and to the one with
  every icon. The middle and the slowest of ROUNDS, signs and drawings in turn.

Linux, in the headless session, at the session's scale (run it at 1 and at 2).

    python3 tests/bench/drawn_icons.py [--rounds 12] [--painter cpu|shipped]"""
import argparse, json, os, sys, time

KIT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from kitapp import App  # noqa: E402
from reading import out  # noqa: E402
from truncate_fade import compare  # noqa: E402

BUNDLE = os.path.join(KIT, "packages", "components", "test", "app", "dist", "drawnIcons.mjs")
ICONS = ("signs", "drawings")


def opening(rounds, painter):
    a = App(bundle=BUNDLE, size="900x760", painter=painter, env={"DRAWN_ICONS": "open"})
    times = {k: {"first_tiles": [], "every_icon": []} for k in ICONS}
    try:
        a.wait_first_frame()
        a.wait_sockets()
        a.inspect.idle(5)
        # The first opening of each compiles what the others run: it is not counted.
        for r in range(rounds + 1):
            for icons in ICONS if r % 2 else ICONS[::-1]:
                a.inspect.act(f"do-{icons}")
                time.sleep(1.0)
                a.inspect.idle(5)
                frames = json.loads(out(a, "frames") or "[]")
                tiles = max((f[1] for f in frames if len(f) == 3), default=0)
                first = next((f[0] for f in frames if len(f) == 3 and f[1] > 0), None)
                every = next((f[0] for f in frames if len(f) == 3 and tiles and f[1] == f[2] == tiles), None)
                if first is None or every is None:
                    raise RuntimeError(f"{icons}: the grid was not seen to open: {frames}")
                if r:
                    times[icons]["first_tiles"].append(first)
                    times[icons]["every_icon"].append(every)
                a.inspect.act("do-close")
                time.sleep(0.3)
    finally:
        a.stop()
    return {k: {name: {"middle": round(sorted(v)[len(v) // 2], 1), "slowest": round(max(v), 1)} for name, v in t.items()} for k, t in times.items()}


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--rounds", type=int, default=12)
    ap.add_argument("--painter", default="cpu")
    args = ap.parse_args()
    print(json.dumps({"scroll": compare(BUNDLE, {f"di-{k}-list": k for k in ICONS}, args.rounds, args.painter, {"DRAWN_ICONS": "scroll"}),
                      "open": opening(args.rounds, args.painter)}, indent=1))


if __name__ == "__main__":
    main()
