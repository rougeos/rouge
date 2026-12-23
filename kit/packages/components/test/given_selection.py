#!/usr/bin/env python3
"""A list whose selection its app gives (T763; src/selection.ts, `take`), in test/app/givenSelection.tsx:

- opened with a row selected, the first Down goes to the row after it, not to the list's first
  (List, Table, Sidebar; with two rows selected, from the last);
- the app selects another row: the next Up goes to the row before that one; Shift and Down extend
  the two rows it selected;
- focused from the keyboard before any arrow, the ring is on the selected row (List, Table): the
  list's inside changes and nothing around it does. With no row for the keyboard to be on, the
  renderer's own blue ring went around the list;
- an app that gives each selection back 150 ms late: four quick Downs move four rows.

Linux, in the shard's session:

    python3 packages/components/test/given_selection.py
"""
import os, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from checks import check, failures  # noqa: E402
from driving import key, wait_for  # noqa: E402
from behaviour import node, out  # noqa: E402
from kitapp import App  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "givenSelection.mjs")
AROUND = 6


def picture(a, id, path):
    """The list and what is around it."""
    from PIL import Image
    a.inspect.idle(3)
    time.sleep(0.2)
    x, y, w, h = node(a, id)["bounds"]
    a.inspect.call("snapshot", path=path, rect=[x - AROUND, y - AROUND, w + 2 * AROUND, h + 2 * AROUND])
    return Image.open(path).convert("RGB")


def changed(before, after):
    """The pixels that differ: (around the list, inside it)."""
    if before.size != after.size:
        return None
    p, q, around, inside = before.load(), after.load(), 0, 0
    for y in range(before.height):
        for x in range(before.width):
            if sum(abs(m - n) for m, n in zip(p[x, y], q[x, y])) > 24:
                if AROUND <= x < before.width - AROUND and AROUND <= y < before.height - AROUND:
                    inside += 1
                else:
                    around += 1
    return around, inside


def keyboard_to(a, id):
    """The keyboard's focus on `id`, with no arrow pressed in it."""
    a.action(id, "focus")
    key("shift+Tab", "Tab")
    a.inspect.idle(3)


def pressed(a, id, want, *names):
    keyboard_to(a, id)
    key(*names)
    wait_for(lambda: out(a, id) == want)
    return out(a, id)


def main():
    if not os.path.exists(BUNDLE):
        check("given-selection.app", False, f"no bundle at {os.path.relpath(BUNDLE, KIT)} (its part builds it)")
        return len(failures)
    a = App(bundle=BUNDLE, size="900x360", n=0, painter="cpu", cwd=KIT)
    try:
        a.wait_first_frame(30)
        a.wait_sockets()
        with tempfile.TemporaryDirectory() as tmp:
            for id in ("list", "table"):
                a.action("do-set", "focus")
                rest = picture(a, id, os.path.join(tmp, f"{id}-rest.png"))
                keyboard_to(a, id)
                seen = changed(rest, picture(a, id, os.path.join(tmp, f"{id}-keys.png")))
                check(f"given-selection.{id}.ring-on-the-row", seen is not None and seen[0] == 0 and seen[1] > 20, {"pixels_around": seen and seen[0], "pixels_inside": seen and seen[1]})
        for id, want in (("list", "r4"), ("table", "r4"), ("sidebar", "r4"), ("several", "r4")):
            got = pressed(a, id, want, "Down")
            check(f"given-selection.{id}.first-down", got == want, {"selected": got, "expect": want})
        a.inspect.act("do-set")
        wait_for(lambda: out(a, "list") == "r6")
        for id, want, name in (("list", "r5", "Up"), ("table", "r5", "Up"), ("sidebar", "r5", "Up"), ("several", "r1,r2,r3", "shift+Down")):
            got = pressed(a, id, want, name)
            check(f"given-selection.{id}.after-the-app", got == want, {"selected": got, "expect": want})
        got = pressed(a, "late", "r4", "Down", "Down", "Down", "Down")
        check("given-selection.late.no-step-lost", got == "r4", {"selected": got, "expect": "r4"})
    finally:
        a.stop()
    print(f"{len(failures)} failures", flush=True)
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
