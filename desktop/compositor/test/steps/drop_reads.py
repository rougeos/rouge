"""What a sandboxed app is given of another app's drag and copy (T3147; held.rs): a read of a drag is answered at
the drop and closed when the drag leaves or is cancelled, the drag is a copy, and the file types of a copy are not
among those it is told of. A program outside a sandbox, and another copy of the same app, are answered at once."""
import os
import time

SECONDS = (25, 0)

APP, OTHER = "org.example.App", "org.example.Other"
ESC, V = 1, 47
HOLDS = 64  # held.rs


def step(hc, renderer, target, work):
    # (No part of this is drawing's.)
    if renderer == "gles":
        return
    rt = os.path.join(work, f"{renderer}-drop-reads")
    os.mkdir(rt, 0o700)
    name = "wayland-drop-reads"
    path = os.path.join(rt, name)
    comp, ctl, cenv, log = hc.start(renderer, target, rt, name, {"ROUGE_COMPOSITOR_TEST_INPUT": "1"})
    probes, boxes = [], []
    say = lambda ok, what: hc.check(bool(ok), f"{renderer}: a sandboxed app's drags and copies: {what} (T3147)")

    def sandbox(**said):
        boxes.append(hc.Sandbox(rt, f"box-{len(boxes)}", path, engine="org.flatpak", **said))
        return boxes[-1]

    def probe(app=None, box=None):
        env = cenv
        if app or box:
            box = box or sandbox(app=app)
            env = dict(cenv, WAYLAND_DISPLAY=box.path)
        p = hc.Probe(target, env)
        probes.append(p)
        return p

    def windows():
        return sorted((w for w in hc.ask(ctl, {"cmd": "windows"})["windows"] if w["mapped"]), key=lambda w: w["id"])

    def pair(source, receiver):
        """A source's window and a receiver's, with a point of each that the other does not cover, and one of
        neither."""
        for p in probes:
            if p not in (source, receiver):
                p.close()
        probes[:] = [source, receiver]
        hc.wait_for(lambda: not windows(), 3)
        receiver("toplevel 200 150 aa5533")
        hc.wait_for(lambda: len(windows()) == 1, 3)
        source("toplevel 300 200 3355aa")
        hc.wait_for(lambda: len(windows()) == 2, 3)
        wr, ws = windows()
        inside = lambda w, p: w["x"] <= p[0] < w["x"] + w["width"] and w["y"] <= p[1] < w["y"] + w["height"]  # noqa: E731
        free = lambda w, o: next((x, y) for y in range(w["y"] + 2, w["y"] + w["height"], 4)  # noqa: E731
                                 for x in range(w["x"] + 2, w["x"] + w["width"], 4) if not inside(o, (x, y)))
        receiver("clipboard")
        receiver("accept")
        return free(ws, wr), free(wr, ws), (hc.SIZE[0] - 10, hc.SIZE[1] - 10)

    def button(at, state):
        hc.ask(ctl, {"cmd": "test_button", "x": at[0], "y": at[1], "state": state})

    def motion(at):
        hc.ask(ctl, {"cmd": "test_motion", "x": at[0], "y": at[1]})

    number = lambda p, q, i=1: int(p(q).split()[i])  # noqa: E731

    def begin(a, b, on_a, on_b, how="copy files"):
        """`a` drags from its window to over `b`'s, the button still down."""
        seen = number(b, "dragged")
        button(on_a, "press")
        a(f"drag {how}")
        motion(on_b)
        hc.wait_for(lambda: number(b, "dragged") > seen, 3)
        b("heard")  # (what it takes the drag with is sent at its next look)

    def answers(b, want):
        r = None

        def is_there():
            nonlocal r
            r = b("answers")
            return r == want
        hc.wait_for(is_there, 3)
        return r

    try:
        a, b = probe(), probe(APP)
        on_a, on_b, desk = pair(a, b)

        # Held to the drop.
        sent = number(a, "sent")
        begin(a, b, on_a, on_b, "move files")
        b("asks 1 text/uri-list")
        r = b("answers")
        say(r == "waiting 1 empty 0 given 0" and number(a, "sent") == sent,
            f"a read over its window waits, and the program that drags is not asked: {r}, {a('sent')}")
        r = b("actions")
        say(r == "actions 1", f"the drag over its window is a copy and nothing else: {r}")
        say(b("frame 300") == "done 1" and a("frame 300") == "done 1", "frames are drawn while a read waits")
        button(on_b, "release")
        a("frame 100")
        r = answers(b, "waiting 0 empty 0 given 1")
        say(r == "waiting 0 empty 0 given 1" and number(a, "sent") == sent + 1, f"the drop answers it: {r}, {a('sent')}")
        b("asks 1 text/uri-list")
        a("frame 100")
        r = answers(b, "waiting 0 empty 0 given 1")
        say(r == "waiting 0 empty 0 given 1", f"one asked after the drop is answered at once: {r}")

        # Escape, and leaving.
        for what, end in (("Escape", lambda: hc.ask(ctl, {"cmd": "test_key", "code": ESC})), ("the drag leaving", lambda: motion(desk))):
            sent = number(a, "sent")
            begin(a, b, on_a, on_b)
            b("asks 2 text/uri-list")
            end()
            r = answers(b, "waiting 0 empty 2 given 0")
            button(desk, "release")
            say(r == "waiting 0 empty 2 given 0" and number(a, "sent") == sent, f"{what} closes what waits, with nothing asked: {r}, {a('sent')}")

        # The bound.
        begin(a, b, on_a, on_b)
        b(f"asks {HOLDS + 2} text/plain")
        r = b("answers")
        say(r == f"waiting {HOLDS} empty 2 given 0", f"{HOLDS} reads wait at once, and one more is closed as it is asked: {r}")
        button(on_b, "release")
        a("frame 100")
        r = answers(b, f"waiting 0 empty 0 given {HOLDS}")
        say(r == f"waiting 0 empty 0 given {HOLDS}", f"and the drop answers those: {r}")

        # Readers that went away make room.
        begin(a, b, on_a, on_b)
        b(f"asks {HOLDS} text/plain")
        b("forget")
        b("asks 1 text/plain")
        r = b("answers")
        say(r == "waiting 1 empty 0 given 0", f"with {HOLDS} held whose reader is gone, a new read waits: {r}")
        button(on_b, "release")
        a("frame 100")
        answers(b, "waiting 0 empty 0 given 1")

        # Finished before any drop.
        over, dragged = number(a, "finished"), number(b, "dragged")
        begin(a, b, on_a, on_b)
        b("asks 1 text/uri-list")
        b("finish")
        motion(desk)
        r = answers(b, "waiting 0 empty 1 given 0")
        motion(on_b)
        hc.wait_for(lambda: number(b, "dragged") == dragged + 2, 3)
        b("heard")
        b("asks 1 text/uri-list")
        told = number(b, "dragged", 3)
        button(on_b, "release")
        a("frame 100")
        after = answers(b, "waiting 0 empty 0 given 1")
        # (The drop of a read that waited comes after what was read: let_go.rs.)
                hc.wait_for(lambda: number(b, "dragged", 3) > told, 3)
        say(number(a, "finished") == over and after == "waiting 0 empty 0 given 1",
            f"a finish while the drag only hovers is not passed on, and the drag goes on to a drop: {r}, {after}, {a('finished')}")
        b("finish")
        a("frame 100")
        say(number(a, "finished") == over + 1, f"the finish after the drop is: {a('finished')}")

        # Of an offer the drag had left.
        over, dragged = number(a, "finished"), number(b, "dragged")
        begin(a, b, on_a, on_b)
        motion(desk)
        motion(on_b)
        hc.wait_for(lambda: number(b, "dragged") == dragged + 2, 3)
        b("heard")
        button(on_b, "release")
        b("finish left")
        a("frame 100")
        say(number(a, "finished") == over, f"after the drop, a finish of an offer the drag had left is not passed on: {a('finished')}")
        b("finish")
        a("frame 100")
        say(number(a, "finished") == over + 1, f"and that of the dropped one is: {a('finished')}")

        # The source destroyed with the button held.
        sent = number(a, "sent")
        begin(a, b, on_a, on_b)
        b("asks 1 text/uri-list")
        a("drag-destroy")
        r = answers(b, "waiting 0 empty 1 given 0")
        button(on_b, "release")
        say(r == "waiting 0 empty 1 given 0" and number(a, "sent") == sent, f"a source destroyed while its program goes on: the read is closed at once: {r}")

        # A window that takes the drag and gives it up after the drop, and one that reads only then.
        for what, reads in (("with nothing read", False), ("having read after the drop", True)):
            over, cancelled, sent = number(a, "finished"), number(a, "drag-cancelled"), number(a, "sent")
            begin(a, b, on_a, on_b)
            button(on_b, "release")
            if reads:
                b("asks 1 text/uri-list")
                a("frame 100")
                r = answers(b, "waiting 0 empty 0 given 1")
                say(r == "waiting 0 empty 0 given 1", f"a read first made after the drop is answered: {r}")
            b("decline")
            hc.wait_for(lambda: number(a, "drag-cancelled") > cancelled, 3)
            say(number(a, "drag-cancelled") == cancelled + 1 and number(a, "finished") == over and number(a, "sent") == sent + reads,
                f"its offer destroyed with no finish, {what}, the drag ends as cancelled: {a('drag-cancelled')}, {a('finished')}, {a('sent')}")
        begin(a, b, on_a, on_b)
        b("asks 1 text/uri-list")
        r = b("answers")
        hc.ask(ctl, {"cmd": "test_key", "code": ESC})
        button(desk, "release")
        answers(b, "waiting 0 empty 1 given 0")
        say(r == "waiting 1 empty 0 given 0", f"and the next drag is as any: {r}")

        # A source with no copy among its actions, and receivers of both kinds.
        for version in (2, 3):
            a, b = probe(), probe(APP)
            b(f"clipboard {version}")
            on_a, on_b, desk = pair(a, b)
            over, left, sent = b("dragged"), b("drag-left"), number(a, "sent")
            cancelled = number(a, "drag-cancelled")
            button(on_a, "press")
            a("drag move-only files")
            motion(on_b)
            b("frame 300")
            button(on_b, "release")
            a("frame 100")
            hc.wait_for(lambda: number(a, "drag-cancelled") > cancelled, 3)
            told, leaves = b("dragged"), b("drag-left")
            say(told == over and leaves == left and number(a, "drag-cancelled") == cancelled + 1 and number(a, "sent") == sent,
                f"version {version}: a drag that may only move is not offered to it, and the drop is cancelled: {told}, {leaves}, {a('drag-cancelled')}, {a('sent')}")

        # An older receiver and a copy.
        a, b = probe(), probe(APP)
        b("clipboard 2")
        on_a, on_b, desk = pair(a, b)
        begin(a, b, on_a, on_b)
        b("asks 1 text/uri-list")
        r = b("answers")
        button(on_b, "release")
        a("frame 100")
        after = answers(b, "waiting 0 empty 0 given 1")
        say(r == "waiting 1 empty 0 given 0" and after == "waiting 0 empty 0 given 1", f"version 2: a copy waits for the drop: {r}, {after}")

        # The window under the drag destroyed just before the release.
        a, b = probe(), probe(APP)
        on_a, on_b, desk = pair(a, b)
        sent = number(a, "sent")
        begin(a, b, on_a, on_b)
        b("asks 1 text/uri-list")
        b("drop-main")
        button(on_b, "release")
        r = answers(b, "waiting 0 empty 1 given 0")
        say(r == "waiting 0 empty 1 given 0" and number(a, "sent") == sent, f"the window under the drag is gone at the release: nothing is read for it: {r}, {a('sent')}")

        a, b = probe(), probe(APP)
        on_a, on_b, desk = pair(a, b)

        # A second drag while the first's reads wait.
        begin(a, b, on_a, on_b)
        b("asks 1 text/uri-list")
        cancelled = number(a, "drag-cancelled")
        a("drag copy files")
        r = answers(b, "waiting 0 empty 1 given 0")
        say(r == "waiting 0 empty 1 given 0" and number(a, "drag-cancelled") == cancelled + 1,
            f"a second drag closes what waits of the first: {r}")
        motion((on_b[0] + 1, on_b[1]))
        b("heard")
        b("asks 1 text/uri-list")
        r = b("answers")
        button(on_b, "release")
        a("frame 100")
        after = answers(b, "waiting 0 empty 0 given 1")
        say(r == "waiting 1 empty 0 given 0" and after == "waiting 0 empty 0 given 1", f"and its own read waits for its own drop: {r}, {after}")

        # A program that drags and reads nothing at the drop.
        begin(a, b, on_a, on_b)
        b("asks 1 text/uri-list")
        a("freeze")
        button(on_b, "release")
        before = time.monotonic()
        drawn = b("frame 300")
        took = time.monotonic() - before
        a("thaw")
        a("frame 100")
        r = answers(b, "waiting 0 empty 0 given 1")
        say(drawn == "done 1" and took < 3 and r == "waiting 0 empty 0 given 1",
            f"the program that drags is stopped at the drop: nothing waits for it ({took:.2f} s), and its answer comes when it goes on: {r}")

        # A receiver that is stopped.
        begin(a, b, on_a, on_b)
        b("asks 1 text/uri-list")
        b("freeze")
        before = time.monotonic()
        hc.ask(ctl, {"cmd": "test_key", "code": ESC})
        button(desk, "release")
        drawn = a("frame 300")
        took = time.monotonic() - before
        b("thaw")
        r = answers(b, "waiting 0 empty 1 given 0")
        say(drawn == "done 1" and took < 3 and r == "waiting 0 empty 1 given 0", f"a stopped receiver makes nothing wait ({took:.2f} s): {r}")

        # Copies.
        click = lambda at: (button(at, "press"), button(at, "release"))  # noqa: E731
        a("clipboard")
        click(on_a)
        a("copy-files from-outside")
        click(on_b)
        hc.ask(ctl, {"cmd": "test_key", "code": V})
        told = b("told-types")
        b("asks 1 text/uri-list copy")
        r = answers(b, "waiting 0 empty 1 given 0")
        say("uri-list" not in told and "text/plain" in told and r == "waiting 0 empty 1 given 0",
            f"of another's copy it is not told the file types, and asking gives nothing: {told}; {r}")
        b("asks 1 text/plain copy")
        a("frame 100")
        r = answers(b, "waiting 0 empty 0 given 1")
        say(r == "waiting 0 empty 0 given 1", f"the text of that copy is pasted as ever: {r}")
        b("copy-files its-own")
        hc.ask(ctl, {"cmd": "test_key", "code": V})
        told = b("told-types")
        b("asks 1 text/uri-list copy")
        r = answers(b, "waiting 0 empty 0 given 1")
        say("uri-list" in told and r == "waiting 0 empty 0 given 1", f"its own copy of files it pastes: {told}; {r}")
        click(on_a)
        hc.ask(ctl, {"cmd": "test_key", "code": V})
        told = a("told-types")
        say("uri-list" in told, f"a program outside a sandbox is told the file types of an app's copy: {told}")

        # Who is answered at once.
        for what, app in (("a program outside a sandbox", None), ("the same app", APP)):
            source, receiver = probe(app), probe(app)
            on_a, on_b, desk = pair(source, receiver)
            begin(source, receiver, on_a, on_b, "move files")
            receiver("asks 1 text/uri-list")
            source("frame 100")
            r = answers(receiver, "waiting 0 empty 0 given 1")
            actions = receiver("actions")
            button(on_b, "release")
            say(r == "waiting 0 empty 0 given 1" and actions == "actions 3", f"{what} is answered at once, and may move: {r}, {actions}")

        # A sandbox that gives no app id.
        nameless = sandbox()
        for what, source, receiver in (("of one sandbox with no app id, one to the other", {"box": nameless}, {"box": nameless}),
                                       ("from outside to a sandbox with no app id", {}, {"box": nameless}),
                                       ("from a sandbox with no app id to an app", {"box": nameless}, {"app": APP})):
            source, receiver = probe(**source), probe(**receiver)
            on_a, on_b, desk = pair(source, receiver)
            begin(source, receiver, on_a, on_b)
            receiver("asks 1 text/uri-list")
            r = receiver("answers")
            button(on_b, "release")
            source("frame 100")
            after = answers(receiver, "waiting 0 empty 0 given 1")
            say(r == "waiting 1 empty 0 given 0" and after == "waiting 0 empty 0 given 1", f"{what}: the read waits for the drop: {r}, {after}")

        # Another app's drag, and the one that drags gone before the drop.
        a, b = probe(OTHER), probe(APP)
        on_a, on_b, desk = pair(a, b)
        begin(a, b, on_a, on_b)
        b("asks 1 text/uri-list")
        r = b("answers")
        say(r == "waiting 1 empty 0 given 0", f"a drag from another sandboxed app waits too: {r}")
        a.p.kill()
        r = answers(b, "waiting 0 empty 1 given 0")
        button(on_b, "release")
        say(r == "waiting 0 empty 1 given 0" and b("frame 300") == "done 1", f"the program that drags ends before the drop: the read is closed: {r}")
    finally:
        for p in probes:
            p.close()
        for box in boxes:
            box.close()
        hc.stop(comp, log)
