#!/usr/bin/env python3
"""A window that is opened again is where it was, with the size it had (`<Window id isRestorable>`, T426;
docs/proposals/restoring-apps.md): the desktop knows it by its name. Under our compositor, headless,
which moves and resizes windows as a person does by their frames (its control socket). The app
(app/windowNames.tsx) renders the windows that the check asks for, and says of each only what it is given.

- `names.first-commit`: the desktop is told a window's name before the window's first commit, for the
  app's own window and for a further one.
- `.let-go-of`: a further window, opened and closed some times, leaves nothing behind: each object made
  for it (its shape, its material, its name) is destroyed before the window is.
- `.closed`: moved, resized, closed and opened again, a window is where it was, from its first picture.
- `.two`: each by its own `id`, whichever opens first.
- `.at-once`: several times in a row, too, also before the desktop has heard anything. `.let-go`: it lets go of
  a window's name before it asks for it again, whatever has become of the old window by then.
- `.while-it-goes`: while the old window is still on the screen for another, too.
- `.another-in-it`: what is shown next in a window that was left open is not kept by the name it had.
- `.next-start`, `.next-session`: so are both after the app's next start, and after the compositor's.
- `.over-first-size`: the size it had goes over the app's `initialSize`.
- `.not-restorable`: `isRestorable={false}` opens as a new one each time.
- `.dialog`: one with a `parent` goes over its parent each time.
- `.without-id`: one without an `id` opens where the last one without was, and never where one with an `id`
  was, nor the other way about.
- `.asked-size`: `--size` is the size of that start's window, which is then a new one.
- `.kept`: the app's `data` folder has one file for it, for the person's eyes only, the same at each start.
- `.not-readable`: a file that says something else: the windows are new, and it is written anew.
- `.no-folder`: an app without a data folder asks nothing, and its window opens as ever.

The compositor's binary as for the painter's check (painter.py): KIT_COMPOSITOR, or
target/compositor/rouge-compositor; without one an UNJUDGED line, except on arm64 in the workflow, where a
missing one is a FAIL. Linux:

    python3 packages/components/test/window_names.py     # after building test/app/windowNames.tsx

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import json, os, re, stat, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
import shape  # noqa: E402
from checks import check, failures  # noqa: E402
from kitapp import App, line_call  # noqa: E402
from compositor import COMPOSITOR, ask, wait_for  # noqa: E402
from window_parent import Asker  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "windowNames.mjs")
APP = "com.rougeos.test.WindowNames"
SECTION = {"id": APP, "runsWithoutWindow": True, "titleBar": "hidden", "size": [420, 300], "minSize": [200, 150]}
A, B = {"key": "a", "id": "doc-a"}, {"key": "b", "id": "doc-b"}
# How long a window that must not move is looked at.
QUIET_S = 0.3


class Desk:
    """Our compositor, with a folder for what it keeps."""

    def __init__(self, work, name, state):
        os.environ.update(STATE_DIRECTORY=state, ROUGE_COMPOSITOR_TEST_PLACES_MS="50")
        self.comp, self.log, self.log_path, self.rt, self.ctl = shape.start(1, work, name)
        self.name, self.env = name, {"XDG_RUNTIME_DIR": self.rt, "WAYLAND_DISPLAY": name}

    def windows(self):
        shown = [w for w in ask(self.ctl, {"cmd": "windows"}).get("windows", []) if w.get("mapped")]
        return {w["title"]: (w["x"], w["y"], w["width"], w["height"]) for w in shown}

    def at(self, key):
        return self.windows().get(f"Window {key}")

    def comes(self, key, want=None):
        """Where it is once it is there (and at `want`, if that is given), and stays."""
        wait_for(lambda: (now := self.at(key)) and want in (None, now), 5, 0.01)
        time.sleep(QUIET_S)
        return self.at(key)

    def put(self, key, by, larger=(0, 0)):
        """Moved by its title bar and resized by its corner, as a hand does. Where it is then."""
        x, y, w, h = self.at(key)
        ask(self.ctl, {"cmd": "test_drag", "x": x + w * 0.8, "y": y + 12, "to_x": x + w * 0.8 + by[0], "to_y": y + 12 + by[1]})
        moved = self.comes(key, (x + by[0], y + by[1], w, h))
        if larger != (0, 0):
            x, y, w, h = moved
            to = lambda part: {"x": x + w - 1 + larger[0] * part, "y": y + h - 1 + larger[1] * part}
            ask(self.ctl, {"cmd": "test_button", "state": "press", **to(0)})
            for i in range(1, 6):
                ask(self.ctl, {"cmd": "test_motion", **to(i / 5)})
                time.sleep(0.03)
            ask(self.ctl, {"cmd": "test_button", "state": "release", **to(1)})
            moved = self.comes(key, (x, y, w + larger[0], h + larger[1]))
        return moved

    def end(self):
        shape.stop(self.comp, self.log, self.log_path, f"{self.name}.log")


class Names:
    """The app, with these windows at its start."""

    def __init__(self, work, desk, label, *windows, folder=True, size=None, ends=False):
        where = os.path.join(work, label)
        os.mkdir(where)
        with open(os.path.join(where, "package.json"), "w") as f:
            json.dump({"name": "window-names", "private": True, "kit": {**SECTION, "runsWithoutWindow": not ends}}, f)
        self.desk, self.sock = desk, os.path.join(where, "app.sock")
        env = {"NAMES_SOCK": self.sock, "NAMES_START": json.dumps(windows), "WAYLAND_DEBUG": "client",
               "XDG_DATA_HOME": folder_of(work) if folder else None, **desk.env}
        self.a = App(bundle=BUNDLE, size=size, painter="cpu", cwd=where, env=env)
        self.a.wait_first_frame(30)
        self.a.wait_sockets()

    def set(self, *windows):
        self.steps(windows)

    def steps(self, *each):
        """The windows of each step, committed before anything can have come of the step before it."""
        line_call(self.sock, each, 10)

    def again(self, *windows):
        """All closed, and then these opened."""
        self.set()
        wait_for(lambda: not [t for t in self.desk.windows() if t.startswith("Window ")], 5, 0.01)
        self.set(*windows)

    def requests(self):
        return shape.requests(self.a.err_path)

    def named(self):
        """Each window that was made, in order: the name it was given before its first commit (None: it was
        given none), and whether one came after that."""
        windows, by_surface, by_xdg, by_toplevel = [], {}, {}, {}
        for kind, id_, what, args in self.requests():
            ids = [m[1] for m in shape.OBJECT.findall(args)]
            if what == "get_xdg_surface":
                by_xdg[ids[0]] = ids[1]
            elif what == "get_toplevel" and id_ in by_xdg:
                w = {"name": None, "is_committed": False, "is_late": False}
                windows.append(w)
                by_surface[by_xdg[id_]] = by_toplevel[ids[0]] = w
            elif what == "restore_toplevel" and ids[1] in by_toplevel:
                w = by_toplevel[ids[1]]
                w["name"], w["is_late"] = args.split('"')[1], w["is_committed"]
            elif (kind, what) == ("wl_surface", "commit") and id_ in by_surface:
                by_surface[id_]["is_committed"] = True
        return [(w["name"], w["is_late"]) for w in windows]

    def doubled(self):
        """The names that were asked for while the object of the last window by that name was still there."""
        there, twice = {}, []
        for kind, id_, what, args in self.requests():
            if what == "restore_toplevel":
                name = args.split('"')[1]
                if name in there.values():
                    twice.append(name)
                there[shape.OBJECT.findall(args)[0]] = name
            elif what == "destroy":
                there.pop((kind, id_), None)
        return twice

    def handed_on(self):
        """How many windows got the name of one that was still there."""
        had, count = {}, 0
        for kind, id_, what, args in self.requests():
            if what == "restore_toplevel":
                name = args.split('"')[1]
                count += name in had.values()
                had[shape.OBJECT.findall(args)[1][1]] = name
            elif kind == "xdg_toplevel" and what == "destroy":
                had.pop(id_, None)
        return count

    def said(self):
        """The end of its log without the requests, for a check that fails."""
        return [l for l in open(self.a.err_path, errors="replace").read().splitlines() if not re.match(r"\[ *\d+[.:]\d+", l)][-12:]

    def stop(self):
        self.a.stop()


def by(at, x, y):
    return (at[0] + x, at[1] + y, *at[2:])


def folder_of(work):
    return os.path.join(work, "apps", APP, "data")


def judge(name, ok, seen, app=None):
    check(f"names.{name}", bool(ok), seen if ok or app is None else {**seen, "log": app.said()})


def kept(work):
    path = os.path.join(folder_of(work), ".window-session")
    try:
        with open(path) as f:
            return f.read(), stat.S_IMODE(os.stat(path).st_mode)
    except OSError:
        return None, None


def once_kept(work, other=None):
    """The file's text and mode, once it is there with another text than `other`."""
    wait_for(lambda: kept(work)[0] not in (None, other), 3, 0.02)
    return kept(work)


def windows_of_one_start(work, desk):
    """What `closed`, `two`, `at-once` and the rest of one start of the app say. Where both windows are left."""
    s = Names(work, desk, "one", A)
    try:
        first = desk.comes("a")
        s.set(A, B)
        second = desk.comes("b")
        judge("first-commit", s.named() == [("id/doc-a", False), ("id/doc-b", False)], {"named": s.named()}, s)

        was = desk.put("a", (-60, -40), (70, 50))
        judge("moved", was == (first[0] - 60, first[1] - 40, first[2] + 70, first[3] + 50), {"first": first, "then": was}, s)
        s.again(A)
        judge("closed", desk.comes("a", was) == was, {"was": was, "is": desk.at("a")}, s)

        s.set(A, B)
        desk.comes("b")
        other = desk.put("b", (120, 60), (-50, 20))
        s.again(B, A)
        got = desk.comes("a", was), desk.comes("b", other)
        judge("two", got == (was, other) and other == (second[0] + 120, second[1] + 60, second[2] - 50, second[3] + 20), {"opened": second, "was": [was, other], "is": got}, s)

        # Slowly, so that no name is asked for while anything of the last window is left.
        for _ in range(3):
            s.set(A)
            wait_for(lambda: desk.at("b") is None, 5, 0.01)
            s.set(A, B)
            desk.comes("b")
        asked = shape.outlived(s.a.err_path)
        judge("let-go-of", min(asked["made"].values()) > 3 and not asked["kept"] and not asked["late"], asked, s)

        s.again(A, B)
        for n in range(5):
            s.set()
            s.set(A, B)
        s.steps(*[(), (A, B)] * 5)
        got = desk.comes("a", was), desk.comes("b", other)
        judge("at-once", got == (was, other), {"was": [was, other], "is": got, "handed on": s.handed_on(), "last": s.named()[-4:]}, s)

        # Taken away, it stays until the one in its place is shown: that one waits for its content.
        s.again(A)
        desk.comes("a", was)
        before, late = s.handed_on(), {"key": "l", "id": "late", "isLoading": True}
        s.steps([late], [late, A])
        got = desk.comes("a", was)
        judge("while-it-goes", got == was and s.handed_on() == before + 1, {"was": was, "is": got, "handed on": s.handed_on() - before}, s)

        judge("at-once.let-go", s.doubled() == [] and len(s.named()) > 10, {"twice": s.doubled(), "windows": len(s.named())}, s)

        s.again({**A, "size": [640, 480]})
        judge("over-first-size", desk.comes("a", was) == was, {"was": was, "is": desk.at("a")}, s)
        s.again()

        chooser = {"key": "c", "id": "doc-a", "isRestorable": False, "size": [320, 240]}
        s.set(chooser)
        new = desk.comes("c")
        moved = desk.put("c", (90, 70))
        s.again(chooser)
        got = desk.comes("c", new)
        judge("not-restorable", got == new and got[2:] == (320, 240) and got[:2] != was[:2] and moved == by(new, 90, 70), {"first": new, "moved": moved, "again": got}, s)
        s.again(A)
        judge("not-restorable.of-others", desk.comes("a", was) == was, {"was": was, "is": desk.at("a")}, s)

        s.again({"key": "n"})
        opened = desk.comes("n")
        left = desk.put("n", (-80, 50))
        s.again({"key": "m"})
        next_ = desk.comes("m", left)
        judge("without-id", next_ == left == by(opened, -80, 50) and left[:2] not in (was[:2], other[:2]), {"opened": opened, "left": left, "next": next_}, s)
        s.again(A, B)
        got = desk.comes("a", was), desk.comes("b", other)
        judge("without-id.of-others", got == (was, other), {"was": [was, other], "is": got}, s)
        return was, other
    finally:
        s.stop()


def dialog(work, desk):
    asker = Asker(desk)
    s = None
    try:
        parent = asker.window("Asks")
        d = {"key": "d", "id": "dialog", "parent": parent["handle"], "size": [300, 200]}
        s = Names(work, desk, "dialog", d)
        first = desk.comes("d")
        moved = desk.put("d", (50, 40))
        s.again(d)
        again = desk.comes("d", first)
        judge("dialog", again == first and moved == by(first, 50, 40), {"first": first, "moved": moved, "again": again, "over": desk.windows().get("Asks")}, s)
    finally:
        if s:
            s.stop()
        asker.close()


def left_open(work, desk, was):
    """An app that ends with its last window: that one stays open with nothing in it, for the next."""
    s = Names(work, desk, "ends", A, ends=True)
    try:
        desk.comes("a", was)
        s.steps([], [B])
        there = desk.comes("b", was)
        moved = desk.put("b", (40, 30))
        s.set(B, A)
        got = desk.comes("a", was)
        judge("another-in-it", there == got == was and moved == by(was, 40, 30), {"was": was, "the next in it": there, "moved": moved, "is": got}, s)
    finally:
        s.stop()


def starts(work, desk, name, want):
    """Both windows, in another start of the app."""
    s = Names(work, desk, name.replace(".", "-"), A, B)
    try:
        got = desk.comes("a", want[0]), desk.comes("b", want[1])
        judge(name, got == want, {"was": want, "is": got}, s)
    finally:
        s.stop()


def run(work):
    state = os.path.join(work, "state")
    os.makedirs(folder_of(work), 0o700)
    os.mkdir(state, 0o700)
    desk = Desk(work, "names-1", state)
    try:
        places = windows_of_one_start(work, desk)
        text, mode = once_kept(work)
        file = os.path.join(folder_of(work), ".window-session")
        written = lambda: os.stat(file).st_mtime_ns if os.path.exists(file) else None
        before = written()
        starts(work, desk, "next-start", places)
        names = sorted(os.listdir(folder_of(work)))
        judge("kept", re.fullmatch(r"[A-Za-z0-9]{32}\n", text or "") and mode == 0o600 and names == [".window-session"] and kept(work)[0] == text and written() == before,
              {"letters": len(text or ""), "mode": oct(mode or 0), "files": names, "same": kept(work)[0] == text})

        s = Names(work, desk, "asked", A, size="500x320")
        try:
            got = desk.comes("a")
            judge("asked-size", got[2:] == (500, 320) and s.named() == [(None, False)], {"is": got, "was": places[0], "named": s.named()}, s)
        finally:
            s.stop()
        starts(work, desk, "asked-size.after", places)
        dialog(work, desk)
        left_open(work, desk, places[0])
    finally:
        desk.end()

    desk = Desk(work, "names-2", state)
    try:
        starts(work, desk, "next-session", places)

        s = Names(work, desk, "alone", A, folder=False)
        try:
            got = desk.comes("a")
            asked = [r[2] for r in s.requests() if r[2] in ("get_session", "restore_toplevel")]
            judge("no-folder", got and got[:2] != places[0][:2] and not asked, {"is": got, "asked": asked}, s)
        finally:
            s.stop()

        with open(file, "w") as f:
            f.write("not one word\n")
        s = Names(work, desk, "broken", A)
        try:
            got = desk.comes("a")
            anew, mode = once_kept(work, "not one word\n")
            judge("not-readable", got[:2] != places[0][:2] and re.fullmatch(r"[A-Za-z0-9]{32}\n", anew or "") and anew != text and mode == 0o600,
                  {"is": got, "was": places[0], "letters": len(anew or ""), "mode": oct(mode or 0)}, s)
        finally:
            s.stop()
    finally:
        desk.end()


def main():
    os.chdir(KIT)
    if not os.access(COMPOSITOR, os.X_OK):
        if os.path.exists(os.path.join(KIT, "target", "compositor", "required")):
            check("names", False, {"error": "no compositor, and this run must have one"})
        else:
            print("UNJUDGED names: SKIPPED, no compositor (KIT_COMPOSITOR)", flush=True)
        return len(failures)
    os.makedirs(os.path.join(KIT, "build"), exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="wn-", dir=os.path.join(KIT, "build")) as work:
        run(work)
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
