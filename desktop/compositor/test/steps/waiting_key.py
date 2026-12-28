"""T2431: the key that goes to what waits, Control-Command-N (waiting_key.rs). It gives the keyboard to the
system's question, else to the notifications' banners, and says on the piece's feed where it went; again, it
gives the keyboard back, and so does Escape on a banner; from the column it goes to what waits, and the column
goes away. No client is sent the key."""
import json
import os
import socket
import time

SECONDS = (12, 14)

CTRL, LOGO, SHIFT, N, ESC, A = 29, 125, 42, 49, 1, 30


def step(hc, renderer, target, work):
    rt = os.path.join(work, f"{renderer}-waiting-key")
    folder = os.path.join(rt, "shell.d")
    os.mkdir(rt, 0o700)
    os.mkdir(folder)
    probe = os.path.abspath(os.path.join(target, "examples", "probe-client"))
    path = os.path.join(rt, "desk.sock")
    listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    listener.bind(path)
    listener.listen(4)
    with open(os.path.join(folder, "desk.shell"), "w") as f:
        f.write(f"command = {probe} --connect {path}\nfeed = yes\nquestions = question\nbanners = banners\narea = column\n")
    comp, ctl, cenv, log = hc.start(renderer, target, rt, "waiting-key", {"ROUGE_COMPOSITOR_TEST_INPUT": "1"}, ("--shell-folders", folder))
    probes = []

    def say(**line):
        return desk("feed-write " + (json.dumps(line, separators=(",", ":")) + "\n").encode().hex())

    def lines():
        r = desk("feed")
        return [json.loads(x) for x in json.loads(r)["lines"]] if r.startswith("{") else []

    def went():
        return [s["waiting"] for s in lines() if "waiting" in s]

    def up():
        return next((s["question"].get("up") for s in reversed(lines()) if "question" in s), None)

    def key(code, state=None):
        hc.ask(ctl, {"cmd": "test_key", "code": code, **({"state": state} if state else {})})

    def chord(*more):
        for code in (CTRL, LOGO, *more):
            key(code, "press")
        key(N)
        for code in (*reversed(more), LOGO, CTRL):
            key(code, "release")

    def focused():
        return [w["id"] for w in hc.ask(ctl, {"cmd": "windows"})["windows"] if w["focused"]]

    def count(p):
        return int(p("keys").split()[1])

    def typed():
        """Who has a letter that is typed now."""
        before = count(desk), count(window)
        key(A)
        hc.wait_for(lambda: (count(desk), count(window)) != before, 2)
        return {(1, 0): "piece", (0, 1): "window"}.get((count(desk) - before[0], count(window) - before[1]))

    def pressed(does=chord):
        """What the piece was told as the key went, and who has the keyboard then."""
        told = len(went())
        does()
        hc.wait_for(lambda: len(went()) > told, 1)
        return went()[told:], typed()

    def question(number, stands=0.6):
        say(question="up", number=number, app="org.example.Mail")
        hc.wait_for(lambda: up() == number, 5)
        desk("layer question overlay 200 100 993366 keyboard=ondemand")
        time.sleep(stands)

    def over(number):
        say(question="down", number=number)
        desk("layer-destroy question")
        hc.wait_for(lambda: up() is None, 5)

    def banner():
        desk("layer banners overlay 200 80 336699 anchor=tr keyboard=none")

    def check(ok, what):
        hc.check(ok, f"{renderer}: {what} (T2431)")

    try:
        desk = hc.ShellProbe(listener)
        window = hc.Probe(target, cenv)
        probes.append(window)
        window("toplevel 300 200 33aa55")
        mine = focused()

        got = pressed()
        check(mine and got == (["nothing"], "window") and focused() == mine, f"with nothing there the piece hears so, and the window keeps the keyboard: {got} {focused()}")

        banner()
        before = count(window)
        chord()
        # Control and Command going down, and the banners' surface has the rest.
        sent = count(window) - before
        there = typed()
        # Another surface that comes takes it from them no more than time does.
        desk("layer other bottom 50 50 111111 keyboard=none")
        time.sleep(0.6)
        still = typed()
        back = pressed()
        check(went()[-1:] == ["banner"] and there == still == "piece" and back == ([], "window"), f"to the banners, where it stays, and back: {went()} {there} {still} {back}")
        check(sent == 2, f"the window is not sent the key: {sent} keys")
        chord()
        there = typed()
        key(ESC)
        check((there, typed()) == ("piece", "window"), f"Escape gives it back from the banners: {there} {typed()}")

        chord()
        there = typed()
        desk("layer-destroy banners")
        hc.wait_for(lambda: focused() == mine, 5)
        check(there == "piece" and focused() == mine and typed() == "window", f"the banners gone, the window has it: {there} {focused()}")

        banner()
        question("1")
        got, again = pressed(), pressed()
        check(got == (["question"], "piece") and again == ([], "window"), f"a question goes before a banner, and the key again gives back: {got} {again}")
        chord()
        there = typed()
        key(ESC)
        check((there, typed()) == ("piece", "piece"), f"Escape on a question is the question's: {there}")
        over("1")
        hc.wait_for(lambda: focused() == mine, 5)
        check(typed() == "window", f"the question gone, the window has the keyboard: {focused()}")

        # One that came as the key was pressed.
        question("2", stands=0)
        at_once = pressed()
        time.sleep(0.6)
        later = pressed()
        check(at_once == (["banner"], "piece") and later == (["question"], "piece"), f"a question of the last half second leaves the key to the banner, and has it later: {at_once} {later}")
        over("2")
        desk("layer-destroy banners")
        hc.wait_for(lambda: focused() == mine, 5)
        question("3", stands=0)
        alone = pressed()
        check(alone == (["question"], "piece"), f"with no banner it goes to the question at once: {alone}")
        over("3")
        hc.wait_for(lambda: focused() == mine, 5)

        # The column beside the desktop, which holds the keyboard for itself.
        def column():
            say(area="in", end=300)
            hc.wait_for(lambda: focused() == [], 5)
            return typed()

        def edge():
            return next((s["area"]["end"] for s in reversed(lines()) if "area" in s), None)

        desk("layer column top 300 400 555555 anchor=tbr keyboard=exclusive")
        inside, back = column(), pressed()
        check(inside == "piece" and back == ([], "window") and edge() == 0, f"from the column, with nothing else there, the keyboard goes back and the column away: {inside} {back} {edge()}")
        banner()
        inside, on = column(), pressed()
        back = pressed()
        check(inside == "piece" and on == (["banner"], "piece") and edge() == 0 and back == ([], "window"), f"from the column to a banner, the column goes away: {inside} {on} {edge()} {back}")

        shifted = pressed(lambda: chord(SHIFT))
        check(shifted == ([], "window"), f"with Shift held it is another key: {shifted}")
        desk("layer panel overlay 100 100 222222 keyboard=exclusive")
        hc.wait_for(lambda: focused() == [], 5)
        told, before = len(went()), count(desk)
        chord()
        check(len(went()) == told and count(desk) - before == 3, f"a surface that holds the keyboard is sent the key: {went()[told:]} {count(desk) - before} keys")
        desk("layer-destroy panel")
        hc.wait_for(lambda: focused() == mine, 5)
        window("fullscreen on")
        time.sleep(0.5)
        told, before = len(went()), count(window)
        chord()
        check(len(went()) == told and count(window) - before == 3, f"over a full screen window it is the app's: {went()[told:]} {count(window) - before} keys")
        window("fullscreen off")
        time.sleep(0.5)
        told = len(went())
        hc.ask(ctl, {"cmd": "lock"})
        chord()
        hc.ask(ctl, {"cmd": "unlock"})
        hc.wait_for(lambda: focused() == mine, 5)
        check(len(went()) == told and focused() == mine, f"locked, it does nothing: {went()[told:]} {focused()}")
    finally:
        for p in probes:
            p.close()
        hc.stop(comp, log)
        listener.close()
