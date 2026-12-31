"""A window goes to the dock, and comes back as it was (T2390, minimize.rs)."""
import json
import os
import socket
import time

SECONDS = (39, 40)  # pixman and gles on a hosted runner, as the check prints them

DOCK, BAR = "org.rouge.Shell.dock", "org.rouge.Shell.bar"
# The test painter's buttons: live, and switched off or of a window behind.
LIVE, OFF = (0xCC, 0x88, 0x00), (0x99, 0x99, 0x99)
# The kernel's numbers.
TAB, CTRL, GRAVE, M, LEFT, RIGHT, META = 15, 29, 41, 50, 105, 106, 125
# minimize.rs, DOCK_WAITS.
WAITS = 5


def step(hc, renderer, target, work):
    say = lambda ok, what: hc.check(ok, f"{renderer}: minimizing: {what} (T2390)")
    rt = os.path.join(work, f"{renderer}-minimizing")
    folder = os.path.join(rt, "shell.d")
    os.makedirs(folder, 0o700)
    probe, painter = (os.path.abspath(os.path.join(target, "examples", e)) for e in ("probe-client", "test-painter"))
    listeners = {}
    for name, keys in (("dock", f"order = 10\nfeed = yes\ndock = {DOCK}\n"), ("bar", "order = 20\nfeed = yes\nends = yes\n")):
        path = os.path.join(rt, name + ".sock")
        listeners[name] = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
        listeners[name].bind(path)
        listeners[name].listen(4)
        with open(os.path.join(folder, name + ".shell"), "w") as f:
            f.write(f"command = {probe} --connect {path}\n{keys}")
    comp, ctl, cenv, log = hc.start(renderer, target, rt, f"wayland-minimizing-{renderer}", {"ROUGE_COMPOSITOR_TEST_INPUT": "1"},
                                    ("--shell-folders", folder, "--shell", f"{painter} --set s --styled"), corners=False)
    pieces, probes = {}, []

    def ask(**req):
        return hc.told_to(ctl, req)

    def windows():
        """Every window, those out of sight first, then bottom to top."""
        return ask(cmd="windows")["windows"]

    def win(i):
        return next(w for w in windows() if w["id"] == i)

    def minimized():
        return sorted(w["id"] for w in windows() if w["minimized"])

    def focused():
        return next((w["id"] for w in windows() if w["focused"]), None)

    def place(w):
        return tuple(w[k] for k in ("x", "y", "width", "height", "desktop")) + (w.get("maximized"),)

    def pixel(x, y):
        return hc.pixel(hc.png_rgba(hc.ask(ctl, {"cmd": "picture"})["png"])[2], x, y)

    def button(i, which):
        w = win(i)
        return w["x"] + {"close": 16, "minimize": 36, "zoom": 56}[which], w["y"] - 16

    def click(i, x, y):
        """A press on window `i`, which nothing covers there."""
        order = [w for w in windows() if w["in_sight"]]
        above = order[[w["id"] for w in order].index(i) + 1:]
        covers = [w["id"] for w in above if w["x"] <= x < w["x"] + w["width"] and w["y"] - 32 <= y < w["y"] + w["height"]]
        assert not covers, f"{covers} cover the point of {i}"
        for state in ("press", "release"):
            ask(cmd="test_button", x=x, y=y, state=state)
        time.sleep(0.3)

    def chord(*codes):
        for c in codes[:-1]:
            ask(cmd="test_key", code=c, state="press")
        ask(cmd="test_key", code=codes[-1])
        for c in reversed(codes[:-1]):
            ask(cmd="test_key", code=c, state="release")
        time.sleep(0.3)

    def app(name, x, y, color):
        """Its window, in a frame of ours, brought to that place."""
        p = hc.Probe(target, cenv)
        probes.append(p)
        before = {w["id"] for w in windows()}
        p(f"toplevel 260 160 {color} app={name}")
        p("decoration server")
        p("frame 500")
        i = next(w["id"] for w in windows() if w["id"] not in before)
        w = win(i)
        for c in (CTRL, META):
            ask(cmd="test_key", code=c, state="press")
        ask(cmd="test_drag", x=w["x"] + 130, y=w["y"] + 80, to_x=x + 130, to_y=y + 80)
        for c in (META, CTRL):
            ask(cmd="test_key", code=c, state="release")
        got = win(i)
        assert (got["x"], got["y"]) == (x, y), got
        return p, i

    def presses(p):
        return int(p("keys").split()[1])

    def lines(piece):
        return [json.loads(l) for l in json.loads(pieces[piece]("feed"))["lines"]]

    def told():
        """Those that the dock was last told are minimized."""
        time.sleep(0.4)  # (Told four times a second at most: dock.rs, LIST_EVERY.)
        last = next((l["windows"] for l in reversed(lines("dock")) if "windows" in l), [])
        return sorted(w["window"] for w in last if w.get("minimized"))

    def dock_shows():
        pieces["dock"](f"layer {DOCK} top 400 50 222222 anchor=b exclusive=50 keyboard=none")
        time.sleep(0.3)

    def dock_comes():
        """Its program started again, after an end."""
        pieces["dock"] = hc.ShellProbe(listeners["dock"])
        dock_shows()

    def bring(i):
        for state in ("press", "release"):
            ask(cmd="test_button", x=hc.SIZE[0] // 2, y=hc.SIZE[1] - 25, state=state)
        assert pieces["dock"]("feed-write " + (json.dumps({"bring": i}) + "\n").encode().hex()) == "wrote"
        time.sleep(0.5)

    def end(word):
        if word == "begins":
            for state in ("press", "release"):
                ask(cmd="test_button", x=10, y=10, state=state)
            time.sleep(0.2)
        assert pieces["bar"]("feed-write " + (json.dumps({"end": word}) + "\n").encode().hex()) == "wrote"
        time.sleep(0.7)

    try:
        pieces["dock"], pieces["bar"] = (hc.ShellProbe(listeners[k]) for k in ("dock", "bar"))
        pieces["bar"](f"layer {BAR} top 0 28 222222 anchor=tlr exclusive=28 keyboard=none")
        a, A = app("a", 60, 100, "3355aa")
        hc.wait_for(lambda: hc.close(pixel(*button(A, "close")), LIVE), 5)

        # No dock on the screen: its program runs, and shows nothing yet.
        drawn = pixel(*button(A, "close")), pixel(*button(A, "minimize"))
        click(A, *button(A, "minimize"))
        chord(META, M)
        a("minimize")
        got = hc.close(drawn[0], LIVE), hc.close(drawn[1], OFF), a("can-minimize"), minimized()
        say(got == (True, True, "can 0", []), f"with no dock on the screen the button is switched off, the app is told so, and neither the button, Command-M nor the app does it: {got}, {drawn}")
        # (The cursor off the button, whose color is read.)
        ask(cmd="test_motion", x=400, y=400)
        dock_shows()
        live = hc.wait_for(lambda: hc.close(pixel(*button(A, "minimize")), LIVE), 5)
        got = bool(live), a("can-minimize")
        say(got == (True, "can 1"), f"with it there the button is live, and the app is told: {got}")

        # By the button, and back.
        b, B = app("b", 460, 100, "aa5533")
        was = win(B)
        # (Beside the cursor, which is where the drag ended.)
        inside = was["x"] + 210, was["y"] + 130
        shown = hc.wait_for(lambda: hc.close(pixel(*inside), (0xAA, 0x55, 0x33)), 3)
        click(B, *button(B, "minimize"))
        gone = hc.wait_for(lambda: hc.close(pixel(*inside), hc.BG), 3)
        now = win(B)
        got = now["minimized"], now["in_sight"], place(now) == place(was), b("suspended"), told()
        say(shown and gone and got == (True, False, True, "suspended 1", [B]),
            f"the button takes the window off the screen, its app is told that nobody sees it, and the dock which it is: {got}")
        say(focused() == A, f"the keyboard goes to the next window: {focused()}, {A} is meant")
        bring(B)
        now = win(B)
        got = now["minimized"], place(now) == place(was), focused(), windows()[-1]["id"], b("suspended"), told()
        say(got == (False, True, B, B, "suspended 0", []), f"a press in the dock brings it back where and as large as it was, on top and with the keyboard: {got}")

        # By Command-M, zoomed, and back by Command-Tab.
        click(B, *button(B, "zoom"))
        b("frame 500")
        zoomed = win(B)
        n = presses(b)
        chord(META, M)
        got = minimized(), presses(b) - n
        chord(META, TAB)
        b("frame 500")
        now = win(B)
        say(got == ([B], 1), f"Command-M minimizes the window with the keyboard, whose app sees Command alone: {got}")
        got = focused(), now["in_sight"], place(now) == place(zoomed) and zoomed["maximized"]
        say(got == (B, True, True), f"Command-Tab brings back the window of an app that has no other, zoomed as it was: {got}")
        click(B, *button(B, "zoom"))
        b("frame 500")

        # With its dialogs.
        before = {w["id"] for w in windows()}
        b("d open one 120 80 cc2222 over=main")
        time.sleep(0.3)
        one = next(w["id"] for w in windows() if w["id"] not in before)
        front = focused()
        # (A press in it, which its app answers below, once it is minimized.)
        click(one, win(one)["x"] + 60, win(one)["y"] + 40)
        chord(META, M)
        got = front, minimized(), focused()
        say(got == (one, sorted([B, one]), A), f"Command-M in a dialog takes its window, with the dialog: {got}")
        b("asked off")
        b("d open two 100 60 22cc22 over=main")
        b("asked on")
        time.sleep(0.3)
        two = next(w["id"] for w in windows() if w["id"] not in before | {one})
        got = minimized(), focused(), told()
        say(got == (sorted([B, one, two]), A, [B]), f"a dialog that opens meanwhile is with it, and takes no keyboard: {got}")
        bring(B)
        order = [w["id"] for w in windows()]
        say(minimized() == [] and order[-3] == B and set(order[-2:]) == {one, two}, f"and all come back, the dialogs over it: {order}")
        for d in ("one", "two"):
            b(f"d close {d}")
        time.sleep(0.3)

        # A window behind, by its button; and by its app.
        click(A, win(A)["x"] + 130, win(A)["y"] + 80)
        n = [w["id"] for w in windows()]
        click(B, *button(B, "minimize"))
        got = minimized(), focused(), told()
        say(n[-1] == A and got == ([B], A, [B]), f"the button of a window behind minimizes it, the one in front has the keyboard again, and the dock is told: {got}")
        bring(B)
        click(A, win(A)["x"] + 130, win(A)["y"] + 80)
        told()
        b("minimize")
        got = minimized(), focused(), told()
        bring(B)
        say(got == ([B], A, [B]), f"an app minimizes its own window, one behind, and the dock is told: {got}")

        # Which cannot be. (Pressed in first: full screen is refused for ten seconds after the drag that placed
        # the windows, which is also the way out of it, to one with no press since: mode.rs, QUIET.)
        click(B, win(B)["x"] + 130, win(B)["y"] + 80)
        b("fullscreen on")
        b("frame 500")
        chord(META, M)
        full = minimized(), win(B)["mode"]["mode"]
        say(full == ([], "fullscreen"), f"not a window that fills the screen: {full}")
        b("fullscreen off")
        b("frame 500")
        b("shape disable 2")
        b("shape commit")
        off = hc.wait_for(lambda: hc.close(pixel(*button(B, "minimize")), OFF), 5)
        chord(META, M)
        b("minimize")
        kept = minimized()
        if not kept:
            click(B, *button(B, "minimize"))
            kept = minimized()
        b("shape disable 0")
        b("shape commit")
        say(off and kept == [], f"nor one whose app said that it may not be, whose button is switched off: {off}, {kept}")

        # Of an app with several windows.
        before = {w["id"] for w in windows()}
        b("extra 1 120 80 aaaa22")
        time.sleep(0.3)
        E = next(w["id"] for w in windows() if w["id"] not in before)
        # (The minimized one is the one used last: another app's window is under it, and has the keyboard next.)
        click(A, win(A)["x"] + 130, win(A)["y"] + 80)
        bring(B)
        b("minimize")
        assert focused() == A, focused()
        chord(META, TAB)
        got = focused(), minimized()
        say(got == (E, [B]), f"Command-Tab goes to an app's window that is not minimized, and leaves the other: {got}")
        chord(META, GRAVE)
        got = focused(), minimized()
        say(got == (E, [B]), f"and the key that goes round its windows passes over it: {got}")
        chord(META, M)
        both = minimized(), focused()
        chord(META, TAB)
        got = focused(), minimized()
        say(both == (sorted([B, E]), A) and got == (E, [B]), f"with all of them minimized the one used last comes back: {both}, {got}")
        b("extra-gone")
        time.sleep(0.3)

        # From another desktop, which it had for itself.
        home = win(A)["desktop"]
        chord(CTRL, META, RIGHT)
        time.sleep(0.8)
        c, C = app("c", 260, 320, "33aa55")
        was = win(C)
        chord(META, M)
        chord(CTRL, META, LEFT)
        time.sleep(0.8)
        row = ask(cmd="desktops")["rows"][0]
        got = was["desktop"] != home, row["in_sight"] == home, was["desktop"] in row["desktops"], win(C)["desktop"] == was["desktop"]
        say(got == (True,) * 4, f"its desktop stays while it is away, with nothing else on it: {got}, {row}")
        bring(C)
        now = win(C)
        got = now["in_sight"], place(now) == place(was), focused() == C, ask(cmd="desktops")["rows"][0]["in_sight"] == was["desktop"]
        say(got == (True,) * 4, f"it comes back there, and that desktop into sight: {got}")

        # By another app: asked for by the person, and not.
        chord(META, M)
        chord(CTRL, META, LEFT)
        time.sleep(0.8)
        c("activate " + c("token none c").split()[-1])
        time.sleep(0.3)
        now = win(C)
        got = now["minimized"], now["attention"], focused() == C
        say(got == (True, True, False), f"an app that wants its minimized window forward by itself is not followed, and asks for attention: {got}")
        click(A, win(A)["x"] + 130, win(A)["y"] + 80)
        token = a("token last").split()[-1]
        c(f"activate {token}")
        time.sleep(0.8)
        now = win(C)
        got = now["minimized"], now["in_sight"], focused() == C
        say(got == (False, True, True), f"with the person's press it comes back: {got}")

        # An end of the session, with a question of its app.
        c("d open ask 120 80 cc2222 over=main")
        time.sleep(0.3)
        chord(META, M)
        chord(CTRL, META, LEFT)
        time.sleep(0.8)
        held = minimized()
        ask_id = next(i for i in held if i not in (B, C))
        end("begins")
        now = win(C)
        got = now["minimized"], now["in_sight"], win(ask_id)["in_sight"], focused() == ask_id, win(B)["minimized"]
        say({B, C, ask_id} <= set(held) and got == (False, True, True, True, False), f"as the session ends a minimized window with a question is shown, with its desktop, and any other is back to ask one: {got}")
        end("back")
        got = minimized()
        say(got == held, f"and is minimized again as the end is called off: {got}, {held} before")
        c("d close ask")

        # The dock's program ends. (B and C are minimized; A has the keyboard.)
        chord(CTRL, META, LEFT)
        time.sleep(0.8)
        click(A, win(A)["x"] + 130, win(A)["y"] + 80)
        held = minimized()
        pieces["dock"].close()
        without = hc.wait_for(lambda: a("can-minimize") == "can 0", 3)
        dock_comes()
        time.sleep(WAITS + 0.7)
        got = bool(without), minimized() == held, told() == held, a("can-minimize")
        say(held == sorted([B, C]) and got == (True, True, True, "can 1"), f"the dock's program ends and starts again: they are in it as before: {got}, {held}")
        # And stays away.
        d, D = app("d", 60, 320, "aa33aa")
        chord(META, M)
        click(A, win(A)["x"] + 130, win(A)["y"] + 80)
        pieces["dock"](f"layer-destroy {DOCK}")
        time.sleep(1)
        waits = minimized()
        chord(META, TAB)
        by_key = focused(), minimized()
        say(waits == sorted([B, C, D]) and by_key == (D, sorted([B, C])), f"with the dock gone they wait, and Command-Tab reaches them: {waits}, {by_key}")
        came = hc.wait_for(lambda: minimized() == [], WAITS + 2)
        order = [w["id"] for w in windows() if w["in_sight"]]
        got = bool(came), order, win(C)["desktop"] == was["desktop"], focused()
        say(got == (True, [B, A, D], True, D), f"then all come back to their desktops, behind what is there, and the keyboard stays: {got}")
    finally:
        for x in probes:
            x.close()
        for s in pieces.values():
            s.close()
        hc.stop(comp, log)
        for l in listeners.values():
            l.close()
