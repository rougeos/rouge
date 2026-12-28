#!/usr/bin/env python3
"""The size an app gives its open window (`<Window size>`, T2309). The app (app/appSize.tsx) is a
dialog in two forms, each a color of its own that fills it, changed in the same commit as the size.
Sizes are the window's own, in points.

On Linux under our compositor, over a window of another client's: the size, the dialog's parent and
hold, the focus, its top edge and horizontal middle, and every frame it commits (read from its
buffers): each is the old size in the old color or the new size in the new one. Then near the screen's
edge, after a person's resize, and maximized (a window with no parent).

On macOS: the sizes, the focus, the top edge and middle, and that nothing is told. The frames are
not looked at there.

    python3 packages/components/test/app_size.py   # after building test/app/appSize.tsx

Exit status: 1 with a failure, 2 when a check could not be judged, else 0."""
import json, os, stat, struct, subprocess, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from window_min_prop import IS_MAC, KIT, build_pointer, check, failures, unjudged  # noqa: E402
from kitapp import App  # noqa: E402
if not IS_MAC:
    from content_size import COMPOSITOR, Session  # noqa: E402
    from painter import ask, wait_for  # noqa: E402
    from shape import Proxy  # noqa: E402
    from window_parent import Asker  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "appSize.mjs")
COMPACT, ERROR, BROWSE = (440, 175), (440, 197), (680, 480)
KIT_SECTION = {"id": "com.rougeos.test.AppSize", "runsWithoutWindow": True, "size": [500, 400], "titleBar": "hidden"}
# A form's color, as the three bytes of a pixel of a committed buffer (blue, green, red).
COLORS = {(32, 32, 192): "compact", (64, 128, 32): "error", (192, 64, 32): "browse"}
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
    for part in (dialog, maximized):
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

    def step(name, button, want, form):
        """One change of form, and all that is to hold of it."""
        before, old, seen = frame(), proxy.frames[-1], len(proxy.frames)
        w.press(button)
        got = w.settled(want)
        now = frame()
        frames = proxy.frames[seen:]
        wrong = [f for f in frames if f not in (old, (want, form))]
        check(f"app-size.{name}.size", got == want and now[2:] == want, {"window": got, "compositor": now, "wanted": want})
        check(f"app-size.{name}.frames", not wrong and frames[-1:] == [(want, form)], {"before": old, "frames": frames[:8], "wrong": wrong[:4]})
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
        check("app-size.none", kept == got and len(w.told()) == 2, {"window": kept, "was": got, "told": w.told()})
    finally:
        w.stop()
        proxy.close()
        asker.sock.close()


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


def on_mac(folder, pointer):
    w = Sized(folder, "mac", {})

    def anchor():
        x, y, fw, _ = (float(n) for n in subprocess.run([pointer, "win", str(w.a.p.pid)], capture_output=True, text=True, timeout=30).stdout.split())
        return (round(y), round(x * 2 + fw))

    try:
        first = w.settled(COMPACT)
        at = anchor()
        check("app-size.first", first == COMPACT and w.is_focused(), {"window": first, "focused": w.is_focused()})
        for name, button, want in (("browse", "browse", BROWSE), ("back", "compact", COMPACT), ("error", "error", ERROR),
                                   ("less", "compact", COMPACT), ("twice", "twice", ERROR)):
            w.press(button)
            got = w.settled(want)
            now = anchor()
            check(f"app-size.{name}.size", got == want, {"window": got, "wanted": want})
            check(f"app-size.{name}.place", abs(now[0] - at[0]) <= 1 and abs(now[1] - at[1]) <= 2, {"first": at, "now": now})
            check(f"app-size.{name}.same", w.is_focused() and len(w.said("mounted")) == 1, {"focused": w.is_focused(), "mounted": len(w.said("mounted"))})
        w.press("screen")
        got = w.settled()
        check("app-size.screen", 800 < got[0] < 9000 and 500 < got[1] < 9000, {"window": got})
        check("app-size.untold", w.told() == [], {"told": w.told()})
    finally:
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
