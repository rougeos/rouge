"""A blur that follows what its surface paints: rouge_material_v1's set_tint, the shell's alone
(T2491; blur.rs, `Follow`).

A tint painted at a strength of k, pixel by pixel, has to look as k of the tint at rest and 1 - k of
what is behind it, not blurred. All three are pictures of the screen, so nothing here knows how a blur
is made. Where the computer draws and a blur is slow over something that plays, the next surface has none,
and no surface changes while it is there."""
import os
import socket
import time

SECONDS = (13, 8)  # pixman and gles on a hosted runner, as the check prints them

W, H, X, Y = 300, 200, 40, 30
TINT = 0xD6
LAYER = f"layer glass overlay {W} {H} d6ffffff anchor=tl margin={Y},0,0,{X} keyboard=none"
# Rounding: the picture's opacity, the share, two blends.
NEAR = 4


def step(hc, renderer, target, work):
    say = lambda ok, what: hc.check(ok, f"{renderer}: followed_blur: {what} (T2491)")
    rt = os.path.join(work, f"{renderer}-followed-blur")
    os.mkdir(rt, 0o700)
    path = os.path.join(rt, "probe.sock")
    listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    listener.bind(path)
    listener.listen(4)
    probe = os.path.abspath(os.path.join(target, "examples", "probe-client"))
    comp, ctl, cenv, log = hc.start(renderer, target, rt, f"wayland-followed-blur-{renderer}", {"ROUGE_COMPOSITOR_TEST_INPUT": "1"},
                                    ("--no-shell-folders", "--shell", f"{probe} --connect {path}"))
    app, other = hc.Probe(target, cenv), hc.Probe(target, cenv)
    try:
        shell = hc.ShellProbe(listener)

        def do(*lines):
            for line in lines:
                answer = shell(line)
                assert answer == "ok" or answer.startswith("configured "), f"{line}: {answer}"

        def screen():
            time.sleep(0.2)
            rows = hc.png_rgba(hc.told_to(ctl, {"cmd": "picture", "rect": [X, Y, W, H]})["png"])[2]
            return [[hc.pixel(rows, x, y) for x in range(W)] for y in range(H)]

        def apart(a, b):
            """The most that two pictures differ by, and where."""
            return max((abs(p - q), x, y) for y in range(H) for x in range(W) for p, q in zip(a[y][x], b[y][x]))

        def between(strength):
            """What the screen has to show with the tint painted at `strength(x, y)`."""
            def one(x, y):
                k = strength(x, y)
                return tuple(k * p + (1 - k) * q for p, q in zip(rest[y][x], bare[y][x]))
            return [[one(x, y) for x in range(W)] for y in range(H)]

        app("toplevel 700 460 01808080")
        hc.ask(ctl, {"cmd": "test_motion", "x": hc.SIZE[0] - 1, "y": hc.SIZE[1] - 1})
        assert hc.wait_for(lambda: hc.window(ctl) and not hc.ask(ctl, {"cmd": "leaving"})["leaving"]["windows"], 5)
        time.sleep(0.4)
        bare = screen()
        do("material version 3", LAYER,
           f"material layer:glass rects 0 0 {W} {H} 0", "material layer:glass commit")
        whole = screen()
        do(f"material layer:glass tint {TINT}", "material layer:glass commit")
        rest = screen()
        say(apart(whole, bare)[0] > 60 and apart(rest, whole)[0] <= 1, f"at rest it is the blur that does not follow: {apart(rest, whole)}")
        blurs = lambda: hc.ask(ctl, {"cmd": "material"})["stats"]["blurs"]
        before = blurs()
        # The strength goes from none at one corner to whole at the other, as the probe paints it.
        do(f"layer-draw glass {W} {H} 04ffffff")
        ramp = apart(screen(), between(lambda x, y: TINT * (x + y) // (W + H - 2) / TINT))
        say(ramp[0] <= NEAR, f"where the tint is painted at a part of its strength, the blur is seen at that part: {ramp}")
        for alpha in (0x6B, 0x20):
            do(f"layer-draw glass {W} {H} {alpha:02x}ffffff")
            got = apart(screen(), between(lambda x, y: alpha / TINT))
            say(got[0] <= NEAR, f"painted anew at {alpha} of {TINT}, it is seen so in the next picture: {got}")
        # (03: nothing is painted.)
        do(f"layer-draw glass {W} {H} 03ffffff")
        got = apart(screen(), bare)
        say(got[0] == 0, f"where nothing is painted, nothing is blurred: {got}")
        do(f"layer-draw glass {W} {H} d6ffffff")
        got = apart(screen(), rest)
        say(got[0] <= 1 and blurs() == before, f"and at rest again it is as before, with no blur made for any of it: {got}, {blurs() - before} blurs")
        # (None of these is judged slow, on whatever computer.)
        hc.told_to(ctl, {"cmd": "set_material", "on": True, "freeze": "off"})
        # Its cut is held beside the blur, on the CPU with a share for each pixel, and goes with it.
        stats = lambda: hc.ask(ctl, {"cmd": "material"})["stats"]
        held = lambda: (lambda s: s["bytes"] - s["working_bytes"])(stats())
        followed = held()
        do("material layer:glass tint 0", "material layer:glass commit")
        screen()
        more, own = followed - held(), W * H * (5 if renderer == "pixman" else 4)
        say(more == own, f"told no tint, it lets go of its cut: {more} bytes of {own}")
        # Painted weakly, so that a blur of something else would show.
        paint = f"layer-draw glass {W} {H} 40ffffff"
        app("repaint xrgb ff101010")
        do("material layer:glass tint 96", paint)
        dark = screen()
        do("material layer:glass tint 0", "material layer:glass commit")
        before = blurs()
        app("repaint xrgb fff0f0f0")
        assert hc.wait_for(lambda: blurs() > before, 5)
        do("material layer:glass tint 96", "material layer:glass commit")
        got = screen()
        do(paint)
        light = screen()
        say(apart(got, light)[0] <= 1 and apart(light, dark)[0] > 60, f"told again, over another window, it is of what is there now: {apart(got, light)}, {apart(light, dark)}")
        app("damages 1 700x460 1")
        do(paint)
        one = screen()
        parts = f"0 0 {W} 50 0 0 {H - 50} {W} 50 0"
        do(f"material layer:glass rects {parts}", "material layer:glass commit")
        got = screen()
        do(paint)
        two = screen()
        say(apart(got, two)[0] <= 1 and apart(two, one)[0] > 20, f"other parts in the same box: it is of those at once: {apart(got, two)}, {apart(two, one)}")
        do(f"material layer:glass rects 0 0 {W} {H} 0", paint)

        def failing(color):
            """Every blur fails from a change behind it on. Its pictures once one has failed, how many of
            them while the blur is not off yet (three frames), and the one without a blur."""
            hc.told_to(ctl, {"cmd": "set_material", "on": True, "fail": True, "retry_ms": 200})
            before, seen, on = stats()["failed"], [], 0
            app(f"repaint xrgb {color}")
            end = time.monotonic() + 2
            while time.monotonic() < end and hc.ask(ctl, {"cmd": "material"})["drawn"]:
                has_failed = stats()["failed"] > before
                png = hc.told_to(ctl, {"cmd": "picture", "rect": [X, Y, W, H]})["png"]
                if has_failed:
                    seen.append(png)
                    on += hc.ask(ctl, {"cmd": "material"})["drawn"]
            without = screen()
            hc.told_to(ctl, {"cmd": "set_material", "on": True, "fail": False})
            assert hc.wait_for(lambda: hc.ask(ctl, {"cmd": "material"})["drawn"], 10)
            pictures = [hc.png_rgba(png)[2] for png in seen]
            return [apart([[hc.pixel(rows, x, y) for x in range(W)] for y in range(H)], without) for rows in pictures], on

        for color in ("ff101010", "fff0f0f0") * 4:
            got, on = failing(color)
            if on:
                break
        say(on > 0 and max(got)[0] <= 1, f"where its blur fails, no older one is seen: {on} pictures while it does, {got}")
        app("damages 1 700x460 1")
        do(f"material layer:glass tint {TINT}", f"layer-draw glass {W} {H} d6ffffff")
        if renderer == "pixman":
            # Where a blur takes long, which the check says (`freeze`): a hosted computer may be fast. The
            # window behind draws the same picture again each time.
            mode = lambda freeze: hc.ask(ctl, {"cmd": "set_material", "on": True, "freeze": freeze})
            sharp = [[tuple(TINT + (255 - TINT) * v / 255 for v in bare[y][x]) for x in range(W)] for y in range(H)]

            def another():
                """The surface goes, and another comes."""
                do("material layer:glass destroy", "layer-destroy glass", LAYER, "material layer:glass rects 0 0 65536 65536 0",
                   f"material layer:glass tint {TINT}", "material layer:glass commit")
                return screen()

            mode("on")
            for _ in range(7):
                app("damages 1 700x460 1")
                time.sleep(0.15)
            got, next_one = apart(screen(), rest), apart(another(), rest)
            say(got[0] <= 1 and next_one[0] <= 1, f"a slow one is there over what changes now and then, and the next one is: {got}, {next_one}")
            mode("off")
            app.p.stdin.write("damages 1 700x460 1 100000\n")
            app.p.stdin.flush()
            time.sleep(0.5)
            got, next_one = apart(screen(), rest), apart(another(), rest)
            say(got[0] <= 1 and next_one[0] <= 1, f"a fast one over something that plays, and the next one: {got}, {next_one}")
            time.sleep(0.3)
            mode("on")
            time.sleep(0.3)
            got = apart(screen(), rest)
            say(got[0] <= 1, f"a slow one that is there keeps its blur over something that plays: {got}")
            next_one, before = apart(another(), sharp), blurs()
            time.sleep(0.3)
            say(next_one[0] <= 2 and blurs() == before, f"the next one has the tint alone: {next_one}, {blurs() - before} blurs")
            mode("auto")
            next_one = apart(another(), sharp)
            say(next_one[0] <= 2, f"and so has each one after: {next_one}")
        do("material layer:glass tint 0", "material layer:glass commit", f"layer-draw glass {W} {H} 20ffffff")
        got = apart(screen(), between(lambda x, y: 0x20 / TINT))
        say(got[0] > 40, f"told no tint, the blur is whole wherever it is told: {got}")
        # Who may ask, and for what.
        other("material version 3")
        other("toplevel 200 120 ccffffff")
        answer = other(f"material win tint {TINT}")
        say(answer.startswith("dead") and "error 4 " in answer, f"an app is refused it: {answer}")
        answer = shell("material layer:glass tint 256")
        say(answer.startswith("dead") and "error 3 " in answer, f"a tint past whole is refused: {answer}")
    finally:
        app.p.kill()  # (It may still be drawing, and would read no word to end.)
        app.close()
        other.close()
        hc.stop(comp, log)
        listener.close()
