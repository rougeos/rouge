"""Two pieces of the shell that keep room at one edge lie there in the order of their files (T2474, kept_room.rs)."""
import os
import socket
import time

SECONDS = (12, 14)  # pixman and gles on a hosted runner, as the check prints them

DOCK, STRIP, SIDE = "org.rouge.Shell.dock", "dev-strip", "side"
# The dock's surface is taller than the room it keeps: over that lies the label of an icon.
WIDTH, HEIGHT, ROOM = 400, 60, 40
THICK = 33
BLUE, ORANGE = (0x22, 0x66, 0xAA), (0xAA, 0x66, 0x22)


def step(hc, renderer, target, work):
    say = lambda ok, what: hc.check(ok, f"{renderer}: edge_places: {what} (T2474)")
    rt = os.path.join(work, f"{renderer}-edge-places")
    folder = os.path.join(rt, "shell.d")
    os.makedirs(folder, 0o700)
    probe = os.path.abspath(os.path.join(target, "examples", "probe-client"))
    listeners = {}
    for name, keys in (("dock", f"order = 20\nfeed = yes\ndock = {DOCK}\n"), ("side", "order = 50\n"), ("strip", "order = 90\n")):
        path = os.path.join(rt, name + ".sock")
        listeners[name] = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
        listeners[name].bind(path)
        listeners[name].listen(4)
        with open(os.path.join(folder, name + ".shell"), "w") as f:
            f.write(f"command = {probe} --connect {path}\n{keys}")
    comp, ctl, cenv, log = hc.start(renderer, target, rt, f"wayland-edge-places-{renderer}", {"ROUGE_COMPOSITOR_TEST_INPUT": "1"}, ("--shell-folders", folder))
    W, H = hc.SIZE
    MID = W // 2
    COLUMN = MID - 150  # of the screen, where both are and the pointer never is
    # Where each is to be, from the first row to the one after its last.
    RIGHT = {"dock": (H - THICK - HEIGHT, H - THICK), "strip": (H - THICK, H)}
    pieces, probes = {}, []

    def ask(**req):
        return hc.told_to(ctl, req)

    def places(output=None):
        """Which rows of that column show each."""
        rows = hc.png_rgba(ask(cmd="picture", **({"output": output} if output else {}))["png"])[2]
        got = {}
        for name, color in (("dock", BLUE), ("strip", ORANGE)):
            at = [y for y in range(H) if hc.close(hc.pixel(rows, COLUMN, y), color)]
            got[name] = (at[0], at[-1] + 1) if at and at[-1] - at[0] + 1 == len(at) else at and "in parts"
        return got

    def settled(what, output=None):
        hc.wait_for(lambda: places(output) == RIGHT, 2)
        got = places(output)
        say(got == RIGHT, f"{what}: the dock is whole, and the strip at the edge under it: {got}")

    def dock(room=ROOM, more=""):
        return pieces["dock"](f"layer {DOCK} top {WIDTH} {HEIGHT} 2266aa anchor=b exclusive={room} keyboard=none {more}".strip())

    def strip(more=""):
        return pieces["strip"](f"layer {STRIP} top 0 {THICK} aa6622 anchor=blr exclusive={THICK} keyboard=none {more}".strip())

    def told():
        return int(pieces["side"]("layers-told").split()[1])

    def areas():
        """How often the windows' area was another."""
        with open(log.name) as f:
            return f.read().count("the usable area is now")

    def app(name, *words):
        p = hc.Probe(target, cenv)
        probes.append(p)
        for word in (f"toplevel 260 160 885588 app={name}", *words, "frame 500"):
            p(word)

    def windows():
        return {w["app_id"]: (w["x"], w["y"], w["width"], w["height"]) for w in ask(cmd="windows")["windows"]}

    def again(name):
        """That piece's program ends, and the next one is there."""
        pieces[name].close()
        pieces[name] = hc.ShellProbe(listeners[name])

    try:
        for name in listeners:
            pieces[name] = hc.ShellProbe(listeners[name])
        # The dock first, then what lies along another edge down to the room that is kept, then the strip.
        dock()
        pieces["side"](f"layer {SIDE} top 40 0 228844 anchor=tbr exclusive=0 keyboard=none")
        told()
        n = areas()
        strip()
        sizes, room = told(), areas() - n
        settled("the dock came first")
        tall = pieces["side"]("layer-size")
        say((sizes, room, tall) == (1, 1, f"size 40 {H - THICK - ROOM}"), f"what lies beside them is told of its size once, and the windows' area is another once: {sizes}, {room}, {tall}")

        # Each program ends and starts again, with windows there.
        app("zoomed", "maximize")
        app("plain")
        left = H - THICK - ROOM
        hc.wait_for(lambda: windows().get("zoomed", ())[1:] == (0, W, left), 3)
        before, n = windows(), areas()
        again("strip")
        strip()
        settled("the strip's program ended and started again")
        again("dock")
        dock()
        settled("the dock's did")
        say(before["zoomed"][1:] == (0, W, left) and (windows(), areas()) == (before, n), f"no window has moved for it, and their area was no other in between: {before}, {windows()}, {areas() - n}")

        # A surface that is made anew by the same program.
        pieces["strip"](f"layer-destroy {STRIP}")
        strip()
        settled("the strip was made anew")
        pieces["dock"](f"layer-destroy {DOCK}")
        dock()
        settled("the dock was")

        # A dock that hides has its place too: it goes over the strip on its way out, whoever came last.
        pieces["dock"](f"layer-zone {DOCK} 0")
        pieces["strip"](f"layer-destroy {STRIP}")
        strip()
        over, end = False, time.monotonic() + 15
        while not over and time.monotonic() < end:
            for y in (H - 1, 100):
                ask(cmd="test_motion", x=MID, y=y)
                until = time.monotonic() + 1
                while not over and time.monotonic() < until:
                    rows = hc.png_rgba(ask(cmd="picture", rect=[COLUMN, H - THICK, 1, THICK])["png"])[2]
                    over = any(hc.close(hc.pixel(rows, 0, y), BLUE) for y in range(THICK))
        say(over, f"a dock that hides is drawn over the strip on its way, and not under it: {over}")
        pieces["dock"](f"layer-zone {DOCK} {ROOM}")
        settled("the dock keeps its room again")

        # The screen that the strip is on goes: it comes to the next one, where the dock is already.
        second = ask(cmd="test_screen_add", width=W, height=H)["output"]
        pieces["dock"](f"layer-destroy {DOCK}")
        dock(more="screen=1")
        ask(cmd="test_screen_remove", output="HEADLESS-1")
        settled("the strip came from a screen that has gone", second)
    finally:
        for x in probes:
            x.close()
        for s in pieces.values():
            s.close()
        hc.stop(comp, log)
        for l in listeners.values():
            l.close()
