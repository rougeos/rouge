"""Open documents from the shipped Files bundle, in Kit's headless Linux session (T2992).

The receiving apps are stand-ins: desktop entries whose program records which app got which path,
and what the file held then. The opener finds and starts them as it does any app.

    open.py views     opening from the three views, several files, a replaced one, what can't be opened
    open.py choices   asking which app, Open With…, and what the columns view opens

Each is a part of its own, with its own window and folders, so that the two can run at once (T3243).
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
from stand_in_apps import after, received, receiving

VIEWS = {"list": "files-table", "icons": "files-icons", "columns": "files-columns-0"}
ODD = "Über “notes” $(touch x) %f 'q'.txt"
PICTURE = "Photo.png"


def install(root, account):
    """The stand-ins, in a data folder of their own that comes before the system's."""
    receiver, log = receiving(root)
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

    # Open With… is right below Open in the menu of the file.
    point(app, f"{pane}-{PICTURE}", "rclick")
    first, below = f"{pane}-context-menu-open", f"{pane}-context-menu-openWith"
    shown = wait_for(lambda: node(app, first) and node(app, below))
    check(f"files-open.{view}-menu-open-with", shown and node(app, first)["bounds"][1] < node(app, below)["bounds"][1],
          [node(app, first), node(app, below)])
    key("Escape")
    wait_for(lambda: not node(app, below))

    count = len(received(log))
    point(app, f"{pane}-{PICTURE}", "rclick")
    item = f"{pane}-context-menu-open"
    wait_for(lambda: node(app, item))
    click(app, item)
    got = after(log, count)
    check(f"files-open.{view}-menu", got == [["Viewer", path, "picture"]], got)

    # A run of presses is one Open (T2998).
    for route, presses in (("double-press", 2), ("three-presses", 3), ("four-presses", 4)):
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


def double(app, ident):
    time.sleep(0.6)
    point(app, ident)
    pointer("click")


def columns(app, home, log):
    """A first press can move the panes: a left column becomes the current one, and the preview of a
    deep folder scrolls the strip. Nothing but what was pressed may open."""
    click(app, "files-toolbar-view-columns")
    wait_for(lambda: node(app, "files-columns-0-Music"))
    count = len(received(log))
    double(app, "files-columns-0-Music")
    moved = wait_for(lambda: focused(app) == ["files-columns-1"])
    check("files-open.columns-folder-double-press", moved and after(log, count, 4) == []
          and node(app, "files-columns-1-Albums") and not node(app, "files-columns-2"), focused(app))
    # A left column: its own folder's file, not the current folder's of the same name.
    time.sleep(0.6)
    count = len(received(log))
    double(app, "files-columns-0-" + PICTURE)
    got = after(log, count)
    check("files-open.columns-left-column", got == [["Viewer", str(home / PICTURE), "another picture"]], got)
    # The usual way: one press shows a folder's column, and a file there is opened from it.
    time.sleep(0.6)
    point(app, "files-columns-0-Music")
    wait_for(lambda: node(app, "files-columns-1-" + PICTURE))
    count = len(received(log))
    double(app, "files-columns-1-" + PICTURE)
    got = after(log, count)
    check("files-open.columns-shown-folder", got == [["Viewer", str(home / "Music" / PICTURE), "the other picture"]], got)
    check("files-open.columns-takes-over", wait_for(lambda: selected(app, "files-columns-1", PICTURE)), focused(app))
    key("Left")
    wait_for(lambda: focused(app) == ["files-columns-0"])
    # Deep enough for the strip to scroll as the preview comes in.
    double(app, "files-columns-0-Music")
    wait_for(lambda: node(app, "files-columns-1-Albums"))
    double(app, "files-columns-1-Albums")
    wait_for(lambda: node(app, "files-columns-2-Live"))
    double(app, "files-columns-2-Live")
    wait_for(lambda: node(app, "files-columns-3-Deep.png"))
    time.sleep(0.6)
    before = node(app, "files-columns-3-Deep.png").get("bounds")
    count = len(received(log))
    double(app, "files-columns-3-Deep.png")
    got = after(log, count)
    deep = str(home / "Music" / "Albums" / "Live" / "Deep.png")
    check("files-open.columns-deep-double-press", got == [["Viewer", deep, "deep"]],
          [got, before, node(app, "files-columns-3-Deep.png").get("bounds")])
    # The same from a left column of a scrolled strip.
    time.sleep(0.6)
    before = node(app, "files-columns-2-Side.png").get("bounds")
    count = len(received(log))
    double(app, "files-columns-2-Side.png")
    got = after(log, count)
    side = str(home / "Music" / "Albums" / "Side.png")
    there = node(app, "files-columns-2-Side.png").get("bounds")
    check("files-open.columns-deep-left-column", got == [["Viewer", side, "side"]] and there == before,
          [got, before, there])


def to_start(app):
    """The window back in the Files folder by the Left key, its first column in view: one scrolled
    out of view lies under the sidebar."""
    def there():
        found = node(app, "files-columns-0")
        strip = node(app, "files-columns")
        return focused(app) == ["files-columns-0"] and found and found["bounds"][0] >= strip["bounds"][0]
    for _ in range(6):
        if there():
            return
        key("Left")
        wait_for(there, 3)
    raise AssertionError(["the first column did not come back", focused(app), node(app, "files-columns-0"), node(app, "files-columns")["bounds"]])


def in_columns(app, home, log):
    """What a column does right after the press that made its folder the window's, what a column of
    another folder does, and where the strip and the lists stand. Follows `columns`."""
    to_start(app)
    if not node(app, "files-columns-1-" + PICTURE):
        point(app, "files-columns-0-Music")
        wait_for(lambda: node(app, "files-columns-1-" + PICTURE))
    # A right press at once, in a column just pressed.
    time.sleep(0.6)
    point(app, "files-columns-1-" + PICTURE)
    pointer("rclick")
    check("files-open.columns-right-press-at-once", wait_for(lambda: node(app, "files-columns-1-context-menu-rename"), 20),
          focused(app))
    key("Escape")
    wait_for(lambda: not node(app, "files-columns-1-context-menu-rename"))
    # Another column's right press shows nothing and changes nothing, as before.
    time.sleep(0.6)
    point(app, "files-columns-0-" + PICTURE, "rclick")
    time.sleep(0.8)
    check("files-open.columns-right-press-elsewhere", not node(app, "files-columns-0-context-menu-rename")
          and not node(app, "files-columns-0-context-menu-open") and selected(app, "files-columns-1", PICTURE)
          and not selected(app, "files-columns-0", PICTURE), focused(app))
    # Return at once, in a column just pressed.
    time.sleep(0.6)
    point(app, "files-columns-0-Table.csv")
    key("Return")
    check("files-open.columns-return-at-once", wait_for(lambda: node(app, "files-columns-0-edit"), 20), focused(app))
    key("Escape")
    wait_for(lambda: not node(app, "files-columns-0-edit"))
    # A scrolled column keeps its place when the window leaves its folder and comes back.
    time.sleep(0.6)
    double(app, "files-columns-0-Music")
    wait_for(lambda: node(app, "files-columns-1-Albums"))
    double(app, "files-columns-1-Albums")
    wait_for(lambda: node(app, "files-columns-2-Z00.txt"))
    x, y = centre(app, "files-columns-2-Z00.txt")
    pointer("move", int(x), int(y))
    pointer("scroll", 240)
    app.inspect.idle(5)
    time.sleep(0.6)
    where = lambda: node(app, "files-columns-2-Z12.txt").get("bounds")
    before = where()
    point(app, "files-columns-2-Z12.txt")
    time.sleep(0.6)
    point(app, "files-columns-1-Albums")
    time.sleep(0.8)
    # The strip may move for the preview. The list's rows stay at their height.
    there = where()
    check("files-open.columns-scroll-kept", before and there and there[1] == before[1], [before, there])
    for dark in (True, False):
        app.inspect.call("appearance", dark=dark)
        app.inspect.idle(5)
        capture(app, f"open-columns-{'dark' if dark else 'light'}")
    # The third column is the last one in view. A press on a folder there shows its column and the
    # strip scrolls, so the second press lands on a row of that column. Neither is opened.
    to_start(app)
    time.sleep(0.6)
    double(app, "files-columns-0-Music")
    wait_for(lambda: node(app, "files-columns-1-Albums"))
    double(app, "files-columns-1-Albums")
    wait_for(lambda: node(app, "files-columns-2-Live"))
    time.sleep(0.6)
    before = node(app, "files-columns-2-Live").get("bounds")
    count = len(received(log))
    double(app, "files-columns-2-Live")
    got = after(log, count, 20)
    there = node(app, "files-columns-2-Live").get("bounds")
    landed = node(app, "files-columns-3-Deep.png") and selected(app, "files-columns-3", "Deep.png")
    check("files-open.columns-second-press-elsewhere", there != before and landed and got == [],
          [got, before, there, landed])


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
    new = home.parent.parent / "new.png"
    new.write_text("another picture")
    os.replace(new, home / PICTURE)
    time.sleep(0.8)
    count = len(received(log))
    point(app, "files-table-" + PICTURE)
    pointer("click")
    got = after(log, count)
    check("files-open.replaced", got == [["Viewer", str(home / PICTURE), "another picture"]], got)


def ask(app, log):
    time.sleep(0.6)
    count = len(received(log))
    point(app, "files-table-Table.csv")
    pointer("click")
    wait_for(lambda: node(app, "open-with-confirm"), 40)
    return count


def open_with(app, home, log, account):
    """No app is used for a .csv without asking: two list it. The desktop's dialog asks, in Files."""
    path = str(home / "Table.csv")
    closed = lambda: wait_for(lambda: not node(app, "open-with-confirm"))
    count = ask(app, log)
    check("files-open.open-with", node(app, "open-with-confirm") and received(log)[count:] == [], focused(app))
    for dark in (True, False):
        app.inspect.call("appearance", dark=dark)
        capture(app, f"open-with-{'dark' if dark else 'light'}")
    key("Escape")
    check("files-open.open-with-cancel", closed() and after(log, count, 4) == []
          and selected(app, "files-table", "Table.csv") and focused(app) == ["files-table"], focused(app))
    count = ask(app, log)
    key("Down")
    key("Return")
    got = after(log, count)
    check("files-open.open-with-once", closed() and len(got) == 1 and got[0][0] in ("Sheets", "Tables")
          and got[0][1:] == [path, "a,b"], got)
    count = ask(app, log)
    check("files-open.open-with-asks-again", node(app, "open-with-confirm"), focused(app))
    key("Down")
    click(app, "open-with-alternate")
    got = after(log, count)
    saved = (account / "config" / "mimeapps.list").read_text()
    chosen = got[0][0] if len(got) == 1 else "none"
    check("files-open.open-with-always", closed() and f"text/csv=org.example.{chosen}.desktop" in saved, [got, saved])
    count = ask(app, log)
    got = after(log, count)
    check("files-open.open-with-kept", not node(app, "open-with-confirm") and [line[0] for line in got] == [chosen], got)
    check("files-open.open-with-silent", not node(app, "files-open-problem"), dialog(app))


def choose_open_with(app, log):
    """A right press on the file and Open With…, which asks although the file has a default."""
    time.sleep(0.6)
    count = len(received(log))
    point(app, "files-table-Table.csv", "rclick")
    item = "files-table-context-menu-openWith"
    wait_for(lambda: node(app, item))
    click(app, item)
    wait_for(lambda: node(app, "open-with-confirm"), 40)
    return count


def open_with_command(app, home, log, account):
    """Open With… (T3243) on a file that has a default: Escape, Open Once and Always Open."""
    path = str(home / "Table.csv")
    saved = account / "config" / "mimeapps.list"
    closed = lambda: wait_for(lambda: not node(app, "open-with-confirm"))
    kept = next(name for name in ("Sheets", "Tables") if f"text/csv=org.example.{name}.desktop" in saved.read_text())
    other = "Tables" if kept == "Sheets" else "Sheets"
    rows = lambda: {name: next((n for n in walk(app.tree()) if str(n.get("id", "")).startswith(f"open-with-org.example.{name}")), None)
                    for name in (kept, other)}
    before = saved.read_text()

    count = choose_open_with(app, log)
    found = rows()
    check("files-open.with-command-shows-the-default", found[kept] and found[other]
          and "selected" in found[kept].get("states", []) and "Your default" in str(found[kept].get("label"))
          and "Your default" not in str(found[other].get("label")) and received(log)[count:] == [], found)
    for dark in (True, False):
        app.inspect.call("appearance", dark=dark)
        capture(app, f"open-with-default-{'dark' if dark else 'light'}")
    key("Escape")
    check("files-open.with-command-cancel", closed() and after(log, count, 4) == [] and saved.read_text() == before
          and selected(app, "files-table", "Table.csv") and wait_for(lambda: focused(app) == ["files-table"]),
          [focused(app), received(log)[count:]])

    for route, button in (("once", "open-with-confirm"), ("always", "open-with-alternate")):
        count = choose_open_with(app, log)
        click(app, rows()[other]["id"])
        click(app, button)
        got = after(log, count)
        default = kept if route == "once" else other
        check(f"files-open.with-command-{route}", closed() and got == [[other, path, "a,b"]]
              and f"text/csv=org.example.{default}.desktop" in saved.read_text(), [got, saved.read_text()])

    time.sleep(0.6)
    count = len(received(log))
    point(app, "files-table-Table.csv")
    pointer("click")
    got = after(log, count)
    check("files-open.with-command-new-default", not node(app, "open-with-confirm")
          and [line[0] for line in got] == [other], got)


def messages(app, home, log):
    cases = (
        ("no-app", "Sound.zip", "Couldn’t Open", "No installed app can open “Sound.zip”."),
        ("program", "Tool.AppImage", "Program Not Started",
         "“Tool.AppImage” is a program, and Rouge doesn’t start programs from files."),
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


def main(group):
    args = shlex.split(MANIFEST["scripts"]["start"])
    bundle = str(APP / args[args.index("--bundle") + 1])
    output = Path(os.environ.get("FILES_TEST_ROOT", KIT.parent / "build"))
    output.mkdir(exist_ok=True)
    # Not under /tmp: a file there is given to no app.
    with tempfile.TemporaryDirectory(dir=output, prefix=f"files-open-{group}-") as temporary:
        root = Path(temporary).resolve()
        account = root / "account"
        home = account / "files"
        (home / "Music" / "Albums" / "Live").mkdir(parents=True)
        (home / "Music" / PICTURE).write_text("the other picture")
        (home / "Music" / "Albums" / "Side.png").write_text("side")
        for number in range(40):
            (home / "Music" / "Albums" / f"Z{number:02}.txt").write_text("z")
        (home / "Music" / "Albums" / "Live" / "Deep.png").write_text("deep")
        # In `choices` the picture is already as `views` leaves it once it has replaced it.
        picture = "picture" if group == "views" else "another picture"
        for name, text in ((PICTURE, picture), (ODD, "words"), ("Sound.zip", "sound"), ("Table.csv", "a,b"),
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
            if group == "views":
                for view in VIEWS:
                    opens(app, home, log, view)
                several(app, home, log)
                replaced(app, home, log)
                messages(app, home, log)
            else:
                click(app, "files-toolbar-view-list")
                wait_for(lambda: node(app, "files-table-Table.csv"))
                open_with(app, home, log, account)
                open_with_command(app, home, log, account)
                columns(app, home, log)
                in_columns(app, home, log)
        finally:
            app.stop()
            account.chmod(0o755)
            if failures:
                print(Path(app.err_path).read_text()[-3000:], flush=True)


if __name__ == "__main__":
    if sys.argv[1:] not in (["views"], ["choices"]):
        sys.exit("usage: open.py views|choices")
    main(sys.argv[1])
    sys.exit(len(failures))
