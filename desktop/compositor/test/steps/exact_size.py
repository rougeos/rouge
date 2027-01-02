"""An exact size in points (T2901): a 2560x1600 screen made 1440x900 and 1680x1050, which no scale
in 120ths is, drawn at 2 and shrunk once; the pointer at its corners, a maximized window, the
picture, the way switched and back, sizes that are refused, and the next start. Written before the
change: a compositor without it refuses `logical` as a field it does not know."""
import json
import os
import time

SECONDS = (20, 30)
PX = (2560, 1600)


def step(hc, renderer, target, work):
    say = lambda ok, what: hc.check(bool(ok), f"{renderer}: an exact size: {what} (T2901)")
    rt = os.path.join(work, renderer + "-exact-size")
    home = os.path.join(rt, "home")
    os.makedirs(os.path.join(home, "config"), mode=0o700)
    os.chmod(rt, 0o700)
    kept = os.path.join(home, "config", "desktop", "screen-size.json")
    env = {"ROUGE_COMPOSITOR_TEST_INPUT": "1", "HOME": home}
    seq, probes = [0], []
    running = [None]

    def began(*also):
        seq[0] += 1
        comp, ctl, cenv, log = hc.start(renderer, target, rt, f"{renderer}-exact-{seq[0]}", env,
                                        ("--no-shell-folders", "--size", f"{PX[0]}x{PX[1]}", *also))
        running[0] = (comp, log)
        return ctl, cenv

    def ended():
        for pr in probes:
            pr.close()
        probes.clear()
        if running[0]:
            hc.stop(*running[0])
            running[0] = None

    q = lambda ctl, **req: hc.ask(ctl, req)
    out = lambda ctl: q(ctl, cmd="scale")["outputs"][0]
    shown = lambda ctl: q(ctl, cmd="windows")["windows"]

    def is_at(ctl, size, way="shrink"):
        o = out(ctl)
        scale = PX[0] / size[0]
        return o["logical"] == list(size) and o["way"] == way and abs(o["scale"] - scale) < 1e-9 and o["drawn_at"] == 2

    def said(ctl):
        o = out(ctl)
        return {k: o.get(k) for k in ("scale", "way", "drawn_at", "logical", "asked_logical", "way_note")}

    def opened(ctl, cenv, line):
        before = {w["id"] for w in shown(ctl)}
        pr = hc.Probe(target, cenv)
        probes.append(pr)
        pr(line)
        pr.id = next((w["id"] for w in shown(ctl) if w["id"] not in before), None)
        return pr

    def size_of(ctl, pr):
        w = next((w for w in shown(ctl) if w["id"] == pr.id), None)
        return w and (w["x"], w["y"], w["width"], w["height"])

    def fits(ctl, pr, want):
        """`pr` draws at the size it was last configured until its window is `want`."""
        def there():
            pr("frame 500")
            return size_of(ctl, pr) == want
        return hc.wait_for(there, 5)

    def passes(ctl, pr):
        """What a few frames were made of, while `pr` draws itself again."""
        q(ctl, cmd="frame_cost", mode="pixels", age=1)
        pr.p.stdin.write("damages 1 64 32 90\n")
        pr.p.stdin.flush()
        got = hc.wait_for(lambda: (c := q(ctl, cmd="frame_cost")["cost"]["passes"]).get("output", {}).get("frames", 0) >= 3 and c, 8)
        q(ctl, cmd="frame_cost", mode="off")
        pr.p.stdout.readline()
        return got or {}

    try:
        ctl, cenv = began("--scale", "2")
        got = q(ctl, cmd="set_scale", logical=[1440, 900])
        say(got.get("ok") and is_at(ctl, (1440, 900)), f"1440x900 on 2560x1600 is taken, the screen exactly that: {got.get('error') or said(ctl)}")
        if not got.get("ok"):
            return
        # A maximized window, and one that draws at the whole scale.
        big = opened(ctl, cenv, "toplevel 600 400 3355aa maximized fractional")
        told = hc.told_scale(big, "buffer 2 fractional 240")
        say(size_of(ctl, big) == (0, 0, 1440, 900) and told == "buffer 2 fractional 240",
            f"a maximized window is 1440x900 at 0,0, and is told to draw at 2: {size_of(ctl, big)}, {told}")
        # The pointer at the panel's four corner pixels, and past them.
        scale = out(ctl)["scale"]
        corners = []
        for px, py, want in ((0, 0, (0, 0)), (PX[0] - 1, 0, (1439, 0)), (0, PX[1] - 1, (0, 899)), (PX[0] - 1, PX[1] - 1, (1439, 899)), (PX[0] + 50, PX[1] + 50, (1439, 899))):
            q(ctl, cmd="test_motion", x=700, y=400)
            at = q(ctl, cmd="test_motion", x=px / scale, y=py / scale)
            time.sleep(0.05)
            heard = big("pointer exact")
            try:
                x, y = (float(v) for v in heard.split()[:2])
            except ValueError:
                x = y = -1.0
            corners.append((px, py, heard, at.get("ok") and int(x) == want[0] and int(y) == want[1] and 0 <= x < 1440 and 0 <= y < 900))
        say(all(c[3] for c in corners), f"the pointer at the panel's corner pixels is at the screen's corner points, inside the surface: {[c[:3] for c in corners]}")
        time.sleep(0.5)
        png = q(ctl, cmd="picture")["png"]
        w, h, rows = hc.png_rgba(png)
        # (The very corners are the screen's rounded ones: the middle of each edge is looked at.)
        ends = [hc.pixel(rows, x, y)[2] for x, y in ((w // 2, 0), (w - 1, h // 2), (w // 2, h - 1), (0, h // 2))]
        say((w, h) == PX and all(b == 0x33 for b in ends), f"the picture of the screen is {w}x{h}, the maximized window up to its four edges: blue {ends}")
        p = passes(ctl, big)
        rects = lambda name: [(e["kind"], tuple(e["rect"])) for e in p.get(name, {}).get("last", [])]
        inner, outer = rects("shrink picture"), rects("output")
        shrunk = [r for k, r in outer if k == "shrunk picture"]
        say(sorted(p) == ["output", "shrink picture"] and shrunk == [(0, 0, *PX)] and any(r == (0, 0, 2880, 1800) for _, r in inner)
            and all(r[0] + r[2] <= 2880 and r[1] + r[3] <= 1800 for _, r in inner),
            f"composed into 2880x1800 and shrunk in one pass to the screen: passes {sorted(p)}, the screen's {outer}, the picture's {inner[:6]}")
        # A window of its own place and size, through the switch.
        small = opened(ctl, cenv, "toplevel 301 201 aa5533 fractional")
        before = size_of(ctl, small)
        # (The room for windows is rounded to the nearest point, 1442x901, where the screen is rounded up.)
        got = q(ctl, cmd="set_scale", way="exact")
        o = out(ctl)
        told = hc.told_scale(big, "buffer 2 fractional 213")
        fitted = fits(ctl, big, (0, 0, 1442, 901))
        say(got.get("ok") and o["way"] == "exact" and o["scale_120"] == 213 and o["logical"] == [1443, 902] and "1440x900" in (o["way_note"] or "")
            and told == "buffer 2 fractional 213" and fitted,
            f"switched to the exact way, the nearest 120th and it says so: {said(ctl)}; a client told {told}, the maximized window {size_of(ctl, big)}")
        got = q(ctl, cmd="set_scale", way="shrink")
        told = hc.told_scale(big, "buffer 2 fractional 240")
        fitted = fits(ctl, big, (0, 0, 1440, 900))
        say(got.get("ok") and is_at(ctl, (1440, 900)) and out(ctl)["way_note"] is None and told == "buffer 2 fractional 240" and fitted
            and size_of(ctl, small) == before,
            f"and back to the size: {said(ctl)}; told {told}, the windows {size_of(ctl, big)} and {size_of(ctl, small)} (before {before})")
        # What is refused changes nothing.
        refused = []
        for req in ({"logical": [1470, 956]}, {"logical": [2880, 1800]}, {"logical": [0, 0]}, {"logical": [1440, 900], "way": "exact"},
                    {"logical": [1680, 1050], "scale": 2}, {"logical": [1680, 1050], "nudge": True}):
            r = q(ctl, cmd="set_scale", **req)
            refused.append((req, r.get("ok"), r.get("error")))
        say(all(ok is False and why for _, ok, why in refused) and is_at(ctl, (1440, 900)), f"refused with a reason, nothing changed: {refused}")
        # What the extra pixels cost: a whole frame drawn, the exact way at 213/120 and at the size.
        for req in ({"scale": 1.775, "way": "exact"}, {"logical": [1440, 900]}):
            q(ctl, cmd="set_scale", **req)
            fits(ctl, big, (0, 0, 1442, 901) if "scale" in req else (0, 0, 1440, 900))
            q(ctl, cmd="bench", frames=5)
            ms = sorted(hc.ask(ctl, {"cmd": "bench", "frames": 30}, 120).get("ms") or [0])
            print(f"MEASURE {renderer}: 2560x1600, {said(ctl)['logical']} points the {said(ctl)['way']} way: a whole frame p50 {ms[len(ms) // 2]:.1f} ms", flush=True)
        for size, picture in (((1680, 1050), [3360, 2100]), ((1920, 1200), [3840, 2400])):
            got = q(ctl, cmd="set_scale", logical=list(size))
            fits(ctl, big, (0, 0, *size))
            p = passes(ctl, big)
            say(got.get("ok") and is_at(ctl, size) and any(tuple(e["rect"][2:]) == tuple(picture) for e in p.get("shrink picture", {}).get("last", [])),
                f"{size[0]}x{size[1]} is taken, composed at {picture[0]}x{picture[1]}: {got.get('error') or said(ctl)}")
        q(ctl, cmd="set_scale", logical=[1440, 900])
        text = hc.wait_for(lambda: os.path.exists(kept) and "1440" in open(kept).read() and open(kept).read(), 5)
        ended()

        # The next start.
        ctl, cenv = began()
        say(is_at(ctl, (1440, 900)), f"a start after it is at it again: {said(ctl)}, kept {text!r}")
        ended()
        ctl, cenv = began("--scale", "2")
        say(out(ctl)["scale"] == 2 and out(ctl)["asked_logical"] is None, f"a scale asked at the start goes before it: {said(ctl)}")
        got = q(ctl, cmd="set_scale", scale=2)
        ended()
        ctl, cenv = began("--scale", "2")
        q(ctl, cmd="set_scale", logical=[1440, 900])
        got = q(ctl, cmd="set_scale", scale=1.6)
        o = out(ctl)
        gone = hc.wait_for(lambda: json.loads(open(kept).read()) == {}, 5)
        say(got.get("ok") and o["scale"] == 1.6 and o["asked_logical"] is None and o["logical"] == [1600, 1000] and gone,
            f"a scale asked is a scale as before, and the size is forgotten: {said(ctl)}, kept {open(kept).read()!r}")
        ended()
        ctl, cenv = began()
        say(out(ctl)["scale"] == 1 and out(ctl)["asked_logical"] is None, f"and the next start is the default's: {said(ctl)}")
        ended()
        default_of_a_panel(hc, say, began, ended, out, q, said, is_at, kept, env)
    finally:
        ended()


def default_of_a_panel(hc, say, began, ended, out, q, said, is_at, kept, env):
    """T3204: the sizes offered, and the size that a 13.3 inch 2560x1600 laptop panel starts at."""
    air = ("--physical-size", "286x179", "--internal")
    offered = [[1280, 800], [1440, 900], [1680, 1050], [1920, 1200]]
    listed = lambda ctl: ([s["logical"] for s in out(ctl).get("sizes") or []], [s["logical"] for s in out(ctl).get("sizes") or [] if s["default"]])
    held = lambda: os.path.exists(kept) and json.loads(open(kept).read())
    if os.path.exists(kept):
        os.remove(kept)

    ctl, _ = began(*air)
    say(is_at(ctl, (1440, 900)) and out(ctl)["default_size"] == [1440, 900], f"with nothing chosen a 13.3 inch panel is 1440x900, drawn the shrink way: {said(ctl)}")
    say(listed(ctl) == (offered, [[1440, 900]]), f"it is offered, from larger text to more space, with the default marked: {listed(ctl)}")
    q(ctl, cmd="set_scale", logical=[1680, 1050])
    chosen = hc.wait_for(lambda: held() == {"HEADLESS-1": [1680, 1050]}, 5)
    ended()
    ctl, _ = began(*air)
    say(chosen and is_at(ctl, (1680, 1050)), f"a size the person chose goes first: {said(ctl)}")
    got = q(ctl, cmd="set_scale", scale="default")
    gone = hc.wait_for(lambda: held() == {}, 5)
    say(got.get("ok") and is_at(ctl, (1440, 900)) and gone, f"taken back to the default, nothing is kept: {said(ctl)}, {held()!r}")
    q(ctl, cmd="set_scale", logical=[1280, 800])
    # (Written by a thread of its own: waited for, or the next look is at the file of before.)
    hc.wait_for(lambda: held() == {"HEADLESS-1": [1280, 800]}, 5)
    q(ctl, cmd="set_scale", logical=[1440, 900])
    say(hc.wait_for(lambda: held() == {}, 5), f"and so it is where the default is chosen by its size: {held()!r}")
    ended()
    for args, want, what in ((("--scale", "2"), (2.0, None), "a scale asked at the start"), (("--scale-way", "exact"), (2.0, None), "the exact way asked at the start")):
        ctl, _ = began(*air, *args)
        o = out(ctl)
        say((o["scale"], o["asked_logical"]) == want, f"{what} goes before the default size: {said(ctl)}")
        ended()
    # The sign-in window: the same compositor, which reads nothing of a person's.
    with open(kept, "w") as f:
        f.write('{"HEADLESS-1": [1680, 1050]}')
    env["XDG_SESSION_CLASS"] = "greeter"
    try:
        ctl, _ = began(*air)
        say(is_at(ctl, (1440, 900)), f"the sign-in window comes out the same, whatever a person keeps: {said(ctl)}")
        ended()
    finally:
        del env["XDG_SESSION_CLASS"]
