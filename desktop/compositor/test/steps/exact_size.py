"""An exact size in points (T2901): a 2560x1600 screen made 1440x900 and 1680x1050, which no scale
in 120ths is, drawn at 2 and shrunk once; the pointer at its corners, a maximized window, the
picture, the way switched and back and sizes that are refused. Then what Settings has to do with it
(T3204, T3209): the sizes offered, the one it starts at, the person's choice read from their file,
at the start and as it changes, and what is told of the screens. Written before each change: a
compositor without it refuses `logical` as a field it does not know, and tells nothing of the
screens."""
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
        say(not os.path.exists(kept), "none of these is kept: the person's file is not ours to write")
        ended()
        sizes_of_the_screens(hc, say, began, ended, out, q, said, is_at, rt, kept, env)
    finally:
        ended()


def sizes_of_the_screens(hc, say, began, ended, out, q, said, is_at, rt, kept, env):
    """T3204, T3209: the sizes offered, the size that a 13.3 inch 2560x1600 laptop panel starts at,
    the person's choice and what is told of the screens."""
    air = ("--physical-size", "286x179", "--internal")
    offered = [[1280, 800], [1440, 900], [1680, 1050], [1920, 1200]]
    listed = lambda ctl: ([s["logical"] for s in out(ctl).get("sizes") or []], [s["logical"] for s in out(ctl).get("sizes") or [] if s["default"]])
    told_file = os.path.join(rt, "rouge-compositor", "displays.json")
    pair = lambda size: size and [size["width"], size["height"]]

    def told():
        try:
            with open(told_file) as f:
                return json.load(f)["screens"]
        except (OSError, ValueError):
            return None

    def first():
        """The main screen as told: sizes, default, now, chosen, problem."""
        screen = (told() or [{}])[0]
        return ([pair(s) for s in screen.get("sizes", [])], pair(screen.get("default")), pair(screen.get("now")),
                pair(screen.get("chosen")), screen.get("problem"))

    def choose(what):
        """The file as the helper writes it: whole, then named."""
        os.makedirs(os.path.dirname(kept), exist_ok=True)
        with open(kept + ".new", "w") as f:
            f.write(what if isinstance(what, str) else json.dumps(what))
        os.rename(kept + ".new", kept)

    def comes(want):
        hc.wait_for(lambda: first()[1:] == want, 5)
        return first()[1:] == want

    start = began

    def began(*also):
        # (The file of the run before is there until this one takes it away, which may be after
        # its socket answers.)
        if os.path.exists(told_file):
            os.remove(told_file)
        return start(*also)

    wish_file = os.path.join(rt, "rouge-compositor", "wish.json")
    asked = []

    def wish(screen, size, token=None):
        """What the helper asks before it keeps a size."""
        asked.append(token or f"check-{len(asked)}")
        with open(wish_file + ".new", "w") as f:
            json.dump({"wish": asked[-1], "screen": screen, "size": size}, f)
        os.rename(wish_file + ".new", wish_file)
        return asked[-1]

    def answers():
        try:
            with open(told_file) as f:
                return {a["wish"]: a["result"] for a in json.load(f)["answers"]}
        except (OSError, ValueError, KeyError):
            return {}

    def answered(token, within=5):
        hc.wait_for(lambda: token in answers(), within)
        return answers().get(token)

    default, chosen = [1440, 900], [1680, 1050]
    ctl, _ = began(*air)
    say(is_at(ctl, (1440, 900)) and out(ctl)["default_size"] == default, f"with nothing chosen a 13.3 inch panel is 1440x900, drawn the shrink way: {said(ctl)}")
    say(listed(ctl) == (offered, [default]), f"it is offered, from larger text to more space, with the default marked: {listed(ctl)}")
    hc.wait_for(told, 5)
    screens = told() or [{}]
    mine = screens[0].get("id", "")
    say(len(screens) == 1 and len(mine) == 16 and screens[0].get("isBuiltIn") is True and first() == (offered, default, default, None, None),
        f"Settings is told of it: one screen, built in, its sizes, the default and now, nothing chosen: {screens}")

    # The choice, as it changes.
    choose({mine: chosen})
    say(comes((default, chosen, chosen, None)) and is_at(ctl, (1680, 1050)), f"a size chosen is taken at once and told: {said(ctl)}, {first()[1:]}")
    os.remove(kept)
    say(comes((default, default, None, None)) and is_at(ctl, (1440, 900)), f"the choice taken away, it is the default again: {said(ctl)}, {first()[1:]}")
    choose({mine: default})
    say(comes((default, default, default, None)), f"the default chosen is told as chosen: {first()[1:]}")
    choose({mine: chosen})
    comes((default, chosen, chosen, None))
    choose("{")
    time.sleep(0.6)
    say(is_at(ctl, (1680, 1050)) and first()[3] == chosen, f"a file that cannot be taken changes nothing: {said(ctl)}")
    choose({mine: [1470, 956]})
    say(comes((default, chosen, [1470, 956], "not_offered")) and is_at(ctl, (1680, 1050)) and json.load(open(kept)) == {mine: [1470, 956]},
        f"a size that the screen is not offered, while running: it stays at what it is, the word beside the size, the file as it was: {said(ctl)}, {first()[1:]}")

    # A size tried before it is kept.
    choose({})
    comes((default, default, None, None))
    got = answered(wish(mine, chosen))
    say(got == "applied" and is_at(ctl, (1680, 1050)) and first()[1:] == (default, chosen, None, None) and json.load(open(kept)) == {},
        f"a size asked for is taken and answered for, and nothing is kept by the compositor: {got}, {said(ctl)}, {first()[1:]}")
    choose({mine: chosen})
    say(comes((default, chosen, chosen, None)) and is_at(ctl, (1680, 1050)), f"kept after that, it is told as chosen: {first()[1:]}")
    got = answered(wish(mine, [1470, 956]))
    say(got == "not_offered" and is_at(ctl, (1680, 1050)) and first()[1:] == (default, chosen, chosen, None),
        f"one that the screen is not offered is refused, and nothing changes: {got}, {said(ctl)}, {first()[1:]}")
    got = answered(wish("ffffffffffffffff", default))
    say(got == "gone" and is_at(ctl, (1680, 1050)), f"one for a screen that is not there: {got}")
    got = answered(wish(mine, None))
    say(got == "applied" and is_at(ctl, (1440, 900)), f"the default is asked the same way: {got}, {said(ctl)}")
    one, two = wish(mine, [1280, 800]), wish(mine, [1920, 1200])
    got = answered(two)
    say(got == "applied" and answers().get(one) in (None, "applied", "superseded") and is_at(ctl, (1920, 1200)),
        f"two wishes one after the other: the second holds: {answers()}, {said(ctl)}")
    choose({mine: chosen})
    comes((default, chosen, chosen, None))
    got = q(ctl, cmd="set_scale", logical=[1280, 800])
    say(got.get("ok") and json.load(open(kept)) == {mine: [1470, 956]}, f"the control socket's set_scale writes nothing: {open(kept).read()!r}")

    # Screens that come and go.
    added = q(ctl, cmd="test_screen_add", width=1920, height=1080, scale=1).get("output")
    hc.wait_for(lambda: len(told() or []) == 2, 5)
    screens = told() or []
    say(len(screens) == 2 and screens[1].get("sizes") == [] and screens[1].get("isBuiltIn") is False and screens[1].get("id") != mine,
        f"a second screen is told, with no list where nothing is offered: {screens[1:]}")
    q(ctl, cmd="test_screen_remove", output=added)
    say(hc.wait_for(lambda: len(told() or []) == 1, 5), f"and gone, it is not told: {told()}")
    ended()

    # The next starts.
    choose({mine: chosen})
    ctl, _ = began(*air)
    say(is_at(ctl, (1680, 1050)), f"a size the person chose goes first at a start: {said(ctl)}")
    ended()
    for args, want, what in ((("--scale", "2"), (2.0, None), "a scale asked at the start"), (("--scale-way", "exact"), (2.0, None), "the exact way asked at the start")):
        if args[0] == "--scale-way":
            os.remove(kept)
        ctl, _ = began(*air, *args)
        o = out(ctl)
        say((o["scale"], o["asked_logical"]) == want, f"{what} goes before the size kept and the default one: {said(ctl)}")
        if args[0] == "--scale":
            hc.wait_for(told, 5)
            say(first()[1:] == (default, [1280, 800], chosen, None), f"and the choice is still told beside what is, with no word of a fault: {first()[1:]}")
        ended()

    # The connector's name, as it was kept before.
    choose({"HEADLESS-1": [1280, 800]})
    ctl, _ = began(*air)
    say(is_at(ctl, (1280, 800)) and comes((default, [1280, 800], [1280, 800], None)), f"a size kept by the connector's name still holds for the built-in screen: {said(ctl)}, {first()[1:]}")
    ended()
    ctl, _ = began("--physical-size", "286x179")
    say(not is_at(ctl, (1280, 800)), f"and for no other screen on that plug: {said(ctl)}")
    ended()

    # A picture that cannot be made, on a screen that is offered the size.
    env["ROUGE_COMPOSITOR_TEST_FAULT"] = "shrink-1680"
    try:
        choose({mine: chosen})
        ctl, _ = began(*air)
        hc.wait_for(lambda: first()[4] == "failed", 5)
        screen_is = out(ctl)
        say(screen_is["way"] == "exact" and first()[2:] == (screen_is["logical"], chosen, "failed") and screen_is["logical"] != chosen,
            f"a size whose picture fails: the screen is at the nearest scale, told as now, with the word beside the choice: {said(ctl)}, {first()[1:]}")
        os.remove(kept)
        say(comes((default, default, None, None)), f"and the default is taken after it: {said(ctl)}, {first()[1:]}")
        ended()
    finally:
        del env["ROUGE_COMPOSITOR_TEST_FAULT"]

    # A change while running whose picture fails, by a wish and by the file: the screen stays.
    env["ROUGE_COMPOSITOR_TEST_FAULT"] = "shrink-1680"
    try:
        choose({})
        ctl, _ = began(*air)
        hc.wait_for(told, 5)
        answered(wish(mine, [1920, 1200]))
        got = answered(wish(mine, chosen))
        say(got == "failed" and is_at(ctl, (1920, 1200)) and first()[2:] == ([1920, 1200], None, None),
            f"a wish whose picture fails: the screen goes back to the size it had: {got}, {said(ctl)}, {first()[1:]}")
        choose({mine: chosen})
        say(comes((default, [1920, 1200], chosen, "failed")) and is_at(ctl, (1920, 1200)),
            f"a file's change whose picture fails: the same, with the word beside the size: {said(ctl)}, {first()[1:]}")
        ended()
    finally:
        del env["ROUGE_COMPOSITOR_TEST_FAULT"]

    # The same size asked again after a failure is tried again.
    env["ROUGE_COMPOSITOR_TEST_FAULT"] = "shrink-1680-once"
    try:
        choose({})
        ctl, _ = began(*air)
        hc.wait_for(told, 5)
        one = answered(wish(mine, chosen))
        two = answered(wish(mine, chosen))
        say((one, two) == ("failed", "applied") and is_at(ctl, (1680, 1050)), f"a size asked again after it failed is tried again: {one}, {two}, {said(ctl)}")
        ended()
    finally:
        del env["ROUGE_COMPOSITOR_TEST_FAULT"]

    # A screen that shows no frame, and a wish overtaken while it is tried.
    env["ROUGE_COMPOSITOR_TEST_FAULT"] = "held-1680"
    try:
        ctl, _ = began(*air)
        hc.wait_for(told, 5)
        got = answered(wish(mine, chosen), 8)
        say(got == "failed" and is_at(ctl, (1440, 900)), f"with no frame of it in time, a wish fails and the screen goes back: {got}, {said(ctl)}")
        one = wish(mine, chosen)
        hc.wait_for(lambda: is_at(ctl, (1680, 1050)), 2)
        two = wish(mine, [1920, 1200])
        say(answered(two) == "applied" and answers().get(one) == "superseded" and is_at(ctl, (1920, 1200)),
            f"one overtaken before it is shown is superseded: {answers()}, {said(ctl)}")
        ended()
    finally:
        del env["ROUGE_COMPOSITOR_TEST_FAULT"]

    # A wish left from before this compositor.
    os.makedirs(os.path.dirname(wish_file), exist_ok=True)
    left = wish(mine, chosen, "left-over")
    ctl, _ = began(*air)
    hc.wait_for(told, 5)
    time.sleep(0.6)
    say(is_at(ctl, (1440, 900)) and left not in answers() and not os.path.exists(wish_file), f"a wish left from before is taken away and not acted on: {answers()}, {said(ctl)}")
    ended()

    # A size not offered, at a start: the default.
    choose({mine: [1470, 956]})
    ctl, _ = began(*air)
    say(is_at(ctl, (1440, 900)) and comes((default, default, [1470, 956], "not_offered")),
        f"a size not offered at a start: the default, and the word beside it: {said(ctl)}, {first()[1:]}")
    ended()

    # Which monitor it is.
    other = ("--physical-size", "600x340", "--size", "3840x2160")
    env["ROUGE_COMPOSITOR_TEST_MONITOR"] = "ABC,Screen,SN7731"
    try:
        choose({})
        ctl, _ = began(*other)
        hc.wait_for(told, 5)
        screen = (told() or [{}])[0]
        theirs, usual = screen.get("id"), pair(screen.get("default"))
        text = open(told_file).read()
        say(screen.get("name") == "Screen" and "SN7731" not in text and theirs != mine, f"a monitor is told by its name and an id, never its serial number: {text}")
        size = [2560, 1440]
        choose({theirs: size})
        say(comes((usual, size, size, None)), f"its choice is taken: {first()[1:]}")
        ended()
        env["ROUGE_COMPOSITOR_TEST_MONITOR"] = "ABC,Screen,SN7732"
        ctl, _ = began(*other)
        hc.wait_for(told, 5)
        say(first()[2:] == (usual, None, None), f"another monitor on the same plug does not take it: {first()[1:]}")
        ended()
        # With no physical default size: a scale is what it goes back to.
        env["ROUGE_COMPOSITOR_TEST_MONITOR"] = "ABC,Screen,SN7731"
        ctl, _ = began(*other)
        hc.wait_for(told, 5)
        back = comes((usual, size, size, None))
        os.remove(kept)
        say(back and comes((usual, usual, None, None)) and out(ctl)["asked_logical"] is None, f"with no default size, a choice taken away is the default scale: {said(ctl)}")
        ended()
    finally:
        del env["ROUGE_COMPOSITOR_TEST_MONITOR"]

    # The sign-in window: the same compositor, which reads nothing of a person's.
    choose({mine: chosen, "HEADLESS-1": chosen})
    env["XDG_SESSION_CLASS"] = "greeter"
    try:
        ctl, _ = began(*air)
        say(is_at(ctl, (1440, 900)), f"the sign-in window comes out the same, whatever a person keeps: {said(ctl)}")
        ended()
    finally:
        del env["XDG_SESSION_CLASS"]
