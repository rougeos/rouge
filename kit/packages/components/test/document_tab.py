#!/usr/bin/env python3
"""Tab in the text of a document (T791), in test/app/documentTab.tsx, with the session's own keyboard:

- Tab types a tab at the caret and over a selection, and undo takes it back with the typing;
- Control-Tab goes on to the next control and shows its ring, Shift-Tab and Shift-Control-Tab go
  back to the title, none of them writes anything, and the caret stays where it was;
- the title keeps Tab as every field has it;
- the way out is in the text's description, for a screen reader;
- `.alone.*`: the text is the only thing in its window that takes the keyboard. Control-Tab stays in
  it and writes nothing, and after Escape Tab comes back to it: no key leaves a person stuck.

Linux, in the shard's session:

    python3 packages/components/test/document_tab.py
"""
import os, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from behaviour import check, click, failures, focused, key, node, typed, wait_for  # noqa: E402
from kitapp import App  # noqa: E402
import rings  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "documentTab.mjs")
START = "Milk\nBread"


def start(n, **env):
    # The frame recorder runs only with something to watch.
    a = App(bundle=BUNDLE, size="420x360", n=n, painter="cpu", cwd=KIT, env={"KIT_WATCH_DRAWN": "after", **env})
    a.wait_first_frame(30)
    a.wait_sockets()
    a.inspect.idle(5)
    return a


def text(a, want):
    """The text once it is `want`, or as it is after about two seconds."""
    wait_for(lambda: node(a, "text").get("value") == want)
    return node(a, "text").get("value")


def goes(a, keys, want):
    """What has the focus after `keys`, once it is `want`."""
    key(keys)
    wait_for(lambda: focused(a) == [want])
    return focused(a)


def with_others(a):
    said = node(a, "text").get("description")
    check("document-tab.described", said == "Press Control-Tab to leave the text.", said)

    click(a, "text")
    key("ctrl+End")
    typed("ab")
    key("Tab")
    typed("c")
    got = text(a, START + "ab\tc")
    check("document-tab.typed-at-the-caret", got == START + "ab\tc" and focused(a) == ["text"], {"text": got, "focus": focused(a)})
    seen = [got]
    while seen[-1] != START and len(seen) < 5:
        key("ctrl+z")
        seen.append(node(a, "text").get("value"))
    check("document-tab.undone", seen[-1] == START, seen)
    key("shift+Home", "Tab")
    got = text(a, "Milk\n\t")
    check("document-tab.over-a-selection", got == "Milk\n\t", got)

    # One place from the end, so that a caret that moved would show.
    key("Left")
    got = goes(a, "ctrl+Tab", "after")
    check("document-tab.control-tab.goes-on", got == ["after"] and node(a, "text").get("value") == "Milk\n\t", {"focus": got, "text": node(a, "text").get("value")})
    got = goes(a, "shift+Tab", "text")
    typed("x")
    now = text(a, "Milk\nx\t")
    check("document-tab.back-at-its-caret", got == ["text"] and now == "Milk\nx\t", {"focus": got, "text": now})
    for name, keys in (("shift-tab", "shift+Tab"), ("shift-control-tab", "ctrl+shift+Tab")):
        got = goes(a, keys, "title")
        there = goes(a, "Tab", "text")
        now = (node(a, "title").get("value"), node(a, "text").get("value"))
        check(f"document-tab.{name}.goes-back", got == ["title"] and there == ["text"] and now == ("Groceries", "Milk\nx\t"), {"focus": got, "then, with Tab": there, "title and text": now})

    # Straight after a press, which shows no ring: an arrow or a Tab before it would have shown it.
    click(a, "text")
    frames, _ = rings.recorded(a, lambda: key("ctrl+Tab"))
    shown = [[e["id"] for e in f.get("focusVisible") or []] for f in frames]
    check("document-tab.control-tab.shows-the-focus", focused(a) == ["after"] and shown[-1:] == [["after"]], {"focus": focused(a), "rings in each frame": shown})


def alone(a):
    click(a, "text")
    key("ctrl+End", "ctrl+Tab", "ctrl+shift+Tab")
    typed("s")
    got = text(a, START + "s")
    check("document-tab.alone.control-tab-stays", got == START + "s" and focused(a) == ["text"], {"text": got, "focus": focused(a)})
    key("Escape")
    left = wait_for(lambda: focused(a) == [])
    got = goes(a, "Tab", "text")
    now = node(a, "text").get("value")
    check("document-tab.alone.escape-then-tab", left and got == ["text"] and now == START + "s", {"left": left, "focus": got, "text": now})


def main():
    if not os.path.exists(BUNDLE):
        check("document-tab.app", False, f"no bundle at {os.path.relpath(BUNDLE, KIT)} (its part builds it)")
        return len(failures)
    for n, (run, env) in enumerate(((with_others, {}), (alone, {"DOCUMENT_ALONE": "1"}))):
        a = start(n, **env)
        try:
            run(a)
        finally:
            a.stop()
    print(f"\n{len(failures)} failures" + (f": {', '.join(failures)}" if failures else ""))
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
