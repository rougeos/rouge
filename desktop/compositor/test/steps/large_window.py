"""A large window on a sharp screen goes to the dock and comes back with the motion of a small one, and what
its picture holds stays within the bound (T2439, leaving.rs `halved`)."""
import json
import math
import os
import socket
import time

SECONDS = (20, 0)  # pixman and gles on a hosted runner, as the check prints them

DOCK = "org.rouge.Shell.dock"
# leaving.rs, MOVING_MAX.
MOST = 4_000_000
SCREEN, SCALE = (1440, 900), 2
LARGE, WIDE, SMALL = (1240, 840), (1400, 760), (420, 300)
OWN = (0xDF, 0xE6, 0xEE)


def away(ms):
    """The strength and the size `ms` after it went (leaving.rs, Exit::Standard)."""
    x = 2 * math.pi / 0.2 * ms / 1000
    left = (1 + x) * math.exp(-x)
    return left, 0.96 + 0.04 * left


def back(ms):
    """The same, `ms` after its first frame (entering.rs)."""
    x = 2 * math.pi / 0.25 * ms / 1000
    there = 1 - (1 + x) * math.exp(-x)
    return there, 0.96 + 0.04 * there


def step(hc, renderer, target, work):
    if renderer != "pixman":
        return  # The card has the room of a whole screen.
    say = lambda ok, what: hc.check(ok, f"{renderer}: a large window: {what} (T2439)")
    rt = os.path.join(work, f"{renderer}-large-window")
    folder = os.path.join(rt, "shell.d")
    os.makedirs(folder, 0o700)
    path = os.path.join(rt, "dock.sock")
    listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    listener.bind(path)
    listener.listen(4)
    probe = os.path.abspath(os.path.join(target, "examples", "probe-client"))
    with open(os.path.join(folder, "dock.shell"), "w") as f:
        f.write(f"command = {probe} --connect {path}\norder = 10\nfeed = yes\ndock = {DOCK}\n")
    size, hc.SIZE = hc.SIZE, tuple(v * SCALE for v in SCREEN)
    try:
        comp, ctl, cenv, log = hc.start(renderer, target, rt, "large-window", {"ROUGE_COMPOSITOR_TEST_INPUT": "1", "ROUGE_COMPOSITOR_TEST_ENTERING": "1"},
                                        ("--shell-folders", folder, "--scale", str(SCALE)), corners=False)
    finally:
        hc.SIZE = size
    probes, dock = [], None

    def ask(**req):
        return hc.told_to(ctl, req)

    leaving = lambda: ask(cmd="leaving")["leaving"]  # noqa: E731
    entering = lambda: ask(cmd="entering")["entering"]  # noqa: E731

    def windows():
        return ask(cmd="windows")["windows"]

    def app(name, w, h):
        p = hc.Probe(target, cenv)
        probes.append(p)
        before = {v["id"] for v in windows()}
        p(f"toplevel {w} {h} {''.join(f'{c:02x}' for c in OWN)} app={name}")
        p("frame 500")
        return p, hc.wait_for(lambda: next((v for v in windows() if v["id"] not in before), None), 5)

    def still():
        assert hc.wait_for(lambda: not leaving()["windows"] and not entering()["windows"], 5), "one is still on its way"

    def line(x, y, w, h):
        """That part of the screen (its pixels), as a list of colors."""
        rows = hc.png_rgba(hc.ask(ctl, {"cmd": "picture", "rect": [x, y, w, h]}, timeout=30)["png"])[2]
        return [hc.pixel(rows, i, j) for j in range(h) for i in range(w)]

    def seen(w):
        """Once it is still: the column and the row of the screen's pixels through the window's middle."""
        x, y = (w["x"] + w["width"] // 2) * SCALE, (w["y"] + w["height"] // 2) * SCALE
        last = None
        for _ in range(50):
            now = line(x, 0, 1, SCREEN[1] * SCALE), line(0, y, SCREEN[0] * SCALE, 1)
            if now == last:
                break
            last = now
            time.sleep(0.05)
        return now

    def wrong(w, got, was, look):
        """Where the two lines are not the window at that look over what was there before it."""
        strength, by = look
        off = []
        for name, now, before, at, long in (("down", got[0], was[0], w["y"], w["height"]), ("across", got[1], was[1], w["x"], w["width"])):
            middle, half = (at + long / 2) * SCALE, long / 2 * SCALE * by
            for i, (a, b) in enumerate(zip(now, before)):
                if abs(abs(i + 0.5 - middle) - half) <= 3:
                    continue  # At its edge, which is soft.
                want = tuple(round(o * strength + v * (1 - strength)) for o, v in zip(OWN, b)) if abs(i + 0.5 - middle) < half else b
                if not hc.close(a, want, 3):
                    off.append((name, i, a, want))
        return off[:3]

    def bring(i):
        for state in ("press", "release"):
            ask(cmd="test_button", x=SCREEN[0] // 2 + 150, y=SCREEN[1] - 25, state=state)
        assert dock("feed-write " + (json.dumps({"bring": i}) + "\n").encode().hex()) == "wrote"
        assert hc.wait_for(lambda: not is_minimized(i), 5), "it did not come back"

    def is_minimized(i):
        return next(v for v in windows() if v["id"] == i)["minimized"]

    def minimize(p, w):
        p("minimize")
        assert hc.wait_for(lambda: is_minimized(w["id"]), 5), "it was not minimized"

    def cost_of(does):
        """The pixels that each pass changed as `does` runs its course."""
        ask(cmd="frame_cost", mode="pixels", age=1)
        does()
        time.sleep(0.6)
        still()
        c = ask(cmd="frame_cost")["cost"]["passes"].get("output", {"frames": 0, "sum": {"changed": 0}, "most": 0})
        ask(cmd="frame_cost", mode="off")
        return c["frames"], c["sum"]["changed"] / max(1, c["frames"])

    try:
        dock = hc.ShellProbe(listener)
        dock(f"layer {DOCK} top 400 50 222222 anchor=b exclusive=50 keyboard=none")
        ask(cmd="test_motion", x=1, y=1)
        time.sleep(0.3)
        for what, (width, height) in (("a small one", SMALL), ("a large one", LARGE)):
            is_large = width == LARGE[0]
            p, w = app(what.split()[1], width, height)
            still()
            minimize(p, w)
            still()
            was = seen(w)
            bring(w["id"])
            still()
            shown = seen(w)
            assert not wrong(w, shown, was, (1, 1)), f"the window is not where it is looked for: {wrong(w, shown, was, (1, 1))}, {w}"

            for ms in (53, 100):
                look = away(ms)
                made = leaving()["window_stats"]
                ask(cmd="hold_leaving", ms=ms)
                minimize(p, w)
                got, told = seen(w), leaving()
                stats, it = told["window_stats"], (told["windows"] or [{}])[0]
                off = wrong(w, got, was, look)
                say(len(told["windows"]) == 1 and abs(it["strength"] - look[0]) < 0.002 and abs(it["size"] - look[1]) < 0.001 and not off,
                    f"{what} is {ms} ms on its way to the dock as it should be: {it}, {look} is meant, {off or 'each point of a column and a row'}, {stats['why']}")
                say(stats["made"] == made["made"] + 1 and stats["last_cost"] == width * height * (1 if is_large else SCALE**2) <= MOST,
                    f"{what}: its picture holds {stats['last_cost']} pixels, made in {stats['last_ms']:.1f} ms; the window has {width * height * SCALE**2}")
                ask(cmd="hold_leaving")
                still()

                look = back(ms)
                ask(cmd="hold_entering", ms=ms)
                bring(w["id"])
                got = seen(w)
                told = entering()
                it = (told["windows"] or [{}])[0]
                off = wrong(w, got, was, look)
                say(len(told["windows"]) == 1 and abs(it["strength"] - look[0]) < 0.002 and abs(it["size"] - look[1]) < 0.001 and it["halved"] == is_large and not off,
                    f"{what} is {ms} ms on its way back as it should be: {it}, {look} is meant, {off or 'each point of a column and a row'}, {told['stats']}")
                # Its app draws on: a window on its way in is shown, each band of its picture.
                drawn = p("repaint xrgb ff22aa44"), p("frame 1000")
                at = [(w["x"] + w["width"] // 2) * SCALE, (w["y"] + w["height"] // 2) * SCALE, 1, 1]
                old = got[0][at[1]]
                new = hc.wait_for(lambda: next((c for c in line(*at) if not hc.close(c, old, 5)), None), 3)
                say(drawn[0] == "ok" and drawn[1] == "done 1" and bool(new), f"{what}, drawn anew by its app on its way back, is seen so, and its app is told of the frame: {drawn}, {old}, then {new}")
                p(f"repaint xrgb ff{''.join(f'{c:02x}' for c in OWN)}")
                ask(cmd="hold_entering")
                still()
            say(seen(w) == shown, f"{what} is there again as it was")

            # Only where the window is, is the screen drawn again. (Its picture is asked for once more than it moves.)
            room = (width + 4) * (height + 4) * SCALE**2
            for way, does in (("away", lambda: minimize(p, w)), ("back", lambda: bring(w["id"]))):
                n, changed = cost_of(does)
                # (Drawn in software, the large one has five to seven pictures on a quiet machine, and four on a busy one.)
                say(n >= (3 if is_large else 5) and changed <= room, f"{what}, {way}: {n} passes, each drew {changed / 1e6:.2f} million pixels again; the window has {width * height * SCALE**2 / 1e6:.2f}")
            minimize(p, w)
            still()

        # One whose lower part its menu hides. It is enlarged smoothly and not in blocks, which shows at the menu's
        # edge; and its app is told of its frames, though the last band drawn of it has the menu alone.
        ask(cmd="hold_entering", ms=100)
        (width, height), high = WIDE, 220
        a, one = app("one", width, height)
        # The probe puts a menu's middle at 10, 10 of its window. A little more than the window has there is hidden.
        a(f"popup-at {width // 2 - 10} {height - high + (high + 4) // 2 - 10} {width + 8} {high + 4} 22aa22")
        # (An app whose window is hidden is told of a frame a second.)
        got, told = seen(one)[0], [a("frame 200") for _ in range(4)]
        top = (one["y"] + 20) * SCALE
        edge = next((i for i in range(top, (one["y"] + height) * SCALE - 40) if not hc.close(got[i], got[top], 3)), top)
        meant = (one["y"] + height / 2 + (height / 2 - high) * back(100)[1]) * SCALE
        between = [c for c in got[edge:edge + 20] if not hc.close(c, got[edge + 20], 3)]
        say(abs(edge - meant) <= 3 and hc.close(got[edge + 20], (35, 135, 40), 3) and 1 <= len(between) <= 4 and told == ["done 1"] * 4,
            f"one with a menu over its lower part, on its way back: at {edge}, {meant:.0f} is meant, from {got[top]} to {got[edge + 20]} by {between}, and its app is told of each frame: {told}")
        ask(cmd="hold_entering")
        a.close()
        still()

        # Two at a time: the second large one goes at once, since a frame has no time for both; a small one does not.
        a, one = app("one", *LARGE)
        b, two = app("two", *LARGE)
        c, three = app("three", *SMALL)
        still()
        was = leaving()["window_stats"]
        ask(cmd="hold_leaving", ms=53)
        for p, w in ((a, one), (b, two), (c, three)):
            minimize(p, w)
        told = leaving()
        now = told["window_stats"]
        got = sorted(v["halved"] for v in told["windows"]), now["made"] - was["made"], now["at_once"] - was["at_once"]
        say(got == ([False, True], 2, 1), f"of two large ones and a small one the second large one goes at once: {got}, {now['why']}")
        ask(cmd="hold_leaving")
        still()
    finally:
        for p in probes:
            p.close()
        if dock:
            dock.close()
        hc.stop(comp, log)
        listener.close()
