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


def pick(box, app, settle=1.0):
    name = until(lambda: row(app)[0], 20, 0.2)
    if not name:
        return False
    w = box.desk.window(APP)
    x, y, wide, high = name["bounds"]
    box.desk.click(w["x"] + x + wide / 2, w["y"] + y + high / 2)
    time.sleep(settle)
    return True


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
    """Presses Force Quit and watches for its question: "stays", "never came" or "closed by itself";
    and what was shown before and after."""
    before = state(app)
    app.press("taskManager-force")
    if not until(lambda: QUESTION in app.ids(), 6, 0.2):
        outcome = "never came"
    elif until(lambda: QUESTION not in app.ids(), 3, 0.2):
        outcome = "closed by itself"
    else:
        outcome = "stays"
    return outcome, {"before": before, "after": state(app)}


def force(box, app, victim):
    desk = box.desk
    # Settled first, as for Quit.
    time.sleep(8)
    if not pick(box, app):
        check("F.force: the app is listed again", False, app.texts()[:20])
        return
    outcome, seen = ask(app)
    if outcome != "stays":
        desk.shot("F-no-question")
        dropped = outcome == "never came" and CHANGED in seen["after"]["status"]
        if dropped:
            fact("F.force: the selection was dropped, and the line says so", seen)
        else:
            check("F.force: Force Quit asks, and its question stays", False, {"outcome": outcome, **seen})
        if not pick(box, app):
            check("F.force: the app is listed after the selection was dropped", False, app.texts()[:20])
            return
        outcome, seen = ask(app)
    if not check("F.force: Force Quit asks, and its question stays (selected again if dropped)", outcome == "stays", {"outcome": outcome, **seen}):
        desk.shot("F-no-question-again")
        return
    app.press("taskManager-confirm-confirm", seconds=5)
    if not check("F.force: Force Quit ends the app", until(lambda: not desk.windows(VICTIM) and not measure.processes(victim), 20, 1),
                 {"windows": len(desk.windows(VICTIM))}):
        desk.shot("F-force")


def at_once(box, app, victim, times=10):
    """Pick and Force Quit at once after the app's start: how often the selection is dropped, and
    whether the window says so. Nothing is confirmed."""
    desk = box.desk
    tries, outcomes, said, silent = 0, {}, set(), 0
    for n in range(times):
        victim.quit_hard()
        until(lambda: not row(app)[0], 10, 0.5)
        if victim.start() is None:
            continue
        # Task Manager comes to the front as a person brings it.
        desk.key("meta+spc")
        time.sleep(0.5)
        desk.type("task manager")
        time.sleep(0.7)
        desk.key("ret")
        if not until(lambda: (desk.window(APP) or {}).get("focused"), 10, 0.2) or not pick(box, app, settle=0.1):
            continue
        outcome, seen = ask(app)
        tries += 1
        outcomes[outcome] = outcomes.get(outcome, 0) + 1
        if outcome != "stays":
            status = seen["after"]["status"]
            said.add(status)
            silent += not status
            if tries - outcomes.get("stays", 0) == 1 or outcome == "closed by itself" or not status:
                desk.shot(f"F-at-once-{n}")
                fact("F.force at once: one that did not stay", {"outcome": outcome, **seen})
        if QUESTION in app.ids():
            desk.key("esc")
            until(lambda: QUESTION not in app.ids(), 5, 0.2)
    closed = outcomes.get("closed by itself", 0)
    fact("F.force at once after the start", {"tries": tries, "outcomes": outcomes, "the line said": sorted(said)})
    check("F.force at once: no question closes by itself, and a dropped selection is said", tries and not closed and not silent,
          {"tries": tries, "closed by itself": closed, "dropped with an empty line": silent})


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
        if victim.start() is None or app.start() is None:
            check("F.force: Notes and Task Manager open again", False)
            return
        force(box, app, victim)
        victim.start()
        if app.start() is not None:
            at_once(box, app, victim)
    finally:
        app.quit_hard()
        victim.quit_hard()
        if not had:
            box.person.run("rm", "-rf", f"{box.person.home}/apps/{VICTIM}/data")
