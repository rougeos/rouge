#!/usr/bin/env python3
"""Runs inside a text, with real pointer and keyboard input (test/app/inlineText.tsx;
kit/docs/proposals/inline-text.md):
  - the accessibility tree: the paragraph is one text read as one sentence, a labelled icon's
    name in its place; each link is a child node with role link, its words as its name;
  - the pointer: a press on a link's words presses it, a press on the plain words beside it does
    not, and a link wrapped across two lines is pressed from its second line;
  - the keyboard: Tab goes to each link in turn, Return and Space press the focused one;
  - the focus ring: drawn from the keyboard, not after a press of the pointer;
  - a run that carries padding is refused with a warning naming the property.
Linux, in the headless session (tests/lib/session.sh).
  python3 inline_text.py"""
import os, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.insert(0, HERE)
from kitapp import App, find, pointer, window_rect  # noqa: E402
from checks import check, failures  # noqa: E402
from driving import key, wait_for  # noqa: E402
from behaviour import out, walk  # noqa: E402
import caret as C  # noqa: E402


def node(a, id):
    return find(a.tree(), id) or {}


def at(a, id, fx, fy):
    """Window point at fractions of node `id`'s bounds."""
    b = node(a, id)["bounds"]
    o = window_rect(a.p.pid)
    return int(o["x"] + b[0] + b[2] * fx), int(o["y"] + b[1] + b[3] * fy)


def click_at(x, y):
    pointer("move", x, y)
    pointer("click")
    time.sleep(0.3)


def picture(a, id, name, shots):
    p = os.path.join(shots, f"{name}.png")
    a.inspect.call("snapshot", path=p, id=id)
    _, _, rows = C.read_png(p)
    return rows


def differs(r1, r2):
    """Pixels that differ by more than a few levels between two pictures of one element."""
    n = 0
    for a, b in zip(r1, r2):
        for p, q in zip(a, b):
            if max(abs(p[i] - q[i]) for i in range(3)) > 8:
                n += 1
    return n


def main():
    shots = os.path.join(KIT, "tests", "results", "inline-text")
    os.makedirs(shots, exist_ok=True)
    a = App(bundle=os.path.join(HERE, "app", "dist", "inlineText.mjs"), size="420x360")
    try:
        a.wait_first_frame()
        a.wait_sockets()
        a.inspect.idle(5)
        time.sleep(0.3)

        # Accessibility.
        s = node(a, "sentence")
        spoken = s.get("label") or s.get("value")
        check("a11y.paragraph-one-sentence", s.get("role") == "text" and spoken == "Press Return to save, or read the help. Tap Share to share.",
              [s.get("role"), spoken])
        links = [n for n in walk(s) if n.get("role") == "link"]
        check("a11y.link-in-paragraph", len(links) == 1 and links[0].get("label") == "read the help", [(n.get("id"), n.get("label")) for n in links])
        check("a11y.link-id", node(a, "help").get("role") == "link", node(a, "help"))
        w = node(a, "wrap-link")
        check("a11y.wrapped-link", w.get("role") == "link" and w.get("label") == "read the whole help page", [w.get("role"), w.get("label")])
        rest = picture(a, "sentence", "rest", shots)

        # Pointer.
        click_at(*at(a, "help", 0.5, 0.5))
        check("press.link", wait_for(lambda: out(a, "help") == "1"), out(a, "help"))
        after_click = picture(a, "sentence", "after-click", shots)
        check("ring.not-from-pointer", differs(rest, after_click) == 0, {"pixels changed": differs(rest, after_click)})
        click_at(*at(a, "sentence", 0.05, 0.25))
        time.sleep(0.2)
        check("press.plain-words-do-nothing", out(a, "help") == "1", out(a, "help"))
        # The wrapped link's bounds are the union of its two lines; its second line starts at the
        # paragraph's start edge, at the bottom of the union.
        click_at(*at(a, "wrap-link", 0.08, 0.85))
        check("press.wrapped-second-line", wait_for(lambda: out(a, "wrapped") == "1"), out(a, "wrapped"))

        # Keyboard. A click on the window's empty area clears focus first.
        click_at(*at(a, "out-wrapped", 0.5, 4.0))
        key("Tab")
        f = node(a, "help")
        check("keyboard.tab-to-link", "focused" in (f.get("states") or []), f.get("states"))
        ring = picture(a, "sentence", "focused", shots)
        check("ring.from-keyboard", differs(rest, ring) > 10, {"pixels changed": differs(rest, ring)})
        key("Return")
        check("keyboard.return-presses", wait_for(lambda: out(a, "help") == "2"), out(a, "help"))
        key("Tab")
        f = node(a, "wrap-link")
        check("keyboard.tab-to-next-link", "focused" in (f.get("states") or []), f.get("states"))
        key("space")
        check("keyboard.space-presses", wait_for(lambda: out(a, "wrapped") == "2"), out(a, "wrapped"))
    finally:
        a.stop()

    # The refused padding, named in the app's warnings (kitapp prints them as WARN lines too).
    err = open(a.err_path, errors="replace").read()
    check("refused.padding-warned", "a run inside a text ignores padding" in err,
          [l for l in err.splitlines() if l.startswith("kit: a ")][:3])
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
