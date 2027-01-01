"""F. Task Manager: its figures against the system's (T2887); Quit and Force Quit of an app of the
test (T2895)."""
import os
import re
import time

import measure
from report import check, fact
from session import App, until

APP, VICTIM = "com.rougeos.TaskManager", "com.rougeos.Notes"
QUESTION = "taskManager-confirm-confirm"
CHANGED = "selected processes changed"
# A selection dropped with nothing said, in an app that has just started.
KNOWN = " (known until desktop 93: T3067)"
UNITS = {"KB": 1 / 1024, "MB": 1, "GB": 1024, "KiB": 1 / 1024, "MiB": 1, "GiB": 1024}


def row(app):
    """The words on the line of Notes: [text]."""
    nodes = [n for n in app.nodes() if n.get("bounds")]
    name = next((n for n in nodes if str(n.get("label") or n.get("value")) == "Notes"), None)
    if not name:
        return None, []
    middle = name["bounds"][1] + name["bounds"][3] / 2
    words = [str(n.get("label") or n.get("value") or "") for n in nodes
             if abs(n["bounds"][1] + n["bounds"][3] / 2 - middle) < 10 and n["bounds"][3] < 60]
    return name, words


def notes_row(app):
    """The nodes now, the Notes row's name among them, and the words of its line."""
    nodes = [n for n in app.nodes() if n.get("bounds")]
    name = next((n for n in nodes if str(n.get("label") or n.get("value")) == "Notes"), None)
    if not name:
        return nodes, None, []
    middle = name["bounds"][1] + name["bounds"][3] / 2
    line = [str(n.get("label") or n.get("value") or "") for n in nodes
            if abs(n["bounds"][1] + n["bounds"][3] / 2 - middle) < 10 and n["bounds"][3] < 60]
    return nodes, name, line


def pick(box, app, victim=None, started=None, settle=1.0, say_it=False):
    """Presses the Notes row, and says what stood under the pointer as it was pressed."""
    found = until(lambda: row(app)[0], 20, 0.2)
    if not found:
        return False
    # Read once more at the moment of the press: a list sorted by processor time moves.
    nodes, name, line = notes_row(app)
    w = box.desk.window(APP)
    x, y, wide, high = (name or found)["bounds"]
    point = (x + wide / 2, y + high / 2)
    under = [str(n.get("label") or n.get("value")) for n in nodes if (n.get("label") or n.get("value")) and n["bounds"][3] < 60
             and n["bounds"][0] <= point[0] <= n["bounds"][0] + n["bounds"][2]
             and n["bounds"][1] <= point[1] <= n["bounds"][1] + n["bounds"][3]]
    after_start = round(time.monotonic() - started, 1) if started else None
    box.desk.click(w["x"] + point[0], w["y"] + point[1])
    time.sleep(settle)
    if not right_row(box, app, w, point):
        return False
    if say_it:
        fact("F.pick", {"s after Notes' window": after_start, "row's top when found": round(y), "at the press": name and round(name["bounds"][1]),
                        "under the pointer": under[:4], "the Notes line": " ".join(dict.fromkeys(line))[:80],
                        "its processes": victim and len(measure.processes(victim)), "its units": victim and len(victim.units()),
                        "its windows": victim and len(box.desk.windows(victim.id))})
        fact("F.pick: then", state(app))
    return True


def table_rows(app):
    """The table's rows by their key, the app's id: {key: node}."""
    prefix = "taskManager-table-"
    return {i.removeprefix(prefix): n for i, n in app.ids().items() if i.startswith(prefix) and n.get("role") == "row" and n.get("bounds")}


def selected_rows(app):
    return [k for k, n in table_rows(app).items() if "selected" in (n.get("states") or [])]


def right_row(box, app, w, point):
    """After a new order the tree can keep the rows' old places (T3075), and a press aimed by it hits
    another row. Judged by the row that is selected, by its name: where it is another's, the other
    places of rows are tried. No selection at all is left as it is (T3067)."""
    got = selected_rows(app)
    if not got or got == [VICTIM]:
        return True
    fact("F.pick: the place the tree gave for Notes selected another row (T3075)", got[:2])
    box.desk.shot("F-another-row")
    places = sorted({round(n["bounds"][1] + n["bounds"][3] / 2) for n in table_rows(app).values()} - {round(point[1])})
    for y in places:
        box.desk.click(w["x"] + point[0], w["y"] + y)
        time.sleep(0.4)
        if selected_rows(app) in ([VICTIM], []):
            return True
    check("F.pick: Notes' row can be pressed", False, {"selected": selected_rows(app)[:2], "places tried": len(places)})
    return False


def names_victim(app):
    """The question names Notes: nothing else is ever confirmed."""
    node = app.ids().get("taskManager-confirm")
    said = words(node) if node else app.texts()
    return any("\u201cNotes\u201d" in t for t in said)


def words(node):
    out = [str(node[k]) for k in ("label", "value") if node.get(k)]
    for child in node.get("children") or []:
        out += words(child)
    return out


def state(app):
    """What Task Manager shows of the selection: its status line, the selected row, the button."""
    ids = app.ids()
    status = ids.get("taskManager-status")
    return {"status": " ".join(dict.fromkeys(words(status)))[:90] if status else "",
            "selected": [str(n.get("label") or n.get("id")) for n in ids.values() if "selected" in (n.get("states") or [])][:2],
            "button": (ids.get("taskManager-force") or {}).get("label"), "question": QUESTION in ids}


def ask(app):
    """Presses Force Quit and watches five seconds: its question "stays", "never came" or "closed by
    itself"; and each change of what was shown, with its time."""
    before = state(app)
    app.press("taskManager-force")
    began, seen, came, gone = time.monotonic(), [], False, False
    while time.monotonic() - began < 5:
        now = state(app)
        came, gone = came or now["question"], gone or (came and not now["question"])
        short = [now["status"][:70], now["question"], now["button"]]
        if not seen or seen[-1][1:] != short:
            seen.append([round(time.monotonic() - began, 1), *short])
        time.sleep(0.2)
    outcome = "closed by itself" if gone else "stays" if came else "never came"
    return outcome, {"before": before, "after": state(app)}, seen


def force(box, app, victim, started):
    desk = box.desk
    # At once after both starts, as before.
    if not pick(box, app, victim, started, say_it=True):
        check("F.force: the app is listed again", False, app.texts()[:20])
        return
    outcome, seen, changes = ask(app)
    fact("F.force: five seconds after the press", changes[:6])
    if outcome != "stays":
        desk.shot("F-no-question")
        if outcome == "never came" and CHANGED in seen["after"]["status"]:
            fact("F.force: the selection was dropped, and the line says so", seen)
        else:
            silent = outcome == "never came" and not seen["after"]["status"]
            check(f"F.force: Force Quit asks, and its question stays{KNOWN if silent else ''}", False, {"outcome": outcome, **seen})
        if QUESTION in app.ids():
            desk.key("esc")
        time.sleep(8)
        if not pick(box, app, victim, started, say_it=True):
            check("F.force: the app is listed after the selection was dropped", False, app.texts()[:20])
            return
        outcome, seen, changes = ask(app)
        fact("F.force: five seconds after the second press", changes[:6])
    if not check("F.force: Force Quit asks, and its question stays (selected again if dropped)", outcome == "stays", {"outcome": outcome, **seen}):
        desk.shot("F-no-question-again")
        return
    if not check("F.force: the question names the app of the test", names_victim(app), app.texts()[-8:]):
        desk.shot("F-other-name")
        desk.key("esc")
        return
    app.press("taskManager-confirm-confirm", seconds=5)
    if not check("F.force: Force Quit ends the app", until(lambda: not desk.windows(VICTIM) and not measure.processes(victim), 20, 1),
                 {"windows": len(desk.windows(VICTIM))}):
        desk.shot("F-force")


def at_once(box, app, victim, times=10, part="F", must_keep=False):
    """Pick and Force Quit at once after the app's start: how often the selection is dropped, and
    whether the window says so. Nothing is confirmed."""
    desk = box.desk
    tries, outcomes, said, silent = 0, {}, set(), 0
    for n in range(times):
        victim.quit_hard()
        until(lambda: not row(app)[0], 10, 0.5)
        if victim.start() is None:
            continue
        started = time.monotonic()
        # Task Manager comes to the front as a person brings it.
        desk.key("meta+spc")
        time.sleep(0.5)
        desk.type("task manager")
        time.sleep(0.7)
        desk.key("ret")
        if not until(lambda: (desk.window(APP) or {}).get("focused"), 10, 0.2) or not pick(box, app, victim, started, settle=0.1, say_it=n < 2):
            continue
        outcome, seen, changes = ask(app)
        tries += 1
        outcomes[outcome] = outcomes.get(outcome, 0) + 1
        if outcome != "stays":
            status = seen["after"]["status"]
            said.add(status)
            silent += not status
            if tries - outcomes.get("stays", 0) == 1 or outcome == "closed by itself" or not status:
                desk.shot(f"F-at-once-{n}")
                fact("F.force at once: one that did not stay", {"try": n, "outcome": outcome, **seen})
                fact("F.force at once: its five seconds", changes[:6])
        if QUESTION in app.ids():
            desk.key("esc")
            until(lambda: QUESTION not in app.ids(), 5, 0.2)
    closed = outcomes.get("closed by itself", 0)
    fact("F.force at once after the start", {"tries": tries, "outcomes": outcomes, "the line said": sorted(said)})
    said_of = {"tries": tries, "closed by itself": closed, "dropped with an empty line": silent}
    if must_keep:
        kept = outcomes.get("stays", 0)
        check(f"{part}.taskmanager: {times} quick picks after the app's start all keep the pick{KNOWN if silent and not closed else ' (T3067)'}",
              kept == times, {**said_of, "kept": kept, "the line said": sorted(said)})
    else:
        check(f"{part}.force at once: no question closes by itself, and a dropped selection is said{KNOWN if silent and not closed else ''}",
              tries and not closed and not silent, said_of)


def run(box):
    desk = box.desk
    victim, app = App(desk, VICTIM, "notes"), App(desk, APP, "task manager")
    had = box.person.run("test", "-e", f"{box.person.home}/apps/{VICTIM}/data")[0] == 0
    try:
        if not check("F: Notes and Task Manager open", victim.start() is not None and app.start() is not None):
            return
        time.sleep(8)
        if not check("F.list: the running app of the test is listed", pick(box, app), app.texts()[:30]):
            desk.shot("F-list")
            return
        words = " | ".join(row(app)[1])
        real = measure.memory(victim)
        shown = [float(a.replace(",", ".")) * UNITS[u] for a, u in re.findall(r"(\d+(?:[.,]\d+)?)\s*([KMG]i?B)", words)]
        near = [x for x in shown if min(real["pss_mib"], real["cgroup_mib"]) * 0.6 <= x <= max(real["pss_mib"], real["cgroup_mib"]) * 1.5]
        if not check("F.memory: the app's memory is the system's, roughly", near, {"row": words, "system": real}):
            desk.shot("F-memory")
        cpu = [float(x.replace(",", ".")) for x in re.findall(r"(\d+(?:[.,]\d+)?)\s*%", words)]
        check("F.processor: the row's figure is possible for an idle app", cpu and cpu[0] < 30, {"row": words, "cpus": os.cpu_count()})
        desk.shot("F-task-manager")
        app.press("taskManager-quit")
        if not check("F.quit: Quit ends the app", until(lambda: not desk.windows(VICTIM) and not measure.processes(victim), 20, 1),
                     {"windows": len(desk.windows(VICTIM))}):
            desk.shot("F-quit")
        if victim.start() is None:
            check("F.force: Notes opens again", False)
            return
        started = time.monotonic()
        if app.start() is None:
            check("F.force: Task Manager opens again", False)
            return
        force(box, app, victim, started)
        victim.start()
        if app.start() is not None:
            at_once(box, app, victim)
    finally:
        app.quit_hard()
        victim.quit_hard()
        if not had:
            box.person.run("rm", "-rf", f"{box.person.home}/apps/{VICTIM}/data")
