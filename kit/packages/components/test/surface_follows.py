"""The material of a shell surface's part that comes and goes (T2491; docs/shell-surfaces.md, "The
material"): the program of test/app/surfaceFollows.tsx under our compositor, on both of its renderers. A
plate fades in, grows and loses a blurred edge over three seconds, over black and white stripes, and leaves
so. All is read from the compositor's pictures of the screen:

- `told`: the whole surface once, and the tint's opacity;
- `at-rest`: the stripes are blurred away behind the plate, and whole beside it;
- `comes`, `leaves`: in every picture on the way, as much of the stripes is left as the plate lacks of its
  strength, which its color says. A blur that is whole from the first frame, or gone with the first of an
  exit, leaves none, or all of them;
- `gone`: after it, the screen is as before;
- `opaque`: with the compositor's blur off the plate is the opaque form's very color; on again, as before.

The compositor's binary as for the painter's check (painter.py). Linux:

    python3 packages/components/test/surface_follows.py     # after building test/app/surfaceFollows.tsx

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import os, shutil, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.insert(0, HERE)
from kitapp import CLI, Inspect, NODE  # noqa: E402
from checks import check, failures  # noqa: E402
from compositor import COMPOSITOR  # noqa: E402
from compositor import ask, start, stop, wait_for  # noqa: E402
from pixels import png_rows  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "surfaceFollows.mjs")
# The plate on the display, in points: the surface is 300 wide, in the middle of 480, 20 from the top, with 30
# of room around the plate. A stripe and its gap are 16 wide.
LEFT, TOP, WIDE, HIGH = 120, 50, 240, 96
MIDDLE, BESIDE = LEFT + 104, LEFT - 48
OPAQUE = 0xE5
# The plate's strength is read from a mean of about a hundred steps, so the stripes are known to three.
NEAR = 8


def stripes(rows, x):
    """Over four stripes and their gaps from x, in the plate's middle row: the mean, and how far they part."""
    v = [rows[TOP + HIGH // 2][i * 4] for i in range(x, x + 64)]
    return sum(v) / len(v), max(v) - min(v)


def run(renderer, work):
    tag, state = f"surface-follows.{renderer}", os.path.join(work, f"state-{renderer}")

    def say(word):
        with open(state + ".new", "w") as f:
            f.write(word)
        os.rename(state + ".new", state)

    say("none")
    insp = os.path.join(work, f"{renderer}.sock")
    comp, log, log_path, ctl = start(1, work, f"follows-{renderer}", f"{NODE} {CLI} start --bundle {BUNDLE}",
                                     {"KIT_SHELL": "1", "KIT_INSPECT": insp, "PLATE_STATE": state}, renderer=renderer)
    app = Inspect(insp)

    def told():
        try:
            return (app.call("window").get("material") or {}).get("panel") or {}
        except Exception:
            return {}

    def picture():
        return png_rows(ask(ctl, {"cmd": "picture"})["png"], TOP + HIGH)

    def on_the_way(word):
        """The pictures while the plate comes or leaves; it is at rest after."""
        say(word)
        end, taken = time.monotonic() + 3.6, []
        while time.monotonic() < end:
            taken.append(stripes(picture(), MIDDLE))
            time.sleep(0.03)
        app.idle(20, "panel")
        return taken

    try:
        wait_for(lambda: os.path.exists(ctl))
        wait_for(lambda: stripes(picture(), MIDDLE)[1] > 200, 40)
        time.sleep(1)
        bare_rows = picture()
        bare = stripes(bare_rows, MIDDLE)
        coming = on_the_way("whole")
        rest_rows, now = picture(), told()
        rest, beside = stripes(rest_rows, MIDDLE), stripes(rest_rows, BESIDE)
        check(f"{tag}.told", now.get("rects") == [[0, 0, 65536, 65536, 0]] and now.get("tint") == 0xD6 and now.get("fill") is None and now.get("late") == 0, now)
        check(f"{tag}.at-rest", rest[1] <= 4 and rest[0] - bare[0] > 60 and beside[1] > 200, {"bare": bare, "rest": rest, "beside": beside})

        def judged(taken):
            """Of each picture on the way: the plate's strength, the stripes left, and those that should be."""
            seen = []
            for mean, left in taken:
                k = (mean - bare[0]) / (rest[0] - bare[0])
                if 0.1 < k < 0.9:
                    seen.append((round(k, 2), left, round((1 - k) * bare[1] + k * rest[1])))
            return seen

        def is_followed(seen):
            return len(seen) >= 8 and all(abs(left - should) <= NEAR for _, left, should in seen)

        came = judged(coming)
        check(f"{tag}.comes", is_followed(came), {"strength, left, should": came})
        left = judged(on_the_way("none"))
        check(f"{tag}.leaves", is_followed(left), {"strength, left, should": left})
        check(f"{tag}.gone", picture() == bare_rows, {"stripes": stripes(picture(), MIDDLE), "bare": bare})
        on_the_way("whole")
        ask(ctl, {"cmd": "set_material", "on": False})
        is_heard = wait_for(lambda: told().get("drawn") is False, 5)
        app.idle(20, "panel")
        off = stripes(picture(), MIDDLE)
        ask(ctl, {"cmd": "set_material", "on": True})
        is_heard = is_heard and wait_for(lambda: told().get("drawn") is True, 5)
        app.idle(20, "panel")
        again = stripes(picture(), MIDDLE)
        check(f"{tag}.opaque", bool(is_heard) and off == (OPAQUE, 0) and again == rest, {"off": off, "again": again, "rest": rest})
    finally:
        stop(comp, log, log_path, f"surface-follows-{renderer}.log")


def main():
    if not os.access(COMPOSITOR, os.X_OK):
        if os.path.exists(os.path.join(KIT, "target", "compositor", "required")):
            check("surface-follows.compositor", False, f"no compositor at {os.path.relpath(COMPOSITOR, KIT)}, and this run must have one (arm64 in the workflow)")
        else:
            print(f"UNJUDGED surface-follows: SKIPPED, no compositor at {os.path.relpath(COMPOSITOR, KIT)} (KIT_COMPOSITOR)", flush=True)
        return len(failures)
    # A short path: the sockets are in it.
    work = tempfile.mkdtemp(prefix="kit-sf-", dir="/tmp")
    for renderer in ("pixman", "gles"):
        run(renderer, work)
    shutil.rmtree(work, ignore_errors=True)
    print(f"{len(failures)} failures", flush=True)
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
