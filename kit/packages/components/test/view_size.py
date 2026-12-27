#!/usr/bin/env python3
"""The size of an element as a component reads it (`useViewSize`, T865), in a window. The app
(app/viewSize.tsx) writes a line at every render of a reader; what it read is compared with the
window's own tree.

- `view-size.first`: undefined in the first render, then the box's size in one more; the same for a
  settled reader.
- `.resize`: the window resized, the value ends at the box's new size, and no render repeats one.
- `.settled`: through eight sizes asked one after the other, a settled reader renders only for a
  size that then stayed for 200 ms, and ends at the last.
- `.beside`: a reader added to the open window has its size in one more render.
- `.moved`: the box moved by what is above it: no render.
- `.hidden`, `.away`: hidden by the `hidden` class, or by an `<Activity>`, and shown again: no
  render. `.away-changed`: made wider meanwhile: one, once it is shown.
- `.at-rest`: with all three standing still, the window draws no frame for a second.
- `.scale` (Linux, in the session's compositor): the display's scale changed, and once the app has
  the new one every value is its box's size in points. A reader rendered only if its points changed.

All of it goes through the inspect interface, so the workflow's macOS job runs it too (with
KIT_ADDON). Exit status: the number of failures."""
import json, os, subprocess, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.append(os.path.join(KIT, "tests", "conformance"))
from verdicts import check, failures  # noqa: E402
from kitapp import App, find  # noqa: E402

SETTLE_MS = 200
# A render's line is written a little after its size was told, and the next one's too: a wait of 200
# ms may read as this much between two lines.
SETTLED_GAP_MS = 150
NEAR = 0.05


class Readers:
    def __init__(self, app, out):
        self.a, self.out = app, out

    def lines(self, who):
        try:
            return [l for l in map(json.loads, open(self.out).read().splitlines()) if l["who"] == who]
        except (OSError, ValueError):  # not written yet, or half a line
            return []

    def sizes(self, who):
        return [l["size"] for l in self.lines(who)]

    def box(self, id):
        node = find(self.a.tree(), id)
        return node["bounds"][2:] if node else None

    def reaches(self, *whos, timeout=10):
        """Waits until each reader's last size is its box's, then for the window to be idle."""
        end = time.time() + timeout
        while time.time() < end:
            self.a.inspect.idle(5)
            if all(same(self.sizes(w)[-1:], [self.box(w)]) for w in whos):
                self.a.inspect.idle(5)
                return True
            time.sleep(0.02)
        return False


def same(a, b):
    """Lists of sizes that are equal; the tree may print a size with fewer digits."""
    return len(a) == len(b) and all(
        x is y is None or (x is not None and y is not None and all(abs(p - q) <= NEAR for p, q in zip(x, y)))
        for x, y in zip(a, b))


def repeats(sizes):
    return any(a == b for a, b in zip(sizes, sizes[1:]))


def pause():
    """Longer than a settled reader waits, so that a render too many is seen: a render that does not
    come cannot be waited for."""
    time.sleep(2 * SETTLE_MS / 1000)


def run(r):
    a = r.a
    ok = r.reaches("now", "settled")
    pause()
    for who in ("now", "settled"):
        got = r.sizes(who)
        check(f"view-size.first.{who}", ok and same(got, [None, r.box(who)]), {"renders": got, "box": r.box(who)})

    before = r.sizes("now")
    a.inspect.call("resize", width=800, height=500)
    ok = r.reaches("now", "settled")
    after = r.sizes("now")
    check("view-size.resize", ok and len(after) > len(before) and not repeats(after), {"renders": after, "box": r.box("now")})

    nows, before = len(r.lines("now")), r.sizes("settled")
    for step in range(8):
        a.inspect.call("resize", width=790 - 10 * step, height=500)
    ok = r.reaches("now", "settled")
    pause()
    told, after = r.lines("now")[nows:], r.sizes("settled")
    # The sizes that stayed: the last, and on a slow machine those the next came late after.
    stayed = [l["size"] for l, n in zip(told, told[1:]) if n["at"] - l["at"] >= SETTLED_GAP_MS] + [l["size"] for l in told[-1:]]
    given = after[len(before):]
    check("view-size.settled", ok and bool(given) and all(s in stayed for s in given) and given[-1] == told[-1]["size"] and not repeats(after),
          {"sizes": len(told), "stayed": stayed, "renders": given, "box": r.box("settled")})

    a.action("add")
    ok = r.reaches("beside", "now", "settled")
    check("view-size.beside", ok and same(r.sizes("beside"), [None, [100, 40]]), {"renders": r.sizes("beside")})

    def still(name, *acts, then=()):
        """The third reader's renders for `acts` are `then`."""
        had = len(r.sizes("beside"))
        for act in acts:
            a.action(act)
            a.inspect.idle(5)
        r.reaches("now", "settled")
        pause()
        got = r.sizes("beside")[had:]
        check(f"view-size.{name}", same(got, list(then)), {"renders": got, "box": r.box("beside")})

    place = find(a.tree(), "beside")["bounds"][1]
    a.action("move")
    a.inspect.idle(5)
    moved = find(a.tree(), "beside")["bounds"][1] - place
    check("view-size.moved-by", abs(moved - 30) <= 0.6, {"points": moved})
    still("moved", "move")
    check("view-size.moved-once", len(r.sizes("beside")) == 2, {"renders": r.sizes("beside")})
    still("hidden", "hide", "hide")
    still("away", "away", "away")
    still("away-changed", "away", "widen", "away", then=[[150, 40]])

    # Every motion of the changes above has ended.
    a.inspect.idle(5)
    before, renders = a.inspect.frames(), {w: len(r.sizes(w)) for w in ("now", "settled", "beside")}
    time.sleep(1)
    after = a.inspect.frames()
    check("view-size.at-rest", after == before and renders == {w: len(r.sizes(w)) for w in renders}, {"frames": [before, after], "renders": renders})

    if sys.platform != "darwin":
        scaled(r)


def swaymsg(*args):
    p = subprocess.run(["swaymsg", *args], capture_output=True, text=True, timeout=5)
    if p.returncode != 0:
        raise RuntimeError(f"swaymsg {' '.join(args)}: {(p.stdout + p.stderr).strip()[:300]}")
    return p.stdout


def scaled(r):
    output = json.loads(swaymsg("-t", "get_outputs", "-r"))[0]
    try:
        for scale in (1.5, 2):
            whos = ("now", "settled", "beside")
            before = {w: r.sizes(w) for w in whos}
            swaymsg("output", output["name"], "scale", str(scale))
            end = time.time() + 10
            while r.sizes("scale")[-1:] != [scale] and time.time() < end:
                time.sleep(0.02)
            has_scale = r.sizes("scale")[-1:] == [scale]
            ok = r.reaches(*whos)
            pause()
            seen = {w: r.sizes(w) for w in whos}
            check(f"view-size.scale.{scale}",
                  has_scale and ok and all(same(s[-1:], [r.box(w)]) and not repeats(s) for w, s in seen.items()),
                  {"app_has": r.sizes("scale"), **{w: {"new": s[len(before[w]):], "last": s[-1], "box": r.box(w)} for w, s in seen.items()}})
    finally:
        swaymsg("output", output["name"], "scale", repr(output["scale"]))


def main():
    with tempfile.TemporaryDirectory(prefix="kit-size-", dir="/tmp") as work:
        out = os.path.join(work, "out.jsonl")
        # On macOS the renderer chooses what draws, as in the other checks there.
        a = App(bundle=os.path.join(HERE, "app", "dist", "viewSize.mjs"), size="640x400",
                painter="shipped" if sys.platform == "darwin" else "cpu", env={"VIEW_SIZE_OUT": out})
        try:
            a.wait_first_frame()
            a.wait_sockets()
            run(Readers(a, out))
        except Exception as e:
            check("view-size", False, {"error": repr(e)[:800], "log": open(a.err_path, errors="replace").read()[-1200:]})
        finally:
            a.stop()
    print(f"\n{len(failures)} failures" + (f": {', '.join(failures)}" if failures else ""))
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
