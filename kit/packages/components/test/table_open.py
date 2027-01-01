#!/usr/bin/env python3
"""Opening a row of a table (`onOpen`, src/table.tsx), in the file chooser of test/app/tableOpen.tsx:
a folder and a link to a folder are entered, a file is chosen, a link to a file is disabled. The link to
a folder is absent (`isAbsent`, T772): all that is held of it here holds of a row that is only paler.

- the pointer: a press selects, a double press opens;
- the keyboard: the arrows reach the link to a folder and pass the disabled row over, and Return,
  which a table does not take, presses the window's default button; Select All leaves the disabled
  row out;
- an assistive client on Linux, over AT-SPI: a row's press selects it and opens nothing, as does
  asking the table to select the row, which the platform sends as the same press; asked to take a
  row out, the table refuses and changes nothing; the row's action named Open opens it. Rows say
  whether they can be selected and are, and a disabled row says so and offers nothing;
- a table that opens some of its rows (`isOpenable`, T1001): the others are selected as before, by
  the pointer and by a client, a double press opens nothing there, and they are not offered Open. A
  row whose answer changes under its key gains and loses the action;
- one run of quick presses opens once, however long it is; two runs with a pause between them open
  twice; a run that began on another row opens nothing;
- the plain List under the table: a double press opens, once for a run of four; Return is the
  window's; a row that does not open is selected and offers no Open; over AT-SPI, Open by name;
  with two rows selected a double press opens the one pressed;
- while a name is edited, a client's Open changes nothing: not the draft, the field's focus or the
  selection. After it, the same action opens once.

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
from checks import check, failures  # noqa: E402
from driving import centre, click, key, modclick, typed, wait_for  # noqa: E402
from reading import out  # noqa: E402
from kitapp import App, pointer  # noqa: E402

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
    named = lambda word: next((n for name, n in rows.items() if name.startswith(word) and n["role"] == "90"), None)
    names = lambda n: re.findall(r"\('([^']*)', '[^']*', '[^']*'\)", c.call(n["path"], f"{ACTION}.GetActions")) if n else None
    projects, report, old = named("Projects"), named("report"), named("old")
    # One row selected, another than those asked for below.
    click(a, "v-music")
    before = becomes(a, selected="music")

    c.call(report["path"], f"{ACTION}.DoAction", "0")
    s = becomes(a, selected="report")
    check("table-open.client-press-selects", s == {**before, "selected": "report"}, s)

    # Asked to select a row: granted, it is selected alone, and nothing opens. The header may count
    # as a row, so the row's place is the one that selects it.
    table = next((n for n in c.walk() if n["name"] == "Files" and "Table" in n["ifaces"]), None)
    ask = lambda method, index: table and c.call(table["path"], f"org.a11y.atspi.Table.{method}", str(index))
    seen, place = {}, None
    for index in range(4):
        seen[index] = [ask("AddRowSelection", index), becomes(a, selected="projects")["selected"]]
        if seen[index][1] == "projects":
            place = index
            break
    s = state(a)
    check("table-open.client-selects-a-row", place is not None and "true" in seen[place][0], seen)
    check("table-open.client-select-opens-nothing", place is not None and s["entered"] == before["entered"] and s["chosen"] == before["chosen"], s)
    # Asked to take it out, alone and among others: refused, and never the press that would select it
    # alone or open it.
    alone = [ask("RemoveRowSelection", place or 0), (time.sleep(0.5), state(a))[1]]
    click(a, "v-report"), key("ctrl+a")
    several = becomes(a, selected="music,projects,report,notes")
    among = [ask("RemoveRowSelection", place or 0), (time.sleep(0.5), state(a))[1]]
    check("table-open.client-deselect-is-no-press", place is not None and alone[1] == s and among[1] == several and several["selected"].count(",") == 3,
          {"alone": alone, "among": among})
    # Read again with one row selected. AT-SPI's states: enabled 8, selectable 22, selected 23, sensitive 24.
    click(a, "v-report")
    becomes(a, selected="report")
    rows = {n["name"]: n for n in c.walk() if n["name"] in rows}
    projects, report, old = named("Projects"), named("report"), named("old")
    said = {n["name"]: [n["states"], names(n)] for n in (projects, report, old) if n}
    has = lambda n, *want: [w in n["states"] for w in want]
    check("table-open.client-hears-what-can-be-selected", has(projects, 22, 23) == [True, False] and has(report, 22, 23) == [True, True], said)
    check("table-open.client-hears-a-disabled-row", bool(old) and has(old, 8, 24, 22) == [False] * 3 and has(projects, 8, 24) == [True, True], said)
    check("table-open.client-actions", names(projects) == ["click", "Open"] and names(report) == ["Open"] and not names(old), said)

    at = (names(projects) or []).index("Open") if "Open" in (names(projects) or []) else None
    if at is not None:
        c.call(projects["path"], f"{ACTION}.DoAction", str(at))
    s = becomes(a, selected="projects", entered=f"{before['entered']},projects")
    check("table-open.client-opens-by-name", s == {**before, "selected": "projects", "entered": f"{before['entered']},projects"}, {"actions": names(projects), **s})


def openable(a):
    c = Client(a.p.pid)
    time.sleep(1.0)

    def row(word):
        return next((n for n in c.walk() if n["name"].startswith(word) and n["role"] == "90"), None)

    def names(word):
        n = row(word)
        return re.findall(r"\('([^']*)', '[^']*', '[^']*'\)", c.call(n["path"], f"{ACTION}.GetActions")) if n else None

    def invoke(word, name):
        offered = names(word) or []
        return name in offered and c.call(row(word)["path"], f"{ACTION}.DoAction", str(offered.index(name)))

    def after(press):
        a.inspect.act(press)
        a.inspect.idle(5)
        time.sleep(0.3)

    # The table opens folders alone. A file is still selected, by a press and by a client's.
    click(a, "v-notes")
    before = becomes(a, selected="notes")
    after("do-places")
    said = {w: names(w) for w in ("Music", "Projects", "report", "notes", "old")}
    check("table-open.some-rows-open", said == {"Music": ["click", "Open"], "Projects": ["click", "Open"], "report": ["click"], "notes": [], "old": []}, said)
    invoke("report", "click")
    s = becomes(a, selected="report")
    check("table-open.a-client-selects-a-row-that-does-not-open", s == {**before, "selected": "report"}, s)
    time.sleep(0.8)  # past the double press's interval
    click(a, "v-notes"), click(a, "v-notes")
    time.sleep(0.4)
    s = state(a)
    check("table-open.a-double-press-there-only-selects", s == before, s)
    time.sleep(0.8)
    click(a, "v-projects"), click(a, "v-projects")
    s = becomes(a, selected="projects", entered=f"{before['entered']},projects")
    check("table-open.a-double-press-opens-the-others", s == {**before, "selected": "projects", "entered": f"{before['entered']},projects"}, s)

    # The same row, under the same key, stops opening and opens again.
    after("do-not-music")
    without = names("Music")
    after("do-places")
    check("table-open.a-row-gains-and-loses-open", [without, names("Music"), names("Projects")] == [["click"], ["click", "Open"], ["Open"]],
          {"without": without, "again": names("Music"), "projects, selected": names("Projects")})

    # A name is edited: Open on another row is refused, and the edit goes on.
    after("do-rename")
    typed("x")
    draft = wait_for(lambda: out(a, "draft"))
    before = state(a)
    asked = invoke("Music", "Open")
    time.sleep(0.5)
    s, kept = state(a), out(a, "draft")
    typed("y")
    grown = wait_for(lambda: out(a, "draft") != kept and out(a, "draft"))
    check("table-open.an-edit-is-kept", bool(asked) and "x" in (draft or "") and s == before and kept == draft and grown == kept + "y",
          {"asked": asked, "before": before, "after": s, "draft": [draft, kept, grown]})
    key("Escape")
    wait_for(lambda: not out(a, "draft"))
    invoke("Music", "Open")
    s = becomes(a, selected="music", entered=f"{before['entered']},music")
    check("table-open.opens-once-after-the-edit", s == {**before, "selected": "music", "entered": f"{before['entered']},music"}, s)


def quick(a, *ids):
    """A press on each of these rows in turn, as quickly as the pointer can, after a pause that ends
    the run before."""
    places = [centre(a, id) for id in ids]
    time.sleep(1.2)  # past the double press's interval
    for x, y in places:
        pointer("move", int(x), int(y))
        pointer("click")
    time.sleep(0.6)
    a.inspect.idle(5)


def runs(a):
    click(a, "v-report")
    before = becomes(a, selected="report")["entered"]
    entered = lambda times: ",".join([before] + ["projects"] * times)
    quick(a, "v-projects", "v-projects", "v-projects", "v-projects")
    s = state(a)
    check("table-open.four-quick-presses-open-once", s["entered"] == entered(1), {**s, "before": before})
    before = s["entered"]
    quick(a, "v-projects", "v-projects")
    quick(a, "v-projects", "v-projects")
    s = state(a)
    check("table-open.two-double-presses-open-twice", s["entered"] == entered(2), {**s, "before": before})
    before = s["entered"]
    quick(a, "v-music", "v-projects")
    s = state(a)
    check("table-open.a-press-of-another-row-is-no-double-press", s["entered"] == before and s["selected"] == "projects", {**s, "before": before})


def places(a):
    """The plain List under the table (`onOpen`, src/list.tsx)."""
    c = Client(a.p.pid)
    time.sleep(1.0)
    now = lambda: {"selected": out(a, "places"), "visited": out(a, "visited")}

    def settled(**want):
        wait_for(lambda: all(now()[k] == v for k, v in want.items()))
        return now()

    click(a, "l-albums")
    s = settled(selected="albums")
    check("table-open.list.press-selects", s == {"selected": "albums", "visited": ""}, s)
    quick(a, "l-albums", "l-albums")
    s = settled(visited="albums")
    check("table-open.list.double-press-opens", s["visited"] == "albums", s)
    quick(a, "l-books", "l-books", "l-books", "l-books")
    s = now()
    check("table-open.list.four-quick-presses-open-once", s == {"selected": "books", "visited": "albums,books"}, s)
    quick(a, "l-letter", "l-letter")
    s = now()
    check("table-open.list.a-row-that-does-not-open-is-only-selected", s == {"selected": "letter", "visited": "albums,books"}, s)

    # Return with a row chosen presses the window's default button, and the list opens nothing.
    click(a, "v-projects")
    becomes(a, selected="projects")
    click(a, "l-albums")
    settled(selected="albums")
    entered = state(a)["entered"]
    key("Return")
    s = becomes(a, entered=f"{entered},projects")
    check("table-open.list.return-is-the-windows", s["entered"] == f"{entered},projects" and out(a, "visited") == "albums,books", {**s, **now()})

    row = lambda name: next((n for n in c.walk() if n["name"] == name and "Action" in n["ifaces"]), None)

    def names(name):
        n = row(name)
        return re.findall(r"\('([^']*)', '[^']*', '[^']*'\)", c.call(n["path"], f"{ACTION}.GetActions")) if n else None

    said = {name: names(name) for name in ("Albums", "Books", "Letter")}
    offers = {name: "Open" in (actions or []) for name, actions in said.items()}
    check("table-open.list.client-actions", offers == {"Albums": True, "Books": True, "Letter": False} and said["Letter"] is not None, said)
    if offers["Books"]:
        c.call(row("Books")["path"], f"{ACTION}.DoAction", str(said["Books"].index("Open")))
    s = settled(selected="books", visited="albums,books,books")
    check("table-open.list.client-opens-by-name", s == {"selected": "books", "visited": "albums,books,books"}, s)

    click(a, "l-albums")
    settled(selected="albums")
    time.sleep(1.2)
    modclick(a, "l-books", "ctrl")
    both = settled(selected="albums,books")
    quick(a, "l-books", "l-books")
    s = now()
    check("table-open.list.a-double-press-among-several-opens-the-one-pressed",
          both["selected"] == "albums,books" and s == {"selected": "books", "visited": "albums,books,books,books"}, {"both": both, **s})


def main():
    if not os.path.exists(BUNDLE):
        check("table-open.app", False, f"no bundle at {os.path.relpath(BUNDLE, KIT)} (its part builds it)")
        return len(failures)
    assistive(True)
    a = App(bundle=BUNDLE, size="460x560", n=0, painter="cpu", cwd=KIT)
    try:
        a.wait_first_frame(30)
        a.wait_sockets()
        a.inspect.idle(5)
        for part in (pointer_and_keys, client, openable, runs, places):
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
