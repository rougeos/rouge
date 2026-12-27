#!/usr/bin/env python3
"""What VoiceOver needs from a list, a table and a sidebar on macOS (T1084), read from outside the app
through the system's accessibility interface (macrows.swift), in test/app/focusring.tsx. No screen
reader runs here: each check is of what VoiceOver was heard to need.

For each of `list`, `table` and `sidebar`, under `os.mac.reader-rows`:
- `.rows`: its rows are its own children, with no group or scroll area in between, where VoiceOver
  stops on the way in. A sidebar's row starts with its name and not with its icon, which is read as
  "image". A list's row holds nothing and has no words for its role: VoiceOver says its name alone.
  Each names its columns, without which VoiceOver does not say the rows. A table's header is no row
  but a group, as in the system's own: VoiceOver's command for the headers goes to no other. A column
  that sorts is told there as a button that sorts, as the system's own tables tell theirs (T1213).
- `.arrows`: an arrow key selects the next row, and the notification VoiceOver follows is told.
- `.press`: a press from a screen reader selects the row, in a table by its cell.

For the list, the table and the sidebar of test/app/longLists.tsx, 12,000 rows, 12,000 and 60 (T1121):
- `.long`: a client that goes by the index each row states, and asks each to scroll into view, comes to
  every row in turn, on to the last and back, while no more than MOST_ROWS are told at once. The count
  of rows is the true one. The first 60 rows and the last 60. A row begins with its name, though a
  sidebar's has no icon here. With `--whole`, every row of the list, down and back, in some minutes:
  `list.whole`.

For test/app/chosenResult.tsx, a field with its results under it, as the launcher is made (T1122):
- `.chosen`: an arrow key that chooses the next result says that the result has the focus, which is what
  VoiceOver follows, while the field keeps the app's.

    KIT_ADDON=… python3 packages/components/test/reader_rows_mac.py   # after building the bundles

Exit status: 1 with a failure, 2 when a check could not be judged, else 0."""
import functools, json, os, subprocess, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from mac_input import Stopped, main  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "focusring.mjs")
LONG_BUNDLE = os.path.join(HERE, "app", "dist", "longLists.mjs")
ROWS = ["Alpha", "Bravo", "Charlie", "Delta"]
CHOSEN_BUNDLE = os.path.join(HERE, "app", "dist", "chosenResult.mjs")
UP, DOWN = 126, 125
TOLD = "AXSelectedRowsChanged"
# The element's id and name, its role and how many columns it names.
KINDS = {
    "list": ("fl-accent", "Accent list", "AXOutline", 1),
    "table": ("ft-accent", "Accent table", "AXTable", 1),
    "sidebar": ("fs-accent", "Accent sidebar", "AXOutline", 1),
}
NAMES = [f"{kind}.{what}" for kind in KINDS for what in ("rows", "arrows", "press")]
LONG = {"list": 12000, "table": 12000, "sidebar": 60}
# The most rows that may be told at once: those in a view of 560 pt, and a few past each edge.
MOST_ROWS = 40
WHOLE = "--whole" in sys.argv
WORK = tempfile.TemporaryDirectory(prefix="rr-")


@functools.cache
def tool():
    path = os.path.join(WORK.name, "macrows")
    built = subprocess.run(["swiftc", "-O", "-o", path, os.path.join(HERE, "macrows.swift")], capture_output=True, text=True)
    if built.returncode != 0:
        raise RuntimeError(f"macrows.swift does not compile: {built.stderr[-3000:]}")
    return path


def command(w, what, name, *more):
    return [tool(), str(w.app.p.pid), what, name, *map(str, more)]


def reader(w, *args, seconds=60):
    # The app builds its tree when it is first asked for, so the first answer may lack the element.
    end = time.time() + 10
    while True:
        r = subprocess.run(command(w, *args), capture_output=True, text=True, timeout=seconds)
        if r.returncode != 4 or time.time() > end:
            break
        time.sleep(0.2)
    if r.returncode == 3:
        raise Stopped("the system does not let this check read other apps", {})
    if r.returncode != 0:
        raise RuntimeError(f"macrows {args}: exit {r.returncode} {r.stdout[-300:]} {r.stderr[-300:]}")
    return r.stdout.strip()


def ask_long(w, verdict):
    for kind, rows in LONG.items():
        name = f"Long {kind}"
        # VoiceOver reads a row by the first thing in it. These rows have no icon, which is told by nothing.
        told = [c for c in json.loads(reader(w, "read", name))["children"] if c["name"].startswith("Row ")]
        unsaid = [c for c in told if c.get("first", ["", c["name"]])[1] != c["name"]]
        far = min(rows, 60)

        def walk(row, steps):
            """From a row, so many further (or back): what was walked, and whether each was the next."""
            began = time.time()
            got = json.loads(reader(w, "walk", name, row - 1, steps, seconds=60 + abs(steps) / 10))
            got["s"] = round(time.time() - began, 1)
            want = [f"Row {row + (i if steps > 0 else -i)}" for i in range(abs(steps) + 1)]
            return got, got["names"] == want and got["most"] <= MOST_ROWS and got["count"] == rows

        def judge(what, *walks):
            verdict(f"{kind}.{what}", bool(told) and not unsaid and all(ok for _, ok in walks), [{"unsaid": unsaid[:2]}, *(
                {"walked": len(g["names"]), "to": g["names"][-1:], "most": g["most"], "count": g["count"], "s": g["s"], "right": ok} for g, ok in walks)])

        down = walk(1, far - 1)
        w.app.inspect.call("scroll", id=f"{kind}-list", y=10_000_000)
        w.app.inspect.idle(5)
        judge("long", down, walk(rows - 5, 5), walk(rows, 1 - far))
        if WHOLE and kind == "list":
            w.app.inspect.call("scroll", id=f"{kind}-list", y=0)
            w.app.inspect.idle(5)
            judge("whole", walk(1, rows - 1), walk(rows, 1 - rows))


def ask(w, verdict):
    def read(name):
        return json.loads(reader(w, "read", name))

    for kind, (id, name, role, columns) in KINDS.items():
        w.press(id)
        w.app.inspect.idle(5)
        seen = read(name)
        children = seen["children"]
        header = seen.get("header")  # its role and its first column's name, which is the group's too
        levels = [c for c in children if c["role"] in ("AXGroup", "AXScrollArea") and [c["role"], c["name"]] != header]
        rows = [c for c in children if c["name"] in ROWS]
        icons = [c for c in rows if c.get("first", [""])[0] == "AXImage"]
        is_counted = seen["rows"] == ROWS and header == (["AXGroup", "Name"] if kind == "table" else None)
        is_said = kind != "list" or all(c.get("words") == "" for c in rows)
        is_sorter = seen.get("headerCell") == (["AXButton", "AXSortButton"] if kind == "table" else None)
        verdict(f"{kind}.rows", seen["role"] == role and [c["name"] for c in rows] == ROWS and is_counted and is_said and is_sorter and not levels and not icons and seen.get("columns") == columns, seen)

        # The press above selected a row in the middle, so there is one above it.
        above = ROWS[ROWS.index(seen["selected"][0]) - 1]
        watch = subprocess.Popen(command(w, "watch", name, 3), stdout=subprocess.PIPE, text=True)
        ready = watch.stdout.readline().strip()
        w.post("key", UP)
        told = watch.communicate(timeout=20)[0].split()
        now = read(name)["selected"]
        verdict(f"{kind}.arrows", ready == "watching" and now == [above] and TOLD in told, {"selected": now, "want": above, "told": told, "watch": ready})

        other = next(r for r in ROWS if r not in now)
        answer = reader(w, "press", name, other)
        got = w.until(lambda: read(name)["selected"], lambda selected: selected == [other])
        verdict(f"{kind}.press", got == [other], {"pressed": other, "answer": answer, "selected": got})


def ask_chosen(w, verdict):
    w.press("field")
    reader(w, "read", "Results")  # the app builds its tree when it is first asked for
    watch = subprocess.Popen(command(w, "focus", "Results", 3), stdout=subprocess.PIPE, text=True)
    ready = watch.stdout.readline().strip()
    w.post("key", DOWN)
    told = watch.communicate(timeout=20)[0].splitlines()

    def focused(n):
        return ([n.get("id")] if "focused" in n.get("states", []) else []) + [i for c in n.get("children", []) for i in focused(c)]

    has = focused(w.app.inspect.call("tree"))
    verdict("chosen", ready == "watching" and told[-1:] == ["Bravo"] and has == ["field"], {"told": told, "focused": has, "watch": ready})


if __name__ == "__main__":
    main("os.mac.reader-rows", NAMES, BUNDLE, "760x460", ask)
    main("os.mac.reader-rows", ["chosen"], CHOSEN_BUNDLE, "700x400", ask_chosen)
    # The status of all three: the verdicts are counted together.
    sys.exit(main("os.mac.reader-rows", [f"{kind}.long" for kind in LONG] + ["list.whole"] * WHOLE, LONG_BUNDLE, "700x600", ask_long))
