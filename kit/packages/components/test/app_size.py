#!/usr/bin/env python3
"""The size an app gives its open window (`<Window size>`, T2309). The app (app/appSize.tsx) is a
dialog in two forms, each a color of its own that fills it, changed in the same commit as the size.
Sizes are the window's own, in points.

On Linux under our compositor, over a window of another client's: the size, the dialog's parent and
hold, the focus, its top edge and horizontal middle, and every frame it commits (read from its
buffers): each is the old size in the old color or the new size in the new one. Then near the screen's
edge, after a person's resize, and maximized (a window with no parent).

With shouldAnimateResize the two sizes in Files have intermediate frames and can turn back
before settling. With reduced motion those same sizes change in one step.

On macOS: the sizes, the focus, the top edge and middle, and that nothing is told. The frames are
not looked at there.

    python3 packages/components/test/app_size.py   # after building test/app/appSize.tsx

Exit status: 1 with a failure, 2 when a check could not be judged, else 0."""
import json, os, stat, struct, subprocess, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from window_min_prop import IS_MAC, KIT, build_pointer, check, failures, unjudged  # noqa: E402
from verdicts import not_judged  # noqa: E402
from kitapp import App  # noqa: E402
if not IS_MAC:
    from content_size import COMPOSITOR, Session  # noqa: E402
    from compositor import ask, wait_for  # noqa: E402
    from shape import Proxy  # noqa: E402
    from window_parent import Asker  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "appSize.mjs")
COMPACT, ERROR, BROWSE = (440, 175), (440, 197), (680, 480)
# The forms whose height is their content's: a bar of 30, and what is in the `<WindowFit>`.
FIT, MORE = (440, 202), (440, 242)
KIT_SECTION = {"id": "com.rougeos.test.AppSize", "runsWithoutWindow": True, "size": [500, 400], "titleBar": "hidden"}
# A form's color, as the three bytes of a pixel of a committed buffer (blue, green, red).
COLORS = {(32, 32, 192): "compact", (64, 128, 32): "error", (192, 64, 32): "browse",
          (128, 32, 128): "fit", (32, 128, 192): "more"}
CTRL, LOGO = 29, 125
SET_MAXIMIZED, UNSET_MAXIMIZED = 9, 10
SETTLE_S = 0.5

if not IS_MAC:
    class Frames(Proxy):
        """Between the app and the compositor: every buffer the app's window commits, its size and
        the color along its edges, read before the compositor has it."""

        def __init__(self, path, target):
            self.connections, self.frames, self.toplevel = {}, [], None
            self.sent_fds = None
            super().__init__(path, target, hold_first=False)

        def passing(self, data, n, from_client):
            if not from_client:
                return data
            c = self.connections.setdefault(n, {"kinds": {1: "display"}, "pools": {}, "buffers": {}, "attached": {}, "fds": [], "rest": b"", "shown": None})
            # The descriptors of memory; a pipe for the clipboard is none.
            c["fds"] += [os.dup(f) for f in self.sent_fds if stat.S_ISREG(os.fstat(f).st_mode)]
            rest = c["rest"] + data
            while len(rest) >= 8:
                id, word = struct.unpack_from("=II", rest)
                size = max(word >> 16, 8)
                if len(rest) < size:
                    break
                self.request(c, id, word & 0xFFFF, rest[8:size])
                rest = rest[size:]
            c["rest"] = rest
            return data

        def request(self, c, id, op, args):
            kinds = c["kinds"]
            kind = kinds.get(id)
            word = lambda at: struct.unpack_from("=i", args, at)[0]
            # An object that goes: its number may be another's next.
            if (kind, op) in (("pool", 1), ("buffer", 0), ("surface", 0)):
                del kinds[id]
            elif (kind, op) == ("display", 1):
                kinds[word(0)] = "registry"
            elif (kind, op) == ("registry", 0):
                kinds[word(len(args) - 4)] = args[8:8 + word(4) - 1].decode()
            elif (kind, op) == ("wl_compositor", 0):
                kinds[word(0)] = "surface"
            elif (kind, op) == ("xdg_wm_base", 2):
                kinds[word(0)] = ("xdg_surface", word(4))
            elif isinstance(kind, tuple) and op == 1:
                c["shown"], self.toplevel = kind[1], word(0)
            elif (kind, op) == ("wl_shm", 0):
                kinds[word(0)] = "pool"
                c["pools"][word(0)] = c["fds"].pop(0)
            elif (kind, op) == ("pool", 0):
                kinds[word(0)] = "buffer"
                c["buffers"][word(0)] = (c["pools"][id], word(4), word(8), word(12), word(16))
            elif (kind, op) == ("surface", 1):
                c["attached"][id] = c["buffers"].get(word(0))
            elif (kind, op) == ("surface", 6) and id == c["shown"]:
                buffer = c["attached"].pop(id, None)
                if buffer:
                    fd, offset, w, h, stride = buffer
                    at = lambda x, y: tuple(os.pread(fd, 3, offset + y * stride + x * 4))
                    seen = [at(w - 24, h - 24), at(24, h - 24), at(w - 24, 60)]
                    one = len(set(seen)) == 1 and COLORS.get(seen[0])
                    self.frames.append(((w, h), one or "mixed " + str(seen)))


class Sized:
    """The app, and what a check reads of it."""

    def __init__(self, folder, name, env):
        self.out = os.path.join(folder, name + ".jsonl")
        self.a = App(bundle=BUNDLE, size=None, painter="cpu", n=0, cwd=folder, env={"KIT_NEW_INSTANCE": "test", "APP_OUT": self.out, **env})
        self.a.wait_first_frame(60)
        self.a.wait_sockets()

    def said(self, what):
        try:
            lines = [json.loads(l) for l in open(self.out).read().splitlines()]
        except (OSError, ValueError):
            return []
        return [l[1:] for l in lines if l[0] == what]

    def told(self):
        return [tuple(round(x) for x in l) for l in self.said("told")]

    def press(self, button):
        self.a.action("as-" + button)

    def is_focused(self):
        def find(node):
            if node.get("id") == "as-name":
                return "focused" in node.get("states", [])
            return any(find(c) for c in node.get("children", []))
        tree = self.a.tree()
        return find(tree.get("root", tree))

    def size(self):
        return tuple(round(x) for x in self.a.inspect.call("layout")["window"])

    def settled(self, want=None, timeout=5):
        """The window's size once it is `want`, or has held for a moment, or the last seen."""
        end, last, since = time.time() + timeout, self.size(), time.time()
        while time.time() < end:
            time.sleep(0.02)
            now = self.size()
            if now != last:
                last, since = now, time.time()
            elif time.time() - since >= SETTLE_S and want in (None, now):
                break
        return last

    def stop(self):
        self.a.stop()


def on_linux(folder):
    if not os.access(COMPOSITOR, os.X_OK):
        if os.path.exists(os.path.join(KIT, "target", "compositor", "required")):
            check("app-size.compositor", False, {"error": "no compositor, and this run must have one"})
        else:
            print("UNJUDGED app-size: SKIPPED, no compositor (KIT_COMPOSITOR)", flush=True)
        return
    os.environ["ROUGE_COMPOSITOR_TEST_INPUT"] = "1"
    # Each in a compositor of its own: nothing one leaves is the other's.
    for part in (dialog, maximized, opens, no_fit, rows):
        own = os.path.join(folder, part.__name__)
        os.mkdir(own)
        session = Session(own, 1)
        try:
            if not session.started():
                check("app-size.compositor", False, {"log": open(session.log_path, errors="replace").read()[-1500:]})
                return
            part(folder, session)
        except RuntimeError as error:
            check(f"app-size.{part.__name__}", False, {"error": str(error)[-300:], "compositor": open(session.log_path, errors="replace").read()[-1200:]})
        finally:
            session.stop()


def app_of(folder, session, name, env):
    path = os.path.join(session.rt, "frames-" + name)
    proxy = Frames(path, os.path.join(session.rt, session.name))
    w = Sized(folder, name, {**session.env, "WAYLAND_DISPLAY": path, **env})
    return w, proxy


def told_to(session, **message):
    """A request to the compositor that has to be taken: a refused movement moves nothing, and
    what is judged after it would be a window that nobody touched."""
    reply = ask(session.ctl, message)
    if reply.get("ok") is False:
        raise RuntimeError(f"the compositor refused {message['cmd']}: {reply}")
    return reply


def dialog(folder, session):
    asker = Asker(session)
    handle = asker.window("asks", (600, 400))["handle"]
    w, proxy = app_of(folder, session, "dialog", {"PARENT": handle})
    ctl = lambda **m: told_to(session, **m)
    windows = lambda: [x for x in ctl(cmd="windows")["windows"] if x["mapped"]]
    parent = next(x["id"] for x in windows() if x["title"] == "asks")
    mine = lambda: next(x for x in windows() if x["id"] != parent)

    def frame():
        x = mine()
        return tuple(round(x[k]) for k in ("x", "y", "width", "height"))

    def anchor(f):
        return (f[1], f[0] * 2 + f[2])

    def keys(state):
        for code in (CTRL, LOGO):
            ctl(cmd="test_key", code=code, state=state)

    def step(name, button, want, form, stale=0):
        """One change of form, and all that is to hold of it. `stale`: the frames that may show the
        new form in the window as it was, which is how a height that is the content's starts. Two on
        Linux: the frame that lays the content out, and the one that hears what it laid out."""
        before, old, seen = frame(), proxy.frames[-1], len(proxy.frames)
        w.press(button)
        got = w.settled(want)
        now = frame()
        frames = proxy.frames[seen:]
        early = [f for f in frames if f == (old[0], form) and f != (want, form)]
        wrong = [f for f in frames if f not in (old, (want, form)) and f not in early]
        check(f"app-size.{name}.size", got == want and now[2:] == want, {"window": got, "compositor": now, "wanted": want})
        check(f"app-size.{name}.frames", not wrong and len(early) <= stale and frames[-1:] == [(want, form)], {"before": old, "frames": frames[:8], "wrong": wrong[:4], "early": len(early)})
        check(f"app-size.{name}.place", anchor(now) == anchor(before), {"before": before, "after": now})
        report = mine()["dialog"]
        check(f"app-size.{name}.same", report["parent"] == parent and report["modal"] and w.is_focused() and len(w.said("mounted")) == 1,
              {"dialog": report, "focused": w.is_focused(), "mounted": len(w.said("mounted"))})

    try:
        first = w.settled(COMPACT)
        check("app-size.first", first == COMPACT and proxy.frames[:1] == [(COMPACT, "compact")] and w.is_focused(),
              {"window": first, "frames": proxy.frames[:3], "focused": w.is_focused()})
        step("browse", "browse", BROWSE, "browse")
        step("back", "compact", COMPACT, "compact")
        step("error", "error", ERROR, "error")
        step("less", "compact", COMPACT, "compact")

        seen = len(proxy.frames)
        step("twice", "twice", ERROR, "error")
        check("app-size.twice.once", all(f[0] != BROWSE for f in proxy.frames[seen:]), {"frames": proxy.frames[seen:][:6]})
        w.press("compact")
        w.settled(COMPACT)

        # A person's resize of one form: theirs while the value is the same, and no other form's.
        def resize(by):
            # Held by the modifiers just inside its bottom right corner.
            x, y, fw, fh = frame()
            keys("press")
            at = (x + fw - 3, y + fh - 3)
            old = w.size()
            ctl(cmd="test_button", x=at[0], y=at[1], state="press")
            ctl(cmd="test_motion", x=at[0] + by[0] // 2, y=at[1] + by[1] // 2)
            # The app has to have seen the edge held before it is let go.
            wait_for(lambda: w.size() != old, 5)
            ctl(cmd="test_motion", x=at[0] + by[0], y=at[1] + by[1])
            wait_for(lambda: w.size() == (fw + by[0], fh + by[1]), 5)
            ctl(cmd="test_button", x=at[0] + by[0], y=at[1] + by[1], state="release")
            keys("release")

        check("app-size.untold", w.told() == [], {"told": w.told()})
        resize((40, 30))
        theirs = w.settled()
        # A new object of the same value, and then another change to the window, which tells the
        # backend all that the app says of it again, the unchanged size included.
        w.press("same")
        same = w.settled()
        w.press("rename")
        renamed = w.settled()
        check("app-size.same-value", theirs != COMPACT and same == theirs and renamed == theirs and w.told() == [theirs], {"theirs": theirs, "after": same, "renamed": renamed, "told": w.told()})
        w.press("browse")
        w.settled(BROWSE)
        resize((60, 40))
        theirs = w.settled()
        w.press("compact")
        compact = w.settled(COMPACT)
        w.press("browse")
        again = w.settled(theirs)
        check("app-size.kept", theirs != BROWSE and compact == COMPACT and again == theirs and w.told()[-1:] == [theirs] and len(w.told()) == 2,
              {"theirs": theirs, "compact": compact, "again": again, "told": w.told()})
        w.press("compact")
        w.settled(COMPACT)

        # A height that is the content's: a line comes and goes, and the width is the app's.
        step("content.fit", "fit", FIT, "fit", stale=2)
        step("content.gains", "more", MORE, "more", stale=2)
        step("content.loses", "fit", FIT, "fit", stale=2)
        step("content.numbers", "compact", COMPACT, "compact")
        step("content.back", "more", MORE, "more", stale=2)
        # The person's size is theirs until the content changes its height.
        resize((30, 20))
        theirs = w.settled()
        w.press("rename")
        kept = w.settled()
        w.press("fit")
        after = w.settled(FIT)
        check("app-size.content.theirs", theirs != MORE and kept == theirs and after == FIT, {"theirs": theirs, "kept": kept, "after": after})
        w.press("compact")
        w.settled(COMPACT)

        x, y, _, _ = frame()
        keys("press")
        ctl(cmd="test_drag", x=x + 200, y=y + 100, to_x=210, to_y=y + 100)
        keys("release")
        near = frame()
        w.press("browse")
        w.settled(theirs)
        now = frame()
        check("app-size.edge", near[0] == 10 and now[0] == 0 and now[1] == near[1], {"compact": near, "browse": now})
        w.press("compact")
        w.settled(COMPACT)

        w.press("screen")
        got = w.settled()
        now = frame()
        check("app-size.screen", 1000 < got[0] <= 1456 and 600 < got[1] <= 836 and now[0] >= 0 and now[1] >= 0 and now[0] + now[2] <= 1456 and now[1] + now[3] <= 836,
              {"window": got, "compositor": now})
        w.press("none")
        kept = w.settled()
        wait_for(lambda: len(w.told()) >= 3)  # (the last is told after the size has settled)
        check("app-size.none", kept == got and len(w.told()) == 3, {"window": kept, "was": got, "told": w.told()})
    finally:
        w.stop()
        proxy.close()
        asker.sock.close()


def rows(folder, session):
    """One transfer, two, one. Read real committed buffers, including when a row leaves mid-growth."""
    w, proxy = app_of(folder, session, "rows", {"ROWS": "1"})

    def window():
        return next(x for x in told_to(session, cmd="windows")["windows"] if x["mapped"])

    def anchor(x):
        return x["id"], x["x"], x["y"], x["width"], x["focused"]

    try:
        first = w.settled((428, 108))
        start = window()
        check("app-size.rows.first", first == (428, 108) and start["focused"] and w.is_focused()
              and all(size == first for size, _ in proxy.frames), {"window": first, "frames": proxy.frames[:6]})

        for name, to in (("add", 182), ("remove", 108), ("reverse", 108), ("reduced-add", 182), ("reduced-remove", 108)):
            reduced = name.startswith("reduced")
            if name == "reduced-add":
                w.a.inspect.call("reduced_motion", on=True)
            if name == "reverse":
                w.a.inspect.call("motion_scale", scale=0.3)
            seen, started = len(proxy.frames), time.monotonic()
            places = set()

            def reached(goal):
                x = window()
                places.add(anchor(x))
                return x["height"] == goal if goal else x["height"] >= 120

            w.press("error" if to == 182 or name == "reverse" else "compact")
            if name == "reverse":
                wait_for(lambda: reached(None), timeout=2, step=0.005)
                w.press("compact")
            wait_for(lambda: reached(to), timeout=3, step=0.01)
            elapsed = round((time.monotonic() - started) * 1000)
            got = w.settled((428, to))
            now = window()
            frames = proxy.frames[seen:]
            heights = [h for (_, h), _ in frames]
            middle = {h for h in heights if 108 < h < 182}
            if name == "reverse":
                motion = bool(middle) and max(heights) < 182
            else:
                motion = (not middle if reduced else len(middle) >= 2) and heights == sorted(heights, reverse=to == 108)
            check(f"app-size.rows.{name}", motion and got == (428, to) and now["height"] == to
                  and heights[-1:] == [to] and all(width == 428 and 108 <= h <= 182 for (width, h), _ in frames)
                  and places == {anchor(start)} and anchor(now) == anchor(start) and w.is_focused()
                  and len(w.said("mounted")) == 1 and not w.told(),
                  {"heights": list(dict.fromkeys(heights)), "frames": len(heights), "ms": elapsed,
                   "end": got, "anchors": sorted(places), "told": w.told()})

        # Take hold before a larger minimum is reached. The minimum applies right away, but
        # another app request during the drag must leave the person's own size alone.
        w.a.inspect.call("reduced_motion", on=False)
        w.a.inspect.call("motion_scale", scale=0.1)
        w.press("browse")
        wait_for(lambda: window()["height"] > 115, timeout=2, step=0.005)
        edge = window()
        x, y = edge["x"] + edge["width"] - 4, edge["y"] + edge["height"] - 4
        for code in (CTRL, LOGO):
            told_to(session, cmd="test_key", code=code, state="press")
        told_to(session, cmd="test_button", x=x, y=y, state="press")
        told_to(session, cmd="test_motion", x=x + 10, y=y + 10)
        wait_for(lambda: w.size() == (600, 360), timeout=2)
        told_to(session, cmd="test_motion", x=x - 15, y=y - 15)
        held = w.settled()
        w.press("compact")
        still = w.settled()
        # The compact form lowered the minimum. Move again, well inside both limits and away
        # from either target. Release without test_button synthesizing one more pointer motion.
        told_to(session, cmd="test_motion", x=x + 80, y=y + 100)
        dragged = w.settled()
        w.press("error")
        kept = w.settled()
        told_to(session, cmd="test_button", x=x + 80, y=y + 100, state="release", still=True)
        for code in (CTRL, LOGO):
            told_to(session, cmd="test_key", code=code, state="release")
        end = w.settled()
        check("app-size.rows.held", edge["height"] < 360 and held == (600, 360) and still == held
              and 428 < dragged[0] < 600 and 182 < dragged[1] < 360 and kept == dragged == end
              and w.told() == [end], {"edge": edge["height"], "held": held, "still": still,
                                     "dragged": dragged, "kept": kept, "end": end, "told": w.told()})
    finally:
        w.stop()
        proxy.close()


def maximized(folder, session):
    w, proxy = app_of(folder, session, "max", {})
    try:
        w.settled(COMPACT)
        proxy.ask_toplevel(proxy.toplevel, SET_MAXIMIZED)
        full = w.settled()
        w.press("browse")
        meanwhile = w.settled()
        proxy.ask_toplevel(proxy.toplevel, UNSET_MAXIMIZED)
        after = w.settled(BROWSE)
        check("app-size.maximized", full[0] > 1000 and meanwhile == full and after == BROWSE and w.told() == [] and w.is_focused(),
              {"maximized": full, "asked_meanwhile": meanwhile, "after": after, "told": w.told()})
    finally:
        w.stop()
        proxy.close()


def opens(folder, session):
    """Shown first at its content's height."""
    w, proxy = app_of(folder, session, "opens", {"FORM": "fit"})
    try:
        first = w.settled(FIT)
        check("app-size.content.opens", first == FIT and proxy.frames[:1] == [(FIT, "fit")], {"window": first, "frames": proxy.frames[:3]})
    finally:
        w.stop()


def no_fit(folder, session):
    """In development, a content's height with no `<WindowFit>` is said once, and no size taken."""
    app = os.path.join(folder, "nofit-dev")
    os.makedirs(os.path.join(app, "src"))
    fixture = os.path.join(HERE, "app")
    with open(os.path.join(app, "package.json"), "w") as f:
        json.dump({"name": "app-size-dev", "private": True, "kit": KIT_SECTION}, f)
    with open(os.path.join(app, "src", "main.tsx"), "w") as f:
        f.write(f'import "{os.path.relpath(os.path.join(fixture, "appSize.tsx"), os.path.join(app, "src"))}";\n')
    with open(os.path.join(app, "src", "app.css"), "w") as f:
        f.write(f'@import "{os.path.relpath(os.path.join(fixture, "app.css"), os.path.join(app, "src"))}";\n')
    a = App(dev=True, size=None, painter="cpu", n=1, cwd=app, env={**session.env, "KIT_NEW_INSTANCE": "test", "FORM": "nofit", "APP_OUT": os.path.join(folder, "nofit.jsonl")})
    try:
        a.wait_first_frame(90)
        # The probe socket is the demo's alone.
        a.has_probe = False
        a.wait_sockets()
        read = lambda: tuple(round(x) for x in a.inspect.call("layout")["window"])
        time.sleep(SETTLE_S)
        opened = read()
        # Another change to the window: the line is not said again.
        a.action("as-rename")
        time.sleep(SETTLE_S)
        said = [l for l in open(a.err_path, errors="replace").read().splitlines() if "no <WindowFit>" in l]
        check("app-size.content.no-fit", opened == (500, 400) and read() == opened and len(said) == 1, {"opened": opened, "then": read(), "said": len(said)})
    finally:
        a.stop()


# A form's color as `macframes` names it, and how far a captured byte may be from it.
MAC_COLORS = {"compact": "c02020", "error": "208040", "browse": "2040c0", "fit": "802080", "more": "c08020"}
MAC_NEAR = 24


class MacFrames:
    """Every picture of the app's window (macframes.swift): its size and its color."""

    def __init__(self, folder, program, pid):
        self.path = os.path.join(folder, "frames.txt")
        self.out = open(self.path, "w")
        self.p = subprocess.Popen([program, str(pid)], stdout=self.out, stderr=subprocess.STDOUT)
        end = time.time() + 20
        while time.time() < end and self.p.poll() is None and not self.lines():
            time.sleep(0.05)

    def lines(self):
        return open(self.path, errors="replace").read().splitlines()

    def why_not(self):
        lines = self.lines()
        return None if lines[:1] == ["ready"] else (lines[:3] or ["no answer"])

    def frames(self):
        def form(colors):
            near = lambda a, b: all(abs(int(a[i:i + 2], 16) - int(b[i:i + 2], 16)) <= MAC_NEAR for i in (0, 2, 4))
            found = {next((name for name, want in MAC_COLORS.items() if near(c, want)), "?" + c) for c in colors}
            return found.pop() if len(found) == 1 else "mixed " + " ".join(sorted(found))
        out, self.painted = [], []
        for line in self.lines():
            parts = line.split()
            if len(parts) == 7:
                out.append(((int(parts[0]), int(parts[1])), form(parts[2:5])))
                self.painted.append((int(parts[5]), int(parts[6])))
        return out

    def stop(self):
        self.p.kill()
        self.p.wait()
        self.out.close()


# Each change of form on macOS: its name, the button, the size, the form's color.
MAC_STEPS = (("browse", "browse", BROWSE, "browse"), ("back", "compact", COMPACT, "compact"), ("error", "error", ERROR, "error"),
             ("less", "compact", COMPACT, "compact"), ("twice", "twice", ERROR, "error"),
             ("content.fit", "fit", FIT, "fit"), ("content.gains", "more", MORE, "more"), ("content.loses", "fit", FIT, "fit"))


def on_mac(folder, pointer):
    w = Sized(folder, "mac", {})
    said = []

    def anchor():
        said.append(subprocess.run([pointer, "win", str(w.a.p.pid)], capture_output=True, text=True, timeout=30).stdout.strip())
        x, y, fw, _ = (float(n) for n in said[-1].split())
        return (round(y), round(x * 2 + fw))

    try:
        first = w.settled(COMPACT)
        at = anchor()
        check("app-size.first", first == COMPACT and w.is_focused(), {"window": first, "focused": w.is_focused()})
        for name, button, want, _ in MAC_STEPS:
            w.press(button)
            got = w.settled(want)
            now = anchor()
            check(f"app-size.{name}.size", got == want, {"window": got, "wanted": want})
            check(f"app-size.{name}.place", abs(now[0] - at[0]) <= 1 and abs(now[1] - at[1]) <= 2, {"first": at, "now": now, "rect": said[-1]})
            check(f"app-size.{name}.same", w.is_focused() and len(w.said("mounted")) == 1, {"focused": w.is_focused(), "mounted": len(w.said("mounted"))})
        w.press("screen")
        got = w.settled()
        check("app-size.screen", 800 < got[0] < 9000 and 500 < got[1] < 9000, {"window": got})
        check("app-size.untold", w.told() == [], {"told": w.told()})
    finally:
        w.stop()
    mac_pictures(folder)


def mac_pictures(folder):
    """The same changes, picture by picture, in an app of their own: while its window is captured the
    system adds one of its own to the app's, so no place is read here."""
    program = os.path.join(folder, "macframes")
    built = subprocess.run(["swiftc", "-O", "-o", program, os.path.join(HERE, "macframes.swift")], capture_output=True, text=True)
    if built.returncode != 0:
        check("app-size.frames-helper", False, {"swiftc": built.returncode, "error": built.stderr[-1500:]})
        return
    w = Sized(folder, "mac-pictures", {})
    shots = None
    try:
        w.settled(COMPACT)
        shots = MacFrames(folder, program, w.a.p.pid)
        if shots.why_not():
            not_judged("app-size.frames", "no pictures of the window", {"why": shots.why_not()})
            return
        for name, button, want, form in MAC_STEPS:
            seen = len(shots.frames())
            before = w.size()
            w.press(button)
            w.settled(want)
            frames = shots.frames()[seen:]
            old = shots.frames()[seen - 1] if seen else (before, None)
            # Nothing but the old picture, the new one at its size, and at most one of the new form
            # in the window as it was.
            early = [f for f in frames if f == (before, form) and before != want]
            wrong = [f for f in frames if f not in (old, (want, form)) and f not in early]
            check(f"app-size.{name}.frames", not wrong and len(early) <= 1 and frames[-1:] == [(want, form)],
                  {"before": old, "frames": frames[:10], "wrong": wrong[:5], "early": len(early), "painted": shots.painted[seen:][:10]})
    finally:
        if shots:
            shots.stop()
        w.stop()


def main():
    os.chdir(KIT)
    os.makedirs(os.path.join(KIT, "build"), exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="as-", dir=os.path.join(KIT, "build")) as work:
        with open(os.path.join(work, "package.json"), "w") as f:
            json.dump({"name": "app-size", "private": True, "kit": KIT_SECTION}, f)
        if IS_MAC:
            pointer = build_pointer(work)
            if not pointer:
                return 1
            on_mac(work, pointer)
        else:
            on_linux(work)
    return 1 if failures else 2 if unjudged else 0


if __name__ == "__main__":
    sys.exit(main())
