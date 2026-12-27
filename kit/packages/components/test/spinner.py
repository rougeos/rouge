#!/usr/bin/env python3
"""The library's spinner (T1609), in app/spinner.tsx. Linux, in the headless session.

- `spinner.wait`: a spinner just mounted draws nothing for the first 300 ms, and is drawn whole
  after. Judged by the times of the frames, from the first that draws what was mounted with it: a
  busy machine only makes the wait longer, and the check asks for no less than 250 ms.
- `spinner.immediate`: one with `isImmediate` is drawn whole in that first frame (T1925).
- `spinner.name`: it is a status named "Loading", or what its caller names it, in the inspect tree
  and as assistive technology reads it over AT-SPI.

With a `value` (T1925), the arc read from the window's pixels, in degrees clockwise from twelve:

- `spinner.handover`: a turning arc given a share stays one arc and comes to rest from twelve.
- `spinner.kind`: a status while the total is not known, a progress bar in whole percents after.
- `spinner.share`: nothing at none, a dot at a little, the share at 42 %, a gap still at 99 %, the
  whole ring when done.
- `spinner.travel`: it moves to a new share, forward and never past it.
- `spinner.down`: a share that goes down is set at once.
- `spinner.reduced`: with reduced motion every share is set at once.

    python3 spinner.py

Exit status: the number of failures."""
import math, os, subprocess, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.append(os.path.join(KIT, "tests", "conformance"))
from description import linux_reader, until  # noqa: E402
from verdicts import check, failures  # noqa: E402
import png  # noqa: E402
from kitapp import App, find  # noqa: E402


def run(a):
    a.inspect.idle(5)
    time.sleep(0.2)
    a.inspect.call("lists", record=True)
    time.sleep(0.05)
    a.action("load")
    time.sleep(1.5)
    frames = a.inspect.call("lists", record=False).get("drawn") or []
    ink = lambda f, id="spin": (f["nodes"].get(id) or {}).get("opacity", 0)
    mounted = next((f["at"] for f in frames if "mark" in f["nodes"]), None)
    shown = next((f["at"] for f in frames if ink(f) > 0.02), None)
    waited = None if mounted is None or shown is None else round(shown - mounted)
    check("spinner.wait", waited is not None and waited >= 250 and ink(frames[-1]) > 0.95,
          {"waited ms": waited, "frames": len(frames), "opacity at the end": ink(frames[-1]) if frames else None})

    first = next((f for f in frames if "mark" in f["nodes"]), None)
    at_once = None if first is None else ink(first, "now")
    check("spinner.immediate", at_once is not None and at_once > 0.95, {"opacity in the first frame": at_once})

    tree = a.tree()
    inside = [[(find(tree, id) or {}).get(k) for k in ("role", "label")] for id in ("spin", "named")]
    names = ["Loading", "Getting files"]
    read = linux_reader(a.p.pid)
    seen = [e.name for e in until(read, lambda s: all(any(e.name == n for e in s) for n in names))]
    check("spinner.name", inside == [["status", n] for n in names] and all(n in seen for n in names),
          {"inspect": inside, "read": sorted(set(seen))[:12]})


def shoot(a, folder, name="ring"):
    path = os.path.join(folder, f"{name}.png")
    a.inspect.call("snapshot", path=path)
    return path


def read(path, box):
    """(pieces, start, sweep) of the strong ink on the ring of the spinner at `box`."""
    x, y, w, h = box
    width, _, rows = png.read(path)
    scale = width / 640
    cx, cy, r = (x + w / 2) * scale, (y + h / 2) * scale, 12 * scale
    background = rows[int(y * scale)][int(x * scale)]
    strong = []
    for degree in range(360):
        t = math.radians(degree)
        pixel = rows[int(cy - r * math.cos(t))][int(cx + r * math.sin(t))]
        strong.append(sum(abs(p - q) for p, q in zip(pixel, background)) > 300)
    if all(strong):
        return (1, 0, 360)
    starts = [d for d in range(360) if strong[d] and not strong[d - 1]]
    return (len(starts), starts[0] if starts else 0, sum(strong))


def arc(a, folder):
    return read(shoot(a, folder), find(a.tree(), "share")["bounds"])


def samples(a, folder, seconds):
    """The arc over `seconds`: all the pictures first, so that reading one delays no other."""
    box = find(a.tree(), "share")["bounds"]
    end, taken = time.time() + seconds, []
    while time.time() < end:
        taken.append(shoot(a, folder, f"sample-{len(taken)}"))
        time.sleep(0.05)
    return [read(path, box) for path in taken]


def told(a, to, folder):
    """The arc in the first frame after the share `to` is given."""
    a.action(f"to-{to}")
    a.inspect.present()
    return arc(a, folder)


def shares(a, folder):
    from_twelve = lambda s: s[0] == 1 and (s[1] >= 345 or s[1] <= 5)
    a.action("show")
    time.sleep(1.0)
    node = find(a.tree(), "share")
    unknown = [node.get("role"), node.get("value")]

    a.action("to-42")
    taken = samples(a, folder, 2.5)
    check("spinner.handover", all(s[0] == 1 for s in taken) and from_twelve(taken[-1]) and 140 <= taken[-1][2] <= 168,
          {"samples": len(taken), "pieces": sorted({s[0] for s in taken}), "at rest": taken[-1]})
    node = find(a.tree(), "share")
    known = [node.get("role"), node.get("value")]
    check("spinner.kind", unknown == ["status", None] and known == ["progressbar", "42"], {"unknown": unknown, "known": known})

    at = {42: taken[-1]}
    for to in (99, 100, 0, 0.4):
        a.action(f"to-{to}")
        time.sleep(2.6)
        at[to] = arc(a, folder)
    check("spinner.share", at[0][2] == 0 and 3 <= at[0.4][2] <= 30 and from_twelve(at[42]) and 140 <= at[42][2] <= 168
          and from_twelve(at[99]) and 325 <= at[99][2] <= 355 and at[100][2] == 360, {str(k): v for k, v in at.items()})

    a.action("to-25")
    time.sleep(2.6)
    start = arc(a, folder)[2]
    a.action("to-75")
    moved = [s[2] for s in samples(a, folder, 3.0)]
    final = moved[-1]
    check("spinner.travel", 260 <= final <= 280 and all(b >= c - 3 for c, b in zip(moved, moved[1:]))
          and max(moved) <= final + 3 and any(start + 10 < m < final - 10 for m in moved),
          {"from": start, "samples": moved[:: max(1, len(moved) // 12)], "at rest": final})

    down = told(a, 10, folder)[2]
    check("spinner.down", 35 <= down <= 60, {"degrees in the first frame": down})

    a.inspect.call("reduced_motion", on=True)
    time.sleep(2.6)
    reduced = told(a, 75, folder)[2]
    check("spinner.reduced", 260 <= reduced <= 280, {"degrees in the first frame": reduced})
    a.inspect.call("reduced_motion", on=False)


def main():
    subprocess.run([os.path.join(KIT, "tests", "lib", "session.sh"), "assistive", "on"], check=True, capture_output=True, timeout=10)
    try:
        a = App(bundle=os.path.join(HERE, "app", "dist", "spinner.mjs"), size="640x480", painter="cpu",
                env={"KIT_WATCH_DRAWN": "mark,spin,now"})
        try:
            a.wait_first_frame()
            a.wait_sockets()
            run(a)
        finally:
            a.stop()
        a = App(bundle=os.path.join(HERE, "app", "dist", "spinner.mjs"), tab="share", size="640x480", painter="cpu", n=1)
        try:
            a.wait_first_frame()
            a.wait_sockets()
            with tempfile.TemporaryDirectory(dir=os.path.join(HERE, "app", "dist")) as folder:
                shares(a, folder)
        finally:
            a.stop()
    finally:
        subprocess.run([os.path.join(KIT, "tests", "lib", "session.sh"), "assistive", "off"], check=False, capture_output=True, timeout=10)
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
