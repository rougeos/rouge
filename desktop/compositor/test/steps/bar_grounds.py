"""What the bar the compositor draws is behind its buttons: our own windows' material, by
the code that draws theirs (blur.rs, fill.rs). Over plain colors, so that each picture is known:
the fill of our windows over the blur, light and dark, tinted; the blur of what is behind the
window, with nothing of the window itself (its content, its shadow); in every frame with no blur
there (failing, past the caps, where an app's own material goes first) the same over the wallpaper's
even color (T1608), and with the blur off the opaque tone;
the rounded corners, and square ones maximized; and one kept picture at rest (T828)."""
import math
import os
import socket
import time

SECONDS = (23, 25)  # pixman and gles on a hosted runner, as the check prints them


def step(hc, renderer, target, work):
    BG, CONTENT = (0x40, 0x70, 0xa0), "e02020"
    BAR = hc.FRAME_BAR
    probe_bin = os.path.abspath(os.path.join(target, "examples", "probe-client"))
    size0 = hc.SIZE

    def run_at(scale):
        name = f"{renderer} s{scale}"
        rt = os.path.join(work, f"{renderer}-bars-s{scale}")
        os.mkdir(rt, 0o700)
        sock = os.path.join(rt, "probe.sock")
        listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
        listener.bind(sock)
        listener.listen(2)
        hc.SIZE = (round(size0[0] * scale), round(size0[1] * scale))
        try:
            comp, ctl, cenv, log = hc.start(renderer, target, rt, f"{renderer}-bars-s{scale}", {"ROUGE_COMPOSITOR_TEST_INPUT": "1"},
                                         ("--no-shell-folders", "--scale", str(scale), "--shell", f"{probe_bin} --connect {sock}"))
        finally:
            hc.SIZE = size0
        probes = []

        def windows():
            return hc.ask(ctl, {"cmd": "windows"})["windows"]

        def new(cmd, *then):
            pr = hc.Probe(target, cenv)
            probes.append(pr)
            before = {w["id"] for w in windows()}
            pr("material version 2")
            pr(cmd)
            wid = hc.wait_for(lambda: next((w["id"] for w in windows() if w["id"] not in before and w["mapped"]), None), 5)
            for c in then:
                pr(c)
            pr("frame 500")
            return pr, wid

        def gone(pr):
            pr.close()
            probes.remove(pr)

        def byid(i):
            return next(w for w in windows() if w["id"] == i)

        def rows():
            return hc.png_rgba(hc.ask(ctl, {"cmd": "picture"}, timeout=30)["png"])[2]

        def at(r, x, y):
            return hc.pixel(r, round(x * scale), round(y * scale))

        def becomes(x, y, want, timeout=3, tol=3):
            got = [None]

            def ok():
                got[0] = at(rows(), x, y)
                return hc.close(got[0], want, tol)
            hc.wait_for(ok, timeout, 0.1)
            return hc.close(got[0], want, tol), got[0]

        def stats():
            return hc.ask(ctl, {"cmd": "material"})["stats"]

        def material(**how):
            hc.ask(ctl, dict({"cmd": "set_material", "on": True}, **how))

        framed = "decoration server"
        light, dark = hc.bar_ground(BG), hc.bar_ground(BG, dark=True)
        # (No wallpaper here: the plain color there is then.)
        even = hc.bar_ground()
        try:
            bg = hc.ShellProbe(listener)
            bg("layer wall background 0 0 %02x%02x%02x anchor=tblr" % BG)
            hc.ask(ctl, {"cmd": "test_motion", "x": 1, "y": 1})
            p, wid = new(f"toplevel 300 200 {CONTENT}", framed)
            w = byid(wid)
            x, y, wd = w["x"], w["y"], w["width"]
            # Past the buttons, and no title: there is no painter here.
            mid = (x + 200, y - BAR // 2)
            ok, got = becomes(*mid, light)
            hc.check(ok, f"{name}: the bar is our windows' material over the blur of the desktop: {got}, want {light} (ground)")
            # Every pixel of its last row and of its sides under the curve, beside the content and
            # the shadow: neither is in its blur. (The light line is on the outermost pixels.)
            r = rows()
            edge = math.ceil(scale)
            last = round(y * scale) - 1
            off = [i for i in range(round(x * scale) + edge, round((x + wd) * scale) - edge) if not hc.close(hc.pixel(r, i, last), light, 3)]
            sides = [hc.pixel(r, i, round((y - 4) * scale)) for i in (round(x * scale) + edge, round((x + wd) * scale) - 1 - edge)]
            hc.check(not off and all(hc.close(c, light, 3) for c in sides),
                  f"{name}: right over the content and beside the shadow it is the same, neither of them in its blur: {len(off)} pixels of its last row differ, first {off[:3]}, its sides {sides} (backdrop)")
            corners = [at(r, x + 1, y - BAR + 1), at(r, x + wd - 2, y - BAR + 1)]
            hc.check(not any(hc.close(c, light, 12) for c in corners), f"{name}: its top corners are cut by the window's outline: {corners} (corners)")
            # In the appearance the window says.
            p("shape appearance 1")
            p("shape commit")
            ok, got = becomes(*mid, dark)
            hc.check(ok, f"{name}: dark on a window that says it is dark: {got}, want {dark} (dark)")
            material(on=False)
            ok, got = becomes(*mid, hc.BAR_OPAQUE_DARK)
            hc.check(ok, f"{name}: with the blur off, dark's opaque tone: {got} (off)")
            p("shape appearance 0")
            p("shape commit")
            ok, got = becomes(*mid, hc.BAR_OPAQUE)
            hc.check(ok, f"{name}: and light's: {got} (off)")
            material()
            ok, got = becomes(*mid, light)
            hc.check(ok, f"{name}: the blur on again, the material's: {got} (off)")
            # Tinted as every window's fill is.
            hc.ask(ctl, {"cmd": "set_tint", "color": "#ba6047"})
            want = hc.over("d6ffeae1", hc.saturate(BG))
            ok, got = becomes(*mid, want)
            hc.check(ok, f"{name}: tinted by the wallpaper's color as our windows are: {got}, want {want} (tint)")
            hc.ask(ctl, {"cmd": "set_tint", "color": None})
            becomes(*mid, light)

            # At rest: frames that change nothing behind the bar make no blur, and draw none of it.
            s0, f0 = stats(), hc.frames(ctl)
            for i in range(6):
                hc.ask(ctl, {"cmd": "test_motion", "x": 1 + 3 * i, "y": 1})
                p("frame 500")
            s1, drawn = stats(), hc.frames(ctl) - f0
            hc.check(drawn >= 4 and s1["blurs"] == s0["blurs"] and s1["kept"] == 1,
                  f"{name}: {drawn} frames that change nothing behind the bar: {s1['blurs'] - s0['blurs']} blurs, {s1['kept']} picture kept (rest)")

            # What is behind the window is what shows: a window under it, and its own content not.
            q, under = new("toplevel 700 400 2060c0", framed)
            f, front = new(f"toplevel 200 100 {CONTENT}", framed)
            u, v = byid(under), byid(front)
            over_window = hc.bar_ground((0x20, 0x60, 0xc0))
            inside = u["x"] + 60 < v["x"] and u["x"] + u["width"] - 60 > v["x"] + v["width"] and u["y"] + 60 < v["y"] - BAR and u["y"] + u["height"] - 60 > v["y"]
            ok, got = becomes(v["x"] + 100, v["y"] - BAR // 2, over_window)
            hc.check(ok and inside, f"{name}: over another window, the blur of that one: {got}, want {over_window}; well inside it {inside} (behind)")
            s0 = stats()
            hc.check(s0["materials"] == 3 and s0["admitted"] == s0["kept"] == 2, f"{name}: three bars, one of them covered, two blurs: {s0['materials']}, {s0['admitted']} (behind)")
            gone(f)
            gone(q)
            becomes(*mid, light)

            # Failing: never the material's color over a sharp desktop, in any frame. It is over the even
            # color until the blur is off, which clients are told.
            seen = set()
            material(fail=True, retry_ms=300)
            hc.ask(ctl, {"cmd": "bench", "frames": 1, "reblur": True}, timeout=60)
            for _ in range(4):
                seen.add(at(rows(), *mid))
                time.sleep(0.05)
            bad = [c for c in seen if not (hc.close(c, hc.BAR_OPAQUE) or hc.close(c, even) or hc.close(c, light, 3))]
            ok, got = becomes(*mid, hc.BAR_OPAQUE)
            hc.check(ok and not bad, f"{name}: every blur failing, the opaque tone: {got}, seen {sorted(seen)} (failing)")
            material(fail=False)
            ok, got = becomes(*mid, light, timeout=8)
            hc.check(ok, f"{name}: and the material's when it comes back: {got} (failing)")

            # Past the caps: 32 apps' own materials, with this window in front of them all and with
            # the keyboard. They have their blur, and the bar the even tone, frame after frame.
            # (It is moved to the top left first: they open from the middle on, out from under it.)
            for code in (29, 125):
                hc.ask(ctl, {"cmd": "test_key", "code": code, "state": "press"})
            hc.ask(ctl, {"cmd": "test_drag", "x": x + 150, "y": y + 100, "to_x": 170, "to_y": 150})
            for code in (125, 29):
                hc.ask(ctl, {"cmd": "test_key", "code": code, "state": "release"})
            w = byid(wid)
            x, y = w["x"], w["y"]
            mid = (x + 200, y - BAR // 2)
            ok, got = becomes(*mid, light)
            hc.check(ok and x + wd < 370, f"{name}: moved to {x}, {y}, the same: {got} (caps)")
            for k in range(32):
                new("toplevel 40 30 03000000", "material win rects 0 0 40 30 0", "material win fill ffffffcc", "material win commit")
                if k == 30:
                    # One place is left: the bar has it.
                    hc.ask(ctl, {"cmd": "test_click", "x": x + 150, "y": y + 100})
                    ok, got = becomes(*mid, light)
                    st = stats()
                    hc.check(ok and st["materials"] == 32 and st["admitted"] == 32,
                          f"{name}: 31 apps' materials and a bar: {st['admitted']} blurs of {st['materials']}, the bar's too: {got} (caps)")
            hc.ask(ctl, {"cmd": "test_click", "x": x + 150, "y": y + 100})
            hc.wait_for(lambda: stats()["materials"] == 33, 5)
            ok, got = becomes(*mid, even)
            s0, f0 = stats(), hc.frames(ctl)
            for i in range(4):
                hc.ask(ctl, {"cmd": "test_motion", "x": 1 + 3 * i, "y": 1})
                p("frame 500")
            s1 = stats()
            hc.check(ok and byid(wid)["focused"] and s1["materials"] == 33 and s1["admitted"] == 32 and s1["kept"] == 32,
                  f"{name}: 32 apps' materials and a bar in front of them: {s1['admitted']} blurs of {s1['materials']}, the bar without: {got} (caps)")
            hc.check(hc.frames(ctl) - f0 >= 3 and s1["blurs"] == s0["blurs"], f"{name}: and nothing is blurred again for it at rest: {s1['blurs'] - s0['blurs']} (caps)")
            # One that goes while its bar has no blur: as it fades, the bar is still the even tone.
            q, qid = new(f"toplevel 160 80 {CONTENT} server")
            v = byid(qid)
            its = (v["x"] + 110, v["y"] - BAR // 2)
            ok, got = becomes(*its, even)
            hc.ask(ctl, {"cmd": "hold_leaving", "ms": 0})
            q("close")
            # (What is read first may be the frame before it went.)
            time.sleep(0.3)
            left, after = len(hc.ask(ctl, {"cmd": "leaving"})["leaving"]["windows"]), at(rows(), *its)
            hc.check(ok and left == 1 and hc.close(after, even), f"{name}: one that goes with no blur behind its bar: {got}, then as it leaves {after} ({left} leaving) (caps)")
            hc.ask(ctl, {"cmd": "hold_leaving", "ms": None})
            gone(q)
            for pr in [v for v in probes if v is not p]:
                gone(pr)
            ok, got = becomes(*mid, light)
            hc.check(ok, f"{name}: the others gone, the material's again: {got} (caps)")

            # Maximized: to the output's corners, which are the window's own here and not the desktop's.
            hc.no_corners(ctl)
            p("maximize")
            p("frame 500")
            hc.wait_for(lambda: byid(wid)["maximized"], 3)
            ok, got = becomes(size0[0] - 2, 1, light)
            hc.check(ok and hc.close(at(rows(), 1, 1), light, 3), f"{name}: maximized, it is square: {got} (maximized)")
        finally:
            for pr in list(probes):
                pr.close()
            hc.stop(comp, log)

    for scale in (1, 1.5):
        run_at(scale)
