"""Asking windows to close (closing.rs): before an end (T933), and those of apps that are to quit (T111)."""
import json
import os
import socket
import time

SECONDS = (29, 29)  # pixman and gles on a hosted runner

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

    def window():
        p = hc.Probe(target, cenv)
        probes.append(p)
        p("toplevel 300 200 3355aa")
        return p

    try:
        desk = hc.ShellProbe(listener)
        desk(f"layer {BAR} top 0 28 222222 anchor=tlr exclusive=28 keyboard=none")
        # One with a window, one with a dialog over its window, one that will not answer, and
        # one that named its window to the compositor and so is not asked.
        plain, asking, deaf, named = window(), window(), window(), hc.Probe(target, cenv)
        probes.append(named)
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
        time.sleep(1.5)
        left = ending()
        say(closes(plain) == 1 and ends(), f"with a press, a window is asked to close and the end is under way: {closes(plain)} closes")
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
    locked(hc, renderer, target, work)


def quitting(hc, renderer, target, work):
    """An order to quit apps (T111) asks the windows of those apps and no other, by the same rules."""
    rt = os.path.join(work, f"{renderer}-quitting")
    folder, entries = os.path.join(rt, "shell.d"), os.path.join(rt, "entries")
    for d in (rt, folder, entries):
        os.mkdir(d, 0o700)
    FILM, DRAW, TERM = ("org.example." + n for n in ("Film", "Draw", "Term"))
    for app in (FILM, DRAW, TERM):
        open(os.path.join(entries, app + ".desktop"), "w").close()
    probe = os.path.abspath(os.path.join(target, "examples", "probe-client"))
    path = os.path.join(rt, "desk.sock")
    listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    listener.bind(path)
    listener.listen(4)
    with open(os.path.join(folder, "desk.shell"), "w") as f:
        f.write(f"command = {probe} --connect {path}\nfeed = yes\napps = yes\n")
    comp, ctl, cenv, log = hc.start(renderer, target, rt, f"wayland-quitting-{renderer}", {"ROUGE_COMPOSITOR_TEST_INPUT": "1"}, ("--shell-folders", folder))
    probes, desk = [], None
    say = lambda ok, what: hc.check(ok, f"{renderer}: {what} (T111)")

    def press():
        for state in ("press", "release"):
            hc.told_to(ctl, {"cmd": "test_button", "x": 10, "y": 10, "state": state})
        time.sleep(0.2)

    def quit_apps(*ids):
        desk("feed-write " + (json.dumps({"apps": "quit", "ids": list(ids)}) + "\n").encode().hex())
        time.sleep(0.5)

    def closes(*windows):
        return [int(p("pings").split()[3]) for p in windows]

    def window(app):
        group = f"/user.slice/user-1000.slice/user@1000.service/app.slice/app-{app}.service"
        hc.ask(ctl, {"cmd": "test_units", "entries": entries, "group": group})
        p = hc.Probe(target, cenv)
        probes.append(p)
        p(f"toplevel 300 200 3355aa app={app}")
        return p

    def asked_about(p):
        p("d open dlg 120 80 cc2222 over=main")
        time.sleep(0.3)

    try:
        desk = hc.ShellProbe(listener)
        desk(f"layer {BAR} top 0 28 222222 anchor=tlr exclusive=28 keyboard=none")
        film, draw, term = window(FILM), window(DRAW), window(TERM)
        asked_about(draw)
        time.sleep(0.3)
        say(len(hc.ask(ctl, {"cmd": "windows"})["windows"]) == 4, "three apps have a window open, one a dialog too")

        quit_apps(FILM, DRAW)
        say(closes(film, draw, term) == [0, 0, 0], f"an order to quit with no press on the piece does nothing: {closes(film, draw, term)}")

        press()
        quit_apps(FILM, DRAW)
        say(closes(film, draw, term) == [1, 0, 0],
            f"with a press, the named apps' windows are asked, but not one that a dialog holds, and no other app: {closes(film, draw, term)}")

        quit_apps(TERM)
        say(closes(term) == [0], f"a press is good for one order: {closes(term)}")

        draw("d close dlg")
        time.sleep(0.5)
        say(closes(film, draw, term) == [1, 1, 0], f"the dialog gone, its window is asked, once: {closes(film, draw, term)}")

        # The app asks about unsaved work, the person cancels and goes to another app; a dialog that the
        # first one opens later is none of the order's.
        front = lambda: next((w["app_id"] for w in hc.ask(ctl, {"cmd": "windows"})["windows"] if w["focused"]), None)
        asked_about(draw)
        asked = front()
        draw("d close dlg")
        time.sleep(0.3)
        hc.ask(ctl, {"cmd": "test_focus", "id": next(w["id"] for w in hc.ask(ctl, {"cmd": "windows"})["windows"] if w["app_id"] == TERM)})
        asked_about(draw)
        say(asked == DRAW and front() == TERM, f"an app asked once, and whose question was brought forward, is left alone: {asked}, {front()}")
        draw("d close dlg")
        time.sleep(0.3)

        asked_about(term)
        press()
        quit_apps(TERM)
        quit_apps()
        term("d close dlg")
        time.sleep(0.5)
        say(closes(term) == [0], f"an order taken back asks no more, though the dialog has gone: {closes(term)}")

        asked_about(term)
        press()
        quit_apps(TERM)
        desk("feed-close")
        time.sleep(0.5)
        term("d close dlg")
        time.sleep(0.5)
        say(closes(term) == [0], f"the piece's feed gone, its order is over: {closes(term)}")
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
    piece = f"command = {probe} --connect {path}\nfeed = yes\nends = yes\n"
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
        finally:
            desk.close()
            listener.close()
