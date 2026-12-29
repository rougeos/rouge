"""Hiding an app, and the order to quit that the bar's menu gives (T2537; minimize.rs, closing.rs)."""
import json
import os
import socket
import time

SECONDS = (15, 15)  # pixman and gles on a hosted runner

DOCK, BAR = "org.rouge.Shell.dock", "org.rouge.Shell.bar"
# The kernel's numbers.
TAB, H, M, ALT, META = 15, 35, 50, 56, 125


def step(hc, renderer, target, work):
    say = lambda ok, what: hc.check(ok, f"{renderer}: hiding: {what} (T2537)")
    rt = os.path.join(work, f"{renderer}-app-hide")
    folder, entries = os.path.join(rt, "shell.d"), os.path.join(rt, "entries")
    for d in (rt, folder, entries):
        os.makedirs(d, 0o700, exist_ok=True)
    FILM, DRAW = "org.example.Film", "org.example.Draw"
    for app in (FILM, DRAW):
        open(os.path.join(entries, app + ".desktop"), "w").close()
    probe = os.path.abspath(os.path.join(target, "examples", "probe-client"))
    listeners = {}
    for name, keys in (("dock", f"order = 10\nfeed = yes\ndock = {DOCK}\n"), ("bar", "order = 20\nfeed = yes\napps = yes\napp_menus = yes\nends = yes\n")):
        path = os.path.join(rt, name + ".sock")
        listeners[name] = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
        listeners[name].bind(path)
        listeners[name].listen(4)
        with open(os.path.join(folder, name + ".shell"), "w") as f:
            f.write(f"command = {probe} --connect {path}\n{keys}")
    comp, ctl, cenv, log = hc.start(renderer, target, rt, f"wayland-app-hide-{renderer}", {"ROUGE_COMPOSITOR_TEST_INPUT": "1"},
                                    ("--shell-folders", folder), corners=False)
    pieces, probes = {}, []

    def ask(**req):
        return hc.told_to(ctl, req)

    def windows():
        return ask(cmd="windows")["windows"]

    def state(*ids):
        """For each of these windows: `hidden`, `minimized` or `there`."""
        all = {w["id"]: w for w in windows()}
        return [None if i not in all else "hidden" if all[i]["hidden"] else "minimized" if all[i]["minimized"] else "there" for i in ids]

    def focused():
        return next((w["id"] for w in windows() if w["focused"]), None)

    def chord(*codes):
        for c in codes[:-1]:
            ask(cmd="test_key", code=c, state="press")
        ask(cmd="test_key", code=codes[-1])
        for c in reversed(codes[:-1]):
            ask(cmd="test_key", code=c, state="release")
        time.sleep(0.4)

    def app(name, color):
        group = f"/user.slice/user-1000.slice/user@1000.service/app.slice/app-{name}.service"
        ask(cmd="test_units", entries=entries, group=group)
        p = hc.Probe(target, cenv)
        probes.append(p)
        before = {w["id"] for w in windows()}
        p(f"toplevel 260 160 {color} app={name}")
        time.sleep(0.3)
        return p, next(w["id"] for w in windows() if w["id"] not in before)

    def front(i):
        ask(cmd="test_focus", id=i)
        time.sleep(0.3)

    def lines(piece):
        return [json.loads(l) for l in json.loads(pieces[piece]("feed"))["lines"]]

    def dock_told():
        """The windows that the dock was last told are minimized."""
        time.sleep(0.4)  # (Told four times a second at most: dock.rs, LIST_EVERY.)
        last = next((l["windows"] for l in reversed(lines("dock")) if "windows" in l), [])
        return sorted(w["window"] for w in last if w.get("minimized"))

    def press(y=10):
        for how in ("press", "release"):
            ask(cmd="test_button", x=10 if y == 10 else hc.SIZE[0] // 2, y=y, state=how)
        time.sleep(0.2)

    def feed(piece, word):
        assert pieces[piece]("feed-write " + (json.dumps(word) + "\n").encode().hex()) == "wrote"
        time.sleep(0.5)

    def bar(word):
        """A press on the bar, and its word."""
        press()
        feed("bar", word)

    def bring(i):
        press(hc.SIZE[1] - 25)
        feed("dock", {"bring": i})

    try:
        pieces["dock"], pieces["bar"] = (hc.ShellProbe(listeners[k]) for k in ("dock", "bar"))
        pieces["bar"](f"layer {BAR} top 0 28 222222 anchor=tlr exclusive=28 keyboard=none")
        pieces["dock"](f"layer {DOCK} top 400 50 222222 anchor=b exclusive=50 keyboard=none")
        time.sleep(0.3)
        d, D = app(DRAW, "aa5533")
        f1, F1 = app(FILM, "3355aa")
        f1("extra 1 120 80 aaaa22")
        time.sleep(0.3)
        F2 = next(w["id"] for w in windows() if w["id"] not in (D, F1))
        front(F2)
        chord(META, M)
        got = state(D, F1, F2)
        say(got == ["there", "there", "minimized"], f"a second window of an app is minimized before anything is hidden: {got}")

        front(F1)
        chord(META, H)
        got = state(D, F1, F2), focused(), dock_told()
        say(got == (["there", "hidden", "minimized"], D, [F2]),
            f"Command-H hides the app in front, the app used before it comes, and the dock has no item for what was hidden: {got}")
        bring(F1)
        got = state(D, F1, F2), focused()
        say(got == (["there", "there", "minimized"], F1), f"a press in the dock brings back what hiding took, and not the window minimized before: {got}")

        feed("bar", {"hide": "app", "window": F1})
        got = state(D, F1, F2)
        say(got == ["there", "there", "minimized"], f"the bar's word with no press does nothing: {got}")
        bar({"hide": "app", "window": F1})
        got = state(D, F1, F2), focused()
        say(got == (["there", "hidden", "minimized"], D), f"with a press it hides that window's app: {got}")
        chord(META, TAB)
        got = state(D, F1, F2), focused()
        say(got == (["there", "there", "minimized"], F1), f"the switcher brings it back: {got}")

        chord(META, ALT, H)
        got = state(D, F1, F2), focused(), dock_told()
        say(got == (["hidden", "there", "minimized"], F1, [F2]), f"Option-Command-H hides every other app: {got}")
        bar({"hide": "none"})
        got = state(D, F1, F2), focused()
        say(got == (["there", "there", "minimized"], F1), f"Show All brings them back behind, and the keyboard stays: {got}")

        f1("fullscreen on")
        f1("frame 500")
        chord(META, H)
        hidden = state(F1)
        bring(F1)
        mode = next(w for w in windows() if w["id"] == F1)["mode"]["mode"]
        say((hidden, state(F1), mode) == (["hidden"], ["there"], "fullscreen"), f"a window in full screen is hidden too, and comes back so: {hidden}, {mode}")
        f1("fullscreen off")
        f1("frame 500")

        # Not while the session ends. (Both apps' windows are asked, and neither closes.)
        bar({"end": "begins"})
        chord(META, H)
        got = state(D, F1)
        feed("bar", {"end": "back"})
        say(got == ["there", "there"], f"nothing is hidden while an end is under way: {got}")

        # The order to quit, of a hidden app: it comes to be asked, and goes as it had gone when taken back.
        front(F1)
        chord(META, H)
        closes = lambda: int(f1("pings").split()[3])
        before = closes()
        feed("bar", {"apps": "quit", "by": "bar", "ids": [FILM]})
        got = closes() - before, state(F1, F2)
        say(got == (0, ["hidden", "minimized"]), f"an order to quit with no press on the bar does nothing: {got}")
        bar({"apps": "quit", "by": "bar", "ids": [FILM]})
        got = closes() - before, state(F1, F2), state(D)
        say(got[0] >= 1 and got[1:] == (["there", "there"], ["there"]), f"with one, the app's windows are asked to close, and no other app's: {got}")
        feed("bar", {"apps": "quit", "by": "bar", "ids": []})
        got = state(F1, F2), dock_told()
        say(got == (["hidden", "minimized"], [F2]), f"taken back, the hidden window is hidden again and the minimized one minimized: {got}")
    finally:
        for x in probes:
            x.close()
        for p in pieces.values():
            p.close()
        hc.stop(comp, log)
        for l in listeners.values():
            l.close()
