#!/usr/bin/env python3
"""The keys that leave the text of a document, on macOS (T791; the Linux check is document_tab.py).

Control-Tab does not reach the text there, though Control-A does (run 51412095684): AppKit moves among
a window's views with it unless the view asks for the key, which the renderer does only with its
feature `apple-private-apis`, off in our build. So the way out is Escape, then Tab, and the text's
description says that one. With the app of test/app/documentTab.tsx and input posted through the
system (CGEvent, apps/tasks/test/macpointer.swift):

- `os.mac.document-tab.described`: the description says Escape and Tab.
- `os.mac.document-tab.typed`: Tab types a tab.
- `os.mac.document-tab.shift-tab`: Shift-Tab goes back to the title and writes nothing.
- `os.mac.document-tab.escape-then-tab`: Escape, then Tab, leaves the text and writes nothing.

Tab stops at every control or at text fields alone, as "Keyboard navigation" says in the Mac's
settings. From the text the next stop is then the button or, around the end, the title: both count,
and the line says which it was.

Nothing is posted while another app is in front. What could not be asked is UNJUDGED, with why.
macOS only, with a display and a session that takes posted input (the workflow's macOS runner).

    KIT_ADDON=… python3 packages/components/test/document_tab_mac.py   # after building the bundle

Exit status: 1 with a failure, 2 when a check could not be judged, else 0."""
import os, subprocess, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.append(os.path.join(KIT, "tests", "conformance"))
from verdicts import check, failures, not_judged, unjudged  # noqa: E402
from kitapp import App, find  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "documentTab.mjs")
POINTER_SRC = os.path.join(KIT, "apps", "tasks", "test", "macpointer.swift")
NAMES = ("described", "typed", "shift-tab", "escape-then-tab")
WAY_OUT = "Press Escape, then Tab, to leave the text."
TAB, ESCAPE = 48, 53
# The stops Tab has besides the text: the title, and the button with "Keyboard navigation" on.
OTHERS = (["after"], ["title"])


class Stopped(RuntimeError):
    """The rest cannot be asked: why, and what was seen."""

    def __init__(self, why, seen):
        super().__init__(why)
        self.seen = seen


class Window:
    """The app and the input posted to it."""

    def __init__(self, app, pointer):
        self.app, self.pointer = app, pointer

    def run(self, *args):
        return subprocess.run([self.pointer, *map(str, args)], capture_output=True, text=True, timeout=30)

    def post(self, *args):
        front = self.run("front").stdout.strip()
        if front != str(self.app.p.pid):
            raise Stopped("another app is in front", {"front": front, "ours": self.app.p.pid, "not posted": args})
        done = self.run(*args)
        if done.returncode != 0:
            raise RuntimeError(f"macpointer {args}: {done.stdout.strip()} {done.stderr.strip()[-300:]}")

    def now(self):
        """The ids with the focus, the text and the title."""
        tree, with_focus = self.app.tree(), []
        nodes = [tree]
        while nodes:
            n = nodes.pop()
            nodes += n.get("children") or []
            if "focused" in (n.get("states") or []):
                with_focus.append(n.get("id"))
        value = lambda id: (find(tree, id) or {}).get("value")
        return with_focus, value("text"), value("title")

    def until(self, pred, timeout=2.0):
        """What is so once `pred` of it holds, or after `timeout` seconds."""
        end = time.time() + timeout
        while True:
            seen = self.now()
            if pred(*seen) or time.time() > end:
                return seen
            time.sleep(0.05)

    def enter(self):
        """A press in the middle of the text, under its lines: the focus, and its caret at the end."""
        frame = self.run("win", self.app.p.pid)
        if frame.returncode != 0:
            raise Stopped("the app's window is not on screen", {"windows": self.run("windows", self.app.p.pid).stdout.splitlines()[:16]})
        x, y, _, h = (float(v) for v in frame.stdout.split())
        tree = self.app.tree()
        b = find(tree, "text")["bounds"]
        # The window's frame has its title bar above the content.
        x, y = x + b[0] + b[2] / 2, y + h - tree["bounds"][3] + b[1] + b[3] / 2
        top = self.run("top", x, y).stdout.strip()
        if top != str(self.app.p.pid):
            raise Stopped("another window is over the text", {"at": [x, y], "pid there": top, "ours": self.app.p.pid})
        self.run("click", x, y)
        got = self.until(lambda focus, *_: focus == ["text"])
        if got[0] != ["text"]:
            raise Stopped("no press reached the text", {"at": [x, y], "focus": got[0]})


def judge(w):
    left = list(NAMES)

    def verdict(name, ok, seen):
        left.remove(name)
        check(f"os.mac.document-tab.{name}", ok, seen)

    said = find(w.app.tree(), "text").get("description")
    verdict("described", said == WAY_OUT, said)
    try:
        w.enter()
        w.post("type", "q")
        _, text, _ = w.until(lambda _, text, __: "q" in (text or ""))
        if "q" not in (text or ""):
            raise Stopped("no typed letter reached the text", {"text": text})
        w.post("key", TAB)
        focus, text, _ = w.until(lambda _, text, __: "q\t" in text)
        verdict("typed", "q\t" in text and focus == ["text"], {"text": text, "focus": focus})

        w.enter()
        _, before, _ = w.now()
        w.post("heldkey", "shift", TAB)
        focus, after, _ = w.until(lambda focus, *_: focus != ["text"])
        verdict("shift-tab", focus == ["title"] and after == before, {"focus": focus, "text": after, "text before": before})

        w.enter()
        _, before, title = w.now()
        w.post("key", ESCAPE)
        without, _, _ = w.until(lambda focus, *_: focus == [])
        w.post("key", TAB)
        focus, after, now = w.until(lambda focus, *_: focus in OTHERS)
        verdict("escape-then-tab", without == [] and focus in OTHERS and (after, now) == (before, title), {"after Escape": without, "after Tab": focus, "text": after, "title": now})
    except Stopped as e:
        for name in left:
            not_judged(f"os.mac.document-tab.{name}", str(e), e.seen)


def main():
    if sys.platform != "darwin":
        print("UNJUDGED os.mac.document-tab: SKIPPED, macOS only", flush=True)
        return 0
    with tempfile.TemporaryDirectory(prefix="dt-") as work:
        pointer = os.path.join(work, "macpointer")
        built = subprocess.run(["swiftc", "-O", "-o", pointer, POINTER_SRC], capture_output=True, text=True)
        if built.returncode != 0:
            check("os.mac.document-tab.helper", False, {"swiftc": built.returncode, "error": built.stderr[-1500:]})
            return 1
        app = App(bundle=BUNDLE, size="420x360", painter="shipped")
        try:
            app.wait_first_frame(30)
            app.wait_sockets()
            app.inspect.idle(5)
            w = Window(app, pointer)
            w.run("activate", app.p.pid)
            judge(w)
        finally:
            app.stop()
    return 1 if failures else 2 if unjudged else 0


if __name__ == "__main__":
    sys.exit(main())
