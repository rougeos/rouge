""""Start Again" for an app that was linked to an environment (T2969): the desktop's program has the
app's windows closed and starts it, both for the one press, so the app comes back in front with the
keyboard. Not after a press elsewhere in between; and any other order to quit uses its press."""
import json
import os
import socket
import time

SECONDS = (7, 7)  # pixman and gles on a hosted runner, as the check prints them

APP = "org.example.Code"
PIECE = "org.rouge.Shell.dock"
LIFE = 3.0


def step(hc, renderer, target, work):
    say = lambda ok, what: hc.check(ok, f"{renderer}: an app closed to be started again: {what} (T2969)")
    rt = os.path.join(work, f"{renderer}-start-again")
    os.mkdir(rt, 0o700)
    name = "wayland-start-again"
    folder, sock = os.path.join(rt, "shell.d"), os.path.join(rt, "piece.sock")
    os.mkdir(folder)
    listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    listener.bind(sock)
    listener.listen(4)
    probe_path = os.path.abspath(os.path.join(target, "examples", "probe-client"))
    with open(os.path.join(folder, "piece.shell"), "w") as f:
        f.write(f"command = {probe_path} --connect {sock}\norder = 10\nfeed = yes\napps = yes\n")
    comp, ctl, asked, log = hc.start(renderer, target, rt, name,
                                     {"ROUGE_COMPOSITOR_TEST_INPUT": "1", "ROUGE_COMPOSITOR_TEST_PRESS_MS": str(int(LIFE * 1000))},
                                     ("--shell-folders", folder))
    plain = {k: v for k, v in asked.items() if k != "PROBE_CONTROL"}
    probes, boxes = [], []
    piece = hc.ShellProbe(listener)

    def do(cmd, **args):
        r = hc.ask(ctl, dict(args, cmd=cmd))
        assert r.get("ok"), (cmd, args, r)
        return r

    def windows():
        return [w for w in do("windows")["windows"] if w["mapped"]]

    def order():
        return [w["id"] for w in windows()]

    def win(i):
        return next(w for w in windows() if w["id"] == i)

    def focused():
        return [w["id"] for w in windows() if w["focused"]]

    def client(env=plain):
        p = hc.Probe(target, env)
        probes.append(p)
        return p

    def sandboxed():
        """A new start of the app: a new sandbox and a new program."""
        b = hc.Sandbox(rt, f"box-{len(boxes)}", os.path.join(rt, name), engine="org.flatpak", app=APP, instance=str(len(boxes) + 1))
        boxes.append(b)
        return client(dict(plain, WAYLAND_DISPLAY=b.path))

    def opened(p, words):
        before = set(order())
        r = p(words)
        new = hc.wait_for(lambda: next((i for i in order() if i not in before), None), 5)
        assert new is not None, (words, r)
        return new

    def press_piece():
        before = piece("pointer").split()[3]
        do("test_click", x=hc.SIZE[0] // 2, y=hc.SIZE[1] - 30)
        assert hc.wait_for(lambda: piece("pointer").split()[3] != before, 3), "the press did not reach the piece"

    def click(i):
        """A press on window `i`, at a point that no window covers."""
        ws = windows()
        at = next(n for n, w in enumerate(ws) if w["id"] == i)
        w, over = ws[at], ws[at + 1:]
        inside = lambda o, x, y: o["x"] <= x < o["x"] + o["width"] and o["y"] <= y < o["y"] + o["height"]
        points = ((w["x"] + dx, w["y"] + dy) for dx in range(4, w["width"], 8) for dy in range(4, w["height"], 8))
        x, y = next(p for p in points if not any(inside(o, *p) for o in over))
        do("test_click", x=x, y=y)
        assert hc.wait_for(lambda: focused() == [i], 3), ("the press gave no keyboard", i, focused(), windows())

    def round_of(what, is_front, by="link", shows=True, between=None, late=None, wait=0):
        """The app open and used, the press on the piece, the order, the app's end, the start, its window."""
        app = sandboxed()
        a = opened(app, "toplevel 300 300 aa3355")
        click(a)
        press_piece()
        r = piece("feed-write " + (json.dumps({"apps": "quit", "by": by, "ids": [APP]}) + "\n").encode().hex())
        assert r == "wrote", r
        asked_to_close = hc.wait_for(lambda: app("pings").split()[-1] == "1", 5)
        say(asked_to_close, f"{what}: its window is asked to close: {app('pings')}")
        app.close()
        probes.remove(app)
        assert hc.wait_for(lambda: a not in order() and focused() == [files_window], 5), ("the app did not go", order(), focused())
        if between:
            between()
        token = piece(f"token last {APP}")
        assert token.startswith("token "), token
        if late:
            late()
        new = sandboxed()
        time.sleep(wait)
        b = opened(new, "toplevel 300 200 aa3355")
        if shows:
            new(f"activate {token.split()[1]}")
        if is_front:
            ok = hc.wait_for(lambda: focused() == [b] and order()[-1] == b, 3)
            say(ok and not win(b)["attention"], f"{what}: its new window is in front with the keyboard: keyboard {focused()}, order {order()}, the new one {b}, marked {win(b)['attention']}")
        else:
            time.sleep(0.5)
            w = win(b)
            say(focused() == [files_window] and order()[-1] == files_window and w["attention"],
                f"{what}: its new window is behind, marked: keyboard {focused()}, order {order()}, the new one {b}, marked {w['attention']}")
        new.close()
        probes.remove(new)
        hc.wait_for(lambda: b not in order(), 3)

    try:
        piece(f"layer {PIECE} top 400 60 222222 anchor=b exclusive=60 keyboard=none")
        files = client()
        files_window = opened(files, "toplevel 700 100 55aa33")
        press_files = lambda: click(files_window)

        round_of("the app shows the start's token", True)
        round_of("the app reads no token", True, shows=False)
        round_of("a slow start, longer than a press counts", True, wait=LIFE + 0.5)
        round_of("a press elsewhere before the start", False, between=press_files)
        round_of("a press elsewhere while it starts", False, late=press_files)
        round_of("closed by the dock's Quit, which uses its press", False, by="dock")
    finally:
        for p in probes:
            p.close()
        for b in boxes:
            b.close()
        hc.stop(comp, log)
