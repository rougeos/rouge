"""D. Notes: a reopened note takes typing with no click (T496). Software: one small app from Flathub
is installed, opened and removed, in the account alone (T851)."""
import os
import time

from report import check, fact, skip
from session import App, until
from shell import Shell

NOTES, STORE = "com.rougeos.Notes", "com.rougeos.Store"
# The words of each note, read from a copy of Notes' database.
NOTESDB = """
import json, os, shutil, sqlite3, sys, tempfile
d = tempfile.mkdtemp()
at = os.path.expanduser("~/apps/com.rougeos.Notes/data/notes.sqlite")
for ext in ("-wal", ""):
    if os.path.exists(at + ext):
        shutil.copyfile(at + ext, d + "/db" + ext)
db = sqlite3.connect(d + "/db")
print(json.dumps([r[0] for r in db.execute("SELECT document FROM notes")]))
shutil.rmtree(d)
"""


def notes_hold(person, words):
    rc, out = person.run("python3", "-I", "-c", NOTESDB)
    return rc == 0 and words in out


def notes(box):
    desk, person = box.desk, box.person
    app = App(desk, NOTES, "notes")
    had = person.run("test", "-e", f"{person.home}/apps/{NOTES}/data/notes.sqlite")[0] == 0
    try:
        if not check("D.notes: opens", app.start() is not None):
            return
        app.press("notes-toolbar-new")
        desk.type("air note ")
        if not check("D.notes: New Note takes typing with no click", until(lambda: notes_hold(person, "air note "), 8)):
            desk.shot("D-notes-new")
        desk.key("mod+w")
        until(lambda: not desk.windows(NOTES), 15)
        app.start()
        time.sleep(3)
        desk.type("zq")
        if not check("D.notes: T496, the reopened note takes typing with no click", until(lambda: notes_hold(person, "zq"), 8),
                     {"focused": app.focused()}):
            desk.shot("D-notes-reopened")
    finally:
        app.quit_hard()
        if not had:
            person.run("rm", "-rf", f"{person.home}/apps/{NOTES}/data")


def installed(person):
    rc, out = person.in_manager("flatpak", "list", "--user", "--app", "--columns=application")
    return {x for x in out.split("\n") if "." in x} if rc == 0 else set()


def button(app, *labels):
    for n in app.nodes():
        if n.get("role") == "button" and str(n.get("label")) in labels and n.get("bounds"):
            return n
    return None


def press_node(box, app, n):
    w = box.desk.window(app.id)
    x, y, wide, high = n["bounds"]
    box.desk.click(w["x"] + x + wide / 2, w["y"] + y + high / 2)
    time.sleep(1)


def software(box):
    desk, person = box.desk, box.person
    wanted = os.environ.get("AIR_APP", "Pixelorama")
    before = installed(person)
    app = App(desk, STORE, "software")
    try:
        if not check("D.software: opens", app.start() is not None):
            return
        app.press("software-search")
        desk.type(wanted)

        def result():
            # The result's tile: a button under the app's name.
            return next((n for n in app.nodes() if n.get("label") == wanted and n.get("bounds") and n.get("role") == "button"), None)
        found = until(result, 90, 2)
        if not check("D.software: the app is found in the catalog", found, wanted):
            fact("D.software: what the window says instead", app.texts()[:24])
            desk.shot("D-software-search")
            return
        def look():
            """The result's row as it is now, and whether the list is still being drawn."""
            nodes = app.nodes()
            row = next((n for n in nodes if n.get("label") == wanted and n.get("bounds") and n.get("role") == "button"), None)
            busy = [str(n.get("label") or n.get("role")) for n in nodes
                    if n.get("role") in ("progressbar", "spinner") or "busy" in (n.get("states") or [])]
            return row, {"row": row and [row.get("id"), *(round(v) for v in row["bounds"])], "nodes": len(nodes), "busy": busy[:3]}

        def settled():
            """The list is the search's own: the row stands where it stood two seconds before. The
            front page holds a tile of the same name until the search has answered."""
            last = []

            def same():
                row, now = look()
                last.append(row and (now["row"][1:], now["nodes"]))
                return len(last) > 1 and last[-1] and last[-1] == last[-2]
            return until(same, 40, 2)

        def open_page(label):
            """Presses the result until its page is there: how many presses, 0 for never, and what was
            seen round the first. The page is there when the row is gone or the page's own button has
            come; it may hold a button under the app's name too."""
            seen = {}
            for n in range(1, 4):
                if not settled():
                    return 0, seen
                node, now = look()
                if not node:
                    continue
                of_page = lambda: button(app, "Install", "Remove…")
                had = of_page()
                opened = lambda: not result() or (not had and of_page() is not None)
                press_node(box, app, node)
                if n == 1:
                    desk.shot(f"D-software-just-pressed-{label}")
                    seen = {"at the press": now, "after it": look()[1]}
                if until(opened, 15, 1):
                    return n, seen
                if n == 1:
                    seen["15 s later"] = look()[1]
            return 0, seen

        settled()
        first = look()[1]
        presses, seen = open_page("first")
        if not check("D.software: one press on a search result opens its page", presses == 1, {"presses": presses, "when found": first, **seen}):
            desk.shot("D-software-one-press")
        install = until(lambda: button(app, "Install"), 60, 2)
        if not install and button(app, "Reload"):
            # Seen in an account that had installed and removed it: the page waits for a Reload.
            fact("D.software: the page had no Install until Reload", app.texts()[-6:])
            desk.shot("D-software-before-reload")
            press_node(box, app, button(app, "Reload"))
            install = until(lambda: button(app, "Install"), 90, 2)
        if not check("D.software: its page offers Install", install, "" if install else app.texts()[:30]):
            desk.shot("D-software-page")
            return
        press_node(box, app, install)
        began = time.monotonic()
        done = until(lambda: button(app, "Remove…"), 240, 3)
        new = installed(person) - before
        if not check("D.software: Install installs it in the account", done and new, {"seconds": round(time.monotonic() - began), "new": sorted(new)}):
            desk.shot("D-software-install")
            return
        ours = lambda: [w for w in desk.windows() if (w.get("sandbox") or {}).get("app") in new or w.get("app_id") in new]
        desk.key("meta+spc")
        time.sleep(1)
        if desk.ask("launcher")["launcher"].get("open"):
            desk.type(wanted.lower())
            time.sleep(1.5)
            desk.key("ret")
        came = until(ours, 30, 1)
        if not came:
            # The desktop may ask before a first start.
            try:
                shell = Shell(person)
                for surface, items in shell.surfaces():
                    at = next((p for n, p in items if n == "Open"), None)
                    if at:
                        ext, whole = shell.extents(at), shell.extents(surface)
                        desk.click((ext[0] + ext[2] / 2) / whole[2] * desk.width, (ext[1] + ext[3] / 2) / whole[3] * desk.height)
                        break
            except LookupError as e:
                fact("D.software: the desktop's question", str(e))
            came = until(ours, 40, 1)
        time.sleep(3)
        if not check("D.software: the installed app opens from Command-Space", came):
            desk.shot("D-software-open")
        desk.key("esc")
        for ident in new:
            person.run("flatpak", "kill", ident)
        time.sleep(2)
        # Back to Software's window, which the other app covered.
        app.quit_hard()
        if app.start() is None:
            check("D.software: opens again", False)
            return
        # It may come back on the app's page, or on the front one.
        if not until(lambda: button(app, "Remove…"), 8, 1):
            app.press("software-search")
            desk.type(wanted)
            presses, seen = open_page("installed")
            if presses != 1:
                check("D.software: one press on a search result opens its page (installed app)", False, {"presses": presses, **seen})
        remove = until(lambda: button(app, "Remove…"), 20, 1)
        if not remove:
            check("D.software: its page offers Remove", False, app.texts()[:40])
            desk.shot("D-software-no-remove")
            return
        press_node(box, app, remove)
        confirm = until(lambda: button(app, "Remove", "Remove App"), 10, 1)
        if confirm:
            press_node(box, app, confirm)
        gone = until(lambda: not (installed(person) - before), 60, 2)
        if not check("D.software: Remove takes it away", gone, sorted(installed(person) - before)):
            desk.shot("D-software-remove")
    finally:
        app.quit_hard()
        for ident in installed(person) - before:
            person.in_manager("flatpak", "uninstall", "--user", "--noninteractive", ident, timeout=180)
        person.in_manager("flatpak", "uninstall", "--user", "--unused", "--noninteractive", timeout=180)


def run(box):
    box.step("D.notes", lambda: notes(box))
    box.step("D.software", lambda: software(box))
