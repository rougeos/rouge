"""A row of an app's declared menu: its shortcut is pressed once in the window that was in front, and nowhere else
(T2542; src/chord.rs, src/app_menus.rs). What is pressed is what the compositor allows, whoever read the file.

The app is a stand-in that writes down every key event it gets. The keys go to it as to any app, with nothing
drawn that depends on the renderer, so with gles it returns at once."""
import json
import os
import socket
import time

SECONDS = (12, 0)  # pixman and gles

BAR = "org.rouge.Shell.menu-bar"
MENU = 600
# The modifiers' bits as the keymaps have them.
SHIFT, CONTROL, ALT = 1, 4, 8


def step(hc, renderer, target, work):
    if renderer == "gles":
        return
    rt = os.path.join(work, f"{renderer}-declared-press")
    folder, keyboards = os.path.join(rt, "shell.d"), os.path.join(rt, "keyboards")
    os.makedirs(folder, 0o700)
    os.mkdir(keyboards, 0o700)
    probe = os.path.abspath(os.path.join(target, "examples", "probe-client"))
    path = os.path.join(rt, "bar.sock")
    listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    listener.bind(path)
    listener.listen(4)
    with open(os.path.join(folder, "bar.shell"), "w") as f:
        f.write(f"command = {probe} --connect {path}\nfeed = yes\napp_menus = yes\n")
    # (A session alone follows the person's own keyboard layout.)
    _bus, note, env = hc.as_session(rt)
    env.update(ROUGE_COMPOSITOR_TEST_INPUT="1", ROUGE_KEYBOARD_FOLDER=keyboards)
    comp, ctl, cenv, log = hc.start(renderer, target, rt, f"wayland-declared-press-{renderer}", env, ("--shell-folders", folder))
    probes, bar, count = [], None, [0]
    say = lambda ok, what: hc.check(ok, f"{renderer}: {what} (T2542)")

    def lines():
        return [json.loads(l) for l in json.loads(bar("feed"))["lines"]]

    def focus():
        return [v for v in lines() if "focus" in v][-1]["focus"] or {}

    def front():
        return focus().get("window")

    def answers(n):
        return [v["app_menu"] for v in lines() if v.get("n") == n and "app_menu" in v]

    def press(x, y):
        for s in ("press", "release"):
            hc.told_to(ctl, {"cmd": "test_button", "x": x, "y": y, "state": s})

    def press_window(id):
        w = next(w for w in hc.ask(ctl, {"cmd": "windows"})["windows"] if w["id"] == id)
        press(w["x"] + 10, w["y"] + w["height"] - 10)
        hc.wait_for(lambda: front() == id, 3)

    def says(window, keys):
        count[0] += 1
        said = {"app_menu": "press", "window": window, "n": count[0], **({} if keys is None else {"keys": keys})}
        bar("feed-write " + (json.dumps(said) + "\n").encode().hex())
        return count[0]

    def answer(n):
        hc.wait_for(lambda: answers(n), 3, 0.02)
        return answers(n)

    def chooses(window, *keys):
        """The person's press on the bar, and the row with these keys for that window: what it was answered."""
        press(MENU + 10, 10)
        return answer(says(window, list(keys) or None))

    def got(p):
        """Its key events since the last time, and what each press was."""
        return p("keylog").split()[1:], p("syms").split()[1:]

    def window(rgb):
        before = front()
        p = hc.Probe(target, cenv)
        probes.append(p)
        p(f"toplevel 300 200 {rgb}")
        p("clipboard")
        p("kevents")
        return p, hc.wait_for(lambda: front() != before and front(), 3)

    def chord(number, held):
        return [f"{number}+{held}", f"{number}-{held}"]

    def pressed(app, window, keys, number, held, sym, layout, what):
        got(app)
        said = chooses(window, *keys)
        hc.wait_for(lambda: int(app("mods").split()[1]) == 0, 3)
        events, syms = got(app)
        say(said == ["now"] and events == chord(number, held) and syms == [f"{sym}@{layout}"] and app("mods") == "mods 0",
            f"{what}: {'-'.join(keys)} is one press: {said}, {events}, {syms}, then {app('mods')}")

    def nothing(app, said, what):
        time.sleep(0.2)
        events, _ = got(app)
        say(said == ["refused"] and events == [], f"{what}: nothing is pressed: {said}, {events}")

    def layout_is(app, layout, name):
        file = os.path.join(keyboards, f"{os.geteuid()}.json")
        with open(file + ".new", "w") as f:
            json.dump({"layout": layout}, f)
        os.rename(file + ".new", file)
        return hc.wait_for(lambda: app("typed").endswith(name), 3)

    try:
        bar = hc.ShellProbe(listener)
        bar(f"layer {BAR} top 0 28 222222 anchor=tlr exclusive=28 keyboard=none")
        a, on_a = window("3355aa")
        press_window(on_a)
        a("frame 100")
        a("copy the copied text")
        b, on_b = window("aa5533")  # (never pressed by the person: it opens with the keyboard)
        say(on_a and on_b and on_a != on_b and "isDialog" not in focus() and "noKeys" not in focus(),
            f"two windows, neither a dialog, and the layout has every key: {focus()}")
        time.sleep(0.2)
        got(a), got(b)

        early = b("paste")
        early = b("pasted") if early == "asked" else early
        pressed(b, on_b, ["Control", "V"], 47, CONTROL, "v", 0, "Paste")
        r = b("paste")
        r = b("pasted") if r == "asked" else r
        say("copied" not in early and r == "text the copied text",
            f"and it counts as the person's press in the app, which is given what is copied only then: {early!r}, then {r!r}")

        pressed(b, on_b, ["Control", "T"], 20, CONTROL, "t", 0, "a chosen row")
        time.sleep(0.8)  # (past the delay after which a held key repeats)
        nothing(b, answer(says(on_b, ["Control", "T"])), "a second row with no second press of the person's")
        say(got(a)[0] == [], "the other app got no key")
        pressed(b, on_b, ["Control", "plus"], 13, CONTROL | SHIFT, "plus", 0, "a sign that takes Shift")
        pressed(b, on_b, ["Alt", "Left"], 105, ALT, "Left", 0, "with Alt")
        pressed(b, on_b, ["F5"], 63, 0, "F5", 0, "an F key alone")

        for keys in (["T"], ["Shift", "A"], ["Command", "Q"], ["Control", "Return"], ["Control", "space"], ["Alt", "F4"],
                     ["Alt", "Shift", "Tab"], ["Control", "Alt", "Delete"], ["Control", "Escape"]):
            nothing(b, chooses(on_b, *keys), f"a chord sent past the reader, {'-'.join(keys)}")
        say({w["id"] for w in hc.ask(ctl, {"cmd": "windows"})["windows"]} == {on_a, on_b}, "and both windows are there still")

        # A layout with no Latin letter, typed with: the key of the other one, and the person's own after it.
        is_russian = layout_is(b, "ru", "Russian")
        pressed(b, on_b, ["Control", "T"], 20, CONTROL, "t", 0, "with a Russian layout typed with")
        groups = b("groups")
        say(is_russian and groups.endswith("on 1"), f"and Russian is typed with again after it: {groups}")
        is_german = layout_is(b, "de", "German")
        pressed(b, on_b, ["Control", "plus"], 27, CONTROL, "plus", 0, "where the layout has the sign on a key of its own")
        lacks = focus().get("noKeys") or []
        say(is_german and "bracketleft" in lacks and "A" not in lacks, f"the keys that no layout gives are told: {lacks}")
        nothing(b, chooses(on_b, "Control", "bracketleft"), "a key that no layout gives")
        is_french = layout_is(b, "fr", "French")
        pressed(b, on_b, ["Control", "1"], 2, CONTROL, "ampersand", 0, "a digit that is typed with Shift there goes without it")
        say(is_french and layout_is(b, "us", "English (US)") and hc.wait_for(lambda: "noKeys" not in focus(), 3), "the American layout again")

        # A dialog of the app in front.
        b("d open sheet 200 150 112233 over=main")
        on_dialog = hc.wait_for(lambda: next((w["id"] for w in hc.ask(ctl, {"cmd": "windows"})["windows"] if w["id"] not in (on_a, on_b)), None), 3)
        press_window(on_dialog)
        is_told = hc.wait_for(lambda: front() == on_dialog and focus().get("isDialog") is True, 3)
        got(b)
        said = chooses(on_dialog, "Control", "T")
        say(is_told, f"a dialog in front is told as one: {focus()}")
        nothing(b, said, "in a dialog")
        say(chooses(on_dialog) == ["now"], "while a row of the app's own menu runs in it")
        b("d close sheet")
        press_window(on_b)

        # A dialog turns modal while the app has yet to answer, and does not take the keyboard: another program's, as a
        # portal's, while the person types.
        handle = b("d export main 1").split()[1]
        c = hc.Probe(target, cenv)
        probes.append(c)
        c(f"d import i {handle}")
        c("d open ask 200 150 445566 via=i")
        press_window(on_b)
        time.sleep(1.1)  # (a second is between two pings of an ordinary press)
        b("pong-delay 700")
        b("kevents")
        got(b)
        press(MENU + 10, 10)
        pings = b("pings").split()[1]
        n = says(on_b, ["Control", "T"])
        hc.wait_for(lambda: b("pings").split()[1] != pings, 2, 0.01)  # (the choice is taken: the app is asked)
        for _ in range(2):
            hc.press(ctl, 30)
        c("d mark ask modal")
        is_early, kept = answers(n) == [], b("kevents")
        said = answer(n)
        time.sleep(0.2)
        events, _ = got(b)
        say(is_early and kept == "kevents -", f"the dialog turned modal before the answer, and the keyboard did not go to it: {is_early}, {kept}")
        say(said == ["refused"] and events == ["30+0", "30-0"] * 2, f"with a modal dialog that came meanwhile: nothing is pressed: {said}, {events}")
        say(front() == on_b and focus().get("isDialog") is True, f"and its window is told as one with a dialog: {focus()}")
        b("pong-delay 0")
        c.close()
        say(hc.wait_for(lambda: "isDialog" not in focus(), 3), f"and as none once it has gone: {focus()}")

        # A modal window that has no parent.
        b("d open lone 200 150 778899 modal")
        on_lone = hc.wait_for(lambda: next((w["id"] for w in hc.ask(ctl, {"cmd": "windows"})["windows"] if w["id"] not in (on_a, on_b)), None), 3)
        press_window(on_lone)
        is_told = hc.wait_for(lambda: front() == on_lone and focus().get("isDialog") is True, 3)
        got(b)
        said = chooses(on_lone, "Control", "T")
        say(is_told, f"a modal window with no parent is told as a dialog: {focus()}")
        nothing(b, said, "in a modal window with no parent")
        b("d close lone")
        press_window(on_b)

        # The person goes elsewhere before the app has answered.
        time.sleep(1.1)  # (a second is between two pings of an ordinary press)
        b("pong-delay 600")
        got(a), got(b)
        press(MENU + 10, 10)
        n = says(on_b, ["Control", "T"])
        press_window(on_a)
        nothing(b, answer(n), "with the keyboard gone to another window meanwhile")
        time.sleep(0.7)
        say(got(a)[0] == [] and got(b)[0] == [], "in neither app, also once the answer has come")
        nothing(b, chooses(on_b, "Control", "T"), "for a window that is not in front")
        b("pong-delay 0")
        press_window(on_b)

        # A window that does not answer.
        b("nopong on")
        got(a), got(b)
        nothing(b, chooses(on_b, "Control", "T"), "in a window that does not answer")
        b.close()

        # A locked screen, and locked while the app has yet to answer.
        press_window(on_a)
        press(MENU + 10, 10)
        hc.ask(ctl, {"cmd": "lock"})
        is_locked = hc.stage_is(ctl, "locked")
        got(a)
        nothing(a, answer(says(on_a, ["Control", "T"])), "on a locked screen")
        hc.ask(ctl, {"cmd": "unlock"})
        is_open = hc.stage_is(ctl, "open") and hc.wait_for(lambda: front() == on_a, 3)
        a("pong-delay 500")
        time.sleep(1.1)
        got(a)
        press(MENU + 10, 10)
        n = says(on_a, ["Control", "T"])
        hc.ask(ctl, {"cmd": "lock"})
        say(is_locked and is_open, "the screen was locked, and open again")
        nothing(a, answer(n), "locked before the app has answered")
        hc.ask(ctl, {"cmd": "unlock"})
    finally:
        for p in probes:
            p.close()
        if bar:
            bar.close()
        listener.close()
        hc.stop(comp, log)
        note.close()
