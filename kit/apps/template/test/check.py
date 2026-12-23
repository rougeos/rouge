#!/usr/bin/env python3
"""The app's behaviour check: it is started as it ships (the command line of its package.json's
`start` script, from its own folder, so from its own declaration), in a headless session, and
read back through the inspect interface while real keys and pointer presses drive it.

- it opens: the compositor knows it by the id and name its declaration gives, and its frame fills
  the window;
- it starts with no notes;
- a note typed into the field is added by Return, another by Add, newest first, and the field
  empties;
- the note selected is removed by Remove.

Linux, after `npm run build` in the app's folder, inside a session
(`eval "$(kit/tests/lib/session.sh start 1)"`):

    python3 test/check.py

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import json, os, shlex, subprocess, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
APP = os.path.dirname(HERE)
# The checks' names start with the app's folder's name.
PART = os.path.basename(APP)
# The framework's folder (kit/), which holds the test library: the nearest folder above the app
# that is it (an app inside kit/) or has it as kit/ (an app of the repository's apps/, beside it).
KIT, at = None, APP
while KIT is None:
    KIT = next((k for k in (at, os.path.join(at, "kit")) if os.path.exists(os.path.join(k, "tests", "lib", "kitapp.py"))), None)
    if KIT is None and os.path.dirname(at) == at:
        sys.exit("check.py: no framework folder (kit/) above the app")
    at = os.path.dirname(at)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.insert(0, os.path.join(KIT, "packages", "components", "test"))
from kitapp import App, find  # noqa: E402
from checks import check, failures  # noqa: E402
from driving import click, key, typed, wait_for  # noqa: E402
from behaviour import walk  # noqa: E402


def start_args():
    """The `start` script's options after the bundle, as shipped. The window's size is the
    declaration's (`kit.size`), as the shipped start reads it: kitapp's App is given no `--size`."""
    args = shlex.split(json.load(open(os.path.join(APP, "package.json")))["scripts"]["start"])
    return args[args.index("--bundle") + 2:]


def view_of(pid):
    stack = [json.loads(subprocess.run(["swaymsg", "-t", "get_tree"], capture_output=True, text=True, timeout=5).stdout)]
    while stack:
        n = stack.pop()
        if n.get("pid") == pid:
            return n
        stack += n.get("nodes", []) + n.get("floating_nodes", [])
    return {}


def main():
    decl = json.load(open(os.path.join(APP, "package.json")))["kit"]
    args = start_args()
    a = App(bundle=os.path.join(APP, "dist", "app.mjs"), size=None, cwd=APP, args=args)
    try:
        a.wait_first_frame()
        a.wait_sockets()
        a.inspect.idle(5)
        time.sleep(0.5)
        tree = a.tree()
        frame = next((n for n in walk(tree) if n.get("role") == "window"), {})
        tid = frame.get("id") or ""
        v = view_of(a.p.pid)
        w, h = decl.get("size", [1000, 760])
        check(f"{PART}.opens", v.get("app_id") == decl["id"] and v.get("name") == decl["name"] and frame.get("bounds") == [0, 0, w, h],
              {"app id": v.get("app_id"), "title": v.get("name"), "frame": [tid, frame.get("bounds")]})

        def notes():
            lst = find(a.tree(), f"{tid}-notes") or {}
            rows = [n for n in walk(lst) if n.get("role") == "option"]
            return [n.get("label") for n in sorted(rows, key=lambda n: n["bounds"][1])]

        def field():
            return (find(a.tree(), f"{tid}-field") or {}).get("value")

        check(f"{PART}.starts-empty", notes() == [] and find(a.tree(), f"{tid}-notes-empty") is not None, {"notes": notes()})

        click(a, f"{tid}-field")
        typed("Buy bread")
        key("Return")
        first = wait_for(lambda: notes() == ["Buy bread"] and notes())
        check(f"{PART}.return-adds", first == ["Buy bread"] and not field(), {"notes": notes(), "field": field()})

        click(a, f"{tid}-field")
        typed("Call the plumber")
        click(a, f"{tid}-add")
        both = wait_for(lambda: len(notes()) == 2 and notes())
        check(f"{PART}.add-adds-newest-first", both == ["Call the plumber", "Buy bread"] and not field(), {"notes": notes(), "field": field()})

        rows = sorted([n for n in walk(find(a.tree(), f"{tid}-notes") or {}) if n.get("role") == "option"], key=lambda n: n["bounds"][1])
        if rows:
            click(a, rows[0]["id"])
            click(a, f"{tid}-remove")
        left = wait_for(lambda: notes() == ["Buy bread"] and notes())
        check(f"{PART}.remove-removes-selected", len(rows) == 2 and left == ["Buy bread"], {"notes": notes(), "before": len(rows)})
    finally:
        a.stop()
    print(f"{len(failures)} failures", flush=True)
    sys.exit(len(failures))


if __name__ == "__main__":
    main()
