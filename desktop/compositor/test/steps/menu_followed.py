"""T2389: a popup that follows a bar's menu. A bar never takes the keyboard, so with its menu closed its
app has neither the keyboard nor the pointer. What the person chose in that menu may ask them something
all the same (a network's password): one popup out of the same bar is given its grab, for the press or the
key that chose, right after the menu. And the menus of a bar's titles give way to each other while the
pointer stays on the bar, for one press, however long each is open. Every refusal is read in the
compositor's log too, so that a line holds only for the reason it names."""
import json
import os
import re
import socket
import time

SECONDS = (48, 0)  # on a hosted runner, as the check prints it

RETURN, LETTER, DOWN = 28, 30, 108
W, H = 100, 60
LINGER = 1.2  # longer than a menu may be followed

NOT_ITS = "the serial is not of an input event sent to this client"
LATE = "after a menu: too late"
PRESSED = "after a menu: its press is not the last one, or gave something already"
NO_SERIAL = "after a menu: the serial is not of an input event sent to this client"
HELD = "after a menu: a surface holds the keyboard"
OPENS = "after a menu: an app opens"
LOCKED = "after a menu: the screen is locked, or a question stands"


def step(hc, renderer, target, work):
    if renderer == "gles":
        return  # nothing that is drawn is looked at
    rt = os.path.join(work, f"{renderer}-menu-followed")
    folder = os.path.join(rt, "shell.d")
    os.makedirs(folder, 0o700)
    probe = os.path.abspath(os.path.join(target, "examples", "probe-client"))
    listeners = []
    for i, name in enumerate(("bar", "holder")):
        path = os.path.join(rt, f"{name}.sock")
        listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
        listener.bind(path)
        listener.listen(4)
        listeners.append(listener)
        with open(os.path.join(folder, f"{name}.shell"), "w") as f:
            f.write(f"command = {probe} --connect {path}\norder = {10 + i}\n" + ("feed = yes\nends = yes\n" if name == "bar" else ""))
    comp, ctl, cenv, log = hc.start(renderer, target, rt, "menu-followed", {
        "ROUGE_COMPOSITOR_TEST_INPUT": "1", "ROUGE_COMPOSITOR_LOG": "warn,rouge_compositor=info,rouge_compositor::popup_grab=debug"}, ("--shell-folders", folder))
    probes, pieces = [], []
    menu_x = hc.SIZE[0] - 160
    on_bar, in_menu, desk = (menu_x + 10, 10), (menu_x + 20, 28 + 20), (hc.SIZE[0] - 10, hc.SIZE[1] - 10)
    closed_at = 0.0
    say = lambda ok, what: hc.check(ok, f"{renderer}: {what} (T2389)")  # noqa: E731
    stack = lambda: [w for w in hc.ask(ctl, {"cmd": "windows"})["windows"] if w["mapped"]]  # noqa: E731
    focused = lambda: [w["id"] for w in stack() if w["focused"]]  # noqa: E731
    active = lambda: [w["id"] for w in stack() if w["active"]]  # noqa: E731
    free = lambda: hc.ask(ctl, {"cmd": "info"})["grabs"] == {"pointer": False, "keyboard": False}  # noqa: E731

    def button(at, *states):
        for state in states or ("press", "release"):
            hc.told_to(ctl, {"cmd": "test_button", "x": at[0], "y": at[1], "state": state})

    def key(code):
        hc.told_to(ctl, {"cmd": "test_key", "code": code})

    def move(at):
        hc.told_to(ctl, {"cmd": "test_motion", "x": at[0], "y": at[1]})

    def orders_refused():
        return sum(json.loads(line).get("end") == "refused" for line in json.loads(bar("feed"))["lines"])

    def verdicts():
        """What the compositor wrote of each grab it was asked for: "granted", or why not."""
        with open(log.name) as f:
            return [why or verdict for verdict, why in re.findall(r"popup grab (granted|refused \(([^)]*)\)):", f.read())]

    def ask_grab(p, command):
        """A popup that asks for a grab: what its app was told, and why."""
        n = len(verdicts())
        r = p(command)
        said = hc.wait_for(lambda: verdicts()[n:], 1) or ["nothing in the log"]
        return r, said[-1]

    def opened(*states):
        """The bar's menu, opened by a press on the bar. The serial of that press, or None."""
        button(on_bar, *states)
        serial = bar("serial").split()[1]
        return serial if bar(f"popup-of bar {menu_x} {W} {H} 22aa22 grab last") == "ok done 0" else None

    def close(how="destroyed"):
        """The menu goes: "destroyed" by its app, or "finished" and still drawn."""
        nonlocal closed_at
        bar("serial")
        closed_at = time.monotonic()
        bar("popup-destroy" if how == "destroyed" else "popup-finish")

    def chosen(by="a press", how="destroyed"):
        """Something chosen in the menu, which goes: by a press in it, by the release of the press that
        opened it, or by a key with the pointer on the desktop. The serial that opened it."""
        serial = opened(*(("press",) if by == "the release" else ()))
        if by == "a press":
            button(in_menu)
        elif by == "the release":
            button(in_menu, "release")
        else:
            move(desk)
            for _ in range(17 if by == "the last of many keys" else 0):
                key(DOWN)
            key(RETURN)
        close(how)
        return serial

    def asked(serial="last"):
        return ask_grab(bar, f"popup-of bar {menu_x - 60} {W} {H} 2222aa grab {serial}")

    def follows(what, serial, r):
        """The popup has the keyboard, over the window that stays active and has it again after it."""
        bar("keys-on")
        key(LETTER)
        kf, k, on = bar("kfocus"), bar("keys-on"), active()
        bar("popup-destroy")
        window("keys-on")
        key(LETTER)
        after = window("keys-on")
        say(serial and r == ("ok done 0", "granted") and kf == "kfocus popup" and k == "keys-on popup" and on == [w["id"]] and after == "keys-on main" and free(),
            f"{what}: {r}, {kf}, a letter: {k}, the active window {on}; after it a letter: {after}")

    def refused(what, r, why, is_late=False):
        """The popup was told to go, for that reason, and the window has the keyboard: a letter arrives
        there. `is_late`: asked more than a second after the menu; else all of it was within one."""
        took = time.monotonic() - closed_at
        window("keys-on")
        key(LETTER)
        kf, k = bar("kfocus"), window("keys-on")
        bar("popup-destroy")
        say(r == ("ok done 1", why) and kf == "kfocus none" and k == "keys-on main" and free() and (took >= 1) == is_late,
            f"refused: {what}: {r}, {took:.2f} s after the menu, the bar {kf}, a letter to the window: {k}")

    try:
        for listener in listeners:
            pieces.append(hc.ShellProbe(listener))
        bar, holder = pieces
        r = bar("layer bar top 0 28 222222 anchor=tlr exclusive=28 keyboard=none")
        window = hc.Probe(target, cenv)
        probes.append(window)
        window("toplevel 300 200 3355aa")
        window("frame 300")
        w = stack()[0]
        on_window = (w["x"] + 10, w["y"] + 10)
        # The pointer is not on the bar's app where the row was, so that only the rule can give the grab.
        clear = w["y"] >= 28 and not (w["x"] <= in_menu[0] < w["x"] + w["width"] and w["y"] <= in_menu[1] < w["y"] + w["height"]) \
            and not (w["x"] <= desk[0] < w["x"] + w["width"] and w["y"] <= desk[1] < w["y"] + w["height"])
        say(r.startswith("configured") and focused() == [w["id"]] and clear, f"a bar, a window with the keyboard, and the places pressed clear of it (set-up: {r}, {w})")
        if not clear:
            return

        # With the serial of the press that opened the menu, as our renderer names it.
        for by, how in (("a press", "destroyed"), ("a press", "finished"), ("the release", "destroyed"), ("a key", "destroyed"), ("a key", "finished"), ("the last of many keys", "destroyed")):
            serial = chosen(by, how)
            back = window("kfocus")
            follows(f"chosen by {by}, the menu {how}, the window {back}: a popup of the bar follows it", serial and back == "kfocus main", asked(serial))

        # From title to title with the one press, the pointer on the bar.
        serial = opened()
        close()
        second = asked(serial)
        time.sleep(LINGER)
        close()
        third = asked(serial)
        say(serial and second == third == ("ok done 0", "granted") and bar("kfocus") == "kfocus popup",
            f"the next title's menu, and the one after it {LINGER} s later, for one press: {second}, {third}")
        # The pointer leaves the bar: one more, and that is the last.
        time.sleep(LINGER)
        move(desk)
        close()
        first = asked(serial)
        close()  # (with nothing typed in it: a key would be a press of its own)
        refused(f"the second with the pointer off the bar, for that one press (the first: {first[1]})", asked(serial) if first[1] == "granted" else first, NOT_ITS)

        serial = opened("press")
        close()
        second = asked(serial)
        time.sleep(LINGER)
        button(in_menu, "release")
        close()
        follows(f"a press held from one title to the next ({second}) and let go on a row {LINGER} s later: a popup follows the menu", serial and second[1] == "granted", asked(serial))

        opened()
        close()
        key(LETTER)
        refused("the next title's menu, after a key typed in the window", asked(), PRESSED)
        opened()
        close()
        time.sleep(LINGER)
        refused("the next title's menu, long after the first one closed", asked(), LATE, True)

        # The press was the last one no more, or was used for an order of the shell's.
        serial = opened()
        close()
        button(on_bar)
        move(desk)
        r = asked(serial)
        took = time.monotonic() - closed_at
        # That press is not spent with it: a menu opened for it is followed.
        move(on_bar)
        bar(f"popup-of bar {menu_x} {W} {H} 22aa22 grab last")
        close()
        second = asked()
        bar("popup-destroy")
        say(r == ("ok done 1", PRESSED) and took < 1 and second == ("ok done 0", "granted"), f"refused: one after another press on the bar, for the one before: {r}, {took:.2f} s after the menu; what follows a menu for that other press: {second}")
        chosen()
        bar("feed-write " + b'{"end":"later"}\n'.hex())
        bar("pointer")
        refused("one for a press that gave an order already", asked(), PRESSED)

        chosen()
        first = asked()
        bar("popup-destroy")
        refused(f"a second popup for one press (the first: {first[1]})", asked() if first[1] == "granted" else first, NOT_ITS)
        chosen()
        first = asked("0")
        refused(f"a second popup where the first named no press (it: {first[1]})", asked() if first == ("ok done 1", NO_SERIAL) else first, NOT_ITS)

        # Also with the pointer on the bar, where a menu that is given does not spend it.
        serial, before = opened(), orders_refused()
        close()
        r = asked("0")
        took = time.monotonic() - closed_at
        bar("feed-write " + b'{"end":"later"}\n'.hex())
        spent = hc.wait_for(lambda: orders_refused() > before, 1)
        bar("popup-destroy")
        say(serial and r == ("ok done 1", NO_SERIAL) and took < 1 and bool(spent), f"refused: one that names no press, the pointer on the bar: {r}, {took:.2f} s after the menu; that press gives no order after it: {bool(spent)}")

        # Another surface of the bar's app is not the bar.
        chosen()
        bar("layer under overlay 160 120 884488 anchor=tr exclusive=-1 margin=28,0,0,0 keyboard=none")
        on, first = bar("pfocus"), asked()
        bar("popup-destroy")
        r = asked()
        bar("layer-destroy under")
        refused(f"a second popup with the pointer on another surface of the bar's app (the first: {first[1]}, {on})", r if first[1] == "granted" and on == "pfocus other" else first, NOT_ITS)

        chosen()
        time.sleep(LINGER)
        refused("one that comes late", asked(), LATE, True)
        for what, other in (("a press on the window", lambda: button(on_window)), ("a key typed in the window", lambda: key(LETTER)), ("a press on the desktop's bare ground", lambda: button(desk))):
            chosen()
            other()
            r = asked()
            if focused() != [w["id"]]:
                button(on_window)
            refused(f"one after {what}", r, PRESSED)

        opened()
        button(in_menu)
        closed_at = time.monotonic()
        button(desk)
        refused("one after a menu that a press outside closed", asked(), NOT_ITS)

        # An app that the choice starts: nobody has the keyboard until it is there.
        opened()
        button(in_menu)
        token = bar("token last")
        close()
        r = asked()
        took = time.monotonic() - closed_at
        kf = bar("kfocus")
        bar("popup-destroy")
        say(r == ("ok done 1", OPENS) and took < 1 and kf == "kfocus none" and token != "token (none)", f"refused: one while an app opens: {r}, {took:.2f} s after the menu, the bar {kf}")
        button(on_window)

        # The press that opened the menu, once a later one that no app gets has ended the wait for an app.
        serial = opened()
        key(RETURN)
        token = bar("token last")
        button(desk)
        bar("popup-destroy")
        back = window("kfocus")
        move(on_bar)
        closed_at = time.monotonic()
        refused(f"the bar's press, after an app was waited for and a press outside the menu ended that ({back})", asked(serial) if token != "token (none)" and back == "kfocus main" else (token, back), NOT_ITS)

        # Another window gets the keyboard, with no press.
        other = hc.Probe(target, cenv)
        probes.append(other)
        other("toplevel 60 60 aa5533")
        other("frame 300")
        o = next(v for v in stack() if v["id"] != w["id"])
        button(on_window)
        chosen()
        hc.told_to(ctl, {"cmd": "test_focus", "id": o["id"]})
        r, on = asked(), focused()
        button(on_window)
        refused(f"one after another window got the keyboard ({on == [o['id']]})", r, NOT_ITS)
        # And while the menu is open: only this order takes the keyboard's grab alone from a menu.
        serial = opened()
        for on in (True, False):
            hc.told_to(ctl, {"cmd": "test_keys_held", "on": on})
        hc.told_to(ctl, {"cmd": "test_focus", "id": o["id"]})
        close("finished")
        r, on = asked(serial), focused()
        button(on_window)
        refused(f"one after a menu that had lost the keyboard to another window ({on == [o['id']]})", r if serial else serial, NOT_ITS)
        # A window of the bar's own app is anything else too.
        bar("toplevel 60 60 55aa33")
        bar("frame 300")
        own = next(v for v in stack() if v["id"] not in (w["id"], o["id"]))
        button(on_window)
        chosen()
        hc.told_to(ctl, {"cmd": "test_focus", "id": own["id"]})
        r, on = asked(), focused()
        bar("unmap")
        button(on_window)
        refused(f"one after a window of the bar's own app got the keyboard ({on == [own['id']]})", r, NOT_ITS)

        # Another piece's surface holds the keyboard, as the system's question does. The bar's menu opens
        # over it, for the press on the bar, and the keyboard is that surface's again after it.
        holder("layer holder overlay 100 100 00ff00 keyboard=exclusive")
        serial = chosen()
        r = asked()
        took, kf = time.monotonic() - closed_at, holder("kfocus")
        bar("popup-destroy")
        say(serial and r == ("ok done 1", HELD) and took < 1 and kf == "kfocus other", f"refused: one past a surface that holds the keyboard (its menu opened: {bool(serial)}): {r}, {took:.2f} s after the menu, that surface {kf}")
        holder("layer-destroy holder")

        # Only a menu of a bar that never takes the keyboard leaves anything. With no press named, the
        # reason tells whether one did.
        def leaves_nothing(what, p, menu, at):
            r1 = p(menu + " last")
            button(at)
            p("serial")
            p("popup-destroy")
            r2 = ask_grab(p, menu + " 0")
            p("popup-destroy")
            say(r1 == "ok done 0" and r2 == ("ok done 1", NOT_ITS), f"refused: one that names no press, after a menu of {what}: {r1}, then {r2}")

        # It reaches out of its window. It stands about the point 10 in and 10 down, moved by what is given.
        button(on_window)
        out = f"popup-at 0 {w['height'] + 20} 60 60 ff0000 grab"
        at = (w["x"] + 10, w["y"] + 10 + w["height"] + 20)
        leaves_nothing("an app's window", window, out, at)
        r = bar("layer asks top 160 28 444444 anchor=tl keyboard=ondemand")
        button((10, 28 + 10))
        leaves_nothing(f"a bar that takes the keyboard itself ({r.split()[0]})", bar, f"popup-of asks 10 {W} {H} 22aa22 grab", (30, 28 + 28 + 20))
        bar("layer-destroy asks")

        # A menu that the compositor ends, with no press.
        button(on_window)
        serial = opened()
        closed_at = time.monotonic()
        hc.told_to(ctl, {"cmd": "set_scale", "scale": 1.25})
        gone = bar("kfocus")
        refused(f"one after a menu that a change of the screen's scale closed ({gone})", asked(serial) if serial and gone == "kfocus none" else (serial, gone), NOT_ITS)
        hc.told_to(ctl, {"cmd": "set_scale", "scale": 1})
        w = next(v for v in stack() if v["id"] == w["id"])
        on_window = (w["x"] + 10, w["y"] + 10)

        # The last: nothing is unlocked here.
        button(on_window)
        chosen()
        hc.ask(ctl, {"cmd": "lock"})
        r = asked()
        took = time.monotonic() - closed_at
        say(r == ("ok done 1", LOCKED) and took < 1 and bar("kfocus") == "kfocus none", f"refused: one under the lock: {r}, {took:.2f} s after the menu")
    finally:
        for p in (*probes, *pieces):
            p.close()
        hc.stop(comp, log)
        for listener in listeners:
            listener.close()
