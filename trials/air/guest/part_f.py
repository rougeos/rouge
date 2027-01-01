"""F. Task Manager: its figures against the system's (T2887); Quit and Force Quit of an app of the
test (T2895)."""
import os
import re
import time

import measure
from report import check, fact
from session import App, until

APP, VICTIM = "com.rougeos.TaskManager", "com.rougeos.Notes"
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


def pick(box, app):
    name = until(lambda: row(app)[0], 20, 1)
    if not name:
        return False
    w = box.desk.window(APP)
    x, y, wide, high = name["bounds"]
    box.desk.click(w["x"] + x + wide / 2, w["y"] + y + high / 2)
    time.sleep(1)
    return True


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
        if victim.start() is None or app.start() is None or not pick(box, app):
            check("F.force: the app is listed again", False, app.texts()[:20])
            return
        app.press("taskManager-force")
        time.sleep(1.5)
        app.press("taskManager-confirm-confirm", seconds=10)
        if not check("F.force: Force Quit ends the app", until(lambda: not desk.windows(VICTIM) and not measure.processes(victim), 20, 1),
                     {"windows": len(desk.windows(VICTIM))}):
            desk.shot("F-force")
    finally:
        app.quit_hard()
        victim.quit_hard()
        if not had:
            box.person.run("rm", "-rf", f"{box.person.home}/apps/{VICTIM}/data")
