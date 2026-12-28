"""An item of an app's menus is chosen in the shell: its app has the keyboard and the press before the item
runs (T741, app_menus.rs)."""
import json
import os
import socket
import time

SECONDS = (6, 6)  # pixman and gles on a hosted runner

BAR, PANEL = "org.rouge.Shell.menu-bar", "org.rouge.Shell.launcher"
ENTER, LOGO, SPACE, KEY_A = 28, 125, 57, 30
MENU = 600


def step(hc, renderer, target, work):
    rt = os.path.join(work, f"{renderer}-app-menu-chosen")
    folder = os.path.join(rt, "shell.d")
    os.makedirs(folder, 0o700)
    probe = os.path.abspath(os.path.join(target, "examples", "probe-client"))
    path = os.path.join(rt, "bar.sock")
    listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    listener.bind(path)
    listener.listen(4)
    with open(os.path.join(folder, "bar.shell"), "w") as f:
        f.write(f"command = {probe} --connect {path}\nfeed = yes\napp_menus = yes\nlauncher = {PANEL}\n")
    comp, ctl, cenv, log = hc.start(renderer, target, rt, f"wayland-app-menu-chosen-{renderer}", {"ROUGE_COMPOSITOR_TEST_INPUT": "1"},
                                    ("--shell-folders", folder))
    probes, bar = [], None
    say = lambda ok, what: hc.check(ok, f"{renderer}: {what} (T741)")

    def lines():
        return [json.loads(l) for l in json.loads(bar("feed"))["lines"]]

    def state():
        return [v for v in lines() if "focus" in v][-1]

    def front():
        return (state()["focus"] or {}).get("window")

    def answers(n):
        return [v["app_menu"] for v in lines() if v.get("n") == n and "app_menu" in v]

    def press(x, y):
        for s in ("press", "release"):
            hc.told_to(ctl, {"cmd": "test_button", "x": x, "y": y, "state": s})

    def key(code, *states):
        for s in states or ("press", "release"):
            hc.told_to(ctl, {"cmd": "test_key", "code": code, "state": s})

    def press_window(id):
        w = next(w for w in hc.ask(ctl, {"cmd": "windows"})["windows"] if w["id"] == id)
        press(w["x"] + 10, w["y"] + w["height"] - 10)

    def chooses(window, n):
        bar("feed-write " + (json.dumps({"app_menu": "press", "window": window, "n": n}) + "\n").encode().hex())

    def answer(n):
        """What it was answered, and how long that took."""
        start = time.monotonic()
        hc.wait_for(lambda: answers(n), 3, 0.02)
        return answers(n), time.monotonic() - start

    def pastes(p):
        r = p("paste")
        return p("pasted") if r == "asked" else r

    def window(rgb):
        before = front()
        p = hc.Probe(target, cenv)
        probes.append(p)
        p(f"toplevel 300 200 {rgb}")
        p("clipboard")
        p("kevents")
        return p, hc.wait_for(lambda: front() != before and front(), 3)

    try:
        bar = hc.ShellProbe(listener)
        bar(f"layer {BAR} top 0 28 222222 anchor=tlr exclusive=28 keyboard=none")
        bar(f"layer {PANEL} overlay 200 120 cc2222 anchor=t margin=50 keyboard=exclusive")
        a, on_a = window("3355aa")
        press_window(on_a)
        a("frame 100")
        a("copy the copied text")
        b, on_b = window("aa5533")
        say(on_a and on_b and on_a != on_b, f"each window has its number: {on_a}, {on_b}")
        early = pastes(b)
        say("copied" not in early, f"an app that was not pressed is not given what is copied: {early!r}")

        chooses(on_b, 1)
        say(answer(1)[0] == ["refused"], f"with no press on the piece an item is refused: {answers(1)}")

        # From the bar's menu.
        press(MENU + 10, 10)
        opened = bar(f"popup-of {BAR} {MENU} 100 60 22aa22 grab last")
        had = bar("kfocus")
        press(MENU + 20, 28 + 20)
        chooses(on_b, 2)
        got, kf, text = answer(2)[0], b("kfocus"), pastes(b)
        say((opened, had, got, kf) == ("ok done 0", "kfocus popup", ["now"], "kfocus main"),
            f"an item chosen in the bar's menu: the menu goes, the window has the keyboard, and it may run: {opened}, {had}, {got}, {kf}")
        say(text == "text the copied text", f"and Paste is given what is copied: {text!r}")
        chooses(on_b, 3)
        say(answer(3)[0] == ["refused"], f"one press runs one item: {answers(3)}")

        # The window that was in front when the menu was drawn is not the one now.
        press(MENU + 10, 10)
        chooses(on_a, 4)
        say(answer(4)[0] == ["refused"] and b("kfocus") == "kfocus main" and front() == on_b, f"an item of a window behind is refused: {answers(4)}, in front {front()}")

        # From the launcher.
        key(LOGO, "press")
        key(SPACE)
        key(LOGO, "release")
        is_open = hc.wait_for(lambda: state().get("launcher") == "opened", 3)
        key(ENTER)
        chooses(on_b, 5)
        got, kf = answer(5)[0], b("kfocus")
        say(is_open and got == ["now"] and kf == "kfocus main" and state().get("launcher") == "closed",
            f"an item chosen in the launcher: its panel closes, and the window has the keyboard: {got}, {kf}, {state().get('launcher')}")

        # A busy app: it answers what was asked before, and then this.
        time.sleep(1.1)  # (a second is between two pings of an ordinary press)
        b("pong-delay 300")
        pings = int(b("pings").split()[1])
        key(KEY_A)
        press(MENU + 10, 10)
        chooses(on_b, 6)
        got, took = answer(6)
        more = int(b("pings").split()[1]) - pings
        say(got == ["now"] and took > 0.45 and more == 2, f"an item waits for the answer to a ping sent after the keyboard came: {got} after {took:.2f} s and {more} pings")

        # The person goes elsewhere before the app has answered.
        press(MENU + 10, 10)
        chooses(on_b, 7)
        press_window(on_a)
        got, took = answer(7)
        say(got == ["refused"] and front() == on_a, f"the keyboard gone to another window meanwhile, the item does not run: {got} after {took:.2f} s, in front {front()}")
        b("pong-delay 0")

        # The screen is locked before the item is chosen, and while the app has yet to answer.
        press(MENU + 10, 10)
        hc.ask(ctl, {"cmd": "lock"})
        is_locked = hc.stage_is(ctl, "locked")
        chooses(on_a, 11)
        got, _ = answer(11)
        hc.ask(ctl, {"cmd": "unlock"})
        is_open = hc.stage_is(ctl, "open") and hc.wait_for(lambda: front() == on_a, 3)
        a("pong-delay 500")
        time.sleep(1.1)
        press(MENU + 10, 10)
        chooses(on_a, 12)
        hc.ask(ctl, {"cmd": "lock"})
        late, took = answer(12)
        say(is_locked and is_open and got == ["refused"] and late == ["refused"], f"nothing runs on a locked screen: {got}, and locked meanwhile {late} after {took:.2f} s")
        hc.ask(ctl, {"cmd": "unlock"})
        a("pong-delay 0")
        hc.stage_is(ctl, "open")
        hc.wait_for(lambda: front() == on_a, 3)

        # An app that does not answer.
        a("nopong on")
        press(MENU + 10, 10)
        chooses(on_a, 8)
        got, took = answer(8)
        say(got == ["refused"] and 0.8 < took < 2, f"an app that says nothing for a second: refused after {took:.2f} s: {got}")
        press_window(on_b)
        press(MENU + 10, 10)
        chooses(on_b, 9)
        say(answer(9)[0] == ["now"] and answers(8) == ["refused"], f"another app's item is not held up by it: {answers(9)}")

        # The app goes before it answers.
        b("nopong on")
        press(MENU + 10, 10)
        chooses(on_b, 10)
        b.close()
        say(answer(10)[0] == ["refused"] and hc.ask(ctl, {"cmd": "windows"})["windows"], f"an app that goes meanwhile: {answers(10)}")
    finally:
        for p in probes:
            p.close()
        if bar:
            bar.close()
        listener.close()
        hc.stop(comp, log)
