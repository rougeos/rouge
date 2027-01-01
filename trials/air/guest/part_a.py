"""A. Each app of ours starts as a person starts it, draws and quits. No check needs anything else."""
import os
import time

import measure
from report import check, fact
from session import App, until

APPS = [("files", "com.rougeos.Files", "files"), ("terminal", "com.rougeos.Terminal", "terminal"),
        ("notes", "com.rougeos.Notes", "notes"), ("software", "com.rougeos.Store", "software"),
        ("settings", "com.rougeos.Settings", "settings"), ("taskmanager", "com.rougeos.TaskManager", "task manager"),
        ("cosmos", "com.rougeos.Cosmos", "cosmos")]


def one(box, short, ident, word):
    desk = box.desk
    app = App(desk, ident, word)
    since = measure.now()
    began = time.monotonic()
    took = app.start()
    if not check(f"A.{short}.window: a window comes from Command-Space", took is not None,
                 f"{took} s" if took else {"windows": [w.get("app_id") for w in desk.windows()]}):
        desk.shot(f"A-{short}-no-window")
        _, crash = measure.app_lines(app, since)
        check(f"A.{short}.crash: no crash", not crash and not measure.failed_units(app), crash[:4] + measure.failed_units(app))
        app.quit_hard()
        return
    w = desk.window(ident)
    drawn = until(lambda: app.ids(), 30)
    check(f"A.{short}.drawn: the window has its content", drawn and w["width"] > 100,
          {"seconds": round(time.monotonic() - began, 1), "size": [w["width"], w["height"]], "nodes": len(drawn or {}), "focused": w.get("focused")})
    time.sleep(10)
    desk.shot(f"A-{short}")
    fact(f"A.{short}.memory after 10 s", measure.memory(app))
    fact(f"A.{short}.render nodes open", measure.gpu(app))
    # Terminal's Quit takes Shift where the shortcut key is Control.
    quit_chord = "ctrl+shift+q" if short == "terminal" and desk.shortcut == "ctrl" else f"{desk.shortcut}+q"
    desk.key(quit_chord)
    gone = until(lambda: not desk.windows(ident), 20)
    if not check(f"A.{short}.quit: Quit closes its window", gone, quit_chord):
        desk.shot(f"A-{short}-not-quit")
        desk.key("mod+w")
        fact(f"A.{short}: Close Window closes it", bool(until(lambda: not desk.windows(ident), 10)))
    time.sleep(1)
    warned, crash = measure.app_lines(app, since)
    failed = measure.failed_units(app)
    check(f"A.{short}.crash: no crash, no failed unit", not crash and not failed, crash[:4] + failed)
    check(f"A.{short}.journal: no line at warning or above", not warned, {"count": len(warned), "first": [m[:200] for m in warned[:4]]})
    app.quit_hard()


def run(box):
    fact("A.machine", {"arch": os.uname().machine, "page size": os.sysconf("SC_PAGESIZE"),
                       "renderer": {k: box.desk.info.get(k) for k in ("backend", "renderer", "output")},
                       "layout": box.desk.layout, "shortcut key": box.desk.shortcut,
                       "points": [box.desk.width, box.desk.height], "scale": box.desk.scale})
    for short, ident, word in APPS:
        if box.only and short not in box.only:
            continue
        box.step(f"A.{short}", lambda: one(box, short, ident, word))
