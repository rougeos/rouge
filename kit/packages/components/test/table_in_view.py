#!/usr/bin/env python3
"""What a table tells its app about the rows in view (T642; src/table.tsx, `onRowsInView`), in the
table of test/app/tableInView.tsx: 1,000 rows of 24 pt.

What is told is held against what is drawn: the rows whose boxes, in the inspect tree, meet the
list's. Every one of them is told, in the order drawn, with at most two more just outside.

- at opening; scrolled, also to where only the end of the first row shows under the header; at the
  list's end; made taller and back;
- the same place with other keys under it: a sort, and another folder from the start of one to the
  start of the other;
- another folder from far down the first: no report names a row the new folder does not show;
- no rows (`[]`), and rows again;
- never the same keys twice in a row; nothing while nothing changes (at rest, the app rendering
  again, a new array of the same rows, a selection that does not scroll);
- a glide: at most one report a range the core sent, the last one what is drawn at its end;
- a click selects and the arrows move the selection and keep it in view, each new row told.

Linux, in the shard's session:

    python3 packages/components/test/table_in_view.py
"""
import os, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from checks import check, failures  # noqa: E402
from driving import click, key  # noqa: E402
from behaviour import node, out, walk  # noqa: E402
from kitapp import App  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "tableInView.mjs")
ROW = 24


def drawn(a):
    """The keys of the rows drawn at least partly in view, from the top."""
    n = node(a, "v-list")
    _, top, _, height = n["bounds"]
    rows = [(r["bounds"][1], r["id"][len("v-"):]) for r in walk(n) if r.get("role") == "row" and r.get("bounds")]
    return [k for y, k in sorted(rows) if y + ROW > top + 0.5 and y < top + height - 0.5]


def told(a):
    v = out(a, "keys")
    return v.split(",") if v else []


def count(a):
    return int(out(a, "count"))


def ends(a):
    return (out(a, "ends") or "").split(",")


def covers(keys, rows):
    """Whether `keys` holds `rows` as one run, with at most two more around it."""
    if not rows:
        return keys == []
    if rows[0] not in keys:
        return False
    i = keys.index(rows[0])
    return keys[i:i + len(rows)] == rows and len(keys) - len(rows) <= 2


def settle(a):
    a.inspect.idle(5)
    time.sleep(0.4)


def judge(a, name, more=True, seen=None):
    """What is told is what is drawn."""
    settle(a)
    keys, rows = told(a), drawn(a)
    check(f"table-in-view.{name}", covers(keys, rows) and bool(rows) and more, {"told": keys, "drawn": rows, **(seen or {})})
    return keys


def scroll(a, y, **kw):
    a.inspect.call("scroll", id="v-list", y=y, **kw)


def main():
    if not os.path.exists(BUNDLE):
        check("table-in-view.app", False, f"no bundle at {os.path.relpath(BUNDLE, KIT)} (its part builds it)")
        return len(failures)
    a = App(bundle=BUNDLE, size="700x620", n=0, painter="cpu", cwd=KIT)
    try:
        a.wait_first_frame(30)
        a.wait_sockets()
        settle(a)
        judge(a, "opens", count(a) == 1, {"reports": count(a)})

        # Nothing changes: nothing is told.
        n = count(a)
        for what, act in (("at-rest", lambda: time.sleep(1)), ("app-renders", lambda: a.inspect.act("do-render")), ("same-rows-again", lambda: a.inspect.act("do-copy"))):
            for _ in range(3):
                act()
                settle(a)
            check(f"table-in-view.nothing-told.{what}", count(a) == n, {"before": n, "after": count(a)})

        # The same place, other keys under it.
        before = told(a)
        a.inspect.act("do-sort")
        keys = judge(a, "sorted")
        check("table-in-view.sorted.other-keys", keys[:1] == ["a999"] and keys != before, {"before": before, "after": keys})
        a.inspect.act("do-sort")
        judge(a, "sorted-back")
        n = count(a)
        a.inspect.act("do-folder")
        keys = judge(a, "folder-at-start")
        check("table-in-view.folder-at-start.told-once", keys[:1] == ["b0"] and count(a) == n + 1, {"keys": keys, "reports": count(a) - n})
        a.inspect.act("do-folder")
        judge(a, "folder-back")

        # Scrolled. Row i is drawn from 8 + 24 i: at 24 * 100 + 4 the last 4 pt of row 99 show.
        scroll(a, 2404)
        keys = judge(a, "scrolled")
        check("table-in-view.scrolled.end-of-a-row", drawn(a)[:1] == ["a99"] and "a99" in keys, {"drawn": drawn(a)[:2], "told": keys[:2]})
        scroll(a, 2412)
        judge(a, "scrolled-a-little")
        n = len(told(a))
        a.inspect.act("do-height")
        keys = judge(a, "taller")
        check("table-in-view.taller.more", len(keys) > n, {"before": n, "after": len(keys)})
        a.inspect.act("do-height")
        judge(a, "shorter")
        a.inspect.act("do-sort")
        judge(a, "sorted-while-scrolled")
        a.inspect.act("do-sort")
        settle(a)

        # Another folder, from far down: at its start, and only rows it shows are ever told.
        n = count(a)
        a.inspect.act("do-folder")
        judge(a, "folder-from-far-down")
        since = ends(a)[n:]
        most = max(int(e.split(":")[1][1:]) for e in since)
        check("table-in-view.folder-from-far-down.no-row-out-of-view", all(e.startswith("b0:") for e in since) and most <= len(drawn(a)) + 1, {"reports": since, "drawn": drawn(a)})
        a.inspect.act("do-folder")
        settle(a)

        a.inspect.act("do-empty")
        settle(a)
        check("table-in-view.no-rows", told(a) == [] and ends(a)[-1] == "none", {"told": told(a), "last": ends(a)[-1]})
        a.inspect.act("do-empty")
        judge(a, "rows-again")
        scroll(a, 1e7)
        keys = judge(a, "end")
        check("table-in-view.end.last-row", keys[-1:] == ["a999"], keys[-2:])
        scroll(a, 0)
        settle(a)

        # A glide over 300 rows: a report at most for each range the core sent.
        n = count(a)
        a.inspect.call("lists", record=True)
        scroll(a, 300 * ROW, glide=600)
        time.sleep(1)
        settle(a)
        ranges = len(a.inspect.call("lists", record=False).get("ranges", []))
        judge(a, "glide", 2 < count(a) - n <= ranges, {"reports": count(a) - n, "ranges": ranges})
        scroll(a, 0)
        settle(a)

        # Selection and the keyboard, as without it.
        n = count(a)
        click(a, "v-a2")
        check("table-in-view.click-selects", out(a, "selected") == "a2" and count(a) == n, {"selected": out(a, "selected"), "reports": count(a) - n})
        steps = []
        for i in range(3, 14):
            key("Down")
            settle(a)
            steps.append((out(a, "selected"), f"a{i}" in drawn(a), f"a{i}" in told(a)))
        check("table-in-view.arrows", steps == [(f"a{i}", True, True) for i in range(3, 14)], steps)
        judge(a, "after-arrows", count(a) > n, {"reports": count(a) - n})
        check("table-in-view.never-twice", out(a, "repeats") == "0", {"repeats": out(a, "repeats"), "reports": count(a)})
    finally:
        a.stop()
    print(f"{len(failures)} failures", flush=True)
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
