"""Two windows side by side at 1.25, 1.5 and 1.75 (T361; meet.rs): put 0 points from one another
they share an edge, put 1 point apart there are as many pixels between any two, wherever they are.

Every window draws a pattern that says which of its own pixels each one is (`fractional`), so a
picture tells where each window begins. Written before the change and seen to fail without it."""
import os
import time

SECONDS = (23, 24)
SCALES = (1.25, 1.5, 1.75)
SIZE = (840, 630)  # whole points at each of them
CTRL, META = 29, 125
# Of each window: its size, and the blue of its pattern.
A, RIGHT, LEFT, ABOVE, BELOW = (101, 61, 0x33), (75, 47, 0x55), (73, 45, 0x77), (71, 43, 0x99), (79, 59, 0xbb)


def step(hc, renderer, target, work):
    say = lambda ok, what: hc.check(bool(ok), f"{renderer}: side by side: {what} (T361)")
    px = lambda points, scale: hc.round_half_up(points * scale)
    rt = os.path.join(work, renderer + "-side-by-side")
    os.mkdir(rt, 0o700)
    comp, ctl, cenv, log = hc.start(renderer, target, rt, "wayland-side-by-side", {"ROUGE_COMPOSITOR_TEST_INPUT": "1"},
                                    ("--no-shell-folders", "--size", f"{SIZE[0]}x{SIZE[1]}", "--scale", str(SCALES[0])))
    probes = {}
    try:
        def ask(cmd, **words):
            r = hc.ask(ctl, {"cmd": cmd, **words})
            assert r.get("ok"), (cmd, words, r)
            return r

        shown = lambda: {w["id"]: w for w in ask("windows")["windows"]}

        def opened(what, *also):
            w, h, blue = what
            before = shown()
            probes[what] = pr = hc.Probe(target, cenv)
            pr(f"toplevel {w} {h} {blue:02x}4466 fractional")
            for line in also:
                pr(line)
            pr.id = next(i for i in shown() if i not in before)

        def at(what):
            w = shown()[probes[what].id]
            return w["x"], w["y"], w["width"], w["height"]

        def drag(what, to_x, to_y, by=None):
            """By the point `by` from its corner, its middle if not said."""
            fx, fy, w, h = at(what)
            i, j = by or (w // 2, h // 2)
            for code in (CTRL, META):
                ask("test_key", code=code, state="press")
            ask("test_drag", x=fx + i, y=fy + j, to_x=to_x + i, to_y=to_y + j)
            for code in (META, CTRL):
                ask("test_key", code=code, state="release")

        def put(what, x, y):
            """Dragged there, from further off: a point or two are no drag."""
            drag(what, x + 24, y + 24)
            drag(what, x, y)
            assert at(what)[:2] == (x, y), (what, at(what), (x, y))

        def scaled(to):
            """Another scale, and each window drawn again at it (a probe does not by itself)."""
            ask("set_scale", scale=to, way="exact")
            for pr in probes.values():
                pr("redraw")

        def spread():
            """Each window to a place of its own, away from the middle of the screen: opened, or at another
            scale, they lie over one another. Each by a point of it that is seen, away from its edges
            (within 8 points of one, the drag would resize it)."""
            w, h = (v / scale for v in SIZE)
            for what, x, y in ((RIGHT, w - 90, 40), (ABOVE, w - 90, h - 60), (LEFT, 6, 40), (BELOW, 6, h - 70), (A, w // 2 - 50, h - 66)):
                rows, (fx, fy) = still(), at(what)[:2]
                its = lambda i, j: (px(fx + i, scale) - px(fx, scale), px(fy + j, scale) - px(fy, scale), what[2])
                seen = next((i, j) for i in range(10, what[0] - 10, 3) for j in range(10, what[1] - 10, 3)
                            if hc.close(hc.pixel(rows, px(fx + i, scale), px(fy + j, scale)), its(i, j), 2))
                drag(what, int(x), int(y), seen)
                assert at(what)[:2] == (int(x), int(y)), (what, at(what), (x, y))

        def park():
            """The pointer is in the picture."""
            ask("test_motion", x=SIZE[0] / scale - 4, y=SIZE[1] / scale - 4)

        def still():
            """The picture, once it stays the same."""
            last, same, end = None, 0, time.monotonic() + 5
            while time.monotonic() < end:
                png = ask("picture")["png"]
                same = same + 1 if png == last else 0
                if same == 2:
                    break
                last = png
                time.sleep(0.04)
            return hc.png_rgba(png)[2]

        def begins(rows, what, scale):
            """The pixel of the screen that a window's first is on, by one in its middle."""
            x, y, w, h = (px(v, scale) for v in at(what))
            i, j, blue = hc.pixel(rows, x + w // 2, y + h // 2)[:3]
            assert blue == what[2], (what, scale, (i, j, blue))
            return x + w // 2 - i, y + h // 2 - j

        def all_between(scale):
            """The pixels from each window's end to the next one's start; under 0, they share some."""
            park()
            rows = still()
            between = lambda first, second, axis, bar=0: (begins(rows, second, scale)[axis] - px(bar, scale)
                                                          - begins(rows, first, scale)[axis] - px(first[axis], scale))
            return {"right": between(A, RIGHT, 0), "left": between(LEFT, A, 0), "above": between(ABOVE, A, 1),
                    "below, with a bar of ours": between(A, BELOW, 1, hc.FRAME_BAR)}

        def put_all(x, y, gap):
            """The first with its corner there, and the others `gap` points from its sides. (The one below
            first: the others are over the shadow of its frame.)"""
            put(BELOW, x + 7, y + A[1] + gap + hc.FRAME_BAR)
            put(LEFT, x - gap - LEFT[0], y + 6)
            put(A, x, y)
            put(RIGHT, x + A[0] + gap, y + 5)
            put(ABOVE, x + 9, y - gap - ABOVE[1])

        def moved_off():
            """The two put side by side where the second is drawn from another pixel than its place
            alone would have it: how many pixels from there (0: nowhere)."""
            for _ in range(5):
                park()
                by = begins(still(), RIGHT, scale)[0] - px(at(RIGHT)[0], scale)
                if by:
                    break
                # (Out of the way first: the one that moves meets the one that is there.)
                x, y, w, _ = at(A)
                put(RIGHT, x + w + 40, y + 5)
                put(A, x + 1, y)
                put(RIGHT, x + 1 + w + 1, y + 5)
            park()
            return by

        scale = SCALES[0]
        for what in (A, RIGHT, LEFT, ABOVE):
            opened(what)
        opened(BELOW, "decoration server", "frame 500")

        for scale in SCALES:
            scaled(scale)
            spread()
            for gap in (0, 1):
                ask("set_alignment", hold=0, gap=gap)
                want, seen = px(gap, scale), {}
                for n in range(4):
                    put_all(160 + n, 130 + n, gap)
                    for side, found in all_between(scale).items():
                        seen.setdefault(side, []).append(found)
                for side, found in seen.items():
                    say(found == [want] * 4, f"at {scale}, {gap} points apart, {side}: {want} pixels between the two, from four places: {found}")

            # The pointer on the pixel where one begins, and on the last but one of the window beside it.
            # (It counts from the place in points, so up to half a pixel from the picture, as anywhere: the
            # middle of the very last can be past the window's end.)
            by = moved_off()
            for what, column in ((RIGHT, 0), (A, px(A[0], scale) - 2)):
                park()
                first, (x, y) = begins(still(), what, scale)[0], at(what)[:2]
                ask("test_motion", x=(first + column + 0.5) / scale, y=y + 20)
                told, mean = float(probes[what]("pointer exact").split()[0]), (px(x, scale) + column + 0.5) / scale - x
                say(by and abs(told - mean) < 0.01, f"at {scale}, one drawn {by} pixels from its place alone: the pointer on pixel {column} of {'it' if what == RIGHT else 'the one beside it'} is told {told:.3f} (want {mean:.3f})")

        # At another scale and back, where all of them are placed again at once.
        put_all(161, 131, 1)
        for other in (1.25, 1.5, 1, 2):
            scaled(other)
            scaled(scale)
            found = all_between(scale)
            say(set(found.values()) == {px(1, scale)}, f"at {other} and back at {scale}: {px(1, scale)} pixels between each two again: {found}")

        # An edge dragged by the points of `to`, with nothing on the left: its width, and the pixels
        # to its neighbour on the right.
        put(LEFT, 8, 40)

        def dragged(edge, to):
            x, y, w, _ = at(A)
            ask("test_motion", x=x + 20, y=y + 30)
            ask("test_button", x=x + 20, y=y + 30, state="press")
            probes[A](f"resize {edge}")
            found = []
            for by in to:
                ask("test_motion", x=x + 20 + by, y=y + 30)
                probes[A]("frame 500")
                wide, rows = at(A)[2], still()
                found.append((wide - w, begins(rows, RIGHT, scale)[0] - begins(rows, A, scale)[0] - px(wide, scale)))
            ask("test_button", x=x + 20 + to[-1], y=y + 30, state="release")
            return found

        # (To 106 points: one more is one pixel more there and not two, so its rest is another one.)
        found = dragged(4, (-1, -2, -3, -4, -5))
        say(found == [(n, 2) for n in (1, 2, 3, 4, 5)], f"at {scale}, its left edge dragged out: 2 pixels to its neighbour on the right, 1 point away: (points wider, pixels) {found}")
        found = dragged(8, (1, 0, 1, 0))
        say(found == [(1, 0), (0, 2)] * 2, f"at {scale}, its right edge dragged to its neighbour and back: no pixel, then 2: {found}")

        # One that goes is seen going from where it was.
        by = moved_off()
        was, (x, y) = begins(still(), RIGHT, scale), [px(v, scale) for v in at(RIGHT)[:2]]
        ask("hold_leaving", ms=0)
        probes[RIGHT]("unmap")
        i, j, blue = hc.pixel(still(), x + 50, y + 30)[:3]
        say(by and blue == RIGHT[2] and (x + 50 - i, y + 30 - j) == was,
            f"a window that goes, drawn {by} pixels from its place alone, begins to go from where it was: {(x + 50 - i, y + 30 - j)} (want {was})")
    finally:
        for pr in probes.values():
            pr.close()
        hc.stop(comp, log)
