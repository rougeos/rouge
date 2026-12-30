"""A window, or a part of one, stays out of captures (T1139, T2694; capture.rs, rouge_capture_v1):
what each kind of capture shows of a window, by the control socket (`windows`, `leaving`; nothing
captures yet). The mark is a surface's and applies with its commit; a window's is that of its
surfaces, subsurfaces and popups; a dialog follows its window and no window its dialog; what has
gone keeps the mark it had; and the protocol's limits end the client that passes them."""
import math
import os

SECONDS = (6, 6)

KINDS = ("recording", "shared_window", "screenshot", "picked", "kept")
NOT_HIDDEN = dict.fromkeys(KINDS, "as_it_is")
WHOLE = dict(zip(KINDS, ("shape", "nothing", "shape", "as_it_is", "nothing")))


def parts(*rects):
    return dict.fromkeys(KINDS, {"covered": sorted(map(list, rects))})


def of_whole(*rects):
    return dict(WHOLE, picked={"covered": sorted(map(list, rects))})


def step(hc, renderer, target, work):
    rt = os.path.join(work, f"{renderer}-captures")
    os.mkdir(rt, 0o700)
    comp, ctl, cenv, log = hc.start(renderer, target, rt, "captures", {"ROUGE_COMPOSITOR_TEST_INPUT": "1"})
    probes = [hc.Probe(target, cenv)]
    p = probes[0]
    try:
        def says(ok, what):
            hc.check(ok, f"{renderer}: {what} (T2694)")

        def ordered(capture):
            return {k: {"covered": sorted(v["covered"])} if isinstance(v, dict) else v for k, v in capture.items()}

        def window(title="probe"):
            return next(w for w in hc.ask(ctl, {"cmd": "windows"})["windows"] if w["title"] == title)

        def is_now(want, what, title="probe"):
            # A commit is heard of after the client's own roundtrip, a picture after a frame.
            got = hc.wait_for(lambda: ordered(window(title)["capture"]) == want, 3)
            says(got, f"{what}: {window(title)['capture']}")

        def run(*lines):
            for line in lines:
                r = p(line)
                assert r.split()[0] not in ("dead", "(no", "(probe"), (line, r)

        run("toplevel 300 200 3355aa")
        is_now(NOT_HIDDEN, "a window that has said nothing is captured as it is")

        run("capture win set 1")
        is_now(NOT_HIDDEN, "a mark set and not committed changes nothing")
        run("capture win commit")
        is_now(WHOLE, "a window hidden as a whole, by each kind of capture")

        run("capture win set 0 10 20 100 24")
        is_now(WHOLE, "the mark before holds until the commit")
        run("buffer 300 200")
        is_now(parts((10, 20, 100, 24)), "a part, told with a new picture, is covered in every capture")
        run("capture win set 1 10 20 100 24", "capture win commit")
        is_now(of_whole((10, 20, 100, 24)), "a part of a hidden window stays covered when the person picks the window")
        run("capture win set 0 290 190 100 100", "capture win commit")
        is_now(parts((290, 190, 10, 10)), "a part is cut to its surface")
        run("capture win set 0 10 20 100 24", "geometry 5 5 290 190")
        is_now(parts((5, 15, 100, 24)), "parts are told from the window geometry's corner")
        run("geometry 0 0 300 200", "capture win set 0", "capture win commit")
        is_now(NOT_HIDDEN, "no part and not whole: nothing is hidden")

        run("subsurface 30 40 50 30", "capture sub set 0 0 0 10 10", "capture sub commit", "capture win commit")
        is_now(parts((30, 40, 10, 10)), "a subsurface's part is the window's, where the subsurface is")
        run("capture sub set 1", "capture sub commit")
        is_now(parts((30, 40, 50, 30)), "a subsurface hidden as a whole is a part, and hides no window")
        run("capture sub destroy", "capture sub commit", "capture win commit")
        is_now(NOT_HIDDEN, "an object destroyed takes its mark with it at the next commit")

        run("popup 80 50 aa3355")
        x, y = (int(v) for v in p("popup-xy").split())
        run("capture popup set 0 4 4 20 10", "capture popup commit")
        is_now(parts((x + 4, y + 4, 20, 10)), "a popup's part is its window's, where the popup is")
        run("capture popup set 1", "capture popup commit")
        is_now(parts((x, y, 80, 50)), "a popup hidden as a whole is covered, and hides no window")
        run("capture popup set 0", "capture popup commit", "capture win set 1 10 20 100 24", "capture win commit")
        is_now(of_whole((10, 20, 100, 24)), "a popup of a hidden window goes with it")
        run("capture popup set 0 4 4 20 10", "capture popup commit")
        is_now(of_whole((10, 20, 100, 24), (x + 4, y + 4, 20, 10)), "and its parts stay covered when the window is picked")
        run("popup-destroy")
        is_now(of_whole((10, 20, 100, 24)), "a popup's mark goes with its surface")

        run("d open ask 200 120 55aa33 over=main")
        is_now(WHOLE, "a dialog of a hidden window goes with it", "ask")
        run("capture win set 0", "capture win commit")
        is_now(NOT_HIDDEN, "and is captured as it is once the window is", "ask")
        run("capture ask set 1", "capture ask commit")
        is_now(WHOLE, "a dialog hidden by itself", "ask")
        is_now(NOT_HIDDEN, "hides no window above it")
        run("d close ask")

        assert hc.ask(ctl, {"cmd": "hold_leaving", "ms": 20})["ok"]
        run("popup 80 50 aa3355", "popup-exit standard", "capture popup set 0 4 4 20 10", "capture popup commit",
            "capture win set 1", "capture win commit", "frame 1000")
        x, y = (int(v) for v in p("popup-xy").split())
        run("popup-destroy")
        left = hc.wait_for(lambda: hc.ask(ctl, {"cmd": "leaving"})["leaving"]["leaving"], 3)
        says(left and ordered(left[0]["capture"]) == of_whole((x + 4, y + 4, 20, 10)),
             f"a popup that has gone and is still seen keeps its mark and its window's: {left}")
        run("frame 1000", "close")
        gone = hc.wait_for(lambda: hc.ask(ctl, {"cmd": "leaving"})["leaving"]["windows"], 3)
        says(gone and ordered(gone[-1]["capture"]) == of_whole((x + 4, y + 4, 20, 10)),
             f"a window that has closed and is still seen keeps its mark, and its popups': {gone}")
        assert hc.ask(ctl, {"cmd": "hold_leaving", "ms": None})["ok"]

        # The limits, each on a connection of its own.
        def limit(line, what, before=()):
            q = hc.Probe(target, cenv)
            probes.append(q)
            for first in ("toplevel 100 80 888888", *before):
                q(first)
            r = q(line)
            says(r.startswith("dead"), f"{what} ends the client: {r[:80]}")

        most = hc.Probe(target, cenv)
        probes.append(most)
        most("toplevel 100 80 888888")
        r = [most("capture win many 64"), most("capture-many 255")]
        says(r == ["ok", "ok"], f"256 objects and a region of 64 rectangles are taken: {r}")
        limit("capture win many 65", "a region of 65 rectangles")
        limit("capture win set 2", "a whole that is neither 0 nor 1")
        limit("capture win second", "a second object for a surface", before=("capture win set 0",))
        limit("capture-many 257", "257 objects at once")
        says(comp.poll() is None, "and the compositor goes on")
    finally:
        for probe in probes:
            probe.close()
        hc.stop(comp, log)
    drawn_smaller(hc, renderer, target, work)


def drawn_smaller(hc, renderer, target, work):
    """The same for an app drawn at three quarters of its size (app_scale.rs): what it says is in its
    own points, what a capture is told in ours."""
    rt = os.path.join(work, f"{renderer}-captures-smaller")
    os.mkdir(rt, 0o700)
    with open(os.path.join(rt, "rouge-gtk-style"), "w") as f:
        f.write("gtk-4.0\n")
    library = os.path.join(rt, "libgtk-4.so.1")
    with open(library, "wb") as f:
        f.write(b"x" * 4096)
    comp, ctl, cenv, log = hc.start(renderer, target, rt, "captures-smaller", {"ROUGE_COMPOSITOR_TEST_INPUT": "1"})
    p = hc.Probe(target, dict(cenv, PROBE_MAPS=library))
    try:
        def says(ok, what):
            hc.check(ok, f"{renderer}: drawn at three quarters: {what} (T2694)")

        def run(*lines):
            for line in lines:
                r = p(line)
                assert r.split()[0] not in ("dead", "(no", "(probe"), (line, r)

        def ours(*rects):
            """The boxes of the app's rectangles in our points."""
            boxes = []
            for x, y, w, h in rects:
                x0, y0 = math.floor(x * 0.75 + 1e-6), math.floor(y * 0.75 + 1e-6)
                boxes.append([x0, y0, math.ceil((x + w) * 0.75 - 1e-6) - x0, math.ceil((y + h) * 0.75 - 1e-6) - y0])
            return parts(*boxes)

        def ordered(capture):
            return {k: {"covered": sorted(v["covered"])} if isinstance(v, dict) else v for k, v in capture.items()}

        def leaving():
            return hc.ask(ctl, {"cmd": "leaving"})["leaving"]

        def open_menus():
            """A menu and a menu out of it, each with a part hidden; where that is, from the window."""
            run("popup 80 48 aa3355 grab last")
            x, y = (int(v) for v in p("popup-xy").split())
            run("submenu 60 40 33aa55 grab last")
            sx, sy = (int(v) for v in p("popup-xy").split())
            run("popup-exit standard", "popup-exit standard submenu", "capture popup set 0 4 4 20 12", "capture popup commit",
                "capture submenu set 0 8 8 24 16", "capture submenu commit", "capture win commit", "frame 1000")
            return (8, 8, 40, 20), (x + 4, y + 4, 20, 12), (x + sx + 8, y + sy + 8, 24, 16)

        def press():
            w = hc.ask(ctl, {"cmd": "windows"})["windows"][0]
            at = {"x": w["x"] + 150, "y": w["y"] + 120}
            hc.ask(ctl, {"cmd": "test_motion", **at})
            for state in ("press", "release"):
                hc.ask(ctl, {"cmd": "test_button", **at, "state": state})
            run("frame 1000")

        run("toplevel 300 200 3355aa fractional", "geometry 0 0 300 200", "capture win set 0 8 8 40 20", "capture win commit", "frame 1000")
        w = hc.ask(ctl, {"cmd": "windows"})["windows"][0]
        says(w.get("factor") == 0.75, f"its factor: {w.get('factor')}")
        assert hc.ask(ctl, {"cmd": "hold_leaving", "ms": 20})["ok"]

        press()
        want = ours(*open_menus())
        got = hc.wait_for(lambda: ordered(hc.ask(ctl, {"cmd": "windows"})["windows"][0]["capture"]) == want, 3)
        says(got, f"its parts, a menu's and a menu's menu's are covered where they are: {hc.ask(ctl, {'cmd': 'windows'})['windows'][0]['capture']}, want {want}")
        before = leaving()["stats"]["unshown"]
        run("popup-destroy")
        hc.wait_for(lambda: leaving()["stats"]["unshown"] > before, 3)
        now = leaving()
        says(now["stats"]["unshown"] > before and not now["leaving"], f"a menu that closes leaves no picture, so none with a mark: {now['leaving']}")

        press()
        want = ours(*open_menus())
        run("close")
        gone = hc.wait_for(lambda: leaving()["windows"], 3)
        says(gone and ordered(gone[-1]["capture"]) == want,
             f"a window that has closed with its menus keeps each mark where it was: {gone}, want {want}")
    finally:
        p.close()
        hc.stop(comp, log)
