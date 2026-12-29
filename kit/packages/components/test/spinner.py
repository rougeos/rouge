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
- `spinner.back`: told the total is not known again, the same arc turns again, and takes a share
  again; it is one arc in every picture and its start never jumps.
- `spinner.midway`: the same while the arc is still on its way to twelve.
- `spinner.zero`: a share of none that stays is the faint ring alone, and a progress bar at 0.
- `spinner.reader`: over AT-SPI, busy without a number, then with the number, then without again.

    python3 spinner.py

Exit status: the number of failures."""
import math, os, re, subprocess, sys, tempfile, time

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
    """(pieces, start, sweep) of the strong ink on the ring of the spinner at `box`. Each degree's ink is
    taken between the four pixels around its point. The one pixel under it lies a step further out at 90
    and at 180 degrees than at the degrees beside them, so that where the arc ended there, a whole one
    read as two (T2466)."""
    x, y, w, h = box
    width, _, rows = png.read(path)
    scale = width / 640
    cx, cy, r = (x + w / 2) * scale, (y + h / 2) * scale, 12 * scale
    background = rows[int(y * scale)][int(x * scale)]
    ink = lambda column, row: sum(abs(p - q) for p, q in zip(rows[row][column], background))
    strong = []
    for degree in range(360):
        t = math.radians(degree)
        # From the middle of the first pixel.
        across, down = cx + r * math.sin(t) - 0.5, cy - r * math.cos(t) - 0.5
        left, top = int(across), int(down)
        right, low = across - left, down - top
        strong.append((ink(left, top) * (1 - right) + ink(left + 1, top) * right) * (1 - low)
                      + (ink(left, top + 1) * (1 - right) + ink(left + 1, top + 1) * right) * low > 300)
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
        time.sleep(0.2)
    return [read(path, box) for path in taken]


def told(a, to, folder):
    """The arc in the first frame after the share `to` is given."""
    a.action(f"to-{to}")
    a.inspect.present()
    return arc(a, folder)


def shots(a, folder, name, seconds, taken):
    """Pictures over `seconds`, each with its time, added to `taken`; they are read later."""
    end = time.time() + seconds
    while time.time() < end:
        before = time.time()
        path = shoot(a, folder, f"{name}-{len(taken)}")
        taken.append(((before + time.time()) / 2, path))
        time.sleep(0.1)


def pressed(a, folder, name, taken, to, seconds):
    a.action(f"to-{to}")
    shots(a, folder, name, seconds, taken)


def jumps(read_back):
    """The steps where the arc's start is not where its turn would have it: a turn every 0.96 s,
    or at rest at twelve."""
    off = lambda a, b: abs((a - b + 180) % 360 - 180)
    out = []
    for (t, (_, start, _)), (u, (_, after, _)) in zip(read_back, read_back[1:]):
        turned = (u - t) * 360 / 0.96
        arrived = off(after, 356) <= 6 and (356 - start) % 360 <= turned + 90
        if off((after - start) % 360, turned % 360) > 90 and not arrived:
            out.append((start, after, round(u - t, 2)))
    return out


def back(a, folder):
    box = find(a.tree(), "share")["bounds"]
    node = lambda: find(a.tree(), "share")
    seen = lambda taken: [(t, read(path, box)) for t, path in taken]

    # At rest on a share, then not known, then a share.
    a.action("to-75")
    time.sleep(2.6)
    first = []
    shots(a, folder, "back", 0.3, first)
    turned = time.time()
    pressed(a, folder, "back", first, "none", 1.5)
    busy = [node().get("role"), node().get("value")]
    turning = seen(first)
    pressed(a, folder, "back", first, 42, 2.0)
    all_back = seen(first)
    length = turning[-1][1][2]
    check("spinner.back", all(v[0] == 1 for _, v in all_back) and not jumps(all_back) and busy == ["status", None]
          and 110 <= length <= 140 and len({v[1] for _, v in turning[-5:]}) > 2 and all_back[-1][1][1] >= 345,
          {"pieces": sorted({v[0] for _, v in all_back}), "jumps": jumps(all_back)[:4], "turning": busy, "arc turning": length,
           "at rest": all_back[-1][1]})

    # Turned back while the arc is still on its way to twelve: a share is given a quarter turn
    # after the turn began at twelve, and taken back before it is there.
    a.action("to-75")
    time.sleep(2.6)
    a.action("to-none")
    time.sleep(0.24 + 0.96)
    taken = []
    pressed(a, folder, "midway", taken, 25, 0.3)
    pressed(a, folder, "midway", taken, "none", 1.0)
    midway = seen(taken)
    check("spinner.midway", all(v[0] == 1 for _, v in midway) and not jumps(midway),
          {"pieces": sorted({v[0] for _, v in midway}), "jumps": jumps(midway)[:4]})

    a.action("to-0")
    time.sleep(2.6)
    none = [arc(a, folder)]
    time.sleep(1.2)
    none.append(arc(a, folder))
    x, y, w, h = box
    width, _, rows = png.read(shoot(a, folder))
    scale = width / 640
    faint = rows[int((y + h / 2 + 12) * scale)][int((x + w / 2) * scale)] != rows[int(y * scale)][int(x * scale)]
    zero = [node().get("role"), node().get("value")]
    check("spinner.zero", all(v[2] == 0 for v in none) and faint and zero == ["progressbar", "0"],
          {"arcs": none, "faint ring": faint, "node": zero})


# AT-SPI's numbers for two roles.
PROGRESS_BAR, STATUS_BAR = "42", "54"


def reader(a):
    """What AT-SPI says of the spinner while its total is not known, known, and not known again."""
    from atspi import Client
    client = Client(a.p.pid)

    def said():
        n = next((n for n in client.walk() if n["name"] == "Loading"), None)
        if n is None:
            return None
        value = client.prop(n["path"], "Value", "CurrentValue")
        number = re.search(r"<(?:double )?([0-9.]+)>", value)
        return (n["role"], float(number.group(1)) if number else None)

    heard = []
    for to in ("none", 42, "none"):
        a.action(f"to-{to}")
        time.sleep(1.5)
        heard.append(said())
    busy, known, again = heard
    check("spinner.reader", None not in heard and known == (PROGRESS_BAR, 42)
          and busy == (STATUS_BAR, None) and again == busy, {"busy": busy, "known": known, "again": again})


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
    # A share a hundred times which is just under its whole number as a float, and one that rounds
    # to the whole before it is done.
    for to in (58, 99.6):
        a.action(f"to-{to}")
        # The press is answered before the new share is drawn: wait for the value to change.
        known.append(until(lambda: find(a.tree(), "share").get("value"), lambda v: v != known[-1]))
    check("spinner.kind", unknown == ["status", None] and known == ["progressbar", "42", "58", "99"], {"unknown": unknown, "known": known})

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

    reader(a)
    back(a, folder)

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
        a = App(bundle=os.path.join(HERE, "app", "dist", "spinner.mjs"), tab="share", size="640x240", painter="cpu", n=1)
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
