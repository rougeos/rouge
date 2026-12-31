"""The row of apps that goes with Command-Tab (T2208, switcher_row.rs), with a test client as the piece that
draws it: what it is told, when it is seen, the pointer, and the order a window sent behind keeps."""
import json
import os
import socket
import time

SECONDS = (8, 8)

ESC, TAB, GRAVE, META = 1, 15, 41, 125
NS = "org.rouge.Shell.switcher"
GREEN = (0, 255, 0)
# How long the key is held here before the row may be seen (150 ms in a session): long enough that what
# is said of it at once is surely said before, and a wait that is surely after.
AFTER_MS, PAST = 600, 0.7


def step(hc, renderer, target, work):
    say = lambda ok, what: hc.check(ok, f"{renderer}: switcher, row: {what}")
    rt = os.path.join(work, f"{renderer}-switcher-row")
    os.mkdir(rt, 0o700)
    sock = os.path.join(rt, "row.sock")
    listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    listener.bind(sock)
    listener.listen(1)
    probe = os.path.abspath(os.path.join(target, "examples", "probe-client"))
    piece = f"command = {probe} --connect {sock}\nfeed = yes\nswitcher = {NS}\n"
    with hc.lock_with(renderer, target, rt, "wayland-switcher-row", "right", {"ROUGE_COMPOSITOR_TEST_INPUT": "1", "ROUGE_COMPOSITOR_TEST_SWITCHER_MS": str(AFTER_MS)}, pieces={"row": piece}) as c:
        row = hc.ShellProbe(listener)
        apps = []
        try:
            key = lambda code, state=None: hc.ask(c.ctl, dict({"cmd": "test_key", "code": code}, **({"state": state} if state else {})))
            windows = lambda: hc.ask(c.ctl, {"cmd": "windows"})["windows"]
            on = lambda: next((w["app_id"] for w in windows() if w["focused"]), None)
            report = lambda: hc.ask(c.ctl, {"cmd": "switcher"})["switcher"]
            shown = lambda: report()["shown"]

            def told():
                time.sleep(0.05)
                lines = [json.loads(l) for l in json.loads(row("feed"))["lines"]]
                return [l["switcher"] for l in lines if "switcher" in l][-1]

            def says(**line):
                row("feed-write " + (json.dumps(line, separators=(",", ":")) + "\n").encode().hex())
                time.sleep(0.05)

            def made(w=400, h=200):
                # It asks for the keyboard, and must not have it.
                return row(f"layer {NS} overlay {w} {h} 00ff00 keyboard=exclusive")

            def buttons():
                return [p("pointer").split()[3] for p in (a, b)]

            def gone():
                row(f"layer-destroy {NS}")
                time.sleep(0.05)

            def open_app(name, env=None):
                p = hc.Probe(target, env or c.cenv)
                apps.append(p)
                p(f"toplevel 300 200 3355aa app={name}")
                time.sleep(0.2)
                return p

            def middle():
                _, _, rows = hc.png_rgba(hc.ask(c.ctl, {"cmd": "picture"})["png"])
                # (Off the middle: the pointer lies there.)
                return hc.pixel(rows, hc.SIZE[0] // 2 - 100, hc.SIZE[1] // 2 - 50)

            def click(x, y):
                for state in ("press", "release"):
                    hc.ask(c.ctl, {"cmd": "test_button", "x": x, "y": y, "state": state})
                time.sleep(0.1)

            centre = (hc.SIZE[0] // 2, hc.SIZE[1] // 2)
            a, b = open_app("a"), open_app("b")
            say(told() is None, f"with nothing chosen it is told of nothing: {told()}")

            key(META, "press")
            key(TAB)
            first = told()
            ids = [x["id"] for x in first["apps"]]
            say(ids[:2] == ["b", "a"] and first["at"] == 1 and first["apps"][0] == {"id": "b", "stuck": False, "asks": False}, f"it is told the apps in order and the place: {first}")
            made()
            off = row("output-told")
            time.sleep(PAST)
            say(not shown(), f"held, with a surface and nothing said drawn: not seen: {report()}")
            says(switcher="drawn", n=first["n"])
            time.sleep(0.1)
            say(shown() and middle() == GREEN, f"said drawn: seen, in the middle: {shown()}, {middle()}")
            seen = row("output-told")
            say(on() is None and row("kfocus") == "kfocus none", f"nobody has the keyboard under it: {on()}, the row's {row('kfocus')}")
            says(switcher="choose", n=first["n"], at=0)
            say(shown(), "a choice with no press on it is not taken")
            key(TAB)
            second = told()
            say(second["n"] > first["n"] and second["at"] != first["at"], f"a step is a new number: {first['n']}, {second['n']}, at {second['at']}")
            key(META, "release")
            time.sleep(0.1)
            say(told() is None and not shown() and middle() != GREEN, f"let go: told of nothing, and gone: {told()}, {report()}")
            row(f"layer-commit {NS} damage")
            r = off, seen, row("output-told")
            say(r == ("enter 1 leave 1", "enter 2 leave 1", "enter 2 leave 2"), f"it is told that it is on the screen while it is seen, and not before or after: {r} (T2524)")
            gone()

            # A tap, with a surface that is quick.
            before = report()["shows"]
            key(META, "press")
            key(TAB)
            made()
            says(switcher="drawn", n=told()["n"])
            key(META, "release")
            time.sleep(PAST)
            say(report()["shows"] == before, f"a tap shows nothing: {report()['shows'] - before}")
            gone()

            # What it drew of an older state is nothing.
            key(META, "press")
            key(TAB)
            older = told()["n"]
            key(TAB)
            made()
            says(switcher="drawn", n=older)
            time.sleep(PAST)
            say(not shown(), f"a picture of an older state is not shown: {report()}")
            says(switcher="drawn", n=told()["n"])
            time.sleep(0.1)
            say(shown(), "and the newest is")
            key(ESC)
            key(META, "release")
            gone()

            # The pointer: a press on it, then the choice.
            here = on()
            key(META, "press")
            key(TAB)
            made()
            older = told()["n"]
            key(TAB)
            now = told()
            says(switcher="drawn", n=now["n"])
            time.sleep(PAST)
            click(*centre)
            say(shown() and on() is None, f"a press on it ends nothing: {report()}")
            says(switcher="choose", n=older, at=0)
            say(shown(), f"a choice made on an older state is not taken: {report()}")
            says(switcher="choose", n=now["n"], at=2)
            time.sleep(0.1)
            say(on() == now["apps"][2]["id"] and not shown(), f"and the app it names is chosen: {on()} of {[x['id'] for x in now['apps']]}")
            key(META, "release")
            gone()

            # Beside it: a row small enough that a window shows around it.
            def corner():
                w = next(w for w in windows() if w["focused"])
                return w["app_id"], w["x"] + 5, w["y"] + 5

            here, x, y = corner()
            key(META, "press")
            key(TAB)
            made(100, 60)
            says(switcher="drawn", n=told()["n"])
            time.sleep(PAST)
            heard = buttons()
            click(x, y)
            say(not shown() and on() == here and buttons() == heard, f"a press beside it ends the choice and does nothing else: {on()}, {here}, {heard}, {buttons()}")
            key(META, "release")
            gone()

            # And before it is seen a press is the app's, as without it.
            here, x, y = corner()
            key(META, "press")
            key(TAB)
            heard = buttons()
            click(x, y)
            say(told() is None and on() == here and buttons() != heard, f"a press before it is seen ends the choice and reaches the app: {on()}, {heard}, {buttons()}")
            key(META, "release")

            # An app with a window left that was sent behind comes before one never used.
            many = open_app("many")
            many("extra 1 200 150 55aa33 app=many")
            time.sleep(0.2)
            open_app("never", {k: v for k, v in c.cenv.items() if k != "PROBE_CONTROL"})
            key(META, "press")
            key(GRAVE)
            key(META, "release")
            time.sleep(0.1)
            # The keyboard to another app, and then the window that stays of this one is the one sent behind.
            key(META, "press")
            key(TAB)
            key(META, "release")
            time.sleep(0.1)
            many("unmap")
            time.sleep(0.2)
            key(META, "press")
            key(TAB)
            ids = [x["id"] for x in told()["apps"]]
            say("many" in ids and "never" in ids and ids.index("many") < ids.index("never"), f"a window sent behind still counts as used: {ids}")
            key(ESC)
            key(META, "release")
        finally:
            for p in apps:
                p.close()
            row.s.close()
