"""What an assistive client on Linux reads and does over AT-SPI (T042). The renderer's bridge to
AT-SPI is what a screen reader meets, and the other accessibility checks read the renderer's own
tree through inspect, before that bridge. These go through it, with an assistive client marked as
reading (tests/lib/session.sh assistive on):

- `assistive.tree.controls`: the components test app (test/app/main.tsx) with "Hello" typed into
  its Name field. Every object's role, name, states and interfaces, and where it has them, a
  value's current, least and most, and a text with its caret. Compared with
  tests/data/a11y/controls.txt.
- `assistive.tree.tables`: the same for test/app/tables.tsx, whose table is sorted by its Name
  column. Compared with tests/data/a11y/tables.txt.
- `assistive.action.button`: the Press Me button's first action, invoked over AT-SPI, presses it
  (the app counts one press).
- `assistive.value.slider`: the Volume slider's value, set to 70 over AT-SPI, moves it (the app
  reads 70, and so does the client).
- `assistive.value.said`: the slider's value in words, a percentage here.
- `assistive.boxes.*`: no unnamed panel holds the slider; a named box is still read.
- `assistive.focus.tab`: Tab from the Name field puts the focus on the Search field, and the
  client is told, by a focused state change on that object.
- `assistive.opens.menu`, `.select`, `.row`: a menu's button and a select say that they open something, and
  those and a sidebar's row with rows inside say whether they are open (T2427). As each opens and closes, the
  client is told once each time. `assistive.opens.plain`: a button that opens nothing, and a row with nothing
  inside, say none of it, not that they are closed.
- `assistive.rows.list`, `.table`, `.sidebar`: test/app/longLists.tsx, 12,000 rows in the list and in
  the table, 60 in the sidebar (T1121). Only the rows near the view are told, never more than
  MOST_ROWS, and each says its true place and the true number of rows (`posinset`, `setsize`), the
  sidebar's headings and the table's header not counted. A client that scrolls the last row it is told
  into view is told the next ones, on to the last row of all, and back up the same way. The list
  itself states its size too, which Orca says on the way in (T1213).
- `assistive.grid`: ../desktop/apps/shell/test/app/launcherHeard.tsx, the launcher's panel over five made-up apps.
  Its grid is a table of one row and five columns, each tile a button in a cell, and an arrow key
  still tells the chosen tile as focused (T1213).
- `assistive.chosen`: test/app/chosenResult.tsx, a field with its results under it, as the launcher is
  made (T1122). An arrow key that chooses the next result tells that result as focused, which is what a
  reader says, while the field keeps the app's focus. A letter typed tells the field's text and then
  the new first result.
- `assistive.table`: the table in the same window, four rows under a header (T1122). It says that it
  has four rows, and an arrow key that selects the next row makes the table tell a change of its
  selection, which holds that row: without it Orca says nothing as the arrows move.
- `assistive.table.count`: test/app/rowCount.tsx, a table whose rows change. Each change of the count
  makes the table say that its attributes changed, after which its NRows is the new one; without that
  Orca goes on saying the count it first read. A change that keeps the count says nothing, and nor does
  scrolling 12,000 rows (`.scrolled`, T1226). Not covered: Orca drops a signal that repeats within
  0.1 s, so after two other counts that close together it can say the first.
- `assistive.table.places`: the same table: after rows come and go, at the end and above the others,
  every row says its own place and the size of the table as it is now (T1226).

A stored tree differs on any change of the renderer's accessibility or of its bridge. A renderer
move lists each difference and judges it before the file moves
(kit/patches/rune/README.md, step 4). KIT_A11Y_RECORD=1 writes the stored trees instead of
comparing them.

The stored trees are read in behaviour.sh's session, at scale 1, and are recorded through it,
never in a session of another scale: `KIT_A11Y_RECORD=1 bash packages/components/test/behaviour.sh
--only assistive`. At scale 2 the output is 960 by 540 pt, smaller than either window (720 by 960,
900 by 620), and the rows it cuts off read as not showing (T523: tables.txt was once recorded so,
and failed in the workflow). Either check refuses a session whose output is not at scale 1.

    python3 packages/components/test/assistive.py   # after building test/app

- `assistive.choice.table`, `.list`, `.grid`: test/app/readerChoice.tsx (T2623). Shift with an arrow,
  Command with a press and Select All say the row added or taken away and how many are chosen, once each.
  A plain arrow and a press on another row say nothing: the reader says that row. But in a list and a table
  the first arrow with nothing chosen says "1 chosen", as the reader stands on that row already, and the
  keyboard coming to the control with several chosen says how many (T2644).

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import difflib, json, os, re, subprocess, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.insert(0, HERE)
from atspi import Client, said  # noqa: E402
from kitapp import App, RUN  # noqa: E402
from checks import check, failures  # noqa: E402
from driving import chord, click, key, modclick, typed, wait_for  # noqa: E402
from reading import out  # noqa: E402

DATA = os.path.join(KIT, "tests", "data", "a11y")
BUTTON = 43
RESULTS = os.path.join(KIT, "tests", "results")
RECORD = os.environ.get("KIT_A11Y_RECORD") == "1"


def assistive(on):
    subprocess.run([os.path.join(KIT, "tests", "lib", "session.sh"), "assistive", "on" if on else "off"],
                   check=True, capture_output=True, timeout=10)


def output_scale():
    """The session's output scale, as sway reports it (None when it cannot be read)."""
    try:
        r = subprocess.run(["swaymsg", "-t", "get_outputs", "-r"], capture_output=True, text=True, timeout=10)
        return float(json.loads(r.stdout)[0]["scale"])
    except Exception:  # noqa: BLE001
        return None


def compare(name, lines):
    """The tree read against its stored copy (or stored, when recording)."""
    scale = output_scale()
    if scale is not None and scale != 1:
        check(f"assistive.tree.{name}", False, {"error": f"the session's output is at scale {scale:g}; the stored trees are read at scale 1 (behaviour.sh --only assistive)"})
        return
    os.makedirs(RESULTS, exist_ok=True)
    with open(os.path.join(RESULTS, f"a11y-{name}.txt"), "w") as f:
        f.write("\n".join(lines) + "\n")
    stored = os.path.join(DATA, f"{name}.txt")
    if RECORD:
        with open(stored, "w") as f:
            f.write("\n".join(lines) + "\n")
        print(f"recorded {stored} ({len(lines)} objects)", flush=True)
        return
    want = open(stored).read().splitlines() if os.path.exists(stored) else []
    diff = list(difflib.unified_diff(want, lines, "stored", "now", lineterm="", n=1))
    check(f"assistive.tree.{name}", bool(lines) and not diff, {"objects": len(lines), "stored": len(want), "diff": diff[:80]})


def controls():
    a = App(bundle=os.path.join(HERE, "app", "dist", "app.mjs"), size="720x960")
    try:
        a.wait_first_frame()
        a.wait_sockets()
        a.inspect.idle(5)
        click(a, "field")
        typed("Hello")
        a.inspect.idle(5)
        c = Client(a.p.pid)
        time.sleep(1.0)
        compare("controls", c.tree(details=True))

        # An action invoked from outside presses the button.
        b = c.find("Press Me")
        actions = b and c.call(b["path"], "org.a11y.atspi.Action.GetActions")
        done = b and c.call(b["path"], "org.a11y.atspi.Action.DoAction", "0")
        presses = wait_for(lambda: out(a, "presses") if out(a, "presses") == "1" else None)
        check("assistive.action.button", presses == "1",
              {"found": bool(b), "actions": actions, "reply": done, "presses": out(a, "presses")})

        # A value set from outside moves the slider.
        s = c.find("Volume")
        reply = None
        if s:
            try:
                reply = c.set_prop(s["path"], "Value", "CurrentValue", "<70.0>")
            except RuntimeError as e:
                reply = str(e)[:300]
        moved = wait_for(lambda: out(a, "slider") if out(a, "slider") == "70" else None)
        read = s and c.prop(s["path"], "Value", "CurrentValue")
        check("assistive.value.slider", moved == "70" and read and re.search(r"\b70(\.0+)?\b", read) is not None,
              {"found": bool(s), "reply": reply, "app": out(a, "slider"), "read": read})
        # A reader says words for the value, not the bare number: here the share, after the change.
        said = s and c.prop(s["path"], "Value", "Text")
        check("assistive.value.said", bool(said) and "'70%'" in said, {"text": said})

        # A box that only arranges is no object a reader meets; one with a name still is.
        walk, chain, above = c.walk(), [], []
        for n in walk:
            del chain[n["depth"]:]
            chain.append(n)
            if n["name"] == "Volume":
                above = chain[:-1]
        unnamed = [n for n in above if n["role"] in ("39", "panel") and not n["name"]]
        check("assistive.boxes.unnamed", bool(above) and not unnamed, {"above": [(n["role"], n["name"]) for n in above]})
        check("assistive.boxes.named", any(n["name"] == "Window Controls" for n in walk), {"objects": len(walk)})

        # Tab moves the focus to the next field, and the client hears it on that object.
        search = c.find("Search", role=79)  # the field (an entry); the icon button has that name too
        click(a, "field")
        with c.events() as ev:
            key("Tab")
            time.sleep(0.5)
        focused = [l for l in ev.lines if "StateChanged" in l and "'focused', 1" in l]
        at = [l.split(":", 1)[0] for l in focused]
        heard = [(lambda n: [n["role"], n["name"]])(c.node(p)) for p in at]
        check("assistive.focus.tab", bool(search) and search["path"] in at,
              {"search": search and search["path"], "focused_at": at, "focused": heard, "events": len(ev.lines)})
    finally:
        a.stop()


def tables():
    a = App(bundle=os.path.join(HERE, "app", "dist", "tables.mjs"), size="900x620")
    try:
        a.wait_first_frame()
        a.wait_sockets()
        a.inspect.idle(5)
        c = Client(a.p.pid)
        time.sleep(1.0)
        compare("tables", c.tree(details=True))
    finally:
        a.stop()


# States of AT-SPI (AtspiStateType): that something opens, that it is open, and that a popup opens from it.
EXPANDABLE, EXPANDED, HAS_POPUP = 9, 10, 42


def opens():
    def says(c, n):
        return [s for s in (EXPANDABLE, EXPANDED, HAS_POPUP) if n and s in c.node(n["path"])["states"]]

    def follows(name, c, n, closed, *acts):
        """What `n` says at first, and after it is opened and closed by `acts`, and the changes it told."""
        said = [says(c, n)]
        with c.events() as ev:
            for act, is_open in zip(acts, (True, False)):
                act()
                wait_for(lambda: (EXPANDED in says(c, n)) == is_open)
                said.append(says(c, n))
        told = [int(m.group(1)) for l in ev.lines if n and l.startswith(n["path"] + ":") and (m := re.search(r"StateChanged \('expanded', (\d)", l))]
        check(f"assistive.opens.{name}", said == [closed, sorted([*closed, EXPANDED]), closed] and told == [1, 0],
              {"found": n, "closed, open, closed": said, "changes told": told})

    plain = {}
    for bundle, size in (("app", "720x960"), ("desktop", "900x560")):
        a = App(bundle=os.path.join(HERE, "app", "dist", f"{bundle}.mjs"), size=size)
        try:
            a.wait_first_frame()
            a.wait_sockets()
            a.inspect.idle(5)
            c = Client(a.p.pid)
            time.sleep(1.0)
            if bundle == "app":
                follows("menu", c, c.find("Actions", role=BUTTON), [EXPANDABLE, HAS_POPUP], lambda: click(a, "menu"), lambda: key("Escape"))
                follows("select", c, c.find("Size", role=BUTTON), [EXPANDABLE, HAS_POPUP], lambda: click(a, "sel"), lambda: key("Escape"))
                plain["button"] = (lambda n: n and says(c, n))(c.find("Press Me"))
            else:
                click(a, "sb-docs")
                follows("row", c, c.find("Documents"), [EXPANDABLE], lambda: key("Right"), lambda: key("Left"))
                plain["row"] = (lambda n: n and says(c, n))(c.find("Home"))
        finally:
            a.stop()
    check("assistive.opens.plain", plain == {"button": [], "row": []}, plain)


# The most rows of a list that may be told at once: those in a view of 560 pt, and a few past each edge.
MOST_ROWS = 40


def told(c, holder):
    """The rows under `holder` that say their place: (place, size, name, path), in order."""
    rows = []

    def go(path):
        said = c.call(path, "org.a11y.atspi.Accessible.GetAttributes")
        place, size = (re.search(rf"'{k}': '(\d+)'", said) for k in ("posinset", "setsize"))
        if place:
            name = re.search(r"<(['\"])(.*)\1>", c.prop(path, "Accessible", "Name"))
            rows.append((int(place.group(1)), int(size.group(1)) if size else None, name.group(2) if name else "", path))
            return
        for _, p in c.children(path):
            go(p)

    go(holder)
    return rows


def rows():
    a = App(bundle=os.path.join(HERE, "app", "dist", "longLists.mjs"), size="700x600")
    try:
        a.wait_first_frame()
        a.wait_sockets()
        a.inspect.idle(5)
        c = Client(a.p.pid)
        time.sleep(1.0)
        for kind, size in (("list", 12000), ("table", 12000), ("sidebar", 60)):
            holder = c.find(f"Long {kind}")
            seen, wrong = [], []
            stated = holder and c.call(holder["path"], "org.a11y.atspi.Accessible.GetAttributes")

            def read():
                now = told(c, holder["path"])
                places = [r[0] for r in now]
                if not now or len(now) > MOST_ROWS or places != list(range(places[0], places[0] + len(now))) \
                        or any(r[1] != size or r[2] != f"Row {r[0]}" for r in now):
                    wrong.append([len(now), [r[:3] for r in now[:3] + now[-2:]]])
                seen.append([places[0], places[-1]] if places else None)
                return now

            def ask(row):
                c.call(row[3], "org.a11y.atspi.Component.ScrollTo", "6")  # anywhere in view
                a.inspect.idle(5)

            if kind == "table":
                with c.events() as e:
                    for y in range(0, 6000, 240):
                        a.inspect.call("scroll", id="table-list", y=y)
                    a.inspect.idle(5)
                changed = sum("AttributesChanged" in l for l in e.lines)
                check("assistive.table.count.scrolled", bool(e.lines) and not changed, {"signals": len(e.lines), "attributes_changed": changed})
                a.inspect.call("scroll", id="table-list", y=0)
                a.inspect.idle(5)
            now = holder and read()
            begins = bool(now) and now[0][0] == 1
            goes_on = True
            for _ in range(3):
                if now:
                    last = now[-1][0]
                    ask(now[-1])
                    now = read()
                    goes_on = goes_on and bool(now) and now[-1][0] > last
            a.inspect.call("scroll", id=f"{kind}-list", y=10_000_000)
            a.inspect.idle(5)
            now = holder and read()
            ends = bool(now) and now[-1][0] == size
            for _ in range(2):
                if now:
                    first = now[0][0]
                    ask(now[0])
                    now = read()
                    goes_on = goes_on and bool(now) and now[0][0] < first
            sized = kind != "list" or f"'setsize': '{size}'" in stated
            check(f"assistive.rows.{kind}", begins and goes_on and ends and sized and not wrong,
                  {"told": seen, "of": size, "goes_on": goes_on, "wrong": wrong[:4], "the_list_states": stated})
    finally:
        a.stop()


def chosen():
    a = App(bundle=os.path.join(HERE, "app", "dist", "chosenResult.mjs"), size="700x400")
    try:
        a.wait_first_frame()
        a.wait_sockets()
        a.inspect.idle(5)
        c = Client(a.p.pid)
        time.sleep(1.0)
        names = {n["path"]: n["name"] for n in c.walk()}

        def does(act):
            """What an act tells: the elements that got the focus, and those whose text changed."""
            with c.events() as e:
                act()
                a.inspect.idle(5)
            lines = [(names.get(l.split(":")[0].strip(), "?"), l) for l in e.lines]
            return [n for n, l in lines if "StateChanged ('focused', 1" in l], [n for n, l in lines if "TextChanged" in l]

        def focused(n):
            return ([n.get("id")] if "focused" in n.get("states", []) else []) + [i for k in n.get("children", []) for i in focused(k)]

        down, letter = does(lambda: key("Down")), does(lambda: typed("l"))
        has = focused(a.inspect.call("tree"))
        check("assistive.chosen", down[0] == ["Bravo"] and letter == (["Alpha"], ["Search"]) and has == ["field"],
              {"down": down, "l": letter, "focused": has})
    finally:
        a.stop()


def grid():
    a = App(bundle=os.path.join(KIT, "..", "desktop", "apps", "shell", "test", "app", "dist", "launcherHeard.mjs"), size="760x700")
    try:
        a.wait_first_frame()
        a.wait_sockets()
        a.inspect.idle(5)
        c = Client(a.p.pid)
        time.sleep(1.0)
        nodes = c.walk()
        names = {n["path"]: n["name"] for n in nodes}
        path = next(n["path"] for n in nodes if n["name"] == "Apps")
        size = [c.prop(path, "Table", k) for k in ("NRows", "NColumns")]
        with c.events() as e:
            key("Right")
            a.inspect.idle(5)
        focused = [names.get(l.split(":")[0].strip(), "?") for l in e.lines if "StateChanged ('focused', 1" in l]
        check("assistive.grid", size == ["(<1>,)", "(<5>,)"] and focused == ["Files"], {"rows_columns": size, "focused": focused})
    finally:
        a.stop()


def table():
    a = App(bundle=os.path.join(HERE, "app", "dist", "chosenResult.mjs"), size="700x400")
    try:
        a.wait_first_frame()
        a.wait_sockets()
        a.inspect.idle(5)
        c = Client(a.p.pid)
        time.sleep(1.0)
        nodes = c.walk()
        path = next(n["path"] for n in nodes if n["name"] == "Short table")
        click(a, "table-alpha")
        a.inspect.idle(5)
        with c.events() as e:
            key("Down")
            a.inspect.idle(5)
        told = [l for l in e.lines if l.split(":")[0].strip() == path and "SelectionChanged" in l]
        reply = c.call(path, "org.a11y.atspi.Selection.GetSelectedChild", "0")
        selected = [n["name"] for n in nodes if f"'{n['path']}'" in reply]
        rows = c.prop(path, "Table", "NRows")
        check("assistive.table", rows == "(<4>,)" and len(told) == 1 and [n.split()[0] for n in selected] == ["Bravo"],
              {"rows": rows, "told": told, "selected": selected})
    finally:
        a.stop()


def count():
    a = App(bundle=os.path.join(HERE, "app", "dist", "rowCount.mjs"), size="900x500")
    try:
        a.wait_first_frame()
        a.wait_sockets()
        a.inspect.idle(5)
        c = Client(a.p.pid)
        time.sleep(1.0)
        path = next(n["path"] for n in c.walk() if "Table" in n["ifaces"])
        seen, places = [], []
        three = ["Alpha", "Bravo", "Charlie"]
        five = three + ["Delta", "Echo"]
        # The press, the rows after it, and whether that is another count than before (not judged for
        # a press that shows two one after the other, the second of which may bring the first count back).
        for press, names, changes in (("to-study", ["Marker"], True), ("to-home", three, True), ("to-home", three, False),
                                      ("to-grown", five, True), ("to-shrunk", ["Alpha"], True), ("to-home", three, True),
                                      ("to-put", ["Aardvark", "Abacus"] + three, True), ("to-home", three, True),
                                      ("shrinkGrow", five, None), ("emptyFill", three, True), ("to-shrunk", ["Alpha"], True)):
            with c.events() as e:
                click(a, press)
                time.sleep(0.3)
                a.inspect.idle(5)
            changed = any(l.split(":")[0].strip() == path and "AttributesChanged" in l for l in e.lines)
            now = c.prop(path, "Table", "NRows")
            seen.append([press, now, changed, now == f"(<{len(names)}>,)" and changes in (None, changed)])
            rows = [list(r[:3]) for r in told(c, path)]
            places.append([press, rows, rows == [[i + 1, len(names), n] for i, n in enumerate(names)]])
        check("assistive.table.count", all(s[-1] for s in seen), {"press_nrows_told_right": seen})
        # A row's own place and the size it states, after rows came and went around it.
        check("assistive.table.places", all(p[-1] for p in places), {"wrong": [p for p in places if not p[-1]]})
    finally:
        a.stop()


def choice():
    for control in ("table", "list", "grid"):
        a = App(bundle=os.path.join(HERE, "app", "dist", "readerChoice.mjs"), size="700x560", env={"KIT_CHOICE": control})
        try:
            a.wait_first_frame()
            a.wait_sockets()
            a.inspect.idle(5)
            c = Client(a.p.pid)
            time.sleep(1.0)
            ahead, back = ("Right", "Left") if control == "grid" else ("Down", "Up")
            # With nothing chosen a reader stands on a list's and a table's first row, and on none of a grid's.
            steps = [("first", lambda: key(ahead), [] if control == "grid" else ["1 chosen"]),
                     ("second", lambda: chord("shift", ahead), ["Study added, 2 chosen"]),
                     ("third", lambda: chord("shift", ahead), ["Readme added, 3 chosen"]),
                     ("back", lambda: chord("shift", back), ["Readme removed, 2 chosen"]),
                     ("leaves", lambda: chord("shift", "Tab"), []),
                     ("comes", lambda: key("Tab"), ["2 chosen"]),
                     ("command-takes", lambda: modclick(a, "choice-change", "ctrl"), ["Change removed, 1 chosen"]),
                     ("command-adds", lambda: modclick(a, "choice-change", "ctrl"), ["Change added, 2 chosen"]),
                     ("all", lambda: chord("ctrl", "a"), ["Readme added, 3 chosen"]),
                     ("press", lambda: click(a, "choice-study"), ["1 chosen"]),
                     ("another", lambda: click(a, "choice-readme"), [])]
            heard = []
            for name, act, want in steps:
                with c.events() as e:
                    act()
                    a.inspect.idle(5)
                    time.sleep(0.3)
                heard.append([name, said(e.lines), want])
            check(f"assistive.choice.{control}", all(got == want for _, got, want in heard), {"step_said_wanted": heard})
        finally:
            a.stop()


def main():
    assistive(True)
    try:
        for part in (controls, tables, opens, rows, chosen, table, grid, count, choice):
            try:
                part()
            except Exception as e:  # noqa: BLE001
                check(f"assistive.{part.__name__}", False, {"error": str(e)[:800]})
    finally:
        assistive(False)
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
