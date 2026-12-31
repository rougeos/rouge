"""The menu bar over an app in full screen (T1639, D488, full_screen_bar.rs): it comes at the top edge after a short
wait or at the menu's key, crops the app without moving it, and no app can keep it away or get a press meant for it.
The corners over a full screen app while game mode is on are game_mode.py's."""
import importlib.util
import json
import os
import socket
import time

SECONDS = (23, 23)  # pixman and gles on a hosted runner, as the check prints them

BAR = "org.rouge.Shell.menu-bar"
RED, APP, REST, BLACK = (0xcc, 0x22, 0x22), (0x33, 0xaa, 0x55), (0xaa, 0x55, 0x33), (0, 0, 0)
# The bar's height; the app's picture has its first LINE rows in APP and the rest in REST; full_screen_bar.rs: WAIT, LINGER.
HIGH, LINE, WAIT, LINGER = 28, 100, 0.15, 0.3
CTRL, ESC, KEY_A, LEFT = 29, 1, 30, 0x110
PATIENCE = 1.5


def step(hc, renderer, target, work):
    say = lambda ok, what: hc.check(bool(ok), f"{renderer}: full_screen_bar: {what} (T1639)")
    probe = os.path.abspath(os.path.join(target, "examples", "probe-client"))
    W, H = hc.SIZE
    # (pointer_hold's client, which asks to hold the pointer.)
    spec = importlib.util.spec_from_file_location("pointer_hold", os.path.join(os.path.dirname(os.path.abspath(__file__)), "pointer_hold.py"))
    holds = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(holds)

    def run(name, env, body):
        rt = os.path.join(work, f"{renderer}-{name}")
        folder = os.path.join(rt, "shell.d")
        os.makedirs(folder, 0o700)
        path = os.path.join(rt, "desk.sock")
        listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
        listener.bind(path)
        listener.listen(4)
        with open(os.path.join(folder, "desk.shell"), "w") as f:
            f.write(f"command = {probe} --connect {path}\norder = 10\nmenu = {BAR}\nfeed = yes\napp_menus = yes\n")
        comp, ctl, cenv, log = hc.start(renderer, target, rt, name, {"ROUGE_COMPOSITOR_TEST_INPUT": "1",
                                        "ROUGE_COMPOSITOR_TEST_MENU_KEY_MS": str(int(PATIENCE * 1000)), **env}, ("--shell-folders", folder))
        opened = []
        try:
            desk = hc.ShellProbe(listener)
            opened.append(desk)
            desk(f"layer {BAR} top 0 {HIGH} cc2222 anchor=tlr exclusive={HIGH} keyboard=none")
            app = hc.Probe(target, cenv)
            opened.append(app)
            app("toplevel 300 200 33aa55")
            body(Desk(hc, ctl, app, desk, cenv))
        finally:
            for p in opened:
                p.close()
            listener.close()
            hc.stop(comp, log)

    class Desk:
        def __init__(self, hc, ctl, app, bar, cenv):
            self.hc, self.ctl, self.app, self.bar, self.cenv = hc, ctl, app, bar, cenv

        def ask(self, cmd, **words):
            return self.hc.told_to(self.ctl, {"cmd": cmd, **words})

        def told(self):
            return self.ask("full_screen_bar")["full_screen_bar"]

        def full(self):
            self.app("fullscreen on")
            self.app(f"buffer {W} {H}")
            self.app(f"bands {LINE} 33aa55 aa5533 0 {H}")
            time.sleep(0.3)

        def at(self, *places):
            rows = self.hc.png_rgba(self.ask("picture")["png"])[2]
            return [tuple(self.hc.pixel(rows, x, y))[:3] for x, y in places]

        def looks(self, places, colors):
            got = self.at(*places)
            return all(self.hc.close(g, c) for g, c in zip(got, colors)), got

        def move(self, x, y, wait=0.0):
            self.ask("test_motion", x=x, y=y)
            time.sleep(wait)

        def button(self, state, x, y):
            self.ask("test_button", x=x, y=y, state=state)

        def click(self, x, y):
            self.button("press", x, y)
            self.button("release", x, y)

        def down(self, want, within=3):
            """Whether the bar is that far down, and stands."""
            return bool(self.hc.wait_for(lambda: self.told()["down"] == want, within, 0.01))

        def away(self):
            self.move(400, 300)
            assert self.down(0), self.told()

        def out(self):
            self.away()
            self.move(700, 0)
            assert self.down(HIGH), self.told()

        def presses(self, p):
            return int(p("pointer").split()[3])

        def keys(self, p):
            return int(p("keys").split()[1])

        def key(self, code, state=None):
            self.ask("test_key", code=code, **({"state": state} if state else {}))

        def chord(self):
            self.key(CTRL, "press")
            self.key(ESC)
            self.key(CTRL, "release")

        def focused(self):
            return [w["id"] for w in self.ask("windows")["windows"] if w["focused"]]

    CORNERS = ((0, 0), (W - 1, 0), (0, H - 1), (W - 1, H - 1))

    def whole(d):
        d.move(400, 300)
        d.full()
        window_had = d.focused()

        ok, got = d.looks((*CORNERS, (400, 5), (400, LINE - 1), (400, LINE)), (BLACK,) * 4 + (APP, APP, REST))
        corners = d.ask("desktop_corners")["desktop_corners"]
        say(ok and corners["drawn"] and d.told()["down"] == 0, f"over a full screen app the four corners are round and the bar is away: {got}, {corners['drawn']}")

        # The wait, and a press before it is over.
        before = d.presses(d.app)
        d.move(700, 0)
        d.click(700, 1)
        time.sleep(WAIT + 0.4)
        say(d.presses(d.app) == before + 2 and d.told()["down"] == 0 and not d.told()["out"],
            f"a press at the top before the wait is over is the app's, and the bar does not come after it: {d.presses(d.app) - before}, {d.told()}")
        d.move(400, 300)
        t0 = time.monotonic()
        d.move(700, 0)
        seen = []

        def steps():
            told = d.told()
            seen.append(told["down"])
            return told["out"] and told["down"]

        came = d.hc.wait_for(lambda: d.told()["out"], 3, 0.005)
        took = time.monotonic() - t0
        d.hc.wait_for(lambda: steps() == HIGH, 3, 0.005)
        say(came and WAIT - 0.005 <= took and d.told()["down"] == HIGH, f"it comes {WAIT} s after the pointer is at the top, and no sooner: {took:.3f} s")
        say(any(0 < s < HIGH for s in seen), f"it comes by steps: {sorted(set(round(s, 1) for s in seen))[:12]}")

        # Cropped, not moved.
        ok, got = d.looks(((400, 5), (400, HIGH - 1), (400, HIGH + 12), (400, LINE - 1), (400, LINE), (0, HIGH), (W - 1, HIGH), (0, H - 1)),
                          (RED, RED, APP, APP, REST, BLACK, BLACK, BLACK))
        size = d.ask("windows")["windows"][0]
        say(ok and (size["width"], size["height"], size["x"], size["y"]) == (W, H, 0, 0),
            f"the bar crops the app, which does not move, and the two top corners hang from it: {got}, {size['x']},{size['y']} {size['width']}x{size['height']}")

        # Presses on it.
        before, bars = d.presses(d.app), d.presses(d.bar)
        d.click(400, 10)
        d.click(1, HIGH - 1)
        say(d.presses(d.app) == before and d.presses(d.bar) == bars + 4, f"a press on the bar is the bar's: the app had {d.presses(d.app) - before}, the bar {d.presses(d.bar) - bars}")

        # A strip the bar takes nothing on is nobody's.
        d.bar(f"layer-input {BAR} 100 0 100 {HIGH}")
        before, bars = d.presses(d.app), d.presses(d.bar)
        d.click(400, 10)
        say(d.presses(d.app) == before and d.presses(d.bar) == bars, f"where the bar takes no press, its strip gives none to the app either: {d.presses(d.app) - before}")
        d.bar(f"layer-input {BAR} 0 0 {W} {HIGH}")

        # It goes.
        t0 = time.monotonic()
        d.move(400, 300)
        gone = d.hc.wait_for(lambda: not d.told()["out"], 3, 0.01)
        took = time.monotonic() - t0
        say(gone and took >= LINGER - 0.005 and d.down(0), f"it goes {LINGER} s after the pointer has left it, no sooner: {took:.3f} s")
        ok, got = d.looks(((400, 5), (0, 0), (0, HIGH)), (APP, BLACK, APP))
        say(ok, f"gone, the app is whole again and the corners are at the screen's top: {got}")

        d.out()
        before = d.presses(d.app)
        d.click(400, 300)
        say(not d.told()["out"] and d.presses(d.app) == before + 2, f"a press in the app sends it away at once, and is the app's: {d.told()['out']}, {d.presses(d.app) - before}")

        # A drag that ends at the top.
        d.away()
        d.button("press", 400, 300)
        d.move(700, 0, WAIT + 0.3)
        held = d.told()["down"]
        d.button("release", 700, 0)
        time.sleep(WAIT + 0.3)
        say(held == 0 and d.told()["down"] == 0, f"a drag to the top brings nothing, and neither does letting go there: {held}, {d.told()['down']}")

        # A menu of its.
        d.out()
        d.click(400, 10)
        opened = d.bar(f"popup-of {BAR} 40 100 100 2222cc grab last")
        d.move(400, 300, LINGER + 0.5)
        say(opened == "ok done 0" and d.told()["down"] == HIGH and d.looks(((60, HIGH + 20),), ((0x22, 0x22, 0xcc),))[0],
            f"it stays while a menu of its is open, the pointer elsewhere: {opened}, {d.told()['down']}")
        d.bar("popup-destroy")
        say(d.down(0), f"and goes once the menu is closed: {d.told()}")

        # An app that holds a menu's grab, or leaves full screen and comes back.
        d.app(f"bands {LINE} 33aa55 aa5533 0 {H}")
        d.click(400, 300)
        opened = d.app("popup 200 200 2222cc grab last")
        d.move(400, 300)
        d.move(700, 0)
        came = d.down(HIGH)
        ok, got = d.looks(((60, 10),), (RED,))
        before = d.presses(d.bar)
        d.click(60, 10)
        d.click(60, 10)
        say(opened == "ok done 0" and came and ok and d.presses(d.bar) > before,
            f"an app that holds a grab has the bar over its menu all the same: {opened}, {came}, {got}, the bar had {d.presses(d.bar) - before}")
        d.app("popup-destroy")

        d.away()
        d.move(700, 0)
        d.app("fullscreen off")
        d.app("fullscreen on")
        came = d.down(HIGH)
        d.app("fullscreen off")
        d.app("fullscreen on")
        d.app(f"buffer {W} {H}")
        time.sleep(LINGER + 0.3)
        ok, got = d.looks(((400, 5),), (RED,))
        say(came and ok and d.told()["down"] == HIGH, f"an app that leaves full screen and takes it again does not send it away: {came}, {got}, {d.told()['down']}")
        d.away()

        # The lock.
        d.out()
        d.ask("lock")
        locked = d.hc.stage_is(d.ctl, "locked")
        at_once = d.told()
        d.ask("unlock")
        opened = d.hc.stage_is(d.ctl, "open")
        time.sleep(WAIT + 0.3)
        say(locked and opened and at_once["down"] == 0 and d.told()["down"] == 0, f"at the lock it is away at once, and is not back with the desktop: {at_once['down']}, {d.told()['down']}")

        # The key.
        d.full()
        d.away()
        o = d.keys(d.app)
        k = d.keys(d.bar)
        d.chord()
        got_bar = d.keys(d.bar) - k
        opened = d.bar(f"popup-of {BAR} 40 100 100 2222cc grab last")
        came = d.down(HIGH)
        d.move(400, 300, LINGER + 0.5)
        told = d.told()
        say(got_bar >= 1 and d.keys(d.app) - o <= 1 and opened == "ok done 0" and came and told["down"] == HIGH and told["by_key"],
            f"the menu's key brings it in full screen, and its menu keeps it: the bar had {got_bar} key(s), {opened}, {told}")
        d.bar("popup-destroy")
        at_once = not d.told()["out"]
        d.down(0)
        before = d.keys(d.app)
        d.key(KEY_A)
        say(at_once and d.told()["down"] == 0 and d.focused() == window_had and d.keys(d.app) == before + 1,
            f"its menu closed, the bar goes at once and the app has the keyboard: {at_once}, {d.focused()}, {d.keys(d.app) - before}")
        d.chord()
        came = d.down(HIGH)
        gone = d.down(0, PATIENCE + 2)
        say(came and gone and d.focused() == window_had, f"the key with no menu after it: the bar comes, and goes with the keyboard given back: {came}, {gone}, {d.focused()}")

        # Two screens: only the bar's screen has one to bring.
        second = d.ask("test_screen_add", width=W, height=H)["output"]
        d.away()
        d.move(W + 700, 0, WAIT + 0.3)
        there = d.told()["down"]
        d.move(700, 0)
        here = d.down(HIGH)
        d.move(W + 400, 300)
        gone = d.down(0)
        say(there == 0 and here and gone and d.told()["screen"] is None,
            f"with two screens the top of the other brings nothing, the bar's own brings it, and going to the other sends it away: {there}, {here}, {gone}")
        d.ask("test_screen_remove", output=second)

        # The button to leave full screen: its word, at a press on the bar.
        def window():
            w = d.ask("windows")["windows"][0]
            return w["mode"]["mode"], (w["x"], w["y"], w["width"], w["height"])

        def word(n, pressed=True):
            if pressed:
                d.click(400, 10)
            line = json.dumps({"full_screen": "leave", "window": n}) + "\n"
            assert d.bar("feed-write " + line.encode().hex()) == "wrote"
            time.sleep(0.4)

        d.away()
        d.app("fullscreen off")
        d.app("buffer 300 200")
        time.sleep(0.3)
        was = window()[1]
        d.full()
        number = d.ask("windows")["windows"][0]["id"]
        d.out()
        d.click(400, 300)
        d.out()
        d.click(400, 300)
        word(number, pressed=False)
        say(window()[0] == "fullscreen", f"the bar's word with no press on the bar leaves nothing: {window()}")
        d.out()
        word(number + 1000)
        say(window()[0] == "fullscreen", f"another window's number changes nothing: {window()}")
        d.click(400, 10)
        d.ask("lock")
        d.hc.stage_is(d.ctl, "locked")
        word(number, pressed=False)
        d.ask("unlock")
        d.hc.stage_is(d.ctl, "open")
        say(window()[0] == "fullscreen", f"nothing is left while locked: {window()}")
        d.out()
        # (The pointer is back over the app as the word arrives: the window is not moved under it.)
        d.click(400, 10)
        d.move(400, 300)
        word(number, pressed=False)
        d.app("buffer 300 200")
        time.sleep(0.3)
        mode, place = window()
        say(mode == "normal" and place == was and d.focused() == [number] and not d.told()["out"],
            f"the button's word leaves full screen, the window where it was, {was}, with the keyboard, the bar as ever: {mode}, {place}, {d.focused()}, {d.told()}")
        d.app("fullscreen on")
        time.sleep(0.3)
        say(window()[0] == "normal", f"and the app that asks again at once does not get it back: {window()}")

    def held(d):
        game = holds.Client(target, d.cenv)
        try:
            d.move(400, 300)
            before = d.focused()
            game("window 300 200")
            assert d.hc.wait_for(lambda: d.focused() and d.focused() != before, 5), "the game has no keyboard"
            game(f"full {W} {H}")
            time.sleep(0.3)

            # A lock that begins with the pointer already at the top: no place, no bar.
            d.click(400, 300)
            d.move(700, 0)
            mark = game.mark()
            game("lock keep")
            locked = game.wait("locked", mark)
            time.sleep(WAIT + 0.4)
            say(locked and d.told()["down"] == 0, f"a locked pointer does not bring the bar at the top: {locked}, {d.told()}")
            d.ask("test_motion", dx=0, dy=-5000)
            time.sleep(WAIT + 0.3)
            say(d.told()["down"] == 0, f"nor as its mouse moves on up: {d.told()}")
            game("free")

            mark = game.mark()
            game("confine keep")
            d.click(400, 300)
            confined = game.wait("confined", mark)
            mark = game.mark()
            d.ask("test_motion", dx=300, dy=-5000)
            came = d.down(HIGH)
            freed = game.wait("unconfined", mark)
            say(confined and came and freed, f"a confined one brings it at the top, and is let out to it: {confined}, {came}, {freed}")
            bars = d.presses(d.bar)
            d.ask("test_motion", dx=0, dy=10)
            d.click(700, 10)
            say(d.presses(d.bar) == bars + 2, f"and reaches it: the bar had {d.presses(d.bar) - bars}")
            mark = game.mark()
            d.move(400, 300)
            d.click(400, 300)
            again = game.wait("confined", mark)
            say(again and d.down(0), f"back in the window and pressed there, it is confined again: {again}, {d.told()}")

            # A visit to the menu by its key, from a locked pointer: the bar and the menu, and back (T1672).
            game("free")
            mark = game.mark()
            game("lock keep")
            d.click(400, 300)
            assert game.wait("locked", mark), game.events[mark:]
            had = d.focused()

            def cursor():
                return d.ask("test_motion", dx=0, dy=0)["cursor"]

            def visit():
                game("nocursor")
                hidden = cursor() is None
                mark = game.mark()
                d.chord()
                opened = d.bar(f"popup-of {BAR} 40 100 100 2222cc grab last")
                down = d.down(HIGH)
                gone = game.wait("unlocked", mark)
                seen = cursor()
                menu = d.looks(((60, HIGH + 20),), ((0x22, 0x22, 0xcc),))[0]
                say(hidden and opened == "ok done 0" and down and d.told()["by_key"] and menu and gone and seen == "default",
                    f"the menu's key over a locked pointer brings the bar with the menu, the lock goes and the arrow is seen: hidden before {hidden}, {opened}, {d.told()}, menu {menu}, {gone}, {seen}")

            visit()
            mark = game.mark()
            d.key(ESC)
            d.bar("popup-destroy")
            away = d.down(0)
            locked = game.wait("locked", mark)
            say(away and d.focused() == had and locked,
                f"Escape: the menu and the bar go, the keyboard is the window's, and it is locked again with no press: {away}, {d.focused()} {had}, {locked}")

            d.click(400, 300)
            assert game.is_held(), game.events[-4:]
            visit()
            mark = game.mark()
            d.click(60, HIGH + 20)
            d.bar("popup-destroy")
            d.move(400, 300)
            away = d.down(0)
            time.sleep(0.3)
            free = not game.since(mark, "locked")
            d.click(400, 300)
            after = game.wait("locked", mark)
            say(away and d.focused() == had and free and after,
                f"a press on the menu's row: not locked till a press in the window: {away}, free {free}, then {after}")
        finally:
            game.close()

    def reduced(d):
        d.move(400, 300)
        d.full()
        d.move(700, 0)
        d.hc.wait_for(lambda: d.told()["out"], 3, 0.005)
        first = d.told()["down"]
        d.move(400, 300)
        d.hc.wait_for(lambda: not d.told()["out"], 3, 0.005)
        then = d.told()["down"]
        say((first, then) == (HIGH, 0), f"with Reduce Motion it is there at once, and gone at once: {first}, {then}")

    run("full-screen-bar", {}, whole)
    run("full-screen-bar-held", {}, held)
    run("full-screen-bar-still", {"ROUGE_REDUCED_MOTION": "1"}, reduced)
