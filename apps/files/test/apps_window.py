"""The Apps place in the shipped Files bundle, pressed for real (T771): the list, a start by double
press, Return and menu, a start that fails, Show App Data, and changes while a menu or a question is
open. The apps are stand-ins: desktop entries whose program records the start, and a stand-in apps
service (apps_window_service.mjs). It needs a bundle whose Files has the account's Apps place
(T2985)."""
from pathlib import Path
import json
import os
import shlex
import subprocess
import sys
import tempfile
import time

from check import APP, KIT, account_folder, capture, make_trash
from kitapp import App, centre, pointer
from checks import check, failures
from driving import click, key, wait_for
from reading import node, walk

NODE = "node"
VIEWER, TWIN_A, TWIN_B, BROKEN, KEPT = (
    "org.example.Viewer", "org.example.TwinA", "org.example.TwinB", "org.example.Broken", "org.example.Music")
ICON = '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><rect width="16" height="16" fill="#c33"/></svg>'


def install(root):
    """The stand-ins' desktop entries, and the program that records each start."""
    log = root / "started"
    log.touch()
    entries = root / "installed" / "applications"
    entries.mkdir(parents=True)
    (root / "icon.svg").write_text(ICON)
    for ident, name in ((VIEWER, "Viewer"), (TWIN_A, "Twin"), (TWIN_B, "Twin"),
                        (BROKEN, "A Recording Notebook With A Very Long Name Indeed")):
        program = root / ident
        program.write_text(f"#!/bin/sh\necho {ident} >>{shlex.quote(str(log))}\n")
        program.chmod(0o755)
        (entries / f"{ident}.desktop").write_text(
            f"[Desktop Entry]\nType=Application\nName={name}\nName[de]={name} auf Deutsch\n"
            f"Exec={program}\nIcon={root / 'icon.svg'}\n")
    return entries, log


def listing(removed=True, **viewer):
    apps = [{"id": ident, "name": ident, "version": "1", "source": "flathub", "commit": "c", "disk": 1,
             "place": "account", "in_image": False, "running": False, "installation": "i-" + ident, "has_data": data}
            for ident, data in ((VIEWER, "yes"), (TWIN_A, "no"), (TWIN_B, "not-known"))]
    apps[0].update(viewer)
    kept = [{"id": KEPT, "name": "Music", "removed": 7, "running": False, "has_data": "yes",
             "branches": [{"branch": "stable", "source": "flathub", "installation": "k-1"}]}] if removed else []
    return json.dumps({"apps": apps, "kept": kept, "kept_apps": "known", "kept_left_out": 0,
                       "image_apps": "known", "sources": [], "open_mark": "o"})


def nodes(app):
    return walk(app.tree())


def row(app, ident):
    """The id of the app's row, which carries its record's revision."""
    return next((n["id"] for n in nodes(app) if str(n.get("id", "")).startswith(f"files-apps-{ident}:")
                 and n.get("role") in ("row", "option", "listitem", "gridcell")), None)


def words(found):
    return " | ".join(str(n.get(k)) for n in walk(found) for k in ("label", "value", "description") if n.get(k))


def row_words(app, ident):
    ident = row(app, ident)
    return words(node(app, ident)) if ident else ""


def point(app, ident, button="click"):
    x, y = centre(app, ident)
    pointer("move", int(x), int(y))
    pointer(button)


def selected(app, ident):
    found = row(app, ident)
    return bool(found) and "selected" in (node(app, found).get("states") or [])


def starts(log, count, tries=40):
    wait_for(lambda: len(log.read_text().split()) > count, tries)
    time.sleep(0.8)
    return log.read_text().split()[count:]


def menu(app, ident):
    time.sleep(0.6)
    point(app, row(app, ident), "rclick")
    wait_for(lambda: node(app, "files-apps-actions-menu-showData"), 30)
    return {name: node(app, f"files-apps-actions-menu-{name}")
            for name in ("open", "showData", "trash", "reset", "deleteData")}


def close_menu(app):
    key("Escape")
    wait_for(lambda: not node(app, "files-apps-actions-menu-showData"))


def dialog(app, ident):
    found = node(app, ident)
    return words(found) if found else ""


def dismiss(app, ident):
    key("Escape")
    wait_for(lambda: not node(app, ident))


def open_apps(app):
    item = wait_for(lambda: next((n["id"] for n in nodes(app) if str(n.get("id", "")).startswith("files-sidebar-")
                                  and n.get("label") == "Apps"), None), 60)
    check("files-apps.place-in-sidebar", item, [n.get("id") for n in nodes(app) if "sidebar" in str(n.get("id", ""))])
    click(app, item)
    wait_for(lambda: row(app, KEPT), 60)


def run(root, bundle):
    account = root / "account"
    account.mkdir()
    (account / "files" / "Documents").mkdir(parents=True)
    entries, log = install(root)
    data = account / "apps" / VIEWER / "data"
    data.mkdir(parents=True)
    (data / "saved.txt").write_text("kept words")
    env = account_folder(account)
    # The sidebar's Locations, and with them Apps, come with the account's Trash.
    make_trash(account)
    answers = root / "answers.json"
    answers.write_text(listing())
    service = subprocess.Popen([NODE, str(APP / "test" / "apps_window_service.mjs"), str(answers)],
                               cwd=APP, stdout=subprocess.PIPE, text=True)
    ready = service.stdout.readline().strip()
    check("files-apps.stand-in", ready == "ready", ready)
    app = App(bundle=bundle, cwd=APP, size=None,
              env={**env, "KIT_LANG": "en", "XDG_DATA_DIRS": f"{root / 'installed'}:/usr/local/share:/usr/share"})

    def change(**how):
        answers.write_text(listing(**how))

    try:
        app.wait_first_frame(30)
        app.wait_sockets()
        app.inspect.idle(5)
        open_apps(app)
        capture(app, "apps-list")
        shown = [str(n["id"]).removeprefix("files-apps-").split(":")[0] for n in nodes(app)
                 if str(n.get("id", "")).startswith("files-apps-org.") and n.get("role") == "row"]
        ours = [ident for ident in shown if ident.startswith("org.example.")]
        check("files-apps.list", ours == [BROKEN, TWIN_A, TWIN_B, VIEWER, KEPT], shown)
        check("files-apps.names", "Viewer" in row_words(app, VIEWER) and "Music" in row_words(app, KEPT)
              and "Data kept" in row_words(app, KEPT), [row_words(app, VIEWER), row_words(app, KEPT)])
        check("files-apps.no-data-said", "No data yet" in row_words(app, TWIN_A)
              and "No data yet" not in row_words(app, TWIN_B), [row_words(app, TWIN_A), row_words(app, TWIN_B)])

        # One press selects and starts nothing. Two start it, and so do Return and the menu.
        count = len(log.read_text().split())
        time.sleep(0.6)
        point(app, row(app, VIEWER))
        check("files-apps.select-only", starts(log, count, 6) == [] and selected(app, VIEWER), log.read_text())
        for name, press in (("double-press", lambda: (time.sleep(0.6), point(app, row(app, VIEWER)), pointer("click"))),
                            ("return", lambda: (time.sleep(0.6), key("Return"))),
                            ("shortcut", lambda: (time.sleep(0.6), key("ctrl+o")))):
            count = len(log.read_text().split())
            press()
            got = starts(log, count)
            check(f"files-apps.start-{name}", got == [VIEWER], got)
        count = len(log.read_text().split())
        items = menu(app, VIEWER)
        check("files-apps.menu-installed", items["open"] and items["showData"] and not items["trash"]
              and not items["reset"] and not items["deleteData"], [n for n, found in items.items() if found])
        click(app, "files-apps-actions-menu-open")
        got = starts(log, count)
        check("files-apps.start-menu", got == [VIEWER], got)

        # Removing is not offered: its keys do nothing, and the data is where it was.
        point(app, row(app, VIEWER))
        key("ctrl+BackSpace")
        key("Delete")
        time.sleep(0.8)
        check("files-apps.no-removal", (data / "saved.txt").read_text() == "kept words" and row(app, VIEWER)
              and not node(app, "files-apps-confirmation"), dialog(app, "files-apps-confirmation"))

        # A program that has gone: said in a dialog.
        (root / BROKEN).unlink()
        time.sleep(0.6)
        point(app, row(app, BROKEN))
        pointer("click")
        said = wait_for(lambda: "couldn’t be started" in dialog(app, "files-apps-problem"), 300)
        check("files-apps.start-failed", said, [dialog(app, "files-apps-problem"), log.read_text()])
        capture(app, "apps-start-failed")
        dismiss(app, "files-apps-problem")

        # A removed app is not started.
        count = len(log.read_text().split())
        time.sleep(0.6)
        point(app, row(app, KEPT))
        pointer("click")
        check("files-apps.uninstalled-said", wait_for(lambda: "is uninstalled" in dialog(app, "files-apps-problem"), 30)
              and starts(log, count, 4) == [], dialog(app, "files-apps-problem"))
        dismiss(app, "files-apps-problem")
        items = menu(app, KEPT)
        check("files-apps.menu-removed", items["showData"] and not items["open"] and not items["deleteData"],
              [n for n, found in items.items() if found])
        close_menu(app)

        # Off only where it is known that there is none.
        items = menu(app, TWIN_A)
        check("files-apps.data-none-off", "disabled" in (items["showData"].get("states") or []), items["showData"])
        close_menu(app)
        items = menu(app, TWIN_B)
        check("files-apps.data-unknown-on", "disabled" not in (items["showData"].get("states") or []), items["showData"])
        click(app, "files-apps-actions-menu-showData")
        check("files-apps.data-unknown-said",
              wait_for(lambda: "can’t tell" in dialog(app, "files-apps-confirmation"), 30),
              dialog(app, "files-apps-confirmation"))
        dismiss(app, "files-apps-confirmation")

        # The app goes while its menu is open: the menu's press is not for another record.
        items = menu(app, VIEWER)
        before = row(app, VIEWER)
        count = len(log.read_text().split())
        entry = (entries / f"{VIEWER}.desktop").read_text()
        (entries / f"{VIEWER}.desktop").unlink()
        change(installation="i-gone")
        gone = wait_for(lambda: row(app, VIEWER) is None, 100)
        check("files-apps.removal-followed", gone, [before, row(app, VIEWER)])
        if node(app, "files-apps-actions-menu-open"):
            click(app, "files-apps-actions-menu-open")
        check("files-apps.stale-menu", starts(log, count, 6) == [], log.read_text())
        key("Escape")
        (entries / f"{VIEWER}.desktop").write_text(entry)
        check("files-apps.install-followed", wait_for(lambda: row(app, VIEWER), 100), row(app, VIEWER))

        # A question closes when the record it is about is replaced.
        items = menu(app, VIEWER)
        click(app, "files-apps-actions-menu-showData")
        check("files-apps.question", wait_for(lambda: node(app, "files-apps-confirmation"), 30), words(app.tree())[-300:])
        change(installation="i-again")
        check("files-apps.question-closes", wait_for(lambda: not node(app, "files-apps-confirmation"), 100),
              dialog(app, "files-apps-confirmation"))

        # What cannot be read is said, and the installed apps stay.
        answers.write_text("fail")
        check("files-apps.unread-said",
              wait_for(lambda: any("couldn’t check for uninstalled" in str(n.get("label")) for n in nodes(app)), 100)
              and row(app, VIEWER), words(app.tree())[-400:])
        capture(app, "apps-unread")
        change()
        check("files-apps.read-again",
              wait_for(lambda: not any("couldn’t check for uninstalled" in str(n.get("label")) for n in nodes(app)), 100),
              words(app.tree())[-400:])

        click(app, "files-toolbar-view-icons")
        check("files-apps.icons", wait_for(lambda: row(app, VIEWER) and row(app, KEPT), 40),
              [str(n.get("id")) for n in nodes(app) if str(n.get("id", "")).startswith("files-apps")][:12])
        capture(app, "apps-icons")
        count = len(log.read_text().split())
        time.sleep(0.6)
        point(app, row(app, VIEWER))
        pointer("click")
        got = starts(log, count)
        check("files-apps.icons-start", got == [VIEWER], got)
        click(app, "files-toolbar-view-list")
        wait_for(lambda: row(app, VIEWER), 40)

        # Show App Data opens the app's folder in Apps, after the question.
        menu(app, VIEWER)
        click(app, "files-apps-actions-menu-showData")
        wait_for(lambda: node(app, "files-apps-confirmation"), 30)
        capture(app, "apps-data-question")
        buttons = [n for n in walk(node(app, "files-apps-confirmation")) if n.get("role") == "button"]
        click(app, next(n["id"] for n in buttons if n.get("label") == "Show App Data"))
        check("files-apps.data-shown", wait_for(lambda: node(app, "files-table-data"), 60),
              [str(n.get("id")) for n in nodes(app) if str(n.get("id", "")).startswith("files-table-")])
        capture(app, "apps-data")
        calls = set((root / "answers.json.calls").read_text().split())
        check("files-apps.only-reads", calls <= {"List", "Watch"}, calls)
    finally:
        app.stop()
        service.terminate()
        account.chmod(0o755)
        (account / "trash").chmod(0o755)
        if failures:
            print(Path(app.err_path).read_text()[-4000:], flush=True)


def main():
    bundle = str(APP / "dist" / "app.mjs")
    output = KIT.parent / "build"
    output.mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory(dir=output, prefix="files-apps-window-") as root:
        run(Path(root).resolve(), bundle)


if __name__ == "__main__":
    main()
    sys.exit(len(failures))
