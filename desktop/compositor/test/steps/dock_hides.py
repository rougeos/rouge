"""The dock that hides until the pointer is at the screen's edge (T780, hiding.rs)."""
import json
import os
import select
import signal
import socket
import time

SECONDS = (71, 71)  # pixman and gles on a hosted runner, as the check prints them

DOCK, BAR = "org.rouge.Shell.dock", "org.rouge.Shell.bar"
# The dock: 400 by 56, 8 over the screen's bottom. Its color, and a column of the screen that only it is in.
WIDTH, HEIGHT, OVER = 400, 56, 8
COLOR = (0x22, 0x22, 0x22)
# hiding.rs: LEAVES, LOOK, LOOK_EVERY; minimize.rs: DOCK_WAITS; and the longest that a movement takes.
LEAVES, LOOK, LOOK_EVERY, WAITS, MOVES = 0.3, 4, 10, 5, 0.6


def step(hc, renderer, target, work):
    say = lambda ok, what: hc.check(ok, f"{renderer}: dock_hides: {what} (T780)")
    rt = os.path.join(work, f"{renderer}-dock-hides")
    folder = os.path.join(rt, "shell.d")
    os.makedirs(folder, 0o700)
    probe = os.path.abspath(os.path.join(target, "examples", "probe-client"))
    listeners = {}
    for name, keys in (("dock", f"order = 10\nreserves = yes\nzones = {DOCK}\nfeed = yes\ndock = {DOCK}\n"), ("bar", "order = 20\nfeed = yes\narea = org.rouge.Shell.column\n")):
        path = os.path.join(rt, name + ".sock")
        listeners[name] = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
        listeners[name].bind(path)
        listeners[name].listen(4)
        with open(os.path.join(folder, name + ".shell"), "w") as f:
            f.write(f"command = {probe} --connect {path}\n{keys}")
    # (With a notify socket the start asks the session's manager first: a stand-in, that agrees.)
    os.mkdir(os.path.join(rt, "bin"))
    with open(os.path.join(rt, "bin", "systemctl"), "w") as f:
        f.write("#!/bin/sh\n")
    os.chmod(f.name, 0o755)
    told = socket.socket(socket.AF_UNIX, socket.SOCK_DGRAM)
    told.bind(os.path.join(rt, "notify"))
    started = time.monotonic()
    comp, ctl, cenv, log = hc.start(renderer, target, rt, f"wayland-dock-hides-{renderer}",
                                    {"ROUGE_COMPOSITOR_TEST_INPUT": "1", "NOTIFY_SOCKET": os.path.join(rt, "notify"), "PATH": os.path.join(rt, "bin") + ":" + os.environ["PATH"]},
                                    ("--shell-folders", folder))
    cenv.pop("NOTIFY_SOCKET")
    W, H = hc.SIZE
    MID, EDGE, REST = W // 2, H - 1, H - OVER - HEIGHT
    pieces, probes = {}, []

    def ask(**req):
        return hc.told_to(ctl, req)

    def top():
        """The dock's first line on the screen, from above; None: it is not on it."""
        column = hc.png_rgba(ask(cmd="picture", rect=[MID - WIDTH // 2 + 20, REST - 4, 4, H - REST + 4])["png"])[2]
        return next((REST - 4 + y for y in range(H - REST + 4) if hc.close(hc.pixel(column, 1, y), COLOR)), None)

    def point(x, y, wait=0.0):
        ask(cmd="test_motion", x=x, y=y)
        time.sleep(wait)

    def button(state, x, y):
        ask(cmd="test_button", x=x, y=y, state=state)

    def away():
        """The pointer far from it, and it gone."""
        point(MID, 100)
        assert hc.wait_for(lambda: top() is None, 6), f"the dock is still at {top()}"

    def comes():
        return bool(hc.wait_for(lambda: top() == REST, 2))

    def out():
        """It out, with the pointer on it."""
        point(MID, EDGE)
        assert comes(), f"the dock did not come: {top()}"
        point(MID, REST + 20)

    def usable():
        return ask(cmd="scale")["outputs"][0]["usable"]

    def shows(zone=0, screen=""):
        return pieces["dock"](f"layer {DOCK} top {WIDTH} {HEIGHT} 222222 anchor=b margin=0,0,{OVER},0 exclusive={zone} keyboard=none {screen}".strip())

    def write(piece, word):
        assert pieces[piece]("feed-write " + (json.dumps(word) + "\n").encode().hex()) == "wrote"

    def win(app):
        return next((w for w in ask(cmd="windows")["windows"] if w["app_id"] == app), None)

    def app(name, color):
        p = hc.Probe(target, cenv)
        probes.append(p)
        p(f"toplevel 260 160 {color} app={name}")
        p("frame 500")
        return p

    def ready(timeout):
        """Whether the session's start was told that all is in, by then."""
        end = time.monotonic() + timeout
        while select.select([told], [], [], max(end - time.monotonic(), 0))[0]:
            if "READY=1" in told.recv(4096).decode(errors="replace").split("\n"):
                return True
        return False

    def areas():
        """How often the windows' area was another."""
        with open(log.name) as f:
            return f.read().count("the usable area is now")

    def frames():
        return ask(cmd="frames")["frames"]["drawn"]

    try:
        pieces["dock"], pieces["bar"] = (hc.ShellProbe(listeners[k]) for k in ("dock", "bar"))
        pieces["bar"](f"layer {BAR} top 0 28 444444 anchor=tlr exclusive=28 keyboard=none")

        # The session's start.
        early = ready(0.3)
        shows()
        in_time, took = ready(1), time.monotonic() - started
        say(not early and in_time and took < 2, f"the session's start waits for a dock that hides, and no longer than for its first commit: {early}, {in_time} after {took:.2f} s")
        seen = [top() for _ in range(6)]
        whole = [0, 28, W, H - 28]
        say(seen == [None] * 6 and usable() == whole, f"it is away from its first picture on, and keeps no room: {seen}, {usable()}")

        # What brings it.
        got = {}
        for name, at in (("beside it", (MID - WIDTH // 2 - 5, EDGE)), ("over the edge", (MID, EDGE - 4)), ("where it would be", (MID, REST + 20))):
            point(*at, 0.4)
            got[name] = top()
        enters = pieces["dock"]("pointer").split()[1]
        say(got == dict.fromkeys(got) and enters == "0", f"it stays away for a pointer beside it at the edge, over the edge and where it would be, and hears nothing of one: {got}, {enters}")
        pieces["bar"](f"layer over top {W} {H} 000000 keyboard=none")
        pieces["bar"]("layer-input over 0 0 1 1")
        point(MID, REST + 20, 0.4)
        enters = pieces["dock"]("pointer").split()[1]
        pieces["bar"]("layer-destroy over")
        hc.check(enters == "0", f"{renderer}: dock_hides: nor does it hear of one through a surface over it: {enters} (T2487)")
        point(MID, EDGE)
        came = comes()
        point(MID, REST + 20, 0.2)
        at = pieces["dock"]("pointer").split()[-2:]
        say(came and [float(v) for v in at] == [WIDTH / 2, 20], f"it comes for a pointer at the edge over its width, and has the pointer where it is seen: {came}, {at}")

        away()
        pieces["dock"](f"layer-input {DOCK} 100 20 200 {HEIGHT - 20}")
        point(MID - 120, EDGE, 0.5)
        beside = top()
        point(MID, EDGE)
        came = comes()
        pieces["dock"](f"layer-input {DOCK} 0 0 {WIDTH} {HEIGHT}")
        say(beside is None and came, f"it comes only over the part of it that takes the pointer: {beside}, {came}")

        # What keeps it.
        point(MID, H - 4, 1)
        under = top()
        point(MID, REST - 40, LEAVES / 2)
        point(MID, REST + 20, 1)
        back = top()
        point(MID, REST - 40, LEAVES / 2)
        soon = top()
        gone = hc.wait_for(lambda: top() is None, LEAVES + MOVES + 0.5)
        say((under, back, soon, bool(gone)) == (REST, REST, REST, True), f"it stays for a pointer under it, and for one that is back at once, and goes a moment after the pointer: {under}, {back}, {soon}, {gone}")
        out()
        button("press", MID, REST + 20)
        point(MID, 200, 1.2)
        held = top()
        button("release", MID, 200)
        gone = hc.wait_for(lambda: top() is None, LEAVES + MOVES + 0.5)
        out()
        point(MID, 200)
        button("press", MID, 200)
        other = hc.wait_for(lambda: top() is None, LEAVES + MOVES + 0.5)
        button("release", MID, 200)
        say(held == REST and gone and other, f"it stays while a button is held that was pressed on it, and goes after; one pressed elsewhere once the pointer has left changes nothing: {held}, {gone}, {other}")
        button("press", MID, 200)
        point(MID, EDGE, 0.6)
        held = top()
        button("release", MID, EDGE)
        came = comes()
        away()
        say(held is None and came, f"it does not come for a pointer that drags, but once that lets go at the edge: {held}, {came}")

        # Its menus and cards, and the keyboard.
        out()
        opened = pieces["dock"](f"popup-of {DOCK} 40 120 60 886600")
        point(MID, 100, 1.2)
        stays = top()
        pieces["dock"]("popup-destroy")
        gone = hc.wait_for(lambda: top() is None, LEAVES + MOVES + 0.5)
        pieces["dock"](f"popup-of {DOCK} 40 120 60 886600")
        came = comes()
        pieces["dock"]("popup-destroy")
        goes = hc.wait_for(lambda: top() is None, LEAVES + MOVES + 0.5)
        say(stays == REST and gone and came and goes, f"it stays while a popup of its is open, and comes for one: {opened}, {stays}, {gone}, {came}, {goes}")
        out()
        point(MID, 100)
        pieces["dock"](f"popup-of {DOCK} 40 120 60 886600")
        time.sleep(1)
        stays = top()
        pieces["dock"]("popup-destroy")
        gone = hc.wait_for(lambda: top() is None, LEAVES + MOVES + 0.5)
        say(stays == REST and gone, f"one that opens once the pointer has left, before it went, keeps it: {stays}, {gone}")
        pieces["dock"](f"layer-keyboard {DOCK} exclusive")
        came = comes()
        time.sleep(LEAVES + MOVES)
        stays = top()
        pieces["dock"](f"layer-keyboard {DOCK} none")
        gone = hc.wait_for(lambda: top() is None, LEAVES + MOVES + 0.5)
        say(came and stays == REST and gone, f"with the keyboard it comes and stays while it has it: {came}, {stays}, {gone}")

        # Its program does not answer.
        with open(f"/proc/{comp.pid}/task/{comp.pid}/children") as f:
            pid = next(int(p) for p in f.read().split() if b"dock.sock" in open(f"/proc/{p}/cmdline", "rb").read())
        os.kill(pid, signal.SIGSTOP)
        try:
            point(MID, EDGE)
            came = comes()
            away()
        finally:
            os.kill(pid, signal.SIGCONT)
        say(came, f"it comes and goes while its program does not answer: {came}")

        # Nothing of it runs at rest, nor for a pointer elsewhere.
        time.sleep(1)
        n = frames()
        time.sleep(1.5)
        rest = frames() - n
        n = frames()
        point(MID, EDGE)
        comes()
        moving = frames() - n
        away()
        say(rest == 0 and moving >= 5, f"no frame is drawn while it is away, and it moves in several: {rest}, {moving}")

        # What its program is told of it (T2450).
        told_of = lambda: pieces["dock"]("output-told")
        first = told_of()
        pieces["dock"]("scale-order")
        out()
        came = told_of()
        point(MID, 100, LEAVES / 2)
        point(MID, REST + 20, 0.6)
        stayed = told_of()
        away()
        went = told_of()
        pieces["dock"](f"layer-commit {DOCK} damage")
        still = told_of()
        else_ = pieces["dock"]("scale-order")
        say((first, came, stayed, went, still) == ("enter 1 leave 1", "enter 2 leave 1", "enter 2 leave 1", "enter 2 leave 2", "enter 2 leave 2") and else_ == "none",
            f"its program is told that it left the screen, and that it is on it again, once each, and of no scale: {first}; {came}; {stayed}; {went}; {still}; {else_}")
        late = pieces["dock"]("output-told 0")
        out()
        came = told_of()
        away()
        went = told_of()
        say((late, came, went) == ("enter 3 leave 3", "enter 5 leave 3", "enter 5 leave 5"), f"a screen that the program asks for once more while it is away is one it is not on: {late}; {came}; {went}")

        # How often its program draws while it is away (T2470).
        done = lambda ms: int(pieces["dock"](f"layer-frames {DOCK} {ms}").split()[1])
        rest, paces = done(2500), []
        for change in (lambda: ask(cmd="set_scale", scale=1.25), lambda: ask(cmd="set_scale", scale=1), lambda: pieces["dock"](f"layer-draw {DOCK} {WIDTH - 40} {HEIGHT} 222222"),
                       lambda: pieces["dock"](f"layer-draw {DOCK} {WIDTH} {HEIGHT} 222222")):
            change()
            paces.append(done(700))
        time.sleep(1)
        later = done(2500)
        away()
        say(rest <= 4 and min(paces) >= 10 and later <= 4, f"away, its program draws once a second, and at the screen's pace for a moment after another scale or size: {rest} in 2.5 s, {paces} in 0.7 s each, {later} in 2.5 s")

        # Its program's word.
        write("dock", {"dock": "look"})
        said = time.monotonic()
        came = comes()
        time.sleep(max(0, said + LOOK - 0.5 - time.monotonic()))
        stays = top()
        gone = hc.wait_for(lambda: top() is None, 0.5 + MOVES + 0.7)
        write("dock", {"dock": "look"})
        time.sleep(0.6)
        again = top()
        say(came and stays == REST and gone and again is None, f"its program's word shows it for {LOOK} s, and not again so soon: {came}, {stays}, {gone}, {again}")

        # A window over the whole screen.
        a = app("a", "3355aa")
        w = win("a")
        for state in ("press", "release"):
            button(state, w["x"] + 60, w["y"] + 40)
        out()
        a("fullscreen on")
        a("frame 500")
        time.sleep(0.3)
        over = top()
        point(MID, 100)
        point(MID, EDGE, 0.6)
        edge = top()
        time.sleep(max(0, said + LOOK_EVERY + 0.3 - time.monotonic()))
        write("dock", {"dock": "look"})
        time.sleep(0.6)
        word = top()
        point(MID, 100)
        a("fullscreen off")
        a("frame 500")
        time.sleep(0.5)
        after = top()
        say((win("a")["mode"]["mode"] != "fullscreen", over, edge, word, after) == (True, None, None, None, None), f"over a full-screen window it is not shown, by the edge or by the word, nor after for that word: {over}, {edge}, {word}, {after}")
        write("dock", {"dock": "look"})
        came = comes()
        away()
        for state in ("press", "release"):
            button(state, w["x"] + 60, w["y"] + 40)
        a("fullscreen on")
        a("frame 500")
        full = win("a")["mode"]["mode"]
        point(MID, EDGE, 0.8)
        a("fullscreen off")
        seen = [top()]
        a("frame 100")
        until = time.monotonic() + 0.8
        while time.monotonic() < until:
            seen.append(top())
        seen = [y for y in seen if y is not None]
        away()
        say(came and full == "fullscreen" and seen and seen[0] > REST + 4 and seen[-1] == REST,
            f"such a word does not count as heard; and as full screen ends with the pointer at the edge, the dock comes only then: {came}, {full}, {seen[:3]} to {seen[-1:]}")

        # A minimized window waits in it.
        a("minimize")
        time.sleep(WAITS + 1)
        got = win("a")["minimized"], top(), a("can-minimize")
        say(got == (True, None, "can 1"), f"a window minimized while it is away stays so, and does not bring it: {got}")
        for held in ({"motion": "reduced"}, {"motion": "full"}):
            write("bar", held)
            time.sleep(0.2)
            n = frames()
            point(MID, EDGE)
            ok = comes()
            held["frames"] = frames() - n
            away()
            assert ok
            if held["motion"] == "reduced":
                few = held["frames"]
        say(few <= 3 < held["frames"], f"with reduced motion it is there at once: in {few} frames, and in {held['frames']} else")

        # The choice, with a zoomed window.
        b = app("b", "aa5533")
        b("maximize")
        b("frame 500")
        size = lambda: (lambda w: (w["y"], w["height"]))(win("b"))
        hc.wait_for(lambda: size() == (28, H - 28), 3)
        before = size()
        point(MID, EDGE)
        came = comes()
        pieces["dock"](f"layer-zone {DOCK} {HEIGHT}")
        b("frame 500")
        point(MID, 100, 1)
        kept = top(), size(), usable()[3]
        point(MID, EDGE, 0.1)
        pieces["dock"](f"layer-zone {DOCK} 0")
        seen = [top() for _ in range(6)]
        b("frame 500")
        time.sleep(1)
        chosen = seen == [REST] * 6, top(), size(), usable()
        point(MID, 100)
        gone = hc.wait_for(lambda: top() is None, LEAVES + MOVES + 0.5)
        room = H - 28 - HEIGHT - OVER
        say(came and before == (28, H - 28) and kept == (REST, (28, room), room), f"with its room kept again it stays, and a zoomed window ends above it: {before}, {kept}")
        say(chosen == (True, REST, (28, H - 28), whole) and gone, f"as it begins to hide the window has the room, and it stays out until the pointer at the edge has left: {chosen}, {gone}")

        # Another start of its program, and another screen, with the zoomed window's sizes meanwhile.
        n = areas()
        pieces["dock"].close()
        pieces["dock"] = hc.ShellProbe(listeners["dock"])
        shows()
        seen = [top() for _ in range(6)]
        sizes = size(), areas() - n
        point(MID, EDGE)
        came = comes()
        away()
        say(seen == [None] * 6 and came and sizes == ((28, H - 28), 0), f"its program ends and starts again: it is away, comes as before, and the windows' area is not another in between: {seen}, {came}, {sizes}")
        first = told_of()
        pieces["dock"](f"layer-zone {DOCK} {HEIGHT}")
        b("frame 500")
        room_kept = top(), told_of()
        pieces["dock"](f"layer-zone {DOCK} 0")
        b("frame 500")
        away()
        went = told_of()
        say((first, room_kept, went) == ("enter 1 leave 1", (REST, "enter 2 leave 1"), "enter 2 leave 2"), f"one that keeps its room again while it is away is told that it is on the screen: {first}, {room_kept}, {went}")
        second = ask(cmd="test_screen_add", width=W, height=H)["output"]
        time.sleep(0.3)
        n = areas()
        pieces["dock"](f"layer-destroy {DOCK}")
        shows(screen="screen=1")
        look = lambda: hc.png_rgba(hc.ask(ctl, {"cmd": "picture", "output": second})["png"])[2]
        there = lambda: hc.close(hc.pixel(look(), MID - WIDTH // 2 + 20, REST + 10), COLOR)
        seen = [there() for _ in range(4)]
        point(W + MID, EDGE)
        came = hc.wait_for(there, 2)
        first = top()
        point(MID, 100)
        gone = hc.wait_for(lambda: not there(), LEAVES + MOVES + 0.5)
        say(seen == [False] * 4 and came and first is None and gone and (size(), areas() - n) == ((28, H - 28), 0), f"on another screen it is away too, and comes at that one's edge: {seen}, {came}, {first}, {gone}, {size()}, {areas() - n}")
    finally:
        for x in probes:
            x.close()
        for s in pieces.values():
            s.close()
        hc.stop(comp, log)
        for l in (*listeners.values(), told):
            l.close()
