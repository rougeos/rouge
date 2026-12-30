"""T2550: two fingers from the touchpad's right edge open the column beside the desktop, and two to the
right, wherever the pointer is and wherever they began, close it (T2761; edge_swipe.rs). The piece is told what the key that goes to what waits tells it with
nothing waiting, and no app gets anything of such a scroll, not even its end; every other scroll is the
app's as ever. Where the fingers were is what the scroll of the check says."""
import json
import os
import socket
import time

SECONDS = (8, 9)

END = 300


def step(hc, renderer, target, work):
    rt = os.path.join(work, f"{renderer}-edge-swipe")
    folder = os.path.join(rt, "shell.d")
    os.mkdir(rt, 0o700)
    os.mkdir(folder)
    probe = os.path.abspath(os.path.join(target, "examples", "probe-client"))
    path = os.path.join(rt, "desk.sock")
    listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    listener.bind(path)
    listener.listen(4)
    with open(os.path.join(folder, "desk.shell"), "w") as f:
        f.write(f"command = {probe} --connect {path}\nfeed = yes\nbanners = banners\narea = column\n")
    comp, ctl, cenv, log = hc.start(renderer, target, rt, "edge-swipe", {"ROUGE_COMPOSITOR_TEST_INPUT": "1"}, ("--shell-folders", folder))
    probes = []

    def do(cmd, **words):
        r = hc.ask(ctl, {"cmd": cmd, **words})
        assert r["ok"], (cmd, words, r)
        return r

    def lines():
        time.sleep(0.04)  # a state line waits 16 ms after the one before
        r = desk("feed")
        return [json.loads(x) for x in json.loads(r)["lines"]] if r.startswith("{") else []

    def asked():
        return sum(line.get("waiting") == "nothing" for line in lines())

    def area():
        return next((line["area"] for line in reversed(lines()) if "area" in line), {})

    def scrolled():
        """Across, down and the stops that the window got."""
        words = window("scrolled").split()
        return float(words[1]), float(words[2]), int(words[4])

    clock = [1_000_000]

    def two_fingers(dx, dy=0, **pad):
        """A scroll and its lift. What the window got of it, and how often the piece was asked to open."""
        window("scrolled-reset")
        before = asked()
        clock[0] += 1_000_000
        for n in range(6):
            # Times of the check's own: the same movement is then the same amounts to an app.
            do("test_scroll", source="finger", dx=dx if n < 5 else 0, dy=dy if n < 5 else 0, time_us=clock[0] + 8000 * n,
               **{"device": 0, **pad})
        time.sleep(0.1)
        return scrolled(), asked() - before

    def is_apps(got, asks=0):
        (x, _, stops), more = got
        return x != 0 and stops > 0 and more == asks

    def is_ours(got, asks):
        return got == ((0.0, 0.0, 0), asks)

    def check(ok, what):
        hc.check(ok, f"{renderer}: {what} (T2550)")

    try:
        desk = hc.ShellProbe(listener)
        desk("layer column top 300 400 555555 anchor=tbr keyboard=exclusive")
        window = hc.Probe(target, cenv)
        probes.append(window)
        window("toplevel 300 200 33aa55")
        mine = next(w for w in hc.ask(ctl, {"cmd": "windows"})["windows"] if w["focused"])
        over_window = {"x": mine["x"] + 100, "y": mine["y"] + 100}
        do("test_motion", **over_window)

        got = two_fingers(-30, edge_mm=40)
        check(is_apps(got), f"inside the touchpad it is the app's scroll: {got}")
        got = two_fingers(30, edge_mm=2)
        check(is_apps(got), f"at the edge, outward, it is the app's: {got}")
        got = two_fingers(-10, -30, edge_mm=2)
        check(got[1] == 0 and got[0][1] != 0 and got[0][2] > 0, f"at the edge, mostly up, it is the app's: {got}")
        got = two_fingers(-30, device=1)
        check(is_apps(got), f"a touchpad whose range is not known has no edge: {got}")
        got = two_fingers(-30, edge_mm=2)
        check(is_ours(got, 1), f"at the edge, inward, the piece is asked to open and the app gets nothing: {got}")
        got = two_fingers(30, edge_mm=2, natural=True)
        check(is_ours(got, 1), f"with natural scrolling it is the fingers' way all the same: {got}")
        got = two_fingers(-8, edge_mm=2)
        check(is_ours(got, 0), f"under 10 mm it opens nothing, and is still not the app's: {got}")

        do("lock")
        got = two_fingers(-30, edge_mm=2)
        do("unlock")
        time.sleep(0.3)
        check(got[1] == 0, f"locked, nothing opens: {got}")
        window("fullscreen on")
        time.sleep(0.5)
        got = two_fingers(-30, edge_mm=2)
        check(is_apps(got), f"over a full screen window it is the app's: {got}")
        window("fullscreen off")
        time.sleep(0.5)

        # What the window gets of up, down and left, with the column out.
        ways = ((0, -30), (0, 30), (-30, 0))
        out = [two_fingers(*way, edge_mm=40) for way in ways]

        def column_in():
            desk("feed-write " + (json.dumps({"area": "in", "end": END}) + "\n").encode().hex())
            hc.wait_for(lambda: area().get("end") == END, 5)
            time.sleep(0.5)

        column_in()
        assert over_window["x"] < hc.SIZE[0] - END, f"the pointer is meant to be beside the column: {over_window}"
        got = [two_fingers(*way, edge_mm=40) for way in ways]
        check(area().get("end") == END and got == out and all(any(g[0][:2]) and g[0][2] > 0 and g[1] == 0 for g in got),
              f"with the column in, up, down and left over a window are the app's, all of them: {got} as with it out: {out} {area()}")
        for what, pad in (("begun in the middle of the touchpad", {"edge_mm": 40}), ("begun at its edge", {"edge_mm": 2}),
                          ("on a touchpad whose range is not known", {"device": 1})):
            column_in()
            got = two_fingers(30, **pad)
            check(area().get("end") == 0 and area().get("why") == "press" and is_ours(got, 0),
                  f"two to the right over a window far from the column, {what}, close it and the app gets nothing: {got} {area()}")
        column_in()
        do("test_motion", x=hc.SIZE[0] - 100, y=over_window["y"])
        before = area().get("end")
        two_fingers(0, 30, edge_mm=40)
        stayed = area().get("end")
        two_fingers(30, edge_mm=40)
        check(before == stayed == END and area().get("end") == 0, f"over the column a scroll down leaves it, and one to the right closes it: {before} {stayed} {area()}")
    finally:
        for p in probes:
            p.close()
        hc.stop(comp, log)
        listener.close()
