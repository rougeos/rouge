"""The moves between the desktop and the locked screen (T2220; src/lock_move.rs): with so much of the lock
there (0 to 1), how large the desktop is, how blurred and how much of it is seen. By a window's edge: where
it lies, how wide it runs out, and how far its two sides are apart, which is as much of the desktop as is
seen, whatever is drawn over both.

The moves are held (`test_lock_move`) where a picture is judged, and run where their time is."""
import math
import os
import re
import select
import signal
import socket
import threading
import time

SECONDS = (66, 66)

SIZE, BLUR = 0.94, 8.0  # lock_move.rs, of the whole lock: the desktop's size, and its blur in points
REDUCED_S, TURNED_S = 0.18, 0.6
RED, GREEN, BLUE = (255, 0, 0), (0, 255, 0), (32, 64, 160)


def size_at(s):
    return 1 - (1 - SIZE) * s


def seen_at(s, is_dark):
    """How much of the desktop: it goes dark as the lock comes, and does not as it goes."""
    return (1 - s) ** 2 if is_dark else 1 - s


def edge(rows, y, x, reach, channel):
    """The edge near `x` in the line `y`: where it is, its width as a standard deviation, in pixels, and its
    height, from left to right."""
    x0, x1 = max(round(x - reach), 0), min(round(x + reach), len(rows[0]) // 4)
    v = [channel(tuple(rows[y][i * 4:i * 4 + 3])) for i in range(x0, x1)]
    side = max(len(v) // 12, 2)
    base, top = sum(v[:side]) / side, sum(v[-side:]) / side
    if abs(top - base) < 6:
        return None, None, top - base

    def crosses(part):
        want = base + part * (top - base)
        for i, (a, b) in enumerate(zip(v, v[1:])):
            if (a - want) * (b - want) <= 0 and a != b:
                return x0 + i + 0.5 + (want - a) / (b - a)
        return math.nan

    return crosses(0.5), (crosses(0.8413) - crosses(0.1587)) / 2, top - base


def red_of(p):
    return p[0] - p[1]


def beside_the_signs(w):
    """A point of the window that is not under the cover's own signs, nor under the pointer."""
    return w["x"] + 30, w["y"] + w["height"] // 2


def step(hc, renderer, target, work):
    rt = os.path.join(work, renderer + "-lock-moves")
    os.mkdir(rt, 0o700)
    say = lambda ok, what: hc.check(bool(ok), f"{renderer}: {what} (T2220)")
    is_card = renderer == "gles"
    ask, told_to, wait_for = hc.ask, hc.told_to, hc.wait_for
    W, H = hc.SIZE

    def state(c):
        return ask(c.ctl, {"cmd": "lock_state"})

    def hold(c, at, **of):
        told_to(c.ctl, {"cmd": "test_lock_move", "at": at, **of})

    def looked(c, at, **of):
        """The picture of a move that is held there."""
        assert wait_for(lambda: abs(state(c)["lock"]["seen"] - at) < 1e-6, 3, 0.02), f"held at {at}: {state(c)['lock']}"
        time.sleep(0.1)
        return c.look(**of)

    def opens(c):
        hold(c, None)
        told_to(c.ctl, {"cmd": "unlock"})
        assert hc.stage_is(c.ctl, "open") and wait_for(lambda: state(c)["lock"]["seen"] == 0, 3, 0.02), f"it does not open: {state(c)['lock']}"

    def locks(c):
        """At rest, locked, by no move."""
        for event in ("away", "front"):
            told_to(c.ctl, {"cmd": "test_lock", "event": event})
        assert wait_for(lambda: state(c)["lock"]["shown"], 3)

    def begins(c, way, at, **of):
        """The move of that way, held there."""
        (opens if way == "locking" else locks)(c)
        hold(c, at, **of)
        told_to(c.ctl, {"cmd": "lock" if way == "locking" else "unlock"})
        assert c.stage() == way, f"{way}: {c.stage()}"

    def judged(c, scale, w, at, is_dark, moves=True, on=None):
        """Whether the desktop is as it is to be there: the window's left edge. And what was seen."""
        rows = looked(c, at, **({"output": on} if on else {}))
        size, blur = (size_at(at), BLUR * at * size_at(at)) if moves else (1.0, 0.0)
        # (At rest it lies on a whole pixel.)
        x = W * scale / 2 + (math.floor(w["x"] * scale + 0.5) - W * scale / 2) * size
        y = round((H / 2 + (w["y"] + w["height"] / 2 - H / 2) * size) * scale)
        where, wide, high = edge(rows, y, x, (4 * blur + 6) * scale, red_of)
        want = seen_at(at, is_dark) * (red_of(RED) - red_of(hc.BG))
        ok = abs(high - want) <= 3 and where is not None and abs(where - x) <= 0.8
        # (Under about a pixel, what is blurred is seen through what is not: it has no one width. Over that the
        # blur is as wide as is asked for on the mean: an edge runs out wider or less by where it lies on the
        # texels of its smaller pictures.)
        if ok and moves and blur * scale > 1:
            ok = abs(wide - blur * scale) <= 0.25 * blur * scale + 0.45
        elif ok and not moves:
            ok = wide < 0.6
        numbers = ", ".join("-" if v is None else f"{v:.2f}" for v in (where, wide, high))
        return ok, f"{numbers} (want {x:.2f}, {blur * scale:.2f}, {want:.0f})"

    # Its look: where the cover alone is over it.
    with hc.lock_with(renderer, target, rt, "wayland-lock-moves", "right", env={"ROUGE_COMPOSITOR_TEST_FLIPS": "1"}) as c:
        told_to(c.ctl, {"cmd": "test_motion", "x": 1, "y": H - 1})
        for scale, way in ((1, "exact"), (1.25, "exact"), (1.5, "shrink"), (2, "exact")):
            told_to(c.ctl, {"cmd": "set_scale", "scale": scale, "way": way})
            W, H = hc.SIZE[0] / scale, hc.SIZE[1] / scale
            time.sleep(0.3)
            w = hc.window(c.ctl)
            desktop = [bytes(r) for r in c.look()]
            for stage in ("locking", "opening"):
                all_ok, said = True, []
                for at in (0.25, 0.5, 0.75):
                    begins(c, stage, at)
                    ok, what = judged(c, scale, w, at, stage == "locking", moves=is_card)
                    # (The last of the way that goes dark is too weak to be measured.)
                    if (stage, at) != ("locking", 0.75):
                        all_ok, said = all_ok and ok, [*said, f"{at}: {what}"]
                    pictures = state(c)["move_pictures"]
                    all_ok = all_ok and (pictures >= 2) == is_card
                look = "is smaller and blurred by as much as the lock is there" if is_card else "with no card it fades where it is"
                say(all_ok, f"scale {scale} ({way}), {stage}, the desktop {look}: {'; '.join(said)}")
            begins(c, "opening", 0.0)
            looked(c, 0.0)
            say(wait_for(lambda: [bytes(r) for r in c.look()] == desktop, 2, 0.05), f"scale {scale} ({way}): at the end of its way it is the desktop at rest, to the pixel")
            opens(c)
            rest = 1 if is_card and way == "shrink" else 0
            say(wait_for(lambda: state(c)["move_pictures"] == rest, 2, 0.05), f"scale {scale} ({way}): open, nothing is held for a move: {state(c)['move_pictures']}")
            locks(c)
            say(state(c)["move_pictures"] == 0 and hc.beside_cover(c.look(), scale) is None, f"scale {scale} ({way}): locked, no picture of the desktop is held, and none is seen: {state(c)['move_pictures']}")
            opens(c)
        told_to(c.ctl, {"cmd": "set_scale", "scale": 1, "way": "exact"})
        W, H = hc.SIZE

        # It is the desktop itself, and no picture kept of it.
        inside = beside_the_signs(hc.window(c.ctl))
        in_window = lambda: hc.pixel(looked(c, 0.25), *inside)
        locks(c)
        c.win("repaint xrgb ff00ff00")
        hold(c, 0.25)
        told_to(c.ctl, {"cmd": "unlock"})
        first = in_window()
        c.win("repaint xrgb ffff0000")
        then = wait_for(lambda: (p := in_window())[0] > 150 and p, 2, 0.05)
        say(first[1] > 150 and first[0] < 20 and then, f"a window that changed while it was locked opens as it is now, and changes on the way: {first}, then {then}")
        begins(c, "locking", 0.25)
        first = in_window()
        c.win("repaint xrgb ff00ff00")
        then = wait_for(lambda: (p := in_window())[1] > 100 and p, 2, 0.05)
        say(first[0] > 100 and then, f"and one that changes while it locks is seen to: {first}, then {then}")
        c.win("repaint xrgb ffff0000")

        # What takes pictures of the screen has the cover, from the order on until it is open again.
        kept = []
        for stage, at in (("locking", 0.0), ("locking", 0.3), ("opening", 0.3), ("opening", 0.98)):
            begins(c, stage, at)
            looked(c, at)
            kept.append(hc.beside_cover(c.look(captured=True)))
        opens(c)
        is_open = [bytes(r) for r in c.look(captured=True)] == [bytes(r) for r in c.look()]
        say(kept == [None] * 4 and is_open, f"a capture has the whole cover through both moves, and the desktop once it is open: {kept}, {is_open}")

        # What does not wait for a move ends one, wherever it is.
        for event in ("sleep", "away"):
            for stage in ("locking", "opening"):
                begins(c, stage, 0.5)
                looked(c, 0.5)
                told_to(c.ctl, {"cmd": "test_lock", "event": event})
                now = c.stage()
                if event == "away":
                    told_to(c.ctl, {"cmd": "test_lock", "event": "front"})
                shown = wait_for(lambda: state(c)["lock"]["shown"], 3)
                beside = hc.beside_cover(c.look())
                say(now == "locked" and shown and beside is None, f"{event} in the middle of {stage}: locked at once, with the cover alone: {now}, {beside}")

        # Nor is a frame waited for until its pictures go: here none can be drawn any more.
        if is_card:
            for stage, ends in (("locking", lambda: told_to(c.ctl, {"cmd": "test_lock", "event": "sleep"})), ("opening", lambda: hold(c, None))):
                begins(c, stage, 0.5)
                looked(c, 0.5)
                had = state(c)["move_pictures"]
                told_to(c.ctl, {"cmd": "test_fail_renders", "n": 100000})
                ends()
                at_end = hc.stage_is(c.ctl, "locked" if stage == "locking" else "open")
                left = state(c)["move_pictures"]
                told_to(c.ctl, {"cmd": "test_fail_renders", "n": 0})
                say(had >= 2 and at_end and left == 0, f"{stage}, its pictures go as it ends, with no frame after: {had}, then {left}")

        # As it runs: no more of the desktop from frame to frame, by the clock; and turned round.
        def runs(*orders, until):
            """The strength of the frames, from the first order to the last stage; and how long that took."""
            t0, looks, orders = time.monotonic(), [], list(orders)
            while time.monotonic() - t0 < 6:
                if orders and time.monotonic() - t0 >= orders[0][0]:
                    told_to(c.ctl, {"cmd": orders.pop(0)[1]})
                    last = time.monotonic()
                now = state(c)["lock"]
                looks.append((time.monotonic() - t0, now["seen"]))
                if not orders and now["stage"] == until:
                    return looks, time.monotonic() - last
                time.sleep(0.004)
            raise AssertionError(f"never {until}: {looks[-3:]}")

        def jumps(looks):
            """Where it went on further than it can in the time since the frame before. (That is as long as the
            machine took for it; a look may come a refresh and a half after its frame.)"""
            frames = [looks[0], *(b for a, b in zip(looks, looks[1:]) if a[1] != b[1])]
            return [(round(t1, 3), round(a, 2), round(b, 2)) for (t0, a), (t1, b) in zip(frames, frames[1:]) if abs(b - a) > 6 * (t1 - t0 + 0.025)]
        opens(c)
        done = c.win.p.stdin
        done.write("paced 100000 900\n")
        done.flush()
        looks, took = runs((0, "lock"), until="locked")
        drew = c.win.p.stdout.readline().split()
        v = [s for _, s in looks]
        say(v == sorted(v) and hc.LOCKING_S - 0.05 <= took <= hc.LOCKING_S + hc.LATE_S and not jumps(looks), f"locking takes {took:.2f} s and only goes on, the window drawing ({drew}): {v[::max(1, len(v) // 8)]}, jumps {jumps(looks)}")
        say(drew[:1] == ["done"] and int(drew[1]) >= 10, f"the window draws on behind it: {drew}")
        # (From a frame with the whole cover: the last one of the way there is a hair less.)
        assert wait_for(lambda: state(c)["lock"]["shown"], 3)
        looks, took = runs((0, "unlock"), until="open")
        v = [s for _, s in looks]
        say(v == sorted(v, reverse=True) and hc.OPENING_S - 0.05 <= took <= hc.OPENING_S + hc.LATE_S and not jumps(looks), f"opening takes {took:.2f} s and only goes on: {v[::max(1, len(v) // 8)]}, jumps {jumps(looks)}")
        for first, second, until, at in (("lock", "unlock", "open", 0.25), ("unlock", "lock", "locked", 0.35)):
            (opens if first == "lock" else locks)(c)
            looks, took = runs((0, first), (at, second), until=until)
            v = [s for _, s in looks]
            far = max(v) if first == "lock" else min(v)
            say(0.05 < far < 0.95 and not jumps(looks) and TURNED_S - 0.05 <= took <= TURNED_S + hc.LATE_S,
                f"{first}, and {second} on the way: it turns round where it is and is there {took:.2f} s after: to {far:.2f}, jumps {jumps(looks)}")

        # With no memory for its picture it fades, in the same time, and the way that the screen is drawn stays.
        for scale, way in ((1, "exact"), (1.5, "shrink")):
            told_to(c.ctl, {"cmd": "set_scale", "scale": scale, "way": way})
            W, H = hc.SIZE[0] / scale, hc.SIZE[1] / scale
            time.sleep(0.3)
            w, n = hc.window(c.ctl), c.logged().count("the lock's move: no picture")
            begins(c, "opening", 0.5, refused=True)
            ok, what = judged(c, scale, w, 0.5, False, moves=False)
            said = c.logged().count("the lock's move: no picture") - n
            ways = [o["way"] for o in ask(c.ctl, {"cmd": "scale"})["outputs"]]
            say(ok and said == int(is_card) and ways == [way], f"scale {scale} ({way}), no memory for its picture: it fades where it is, said once: {what}, {said}, {ways}")
            hold(c, None, refused=True)
            assert hc.stage_is(c.ctl, "open")
            _, took = runs((0, "lock"), until="locked")
            say(took <= hc.LOCKING_S + hc.LATE_S, f"scale {scale} ({way}): and it locks in its time: {took:.2f} s")
            opens(c)
        told_to(c.ctl, {"cmd": "set_scale", "scale": 1, "way": "exact"})
        W, H = hc.SIZE

        # Two screens, each by its own scale; and one that comes or goes on the way.
        second = lambda: told_to(c.ctl, {"cmd": "test_screen_add", "width": 1600, "height": 600, "scale": 2})["output"]
        both = second()
        main = next(o["name"] for o in ask(c.ctl, {"cmd": "scale"})["outputs"] if o["name"] != both)
        blue_of = lambda p: p[2]

        def ends(name, width, at):
            """The left end of a screen's desktop, over black: whether it is where it is to be."""
            x = width / 2 * (1 - size_at(at))
            where = edge(looked(c, at, output=name), 300, x, x, blue_of)[0]
            return where is not None and abs(where - x) <= 1.0, where

        begins(c, "opening", 0.5)
        if is_card:
            (ok1, where1), (ok2, where2) = ends(main, 800, 0.5), ends(both, 1600, 0.5)
            say(ok1 and ok2, f"on two screens of two scales the desktop is as large on each: its end at {where1}, {where2}")
        told_to(c.ctl, {"cmd": "test_screen_remove", "output": both})
        n = state(c)["move_pictures"]
        begins(c, "locking", 0.3)
        looked(c, 0.3)
        both = second()
        time.sleep(0.3)
        rows = looked(c, 0.3, output=both)
        high = max(hc.pixel(rows, 400, 300)) - max(hc.COVER)
        say(high <= seen_at(0.3, True) * max(hc.BG) + 3, f"a screen that comes while it locks shows no more of the desktop than the other: {high}")
        hold(c, None)
        ok = hc.stage_is(c.ctl, "locked") and wait_for(lambda: state(c)["lock"]["shown"], 2)
        beside = [hc.beside_cover(c.look(output=name), scale) for name, scale in ((main, 1), (both, 2))]
        say(ok and beside == [None, None], f"and locked is said with the cover on both: {beside}")
        opens(c)
        say(wait_for(lambda: state(c)["move_pictures"] == 0, 2, 0.05), f"open, nothing is held for a move on either: {state(c)['move_pictures']}")
        told_to(c.ctl, {"cmd": "lock"})
        time.sleep(0.3)
        t0 = time.monotonic()
        told_to(c.ctl, {"cmd": "test_screen_remove", "output": both})
        ok = hc.stage_is(c.ctl, "locked") and wait_for(lambda: state(c)["lock"]["shown"], 2)
        took = time.monotonic() - t0
        say(ok and took <= hc.LOCKING_S - 0.3 + hc.LATE_S and n <= 6, f"one that goes while it locks is not waited for, and its pictures go with it: {took:.2f} s, {n}")

    # Another scale in the middle of one, with a blur that needs one picture more for the same reach. (Of its own: a
    # compositor that ended is asked nothing.)
    if is_card:
        with hc.lock_with(renderer, target, rt, "wayland-lock-moves-scale", "right") as c:
            told_to(c.ctl, {"cmd": "set_scale", "scale": 1.05, "way": "exact"})
            begins(c, "locking", 0.95)
            looked(c, 0.95)
            had = state(c)["move_pictures"]
            told_to(c.ctl, {"cmd": "set_scale", "scale": 1.25, "way": "exact"})
            try:
                then = wait_for(lambda: (n := state(c)["move_pictures"]) != had and n, 2, 0.05)
            except (OSError, ValueError):
                then = "it has ended"
            say((had, then) == (4, 5), f"another scale in the middle of a move, whose blur needs a picture more: {had}, then {then}")

    # With less motion it fades, where it is, and is there soon.
    with hc.lock_with(renderer, target, rt, "wayland-lock-moves-reduced", "right", env={"ROUGE_REDUCED_MOTION": "1"}) as c:
        w = hc.window(c.ctl)
        all_ok, said = True, []
        for stage in ("locking", "opening"):
            begins(c, stage, 0.5)
            ok, what = judged(c, 1, w, 0.5, stage == "locking", moves=False)
            all_ok, said = all_ok and ok and state(c)["move_pictures"] == 0, [*said, what]
        say(all_ok, f"with reduced motion the desktop fades where it is, and nothing blurs: {'; '.join(said)}")
        opens(c)
        t0 = time.monotonic()
        told_to(c.ctl, {"cmd": "lock"})
        ok, took = hc.stage_is(c.ctl, "locked"), time.monotonic() - t0
        say(ok and took <= REDUCED_S + 0.4, f"and in {REDUCED_S} s: {took:.2f}")

    # With the program that draws the locked screen: as much of the desktop is seen, whatever becomes of it.
    with hc.lock_draws(renderer, target, rt, "wayland-lock-moves-reduced-drawn", "right", {"ROUGE_REDUCED_MOTION": "1"}) as (c, born):
        d = born()
        t = wait_for(lambda: "stage" in (t := d.answers()) and t, 5)
        say(t and t["moves"] is False, f"nor is the program to move with it: {t}")

    with hc.lock_draws(renderer, target, rt, "wayland-lock-moves-drawn", "right") as (c, born):
        told_to(c.ctl, {"cmd": "test_motion", "x": 1, "y": H - 1})
        w = hc.window(c.ctl)
        inside = beside_the_signs(w)
        d = born()
        d.up()

        def drawn(want=True):
            """Its picture is over the desktop, or is not. (Its blue is, over a red that has none.)"""
            def look():
                if want:
                    d.answers()
                return (hc.pixel(c.look(), *inside)[2] > 50) == want
            return bool(wait_for(look, 5, 0.03))

        def over_window():
            """How much of the window is seen, whatever is over it and over the desktop beside it."""
            rows = c.look()
            return red_of(hc.pixel(rows, *inside)) - red_of(hc.pixel(rows, w["x"] - 30, inside[1]))

        assert wait_for(lambda: d.answers().get("stage") == "open", 5)
        for stage, is_dark in (("locking", True), ("opening", False)):
            hold(c, None)
            if stage == "opening":
                locks(c)
                assert drawn(), "the program's picture is not seen at rest"
            hold(c, 0.5)
            told_to(c.ctl, {"cmd": "lock" if stage == "locking" else "unlock"})
            there = drawn()
            ok, with_it = judged(c, 1, w, 0.5, is_dark, moves=is_card)
            # As one that does not say that nothing is seen through it, with nothing else changed: half of what the
            # cover alone lets through. And again as before.
            d.p("layer-draw one %d %d 2040a0 argb" % hc.SIZE)
            want = seen_at(0.5, is_dark) / 2 * (red_of(RED) - red_of(hc.BG))
            weak = wait_for(lambda: abs(over_window() - want) <= 4, 2, 0.05)
            say(weak, f"{stage}, under a picture that does not say that it is opaque the cover is as strong as alone: {over_window()} (want {want:.0f})")
            d.p("layer-draw one %d %d 2040a0 argb opaque" % hc.SIZE)
            ok = bool(wait_for(lambda: judged(c, 1, w, 0.5, is_dark, moves=is_card)[0], 2, 0.05)) and ok
            if stage == "locking":
                d.p("layer-unmap one")
                gone = drawn(False)
                still, without = judged(c, 1, w, 0.5, is_dark, moves=is_card)
                d.p("layer-map one %d %d 2040a0 argb opaque" % hc.SIZE)
            else:
                os.kill(d.pid, signal.SIGKILL)
                gone = drawn(False)
                still, without = judged(c, 1, w, 0.5, is_dark, moves=is_card)
            say(there and gone and ok and still, f"{stage}, as much of the desktop is seen with the program's picture and once that has gone: {with_it}; {without}")
            if stage == "locking":
                hold(c, None)
                assert wait_for(lambda: d.answers().get("stage") == "locked", 5)
                told_to(c.ctl, {"cmd": "unlock"})
                assert wait_for(lambda: d.answers().get("stage") == "open", 5)
        # One that stands still: by the compositor's clock, and no more of the desktop at any look.
        opens(c)
        d = born()
        d.up()
        assert wait_for(lambda: d.answers().get("stage") == "open", 5)
        os.kill(d.pid, signal.SIGSTOP)
        try:
            t0, highs = time.monotonic(), []
            told_to(c.ctl, {"cmd": "lock"})
            while c.stage() != "locked" and time.monotonic() - t0 < 5:
                highs.append(over_window())
            took = time.monotonic() - t0
            shown = wait_for(lambda: state(c)["lock"]["shown"], 2)
            beside = hc.beside_cover(c.look())
            say(shown and beside is None and took <= hc.LOCKING_S + hc.LATE_S and all(b <= a + 2 for a, b in zip(highs, highs[1:])),
                f"with a program that stands still it locks in {took:.2f} s, with no more of the desktop at any look: {highs[::max(1, len(highs) // 8)]}, {beside}")
            t0 = time.monotonic()
            told_to(c.ctl, {"cmd": "unlock"})
            ok, took = hc.stage_is(c.ctl, "open"), time.monotonic() - t0
            say(ok and took <= hc.OPENING_S + hc.LATE_S, f"and opens in {took:.2f} s")
        finally:
            os.kill(d.pid, signal.SIGCONT)

    # Where a sleep locks the screen there is no move, and the picture that the program has ready is the first of one:
    # not in its place. (With no card there is no such picture: the step lock_line.)
    bus, note, env = hc.as_session(rt)
    BLUE = (32, 64, 160)
    if not is_card:
        # The time that the program has is not longer for the dark that comes while the machine goes to sleep.
        # (A locked screen is dark after 60 seconds, of 50 ms here. Nothing of it depends on the renderer.)
        with hc.lock_draws(renderer, target, rt, "wayland-lock-moves-dark", "right", {**env, "ROUGE_COMPOSITOR_TEST_SCREEN_SECOND_MS": "50"}) as (c, born):
            assert wait_for(lambda: bus.sleep_lines, 5), "the line on a sleep"
            d = born()
            d.up()
            told_to(c.ctl, {"cmd": "lock"})
            assert wait_for(lambda: d.answers().get("stage") == "locked" and state(c)["lock"]["shown"], 5)
            told_to(c.ctl, {"cmd": "test_motion", "x": 1, "y": H - 1})
            t0, is_dark = time.monotonic(), lambda: ask(c.ctl, {"cmd": "test_idle"})["screen"]["is_off"]
            d.answers()
            time.sleep(2.76 - (time.monotonic() - t0))
            is_lit, t0 = not d.told()["rests"], time.monotonic()
            bus.sleeps(True)
            gone = bool(select.select([bus.sleep_lines[-1]], [], [], 2.5)[0])
            took = time.monotonic() - t0
            if not gone:
                # (Seen once, and not in 546 rounds after it. Whether it heard of the sleep is in its log: T3069.)
                print(*(f"  log: {line}" for line in c.logged().splitlines()[-40:]), sep="\n", flush=True)
                print(f"  lines {len(bus.sleep_lines)}, told of the lock {bus.locked}, of nobody {bus.hints}, the sleep at {t0:.2f}", flush=True)
            if is_lit and wait_for(is_dark, 0.15, 0.01):
                say(gone and 0.25 <= took <= 0.44, f"the dark that comes while the machine goes to sleep gives a program that does not come to rest no more time: {took:.2f} s")
            else:
                print(f"UNJUDGED {renderer}: the screen was not to go dark in the time that the sleep gives: {is_lit}, {took:.2f} s", flush=True)
        note.close()
        return
    # (With the piece that says whether less motion is asked for.)
    listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    listener.bind(os.path.join(rt, "desk.sock"))
    listener.listen(1)
    probe = os.path.abspath(os.path.join(target, "examples", "probe-client"))
    pieces = {"desk": f"command = {probe} --connect {rt}/desk.sock\nfeed = yes\narea = edge\n"}
    with listener, hc.lock_draws(renderer, target, rt, "wayland-lock-moves-sleep", "right", env, pieces=pieces) as (c, born):
        desk = hc.ShellProbe(listener)
        told_to(c.ctl, {"cmd": "test_motion", "x": 1, "y": H - 1})
        assert wait_for(lambda: bus.sleep_lines, 5), "the line on a sleep"
        d = born()
        assert wait_for(lambda: d.answers().get("stage") == "open", 5)
        d.up()

        def let_go(within):
            return bool(select.select([bus.sleep_lines[-1]], [], [], within)[0])

        is_its = lambda: hc.close(hc.pixel(c.look(), W // 4, H // 4), BLUE)
        is_cover = lambda: hc.close(hc.pixel(c.look(), W // 4, H // 4), hc.COVER)
        bus.sleeps(True)
        ok = bool(wait_for(lambda: d.told()["stage"] == "locked", 0.2, 0.01)) and d.told()["rests"]
        early, before = let_go(0.02), is_its()
        d.answers()
        say(ok and not early and not before and let_go(0.2) and is_its() and c.stage() == "locked",
            f"a sleep while open: its picture of before is not shown, and the line waits for the one in place: {ok}, {early}, {before}, {c.program()}")
        n = len(bus.sleep_lines)
        bus.sleeps(False)
        assert wait_for(lambda: len(bus.sleep_lines) > n, 3), "the line on the next sleep"
        told_to(c.ctl, {"cmd": "unlock"})
        assert wait_for(lambda: d.answers().get("stage") == "open", 5)
        t0 = time.monotonic()
        bus.sleeps(True)
        gone, took = let_go(2.5), time.monotonic() - t0
        say(gone and 0.25 <= took <= 0.8 and is_cover(), f"which does not come: after {took:.2f} s the line goes, with the cover on the screen: {c.program()}")

        def opened_again():
            n = len(bus.sleep_lines)
            bus.sleeps(False)
            assert wait_for(lambda: len(bus.sleep_lines) > n, 3), "the line on the next sleep"
            told_to(c.ctl, {"cmd": "unlock"})
            assert wait_for(lambda: d.answers().get("stage") == "open", 5)
            assert wait_for(lambda: c.stage() == "open", 5)

        # The cover is on the screen by then, and no other frame is waited for: here none can be drawn.
        opened_again()
        t0 = time.monotonic()
        bus.sleeps(True)
        shown = wait_for(lambda: state(c)["lock"]["shown"], 0.25, 0.01)
        told_to(c.ctl, {"cmd": "test_fail_renders", "n": 100000})
        gone, took = let_go(2.5), time.monotonic() - t0
        told_to(c.ctl, {"cmd": "test_fail_renders", "n": 0})
        say(shown and gone and 0.25 <= took <= 0.8, f"nor is a frame waited for, where the cover is on the screen already: {bool(shown)}, after {took:.2f} s")

        # The order and the word of the sleep in one turn: the program has not heard of the lock before it is over.
        opened_again()
        told, logged = len(d.lines()), len(c.logged())
        busy = threading.Thread(target=ask, args=(c.ctl, {"cmd": "test_stall", "ms": 400}))
        busy.start()
        time.sleep(0.15)
        bus.says_of_session("Lock")
        # (Its thread takes the word of the sleep first where both are there. That it did not is in the log.)
        time.sleep(0.1)
        bus.sleeps(True)
        busy.join()
        ok = bool(wait_for(lambda: d.told()["stage"] == "locked", 1, 0.01)) and d.told()["rests"]
        early, before = let_go(0.02), is_its()
        stages = [l["stage"] for l in d.lines()[told:] if "stage" in l]
        ways = re.findall(r"the lock: (\w+ to \w+)", c.logged()[logged:])
        d.answers()
        say(ok and stages == ["locked"] and ways == ["open to locking", "locking to locked"] and not early and not before and let_go(0.2) and is_its(),
            f"an order and a sleep in one turn: nor is its picture of before shown then: {ok}, {ways}, {stages}, {early}, {before}, {c.program()}")

        # One that came to its place only after the sleep is there: the next sleep does not wait for that again.
        opened_again()
        bus.sleeps(True)
        assert wait_for(lambda: d.told()["stage"] == "locked", 2, 0.01)
        n = len(bus.sleep_lines)
        bus.sleeps(False)
        assert wait_for(lambda: len(bus.sleep_lines) > n and not d.told()["rests"], 3, 0.01), "awake, with a line on the next sleep"
        d.answers()
        assert wait_for(is_its, 3)
        d.p("layer-unmap one")
        assert wait_for(is_cover, 3)
        t0 = time.monotonic()
        bus.sleeps(True)
        gone, took = let_go(2.5), time.monotonic() - t0
        say(gone and took <= 0.2, f"a program in its place that has no picture any more is not waited for at the next sleep: {took:.2f} s")
        d.p("layer-map one %d %d 2040a0 argb opaque" % hc.SIZE)

        # Less motion is asked for while it is open: the picture that it has ready is the first of a move all the same.
        opened_again()
        d.answers()
        desk("feed-write " + b'{"motion":"reduced"}\n'.hex())
        assert wait_for(lambda: d.told()["moves"] is False, 2, 0.01), d.told()
        told_to(c.ctl, {"cmd": "lock"})
        ok = hc.stage_is(c.ctl, "locked") and wait_for(lambda: state(c)["lock"]["shown"], 1, 0.01)
        before = is_cover()
        d.answers()
        say(ok and before and wait_for(is_its, 1), f"less motion, asked for while it is open: nor is the picture of before shown, which was one of a move: {before}, {c.program()}")
    note.close()
