#!/usr/bin/env python3
"""What VoiceOver needs from a list, a table and a sidebar on macOS (T1084), read from outside the app
through the system's accessibility interface (macrows.swift), in test/app/focusring.tsx. No screen
reader runs here: each check is of what VoiceOver was heard to need.

For each of `list`, `table` and `sidebar`, under `os.mac.reader-rows`:
- `.rows`: its rows are its own children, with no group or scroll area in between, where VoiceOver
  stops on the way in. A sidebar's row starts with its name and not with its icon, which is read as
  "image". A table and a sidebar name their columns, without which VoiceOver does not say their rows.
- `.arrows`: an arrow key selects the next row, and the notification VoiceOver follows is told: of its
  children in a list, of its rows in the other two.
- `.press`: a press from a screen reader selects the row, in a table by its cell.

    KIT_ADDON=… python3 packages/components/test/reader_rows_mac.py   # after building the bundle

Exit status: 1 with a failure, 2 when a check could not be judged, else 0."""
import json, os, subprocess, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from mac_input import Stopped, main  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "focusring.mjs")
ROWS = ["Alpha", "Bravo", "Charlie", "Delta"]
UP = 126
# The element's id and name, its role, the notification and how many columns it names.
KINDS = {
    "list": ("fl-accent", "Accent list", "AXList", "AXSelectedChildrenChanged", None),
    "table": ("ft-accent", "Accent table", "AXTable", "AXSelectedRowsChanged", 1),
    "sidebar": ("fs-accent", "Accent sidebar", "AXOutline", "AXSelectedRowsChanged", 1),
}
NAMES = [f"{kind}.{what}" for kind in KINDS for what in ("rows", "arrows", "press")]


def ask(w, verdict):
    with tempfile.TemporaryDirectory(prefix="rr-") as work:
        tool = os.path.join(work, "macrows")
        built = subprocess.run(["swiftc", "-O", "-o", tool, os.path.join(HERE, "macrows.swift")], capture_output=True, text=True)
        if built.returncode != 0:
            raise RuntimeError(f"macrows.swift does not compile: {built.stderr[-3000:]}")

        def command(what, name, *more):
            return [tool, str(w.app.p.pid), what, name, *map(str, more)]

        def reader(*args):
            # The app builds its tree when it is first asked for, so the first answer may lack the element.
            end = time.time() + 10
            while True:
                r = subprocess.run(command(*args), capture_output=True, text=True, timeout=30)
                if r.returncode != 4 or time.time() > end:
                    break
                time.sleep(0.2)
            if r.returncode == 3:
                raise Stopped("the system does not let this check read other apps", {})
            if r.returncode != 0:
                raise RuntimeError(f"macrows {args}: exit {r.returncode} {r.stdout[-300:]} {r.stderr[-300:]}")
            return r.stdout.strip()

        def read(name):
            return json.loads(reader("read", name))

        for kind, (id, name, role, notification, columns) in KINDS.items():
            w.press(id)
            w.app.inspect.idle(5)
            seen = read(name)
            children = seen["children"]
            levels = [c for c in children if c["role"] in ("AXGroup", "AXScrollArea")]
            rows = [c for c in children if c["name"] in ROWS]
            icons = [c for c in rows if c.get("first", [""])[0] == "AXImage"]
            verdict(f"{kind}.rows", seen["role"] == role and [c["name"] for c in rows] == ROWS and not levels and not icons and seen.get("columns") == columns, seen)

            # The press above selected a row in the middle, so there is one above it.
            above = ROWS[ROWS.index(seen["selected"][0]) - 1]
            watch = subprocess.Popen(command("watch", name, 3), stdout=subprocess.PIPE, text=True)
            ready = watch.stdout.readline().strip()
            w.post("key", UP)
            told = watch.communicate(timeout=20)[0].split()
            now = read(name)["selected"]
            verdict(f"{kind}.arrows", ready == "watching" and now == [above] and notification in told, {"selected": now, "want": above, "told": told, "watch": ready})

            other = next(r for r in ROWS if r not in now)
            answer = reader("press", name, other)
            got = w.until(lambda: read(name)["selected"], lambda selected: selected == [other])
            verdict(f"{kind}.press", got == [other], {"pressed": other, "answer": answer, "selected": got})


if __name__ == "__main__":
    sys.exit(main("os.mac.reader-rows", NAMES, BUNDLE, "760x460", ask))
