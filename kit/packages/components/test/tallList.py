#!/usr/bin/env python3
"""A React list in a tall window waits for no row in a flick (T1576; lists.md).

The app (test/app/tallList.tsx) has one VirtualList of 5,000 rows with 60, 80 and 100 rows in view.
At each, from the middle of the list, it is flicked down and then up by finger movements with their
own times (vinput `flick`), at two speeds, and the lists probe counts the frames' waits for rows.

- No waits may be counted, and no presented frame may show an empty row slot.
- No row key is asked for: a scroll that changes no data leaves them as they are (T1581).
- The list comes to rest: a flick renders no more rows than it travels past plus two windows. A list
  whose answers drop each other's rows renders without end (by count, not by a time running out).

Also printed: the rows rendered and mounted by each flick, its commits and the most new rows in one. Linux, in the shard's session:

    python3 packages/components/test/tallList.py
"""
import os, re, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from checks import check, failures  # noqa: E402
from kitapp import App, InspectError, centre, pointer  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "tallList.mjs")
IN_VIEW = (60, 80, 100)
# (name, points a movement, movements), 8 ms apart.
SPEEDS = (("gentle", 12, 10), ("hard", 60, 8))
COUNT = 5000
HEIGHT = 600


def rest(a):
    try:
        a.inspect.idle(5)
        return True
    except InspectError:
        return False


def flick(a, dy, n):
    """One flick's record: the probe's, and the rows the app says it rendered."""
    at = os.path.getsize(a.err_path)
    keys = a.inspect.call("lists")["lists"][0]["keys"]
    a.inspect.call("lists", record=True)
    pointer("flick", dy, n, 8)
    time.sleep(3.0)
    is_at_rest = rest(a)
    r = a.inspect.call("lists", record=False)
    keys = a.inspect.call("lists")["lists"][0]["keys"] - keys
    with open(a.err_path) as f:
        f.seek(at)
        said = [(int(x), int(y)) for x, y in re.findall(r"tall-rows rendered=(\d+) mounted=(\d+)", f.read())]
    offsets = [x["offset"] for fr in r["frames"] for x in fr["lists"]]
    return {
        "at_rest": is_at_rest,
        "keys": keys,
        "waits": len(r["waits"]),
        "waited_ms": round(sum(w["ms"] for w in r["waits"]), 1),
        "asked": [w["last"] - w["first"] for w in r["waits"]][:6],
        "empty_frames": sum(1 for fr in r["frames"] if any(x["empty"] for x in fr["lists"])),
        "frames": len(r["frames"]),
        "travel": round(offsets[-1] - offsets[0]) if offsets else 0,
        "commits": len(said),
        "rendered": sum(x for x, _ in said),
        "mounted": sum(y for _, y in said),
        "most_new": max((y for _, y in said), default=0),
    }


def main():
    if not os.path.exists(BUNDLE):
        check("tall-list.app", False, f"no bundle at {os.path.relpath(BUNDLE, KIT)} (its part builds it)")
        return len(failures)
    for in_view in IN_VIEW:
        a = App(bundle=BUNDLE, size=f"600x{HEIGHT}", n=0, painter="cpu", cwd=KIT, env={"TALL_ROWS": str(in_view)})
        try:
            a.wait_first_frame(30)
            a.wait_sockets()
            a.inspect.idle(5)
            x, y = centre(a, "tall-list")
            pointer("move", int(x), int(y))
            # The first frame asked for every row's: the count below is not of nothing.
            asked = a.inspect.call("lists")["lists"][0]["keys"]
            check(f"tall-list.{in_view}.keys-counted", asked >= COUNT, {"asked": asked})
            for name, dy, n in SPEEDS:
                a.inspect.call("scroll", id="tall-list", y=HEIGHT / in_view * COUNT / 2)
                time.sleep(1.0)
                rest(a)
                for way, sign in (("down", 1), ("up", -1)):
                    got = flick(a, sign * dy, n)
                    # The flick reached the list and went the way meant.
                    moved = got["travel"] * sign > HEIGHT / 4
                    check(f"tall-list.{in_view}.{name}.{way}", moved and got["waits"] == 0 and got["empty_frames"] == 0, got)
                    check(f"tall-list.{in_view}.{name}.{way}.keys", got["keys"] == 0, {"asked": got["keys"]})
                    most = abs(got["travel"]) / (HEIGHT / in_view) + 2 * max(200, 5 * (in_view + 1))
                    check(f"tall-list.{in_view}.{name}.{way}.rests", got["at_rest"] and got["rendered"] <= most,
                          {"rendered": got["rendered"], "at-most": round(most), "at_rest": got["at_rest"]})
        finally:
            a.stop()
    print(f"{len(failures)} failures", flush=True)
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
