"""Open documents from the shipped Files bundle, in Kit's headless Linux session (T2992).

The receiving apps are stand-ins: desktop entries whose program records which app got which path,
and what the file held then. The opener finds and starts them as it does any app.
"""
from pathlib import Path
import os
import shlex
import sys
import tempfile
import time

from check import APP, KIT, MANIFEST, account_folder, capture, launch_env
from kitapp import App, centre, pointer
from checks import check, failures
from driving import click, key, wait_for
from reading import focused, node, walk

VIEWS = {"list": "files-table", "icons": "files-icons", "columns": "files-columns-0"}
ODD = "Über “notes” $(touch x) %f 'q'.txt"
PICTURE = "Photo.png"

RECEIVER = """#!/bin/sh
name=$1
shift
for file; do
  printf '%s\\t%s\\t%s\\n' "$name" "$file" "$(cat -- "$file")" >>{log}
done
"""


def install(root, account):
    """The stand-ins, in a data folder of their own that comes before the system's."""
    log = root / "received"
    log.touch()
    receiver = root / "receive"
    receiver.write_text(RECEIVER.format(log=shlex.quote(str(log))))
    receiver.chmod(0o755)
    entries = root / "installed" / "applications"
    entries.mkdir(parents=True)
    for ident, name, kinds in (("org.example.Viewer", "Viewer", "image/png;text/plain;"),
                               ("org.example.Sheets", "Sheets", "text/csv;"),
                               ("org.example.Tables", "Tables", "text/csv;")):
        (entries / f"{ident}.desktop").write_text(
            f"[Desktop Entry]\nType=Application\nName={name}\nExec={receiver} {name} %F\nMimeType={kinds}\n")
    (account / "config").mkdir(exist_ok=True)
    (account / "config" / "mimeapps.list").write_text(
        "[Default Applications]\nimage/png=org.example.Viewer.desktop\ntext/plain=org.example.Viewer.desktop\n")
    return log


def received(log):
    return [line.split("\t") for line in log.read_text().splitlines()]


def after(log, count, tries=40):
    """What was received past `count` lines, once something was."""
    wait_for(lambda: len(received(log)) > count, tries)
    # A second handover would follow at once. Give it the time to show.
    time.sleep(0.8)
    return received(log)[count:]


def point(app, ident, button="click"):
    x, y = centre(app, ident)
    pointer("move", int(x), int(y))
    pointer(button)


def selected(app, pane, name):
    return "selected" in node(app, f"{pane}-{name}").get("states", [])


def dialog(app):
    found = node(app, "files-open-problem")
    return [found.get("label"), found.get("description") or [n.get("label") for n in walk(found) if n.get("role") == "text"]] if found else None


def opens(app, home, log, view):
    pane = VIEWS[view]
    click(app, "files-toolbar-view-" + view)
    wait_for(lambda: node(app, f"{pane}-{PICTURE}"))
    path = str(home / PICTURE)
    count = len(received(log))
    time.sleep(0.6)
    point(app, f"{pane}-{PICTURE}")
    check(f"files-open.{view}-select-only", after(log, count, 6) == [] and selected(app, pane, PICTURE),
          received(log)[count:])

    for route, press in (("keyboard", lambda: key("ctrl+o")), ("keyboard-down", lambda: key("ctrl+Down"))):
        count = len(received(log))
        press()
        got = after(log, count)
        check(f"files-open.{view}-{route}", got == [["Viewer", path, "picture"]], got)

    count = len(received(log))
    point(app, f"{pane}-{PICTURE}", "rclick")
    item = f"{pane}-context-menu-open"
    wait_for(lambda: node(app, item))
    click(app, item)
    got = after(log, count)
    check(f"files-open.{view}-menu", got == [["Viewer", path, "picture"]], got)

    # Kit's plain list has no double press: Columns has none until it does.
    if view != "columns":
        for route, presses in (("double-press", 2), ("two-double-presses", 4)):
            time.sleep(0.6)
            count = len(received(log))
            point(app, f"{pane}-{PICTURE}")
            for _ in range(presses - 1):
                pointer("click")
            got = after(log, count)
            check(f"files-open.{view}-{route}", got == [["Viewer", path, "picture"]], got)

    time.sleep(0.6)
    count = len(received(log))
    point(app, f"{pane}-{ODD}")
    wait_for(lambda: selected(app, pane, ODD))
    key("ctrl+o")
    got = after(log, count)
    check(f"files-open.{view}-unusual-name", got == [["Viewer", str(home / ODD), "words"]]
          and not (home / "x").exists(), got)
    check(f"files-open.{view}-stays", dialog(app) is None and selected(app, pane, ODD)
          and node(app, f"{pane}-{PICTURE}"), [dialog(app), focused(app)])

    count = len(received(log))
    point(app, f"{pane}-link.png")
    wait_for(lambda: selected(app, pane, "link.png"))
    key("ctrl+o")
    got = after(log, count, 6)
    check(f"files-open.{view}-link", got == [] and dialog(app) is None, got)


def several(app, home, log):
    click(app, "files-toolbar-view-list")
    count = len(received(log))
    click(app, "files-table-" + PICTURE)
    key("ctrl+a")
    key("ctrl+o")
    got = after(log, count, 6)
    check("files-open.folder-in-selection", got == [], got)
    click(app, "files-table-" + PICTURE)
    x, y = centre(app, "files-table-" + ODD)
    from driving import modclick
    modclick(app, "files-table-" + ODD, "ctrl")
    count = len(received(log))
    key("ctrl+o")
    got = after(log, count)
    check("files-open.several", sorted(line[1] for line in got) == sorted([str(home / PICTURE), str(home / ODD)]), got)


def replaced(app, home, log):
    new = home.parent / "new.png"
    new.write_text("another picture")
    os.replace(new, home / PICTURE)
    time.sleep(0.8)
    count = len(received(log))
    point(app, "files-table-" + PICTURE)
    pointer("click")
    got = after(log, count)
    check("files-open.replaced", got == [["Viewer", str(home / PICTURE), "another picture"]], got)


def messages(app, home, log):
    cases = (
        ("no-app", "Sound.zip", "Couldn’t Open", "No installed app can open “Sound.zip”."),
        ("program", "Tool.AppImage", "Program Not Started",
         "“Tool.AppImage” is a program, and Rouge doesn’t start programs from files."),
        ("no-default", "Table.csv", "No Default App", "No default app is chosen for “Table.csv”."),
        ("denied", "Secret.txt", "Couldn’t Open", "You don’t have permission to open “Secret.txt”."),
    )
    for name, file, title, sentence in cases:
        time.sleep(0.6)
        count = len(received(log))
        point(app, "files-table-" + file)
        pointer("click")
        found = wait_for(lambda: node(app, "files-open-problem"), 40)
        words = [n.get("label") for n in walk(found) if n.get("role") == "text"]
        said = found.get("label") == title and (found.get("description") == sentence or sentence in words)
        check(f"files-open.{name}", said and received(log)[count:] == [], dialog(app))
        for dark in (True, False):
            app.inspect.call("appearance", dark=dark)
            capture(app, f"open-{name}-{'dark' if dark else 'light'}")
        key("Return")
        check(f"files-open.{name}-dismissed", wait_for(lambda: not node(app, "files-open-problem"))
              and selected(app, "files-table", file), focused(app))
    check("files-open.unchanged", (home / "Sound.zip").read_text() == "sound"
          and (home / "Tool.AppImage").read_text() == "#!/bin/sh\ntouch ran\n"
          and not (home / "ran").exists(), sorted(p.name for p in home.iterdir()))


def main():
    args = shlex.split(MANIFEST["scripts"]["start"])
    bundle = str(APP / args[args.index("--bundle") + 1])
    output = Path(os.environ.get("FILES_TEST_ROOT", KIT.parent / "build"))
    output.mkdir(exist_ok=True)
    # Not under /tmp: a file there is given to no app.
    with tempfile.TemporaryDirectory(dir=output, prefix="files-open-") as temporary:
        root = Path(temporary).resolve()
        account = root / "account"
        home = account / "files"
        (home / "Music").mkdir(parents=True)
        for name, text in ((PICTURE, "picture"), (ODD, "words"), ("Sound.zip", "sound"), ("Table.csv", "a,b"),
                           ("Tool.AppImage", "#!/bin/sh\ntouch ran\n"), ("Secret.txt", "secret")):
            (home / name).write_text(text)
        (home / "link.png").symlink_to(PICTURE)
        (home / "Secret.txt").chmod(0)
        log = install(root, account)
        env = account_folder(account)
        launch_env(account)
        app = App(bundle=bundle, cwd=APP, size=None, args=args[args.index("--bundle") + 2:],
                  env={**env, "KIT_LANG": "en",
                       "XDG_DATA_DIRS": f"{root / 'installed'}:/usr/local/share:/usr/share"})
        try:
            app.wait_first_frame()
            app.wait_sockets()
            app.inspect.idle(5)
            for view in VIEWS:
                opens(app, home, log, view)
            several(app, home, log)
            replaced(app, home, log)
            messages(app, home, log)
        finally:
            app.stop()
            account.chmod(0o755)
            if failures:
                print(Path(app.err_path).read_text()[-3000:], flush=True)


if __name__ == "__main__":
    main()
    sys.exit(len(failures))
