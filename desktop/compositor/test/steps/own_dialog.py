"""An app's dialog from a second connection of its (T2968): VS Code shows its GTK dialogs so, with
another app id and no parent. It takes the keyboard as a window on the first connection does. Who is
one app is the sandbox's word or the kernel's, never the window's: another app's window stays behind,
and so does the app's own once the person has gone to another."""
import os
import struct
import time

SECONDS = (10, 10)  # pixman and gles on a hosted runner, as the check prints them

APP, OTHER = "org.example.Code", "org.example.Film"
LIFE = 1.0


def wire_window(hc, wire, width, height, app_id):
    """A window on a connection written by hand, and its surface: two such connections are of one
    process, this one."""
    comp, wm, shm = wire.bind("wl_compositor"), wire.bind("xdg_wm_base"), wire.bind("wl_shm")
    surface = wire.new_id()
    wire.send(comp, 0, struct.pack("<I", surface))
    shell = wire.new_id()
    wire.send(wm, 2, struct.pack("<II", shell, surface))
    top = wire.new_id()
    wire.send(shell, 1, struct.pack("<I", top))
    wire.send(top, 3, wire.string(app_id))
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
    return surface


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
    comp, ctl, asked, log = hc.start(renderer, target, rt, name,
                                     {"ROUGE_COMPOSITOR_TEST_INPUT": "1", "ROUGE_COMPOSITOR_TEST_PRESS_MS": str(int(LIFE * 1000))})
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

    def shown(on, width, height, color_or_id):
        """A window on a new connection by hand: the connection, its surface, the window's number."""
        w, made = wire() if on is None else wire(on["WAYLAND_DISPLAY"]), []
        i = opened(lambda: made.append(wire_window(hc, w, width, height, color_or_id)))
        return w, made[0], i

    def ends(*them):
        for it in them:
            it.close()
            (wires if it in wires else probes).remove(it)
        hc.wait_for(lambda: len(order()) == kept, 3)

    try:
        film = client(box(OTHER))
        f = opened(lambda: film("toplevel 700 100 55aa33"))
        sandbox = box(APP)
        main, _, a = shown(sandbox, 500, 350, APP)
        kept = 2

        click(a)
        second, _, d = shown(sandbox, 260, 160, "code")
        is_in_front("one process in a sandbox, another app id and no parent", d)
        ends(second)

        click(f)
        second, surface, d = shown(sandbox, 260, 160, "code")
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
    finally:
        for w in wires:
            w.close()
        for p in probes:
            p.close()
        for b in boxes:
            b.close()
        hc.stop(comp, log)
