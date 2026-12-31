"""The launcher, the side column and the row of apps as the main screen is removed while each is up
(T2347): each goes on to the new main one, closes there leaving nothing, and opens there next."""
import json
import os
import socket
import time

SECONDS = (8, 8)

TAB, SPACE, META = 15, 57, 125
PANEL, ROW, COLUMN = "org.rouge.Shell.launcher", "org.rouge.Shell.switcher", "org.rouge.Shell.column"
RED, GREEN, BLUE = (0xcc, 0x22, 0x22), (0, 255, 0), (0x22, 0x22, 0xcc)


def step(hc, renderer, target, work):
    say = lambda ok, what: hc.check(ok, f"{renderer}: main screen removed: {what} (T2347)")
    rt = os.path.join(work, f"{renderer}-own-screen")
    folder = os.path.join(rt, "shell")
    os.makedirs(folder, 0o700)
    path = os.path.join(rt, "desk.sock")
    listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    listener.bind(path)
    listener.listen(1)
    probe = os.path.abspath(os.path.join(target, "examples", "probe-client"))
    with open(os.path.join(folder, "desk.shell"), "w") as f:
        f.write(f"command = {probe} --connect {path}\nfeed = yes\nlauncher = {PANEL}\nswitcher = {ROW}\narea = {COLUMN}\n")
    comp, ctl, cenv, log = hc.start(renderer, target, rt, "wayland-own-screen",
                                    {"ROUGE_COMPOSITOR_TEST_INPUT": "1", "ROUGE_COMPOSITOR_TEST_SWITCHER_MS": "50"}, ("--shell-folders", folder))
    probes = []
    try:
        desk = hc.ShellProbe(listener)
        probes.append(desk)

        def ask(cmd, **words):
            r = hc.ask(ctl, {"cmd": cmd, **words})
            assert r.get("ok"), (cmd, words, r)
            return r

        def key(code, state=None):
            ask("test_key", code=code, **({"state": state} if state else {}))

        def chord():
            key(META, "press")
            key(SPACE)
            key(META, "release")

        def feed(line):
            desk("feed-write " + (json.dumps(line, separators=(",", ":")) + "\n").encode().hex())

        def at(x, y):
            return hc.pixel(hc.png_rgba(ask("picture")["png"])[2], x, y)

        # (Off the middle, where the pointer may lie.)
        middle = lambda: at(hc.SIZE[0] // 2 - 80, hc.SIZE[1] // 2 - 30)
        side = lambda: at(hc.SIZE[0] - 50, 300)
        on = lambda where, color: bool(hc.wait_for(lambda: hc.close(where(), color), 3))
        off = lambda where, color: bool(hc.wait_for(lambda: not hc.close(where(), color), 3))
        main = "HEADLESS-1"

        def remove_main():
            """Another screen is added and the main one removed: the added one is the main one."""
            nonlocal main
            added = ask("test_screen_add", width=hc.SIZE[0], height=hc.SIZE[1])["output"]
            ask("test_screen_remove", output=main)
            main = added

        def open_app(name):
            p = hc.Probe(target, cenv)
            probes.append(p)
            p(f"toplevel 200 150 3355aa app={name}")
            time.sleep(0.2)

        open_app("a")
        open_app("b")
        ask("test_motion", x=2, y=2)

        # The launcher.
        desk(f"layer {PANEL} overlay 200 120 cc2222 keyboard=exclusive")
        time.sleep(0.2)
        chord()
        say(on(middle, RED), f"the launcher opens: {middle()}")
        remove_main()
        say(on(middle, RED), f"the launcher is on the new main screen: {middle()}")
        chord()
        say(off(middle, RED), f"the launcher closes there and leaves nothing: {middle()}")
        chord()
        say(on(middle, RED), f"the launcher opens there next: {middle()}")
        chord()
        assert off(middle, RED)

        # The side column. (The screen's removal gives its edge back by itself.)
        desk(f"layer {COLUMN} top 300 0 2222cc anchor=tbl keyboard=exclusive")
        time.sleep(0.2)
        feed({"area": "in", "end": 300})
        say(on(side, BLUE), f"the column comes in: {side()}")
        remove_main()
        say(off(side, BLUE), f"the column's edge is given back with the screen: {side()}")
        feed({"area": "in", "end": 300})
        say(on(side, BLUE), f"the column comes in on the new main screen: {side()}")
        desk(f"layer-destroy {COLUMN}")
        say(off(side, BLUE), f"the column goes and leaves nothing: {side()}")

        # The row of apps.
        def chooses():
            key(META, "press")
            key(TAB)
            time.sleep(0.1)
            lines = [json.loads(l) for l in json.loads(desk("feed"))["lines"]]
            told = [l["switcher"] for l in lines if "switcher" in l][-1]
            feed({"switcher": "drawn", "n": told["n"]})
            return told

        desk(f"layer {ROW} overlay 400 200 00ff00 keyboard=none")
        told = chooses()
        say(on(middle, GREEN), f"the row of apps comes: {middle()}")
        remove_main()
        say(on(middle, GREEN), f"the row is on the new main screen: {middle()}")
        key(META, "release")
        chosen = told["apps"][told["at"]]["id"]
        front = lambda: next((w["app_id"] for w in ask("windows")["windows"] if w["focused"]), None)
        say(bool(hc.wait_for(lambda: front() == chosen, 3)), f"a release of the key still brings the chosen window: {front()}, {chosen} was chosen")
        say(off(middle, GREEN), f"the row closes there and leaves nothing: {middle()}")
        chooses()
        say(on(middle, GREEN), f"the row comes there next: {middle()}")
        key(META, "release")
        say(off(middle, GREEN), f"and goes: {middle()}")
    finally:
        for p in probes:
            p.close()
        hc.stop(comp, log)
        listener.close()
