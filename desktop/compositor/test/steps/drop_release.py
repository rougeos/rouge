"""A window in a sandbox that asks to read a drag while it is over it, as Chromium does (T3212; let_go.rs):
it is given what it asked for when the person lets go over it, and told of the drop only after it has had it.
Nothing of a drag is given before the person lets go over this window."""
import os
import time

SECONDS = (45, 45)

APP, OTHER = "org.example.App", "org.example.Other"
ESC = 1
GIVEN = "file:///dragged"


def step(hc, renderer, target, work):
    rt = os.path.join(work, f"{renderer}-drop-release")
    os.mkdir(rt, 0o700)
    name = "wayland-drop-release"
    path = os.path.join(rt, name)
    comp, ctl, cenv, log = hc.start(renderer, target, rt, name,
                                    {"ROUGE_COMPOSITOR_TEST_INPUT": "1", "ROUGE_COMPOSITOR_TEST_PING_MS": "1000"})
    probes, boxes = [], []
    say = lambda ok, what: hc.check(bool(ok), f"{renderer}: a drop that waits: {what} (T3212)")

    def probe(app=None):
        env = cenv
        if app:
            boxes.append(hc.Sandbox(rt, f"box-{len(boxes)}", path, engine="org.flatpak", app=app))
            env = dict(cenv, WAYLAND_DISPLAY=boxes[-1].path)
        probes.append(hc.Probe(target, env))
        return probes[-1]

    def windows():
        return sorted((w for w in hc.ask(ctl, {"cmd": "windows"})["windows"] if w["mapped"]), key=lambda w: w["id"])

    def inside(w, p):
        return w["x"] <= p[0] < w["x"] + w["width"] and w["y"] <= p[1] < w["y"] + w["height"]

    def free(w, o):
        return next((x, y) for y in range(w["y"] + 2, w["y"] + w["height"], 4)
                    for x in range(w["x"] + 2, w["x"] + w["width"], 4) if not inside(o, (x, y)))

    def pair(source=None, receiver=None, version=None):
        """A source's window and a receiver's, the only ones, with a point of each that the other does not cover."""
        for p in probes:
            p("thaw")
            p.close()
        probes.clear()
        hc.wait_for(lambda: not windows(), 3)
        a, b = probe(), probe(APP)
        if version:
            b(f"clipboard {version}")
        b("toplevel 200 150 aa5533")
        hc.wait_for(lambda: len(windows()) == 1, 3)
        a("toplevel 300 200 3355aa")
        hc.wait_for(lambda: len(windows()) == 2, 3)
        wr, ws = windows()
        b("clipboard")
        b("accept")
        return a, b, free(ws, wr), free(wr, ws)

    def button(at, state, **more):
        hc.ask(ctl, {"cmd": "test_button", "x": at[0], "y": at[1], "state": state, **more})

    def motion(at):
        hc.ask(ctl, {"cmd": "test_motion", "x": at[0], "y": at[1]})

    number = lambda p, q, i=1: int(p(q).split()[i])  # noqa: E731
    drops = lambda b: number(b, "dragged", 3)  # noqa: E731
    waits = lambda: hc.ask(ctl, {"cmd": "let_go"})  # noqa: E731
    idle = lambda: (lambda r: not r["waiting"] and not r["timer"] and r["transfers"] == 0)(waits())  # noqa: E731

    def begin(a, b, on_a, on_b, asks="text/uri-list", how="copy files"):
        seen = number(b, "dragged")
        button(on_a, "press")
        a(f"drag {how}")
        motion(on_b)
        hc.wait_for(lambda: number(b, "dragged") > seen, 3)
        b("heard")
        if asks:
            b(f"asks 1 {asks}")

    def source(a):
        return {"cancelled": number(a, "drag-cancelled"), "performed": number(a, "drag-performed"), "finished": number(a, "finished")}

    def given_nothing(a, b, before, what, seconds=3):
        """No content, no drop; the source is told the drag is cancelled, and never that it was dropped."""
        hc.wait_for(lambda: number(a, "drag-cancelled") > before["cancelled"], seconds)
        read, now, told = b("read-all"), source(a), drops(b)
        say(read.startswith("bytes 0 open 0 ") and told == 0 and now == dict(before, cancelled=before["cancelled"] + 1),
            f"{what}: nothing is given and there is no drop: {read}; drops {told}; source {now}, before {before}")
        say(hc.wait_for(idle, 3), f"{what}: and nothing of it is left: {waits()}")

    try:
        # Read at the enter, told of the drop after.
        for version in (1, 2, 3):
            a, b, on_a, on_b = pair(version=version)
            begin(a, b, on_a, on_b)
            held = b("answers")
            button(on_b, "release")
            read = b("read-all")
            hc.wait_for(lambda: drops(b) == 1, 3)
            say(held == "waiting 1 empty 0 given 0" and read.startswith(f"bytes {len(GIVEN)} open 0 ") and " dropped 0 " in read
                and read.endswith(GIVEN) and drops(b) == 1 and number(a, "drag-performed") == 1
                and hc.wait_for(idle, 3) and number(a, "drag-cancelled") == 0,
                f"version {version}: what was asked at the enter is given at the release, and the drop told after it was read: "
                f"{held}; {read}; drops {drops(b)}; {waits()}")

        # Whatever its size.
        for size in (5 << 20, 50 << 20):
            a, b, on_a, on_b = pair()
            begin(a, b, on_a, on_b, asks="image/png", how=f"copy picture={size}")
            button(on_b, "release")
            read = b("read-all", 60)
            hc.wait_for(lambda: drops(b) == 1, 5)
            say(read.startswith(f"bytes {size} open 0 ") and drops(b) == 1,
                f"a picture of {size >> 20} MB arrives whole: {read[:80]}; drops {drops(b)}")

        # Nothing that an app gave us is changed.
        a, b, on_a, on_b = pair()
        begin(a, b, on_a, on_b, asks=None)
        b("asks-kept text/uri-list")
        button(on_b, "release")
        hc.wait_for(lambda: drops(b) == 1, 3)
        flags = b("flags")
        say(flags == "kept 1 nonblocking 0", f"the window's end of its pipe is left as it was: {flags}")

        # The screen locks between the release and the drop.
        a, b, on_a, on_b = pair()
        begin(a, b, on_a, on_b)
        before = source(a)
        a("freeze")
        button(on_b, "release")
        say(waits()["waiting"], f"with the program that drags stopped, the drop waits: {waits()}")
        hc.told_to(ctl, {"cmd": "lock"})
        a("thaw")
        given_nothing(a, b, before, "the screen locked in between")
        b("finish")
        a("frame 100")
        say(number(a, "finished") == before["finished"], f"a finish that comes after that does not reach the source: {a('finished')}")
        hc.told_to(ctl, {"cmd": "unlock"})

        # What lies under the point of the release changes in between.
        def another_window(a, b):
            c, n = probe(), len(windows())
            c("toplevel 780 560 888888")
            hc.wait_for(lambda: len(windows()) > n, 3)

        def another_desktop(a, b):
            second = hc.ask(ctl, {"cmd": "test_desktop_add"})["desktop"]
            hc.ask(ctl, {"cmd": "test_desktop_go", "desktop": second})

        def closed(a, b):
            b("drop-main")

        for what, change in (("another window over it", another_window), ("its desktop gone from the screen", another_desktop),
                             ("the window closed", closed)):
            a, b, on_a, on_b = pair()
            first = hc.ask(ctl, {"cmd": "desktops"})["rows"][0]["in_sight"]
            begin(a, b, on_a, on_b)
            before = source(a)
            a("freeze")
            button(on_b, "release")
            change(a, b)
            a("thaw")
            given_nothing(a, b, before, f"{what} in between")
            hc.ask(ctl, {"cmd": "test_desktop_go", "desktop": first})

        # And is another already as the button goes up, with no motion since: of a window that reads
        # at the drop, too.
        a, b, on_a, on_b = pair()
        begin(a, b, on_a, on_b, asks=None)
        before = source(a)
        another_window(a, b)
        button(on_b, "release", still=True)
        hc.wait_for(lambda: number(a, "drag-cancelled") > before["cancelled"], 3)
        say(drops(b) == 0 and number(a, "drag-cancelled") == before["cancelled"] + 1 and number(a, "sent") == 0,
            f"a window that came under the release without a motion: no drop for the one behind: drops {drops(b)}; {source(a)}")

        # The window takes back what it accepted, or its action, while the drop waits.
        for word in ("reject", "set-none"):
            a, b, on_a, on_b = pair()
            begin(a, b, on_a, on_b)
            before = source(a)
            a("freeze")
            button(on_b, "release")
            b(word)
            a("thaw")
            hc.wait_for(lambda: number(a, "drag-cancelled") > before["cancelled"], 3)
            say(drops(b) == 0 and number(a, "drag-cancelled") == before["cancelled"] + 1 and number(a, "drag-performed") == before["performed"],
                f"{word} while it waits: no drop, as of one released then: drops {drops(b)}; {source(a)}")
        a, b, on_a, on_b = pair(version=2)
        begin(a, b, on_a, on_b)
        a("freeze")
        button(on_b, "release")
        b("reject")
        a("thaw")
        hc.wait_for(lambda: hc.wait_for(idle, 3), 3)
        say(drops(b) == 0, f"version 2, rejected while it waits: no drop: {drops(b)}")

        # A window that accepted nothing: as ever.
        a, b, on_a, on_b = pair()
        begin(a, b, on_a, on_b)
        before = source(a)
        b("reject")
        button(on_b, "release")
        read = b("read-all")
        say(read.startswith("bytes 0 open 0 ") and number(a, "sent") == 0 and number(a, "drag-cancelled") == before["cancelled"] + 1
            and not waits()["waiting"], f"a window that does not accept at the release is given nothing: {read}; {source(a)}")

        # Two programs: the next drag begins while the first's drop still waits.
        # (Four small windows, which are placed clear of one another.)
        for p in probes:
            p("thaw")
            p.close()
        probes.clear()
        hc.wait_for(lambda: not windows(), 3)
        a, b, d, c = probe(), probe(APP), probe(OTHER), probe()
        for p, colour in ((a, "3355aa"), (b, "aa5533"), (d, "22aa55"), (c, "aa22aa")):
            n = len(windows())
            p(f"toplevel 150 110 {colour}")
            hc.wait_for(lambda: len(windows()) > n, 3)
        for p in (b, d):
            p("clipboard")
            p("accept")
        time.sleep(1.5)  # (a window that steps aside has come to rest)
        open_ones = windows()

        def seen_of(w):
            # (Clear of the edges, where the grips are, and of the others' grips.)
            wider = lambda o: dict(o, x=o["x"] - 12, y=o["y"] - 12, width=o["width"] + 24, height=o["height"] + 24)  # noqa: E731
            found = [(x, y) for y in range(w["y"] + 12, w["y"] + w["height"] - 12, 2) for x in range(w["x"] + 12, w["x"] + w["width"] - 12, 2)
                     if not any(inside(wider(o), (x, y)) for o in open_ones if o is not w)]
            hc.check(found, f"{renderer}: a drop that waits: a part of each window is in sight: {open_ones}")
            return found[len(found) // 2]

        on_a, on_b, on_d, on_c = (seen_of(w) for w in open_ones)
        begin(a, b, on_a, on_b, asks="text/plain", how="copy say=first")
        # (Its source stopped, so that the first drop is still waiting as the second drag begins.)
        a("freeze")
        button(on_b, "release")
        seen = number(d, "dragged")
        held_up = waits()
        button(on_c, "press")
        c("drag copy say=second")
        motion(on_d)
        hc.wait_for(lambda: number(d, "dragged") > seen, 3)
        d("heard")
        d("asks 1 text/plain")
        button(on_d, "release")
        second = d("read-all")
        hc.wait_for(lambda: drops(d) == 1, 3)
        a("thaw")
        firsts = b("read-all")
        say(held_up["waiting"] and second.endswith("words second") and firsts.endswith("words first") and drops(b) == 1 and drops(d) == 1,
            f"a second drag begun while a drop waits: each window gets its own: {held_up}; {firsts}; {second}; drops {drops(b)}, {drops(d)}")

        # A program that drags and writes nothing; and nothing runs once the drop is told.
        a, b, on_a, on_b = pair()
        begin(a, b, on_a, on_b)
        a("freeze")
        button(on_b, "release")
        before = time.monotonic()
        motion((5, 590))
        answered = time.monotonic() - before
        hc.wait_for(lambda: drops(b) == 1, 3)
        took, left = time.monotonic() - before, waits()
        say(drops(b) == 1 and took < 2 and answered < 0.2 and not left["waiting"] and not left["timer"] and left["transfers"] == 1,
            f"the drop is told after {took:.2f} s, the pointer answered in {answered:.3f} s, and no timer runs for what is "
            f"still to come: {left}")
        a("thaw")
        read = b("read-all")
        say(read.endswith(GIVEN) and hc.wait_for(idle, 3), f"which arrives when it is written: {read}; {waits()}")

        # Escape, and the program that drags gone.
        a, b, on_a, on_b = pair()
        begin(a, b, on_a, on_b)
        a("freeze")
        button(on_b, "release")
        hc.ask(ctl, {"cmd": "test_key", "code": ESC})
        a("thaw")
        read = b("read-all")
        hc.wait_for(lambda: drops(b) == 1, 3)
        say(read.endswith(GIVEN) and drops(b) == 1, f"Escape after the release takes nothing back: {read}; {drops(b)}")
        a, b, on_a, on_b = pair()
        begin(a, b, on_a, on_b)
        a("freeze")
        button(on_b, "release")
        a.p.kill()
        read = b("read-all")
        say(read.startswith("bytes 0 open 0 ") and drops(b) == 0 and hc.wait_for(idle, 3),
            f"the program that drags ends while the drop waits: no drop, the read closed: {read}; {drops(b)}; {waits()}")
        probes.remove(a)

        # A window too busy to answer is not marked for our sake.
        a, b, on_a, on_b = pair()
        begin(a, b, on_a, on_b)
        button(on_b, "release")
        b("read-all")
        b("freeze")
        time.sleep(2.0)
        with open(log.name) as f:
            marked = [line for line in f if "did not answer a ping" in line]
        say(not marked and hc.wait_for(idle, 3), f"a window that answers nothing while its drop waits is not marked as not answering: {marked}")
        b("thaw")
    finally:
        for p in probes:
            p("thaw")
            p.close()
        for box in boxes:
            box.close()
        hc.stop(comp, log)
