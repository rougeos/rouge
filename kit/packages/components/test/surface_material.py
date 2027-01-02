"""The material of a shell surface (T1068; docs/shell-surfaces.md, "The material"): the program of
test/app/surfaceMaterial.tsx under our compositor, at scale 1 and 2. A plate marked `isWindowMaterial`,
with corners of 20, over a background that is red at the start and blue at the end, read back from the
compositor's picture of the screen and from what the program told it (the inspect interface's `window`):

- `between`: half a point off the whole points, at scale 1, 1.5 and 2, its background is still the
  compositor's to paint, and takes the wallpaper's tint (T2551);
- `told`: the plate's rectangle with its own corners, and its background, which the compositor paints;
- `never-opaque-first`: as the surface comes, no picture shows the opaque form before the blur;
- `blurred`: red shows at the plate's start and blue at its end, with no edge where they meet;
- `corners`: the background is seen, sharp, where the plate's corners are cut;
- `shadow-beside`: a shadow is seen round the plate, and changes nothing inside it;
- `opaque`: the compositor's blur off, the plate is the opaque form's very color; on, as before;
- `dark`: its background follows the look;
- `on-a-curve`: pushed aside on a curve, it is told where it comes to rest, the blur is there and no
  longer where the plate was, and back at its place all is as before;
- `again`: closed and shown again six times, each time another surface, it is as the first time, and
  nothing is told for one that is gone;
- `another-surface`: the plate in a surface of the display's size, which names a display and then none
  (the same one here): each time it is shown by another surface, with nothing built between the two, and
  the material is there and follows the plate;
- `corners-not-drawn`: corners that the compositor does not draw: the opaque form, and one line says so.

The compositor's binary as for the painter's check (painter.py): KIT_COMPOSITOR, or
target/compositor/rouge-compositor; without one an UNJUDGED line, except on arm64 in the workflow,
where a missing one is a FAIL. Linux:

    python3 packages/components/test/surface_material.py     # after building test/app/surfaceMaterial.tsx

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import json, os, shutil, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.insert(0, HERE)
from kitapp import CLI, Inspect, NODE  # noqa: E402
from checks import check, failures  # noqa: E402
import compositor  # noqa: E402
from compositor import COMPOSITOR, ask, wait_for  # noqa: E402
from pixels import near, png_rows  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "surfaceMaterial.mjs")
RED, BLUE, CHROME = (255, 0, 0), (0, 0, 255), (0xE5, 0xE5, 0xE5)
# The plate on the display, in points: the surface is 300 wide, in the middle of 480, 20 from the top,
# with 30 of room around the plate. The two colors meet at 240.
LEFT, TOP, WIDE, HIGH, CORNER = 120, 50, 200, 120, 20
PLACE, ASIDE = [30, 30, WIDE, HIGH, CORNER], [70, 30, WIDE, HIGH, CORNER]
# The same, in the surface of the display's size.
WHOLE, WHOLE_ASIDE = [LEFT, TOP, WIDE, HIGH, CORNER], [LEFT + 40, TOP, WIDE, HIGH, CORNER]
START, MIDDLE, END = (LEFT + 30, 110), (220, 110), (LEFT + WIDE - 30, 110)
INSIDE = [START, (200, 110), MIDDLE, (260, 110), END, (220, TOP + 6), (220, TOP + HIGH - 6)]
TINT, TINT_DARK, OPAQUE = "#f2f2f2d6", "#1b1b1bd9", "#e5e5e5ff"
LINE = "kit: shell surface panel: its material keeps its opaque form"


def apart(a, b):
    return max(abs(p - q) for p, q in zip(a, b))


def run(scale, work):
    tag = f"surface-material.scale-{scale}"
    state = os.path.join(work, f"state-{scale}.json")

    def say(**what):
        with open(state + ".new", "w") as f:
            json.dump({"isShown": True, **what}, f)
        os.rename(state + ".new", state)

    say(isShown=False)
    insp = os.path.join(work, f"inspect-{scale}.sock")
    comp, log, log_path, ctl = compositor.start(scale, work, f"surface-{scale}", f"{NODE} {CLI} start --bundle {BUNDLE}",
                                             {"KIT_SHELL": "1", "KIT_INSPECT": insp, "MATERIAL_STATE": state})
    app = Inspect(insp)
    text = lambda: open(log_path, errors="replace").read()

    def told():
        """What the program last told of the plate's surface, or nothing."""
        try:
            material = app.call("window").get("material") or {}
            return material.get("panel") or material.get("whole") or {}
        except Exception:  # not serving yet
            return {}

    def comes(rects, fill, drawn=True, timeout=10):
        """What is told, once it is this; or as it stays."""
        is_so = lambda t: t.get("rects") == rects and t.get("fill") == fill and t.get("drawn") is drawn
        return wait_for(lambda: (lambda t: t if is_so(t) else None)(told()), timeout, 0.03) or told()

    def rows():
        return png_rows(ask(ctl, {"cmd": "picture"})["png"])

    def at(picture, x, y):
        X, Y = int(x * scale), int(y * scale)
        return tuple(picture[Y][X * 4:X * 4 + 3])

    def seen(points=INSIDE):
        picture = rows()
        return [at(picture, *p) for p in points]

    def rests(want=None, points=INSIDE):
        """What is on the screen at the points, once it is `want` or, with none, once it stays."""
        last = seen(points)
        for _ in range(40):
            time.sleep(0.05)
            now = seen(points)
            if all(apart(a, b) <= 1 for a, b in zip(now, last if want is None else want)):
                return now
            last = now
        return last

    try:
        wait_for(lambda: os.path.exists(ctl))
        bare = wait_for(lambda: (lambda c: c if near(c[0], RED) and near(c[4], BLUE) else None)(seen()), 40)
        if not bare:
            check(f"{tag}.background", False, {"seen": seen(), "log": text()[-1500:]})
            return

        # Between whole points (T2551): told rounded, painted by the compositor, and tinted.
        say(isWhole=True, isBetween=True)
        t = comes([[LEFT, TOP + 1, WIDE, HIGH, CORNER]], TINT)
        untinted = rests()
        ask(ctl, {"cmd": "set_tint", "color": "#00a000"})
        tinted = wait_for(lambda: (lambda c: c if apart(c[2], untinted[2]) > 3 else None)(seen()), 5, 0.05) or seen()
        check(f"{tag}.between", t.get("rects") == [[LEFT, TOP + 1, WIDE, HIGH, CORNER]] and t.get("fill") == TINT and apart(tinted[2], untinted[2]) > 3,
              {"told": t, "untinted": untinted[2], "tinted": tinted[2]})
        png = os.environ.get("BETWEEN_PICTURE")
        if png:
            with open(f"{png}-{scale}.png", "wb") as f:
                f.write(ask(ctl, {"cmd": "picture"})["png"])
        ask(ctl, {"cmd": "set_tint", "color": None})
        say(isShown=False)
        wait_for(lambda: not told() and near(seen()[0], RED), 5, 0.03)
        if scale == 1.5:
            return  # the rest is judged in whole pixels

        # It comes: every picture from then on.
        say()
        middles, end = [], time.monotonic() + 3
        while time.monotonic() < end and (len(middles) < 3 or apart(middles[-1], bare[2]) <= 1 or middles[-1] != middles[-3]):
            middles.append(seen([MIDDLE])[0])
        t = comes([PLACE], TINT)
        check(f"{tag}.told", {**t, "surface": 0} == {"rects": [PLACE], "fill": TINT, "tint": None, "drawn": True, "late": 0, "surface": 0}, {"told": t})
        check(f"{tag}.never-opaque-first", not any(near(c, CHROME, 1) for c in middles), {"pictures": len(middles), "middles": sorted(set(middles))})

        plain = rests()
        beside = [(LEFT - 10, 110), (220, TOP + HIGH + 10)]
        before = seen(beside)
        start, finish, meeting = plain[0], plain[4], seen([(236, 110), (244, 110)])
        check(f"{tag}.blurred", start[0] - finish[0] >= 20 and finish[2] - start[2] >= 20 and apart(*meeting) * 2 < apart(start, finish),
              {"start": start, "end": finish, "where_they_meet": meeting})
        cut = seen([(LEFT + 2, TOP + 2), (LEFT + 2, TOP + HIGH - 3), (LEFT + WIDE - 3, TOP + 2), (LEFT + WIDE - 3, TOP + HIGH - 3)])
        whole = seen([(LEFT + 12, TOP + 12), (LEFT + WIDE - 13, TOP + HIGH - 13)])
        check(f"{tag}.corners", all(near(c, want) for c, want in zip(cut, (RED, RED, BLUE, BLUE))) and not near(whole[0], RED, 40) and not near(whole[1], BLUE, 40),
              {"cut": cut, "inside": whole})

        say(hasShadow=True)
        wait_for(lambda: apart(seen(beside)[1], before[1]) > 3, 5, 0.05)
        shaded, inside = seen(beside), rests()
        check(f"{tag}.shadow-beside", all(sum(a) < sum(b) - 3 for a, b in zip(shaded, before)) and all(apart(a, b) <= 1 for a, b in zip(inside, plain)),
              {"beside": [before, shaded], "inside": [plain, inside]})

        ask(ctl, {"cmd": "set_material", "on": False})
        t = comes([PLACE], OPAQUE, drawn=False)
        off = rests([CHROME] * len(INSIDE))
        ask(ctl, {"cmd": "set_material", "on": True})
        back = comes([PLACE], TINT)
        on = rests(plain)
        check(f"{tag}.opaque", t.get("fill") == OPAQUE and all(c == CHROME for c in off) and back.get("fill") == TINT and all(apart(a, b) <= 1 for a, b in zip(on, plain)),
              {"told": t, "seen": off, "on_again": on, "was": plain})

        app.call("appearance", dark=True)
        t = comes([PLACE], TINT_DARK)
        dark = rests()
        app.call("appearance", dark=False)
        light = comes([PLACE], TINT)
        check(f"{tag}.dark", t.get("fill") == TINT_DARK and light.get("fill") == TINT and all(sum(a) < sum(b) - 100 for a, b in zip(dark, plain)), {"told": t, "seen": dark})
        rests(plain)

        say(hasShadow=True, isAside=True)
        t = comes([ASIDE], TINT)
        moved = rests(points=[(LEFT + 20, 110), (LEFT + 70, 110), (LEFT + WIDE + 20, 110)])
        say(hasShadow=True)
        home = comes([PLACE], TINT)
        rested = rests(plain)
        check(f"{tag}.on-a-curve", t.get("rects") == [ASIDE] and t.get("fill") == TINT and moved[0][1] < 20 and min(moved[1][1], moved[2][1]) > 190 and home.get("rects") == [PLACE]
              and all(apart(a, b) <= 1 for a, b in zip(rested, plain)), {"aside": t, "home": home, "left_middle_and_past_the_old_end": moved, "seen": rested, "was": plain})

        pid = lambda: text().count("started (pid ")
        starts, same = pid(), []
        for _ in range(6):
            say(isShown=False)
            gone = wait_for(lambda: not told() and near(seen()[0], RED), 5, 0.03)
            say(hasShadow=True)
            t = comes([PLACE], TINT)
            same.append(bool(gone) and t.get("fill") == TINT and all(apart(a, b) <= 1 for a, b in zip(rests(plain), plain)))
        check(f"{tag}.again", all(same) and pid() == starts and "the surface is gone" not in text(), {"as_the_first": same, "starts": [starts, pid()]})

        say(hasShadow=True, isWhole=True)
        t = comes([WHOLE], TINT)
        numbers, same = [t.get("surface", 0)], [{"at_first": all(apart(a, b) <= 1 for a, b in zip(rests(plain), plain))}]
        for named in ({"display": "HEADLESS-1"}, {}):
            say(hasShadow=True, isWhole=True, **named)
            t = wait_for(lambda: (lambda t: t if t.get("surface", 0) > numbers[-1] and t.get("rects") == [WHOLE] else None)(told()), 5, 0.03) or told()
            numbers.append(t.get("surface", 0))
            there = rests(plain)
            say(hasShadow=True, isWhole=True, isAside=True, **named)
            aside = comes([WHOLE_ASIDE], TINT, timeout=5)
            past = rests(points=[(LEFT + 20, 110), (LEFT + WIDE + 20, 110)])
            say(hasShadow=True, isWhole=True, **named)
            comes([WHOLE], TINT, timeout=5)
            back = rests(plain)
            same.append({"there": all(apart(a, b) <= 1 for a, b in zip(there, plain)), "aside": aside.get("rects") == [WHOLE_ASIDE] and past[0][1] < 20 and past[1][1] > 190,
                         "back": all(apart(a, b) <= 1 for a, b in zip(back, plain))})
        check(f"{tag}.another-surface", numbers == sorted(set(numbers)) and all(all(s.values()) for s in same) and pid() == starts and "the surface is gone" not in text(),
              {"surfaces": numbers, "as_before": same, "starts": [starts, pid()], "log": [l[-200:] for l in text().splitlines() if "gone" in l or "protocol" in l.lower()][-3:]})

        say(isCircular=True)
        t = comes([], None)
        flat = rests([CHROME] * len(INSIDE))
        lines = [l for l in text().splitlines() if LINE in l]
        say()
        t2 = comes([PLACE], TINT)
        check(f"{tag}.corners-not-drawn", t.get("rects") == [] and all(c == CHROME for c in flat) and len(lines) == 1 and t2.get("rects") == [PLACE],
              {"told": t, "seen": flat, "said": lines, "then": t2})
    except Exception as e:
        check(tag, False, {"error": repr(e)[:600], "log": text()[-1500:]})
    finally:
        compositor.stop(comp, log, log_path, f"surface-material-{scale}.log")


def main():
    if not os.access(COMPOSITOR, os.X_OK):
        if os.path.exists(os.path.join(KIT, "target", "compositor", "required")):
            check("surface-material.compositor", False, f"no compositor at {os.path.relpath(COMPOSITOR, KIT)}, and this run must have one (arm64 in the workflow)")
        else:
            print(f"UNJUDGED surface-material: SKIPPED, no compositor at {os.path.relpath(COMPOSITOR, KIT)} (KIT_COMPOSITOR)", flush=True)
        return len(failures)
    # A short path: the sockets are in it.
    work = tempfile.mkdtemp(prefix="kit-sm-", dir="/tmp")
    for scale in (1, 1.5, 2):
        run(scale, work)
    shutil.rmtree(work, ignore_errors=True)
    print(f"{len(failures)} failures", flush=True)
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
