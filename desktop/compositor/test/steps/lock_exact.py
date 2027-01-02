"""The locked screen at an exact size (D285, T3204; scale.rs, `lock_scale`): on a 13.3 inch 2560x1600
panel, which is 1440x900, what draws the locked screen is told to draw at 2 as a window is, and its picture
is on the screen pixel for pixel as a window's with the same picture is: shrunk once. Through a change of
size while locked, nothing of the desktop is seen at any step.

The check is the program that draws the locked screen. Written before the change: a compositor without it
tells that program 213/120, and its picture is drawn at 2556x1598 and enlarged."""
import os
import time

SECONDS = (25, 40)

PX = (2560, 1600)
# The desktop's corners are rounded, and the lock's are not: these are not compared.
CORNER = 64


def step(hc, renderer, target, work):
    rt = os.path.join(work, renderer + "-lock-exact")
    home = os.path.join(rt, "home")
    os.makedirs(os.path.join(home, "config"), mode=0o700)
    os.chmod(rt, 0o700)
    say = lambda ok, what: hc.check(bool(ok), f"{renderer}: the locked screen at an exact size: {what} (T3204)")
    right = "vexqjypzwkbm"
    args = ("--size", f"{PX[0]}x{PX[1]}", "--physical-size", "286x179", "--internal")
    surface = "layer one overlay 0 0 3355aa anchor=tlbr screen=0 opaque fractional"

    def differs(a, b):
        """How many pixels differ by more than 2 in a channel, away from the corners."""
        n = 0
        for y, (ra, rb) in enumerate(zip(a, b)):
            ra, rb = bytes(ra), bytes(rb)
            if ra == rb:
                continue
            for x in range(PX[0]):
                if (x < CORNER or x >= PX[0] - CORNER) and (y < CORNER or y >= PX[1] - CORNER):
                    continue
                if any(abs(ra[x * 4 + i] - rb[x * 4 + i]) > 2 for i in range(3)):
                    n += 1
        return n

    def greens(rows):
        """Pixels of the window's color, which nothing of the lock has."""
        green = bytes((0, 255, 0, 255))
        return sum(bytes(r).count(green) for r in rows)

    with hc.lock_draws(renderer, target, rt, "wayland-lock-exact", right, {"HOME": home}, more=args) as (c, born):
        d = born()
        o = lambda: hc.ask(c.ctl, {"cmd": "scale"})["outputs"][0]
        say(o()["logical"] == [1440, 900], f"the panel is 1440x900: {o()['logical']}")
        hc.told_to(c.ctl, {"cmd": "test_motion", "x": 1439, "y": 899})
        # The picture to be met: a window with the same pattern over the whole screen.
        win = hc.Probe(target, c.cenv)
        try:
            win("toplevel 600 400 3355aa fullscreen fractional")
            hc.wait_for(lambda: win("scale-told") == "buffer 2 fractional 240", 3)
            time.sleep(1.0)
            wanted = c.look()

            def drawn():
                """The program's surface, made anew at the size and scale there are now."""
                d.p("layer-destroy one")
                d.p(surface)
                hc.wait_for(lambda: d.answers().get("stage") == "locked", 3, 0.02)
                return d.p("scale-told")

            hc.wait_for(lambda: d.told().get("stage") == "open", 5, 0.02)
            win("repaint xrgb ff00ff00")
            time.sleep(0.5)
            say(greens(c.look()) > 1_000_000, f"the window is seen while the screen is open: {greens(c.look())}")
            hc.told_to(c.ctl, {"cmd": "lock"})
            assert hc.stage_is(c.ctl, "locked"), "it does not lock"
            hc.wait_for(lambda: d.answers().get("stage") == "locked", 3, 0.02)
            d.p(surface)
            told = d.p("scale-told")

            def met():
                d.answers()
                return differs(c.look(), wanted) == 0

            say(told == "buffer 2 fractional 240", f"its program is told to draw at 2, as a window is: {told}")
            ok = hc.wait_for(met, 5, 0.2)
            say(ok, f"its picture is on the screen pixel for pixel as a window's is: {0 if ok else differs(c.look(), wanted)} pixels differ")

            # A change of size while locked: before the program has drawn for it, and after.
            seen = []
            for size in ([1280, 800], [1680, 1050], "default"):
                req = {"scale": size} if size == "default" else {"logical": size}
                hc.told_to(c.ctl, {"cmd": "set_scale", **req})
                for _ in range(4):
                    seen.append(greens(c.look()))
                    d.answers()
                told = drawn()
                for _ in range(4):
                    d.answers()
                    seen.append(greens(c.look()))
                say(told == "buffer 2 fractional 240", f"at {o()['logical']} it is told to draw at 2 again: {told}")
            say(not any(seen), f"nothing of the window is seen, before or after the program draws for a size: {seen}")
            ok = hc.wait_for(met, 5, 0.2)
            say(ok, f"back at 1440x900 from a whole scale, its picture is the window's pixel for pixel: {0 if ok else differs(c.look(), wanted)} differ")
            # Locked from a desktop drawn sharp, at a whole scale and with no picture that has to be
            # smoothed: the size changed under the lock is smoothed all the same.
            win.close()
            hc.told_to(c.ctl, {"cmd": "unlock"})
            assert hc.stage_is(c.ctl, "open"), "it does not open"
            hc.told_to(c.ctl, {"cmd": "set_scale", "scale": 2})
            time.sleep(0.5)
            c.look()
            hc.told_to(c.ctl, {"cmd": "lock"})
            assert hc.stage_is(c.ctl, "locked"), "it does not lock"
            hc.told_to(c.ctl, {"cmd": "set_scale", "scale": "default"})
            told = drawn()
            ok = hc.wait_for(met, 5, 0.2)
            say(ok and told == "buffer 2 fractional 240",
                f"locked from a sharp desktop, then 1440x900: its picture is still shrunk smoothly, pixel for pixel: {0 if ok else differs(c.look(), wanted)} differ ({told})")
        finally:
            win.close()
