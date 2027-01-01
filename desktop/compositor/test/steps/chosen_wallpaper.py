"""The picture that a person has chosen as the wallpaper (T1528; chosen.rs, wallpaper.rs), with a
program in the picture helper's place that speaks its protocol (os/docs/picture-helper.md). A
picture's red and green say where in the original a pixel is from, and its blue which picture it
is: so one that is stretched, cropped elsewhere or in another order of colors is seen as such.

A change is a fade (T2930), which `hold_wallpaper` holds at one point of it.

Each of these is a fault that was put back and seen here:
1. a picture of another size stretched to the screen and not cropped;
2. one cropped from its top left corner;
3. red and blue exchanged;
4. the tint left at the gradient's color;
5. the last part of a picture not waited for: a frame with the old and the new;
6. a picture given to the renderer in one piece;
7. an answer that is a byte short, a byte too long, of another size, or of a helper that then fails;
8. a picture that failed asked for again;
9. a name in the file that leads out of the copies' folder;
10. the picture asked for only as the desktop is seen;
11. the sign-in screen that reads a person's choice;
12. a helper that hangs, waited for though something else is chosen;
13. a picture kept that no screen has the size of;
14. a second picture for a second screen of the same size;
15. a new picture that is no new element of the scene;
16. the memory of a picture kept after a change;
17. the tint of a main screen that has gone;
18. a picture that failed while the file named another, of which nobody is told;
19. pictures of sizes that have gone kept for as long as another is made;
20. the picture that stands in for a size that failed, let go of;
21. the time without a picture counted from a choice that was given up.

What this cannot try, and an image's test has to: the picture helper itself, with its sandbox."""

import contextlib
import json
import os
import re
import sys
import time

SECONDS = (85, 85)

# A file is a JSON object that says how it is answered. (No f-string: its own braces stay.)
STAND_IN = """#!PYTHON -I
import json, os, sys, time
asked = json.loads(os.pread(0, 4096, 0))
w, h = map(int, sys.argv[sys.argv.index("--fill") + 1].split("x"))
note = lambda *what: os.write(os.open(NOTED, os.O_WRONLY | os.O_APPEND | os.O_CREAT, 0o600), (json.dumps(what) + "\\n").encode())
note("asked", asked["blue"], [w, h], sys.argv[1:], sorted(set(os.environ) - {"LC_CTYPE"}), os.getpid())
time.sleep(asked.get("wait", 0))
if "error" in asked or asked.get("fails_at") == [w, h]:
    print(json.dumps({"protocol": 1, "error": asked.get("error", "damaged"), "detail": "of the file"}))
    sys.exit(1)
W0, H0 = asked["size"]
by = max(w / W0, h / H0)
red = bytes(int(255 * ((x + 0.5 - w / 2) / by + W0 / 2) / W0) for x in range(w))
row = bytearray(bytes([0, 0, asked["blue"], 255]) * w)
row[0::4] = red
out = []
for y in range(h):
    row[1::4] = bytes([int(255 * ((y + 0.5 - h / 2) / by + H0 / 2) / H0)]) * w
    if asked.get("clear") and y < h // 2:
        out.append(bytes([255, 0, 0, 0]) * w)
    else:
        out.append(bytes(row))
says = {"protocol": 1, "kind": "png", "width": w, "height": h, "color": "srgb", **asked.get("says", {})}
out = json.dumps(says).encode() + b"\\n" + b"".join(out)
cut = asked.get("cut", 0)
out = out[:-cut] if cut > 0 else out + bytes(-cut)
try:
    sys.stdout.buffer.write(out)
    sys.stdout.buffer.flush()
except BrokenPipeError:
    os._exit(5)
note("done", asked["blue"])
os._exit(asked.get("exit", 0))
"""

GRADIENT = ((0x3d, 0x4a, 0x5c), (0x5b, 0x4a, 0x6b), (0x8a, 0x6a, 0x52))


def cover_of(size, w, h):
    """Where a pixel of `w` by `h` that a picture of `size` covers is in that picture."""
    by = max(w / size[0], h / size[1])
    return lambda x, y: ((x + 0.5 - w / 2) / by + size[0] / 2, (y + 0.5 - h / 2) / by + size[1] / 2)


def step(hc, renderer, target, work):
    rt = os.path.join(work, renderer + "-chosen-wallpaper")
    os.mkdir(rt, 0o700)
    helper, noted = os.path.join(rt, "picture-helper"), os.path.join(rt, "noted")
    with open(helper, "w") as f:
        f.write(STAND_IN.replace("PYTHON", os.path.realpath(sys.executable)).replace("NOTED", repr(noted)))
    os.chmod(helper, 0o700)
    W, H = hc.SIZE
    # Wider than the screen: its left and right are cut away.
    WIDE = (1600, 700)
    names = iter(range(0x18a5, 0xffff))
    say = lambda ok, what: hc.check(bool(ok), f"{renderer}: {what} (T1528)")

    class Desk:
        """A compositor with a folder of settings of its own."""

        def __init__(self, name, env=None, args=(), first=None):
            self.folder = os.path.join(rt, name)
            self.copies = os.path.join(self.folder, "wallpapers")
            os.makedirs(self.copies)
            if os.path.exists(noted):
                os.unlink(noted)
            if first is not None:
                self.choose(**first)
            self.log = os.path.join(rt, f"wayland-{name}.log")
            env = {"ROUGE_COMPOSITOR_TEST_INPUT": "1", "ROUGE_SHORTCUT_KEY_FOLDER": self.folder,
                   "ROUGE_COMPOSITOR_TEST_PICTURE_HELPER": helper, **(env or {})}
            self.comp, self.ctl, self.cenv, self.out = hc.start(
                renderer, target, rt, f"wayland-{name}", env, ("--no-shell-folders", *args), plain=False, corners=False)

        def __enter__(self):
            return self

        def __exit__(self, *_):
            hc.stop(self.comp, self.out)

        def write(self, text):
            path = os.path.join(self.folder, "wallpaper.json")
            with open(path + ".new", "w") as f:
                f.write(text)
            os.rename(path + ".new", path)

        def choose(self, blue, size=WIDE, is_there=True, **more):
            name = f"{next(names):016x}"
            if is_there:
                with open(os.path.join(self.copies, name), "w") as f:
                    json.dump({"blue": blue, "size": size, **more}, f)
            self.write(json.dumps({"picture": name}))
            return name

        def do(self, cmd, **more):
            return hc.told_to(self.ctl, {"cmd": cmd, **more})

        def wall(self):
            return self.do("wallpaper")["wallpaper"]

        def until(self, pred, timeout=8):
            """The wallpaper's report once `pred` holds of it and no fade goes on, or None."""
            return hc.wait_for(lambda: (w := self.wall()) and w["fading"] is None and not w["next"] and pred(w) and w, timeout, 0.02)

        def rows(self, output=None, rect=None):
            more = {k: v for k, v in (("output", output), ("rect", rect)) if v is not None}
            return hc.png_rgba(self.do("picture", **more)["png"])

        def notes(self, kind="asked"):
            if not os.path.exists(noted):
                return []
            with open(noted) as f:
                return [n for n in map(json.loads, f) if n[0] == kind]

        def logged(self, text):
            with open(self.log, errors="replace") as f:
                return f.read().count(text)

    def gradient(x, y, w, h):
        t = (x + 0.5) / w + (y + 0.5) / h
        i = 0 if t < 1 else 1
        return tuple(a + (b - a) * (t - i) for a, b in zip(GRADIENT[i], GRADIENT[i + 1]))

    def picture(blue, size=WIDE, via=None):
        """What a pixel shows of a picture; `via`: made at that size, and covering this one."""
        def want(x, y, w, h):
            if via:
                x, y = (v - 0.5 for v in cover_of(via, w, h)(x, y))
                w, h = via
            sx, sy = cover_of(size, w, h)(x, y)
            return 255 * sx / size[0], 255 * sy / size[1], blue
        return want

    def off(desk, want, output=None):
        """The largest difference from `want` over a screen, a pixel in 13 each way and its edges,
        but where the pointer is."""
        w, h, rows = desk.rows(output)
        worst = (0, None, None)
        for y in [*range(0, h, 13), h - 1]:
            for x in [*range(0, w, 13), w - 1]:
                if x >= w - 128 and y < 200:
                    continue
                got = hc.pixel(rows, x, y)
                worst = max(worst, (round(max(abs(a - b) for a, b in zip(got, want(x, y, w, h))), 1), (x, y), got), key=lambda v: v[0])
        return worst

    def mean(want, w, h):
        linear = lambda v: v / 12.92 if v <= 0.04045 else ((v + 0.055) / 1.055) ** 2.4
        encoded = lambda v: v * 12.92 if v <= 0.0031308 else 1.055 * v ** (1 / 2.4) - 0.055
        seen = [want(x, y, w, h) for y in range(0, h, 7) for x in range(0, w, 7)]
        return tuple(round(encoded(sum(linear(c[k] / 255) for c in seen) / len(seen)) * 255) for k in range(3))

    def rgb(text):
        return tuple(bytes.fromhex((text or "#000000")[1:]))

    def park(desk, scale=1):
        desk.do("test_motion", x=(W - 60) / scale, y=40 / scale)

    # 1. Chosen before the session's start, at every scale and both ways.
    for n, (scale, way) in enumerate(((1, None), (1.25, None), (2, None), (1.25, "shrink"))):
        name = f"at {scale}{' (shrink)' if way else ''}"
        args = (*(("--scale", str(scale)) if scale != 1 else ()), *(("--scale-way", way) if way else ()))
        with Desk(f"start{n}", args=args, first={"blue": 40}) as d:
            w = d.until(lambda w: w["shows"] == "picture")
            park(d, scale)
            time.sleep(0.3)
            e = off(d, picture(40))
            say(w and e[0] <= (3 if way else 1.6), f"{name}: the chosen picture covers the screen, its middle kept: largest difference {e}, {w}")
            w, asked = d.wall(), d.notes()
            px = [W, H] if not way else w["size"]
            say(w["size"] == px and w["pictures"] == [px] and (not way or px[0] > W) and [a[1:] for a in asked] == [
                [40, px, ["--fill", f"{px[0]}x{px[1]}", "--kinds", "jpeg,png,webp,avif,jxl,tiff,bmp,gif"], [], asked[0][5]]],
                f"{name}: it was asked for once, at the pass's own pixels, with nothing of our environment: {w['size']}, {asked}")
            color, tint = rgb(w["color"]), rgb(d.do("material")["tint"])
            want = mean(picture(40), W, H)
            say(hc.close(color, want, 2) and tint == color, f"{name}: windows are tinted by its mean {want}: {color}, {tint}")
            before = hc.frames(d.ctl)
            time.sleep(0.5)
            say(hc.frames(d.ctl) == before, f"{name}: at rest nothing is drawn: {hc.frames(d.ctl) - before} frames")
            if scale != 1:
                continue

            # 2. Screens: one of the same size shares it, one of another has its own once it has come.
            same = d.do("test_screen_add", width=W, height=H)["output"]
            time.sleep(0.5)
            e, w = off(d, picture(40), same), d.wall()
            say(e[0] <= 1.6 and w["pictures"] == [[W, H]] and len(d.notes()) == 1, f"a second screen of the same size shows the same one, made once: {e}, {w['pictures']}, {len(d.notes())} asked")
            d.choose(90, wait=0)
            say(d.until(lambda w: w["loads"] == 2), f"another is chosen: {d.wall()}")
            time.sleep(0.2)
            e = off(d, picture(90)), off(d, picture(90), same)
            say(max(e)[0] <= 1.6, f"and both screens have it: {e}")
            d.do("test_screen_remove", output=same)
            slow = d.choose(140, wait=0.7)
            d.until(lambda w: w["loads"] == 3)
            tall = d.do("test_screen_add", width=600, height=900)["output"]
            hc.wait_for(lambda: len(d.notes()) == 4, 3, 0.02)
            time.sleep(0.2)
            w, e = d.wall(), off(d, picture(140, via=(W, H)), tall)
            say(w["loads"] == 3 and e[0] <= 4, f"a screen of another shape shows the middle of the one there is, until its own has come: {e}, {w['pictures']}")
            w = d.until(lambda w: w["loads"] == 4)
            time.sleep(0.2)
            e = off(d, picture(140), tall), off(d, picture(140))
            say(w and w["pictures"] == [[W, H], [600, 900]] and max(e)[0] <= 1.6, f"then each has its own: {e}, {w and w['pictures']}")
            say(hc.close(rgb(d.wall()["color"]), mean(picture(140), W, H), 2), f"and the tint is the main screen's: {d.wall()['color']}")
            d.do("test_screen_remove", output=tall)
            say(d.until(lambda w: w["pictures"] == [[W, H]], 2), f"the screen gone, so is its picture: {d.wall()['pictures']}")

            # 3. A material's blur is of the picture behind it. (By the blue, which is the same all over
            # a picture: a blur also makes colors stronger. The window is a quarter black over it.)
            d.choose(230)
            d.until(lambda w: w["loads"] == 5)
            pr = hc.Probe(target, d.cenv)
            try:
                pr("toplevel 500 400 40000000")
                win = hc.wait_for(lambda: hc.window(d.ctl))
                pr("material win rects 0 0 500 400 0")
                pr("material win commit")
                seen = lambda: hc.pixel(d.rows()[2], win["x"] + 250, win["y"] + 100)
                ok = hc.wait_for(lambda: seen()[2] > 150, 3)
                blurs, got = d.do("material")["stats"]["blurs"], seen()
                say(ok and blurs > 0, f"a material in a window blurs it: blue of 230 is seen as {got}, {blurs} blurs")
                d.choose(20)
                d.until(lambda w: w["loads"] == 6)
                ok = hc.wait_for(lambda: seen()[2] < 40, 3)
                say(ok and d.do("material")["stats"]["blurs"] > blurs, f"and blurs the next one after a change: blue of 20 is seen as {seen()}")
            finally:
                pr.close()
            hc.wait_for(lambda: not hc.ask(d.ctl, {"cmd": "leaving"})["leaving"]["windows"], 3)

            # 4. Another scale keeps it the exact way.
            asked = len(d.notes())
            d.do("set_scale", scale=2)
            park(d, 2)
            time.sleep(0.4)
            e = off(d, picture(20))
            say(e[0] <= 1.6 and len(d.notes()) == asked, f"another scale the exact way keeps the picture: {e}, {len(d.notes()) - asked} asked")

    # The main screen goes, and another is it, with a picture of its own shape.
    with Desk("main", first={"blue": 140}) as d:
        d.until(lambda w: w["loads"] == 1)
        d.do("test_screen_add", width=600, height=900)
        d.until(lambda w: w["loads"] == 2)
        before = rgb(d.wall()["color"])
        d.do("test_screen_remove", output="HEADLESS-1")
        w = d.until(lambda w: w["pictures"] == [[600, 900]], 3)
        got, want = rgb(d.wall()["color"]), mean(picture(140), 600, 900)
        say(w and hc.close(before, mean(picture(140), W, H), 2) and hc.close(got, want, 2) and not hc.close(before, want, 2) and rgb(d.do("material")["tint"]) == got,
            f"the main screen gone, the tint is that of the one that is it now, {want}: {before}, then {got}")

    # Sizes that come and go while pictures are made.
    with Desk("sizes", first={"blue": 140, "wait": 0.6, "fails_at": [440, 500]}) as d:
        def add(w, h, asked):
            name = d.do("test_screen_add", width=w, height=h)["output"]
            hc.wait_for(lambda: len(d.notes()) == asked, 8, 0.02)
            return name
        d.until(lambda w: w["loads"] == 1)
        first = add(400, 300, 2)
        add(420, 300, 3)
        d.do("test_screen_remove", output=first)
        d.do("test_screen_add", width=440, height=300)
        w = d.until(lambda w: w["loads"] == 3)
        say(w and w["pictures"] == [[W, H], [420, 300]], f"a size that goes while another's picture is made takes its own with it: {w and w['pictures']}")
        d.until(lambda w: w["loads"] == 4)
        d.do("test_screen_set", output="HEADLESS-1", width=440, height=500)
        d.do("test_motion", x=440 - 60, y=40)
        w = d.until(lambda w: w["failures"] == 1)
        time.sleep(0.4)
        now, e = d.wall(), off(d, picture(140, via=(W, H)), "HEADLESS-1")
        say(w and now["pictures"] == [[W, H], [420, 300], [440, 300]] and e[0] <= 4 and len(d.notes()) == 5, f"one that fails for a size leaves the one shown there, and is not asked for again: {e}, {now}, {len(d.notes())} asked")
        got = rgb(now["color"])
        say(hc.close(got, mean(picture(140), W, H), 2) and rgb(d.do("material")["tint"]) == got, f"whose mean is the tint: {got}")

    # What the file says is heard late here. The choice fails while the file names another, and nobody hears of that one.
    with Desk("back", env={"ROUGE_COMPOSITOR_TEST_SHORTCUT_KEY_MS": "1500"}) as d:
        def fails_unheard(blue, then=None):
            asked = len(d.notes())
            name = d.choose(blue, error="damaged", wait=0.3)
            hc.wait_for(lambda: len(d.notes()) > asked, 8, 0.02)
            # The helper has read it by now, so this is for the next time it is asked for.
            if then:
                with open(os.path.join(d.copies, name), "w") as f:
                    json.dump(then, f)
            d.write(json.dumps({"picture": "00000000000000b2"}))
            time.sleep(0.6)
            return name
        d.write(json.dumps({"picture": fails_unheard(40, {"blue": 40, "size": WIDE})}))
        w = d.until(lambda w: w["loads"] == 1)
        time.sleep(0.2)
        say(w and w["failures"] == 0 and hc.pixel(d.rows()[2], 5, 5)[2] == 40, f"the file back at a choice that has failed meanwhile: it is made after all: {d.wall()}")
        time.sleep(1.8)
        fails_unheard(90)
        d.write('{"pic')
        w = d.until(lambda w: w["failures"] == 1)
        time.sleep(0.2)
        say(w and w["shows"] == "picture" and hc.pixel(d.rows()[2], 5, 5)[2] == 40 and d.logged("the chosen picture is not shown") == 1,
            f"or a file that cannot be taken: the one shown stays, said once: {d.wall()}")

    # 5. A change, looked at while the renderer is given the parts, on a screen of eight.
    big = (2560, 1600)
    with Desk("change", env={"ROUGE_COMPOSITOR_TEST_WALLPAPER_PART_MS": "60"}, args=("--size", f"{big[0]}x{big[1]}"), first={"blue": 40}) as d:
        d.until(lambda w: w["loads"] == 1)
        time.sleep(0.2)
        parts = d.wall()["parts"]
        say(parts == 8, f"a picture of 16 MB goes to the renderer in 8 parts: {parts}")
        pr = hc.Probe(target, d.cenv)
        try:
            # A window that draws at each of its callbacks: frames go on all the while.
            pr("toplevel 200 150 3355aa")
            pr.p.stdin.write("damages 1 16 32 1000000\n")
            pr.p.stdin.flush()
            time.sleep(0.3)
            drawn = hc.frames(d.ctl)
            d.choose(200)
            looks, end = [], time.monotonic() + 15
            while time.monotonic() < end and (not looks or looks[-1] != [200]):
                # A column of the whole height, left of the window: one blue all the way down, of the
                # old picture, of the new one or between them, and never a picture's part.
                column = d.rows(rect=[100, 0, 1, big[1]])[2]
                looks.append(sorted({hc.pixel(column, 0, y)[2] for y in range(big[1])}))
                if d.wall()["parts"] - parts < 8:
                    say(looks[-1] == [40], f"the old picture stays untouched until the new one is on the card: {looks[-1]}")
            during = d.wall()["parts"] - parts
            blues = [look[0] for look in looks]
            say(all(len(look) == 1 and 40 <= look[0] <= 200 for look in looks) and blues == sorted(blues) and blues[-1] == 200 and during == 8,
                f"each frame has one blue all the way down, from the old to the new: {[l for i, l in enumerate(looks) if not i or l != looks[i - 1]]}, {len(looks)} looks, {during} parts")
            say(hc.frames(d.ctl) - drawn > 8, f"and a window goes on drawing meanwhile: {hc.frames(d.ctl) - drawn} frames")
        finally:
            pr.close()

    # The same with no pause made for the check, and a screen with refreshes of its own: no frame waits.
    with Desk("pace", env={"ROUGE_COMPOSITOR_TEST_FLIPS": "1"}, first={"blue": 40}) as d:
        d.until(lambda w: w["loads"] == 1)
        pr = hc.Probe(target, d.cenv)
        try:
            pr("toplevel 200 150 3355aa")
            pr.p.stdin.write("damages 1 16 32 1000000\n")
            pr.p.stdin.flush()
            time.sleep(1)

            def gaps(what):
                last = d.do("frames")["frames"]["recent"][-1][0]
                what()
                times = [t for t, _ in d.do("frames")["frames"]["recent"] if t >= last]
                return [b - a for a, b in zip(times, times[1:])]
            still = gaps(lambda: time.sleep(0.8))
            changed = gaps(lambda: (d.choose(200), d.until(lambda w: w["loads"] == 2), time.sleep(0.1)))
            w = d.wall()
            print(f"MEASURE {renderer}: a change of {W}x{H}: the longest part {w['part_ms']:.2f} ms, made in {w['load_ms']:.0f} ms, the longest wait for a "
                  f"frame {max(changed, default=0):.1f} ms, with no change {max(still, default=0):.1f} ms (T1528)", flush=True)
            say(w["loads"] == 2 and len(changed) >= 5 and max(changed) < max(2.5 * 1000 / 60, max(still, default=0) + 4),
                f"a change makes no frame late: the longest wait {max(changed, default=0):.1f} ms of {len(changed)}, {max(still, default=0):.1f} ms before")
        finally:
            pr.close()

    # A 4K screen's picture is 33 MB. Ours goes back to the system as soon as the renderer has it. The
    # renderer is in our process here. Left to itself the C library keeps one or two of pixman's pictures
    # for the next one, by what small pieces came to lie between them (mallopt(3), M_MMAP_THRESHOLD): here
    # each goes back as it is let go of, so that what is seen is what somebody holds. OpenGL ES on the
    # processor lets go of the ones before it some changes later, so it is not judged.
    with Desk("memory", env={"MALLOC_MMAP_THRESHOLD_": str(4 << 20)}, args=("--size", "3840x2160")) as d:
        def held():
            with open(f"/proc/{d.comp.pid}/status") as f:
                return round(int(next(l for l in f if l.startswith("RssAnon:")).split()[1]) / 1024)
        time.sleep(1)
        gradients, sizes = held(), []
        for n in range(10):
            d.choose(20 + 20 * n)
            d.until(lambda w: w["loads"] == 1 + n)
            time.sleep(0.3)
            sizes.append(held())
        w = d.wall()
        print(f"MEASURE {renderer}: 3840x2160: our memory with the gradient {gradients} MB, after each of ten choices {sizes} MB; "
              f"the longest part {w['part_ms']:.2f} ms (T1528)", flush=True)
        say(w["loads"] == 10 and w["fades"] == 10 and w["old"] == 0 and (renderer == "gles" or max(sizes) - gradients < 16), f"after a change no picture is held but the renderer's own: {gradients} MB, then {sizes}, {w}")
        # What a frame costs: at rest nothing is drawn, and each frame of a fade is all of the screen.
        since = d.do("frames")["frames"]["recent"][-1][0]
        d.choose(230)
        d.until(lambda w: w["loads"] == 11)
        costs = [us / 1000 for t, us in d.do("frames")["frames"]["recent"] if t > since]
        print(f"MEASURE {renderer}: 3840x2160: the frames of a fade took {[round(c, 1) for c in costs]} ms (T2930)", flush=True)

    # 6. What cannot be shown: the gradient, said once, asked for once.
    with Desk("failures", first={"blue": 40}) as d:
        d.until(lambda w: w["loads"] == 1)
        park(d)
        failed, given = 0, []
        for what, how in (
            ("an error of the helper's", {"error": "damaged"}),
            ("a byte less than a picture", {"cut": 1}),
            ("a byte more than a picture", {"cut": -1}),
            ("another size", {"says": {"width": W // 2, "height": H * 2}}),
            ("another protocol", {"says": {"protocol": 2}}),
            ("another color space", {"says": {"color": "p3"}}),
            ("a first line too long", {"says": {"kind": "x" * 2000}}),
            ("a failure after a whole picture", {"exit": 3}),
            ("a copy that is not there", {"is_there": False}),
        ):
            asked = len(d.notes())
            given.append(d.choose(77, **how))
            failed += 1
            w = d.until(lambda w: w["failures"] == failed)
            time.sleep(0.2)
            e, now = off(d, picture(40)), d.wall()
            say(w and e[0] <= 1.6 and now["shows"] == "picture" and now["fades"] == 0 and hc.close(rgb(now["color"]), mean(picture(40), W, H), 2),
                f"{what}: the picture there was stays, and its tint: {e}, {now}")
            say(now["failures"] == failed and len(d.notes()) - asked == (0 if "is_there" in how else 1), f"{what}: not asked for again: {len(d.notes()) - asked} asked, {now['failures'] - failed} more failures")
        say(d.logged("the chosen picture is not shown") == failed, f"each is said once in the log: {d.logged('the chosen picture is not shown')} for {failed}")
        say(not any(d.logged(name) for name in given), "and no line names a copy")
        say(d.logged("of the file") == 0, "nor has what the helper says of the file")

        # 7. The file: what is not a copy's name changes nothing.
        loads = d.wall()["loads"]
        d.choose(120)
        d.until(lambda w: w["loads"] == loads + 1)
        with open(os.path.join(d.folder, "elsewhere"), "w") as f:
            json.dump({"blue": 10, "size": WIDE}, f)
        for text in ('{"picture":"../elsewhere"}', json.dumps({"picture": os.path.join(d.folder, "elsewhere")}), '{"picture":".."}', '{"picture":7}', '{"pic', "[]"):
            asked = len(d.notes())
            d.write(text)
            time.sleep(0.4)
            say(d.wall()["shows"] == "picture" and len(d.notes()) == asked and hc.pixel(d.rows()[2], 5, 5)[2] == 120, f"a file with {text[:14]} changes nothing: {len(d.notes()) - asked} asked")
        d.write("{}")
        w = d.until(lambda w: w["shows"] == "gradient")
        time.sleep(0.2)
        e = off(d, gradient)
        say(w and e[0] <= 1.6, f"a file with no picture is the gradient: {e}")

        # 8. Clear parts show the gradient.
        d.choose(120, clear=True)
        d.until(lambda w: w["shows"] == "picture")
        time.sleep(0.2)
        e = off(d, lambda x, y, w, h: gradient(x, y, w, h) if y < h // 2 else picture(120)(x, y, w, h))
        say(e[0] <= 1.6, f"where a picture is clear, the gradient is seen: {e}")

        # 9. The newest choice, over one whose helper does not answer.
        d.choose(50, wait=60)
        hung = hc.wait_for(lambda: (n := d.notes()) and n[-1][1] == 50 and n[-1][5], 5, 0.02)
        from_ = time.monotonic()
        loads = d.wall()["loads"]
        d.choose(60)
        w = d.until(lambda w: w["loads"] == loads + 1)
        took = time.monotonic() - from_
        gone = hc.wait_for(lambda: not os.path.exists(f"/proc/{hung}"), 2)
        say(hung and w and took < 3 and gone and hc.pixel(d.rows()[2], 5, 5)[2] == 60, f"another choice ends a helper that hangs: shown after {took:.1f} s, its process gone: {gone}")
        say(d.comp.poll() is None, "and the desktop goes on")

    # 10. Chosen while the screen is locked, as at a session's start: made, not shown, and there when it opens.
    cover = (15, 15, 18)

    def is_covered(d):
        """Beside the lock's field and its padlock."""
        w, h, rows = d.rows()
        return all(hc.close(hc.pixel(rows, x, y), cover, 3) for x in range(0, w, 61) for y in (3, h // 5, h - h // 5, h - 4))

    @contextlib.contextmanager
    def locked(name):
        with Desk(name, args=("--start", "open")) as d:
            park(d)
            d.do("lock")
            say(hc.stage_is(d.ctl, "locked") and d.wall()["loads"] == 0, f"locked, with nothing chosen yet (set-up): {hc.lock_state(d.ctl)['stage']}")
            yield d

    with locked("locked") as d:
        before = d.rows()
        d.choose(40)
        w = d.until(lambda w: w["loads"] == 1)
        time.sleep(0.2)
        say(w and w["fades"] == 0 and is_covered(d) and d.rows() == before, f"locked, a picture is made and nothing of it is seen, not by a pixel: {is_covered(d)}, {d.rows() == before}, {d.wall()}")
        d.do("unlock")
        at = 100, H - 100  # (Not at an edge: the picture comes from smaller, and blurred.)
        seen, end = [], time.monotonic() + 5
        while time.monotonic() < end and hc.lock_state(d.ctl)["stage"] != "open":
            seen.append(hc.pixel(d.rows(rect=[*at, 1, 1])[2], 0, 0))
        # (The last frame of the move can still be the one that is read.)
        hc.wait_for(lambda: off(d, picture(40))[0] <= 1.6, 1)
        e = off(d, picture(40))
        say(e[0] <= 1.6 and d.logged("before its picture") == 0, f"it opens on the picture: {seen[::max(1, len(seen) // 5)]}, then {e}")
        # Each is the cover over the picture, by one share and with the picture as large as the move has it then (T2220):
        # none has the gradient.
        def mix(share):
            size = 1 - 0.06 * share if renderer == "gles" else 1
            x, y = ((v + 0.5 - whole / 2) / size + whole / 2 - 0.5 for v, whole in zip(at, (W, H)))
            return [a * share + b * (1 - share) for a, b in zip(cover, picture(40)(x, y, W, H))]
        mixes = [mix(i / 200) for i in range(201)]
        odd = [p for p in seen if not any(hc.close(p, m, 4) for m in mixes)]
        say(len(seen) >= 3 and not odd, f"no frame of the opening has the gradient: {odd[:3]} of {len(seen)}")

    with locked("late") as d:
        d.choose(40, wait=2.5)
        d.do("unlock")
        opened, w = hc.stage_is(d.ctl, "open"), d.wall()
        say(opened and w["loads"] == 0 and w["shows"] == "gradient", f"the opening does not wait for a slow one: {opened}, {w['shows']}")
        d.until(lambda w: w["loads"] == 1)
        time.sleep(0.2)
        said, e = d.logged("before its picture"), off(d, picture(40))
        say(e[0] <= 1.6 and said == 1, f"which then comes, and the log says how late: {e}, {said}")

    with locked("given-up") as d:
        d.choose(10, wait=60)
        d.do("unlock")
        opened = hc.stage_is(d.ctl, "open")
        d.write("{}")
        time.sleep(1.5)
        d.choose(40)
        w = d.until(lambda w: w["loads"] == 1)
        with open(d.log, errors="replace") as f:
            late = [int(ms) for ms in re.findall(r"was shown (\d+) ms before its picture", f.read())]
        say(opened and w and not [ms for ms in late if ms > 1000], f"one that was given up for the gradient is not what the next is late by: {late} ms")

    fades(hc, renderer, say, Desk, picture, off, mean, rgb, park, gradient, target)

    # 11. Nothing has given a permission to open this one.
    os.mkdir(os.path.join(rt, "credentials"), 0o700)
    nobody = {"CREDENTIALS_DIRECTORY": os.path.join(rt, "credentials"), "XDG_SESSION_CLASS": "greeter"}
    with Desk("greeter", env=nobody, args=("--start", "locked"), first={"blue": 40}) as d:
        time.sleep(1.5)
        w = d.wall()
        say(d.notes() == [] and w["loads"] == 0 and w["shows"] == "gradient" and not re.search("a picture is chosen", open(d.log, errors="replace").read()),
            f"the sign-in screen reads no choice: {d.notes()}, {w}")


def between(a, b, share):
    """What is seen of `b` over `a` at that share of it."""
    return lambda x, y, w, h: [p + (q - p) * share for p, q in zip(a(x, y, w, h), b(x, y, w, h))]


def fades(hc, renderer, say, Desk, picture, off, mean, rgb, park, gradient, target):
    """T2930: another choice fades in over the one before."""
    W, H = hc.SIZE
    # Of another shape than the screen's own pictures, so that red and green tell the two apart too.
    TALL = (700, 1600)

    def held(d, ms):
        d.do("hold_wallpaper", ms=ms)

    def half(d, **more):
        """Another is chosen and its fade held in the middle: the share of the new one."""
        held(d, 53)
        name = d.choose(**more)
        w = hc.wait_for(lambda: (w := d.wall())["fading"] is not None and 0.3 < w["fading"] < 0.7 and w, 5, 0.02)
        time.sleep(0.2)
        say(w, f"a fade held in its middle: {d.wall()}")
        return w["fading"] if w else 0.5

    with Desk("fade", first={"blue": 40}) as d:
        w = d.until(lambda w: w["loads"] == 1)
        park(d)
        say(w and w["fades"] == 0, f"the session's first is shown with no fade: {w}")
        second = d.do("test_screen_add", width=600, height=900)["output"]
        d.until(lambda w: w["loads"] == 2)
        share = half(d, blue=200, size=TALL)
        a, b = picture(40), picture(200, TALL)
        e = off(d, between(a, b, share)), off(d, between(a, b, share), second)
        say(max(e)[0] <= 3, f"in the middle each screen holds both, at {share:.2f} of the new one: {e}")
        color = rgb(d.wall()["color"])
        want = tuple(p + (q - p) * share for p, q in zip(mean(a, W, H), mean(b, W, H)))
        say(hc.close(color, want, 3) and rgb(d.do("material")["tint"]) == color, f"and the tint is between the two: {color} for {want}")
        # Two more chosen in the middle of it: what is seen does not move, one waits, the last.
        seen = d.rows()
        d.choose(90)
        d.choose(140)
        hc.wait_for(lambda: d.wall()["next"] == 2, 5, 0.02)
        time.sleep(0.3)
        w = d.wall()
        say(d.rows() == seen and w["next"] == 2 and w["fades"] == 1, f"chosen again in the middle, nothing jumps, and one picture waits for each screen: {w}")
        held(d, None)
        w = d.until(lambda w: w["fades"] == 2)
        time.sleep(0.2)
        e = off(d, picture(140)), off(d, picture(140), second)
        say(w and w["old"] == 0 and max(e)[0] <= 1.6, f"the fade over, the last chosen fades in, and none of the others is left: {e}, {w}")
        before = hc.frames(d.ctl)
        time.sleep(0.6)
        say(hc.frames(d.ctl) == before, f"at rest again nothing is drawn: {hc.frames(d.ctl) - before} frames")
        d.do("test_screen_remove", output=second)

        # Three quick choices, watched: none holds neither.
        for blue in (60, 100, 180):
            d.choose(blue)
        seen, end = [], time.monotonic() + 8
        while time.monotonic() < end and (not seen or seen[-1] != 180 or d.wall()["fading"] is not None):
            seen.append(hc.pixel(d.rows(rect=[5, 5, 1, 1])[2], 0, 0)[2])
        say(seen and seen[-1] == 180 and all(60 <= v <= 180 for v in seen), f"three quick choices end on the last, each look between two of them: {seen[::max(1, len(seen) // 12)]}")

        # A blur behind a material goes with it, and the fade's last step is what is there after.
        pr = hc.Probe(target, d.cenv)
        try:
            pr("toplevel 500 400 40000000")
            win = hc.wait_for(lambda: hc.window(d.ctl))
            pr("material win rects 0 0 500 400 0")
            pr("material win commit")
            at = win["x"] + 250, win["y"] + 100
            seen_at = lambda: hc.pixel(d.rows()[2], *at)[2]
            hc.wait_for(lambda: seen_at() > 120, 3)
            d.choose(20)
            d.until(lambda w: seen_at() < 40)
            dark = seen_at()
            half(d, blue=240)
            mid = seen_at()
            held(d, None)
            d.until(lambda w: seen_at() > 120)
            light = seen_at()
            say(dark + 20 < mid < light - 20, f"a material's blur is between the two in the middle: {dark}, {mid}, {light}")
            held(d, 270)
            d.choose(220)
            hc.wait_for(lambda: (d.wall()["fading"] or 0) > 0.99, 5, 0.02)
            time.sleep(0.5)
            last = d.rows()[2]
            held(d, None)
            d.until(lambda w: True)
            time.sleep(0.5)
            after = d.rows()[2]
            # Over the sharp picture a level at most. A blur makes colors stronger, and so the level that
            # a blend may round to (OpenGL ES on the processor: 4 seen on x86_64): 5 there.
            def worst(is_blurred):
                inside = lambda x, y: win["x"] - 1 <= x <= win["x"] + 500 and win["y"] - 1 <= y <= win["y"] + 400
                return max(abs(p - q) for y, (a, b) in enumerate(zip(last, after)) for i, (p, q) in enumerate(zip(a, b)) if inside(i // 4, y) == is_blurred)
            say(worst(False) <= 1 and worst(True) <= 5, f"and in the fade's last step the screen, blur and all, is as after it: off by {worst(False)} beside the window and {worst(True)} in its blur")
        finally:
            pr.close()
        hc.wait_for(lambda: not hc.ask(d.ctl, {"cmd": "leaving"})["leaving"]["windows"], 3)

        # A window over the whole screen: the change takes its place with no fade.
        had = d.wall()["fades"]
        pr = hc.Probe(target, d.cenv)
        try:
            pr("toplevel 200 150 3355aa")
            pr("fullscreen on")
            pr("frame 500")
            time.sleep(0.4)
            loads = d.wall()["loads"]
            d.choose(90)
            w = d.until(lambda w: w["loads"] == loads + 1)
            say(w and w["fades"] == had, f"under a window over the whole screen there is no fade: {w}")
        finally:
            pr.close()

    # From the gradient of the frames' own, and back to it.
    with Desk("from-gradient") as d:
        park(d)
        time.sleep(0.5)
        share = half(d, blue=200)
        e = off(d, between(gradient, picture(200), share))
        say(e[0] <= 3, f"from the gradient to a picture: {e}")
        held(d, None)
        d.until(lambda w: w["loads"] == 1)
        held(d, 53)
        d.write("{}")
        w = hc.wait_for(lambda: (w := d.wall())["fading"] is not None and 0.3 < w["fading"] < 0.7 and w, 5, 0.02)
        time.sleep(0.2)
        e = off(d, between(picture(200), gradient, w["fading"] if w else 0.5))
        say(w and e[0] <= 3, f"and from a picture to the gradient: {e}")

    with Desk("reduced", env={"ROUGE_REDUCED_MOTION": "1"}, first={"blue": 40}) as d:
        d.until(lambda w: w["loads"] == 1)
        blue = lambda: hc.pixel(d.rows(rect=[5, 5, 1, 1])[2], 0, 0)[2]
        # `loads`: the renderer has the picture. The frame that shows it is drawn after that, at the
        # next refresh, and a look is the last frame drawn: till then it is the session's gradient.
        first = hc.wait_for(lambda: blue() == 40, 3, 0.02)
        d.choose(200)
        seen, end = [], time.monotonic() + 5
        while time.monotonic() < end and (not seen or seen[-1] != 200):
            seen.append(blue())
            if seen[-1] not in (40, 200) and hc.PICTURES[0] and seen.count(seen[-1]) == 1:
                # (The same frame still, if no other was drawn since: a look is the last one drawn.)
                with open(os.path.join(hc.PICTURES[0], f"wallpaper-reduced-{renderer}-{seen[-1]}.png"), "wb") as f:
                    f.write(d.do("picture")["png"])
        order = [v for i, v in enumerate(seen) if not i or v != seen[i - 1]]
        say(first and seen and seen[-1] == 200 and set(seen) <= {40, 200} and d.wall()["fades"] == 0, f"with reduced motion it is the old or the new, at once: {order} in {len(seen)} looks, {d.wall()}")
