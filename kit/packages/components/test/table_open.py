#!/usr/bin/env python3
"""Opening a row of a table (`onOpen`, src/table.tsx), in the file chooser of test/app/tableOpen.tsx:
a folder and a link to a folder are entered, a file is chosen, a link to a file is disabled.

- the pointer: a press selects, a double press opens;
- the keyboard: the arrows reach the link to a folder and pass the disabled row over, and Return,
  which a table does not take, presses the window's default button; Select All leaves the disabled
  row out;
- an assistive client on Linux, over AT-SPI: a row's press selects it and opens nothing, as does
  asking the table to select the row, which the platform sends as the same press; the row's action
  named Open opens it. A disabled row has neither.

Linux, in the shard's session:

    python3 packages/components/test/table_open.py
"""
import os, re, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from assistive import assistive  # noqa: E402
from atspi import Client  # noqa: E402
from behaviour import check, click, failures, key, out, wait_for  # noqa: E402
from kitapp import App  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "tableOpen.mjs")
ACTION = "org.a11y.atspi.Action"


def state(a):
    return {k: out(a, k) for k in ("selected", "entered", "chosen")}


def becomes(a, **want):
    """The app's state once it has these values, or as it is after about two seconds."""
    wait_for(lambda: all(state(a)[k] == v for k, v in want.items()))
    return state(a)


def pointer_and_keys(a):
    click(a, "v-projects")
    s = becomes(a, selected="projects")
    check("table-open.press-selects", s["selected"] == "projects" and not s["entered"], s)
    time.sleep(0.8)  # past the double press's interval
    click(a, "v-projects"), click(a, "v-projects")
    s = becomes(a, entered="projects")
    check("table-open.double-press-opens", s["entered"] == "projects" and not s["chosen"], s)
    key("Up")
    s = becomes(a, selected="music")
    key("Down"), key("Return")
    s = becomes(a, entered="projects,projects")
    check("table-open.return-presses-the-default-button", s["selected"] == "projects" and s["entered"] == "projects,projects", s)
    key("Down"), key("Down"), key("Down")
    s = becomes(a, selected="notes")
    check("table-open.arrows-pass-a-disabled-row", s["selected"] == "notes", s)
    key("ctrl+a")
    s = becomes(a, selected="music,projects,report,notes")
    check("table-open.select-all-leaves-a-disabled-row", s["selected"] == "music,projects,report,notes", s)
    key("Return")
    time.sleep(0.4)
    s = state(a)
    check("table-open.a-link-is-never-chosen", s["entered"] == "projects,projects" and not s["chosen"], s)


def client(a):
    c = Client(a.p.pid)
    time.sleep(1.0)
    rows = {n["name"]: n for n in c.walk() if "folder" in n["name"] or "file" in n["name"]}
    print("rows", {k: [v["role"], v["ifaces"], c.call(v["path"], f"{ACTION}.GetActions")] for k, v in rows.items()}, flush=True)
    named = lambda word: next((n for name, n in rows.items() if name.startswith(word)), None)
    names = lambda n: re.findall(r"\('([^']*)', '[^']*', '[^']*'\)", c.call(n["path"], f"{ACTION}.GetActions")) if n else None
    projects, report, old = named("Projects"), named("report"), named("old")
    before = state(a)

    c.call(report["path"], f"{ACTION}.DoAction", "0")
    s = becomes(a, selected="report")
    check("table-open.client-press-selects", s == {**before, "selected": "report"}, s)

    # Asked to select a row, and to take a selected one out: each must be granted, and open nothing.
    table = next((n for n in c.walk() if n["name"] == "Files" and "Table" in n["ifaces"]), None)
    seen = {}
    for method, index in (("AddRowSelection", "1"), ("RemoveRowSelection", "1")):
        reply = table and c.call(table["path"], f"org.a11y.atspi.Table.{method}", index)
        time.sleep(0.5)
        seen[method] = [reply, state(a)["selected"]]
    s = state(a)
    check("table-open.client-selects-a-row", "true" in (seen["AddRowSelection"][0] or "") and "projects" in seen["AddRowSelection"][1], seen)
    check("table-open.client-select-opens-nothing", s["entered"] == before["entered"] and s["chosen"] == before["chosen"], {**s, **seen})
    said = {n["name"]: n["states"] for n in (projects, report, old) if n}
    check("table-open.client-hears-a-disabled-row", bool(old) and not {8, 24} & set(old["states"]) and {8, 24} <= set(projects["states"]), said)

    at = (names(projects) or []).index("Open") if "Open" in (names(projects) or []) else None
    if at is not None:
        c.call(projects["path"], f"{ACTION}.DoAction", str(at))
    s = becomes(a, selected="projects", entered=f"{before['entered']},projects")
    check("table-open.client-opens-by-name", s == {**before, "selected": "projects", "entered": f"{before['entered']},projects"}, {"actions": names(projects), **s})
    check("table-open.client-disabled-row-has-no-action", old is not None and not names(old), {"found": bool(old), "actions": names(old)})


def main():
    if not os.path.exists(BUNDLE):
        check("table-open.app", False, f"no bundle at {os.path.relpath(BUNDLE, KIT)} (its part builds it)")
        return len(failures)
    assistive(True)
    a = App(bundle=BUNDLE, size="460x340", n=0, painter="cpu", cwd=KIT)
    try:
        a.wait_first_frame(30)
        a.wait_sockets()
        a.inspect.idle(5)
        for part in (pointer_and_keys, client):
            try:
                part(a)
            except Exception as e:  # noqa: BLE001
                check(f"table-open.{part.__name__}", False, {"error": repr(e)[:800]})
    finally:
        a.stop()
        assistive(False)
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
