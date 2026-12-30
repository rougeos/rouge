"""The dock has a small picture of each minimized window, that the compositor draws where the dock says and that
no program gets (T2393, pictures.rs)."""
import json
import os
import socket
import time

SECONDS = (45, 45)  # pixman and gles on a hosted runner, as the check prints them

DOCK, BAR = "org.rouge.Shell.dock", "org.rouge.Shell.bar"
# The dock at the screen's bottom, and the bar at its top: as large.
WIDTH, HEIGHT = 400, 60
COLOR, OTHER = (0x22, 0x22, 0x22), (0x44, 0x44, 0x44)
# pictures.rs: PLACES_MAX, SIDE_MAX, LINGERS.
MOST, SIDE_MAX, LINGERS = 64, 144, 1
# A window with a margin round its body, as an app that draws its own shadow has, and what is over the body's
# first quarter, of a surface of its own; and a tall one.
WIDE, PART, TALL = (0x33, 0x55, 0xAA), (0x77, 0x77, 0x77), (0xCC, 0x88, 0x22)


def step(hc, renderer, target, work):
    say = lambda ok, what: hc.check(ok, f"{renderer}: window_pictures: {what} (T2393)")
    rt = os.path.join(work, f"{renderer}-window-pictures")
    folder = os.path.join(rt, "shell.d")
    os.makedirs(folder, 0o700)
    probe = os.path.abspath(os.path.join(target, "examples", "probe-client"))
    listeners = {}
    for name, keys in (("dock", f"order = 10\nfeed = yes\ndock = {DOCK}\n"), ("bar", "order = 20\n")):
        path = os.path.join(rt, name + ".sock")
        listeners[name] = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
        listeners[name].bind(path)
        listeners[name].listen(4)
        with open(os.path.join(folder, name + ".shell"), "w") as f:
            f.write(f"command = {probe} --connect {path}\n{keys}")
    comp, ctl, cenv, log = hc.lock_start(renderer, target, rt, f"wayland-pictures-{renderer}", extra_args=("--shell-folders", folder), how="open")
    W, H = hc.SIZE
    LEFT, TOP = (W - WIDTH) // 2, H - HEIGHT
    pieces, probes = {}, []

    def ask(**req):
        return hc.told_to(ctl, req)

    def windows():
        return ask(cmd="windows")["windows"]

    def app(w, h, color):
        p = hc.Probe(target, cenv)
        probes.append(p)
        before = {v["id"] for v in windows()}
        p(f"toplevel {w} {h} {''.join(f'{c:02x}' for c in color)} app=org.example.App")
        p("frame 500")
        return p, hc.wait_for(lambda: next((v["id"] for v in windows() if v["id"] not in before), None), 5)

    def minimize(p, i):
        p("minimize")
        assert hc.wait_for(lambda: next(w for w in windows() if w["id"] == i)["minimized"], 5), f"{i} was not minimized"

    def bring(i):
        for state in ("press", "release"):
            ask(cmd="test_button", x=W // 2, y=H - 3, state=state)
        assert pieces["dock"]("feed-write " + (json.dumps({"bring": i}) + "\n").encode().hex()) == "wrote"
        assert hc.wait_for(lambda: not next(w for w in windows() if w["id"] == i)["minimized"], 5), f"{i} did not come back"

    def told():
        """The size of each window's picture, as the dock was last told; None: it has none."""
        lines = [json.loads(l) for l in json.loads(pieces["dock"]("feed"))["lines"]]
        last = next((l["windows"] for l in reversed(lines) if "windows" in l), [])
        return {w["window"]: w.get("picture") for w in last if w.get("minimized")}

    def held():
        """What the compositor has of them."""
        return ask(cmd="window_pictures")["window_pictures"]

    def place(i, x, y, w, h, radius=0, front=(0, 0, 0, 0, 0), fade=0):
        return [i >> 32, i & 0xFFFFFFFF, *(round(v * 256) for v in (x, y, w, h, radius, *front, fade))]

    def name(*places, piece="dock", layer=DOCK, commit=True):
        r = pieces[piece](" ".join(["pictures", layer, "places", *(str(v) for p in places for v in p)]))
        if commit:
            pieces[piece](f"pictures {layer} commit")
            time.sleep(0.15)
        return r

    def see(x=LEFT, y=TOP):
        """The surface there, as the screen has it: the color at a point of it."""
        rows = hc.png_rgba(ask(cmd="picture", rect=[x, y, WIDTH, HEIGHT])["png"])[2]
        return lambda x, y: hc.pixel(rows, x, y)

    def off(at, want):
        """The points that have another color than is meant."""
        return {p: at(*p) for p, c in want.items() if not hc.close(at(*p), c, 3)}

    def dock_comes():
        pieces["dock"] = hc.ShellProbe(listeners["dock"])
        pieces["dock"](f"layer {DOCK} top {WIDTH} {HEIGHT} 222222 anchor=b exclusive={HEIGHT} keyboard=none")

    try:
        dock_comes()
        pieces["bar"] = hc.ShellProbe(listeners["bar"])
        pieces["bar"](f"layer {BAR} top {WIDTH} {HEIGHT} 444444 anchor=t exclusive={HEIGHT} keyboard=none")
        ask(cmd="test_motion", x=1, y=H // 2)

        # Two windows, one after the other.
        a, A = app(300, 200, WIDE)
        a("geometry 50 50 200 100")
        a("subsurface 50 50 100 50")
        time.sleep(0.3)
        minimize(a, A)
        b, B = app(120, 240, TALL)
        before = told()
        minimize(b, B)
        got = hc.wait_for(lambda: (lambda t: t if B in t else None)(told()), 2)
        say(before == {A: [48, 24]} and got == {A: [48, 24], B: [24, 48]}, f"the dock is told the size of each one's picture, of the window without its margin: {before}, then {got}")
        nothing = {(28, 10): COLOR, (56, 10): COLOR, (82, 14): COLOR, (82, 40): COLOR}
        say(not off(see(), nothing), f"and none is seen before it said where: {off(see(), nothing)}")

        # Their places. A has something of the dock's in front at its corner, round there, which it names far too large.
        at_a, at_b = place(A, 20, 6, 48, 24, 8, (36, 14, 200, 200, 8)), place(B, 70, 6, 24, 48, 3)
        name(at_a, at_b, commit=False)
        # (A frame of another reason, or there is none to look at.)
        drawn = ask(cmd="frames")["frames"]["drawn"]
        ask(cmd="test_motion", x=2, y=H // 2)
        assert hc.wait_for(lambda: ask(cmd="frames")["frames"]["drawn"] > drawn, 2), "no frame was drawn"
        early = off(see(), nothing)
        pieces["dock"](f"pictures {DOCK} commit")
        shown = {(30, 9): PART, (40, 15): PART, (48, 9): WIDE, (64, 16): WIDE, (24, 26): WIDE, (54, 26): WIDE,
                 (82, 8): TALL, (72, 30): TALL, (92, 50): TALL,
                 # Round it, at its round corners, and what is in front.
                 (20, 6): COLOR, (21, 7): COLOR, (67, 6): COLOR, (18, 18): COLOR, (69, 18): COLOR, (40, 4): COLOR, (40, 31): COLOR, (61, 24): COLOR, (66, 28): COLOR,
                 # The corner of what is in front.
                 (56, 20): WIDE, (57, 20): WIDE, (56, 21): WIDE}
        bad = hc.wait_for(lambda: not off(see(), shown), 2) or off(see(), shown)
        say(not early and bad is True, f"each is where the dock says from its commit on, whole and with round corners, and what the dock has in front is too, and cut to its place: {early}, {bad}")

        # A faded one, as while it is pressed: half of the dock's own color comes through, at its corners too, but for what is
        # in front, and it alone.
        name(place(A, 20, 6, 48, 24, 8, (36, 14, 200, 200, 8), 0.5), at_b)
        faded = {p: tuple((v + under) // 2 for v, under in zip(c, COLOR)) if c in (WIDE, PART) else c for p, c in shown.items()}
        bad = off(see(), faded)
        name(at_a, at_b)
        say(not bad and not off(see(), shown), f"one that the dock says is faded is, whole, and then no more: {bad}, {off(see(), shown)}")

        # A menu of the dock's.
        pieces["dock"](f"popup-of {DOCK} 74 40 30 22aa22")
        time.sleep(0.3)
        at = see()
        over = [y for y in range(6, 54) if hc.close(at(82, y), (0x22, 0xAA, 0x22), 3)]
        say(len(over) >= 20 and all(hc.close(at(82, y), TALL, 3) for y in range(8, 52) if y not in over), f"a menu of the dock's is in front of one: {len(over)} lines of it")
        pieces["dock"]("popup-destroy")
        time.sleep(0.3)

        # What is not drawn.
        c, C = app(120, 90, (0x11, 0xAA, 0x99))
        lies = {"over the dock's end": place(A, WIDTH - 40, 6, 48, 24), "over its top": place(A, 100, -4, 48, 24), "of no window": place(10**9, 100, 6, 48, 24),
                "of a window that is not minimized": place(C, 100, 6, 48, 24), "larger than one may be": place(A, 100, 0, 64.1, 24), "with no area": place(A, 100, 6, 48, 0)}
        seen = {}
        for what, lie in lies.items():
            name(lie, at_b)
            rows = hc.png_rgba(ask(cmd="picture")["png"])[2]
            wrong = [(x, y) for y in range(TOP - 8, H) for x in range(LEFT, W) if not LEFT + 68 <= x < LEFT + 96
                     and any(hc.close(hc.pixel(rows, x, y), v, 3) for v in (WIDE, PART, (0x11, 0xAA, 0x99)))]
            if wrong or off(see(), {(82, 30): TALL}):
                seen[what] = wrong[:2]
        say(not seen, f"no picture for a place {', '.join(lies)}: {seen or 'none'}")
        name(at_a, place(A, 120, 6, 48, 24), at_b)
        got = off(see(), {(30, 9): PART, (130, 9): COLOR, (160, 20): COLOR, (82, 30): TALL})
        say(not got, f"a window has one place, the first: {got}")
        r = name(at_a, at_b, piece="bar", layer=BAR)
        got = off(see(y=0), {p: OTHER for p in shown})
        say(r == "ok" and not got, f"another piece of the desktop has none on its surface: {r}, {got}")

        # A dock that hides takes them along.
        name(at_a, at_b)
        pieces["dock"](f"layer-zone {DOCK} 0")
        gone = hc.wait_for(lambda: not any(hc.close(see()(5, y), COLOR) for y in range(HEIGHT)), 6)
        left = off(see(), {(82, 30): COLOR})
        left = left and hc.close(see()(82, 58), TALL, 3)
        ask(cmd="test_motion", x=W // 2, y=H - 1)
        ways, end = set(), time.monotonic() + 1
        while time.monotonic() < end:
            at = see()
            tops = [next((y for y in range(HEIGHT) if hc.close(at(x, y), color, 3)), None) for x, color in ((5, COLOR), (82, TALL))]
            if None not in tops:
                ways.add(tuple(tops))
        say(gone and not left and len(ways) >= 2 and all(p - d in (6, 7) for d, p in ways), f"they move with a dock that hides: {sorted(ways)}, its top and a picture's")
        pieces["dock"](f"layer-zone {DOCK} {HEIGHT}")
        ask(cmd="test_motion", x=1, y=H // 2)

        # The lock's cover has no dock, and they are there again after it.
        assert not off(see(), shown), off(see(), shown)
        before = held()["sizes"]
        hc.ask(ctl, {"cmd": "lock"})
        assert hc.stage_is(ctl, "locked"), "it does not lock"
        at = see()
        got = sum(any(hc.close(at(x, y), v, 3) for v in (WIDE, PART, TALL)) for x in range(WIDTH) for y in range(HEIGHT))
        kept = held()["sizes"]
        hc.ask(ctl, {"cmd": "unlock"})
        assert hc.lock_opened(ctl), "it does not open"
        say(got == 0 and kept == before and not off(see(), shown), f"on the locked screen there is none, and each is there again after it: {got} points, {kept}, {off(see(), shown)}")

        # The dock's program ends and starts again.
        pieces["dock"].close()
        time.sleep(0.5)
        dock_comes()
        again = hc.wait_for(lambda: told() == {A: [48, 24], B: [24, 48]}, 3)
        name(at_a, at_b)
        say(again and not off(see(), shown), f"a dock that starts again has the same ones: {told()}, {off(see(), shown)}")

        # One back, one closed: until the dock names it no more, and then not for long.
        bring(A)
        there = off(see(), shown)
        name(at_b)
        got = held()["sizes"], off(see(), {(30, 9): COLOR, (48, 9): COLOR, (82, 30): TALL})
        say(not there and got == ({str(B): [24, 48]}, {}), f"one that is back is in its place until the dock takes it away, and then nowhere: {there}, {got}")
        b.close()
        there = off(see(), {(82, 30): TALL})
        gone = hc.wait_for(lambda: held()["sizes"] == {}, LINGERS + 1)
        time.sleep(0.1)
        say(not there and gone and held()["bytes"] == 0 and not off(see(), nothing), f"one that is closed goes though the dock names it still: {there}, {held()}")

        # As many as there may be.
        a.close()
        c.close()
        many, many_at = [], time.monotonic()
        for _ in range(MOST + 2):
            p, i = app(60, 40, WIDE)
            minimize(p, i)
            many.append(i)
        have = held()
        say(len(have["sizes"]) == MOST and have["bytes"] == MOST * 48 * 32 * 4 <= MOST * SIDE_MAX**2 * 4,
            f"{MOST} windows have one: {len(have['sizes'])} of {len(many)}, {have['bytes']} bytes, the last made in {have['last_us']} µs; all in {time.monotonic() - many_at:.0f} s")
        got = hc.wait_for(lambda: (lambda t: t if len(t) == MOST else None)(told()), 3) or told()
        say(sum(v is None for v in got.values()) == 2, f"the rest are told of without: {sum(v is None for v in got.values())} of {len(got)}")

        # What they cost a pass that draws all of the screen.
        def pass_us():
            ask(cmd="frame_cost", mode="times", age=0)
            for _ in range(40):
                pieces["bar"](f"layer-commit {BAR} damage")
                time.sleep(0.02)
            steps = ask(cmd="frame_cost")["cost"]["steps"]
            ask(cmd="frame_cost", mode="off")
            return {k: v["p50_us"] for k, v in steps.items()}

        name()
        none = pass_us()
        name(*(place(i, k % 32 * 12, k // 32 * 24, 10, 16) for k, i in enumerate(many[:MOST])))
        assert not off(see(), {(5, 8): WIDE, (377, 32): WIDE}), "they are not seen"
        some = pass_us()
        more = sum(some.values()) - sum(none.values())
        say(0 < len(none) and more < 2000, f"{MOST} of them make a pass {more:.0f} µs longer: {none}, then {some}")

        # Nothing of them moves by itself.
        time.sleep(0.5)
        # (A pass that finds nothing to draw wakes the machine as well.)
        passes = lambda: [ask(cmd="frames")["frames"][k] for k in ("drawn", "empty")]  # noqa: E731
        before = passes()
        time.sleep(1)
        after = passes()
        say(after == before, f"with all of them there and nothing changing, no frame is drawn or tried: {before}, then {after}")

        # What breaks the rules ends the piece that does.
        ends = {}
        set_places = lambda v: [" ".join(["pictures", BAR, "places", *map(str, v)])]  # noqa: E731
        for what, does in (("an array that is not whole places", set_places(place(1, 0, 0, 9, 9)[:-1])), ("more than there may be", set_places(place(1, 0, 0, 9, 9) * (MOST + 1))),
                           ("a second object", [f"pictures {BAR} places", f"pictures {BAR} second"]), ("a surface that is gone", [f"pictures {BAR} places", f"pictures {BAR} gone"])):
            ends[what] = [pieces["bar"](line) for line in does][-1]
            pieces["bar"].close()
            pieces["bar"] = hc.ShellProbe(listeners["bar"], timeout=20)
            pieces["bar"](f"layer {BAR} top {WIDTH} {HEIGHT} 444444 anchor=t exclusive={HEIGHT} keyboard=none")
        say(all(r.startswith("dead") for r in ends.values()), f"what breaks the protocol's rules ends the program: {ends}")
    finally:
        for p in probes:
            p.close()
        for p in pieces.values():
            p.close()
        hc.stop(comp, log)
        for l in listeners.values():
            l.close()
