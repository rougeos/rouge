"""An app's dialog from a second connection of its (T2968): VS Code shows its GTK dialogs so, with
another app id and no parent. It takes the keyboard as a window on the first connection does. Who is
one app is the sandbox's word or the kernel's, never the window's: another app's window stays behind,
and so does the app's own once the person has gone to another. Covered by a press on the app's window, it
comes back by the app's icon in the dock, and with another app over both the window it was made over
comes right beneath it; it opens on the screen of its app's window; and as it closes,
the window it came over takes the keys."""
import json
import os
import socket
import struct
import time

SECONDS = (18, 18)  # pixman and gles on a hosted runner, as the check prints them

APP, OTHER = "org.example.Code", "org.example.Film"
DOCK = "org.rouge.Shell.dock"
LIFE = 1.0


def wire_window(hc, wire, width, height, app_id, framed=False):
    """A window on a connection written by hand, and its three objects, the surface first: two such
    connections are of one process, this one. `framed`: under a bar of the compositor's."""
    comp, wm, shm = wire.bind("wl_compositor"), wire.bind("xdg_wm_base"), wire.bind("wl_shm")
    surface = wire.new_id()
    wire.send(comp, 0, struct.pack("<I", surface))
    shell = wire.new_id()
    wire.send(wm, 2, struct.pack("<II", shell, surface))
    top = wire.new_id()
    wire.send(shell, 1, struct.pack("<I", top))
    wire.send(top, 3, wire.string(app_id))
    if framed:
        manager, frame = wire.bind("zxdg_decoration_manager_v1"), wire.new_id()
        wire.send(manager, 1, struct.pack("<II", frame, top))
        wire.send(frame, 1, struct.pack("<I", 2))
    wire.send(surface, 6)
    assert hc.wait_for(lambda: wire.sync() and shell in wire.said, 5), ("no first size", wire.error)
    wire.send(shell, 4, wire.said[shell][:4])
    size = width * height * 4
    fd = os.memfd_create("own-dialog")
    os.ftruncate(fd, size)
    pool = wire.new_id()
    wire.send(shm, 0, struct.pack("<Ii", pool, size), (fd,))
    buffer = wire.new_id()
    wire.send(pool, 0, struct.pack("<IiiiiI", buffer, 0, width, height, width * 4, 1))
    wire.send(surface, 1, struct.pack("<Iii", buffer, 0, 0))
    wire.send(surface, 6)
    assert wire.sync(), wire.error
    os.close(fd)
    return surface, shell, top


def keyboard(wire):
    """The connection's keyboard: its events are kept in `wire.ops`."""
    seat, keys = wire.bind("wl_seat"), wire.new_id()
    wire.ops[keys] = []
    wire.send(seat, 1, struct.pack("<I", keys))
    assert wire.sync(), wire.error
    return keys


def close_window(wire, objects):
    surface, shell, top = objects
    for o in (top, shell, surface):
        wire.send(o, 0)
    assert wire.sync(), wire.error


def ask_forward(wire, surface):
    """Its app asks the window forward with a token that opens nothing: no serial is named."""
    manager = wire.bind("xdg_activation_v1")
    token = wire.new_id()
    wire.send(manager, 1, struct.pack("<I", token))
    wire.send(token, 3)
    assert wire.sync() and token in wire.said, ("no token", wire.error)
    wire.send(manager, 2, wire.said[token] + struct.pack("<I", surface))
    assert wire.sync(), wire.error


def step(hc, renderer, target, work):
    say = lambda ok, what: hc.check(ok, f"{renderer}: a dialog from an app's second connection: {what} (T2968)")
    rt = os.path.join(work, f"{renderer}-own-dialog")
    os.mkdir(rt, 0o700)
    name = "wayland-own-dialog"
    folder, sock = os.path.join(rt, "shell.d"), os.path.join(rt, "dock.sock")
    os.mkdir(folder)
    listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    listener.bind(sock)
    listener.listen(4)
    probe_path = os.path.abspath(os.path.join(target, "examples", "probe-client"))
    with open(os.path.join(folder, "dock.shell"), "w") as f:
        f.write(f"command = {probe_path} --connect {sock}\norder = 10\nfeed = yes\ndock = {DOCK}\n")
    comp, ctl, asked, log = hc.start(renderer, target, rt, name,
                                     {"ROUGE_COMPOSITOR_TEST_INPUT": "1", "ROUGE_COMPOSITOR_TEST_PRESS_MS": str(int(LIFE * 1000))},
                                     ("--shell-folders", folder))
    dock = hc.ShellProbe(listener)
    # With no token for a window as it opens: the dialogs of the report show none.
    plain = {k: v for k, v in asked.items() if k != "PROBE_CONTROL"}
    path = os.path.join(rt, name)
    probes, boxes, wires = [], [], []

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

    def box(app):
        b = hc.Sandbox(rt, f"box-{len(boxes)}", path, engine="org.flatpak", app=app, instance=str(len(boxes) + 1))
        boxes.append(b)
        return dict(plain, WAYLAND_DISPLAY=b.path)

    def wire(at=path):
        w = hc.Wire(at)
        wires.append(w)
        return w

    def opened(make):
        before = set(order())
        r = make()
        new = hc.wait_for(lambda: next((i for i in order() if i not in before), None), 5)
        assert new is not None, r
        return new

    def bring(number):
        """The person presses the app's icon in the dock, which names its window used last."""
        before = dock("pointer").split()[3]
        do("test_click", x=hc.SIZE[0] // 2, y=hc.SIZE[1] - 30)
        hc.wait_for(lambda: dock("pointer").split()[3] != before, 3)
        r = dock("feed-write " + (json.dumps({"bring": number}) + "\n").encode().hex())
        assert r == "wrote", r
        time.sleep(0.5)

    def is_left(what, front):
        before = order()
        bring(front)
        say(focused() == [front] and order() == before, f"the icon, {what}: nothing moves: keyboard {focused()}, order {order()}, was {before}")

    def takes_keys(what, on, keys, window):
        ok = hc.wait_for(lambda: focused() == [window], 3)
        on.sync()
        on.ops[keys].clear()
        do("test_key", code=30)
        got = hc.wait_for(lambda: on.sync() and 3 in on.ops[keys], 3)
        say(ok and got, f"{what}: the window it came over has the keyboard and takes a key: keyboard {focused()}, want {window}, its events {on.ops[keys]}")

    def click(i):
        """A press on window `i`, at a point that no window covers."""
        ws = windows()
        at = next(n for n, w in enumerate(ws) if w["id"] == i)
        w, over = ws[at], ws[at + 1:]
        inside = lambda o, x, y: o["x"] <= x < o["x"] + o["width"] and o["y"] <= y < o["y"] + o["height"]
        points = ((w["x"] + dx, w["y"] + dy) for dx in range(4, w["width"], 8) for dy in range(4, w["height"], 8))
        x, y = next(p for p in points if not any(inside(o, *p) for o in over))
        do("test_click", x=x, y=y)
        assert hc.wait_for(lambda: focused() == [i], 3), ("the press gave no keyboard", i, focused())
        # Longer than the press counts: only who has the keyboard decides from here.
        time.sleep(LIFE + 0.3)

    def is_in_front(what, d):
        ok = hc.wait_for(lambda: focused() == [d] and order()[-1] == d, 3)
        say(ok and not win(d)["attention"], f"{what}: in front with the keyboard: keyboard {focused()}, order {order()}, the dialog {d}, marked {win(d)['attention']}")

    def is_behind(what, d, front):
        w = win(d)
        ok = focused() == [front] and order()[-1] == front and w["attention"]
        say(ok, f"{what}: behind, marked: keyboard {focused()}, order {order()}, the dialog {d}, marked {w['attention']}; want {front} on top")

    def shown(on, width, height, app_id, framed=False):
        """A window on a new connection by hand: the connection, its objects, the window's number."""
        w, made = wire() if on is None else wire(on["WAYLAND_DISPLAY"]), []
        i = opened(lambda: made.append(wire_window(hc, w, width, height, app_id, framed)))
        return w, made[0], i

    def ends(*them):
        for it in them:
            it.close()
            (wires if it in wires else probes).remove(it)
        hc.wait_for(lambda: len(order()) == kept, 3)

    try:
        dock(f"layer {DOCK} top 400 60 222222 anchor=b exclusive=60 keyboard=none")
        film = client(box(OTHER))
        f = opened(lambda: film("toplevel 700 100 55aa33"))
        sandbox = box(APP)
        main, _, a = shown(sandbox, 500, 350, APP)
        kept = 2

        keys = keyboard(main)
        click(a)
        second, made, d = shown(sandbox, 260, 160, "code")
        is_in_front("one process in a sandbox, another app id and no parent", d)
        close_window(second, made)
        takes_keys("as it closes", main, keys, a)
        ends(second)

        click(a)
        second, made, d = shown(sandbox, 260, 160, "code")
        click(a)
        say(order()[-1] == a and focused() == [a], f"a press on the app's window covers it: keyboard {focused()}, order {order()}")
        bring(a)
        is_in_front("then the app's icon", d)
        is_left("again, with the dialog in front", d)
        close_window(second, made)
        takes_keys("closed after the icon brought it", main, keys, a)
        ends(second)

        extra = opened(lambda: wire_window(hc, main, 200, 120, APP))
        click(a)
        is_left("with two windows on one connection", a)
        kept = 1
        ends(main)
        kept = 2
        main, _, a = shown(sandbox, 500, 350, APP)

        # The icon's press on a question behind another app: the window it was made over comes right
        # beneath it, and no other window of anyone's.
        def covered_by_film():
            click(f)
            assert order()[-1] == f, order()

        def comes_with(what, chosen, under):
            ok = order()[-2:] == [under, chosen] and order()[-3] == f and focused() == [chosen]
            say(ok, f"{what}: keyboard {focused()}, order {order()}, want {[f, under, chosen]} on top")

        def comes_alone(what, chosen):
            ok = order()[-2:] == [f, chosen] and focused() == [chosen]
            say(ok, f"{what}: it comes alone: keyboard {focused()}, order {order()}, want {[f, chosen]} on top")

        keys = keyboard(main)
        click(a)
        second, made, d = shown(sandbox, 260, 160, "code")
        covered_by_film()
        bring(d)
        comes_with("with another app over both, the icon brings the window under it too", d, a)
        close_window(second, made)
        takes_keys("closed after it came with its window", main, keys, a)
        ends(second)

        # Of two windows of the app, the one used last: the person is at it as the question opens.
        click(a)
        e = opened(lambda: wire_window(hc, main, 200, 120, APP))
        click(e)
        click(a)
        second, made, d = shown(sandbox, 260, 160, "code")
        covered_by_film()
        bring(d)
        comes_with("of two windows on one connection, the one used last comes beneath, not the newest", d, a)
        say(order().index(e) < order().index(f), f"and the other stays where it was: order {order()}, it is {e}, the other app's {f}")
        close_window(second, made)
        takes_keys("closed, the window the person was at", main, keys, a)
        ends(second)
        kept = 1
        ends(main)
        kept = 2
        main, _, a = shown(sandbox, 500, 350, APP)
        keys = keyboard(main)

        # Command-Tab brings all the app's windows, the other connection's too.
        click(a)
        second, made, d = shown(sandbox, 260, 160, "code")
        covered_by_film()
        do("test_key", code=125, state="press")
        do("test_key", code=15)
        do("test_key", code=125, state="release")
        hc.wait_for(lambda: focused() == [d], 3)
        comes_with("Command-Tab brings both", d, a)
        covered_by_film()
        bring(a)
        comes_alone("the dock names the app's own window", a)
        ends(second)

        # Not to be told from a question, and meant so: an ordinary window of a second connection.
        click(a)
        second, _, b = shown(sandbox, 200, 120, APP)
        covered_by_film()
        bring(b)
        comes_with("an ordinary window of a second connection brings the one before it", b, a)
        ends(second)

        click(a)
        extra = opened(lambda: wire_window(hc, main, 200, 120, APP))
        covered_by_film()
        bring(extra)
        comes_alone("two windows on one connection", extra)
        kept = 1
        ends(main)
        kept = 2
        main, _, a = shown(sandbox, 500, 350, APP)

        click(a)
        copy = client(sandbox)
        c = opened(lambda: copy(f"toplevel 260 160 3355aa app={APP}"))
        covered_by_film()
        bring(c)
        comes_alone("a second copy's window", c)
        kept = 1
        ends(copy, main)
        kept = 2

        main, _, a = shown(sandbox, 500, 350, APP, framed=True)
        second, _, d = shown(sandbox, 260, 160, "code")
        click(a)
        at = win(a)
        do("test_click", x=at["x"] + 36, y=at["y"] - 16)
        assert hc.wait_for(lambda: win(a)["minimized"], 3), ("not minimized", win(a))
        covered_by_film()
        bring(d)
        comes_alone("the app's window minimized", d)
        say(win(a)["minimized"], f"and it stays so: {win(a)['minimized']}")
        kept = 1
        ends(second, main)
        kept = 2
        main, _, a = shown(sandbox, 500, 350, APP)

        click(f)
        second, (surface, *_), d = shown(sandbox, 260, 160, "code")
        is_behind("after the person went to another app", d, f)
        click(a)
        ask_forward(second, surface)
        ok = hc.wait_for(lambda: focused() == [d] and order()[-1] == d, 3)
        say(ok, f"open and asked forward while the app has the keyboard: it comes: keyboard {focused()}, order {order()}, the dialog {d}")
        ends(second)

        click(a)
        other, _, d = shown(box(OTHER), 260, 160, APP)
        is_behind("another app's, whatever app id its window says", d, a)
        ends(other)

        click(a)
        copy = client(sandbox)
        d = opened(lambda: copy(f"toplevel 260 160 3355aa app={APP}"))
        is_behind("another process of the same app, a second copy", d, a)
        is_left("with a second copy's window behind", a)
        kept = 1
        ends(copy, main)

        kept = 2
        main, _, o = shown(None, 500, 350, APP)
        click(o)
        second, _, d = shown(None, 260, 160, "code")
        is_in_front("one process outside a sandbox", d)
        ends(second)
        click(o)
        two = client()
        d = opened(lambda: two("toplevel 260 160 3355aa app=code"))
        is_behind("outside a sandbox, from another process", d, o)

        kept = 1
        ends(two, main)

        # Two screens: the app's window is dragged to the second.
        do("test_screen_add", width=hc.SIZE[0], height=hc.SIZE[1])
        main, _, a = shown(None, 300, 200, APP, framed=True)
        at = win(a)
        do("test_drag", x=at["x"] + 100, y=at["y"] - 16, to_x=at["x"] + 100 + hc.SIZE[0], to_y=at["y"] - 16)
        # (A window is on the screen that shows most of it.)
        is_on_second = lambda i: win(i)["x"] + win(i)["width"] // 2 >= hc.SIZE[0]
        assert hc.wait_for(lambda: is_on_second(a), 3), ("the window did not go to the second screen", win(a))
        click(a)
        second, _, d = shown(None, 200, 120, "code")
        is_in_front("with the app's window on a second screen", d)
        say(is_on_second(d), f"and opens on that screen: at {win(d)['x']}, the app's window at {win(a)['x']}, the screen ends at {hc.SIZE[0]}")
    finally:
        for w in wires:
            w.close()
        for p in probes:
            p.close()
        for b in boxes:
            b.close()
        hc.stop(comp, log)
