"""A window that opens buries no title bar (T2589; uncovered.rs). Home is small, and a larger window comes to its
corner: a new one, or one that takes the place of the window closed last. There is a menu bar and a dock. A bar
that is to be free is pressed, and its window has the keyboard then."""
import json
import os
import socket
import time

SECONDS = (8, 0)

DOCK, MENU_BAR = "org.rouge.Shell.dock", "org.rouge.Shell.bar"
FILES = "org.example.Files"
SMALL, LARGE = (680, 360), (980, 600)
BAR, REACH, STEP = 32, 32, 32
CTRL, META = 29, 125


def step(hc, renderer, target, work):
    # (Where windows go is the same with either.)
    if renderer == "gles":
        return
    rt = os.path.join(work, f"{renderer}-covered")
    folder, kept, entries = (os.path.join(rt, n) for n in ("shell.d", "state", "entries"))
    for d in (rt, folder, kept, entries):
        os.makedirs(d, 0o700)
    open(os.path.join(entries, FILES + ".desktop"), "w").close()
    probe, listeners = os.path.abspath(os.path.join(target, "examples", "probe-client")), {}
    for name, more in (("dock", f"dock = {DOCK}\n"), ("bar", "")):
        path = os.path.join(rt, name + ".sock")
        listeners[name] = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
        listeners[name].bind(path)
        listeners[name].listen(4)
        with open(os.path.join(folder, name + ".shell"), "w") as f:
            f.write(f"command = {probe} --connect {path}\nfeed = yes\n{more}")
    say = lambda ok, what: hc.check(bool(ok), f"{renderer}: covered: {what} (T2589)")
    now, apps, pieces, n = {}, [], {}, [0]

    def ask(cmd, **more):
        return hc.told_to(now["ctl"], {"cmd": cmd, **more})

    def screens():
        return ask("scale")["outputs"]

    # A session, so that what was open comes back at the next start as at a sign-in.
    note = socket.socket(socket.AF_UNIX, socket.SOCK_DGRAM)
    note.bind(os.path.join(rt, "notify"))
    tools = os.path.join(rt, "bin")
    os.mkdir(tools)
    with open(os.path.join(tools, "systemctl"), "w") as f:
        f.write("#!/bin/sh\nexit 0\n")
    os.chmod(os.path.join(tools, "systemctl"), 0o755)

    def begin():
        n[0] += 1
        env = {"ROUGE_COMPOSITOR_TEST_INPUT": "1", "ROUGE_COMPOSITOR_TEST_PLACES_MS": "100", "STATE_DIRECTORY": kept,
               "NOTIFY_SOCKET": note.getsockname(), "PATH": tools + ":" + os.environ.get("PATH", "")}
        now["comp"], now["ctl"], now["env"], now["log"] = hc.start(renderer, target, rt, f"wayland-covered-{n[0]}", env, ("--shell-folders", folder))
        for name in listeners:
            pieces[name] = hc.ShellProbe(listeners[name])
        pieces["bar"](f"layer {MENU_BAR} top 0 28 222222 anchor=tlr exclusive=28 keyboard=none")
        pieces["dock"](f"layer {DOCK} top 400 50 222222 anchor=b exclusive=50 keyboard=none")
        size(2560, 1440)

    def dock(room):
        pieces["dock"](f"layer-zone {DOCK} {room}")

    def end():
        hc.stop(now["comp"], now["log"])
        for p in apps + list(pieces.values()):
            p.close()
        apps.clear()
        pieces.clear()
        now.clear()

    def size(w, h, scale=1):
        name = screens()[0]["name"]
        ask("test_screen_set", output=name, width=w * scale, height=h * scale)
        ask("set_scale", output=name, scale=scale, nudge=True)
        usable = lambda: screens()[0]["usable"][2] == w
        assert hc.wait_for(usable, 5), f"the screen is not {w} points wide: {screens()}"

    def windows():
        """From the back to the front."""
        return [w for w in ask("windows")["windows"] if w["mapped"]]

    def at(title):
        return next(((w["x"], w["y"]) for w in windows() if w["title"] == title), None)

    def new(title, wh):
        """A window of a new app, which draws its own title bar, as Files does."""
        p = hc.Probe(target, now["env"])
        apps.append(p)
        p(f"toplevel {wh[0]} {wh[1]} 3355aa app=org.example.{title}")
        p(f"title {title}")
        return p

    def close(p):
        apps.remove(p)
        had = len(windows())
        p.close()
        assert hc.wait_for(lambda: len(windows()) < had, 5), "a window that closed is still there"

    def move(title, to):
        """The person puts a window's top left corner there, with the keys that move it, taken at its middle."""
        w = next(w for w in windows() if w["title"] == title)
        x, y = w["x"] + w["width"] / 2, w["y"] + w["height"] / 2
        for c in (CTRL, META):
            ask("test_key", code=c, state="press")
        ask("test_drag", x=x, y=y, to_x=x + to[0] - w["x"], to_y=y + to[1] - w["y"])
        for c in (META, CTRL):
            ask("test_key", code=c, state="release")
        assert hc.wait_for(lambda: at(title) == tuple(to), 3), f"{title} was not moved to {to}: {at(title)}"

    def free(title):
        """A point of a part of its title bar that nothing lies on, as large as is asked; None: there is none."""
        ws = windows()
        i = next(i for i, w in enumerate(ws) if w["title"] == title)
        w, usable = ws[i], [s["usable"] for s in screens()]
        over = [(o["x"], o["y"], o["width"], o["height"]) for o in ws[i + 1:]]
        for y in range(w["y"], w["y"] + BAR - BAR // 2 + 1):
            for x in range(w["x"], w["x"] + w["width"] - REACH + 1, 4):
                inside = any(a <= x and x + REACH <= a + c and b <= y and y + BAR // 2 <= b + d for a, b, c, d in usable)
                if inside and not any(x < a + c and a < x + REACH and y < b + d and b < y + BAR // 2 for a, b, c, d in over):
                    return x + REACH / 2, y + BAR / 4

    def pressed(title, what):
        point = free(title)
        if point:
            for state in ("press", "release"):
                ask("test_button", x=point[0], y=point[1], state=state)
        front = lambda: any(w["title"] == title and w["focused"] for w in windows())
        say(point and hc.wait_for(front, 3), f"{what}: {title}'s title bar can be pressed: {[(w['title'], w['x'], w['y'], w['width'], w['height']) for w in windows()]}")

    def where_new(wh):
        """Where a new window of that size goes with what is there. Nothing there is to be buried by it."""
        p = new("Where", wh)
        got = at("Where")
        close(p)
        return got

    def home_and_corner():
        """Home, out of the way while it is seen where the next large window would go, and that corner."""
        new("Home", SMALL)
        move("Home", (100, 100))
        return where_new(LARGE)

    def new_case(what):
        """Home at the corner where the next large window would go."""
        corner = home_and_corner()
        move("Home", corner)
        new("Large", LARGE)
        got = at("Large")
        pressed("Home", what)
        return corner, got

    def done():
        for p in list(apps):
            close(p)

    try:
        begin()
        corner, got = new_case("a new larger window")
        say(got == (corner[0], corner[1] + STEP), f"it took the smallest step, down: {got}, the corner {corner}")
        done()

        # Two earlier windows, the second a step under the first: both stay.
        corner = home_and_corner()
        move("Home", corner)
        new("Second", SMALL)
        move("Second", (corner[0], corner[1] + STEP))
        new("Large", LARGE)
        pressed("Second", "with two earlier windows")
        pressed("Home", "with two earlier windows")
        done()

        # A window that is out of its way takes no step.
        corner = home_and_corner()
        new("Large", LARGE)
        say(at("Large") == corner, f"one that buries nothing is where it was: {at('Large')}, {corner}")
        done()

        size(1600, 900, 2)
        new_case("at scale 2")
        done()
        size(2560, 1440)

        # (A further window of an app opens on the screen that its other is on.)
        ask("test_screen_add", width=1920, height=1080, scale=1)
        second = screens()[1]["at"]
        p = new("Home", SMALL)
        for x in (second[0] - 300, second[0] + 100):
            move("Home", (x, 100))
        p(f"s open Where {LARGE[0]} {LARGE[1]} 3355aa")
        corner = at("title of Where")
        p("s close Where")
        move("Home", corner)
        p(f"s open Large {LARGE[0]} {LARGE[1]} 3355aa")
        pressed("Home", "on the second of two screens")
        say(corner[0] >= second[0], f"the case was on the second screen: {corner}, which is at {second}")
        done()
        ask("test_screen_remove", output=screens()[1]["name"])

        # The place of the window closed last: an app's window that is opened again by its name.
        def files():
            ask("test_units", entries=entries, group=f"/user.slice/user-1000.slice/user@1000.service/app.slice/app-{FILES}-{len(apps)}.scope")
            p = hc.Probe(target, now["env"])
            p("s told")
            apps.append(p)
            return p

        def named(p, key, name, wh):
            """The title of the window that it opens."""
            p(f"s open {key} {wh[0]} {wh[1]} 3355aa in=one name={name}")
            return f"title of {key}"

        p = files()
        session = p("s get one - 1").split()[-1]
        home = named(p, "a", "home", SMALL)
        corner = at(home)
        large = named(p, "b", "doc", LARGE)
        move(large, corner)
        p("s close b")
        large = named(p, "b", "doc", LARGE)
        say(at(large) == (corner[0], corner[1] + STEP), f"one that takes the closed one's place steps aside: {at(large)}, the corner {corner}")
        pressed(home, "reusing the closed window's place")

        # A change of the room places it from what was kept again: it steps aside again.
        dock(52)
        time.sleep(0.2)
        pressed(home, "after the dock grew")
        dock(50)
        time.sleep(0.2)

        # What is kept is the person's place, not the step.
        p("s close b")
        p("s close a")
        large = named(p, "b", "doc", LARGE)
        say(at(large) == corner, f"the step is not kept as its place: {at(large)}, the corner {corner}")
        p("s close b")

        # What the person laid over another comes back at a sign-in as it was.
        home = named(p, "a", "home", SMALL)
        move(home, corner)
        large = named(p, "b", "doc", LARGE)
        # (What comes back is what a person has seen.)
        is_seen = lambda: all(w["seen"] for w in windows())
        assert hc.wait_for(is_seen, 5), f"they were not seen: {windows()}"
        move(large, corner)
        before = at(home), at(large)
        assert hc.wait_for(lambda: not ask("test_places")["due"], 5), "the places are not written"
        time.sleep(0.3)
        end()
        begin()
        p = files()
        p(f"s get one {session} 1")
        home = named(p, "a", "home", SMALL)
        large = named(p, "b", "doc", LARGE)
        say((at(home), at(large)) == before, f"at a sign-in both are where they were, one over the other: {(at(home), at(large))}, {before}")
    finally:
        if now:
            end()
        for l in listeners.values():
            l.close()
        note.close()
