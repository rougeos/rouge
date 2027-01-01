"""Asking windows to close (closing.rs): before an end (T933), and those of apps that are to quit (T111)."""
import importlib.util
import json
import os
import signal
import socket
import time

DOCK = "org.rouge.Shell.dock"
SECONDS = (155, 115)  # pixman and gles on a hosted runner (with the waits of T2656, estimated)

BAR = "org.rouge.Shell.menu-bar"


def step(hc, renderer, target, work):
    rt = os.path.join(work, f"{renderer}-closing")
    folder = os.path.join(rt, "shell.d")
    os.makedirs(folder, 0o700)
    probe = os.path.abspath(os.path.join(target, "examples", "probe-client"))
    path = os.path.join(rt, "desk.sock")
    listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    listener.bind(path)
    listener.listen(4)
    with open(os.path.join(folder, "desk.shell"), "w") as f:
        f.write(f"command = {probe} --connect {path}\nfeed = yes\nends = yes\n")
    comp, ctl, cenv, log = hc.start(renderer, target, rt, f"wayland-closing-{renderer}", {
        "ROUGE_COMPOSITOR_TEST_INPUT": "1", "ROUGE_COMPOSITOR_TEST_PING_MS": "500"}, ("--shell-folders", folder))
    probes, desk = [], None
    say = lambda ok, what: hc.check(ok, f"{renderer}: {what} (T933)")

    def press():
        for state in ("press", "release"):
            hc.told_to(ctl, {"cmd": "test_button", "x": 10, "y": 10, "state": state})
        time.sleep(0.2)

    def order(word):
        desk("feed-write " + (json.dumps({"end": word}) + "\n").encode().hex())
        time.sleep(0.5)

    def ending():
        """What the piece was last told is left, or None."""
        states = [v for v in map(json.loads, json.loads(desk("feed"))["lines"]) if "focus" in v]
        return (states[-1].get("ending") or {}).get("left")

    def refusals():
        return sum(json.loads(l).get("end") == "refused" for l in json.loads(desk("feed"))["lines"])

    def press_a_window():
        """A press that goes to another client than the piece."""
        w = next(w for w in hc.ask(ctl, {"cmd": "windows"})["windows"] if w["focused"])
        for state in ("press", "release"):
            hc.told_to(ctl, {"cmd": "test_button", "x": w["x"] + 40, "y": w["y"] + 40, "state": state})
        time.sleep(0.2)

    def closes(p):
        return int(p("pings").split()[3])

    def ends():
        return hc.ask(ctl, {"cmd": "test_places"})["restore"]["ends"]

    def window(width=300):
        p = hc.Probe(target, cenv)
        probes.append(p)
        p(f"toplevel {width} 200 3355aa")
        return p

    def width_in_front():
        return next((w["width"] for w in hc.ask(ctl, {"cmd": "windows"})["windows"] if w["focused"]), None)

    try:
        desk = hc.ShellProbe(listener)
        desk(f"layer {BAR} top 0 28 222222 anchor=tlr exclusive=28 keyboard=none")
        # One with a window, one with a dialog over its window, one that will not answer, and
        # one that named its window to the compositor and so is not asked.
        plain, asking, deaf, named = window(), window(), window(280), hc.Probe(target, cenv)
        probes.append(named)
        plain("shape ear")
        r = asking("d open dlg 120 80 cc2222 over=main")
        named("s get s1 - 1")
        r2 = named("s open w 200 150 228844 name=a in=s1")
        time.sleep(0.5)
        say(len(hc.ask(ctl, {"cmd": "windows"})["windows"]) == 5, f"four apps have a window open, one a dialog too: {r}; {r2}")
        say(ending() is None, f"no end ordered, nothing about one on the feed: {ending()}; {r} {r2}")

        order("begins")
        say(ending() is None and closes(plain) == 0 and not ends(), f"an order with no press on the piece does nothing: {ending()}, {closes(plain)} closes")

        deaf("nopong on")
        press()
        order("begins")
        at_once = width_in_front()
        time.sleep(1.5)
        # One that asks inside its window shows no dialog: it comes forward, the last used of all on top.
        say((at_once, width_in_front()) == (120, 280), f"a window that still stands a moment after it was asked comes forward, not at once: {at_once}, {width_in_front()}")
        left = ending()
        say(closes(plain) == 1 and ends(), f"with a press, a window is asked to close and the end is under way: {closes(plain)} closes")
        say(plain("words") == "words 1 before 1", f"it is told just before that the close is not the person's own of this window: {plain('words')} (T3032)")
        say(closes(asking) == 0, f"a dialog and the window it holds are not asked: {closes(asking)} closes")
        say(closes(named) == 0, f"an app that named its window is not asked: {closes(named)} closes")
        say(left is not None and len(left) == 3 and sorted(a["answers"] for a in left) == [False, True, True],
            f"the piece is told the three left, one not answering: {left}")

        press()
        order("begins")
        say(closes(plain) == 1, f"a second order while one stands asks nobody again: {closes(plain)} closes")

        # A window that opens meanwhile is not asked, and counts for its app.
        plain("extra 1 100 80 aaaa22 newbind")
        time.sleep(0.3)
        plain("drop-main")
        time.sleep(0.5)
        say(closes(plain) == 1 and len(ending()) == 3, f"a window opened meanwhile is not asked, and its app is still left: {closes(plain)} closes, {ending()}")
        plain.close()
        time.sleep(0.5)
        say(len(ending()) == 2, f"an app that has gone is left out: {ending()}")

        asking("d close dlg")
        time.sleep(0.5)
        say(closes(asking) == 1, f"the dialog gone, its window is asked: {closes(asking)} closes")

        order("back")
        say(ending() is None and not ends(), f"taken back: nothing on the feed, and the session goes on: {ending()}")

        press()
        order("begins")
        say(ends(), "a new press gives a new order")
        order("back")

        # An end that waits for work: the person has pressed elsewhere by the time it is ordered.
        said = json.loads([l for l in json.loads(desk("feed"))["lines"] if '"focus"' in l][-1])
        say(said.get("canEnd") is True, f"the piece is told it may order an end: {said.get('canEnd')}")
        before = refusals()
        press()
        press_a_window()
        order("begins")
        say(not ends() and refusals() == before + 1, f"with the press gone elsewhere an order is refused, and said so: {ends()}, {refusals() - before}")
        press()
        order("later")
        press_a_window()
        order("begins")
        say(ends(), "a press taken for later orders the end after presses elsewhere")
        order("back")
        press()
        order("later")
        order("back")
        press_a_window()
        order("begins")
        say(not ends(), "taking it back drops the press taken for later")
        before = refusals()
        order("later")
        order("begins")
        say(not ends() and refusals() == before + 2, f"later with no press on the piece is refused, and keeps none: {ends()}, {refusals() - before} refused")
        press()
        order("begins")
        say(ends(), "and a new press orders the end again")
        desk("feed-close")
        say(bool(hc.wait_for(lambda: not ends(), 5)), "the piece's feed gone, the order is taken back: the record runs on")
    finally:
        for p in probes + ([desk] if desk else []):
            p.close()
        listener.close()
        hc.stop(comp, log)
    quitting(hc, renderer, target, work)
    copies(hc, renderer, target, work)
    locked(hc, renderer, target, work)


def copies(hc, renderer, target, work):
    """Task Manager's order to quit copies of an app (T1151): by their starts, from the image's Task Manager
    alone, with a press on it. A stand-in for it, and copies of one test app."""
    rt = os.path.join(work, f"{renderer}-copies")
    entries, starts = os.path.join(rt, "applications"), os.path.join(rt, "starts")
    folder = os.path.join(rt, "shell.d")
    for made in (entries, starts, folder):
        os.makedirs(made, 0o700)
    probe = os.path.abspath(os.path.join(target, "examples", "probe-client"))
    path = os.path.join(rt, "desk.sock")
    listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    listener.bind(path)
    listener.listen(4)
    with open(os.path.join(folder, "desk.shell"), "w") as f:
        f.write(f"command = {probe} --connect {path}\nfeed = yes\napps = yes\n")
    MANAGER, NOTES, PAINT = "com.rougeos.TaskManager", "org.example.Notes", "org.example.Paint"
    for app in (MANAGER, NOTES, PAINT):
        open(os.path.join(entries, f"{app}.desktop"), "w").close()
    # The base's memory guard, stood in for as paused.py does: it says which unit is paused.
    spec = importlib.util.spec_from_file_location("paused_step", os.path.join(os.path.dirname(__file__), "paused.py"))
    paused = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(paused)
    guard = paused.Guard(os.path.join(rt, "memory"))
    comp, ctl, cenv, log = hc.start(renderer, target, rt, f"wayland-copies-{renderer}", {
        "ROUGE_COMPOSITOR_TEST_INPUT": "1", "ROUGE_COMPOSITOR_TEST_MEMORY_LOOK_MS": "150", "ROUGE_COMPOSITOR_TEST_MEMORY": guard.path}, ("--shell-folders", folder))
    probes, boxes, desk = [], [], None
    say = lambda ok, what: hc.check(ok, f"{renderer}: {what} (T1151)")
    closes = lambda *of: [int(p("pings").split()[3]) for p in of]
    start_of = lambda n: f"{n:032x}"

    def unit(name, n):
        """Who connects from now on is in this unit, which is its `n`th start of all."""
        group = f"/user.slice/user-1000.slice/user@1000.service/app.slice/{name}"
        # As a person's service manager keeps it: a link beside its units, in place of the one before.
        link = os.path.join(starts, f"invocation:{name}")
        os.symlink(start_of(n), link + ".new")
        os.replace(link + ".new", link)
        hc.ask(ctl, {"cmd": "test_units", "entries": entries, "group": group, "starts": starts})

    def program(name, n, color="3355aa", flags=""):
        unit(name, n)
        p = hc.Probe(target, cenv)
        probes.append(p)
        size = "200 150" if name.startswith(f"app-{NOTES}") else "500 400" if name.startswith(f"app-{MANAGER}") else "260 150"
        p(f"toplevel {size} {color}{flags}")
        p.unit = (name, n)
        time.sleep(0.3)
        return p

    def copy(n):
        return program(f"app-{NOTES}@{n}.service", n)

    def press_on(width):
        """A press in the window of that width, at a point of it that no other window covers."""
        all_of = hc.ask(ctl, {"cmd": "windows"})["windows"]
        of = [w for w in all_of if w["width"] == width]
        assert len(of) == 1, f"one window of width {width}: {of}"
        boxes = [w.get("frame") or w for w in all_of if w is not of[0]]
        covered = lambda x, y: any(b["x"] <= x < b["x"] + b["width"] and b["y"] <= y < b["y"] + b["height"] for b in boxes)
        w = of[0]
        x, y = next((x, y) for y in range(w["y"] + 10, w["y"] + w["height"], 10) for x in range(w["x"] + 10, w["x"] + width, 10) if not covered(x, y))
        for state in ("press", "release"):
            hc.told_to(ctl, {"cmd": "test_button", "x": x, "y": y, "state": state})
        time.sleep(0.2)
        is_on = next(w["focused"] for w in hc.ask(ctl, {"cmd": "windows"})["windows"] if w["width"] == width)
        hc.check(is_on, f"{renderer}: the press lands in the window of width {width} (T1151)")
        return is_on

    def order(by, *copies, by_version="order"):
        """One order: each of `copies` a unit's number, or a tuple of those of one launch."""
        unit(*by.unit)  # (Its connection for orders is of its own unit too.)
        said = by(f"q {by_version} " + " ".join(",".join(start_of(n) for n in (c if isinstance(c, tuple) else (c,))) for c in copies))
        time.sleep(0.5)
        return said

    try:
        desk = hc.ShellProbe(listener)
        guard.watched()
        desk(f"layer {BAR} top 0 28 222222 anchor=tlr exclusive=28 keyboard=none")
        one, two = copy(1), copy(2)
        # Task Manager's window is the last, so on top, and of a width that no other has.
        manager = program(f"app-{MANAGER}.service", 1000, "228844")

        said = order(manager, 1)
        say(said == "refused" and closes(one, two) == [0, 0], f"an order with no press asks nobody: {said!r}, {closes(one, two)}")

        is_on = press_on(500)
        said = order(manager, 1)
        say(is_on and said == "asked0" and closes(one, two) == [1, 0], f"with a press the named copy is asked, and the other left alone: {is_on}, {said!r}, {closes(one, two)}")
        said = order(manager, 2)
        say(said == "refused" and closes(one, two) == [1, 0], f"the same press counts once: {said!r}, {closes(one, two)}")

        # The first copy goes, and another starts meanwhile: what names the first leaves it alone.
        one.close()
        later = copy(3)
        press_on(500)
        said = order(manager, 1)
        say(said == "no_window0 done" and closes(two, later) == [0, 0], f"a copy that went asks nobody, not one that started since: {said!r}, {closes(two, later)}")

        press_on(500)
        said = order(manager, 77)
        say(said == "no_window0 done" and closes(two, later) == [0, 0], f"a start with no window: {said!r}, {closes(two, later)}")

        # An ordinary app, with a press on it too, is offered nothing.
        other = program("app-org.example.Other@1.service", 5)
        # (On top now, and in the place of the manager's in width: the press is on it.)
        of = [w for w in hc.ask(ctl, {"cmd": "windows"})["windows"] if w["focused"]][0]
        for state in ("press", "release"):
            hc.told_to(ctl, {"cmd": "test_button", "x": of["x"] + 100, "y": of["y"] + 75, "state": state})
        time.sleep(0.2)
        said = order(other, 2)
        say(said == "none" and closes(two, later) == [0, 0], f"an ordinary app is offered no such order: {said!r}, {closes(two, later)}")
        globals_of = (other("globals"), manager("globals"))
        say(["rouge_quit_manager_v1" in g.split() for g in globals_of] == [False, True], "the manager is offered to Task Manager alone")
        other.close()
        time.sleep(0.3)

        # A copy with a question of its own: asked, it shows a dialog; the person says no, and it stays.
        # A copy whose own unit has ended (41) and whose sandbox's unit (3) lives on with the window,
        # one with a window, and one with none: an answer each.
        press_on(500)
        said = order(manager, 2, (41, 3), 77)
        say(said == "asked0 asked1 no_window2" and closes(two, later) == [1, 1], f"one press, an answer for each copy, by any live unit of it: {said!r}, {closes(two, later)}")
        later.close()
        two("d open dlg 120 80 cc2222 over=main")
        time.sleep(1)
        focused = [w["width"] for w in hc.ask(ctl, {"cmd": "windows"})["windows"] if w["focused"]]
        say(focused == [120] and manager("q told") == said, f"its question is in front and nothing more is said: {focused}, {manager('q told')!r}")
        two("d close dlg")
        kept = hc.wait_for(lambda: manager("q told") == f"{said} stays0=1 done", 9)
        say(bool(kept), f"5 s after the person said no, it is told that a window stays: {manager('q told')!r}")

        answering(hc, renderer, say, copy, program, manager, order, press_on, desk, guard)

        # Two copies of one app of X11: the windows of each come from its X server, in a unit of its own,
        # through the app's security context (os/docs/x11-apps.md). The first has a window of Wayland too.
        app = "org.example.X-Film"
        k = lambda n: "org.example.X\\x2dFilm-%d" % n
        scope = lambda n: f"app-flatpak-{k(n)}.scope"

        def boxed(n, group, start, width, engine="org.flatpak"):
            """A window of the app's start `n`, from the unit `group`; no engine: a program in no sandbox."""
            unit(group, start)
            env = cenv
            if engine:
                boxes.append(hc.Sandbox(rt, f"box-{len(boxes)}", os.path.join(rt, f"wayland-copies-{renderer}"), engine=engine, app=app, instance=str(n)))
                env = dict(cenv, WAYLAND_DISPLAY=boxes[-1].path)
            p = hc.Probe(target, env)
            probes.append(p)
            p(f"toplevel {width} 120 3355aa")
            time.sleep(0.3)
            return p

        # (The scopes' starts are 30 and 31; the servers have starts of their own.)
        unit(scope(1), 30)
        unit(scope(2), 31)
        x_one = boxed(1, f"rouge-x11@{k(1)}.service", 40, 201)
        w_one = boxed(1, scope(1), 30, 202)
        x_two = boxed(2, f"rouge-x11-nocard@{k(2)}.service", 41, 203)
        # Neither of these is the first copy's server.
        bare = boxed(1, f"rouge-x11@{k(1)}.service", 40, 204, engine=None)
        other_box = boxed(1, f"rouge-x11@{k(1)}.service", 40, 205, engine="org.example.Sandbox")
        every = (x_one, w_one, x_two, bare, other_box)
        press_on(500)
        said = order(manager, 30)
        say(said == "asked0" and closes(*every) == [1, 1, 0, 0, 0], f"an X11 app's copy is asked by its scope's start, its windows of both kinds and no others: {said!r}, {closes(*every)} (T2798)")
        press_on(500)
        said = order(manager, 31)
        say(said == "asked0" and closes(*every) == [1, 1, 1, 0, 0], f"the other copy's order asks its window alone: {said!r}, {closes(*every)} (T2798)")

        # Its app paused as memory runs out, its X server not: its window stands all the same.
        paused_at = lambda width: next(w["paused"] for w in hc.ask(ctl, {"cmd": "windows"})["windows"] if w["width"] == width)
        guard.tell((31, scope(2), app, 100 << 20))
        time.sleep(1)
        shown = [paused_at(w) for w in (201, 203, 204)]
        say(shown == [False, True, False], f"an X11 window is paused with its app's scope: {shown} (T2798)")
        guard.tell()
        time.sleep(1)
        for p in every:
            p.close()
        time.sleep(0.5)

        # A dialog that stands as the order comes: it is brought forward and the window not asked.
        two("d open dlg 120 80 cc2222 over=main")
        press_on(500)
        said = order(manager, 2)
        focused = [w["width"] for w in hc.ask(ctl, {"cmd": "windows"})["windows"] if w["focused"]]
        say(said == "asked0" and closes(two) == [1] and focused == [120], f"an unsaved question is brought forward, not answered: {said!r}, {closes(two)}, {focused}")
        two("d close dlg")
        time.sleep(0.5)
        say(closes(two) == [2], f"the dialog gone, its window is asked: {closes(two)}")

        # One that is paused as it is asked has not read the word to close: it comes forward once it runs
        # again and still stands a moment later.
        held_up = program(f"app-{PAINT}@7.service", 7, "887722", f" app={PAINT}")
        held_up("shape ear")
        guard.tell((7, f"app-{PAINT}@7.service", PAINT, 100 << 20))
        time.sleep(0.6)
        press_on(500)
        for state in ("press", "release"):
            hc.told_to(ctl, {"cmd": "test_button", "x": 10, "y": 10, "state": state})
        time.sleep(0.2)
        desk("feed-write " + (json.dumps({"apps": "quit", "by": "dock", "ids": [PAINT]}) + "\n").encode().hex())
        time.sleep(1.5)
        front = lambda: [w["app_id"] == PAINT for w in hc.ask(ctl, {"cmd": "windows"})["windows"] if w["focused"]]
        was = front()
        guard.tell()
        time.sleep(1.8)
        say((was, front()) == ([False], [True]), f"a paused program's window is not brought forward until it runs again: {was}, {front()}")
        say(held_up("words") == "words 1 before 1", f"and it hears with its close, not before, that a quit asks: {held_up('words')} (T3032)")
        desk("feed-write " + (json.dumps({"apps": "quit", "by": "dock", "ids": []}) + "\n").encode().hex())
        held_up.close()
        time.sleep(0.5)

        # Two orders of one window, the dock's and Task Manager's, and its program paused as memory runs
        # out: the first to give the window up must not take back what the other has sent it.
        # (The dock names an app by its id: its window says the one its unit is named after.)
        paint = program(f"app-{PAINT}@6.service", 6, "887722", f" app={PAINT}")
        guard.tell((6, f"app-{PAINT}@6.service", PAINT, 100 << 20))
        time.sleep(1)
        for state in ("press", "release"):
            hc.told_to(ctl, {"cmd": "test_button", "x": 10, "y": 10, "state": state})
        time.sleep(0.2)
        desk("feed-write " + (json.dumps({"apps": "quit", "by": "dock", "ids": [PAINT]}) + "\n").encode().hex())
        time.sleep(10)
        press_on(500)
        said = order(manager, 6)
        held = closes(paint)
        time.sleep(22)  # (30 s after the dock's order, and not after Task Manager's.)
        guard.tell()
        time.sleep(1)
        # (The dock's order was taken, and has given the window up: without that nothing is shown here.)
        dock = [(v["quit"], v.get("id")) for v in map(json.loads, json.loads(desk("feed"))["lines"]) if "quit" in v]
        say(dock == [("kept", PAINT)], f"the dock's order has given the window up: {dock}")
        say(said == "asked0" and held == [0] and closes(paint) == [1], f"what another order holds is still asked as its program goes on: {said!r}, {held}, {closes(paint)}")
        paint.close()

        # An order for another copy stands beside the last, whose question is still brought forward; one
        # that names the same start takes its place.
        four = copy(4)
        press_on(500)
        order(manager, 2)
        press_on(500)
        said = order(manager, 4)
        say(said == "asked0" and closes(four) == [1], f"the next order: {said!r}, {closes(four)}")
        say(manager("q told 1") == "asked0", f"the order of another copy leaves it: {manager('q told 1')!r}")
        two("d open dlg 120 80 cc2222 over=main")
        time.sleep(1)
        focused = [w["width"] for w in hc.ask(ctl, {"cmd": "windows"})["windows"] if w["focused"]]
        say(focused == [120], f"the first one's question is still brought forward: {focused}")
        two("d close dlg")
        press_on(500)
        order(manager, 4)
        say(manager("q told 1").startswith("asked0") and manager("q told 1").endswith("done"), f"the same start takes its place: {manager('q told 1')!r}")
        four.close()

        # The lock takes a standing order back, and nothing is taken behind it.
        press_on(500)
        order(manager, 2)
        two("d open dlg 120 80 cc2222 over=main")
        hc.ask(ctl, {"cmd": "lock"})
        time.sleep(0.5)
        say(manager("q told") == "asked0 done", f"the screen locked, the order is over: {manager('q told')!r}")
        said = order(manager, 2)
        say(said == "refused" and closes(two) == [4], f"behind the lock an order is refused: {said!r}, {closes(two)}")
    finally:
        for p in (*probes, *boxes):
            p.close()
        if desk:
            desk.close()
        listener.close()
        hc.stop(comp, log)


def answering(hc, renderer, say, copy, program, manager, order, press_on, desk, guard):
    """Whether a copy that stays answers (T2656), in Task Manager's order: of that copy alone. A copy hangs by
    being stopped, so that it goes on again as a program does."""
    stop = lambda p: os.kill(p.p.pid, signal.SIGSTOP)
    go_on = lambda p: os.kill(p.p.pid, signal.SIGCONT)
    told = lambda words, within=6, back="": bool(hc.wait_for(lambda: manager(f"q told {back}".strip()) == words, within))
    heard = lambda back="": manager(f"q told {back}".strip())
    # (The compositor asks an app whether it answers as the person's piece says so, as at a press on its icon.)
    ask = lambda: desk("feed-write " + (json.dumps({"apps": "ask"}) + "\n").encode().hex())

    # Two copies of one app, one of which hangs once it is asked.
    hung, fine = copy(11), copy(12)
    stop(hung)
    press_on(500)
    said = order(manager, 11)
    is_told = told("asked0 stays0=0")
    say(said == "asked0" and is_told, f"a copy that hangs as it is quit is told as not answering within seconds: {said!r}, {heard()!r}")
    press_on(500)
    order(manager, 11, 12)
    say(heard() == "asked0 asked1 stays0=0", f"of two copies the one that hung before the order is told at once, and the other is not: {heard()!r}")
    go_on(hung)
    say(told("asked0 asked1 stays0=0 stays0=1"), f"it goes on, and is told as answering: {heard()!r}")
    time.sleep(1.2)
    stop(hung)
    ask()
    say(told("asked0 asked1 stays0=0 stays0=1 stays0=0"), f"it hangs after it was asked, and is told so again: {heard()!r}")
    go_on(hung)
    hung.close()
    fine.close()
    say(bool(hc.wait_for(lambda: heard().endswith("done"), 5)), f"both gone, the order is over: {heard()!r}")

    # One with a question of its own says nothing while it answers, and the word when it hangs under it.
    asks = copy(14)
    asks("d open dlg 120 80 cc2222 over=main")
    press_on(500)
    order(manager, 14)
    time.sleep(3.5)
    say(heard() == "asked0", f"nothing is said of one that answers with its question up: {heard()!r}")
    stop(asks)
    ask()
    say(told("asked0 stays0=0"), f"it hangs with its question up, and is told so: {heard()!r}")
    go_on(asks)
    say(told("asked0 stays0=0 stays0=1"), f"and as answering as it goes on: {heard()!r}")
    asks.close()
    time.sleep(0.5)

    # A paused one is not one that hangs: stopped as the base's guard stops it, and said to be paused.
    held = program("app-org.example.Paint@13.service", 13, "887722", " app=org.example.Paint")
    guard.tell((13, "app-org.example.Paint@13.service", "org.example.Paint", 100 << 20))
    time.sleep(0.6)
    stop(held)
    press_on(500)
    order(manager, 13)
    time.sleep(5)
    say(heard() == "asked0", f"a paused copy is not told as not answering: {heard()!r}")
    go_on(held)
    guard.tell()
    time.sleep(0.5)
    held.close()
    time.sleep(0.5)

    # The order stands past the 30 s only for one that does not answer, and one of version 1 has `kept` alone.
    if renderer == "pixman":
        old, new = copy(15), copy(16)
        stop(old)
        stop(new)
        press_on(500)
        order(manager, 15, by_version="order1")
        press_on(500)
        order(manager, 16)
        time.sleep(33)
        say(heard("1") == "asked0 kept0", f"an order of version 1 has `kept` alone, at its time, and stands: {heard('1')!r}")
        say(heard() == "asked0 stays0=0 stays0=0", f"at its time the copy is said to stay and not to answer, and the order stands: {heard()!r}")
        go_on(old)
        go_on(new)
        say(told("asked0 stays0=0 stays0=0 stays0=1 done"), f"it goes on: that is said, and the order is over: {heard()!r}")
        say(told("asked0 kept0 done", back="1"), f"the version 1 order is over with no word more: {heard('1')!r}")
        old.close()
        new.close()
        time.sleep(0.5)


def quitting(hc, renderer, target, work):
    """An order to quit apps (T111) asks the windows of those apps and no other, by the same rules."""
    rt = os.path.join(work, f"{renderer}-quitting")
    folder, entries = os.path.join(rt, "shell.d"), os.path.join(rt, "entries")
    for d in (rt, folder, entries):
        os.mkdir(d, 0o700)
    FILM, DRAW, TERM = ("org.example." + n for n in ("Film", "Draw", "Term"))
    for app in (FILM, DRAW, TERM):
        open(os.path.join(entries, app + ".desktop"), "w").close()
    # Two that the image declares and has no desktop entry for (T3083): an app, and a piece of the desktop.
    BARE, PIECE = "org.example.Bare", "org.example.Piece"
    declarations = os.path.join(rt, "declared")
    for app, has_window in ((BARE, True), (PIECE, False)):
        os.makedirs(os.path.join(declarations, app))
        with open(os.path.join(declarations, app, "package.json"), "w") as f:
            json.dump({"kit": {"id": app, "hasWindow": has_window}}, f)
    probe = os.path.abspath(os.path.join(target, "examples", "probe-client"))
    path = os.path.join(rt, "desk.sock")
    listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    listener.bind(path)
    listener.listen(4)
    with open(os.path.join(folder, "desk.shell"), "w") as f:
        f.write(f"command = {probe} --connect {path}\nfeed = yes\napps = yes\nends = yes\n")
    # A window is minimized only where a dock stands (minimize.rs).
    docks = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    docks.bind(os.path.join(rt, "dock.sock"))
    docks.listen(4)
    with open(os.path.join(folder, "dock.shell"), "w") as f:
        f.write(f"command = {probe} --connect {os.path.join(rt, 'dock.sock')}\norder = 10\nfeed = yes\ndock = {DOCK}\n")
    comp, ctl, cenv, log = hc.start(renderer, target, rt, f"wayland-quitting-{renderer}", {"ROUGE_COMPOSITOR_TEST_INPUT": "1"}, ("--shell-folders", folder))
    probes, desk = [], None
    say = lambda ok, what: hc.check(ok, f"{renderer}: {what} (T111)")

    def press():
        for state in ("press", "release"):
            hc.told_to(ctl, {"cmd": "test_button", "x": 10, "y": 10, "state": state})
        time.sleep(0.2)

    def feed(word):
        desk("feed-write " + (json.dumps(word) + "\n").encode().hex())
        time.sleep(0.5)

    def quit_apps(*ids, by="disk"):
        feed({"apps": "quit", "by": by, "ids": list(ids)})

    def told(word):
        """The apps of each line that says `word` of an order to quit."""
        return [v.get("id") for v in map(json.loads, json.loads(desk("feed"))["lines"]) if v.get("quit") == word]

    def closes(*windows):
        return [int(p("pings").split()[3]) for p in windows]

    def window(app):
        group = f"/user.slice/user-1000.slice/user@1000.service/app.slice/app-{app}.service"
        hc.ask(ctl, {"cmd": "test_units", "entries": entries, "declarations": declarations, "group": group})
        p = hc.Probe(target, cenv)
        probes.append(p)
        p(f"toplevel 300 200 3355aa app={app}")
        return p

    def asked_about(p):
        p("d open dlg 120 80 cc2222 over=main")
        time.sleep(0.3)

    try:
        desk, dock = hc.ShellProbe(listener), hc.ShellProbe(docks)
        probes.append(dock)
        desk(f"layer {BAR} top 0 28 222222 anchor=tlr exclusive=28 keyboard=none")
        dock(f"layer {DOCK} top 400 50 222222 anchor=b exclusive=50 keyboard=none")
        film, draw, term = window(FILM), window(DRAW), window(TERM)
        for p in (film, draw, term):
            p("shape ear")
        asked_about(draw)
        time.sleep(0.3)
        say(len(hc.ask(ctl, {"cmd": "windows"})["windows"]) == 4, "three apps have a window open, one a dialog too")

        quit_apps(FILM, DRAW)
        say(closes(film, draw, term) == [0, 0, 0], f"an order to quit with no press on the piece does nothing: {closes(film, draw, term)}")
        say(len(told("refused")) == 1, f"and is answered as refused: {told('refused')}")

        # The person's own close of one window has no word with it.
        def words(*windows):
            return [p("words") for p in windows]

        hc.told_to(ctl, {"cmd": "close", "id": next(w["id"] for w in hc.ask(ctl, {"cmd": "windows"})["windows"] if w["app_id"] == TERM)})
        time.sleep(0.3)
        say((closes(term), words(term)) == ([1], ["words 0 before 0"]), f"the person's close of a window comes with no word of a quit: {closes(term)}, {words(term)} (T3032)")

        press()
        quit_apps(FILM, DRAW)
        asked_at = time.monotonic()
        say(closes(film, draw, term) == [1, 0, 1],
            f"with a press, the named apps' windows are asked, but not one that a dialog holds, and no other app: {closes(film, draw, term)}")

        quit_apps(TERM)
        say(closes(term) == [1], f"a press is good for one order: {closes(term)}")

        draw("d close dlg")
        time.sleep(0.5)
        say(closes(film, draw, term) == [1, 1, 1], f"the dialog gone, its window is asked, once: {closes(film, draw, term)}")
        say(words(film, draw, term) == ["words 1 before 1", "words 1 before 1", "words 0 before 0"],
            f"each that a quit asks is told just before its close, and no other: {words(film, draw, term)} (T3032)")

        # The app asks about unsaved work, and the person says no.
        asked_about(draw)
        draw("d close dlg")
        time.sleep(3)
        early = told("kept")
        time.sleep(3.5)
        say(DRAW not in early and told("kept").count(DRAW) == 1, f"a window that stays once its question has gone is told as kept, 5 s on: {early}, {told('kept')}")
        if renderer == "pixman":
            time.sleep(max(0, asked_at + 24 - time.monotonic()))
            early = told("kept")
            time.sleep(max(0, asked_at + 32 - time.monotonic()))
            say(FILM not in early and told("kept").count(FILM) == 1, f"one that was asked and never had a question, 30 s on: {early}, {told('kept')}")
        quit_apps()

        # Whether one that stays answers (T2656), in the disk's order.
        stays = lambda: [(v["quit"], v.get("id"), v.get("answers")) for v in map(json.loads, json.loads(desk("feed"))["lines"]) if v.get("quit") in ("kept", "answers")]
        say(("kept", DRAW, True) in stays(), f"the word that one stays says that it answers: {stays()}")
        was = len(stays())
        os.kill(term.p.pid, signal.SIGSTOP)
        press()
        quit_apps(TERM)
        hung = bool(hc.wait_for(lambda: stays()[was:] == [("answers", TERM, False)], 6))
        say(hung, f"one that hangs is told of within seconds, and not as kept: {stays()[was:]}")
        os.kill(term.p.pid, signal.SIGCONT)
        say(bool(hc.wait_for(lambda: stays()[was:] == [("answers", TERM, False), ("answers", TERM, True)], 6)), f"and again as it goes on: {stays()[was:]}")
        quit_apps()

        def counts(*windows, before):
            return [now - was for now, was in zip(closes(*windows), before)]

        def focused():
            return next((w["id"] for w in hc.ask(ctl, {"cmd": "windows"})["windows"] if w["focused"]), None)

        def goes_to_term_then_draw_asks():
            """Who has the keyboard after each."""
            hc.ask(ctl, {"cmd": "test_focus", "id": next(w["id"] for w in hc.ask(ctl, {"cmd": "windows"})["windows"] if w["app_id"] == TERM)})
            went = focused()
            asked_about(draw)
            then = focused()
            draw("d close dlg")
            time.sleep(0.3)
            return went, then

        # The person says no to an app's question and goes to another app: a dialog that the first one
        # opens later does with the keyboard what it does with no order.
        press()
        alone = goes_to_term_then_draw_asks()
        press()
        quit_apps(DRAW)
        asked_about(draw)
        draw("d close dlg")
        time.sleep(0.3)
        after = goes_to_term_then_draw_asks()
        say((alone[0] == alone[1]) == (after[0] == after[1]), f"an app asked once, and whose question was brought forward, is left alone: with no order {alone}, after one {after}")
        quit_apps()

        asked_about(term)
        before = closes(film, term)
        press()
        quit_apps(TERM)
        press()
        quit_apps(FILM, by="dock")
        # Many turns of the loop with a question up under two orders: the compositor answers as before.
        try:
            for _ in range(40):
                hc.ask(ctl, {"cmd": "windows"})
            start = time.monotonic()
            hc.ask(ctl, {"cmd": "windows"})
            took = time.monotonic() - start
        except Exception as e:  # noqa: BLE001
            took = repr(e)
        say(isinstance(took, float) and took < 0.5, f"two orders and a question up, and it still answers at once: {took}")
        term("d close dlg")
        time.sleep(0.5)
        got = counts(film, term, before=before)
        say(got == [1, 1], f"orders of two senders stand side by side: {got}")

        # Apps quit one after the other in the dock (T2501).
        quit_apps(by="dock")
        # (The disk's order for the same app, which asked it already, would ask for both.)
        quit_apps()
        asked_about(term)
        before = closes(film, term)
        press()
        quit_apps(TERM, by="dock")
        press()
        quit_apps(FILM, by="dock")
        term("d close dlg")
        time.sleep(0.5)
        got = counts(film, term, before=before)
        say(got == [1, 1], f"a sender's order for another app does not take back the one before: {got}")
        press()
        quit_apps(FILM, by="dock")
        got = counts(film, term, before=before)
        say(got == [2, 1], f"one for the same app takes its place, and asks anew: {got}")
        asked_about(term)
        asked_about(draw)
        before = closes(draw, term)
        for app in (TERM, DRAW):
            press()
            quit_apps(app, by="dock")
        quit_apps(by="dock")
        term("d close dlg")
        draw("d close dlg")
        time.sleep(0.5)
        got = counts(draw, term, before=before)
        say(got == [0, 0], f"an empty order takes back all of its sender's: {got}")

        asked_about(term)
        before = closes(term)
        press()
        quit_apps(TERM)
        press()
        quit_apps(TERM, by="dock")
        quit_apps(by="dock")
        term("d close dlg")
        time.sleep(0.5)
        got = counts(term, before=before)
        say(got == [1], f"an empty order takes back its sender's alone, and a window that two name is asked once: {got}")
        quit_apps()

        is_minimized = lambda app: next(w["minimized"] for w in hc.ask(ctl, {"cmd": "windows"})["windows"] if w["app_id"] == app)
        minimized = lambda: is_minimized(FILM)

        # A window that came back for the order and then had its question is the person's: not minimized again.
        draw("minimize")
        time.sleep(0.3)
        was_away = is_minimized(DRAW)
        press()
        quit_apps(DRAW)
        asked_about(draw)
        draw("d close dlg")
        time.sleep(0.3)
        quit_apps()
        say(was_away is True and is_minimized(DRAW) is False, f"a window that had its question stays when the order is taken back: {was_away}, {is_minimized(DRAW)}")
        film("minimize")
        time.sleep(0.3)
        away = minimized()
        press()
        quit_apps(FILM)
        back = minimized()
        was = len(told("refused"))
        press()
        feed({"end": "begins"})
        feed({"end": "back"})
        say(len(told("refused")) == was + 1, f"an order that stands as an end begins is told as refused: {was}, {told('refused')}")
        say(away is True and back is False and minimized() is True, f"an end takes an order to quit back first: the window that came for it is minimized again: {away}, {back}, {minimized()}")

        asked_about(term)
        before = closes(term)
        press()
        quit_apps(TERM)
        quit_apps()
        term("d close dlg")
        time.sleep(0.5)
        say(counts(term, before=before) == [0], f"an order taken back asks no more, though the dialog has gone: {counts(term, before=before)}")

        # An app that asks inside its window: nothing of a dialog shows it (T2630).
        ASK = "org.example.Ask"
        open(os.path.join(entries, ASK + ".desktop"), "w").close()
        inside = window(ASK)
        inside("extra 1 100 80 aaaa22")
        time.sleep(0.3)
        listed = lambda: hc.ask(ctl, {"cmd": "windows"})["windows"]
        main = next(w["id"] for w in listed() if w["app_id"] == ASK)
        other = next(w["id"] for w in listed() if w["width"] == 100)
        of_term = next(w["id"] for w in listed() if w["app_id"] == TERM)

        def focus(*ids):
            for i in ids:
                hc.ask(ctl, {"cmd": "test_focus", "id": i})

        focus(other, main, of_term)
        press()
        quit_apps(ASK)
        at_once = focused()
        press()  # (On the piece that gave the order: it is not going elsewhere.)
        time.sleep(1)
        got = at_once, focused()
        say(got == (of_term, main), f"one window of an app that asks inside comes forward after a moment, the one used last: {got}, {(of_term, main)}")
        focus(of_term)
        time.sleep(1.2)
        say(focused() == of_term, f"and not a second time: {focused()}")
        quit_apps()

        focus(main, of_term)
        press()
        quit_apps(ASK)
        press()
        of_draw = next(w["id"] for w in listed() if w["app_id"] == DRAW and w["width"] == 300)
        focus(of_draw)  # (As the dock does for a press on it.)
        time.sleep(1.2)
        say(focused() == of_draw, f"not where a press on who gave the order took the person to another app: {focused()}, {of_draw}")
        quit_apps()

        focus(main, of_term)
        press()
        quit_apps(ASK)
        for state in ("press", "release"):  # (On the dock.)
            hc.told_to(ctl, {"cmd": "test_button", "x": hc.SIZE[0] // 2, "y": hc.SIZE[1] - 10, "state": state})
        time.sleep(1.2)
        say(focused() == of_term, f"not once the person has pressed elsewhere: {focused()}, {of_term}")
        quit_apps()

        # (Film's one window is still minimized, from the end that was taken back.)
        of_film = next(w["id"] for w in listed() if w["app_id"] == FILM)
        focus(of_term)
        was_away = minimized()
        press()
        quit_apps(FILM)
        time.sleep(1)
        in_front = focused()
        quit_apps()
        got = was_away, in_front, minimized()
        say(got == (True, of_film, False), f"one that was minimized comes forward too, and stays when the order is taken back: {got}, {of_film}")

        # An app that the image only declares is quit by its id; a declared piece of the desktop is a program
        # with none, which no order names (T3083).
        bare, piece = window(BARE), window(PIECE)
        time.sleep(0.3)
        row = [v for v in map(json.loads, json.loads(desk("feed"))["lines"]) if "apps" in v][-1]
        ids, programs = [a["id"] for a in row["apps"]], [p["app_id"] for p in row["programs"]]
        say(BARE in ids and PIECE not in ids and programs == [PIECE], f"a declared app is an app and a declared piece a program: {ids}, {programs}")
        press()
        quit_apps(BARE, PIECE)
        say(closes(bare, piece) == [1, 0], f"an order to quit asks the declared app and not the piece: {closes(bare, piece)}")
        quit_apps()

        asked_about(term)
        before = closes(term)
        press()
        quit_apps(TERM)
        desk("feed-close")
        time.sleep(0.5)
        term("d close dlg")
        time.sleep(0.5)
        say(counts(term, before=before) == [0], f"the piece's feed gone, its order is over: {counts(term, before=before)}")
    finally:
        for p in probes + ([desk] if desk else []):
            p.close()
        listener.close()
        hc.stop(comp, log)


def locked(hc, renderer, target, work):
    """An order does not live on behind a lock: the screen locks, and it is taken back."""
    rt = os.path.join(work, f"{renderer}-closing-locked")
    os.mkdir(rt, 0o700)
    probe = os.path.abspath(os.path.join(target, "examples", "probe-client"))
    path = os.path.join(rt, "desk.sock")
    listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    listener.bind(path)
    listener.listen(1)
    piece = f"command = {probe} --connect {path}\nfeed = yes\nends = yes\napps = yes\n"
    with hc.lock_with(renderer, target, rt, "wayland-closing-locked", "right", {"ROUGE_COMPOSITOR_TEST_INPUT": "1"}, pieces={"desk": piece}) as c:
        desk = hc.ShellProbe(listener)
        try:
            desk(f"layer {BAR} bottom 0 28 222222 anchor=blr keyboard=none")
            time.sleep(0.3)
            ends = lambda: hc.ask(c.ctl, {"cmd": "test_places"})["restore"]["ends"]

            def press():
                for state in ("press", "release"):
                    hc.told_to(c.ctl, {"cmd": "test_button", "x": 10, "y": hc.SIZE[1] - 10, "state": state})
                time.sleep(0.2)

            # A press taken for later is gone once the screen was locked, opened again since or not.
            press()
            desk("feed-write " + b'{"end":"later"}\n'.hex())
            time.sleep(0.2)
            c.click_menu()
            c.orders()
            was_locked = hc.stage_is(c.ctl, "locked")
            hc.press(c.ctl, hc.ESCAPE)
            c.type("right")
            hc.press(c.ctl, hc.ENTER)
            is_open = hc.stage_is(c.ctl, "open")
            c.click_window()
            desk("feed-write " + b'{"end":"begins"}\n'.hex())
            time.sleep(0.5)
            said = sum(json.loads(l).get("end") == "refused" for l in json.loads(desk("feed"))["lines"])
            got = was_locked, is_open, ends(), said
            hc.check(got == (True, True, False, 1), f"{renderer}: a press taken for later does not outlive the lock: {got} (T933)")

            press()
            desk("feed-write " + b'{"end":"begins"}\n'.hex())
            stood = bool(hc.wait_for(ends, 3))
            c.click_menu()
            c.orders()
            is_locked = hc.stage_is(c.ctl, "locked")
            time.sleep(0.5)
            last = json.loads(json.loads(desk("feed"))["lines"][-1])
            got = stood, is_locked, ends(), "ending" in last
            hc.check(got == (True, True, False, False), f"{renderer}: the screen locked, the order is taken back: {got} (T933)")

            press()
            desk("feed-write " + b'{"apps":"quit","by":"disk","ids":["org.example.Draw"]}\n'.hex())
            time.sleep(0.5)
            said = sum(json.loads(l).get("quit") == "refused" for l in json.loads(desk("feed"))["lines"])
            hc.check(said == 1, f"{renderer}: behind the lock an order to quit is refused: {said} (T111)")
        finally:
            desk.close()
            listener.close()
