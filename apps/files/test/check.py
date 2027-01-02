"""Run the shipped Files bundle against generated folders in Kit's headless Linux session."""
from pathlib import Path
import contextlib
import fcntl
import json
import os
import re
import shlex
import shutil
import subprocess
import sys
import tempfile
import time
from urllib.parse import quote

from PIL import Image, ImageStat

APP = Path(__file__).resolve().parents[1]
KIT = APP.parents[1] / "kit"
PEER = KIT / "packages/components/test/clipboard_peer.py"
sys.path.insert(0, str(KIT / "tests/lib"))
from kitapp import App, CLI, NODE, centre, find, pointer, window_rect
from checks import check, failures
from compositor import COMPOSITOR
from desktop_app import app_on_desktop
from driving import click, key, modclick, typed, wait_for
from reading import focused, in_view, node, walk


MANIFEST = json.loads((APP / "package.json").read_text())
SIZE = MANIFEST["kit"]["size"]


def launch_env(root):
    home = Path(root).resolve()
    data = home / "apps" / MANIFEST["kit"]["id"] / "data"
    data.mkdir(mode=0o700, parents=True, exist_ok=True)
    return {"HOME": str(home), "XDG_DATA_HOME": str(data)}


def account_folder(account):
    """An account's folder in the form the system makes it (T2983): nothing can be added, renamed
    or removed at its top, and files, apps and config stand in it. The Trash comes later."""
    env = launch_env(account)
    for name in ("files", "config"):
        (account / name).mkdir(exist_ok=True)
    # The standard folders as the system names them for a new account (D407). The sidebar's places are these.
    (account / "config" / "user-dirs.dirs").write_text('XDG_DOCUMENTS_DIR="$HOME/files/Documents"\n')
    account.chmod(0o555)
    return {**env, "XDG_CONFIG_HOME": str(account / "config"),
            "XDG_CACHE_HOME": str(account / "apps" / MANIFEST["kit"]["id"] / "cache")}


def make_trash(account):
    """As the system does at a sign-in. Files never makes one."""
    account.chmod(0o755)
    for name in ("trash/files", "trash/info"):
        (account / name).mkdir(mode=0o700, parents=True)
    (account / "trash").chmod(0o555)
    account.chmod(0o555)


@contextlib.contextmanager
def trash_account(account):
    """A generated account folder with its Trash, which Files finds by its own path."""
    (account / "files" / "Documents").mkdir(parents=True)
    env = account_folder(account)
    make_trash(account)
    try:
        yield {**env, "KIT_LANG": "en"}
    finally:
        # So that the temporary folder can be removed.
        account.chmod(0o755)
        (account / "trash").chmod(0o755)


def control_alt(code):
    """Control, Alt and the key of the kernel's number, from vinput's keyboard, whose US keymap has
    Alt as a keyboard of the desktop does. wtype's own keymap does not, and the app is told no Alt."""
    pipe = Path(os.environ.get("SESS_STATE") or Path.home() / "kit" / "sess") / "vinput"
    control, alt = 29, 56
    for line in (f"key {control} down", f"key {alt} down", "mods 12", f"key {code} down", f"key {code} up",
                 "mods 0", f"key {alt} up", f"key {control} up", "key-stop"):
        pipe.write_text(line + "\n")
        time.sleep(0.05)
    time.sleep(0.25)


def option_command_delete():
    """Option-Command-Delete: Control, Alt and Backspace here."""
    control_alt(14)


def check_size(app, name):
    rect = window_rect(app.p.pid)
    check(name, rect and [rect["width"], rect["height"]] == SIZE, rect)


def rows(app):
    listing = node(app, "files-table-list")
    return [item["id"].removeprefix("files-table-") for item in walk(listing) if item.get("role") == "row"]


def capture(app, name):
    # Keep the generated Home's tree beside its picture for focus and selection checks.
    folder = KIT.parent / "build" / "ci-logs" / "files-home"
    folder.mkdir(parents=True, exist_ok=True)
    app.inspect.idle(5)
    app.inspect.present()
    app.inspect.snapshot(str(folder / f"{name}.png"))
    (folder / f"{name}.json").write_text(json.dumps(app.tree(), indent=2))


def recovery(app, home, documents):
    """Start with the matching search in Documents and finish in Home (T866)."""
    table = "files-table"
    denied = "You don’t have permission to open this folder."

    def resize(size):
        app.inspect.call("resize", width=size[0], height=size[1])
        check(f"files-home.resize-{size[0]}", wait_for(lambda: app.inspect.call("layout")["window"] == size),
              app.inspect.call("layout")["window"])

    def state(name, pane, title, **actions):
        empty = pane + "-empty"
        status = wait_for(lambda: node(app, empty))
        buttons = [n.get("label") for n in walk(status) if n.get("role") == "button"]
        check("files-home." + name, status.get("role") == "status" and status.get("label") == title
              and buttons == list(actions.values()) and ("retry" not in actions or status.get("description") == denied),
              [status.get("label"), status.get("description"), buttons])
        if pane == table:
            headers = [n.get("label") for n in walk(node(app, table + "-header")) if n.get("role") == "columnheader"]
            check(f"files-home.{name}.headers", "Name" in headers and "Kind" in headers, headers)
        app.action(pane, "focus")
        wait_for(lambda: focused(app) == [pane])
        for action in actions:
            key("Tab")
            target = f"{empty}-{action}"
            check(f"files-home.{name}.tab-{action}", wait_for(lambda: focused(app) == [target])
                  and in_view(app, pane, target)[0], focused(app))
        for dark in (True, False):
            app.inspect.call("appearance", dark=dark)
            capture(app, name + ("-dark" if dark else "-light"))

    typed("x")
    resize(MANIFEST["kit"]["minSize"])
    state("no-matches", table, "No Matching Items", clear="Clear Search")
    key("space")
    check("files-home.clear-search", wait_for(lambda: rows(app) == documents and focused(app) == [table]),
          [rows(app), focused(app)])
    click(app, "files-toolbar-back")
    click(app, "files-table-Music")
    key("ctrl+o")
    state("empty-folder", table, "This Folder Is Empty", parent="Go Up")
    key("space")
    check("files-home.up-empty", wait_for(lambda: "selected" in node(app, "files-table-Music").get("states", [])
          and focused(app) == [table]), [rows(app), focused(app)])

    # The hosted session runs unprivileged. Restoring permissions leaves the
    # name alone, so Home's watcher won't retry the listing for us.
    pictures = home / "Pictures"
    (pictures / "Recovered.md").touch()
    pictures.chmod(0)
    try:
        click(app, "files-table-Pictures")
        key("ctrl+o")
        for view, pane in (("icons", "files-icons"), ("columns", "files-columns-1"), ("list", table)):
            click(app, "files-toolbar-view-" + view)
            state("denied-" + view, pane, "Can’t Open This Folder", parent="Go Up", retry="Retry")
        key("space")
        check("files-home.retry-still-denied", wait_for(lambda: node(app, table + "-empty").get("description") == denied
              and bool(node(app, table + "-empty-retry"))), focused(app))
        click(app, table + "-empty-parent")
        check("files-home.up-denied", wait_for(lambda: "selected" in node(app, "files-table-Pictures").get("states", [])),
              rows(app))
        click(app, "files-toolbar-back")
        app.action(table, "focus")
        wait_for(lambda: focused(app) == [table] and node(app, table + "-empty-retry"))
        key("Tab", "Tab")
        check("files-home.back-denied", focused(app) == [table + "-empty-retry"], focused(app))
    finally:
        pictures.chmod(0o700)
    key("space")
    # A fresh visit started a read. Check before the cache's two-second retry.
    check("files-home.retry", wait_for(lambda: rows(app) == ["Recovered.md"] and focused(app) == [table], tries=5),
          [rows(app), focused(app)])
    resize(SIZE)
    click(app, "files-toolbar-back")


def exercise(app, home):
    app.wait_first_frame()
    app.wait_sockets()
    # A window never opens blank (T590): its first frame has the sidebar in it. Nothing is waited for here.
    shown = [item.get("id") for item in walk(app.tree())]
    check("files-home.opens-with-its-content", "files-sidebar-list" in shown, len(shown))
    app.inspect.idle(5)
    check_size(app, "files-home.window-size")
    # The sidebar's list, and with it its fade and its scroll bar, starts on the content card's top line (T539).
    ids = ("files-sidebar-list", "files-split-content-panel")
    drawn = app.inspect.call("drawn", ids=list(ids)) or {}
    tops = [((drawn.get(i) or {}).get("bounds") or [None, None])[1] for i in ids]
    check("files-home.sidebar-top", None not in tops and abs(tops[0] - tops[1]) < 0.5, dict(zip(ids, tops)))
    ascending = ["Documents", "Music", "Pictures", ".profile", "A.txt", "Z.txt"]
    descending = ["Pictures", "Music", "Documents", "Z.txt", "A.txt", ".profile"]
    check("files-home.contents", rows(app) == ascending, rows(app))
    for dark in (True, False):
        app.inspect.call("appearance", dark=dark)
        app.inspect.idle(5)
        app.inspect.present()
        mode = "dark" if dark else "light"
        picture = KIT / f"tests/results/files-home-{mode}.png"
        app.inspect.snapshot(str(picture))
        # The empty part of the table fills most of this window. Check the
        # rendered appearance as well as the rows in the accessibility tree.
        with Image.open(picture) as image:
            luma = ImageStat.Stat(image.convert("L")).median[0]
        check(f"files-home.{mode}", (luma < 128) == dark and rows(app) == ascending,
              {"median_luma": luma, "rows": rows(app)})

    click(app, "files-table-h-name")
    check("files-home.descending", rows(app) == descending, rows(app))
    click(app, "files-table-h-name")
    check("files-home.ascending", rows(app) == ascending, rows(app))

    # Hiding the focused divider moves the keyboard into the folder. The
    # toolbar brings the sidebar back at its last width without a new visit.
    divider = "files-split-divider-sidebar"

    def sidebar_width():
        return ((app.inspect.drawn("files-split-sidebar") or {}).get("bounds") or [0, 0, 0])[2]

    app.action(divider, "focus")
    key("Right")
    check("files-home.resize-sidebar", wait_for(lambda: sidebar_width() == 201), sidebar_width())
    key("Return")
    check("files-home.hide-sidebar", wait_for(lambda: not node(app, divider) and focused(app) == ["files-table"]),
          focused(app))
    click(app, "files-toolbar-sidebar")
    check("files-home.restore-sidebar", wait_for(lambda: sidebar_width() == 201) and rows(app) == ascending,
          [sidebar_width(), rows(app)])

    # A first click hints the child. Record every frame through the open, including
    # the old selection. The first different set of rows must be the entire child.
    click(app, "files-table-Documents")
    states = node(app, "files-table-Documents").get("states", [])
    check("files-home.select", "selected" in states, states)
    # Let the selection click expire so the next two presses form a double click.
    time.sleep(0.6)
    child = [".private", "Guide.md"]
    app.inspect.call("lists", record=True)
    pointer("click")
    pointer("click")
    wait_for(lambda: rows(app) == child)
    app.inspect.idle(5)
    app.inspect.present()
    trace = app.inspect.call("lists", record=False)
    frames = trace["drawn"]
    # The renderer returns an unordered map. Reconstruct the order of the
    # fixture's row IDs from their painted positions and reject a partial frame.
    ids = {"files-table-" + name: name for name in ascending + child}
    seen = []
    for frame in frames:
        positions = sorted((n["rect"][1], ids[key]) for key, n in frame["nodes"].items()
                           if key in ids and n["opacity"] >= 0.99 and not n["exiting"])
        seen.append([name for _, name in positions])
    first = next((i for i, frame in enumerate(seen) if frame != ascending), len(seen))
    presses = [event["at"] for event in trace["buttons"] if event["down"]]
    elapsed = frames[first]["at"] - presses[1] if first < len(seen) and len(presses) == 2 else None
    check("files-home.first-changed-frame", elapsed is not None and elapsed >= 0
          and all(frame == child for frame in seen[first:]),
          {"second_press_to_first_changed_draw_ms": elapsed, "rows": seen[first:first + 4]})
    check("files-home.child-order", rows(app) == child, rows(app))

    added = home / "Documents" / "Plan.md"
    added.touch()
    check("files-home.add", wait_for(lambda: rows(app) == child + ["Plan.md"]), rows(app))
    added.unlink()
    check("files-home.remove", wait_for(lambda: rows(app) == child), rows(app))
    click(app, "files-toolbar-back")
    check("files-home.back", rows(app) == ascending and "selected" in
          node(app, "files-table-Documents").get("states", []), rows(app))

    # Keep the same selection and Forward visit through all three views.
    def selected(item):
        return "selected" in node(app, item).get("states", [])

    def documents():
        return [item["id"].removeprefix("files-columns-1-") for item in walk(node(app, "files-columns-1-list"))
                if item.get("role") == "option"]

    click(app, "files-toolbar-view-icons")
    check("files-home.large-icons", wait_for(lambda: selected("files-icons-Documents")),
          node(app, "files-icons-Documents").get("states", []))
    click(app, "files-toolbar-view-columns")
    check("files-home.columns", wait_for(lambda: selected("files-columns-0-Documents") and documents() == child),
          documents())
    added.touch()
    check("files-home.columns-add", wait_for(lambda: documents() == child + ["Plan.md"]), documents())
    added.unlink()
    check("files-home.columns-remove", wait_for(lambda: documents() == child), documents())
    click(app, "files-toolbar-view-list")
    check("files-home.list-again", wait_for(lambda: selected("files-table-Documents") and rows(app) == ascending),
          rows(app))
    click(app, "files-toolbar-forward")
    check("files-home.forward", rows(app) == child, rows(app))
    click(app, "files-toolbar-search")
    typed("guide")
    check("files-home.search", rows(app) == ["Guide.md"], rows(app))
    recovery(app, home, child)

    # Linux permits names with undecodable bytes. Identify the rendered
    # rows by their labels, independently of the app's internal key format.
    names = [
        (b"Note-\xff", r"Note-\xFF ⟨/FF⟩"),
        (b"Note-\xfe", r"Note-\xFE"),
        ("Note-�".encode(), "Note-�"),
        (br"Note-\xFF", r"Note-\xFF"),
    ]
    for index, (raw, _) in enumerate(names):
        folder = home / os.fsdecode(raw)
        folder.mkdir()
        (folder / f"marker-{index}").touch()

    def byte_rows():
        return [item for item in walk(node(app, "files-table-list")) if item.get("role") == "row"
                and "Note-" in (item.get("label") or "")]

    wait_for(lambda: len(byte_rows()) == len(names))
    entries = byte_rows()
    labels = [item["label"] for item in entries]
    check("files-home.byte-rows", len(set(labels)) == len(names)
          and len({item["id"] for item in entries}) == len(names), labels)
    for index, (_, label) in enumerate(names):
        matches = [item["id"] for item in entries if label in item["label"]
                   and ("⟨/" in label) == ("⟨/" in item["label"])]
        check(f"files-home.label-{index}", len(matches) == 1, labels)
        if len(matches) != 1:
            continue
        row = matches[0]
        x, y = centre(app, row)
        pointer("move", int(x), int(y))
        pointer("click")
        pointer("click")
        marker = [f"marker-{index}"]
        check(f"files-home.open-{index}", wait_for(lambda: rows(app) == marker), rows(app))
        click(app, "files-toolbar-back")
        states = node(app, row).get("states", [])
        check(f"files-home.selected-{index}", "selected" in states, states)


def trash_unavailable(app, home):
    """The generated account has no Trash yet. Every route must explain the refusal and keep both files."""
    dialog = "files-trash-problem"
    originals = {"A.txt": b"first", "Z.txt": b"last"}
    click(app, "files-table-Z.txt")
    for route, shortcut in (("delete", "Delete"), ("shortcut", "ctrl+BackSpace"), ("menu", None)):
        if shortcut:
            key(shortcut)
        else:
            # Open the row menu on A while Z is still selected.
            check("files-home.trash-selection", "selected" in node(app, "files-table-Z.txt").get("states", []),
                  focused(app))
            x, y = centre(app, "files-table-A.txt")
            pointer("move", int(x), int(y))
            pointer("rclick")
            action = "files-table-context-menu-moveToTrash"
            item = wait_for(lambda: node(app, action))
            check("files-home.trash-command", item.get("role") == "menuitem" and item.get("label") == "Move to Trash", item)
            if not item:
                key("Escape")
                return
            click(app, action)

        problem = wait_for(lambda: node(app, dialog))
        words = [n.get("label") for n in walk(problem) if n.get("role") == "text"]
        check(f"files-home.trash-{route}", problem.get("role") == "dialog" and problem.get("label") == "Trash Unavailable"
              and "Files can’t access Trash for this account. Try signing out and back in." in words,
              [problem.get("label"), words, focused(app)])
        if problem:
            if route == "menu":
                capture(app, "trash-unavailable")
            key("Return")
        kept = {name: (home / name).read_bytes() for name in originals if (home / name).is_file()}
        check(f"files-home.trash-{route}-kept", kept == originals and not node(app, dialog), [kept, focused(app)])

    # Several items: the command stays on, and nothing moves without a Trash.
    listed = {path.name for path in home.iterdir()}
    click(app, "files-table-Z.txt")
    key("ctrl+a")
    both = lambda: all("selected" in node(app, "files-table-" + name).get("states", []) for name in originals)
    check("files-home.trash-several-selected", wait_for(both), focused(app))
    key("Delete")
    problem = wait_for(lambda: node(app, dialog))
    check("files-home.trash-several", problem.get("label") == "Trash Unavailable", [problem.get("label"), focused(app)])
    if problem:
        key("Return")
    check("files-home.trash-several-kept", {path.name for path in home.iterdir()} == listed
          and not node(app, dialog) and both(), [sorted(listed), focused(app)])
    click(app, "files-table-Z.txt")


def trash_moves(app, account, home):
    """T2985. trash stands beside files in the account's folder. A move there and its Undo are each
    one rename: the same file, never a copy."""
    source, payloads = home / "Z.txt", account / "trash" / "files"

    def identity(path):
        found = path.stat()
        return found.st_dev, found.st_ino

    def held():
        return [path for path in payloads.iterdir()]

    original = identity(source)
    # Apart from the last press on this row: two close together open the file (T2992).
    time.sleep(0.6)
    click(app, "files-table-Z.txt")
    key("Delete")
    moved = wait_for(lambda: not source.exists() and len(held()) == 1 and "Z.txt" not in rows(app))
    payload = held()[0] if held() else None
    records = [path.read_text() for path in (account / "trash" / "info").iterdir()]
    check("files-home.trash-moved", moved and identity(payload) == original and payload.read_bytes() == b"last"
          and len(records) == 1 and "Path=Z.txt" in records[0].splitlines()
          and not node(app, "files-trash-problem"), [moved, str(payload), records, focused(app)])
    capture(app, "trash-moved")
    key("ctrl+z")
    back = wait_for(lambda: source.is_file() and not held() and "Z.txt" in rows(app))
    check("files-home.trash-undone", back and identity(source) == original and source.read_bytes() == b"last"
          and not list((account / "trash" / "info").iterdir()), [back, held(), focused(app)])


def menu_item(app, command):
    """The menu bar's item of a command, as the window publishes it."""
    return next(item for menu in app.inspect.call("commands")["menus"] for item in menu["items"]
                if item.get("id") == command)


def in_sidebar(app):
    return any(str(target).startswith("files-sidebar") for target in focused(app))


def copy_paste(app, home):
    """T3072. Copy and Paste by real keys and by the item's menu. Nothing there is ever replaced."""
    source, documents = home / "Z.txt", home / "Documents"

    def quiet():
        return wait_for(lambda: not node(app, "files-transfer-window"), 100)

    # Apart from the last press on this row: two close together open the file (T2992).
    time.sleep(0.6)
    click(app, "files-table-Z.txt")
    key("ctrl+c")
    key("ctrl+v")
    beside = home / "Z 2.txt"
    check("files-home.paste-beside", wait_for(lambda: beside.is_file() and beside.read_bytes() == b"last")
          and source.read_bytes() == b"last", [rows(app), focused(app)])
    capture(app, "paste-beside")
    check("files-home.paste-window-goes", quiet(), focused(app))
    # The transfer window has come and gone: the keys are the listing's again.
    key("ctrl+v")
    third = home / "Z 3.txt"
    check("files-home.paste-again", wait_for(lambda: third.is_file() and third.read_bytes() == b"last"), focused(app))
    quiet()

    # A field keeps the keys for its own text.
    click(app, "files-toolbar-search")
    key("ctrl+v")
    time.sleep(1)
    check("files-home.paste-in-search", not (home / "Z 4.txt").exists(), focused(app))
    key("Escape")
    for path in (beside, third):
        path.unlink()
    check("files-home.paste-removed", wait_for(lambda: "Z 2.txt" not in rows(app) and "Z 3.txt" not in rows(app)), rows(app))

    # T3185. A folder chosen in the sidebar leaves the keyboard there, and Paste goes into it.
    arrived = documents / "Z.txt"
    time.sleep(0.6)
    click(app, "files-table-Z.txt")
    key("ctrl+c")
    click(app, "files-sidebar-Documents")
    check("files-home.paste-sidebar-folder", wait_for(lambda: "Guide.md" in rows(app)) and in_sidebar(app),
          [rows(app), focused(app)])
    check("files-home.paste-sidebar-menu", wait_for(lambda: menu_item(app, "edit.paste")["isEnabled"]),
          menu_item(app, "edit.paste"))
    key("ctrl+v")
    check("files-home.paste-sidebar-key", wait_for(lambda: arrived.is_file() and arrived.read_bytes() == b"last"),
          [os.listdir(documents), focused(app)])
    quiet()
    arrived.unlink()
    wait_for(lambda: "Z.txt" not in rows(app))

    # Behind an open context menu, neither Paste nor Select All reaches the folder.
    time.sleep(0.6)
    x, y = centre(app, "files-table-Guide.md")
    pointer("move", int(x), int(y))
    pointer("rclick")
    wait_for(lambda: node(app, "files-table-context-menu-copy"))
    check("files-home.paste-behind-menu-off", wait_for(lambda: not menu_item(app, "edit.paste")["isEnabled"]),
          menu_item(app, "edit.paste"))
    key("ctrl+v")
    time.sleep(1)
    check("files-home.paste-behind-menu", not arrived.exists() and not node(app, "files-transfer-window"),
          os.listdir(documents))
    key("Escape")
    wait_for(lambda: not node(app, "files-table-context-menu-copy"))
    sidebar_in_views(app, documents)
    click(app, "files-sidebar-/")
    check("files-home.paste-sidebar-back", wait_for(lambda: "Z.txt" in rows(app) and "Documents" in rows(app)), rows(app))

    time.sleep(0.6)
    click(app, "files-table-Z.txt")
    x, y = centre(app, "files-table-Z.txt")
    pointer("move", int(x), int(y))
    pointer("rclick")
    item = wait_for(lambda: node(app, "files-table-context-menu-copy"))
    check("files-home.copy-item", item.get("label") == "Copy", item)
    capture(app, "copy-menu")
    click(app, "files-table-context-menu-copy")
    time.sleep(0.6)
    click(app, "files-table-Documents")
    key("ctrl+o")
    check("files-home.paste-folder", wait_for(lambda: "Guide.md" in rows(app)), rows(app))
    (documents / "Z.txt").write_bytes(b"mine")
    wait_for(lambda: "Z.txt" in rows(app))
    click(app, "files-table-Guide.md")
    key("ctrl+v")
    check("files-home.paste-taken", bool(wait_for(lambda: node(app, "files-transfer-window")))
          and (documents / "Z.txt").read_bytes() == b"mine", focused(app))
    capture(app, "paste-taken")


def sidebar_in_views(app, documents):
    """T3185. With the keyboard in the sidebar, in each view: Select All selects the folder shown and
    takes the keyboard there, so that Copy acts on it; in Columns, Paste goes into that folder."""
    notes = documents / "Notes.txt"
    notes.write_bytes(b"notes")
    wait_for(lambda: "Notes.txt" in rows(app))
    for view, press, place in (("list", "ctrl+2", "files-table-"), ("icons", "ctrl+1", "files-icons-"),
                               ("columns", "ctrl+3", "files-columns-1-")):
        key(press)
        wait_for(lambda: node(app, place + "Guide.md"), 40)
        time.sleep(0.6)
        # The folder already shown: the keyboard stays in the sidebar in every view.
        click(app, "files-sidebar-Documents")
        check(f"files-home.sidebar-{view}-keyboard", wait_for(lambda: in_sidebar(app)), focused(app))

        def chosen():
            return [name for name in ("Guide.md", "Notes.txt") if "selected" in node(app, place + name).get("states", [])]

        key("ctrl+a")
        check(f"files-home.sidebar-{view}-select-all", wait_for(lambda: len(chosen()) == 2) and not in_sidebar(app),
              [chosen(), focused(app)])
        check(f"files-home.sidebar-{view}-copy-on", wait_for(lambda: menu_item(app, "edit.copy")["isEnabled"]),
              menu_item(app, "edit.copy"))
    # In Columns, from the sidebar, into the folder shown. The file copied before is still the one.
    time.sleep(0.6)
    click(app, "files-sidebar-Documents")
    wait_for(lambda: in_sidebar(app))
    key("ctrl+v")
    arrived = documents / "Z.txt"
    check("files-home.sidebar-columns-paste", wait_for(lambda: arrived.is_file() and arrived.read_bytes() == b"last"),
          [os.listdir(documents), focused(app)])
    wait_for(lambda: not node(app, "files-transfer-window"), 100)
    arrived.unlink()
    notes.unlink()
    key("ctrl+2")
    wait_for(lambda: node(app, "files-table-Guide.md") and "Notes.txt" not in rows(app), 40)


def copied_and_pasted(account, bundle):
    home = account / "files"
    (home / "Documents").mkdir(parents=True)
    (home / "Documents" / "Guide.md").touch()
    (home / "Z.txt").write_bytes(b"last")
    env = account_folder(account)
    app = None
    try:
        app = App(bundle=bundle, cwd=APP, size=None, env={**env, "KIT_LANG": "en"})
        app.wait_first_frame()
        app.wait_sockets()
        app.inspect.idle(5)
        copy_paste(app, home)
    finally:
        if app:
            app.stop()
        # So that the temporary folder can be removed.
        account.chmod(0o755)


def sway_windows(pid):
    """Where sway has the program's windows, by their ids: left, top, right and bottom."""
    tree = json.loads(subprocess.run(["swaymsg", "-t", "get_tree", "-r"], capture_output=True, text=True,
                                     timeout=5, check=True).stdout)
    found, stack = {}, [tree]
    while stack:
        n = stack.pop()
        if n.get("pid") == pid and n.get("type") in ("con", "floating_con"):
            r = n["rect"]
            found[n["id"]] = (r["x"], r["y"], r["x"] + r["width"], r["y"] + r["height"])
        stack += n.get("nodes", []) + n.get("floating_nodes", [])
    return found


def through_the_clipboard(account, bundle):
    """T3072. The system's clipboard, by real keys: between two windows, with a program that is not
    ours, and after Files has quit. Only this generated folder is read or written."""
    home = account / "files"
    (home / "Documents" / "Trip").mkdir(parents=True)
    (home / "Documents" / "Guide.md").write_bytes(b"guide")
    (home / "Documents" / "Trip" / "plan.txt").write_bytes(b"plan")
    (home / "Documents" / "Trip" / "latest").symlink_to("plan.txt")
    (home / "Locked").mkdir()
    (home / "Z.txt").write_bytes(b"last")
    (home / "Locked").chmod(0o555)
    env = account_folder(account)
    peers = []
    app = None

    def start():
        app = App(bundle=bundle, cwd=APP, size=None, env={**env, "KIT_LANG": "en"})
        app.wait_first_frame()
        app.wait_sockets()
        app.inspect.idle(5)
        return app

    def to(pid):
        subprocess.run(["swaymsg", f"[pid={pid}] focus"], capture_output=True, timeout=5, check=True)
        time.sleep(0.5)

    def uri(path):
        return ("file://" + quote(os.fsencode(path)) + "\r\n").encode()

    def peer(mode, *args):
        """Kit's program of another kind (T3076). It needs the keyboard to copy and to read."""
        said = account.parent / f"{account.name}-peer-{len(peers)}.log"
        log = open(said, "w")
        proc = subprocess.Popen([sys.executable, str(PEER), mode, *args], stdout=log, stderr=subprocess.STDOUT)
        log.close()
        proc.log = said
        proc.said = lambda: said.read_text().split("\n")
        peers.append(proc)
        check("files-home.clipboard-peer", wait_for(lambda: ("copied" if mode == "offer" else "window") in proc.said(), 40),
              proc.said())
        return proc

    def end_peers():
        while peers:
            proc = peers.pop()
            proc.kill()
            proc.wait()
            proc.log.unlink()

    def offer(uris=None, text=b"words"):
        """Another program copies, and the keyboard comes back to Files."""
        end_peers()
        kinds = {"text/plain;charset=utf-8": text}
        if uris is not None:
            kinds["text/uri-list"] = uris
        spec = {}
        for number, (kind, data) in enumerate(kinds.items()):
            path = account.parent / f"{account.name}-offer-{number}"
            path.write_bytes(data)
            spec[kind] = str(path)
        peer("offer", json.dumps(spec))
        to(app.p.pid)

    def beside():
        """The menu beside the items, by a right press under the last row."""
        rect = window_rect(app.p.pid)
        pointer("move", int(rect["x"] + rect["width"] * 0.7), int(rect["y"] + rect["height"] - 40))
        pointer("rclick")
        time.sleep(0.6)
        return node(app, "files-table-context-menu-paste")

    def told():
        dialog = wait_for(lambda: node(app, "files-paste-problem"), 40)
        return [item.get("label") for item in walk(dialog or {}) if item.get("label")]

    def refused(name, sentence):
        before = sorted(os.listdir(home))
        key("ctrl+v")
        said = told()
        capture(app, name)
        check(f"files-home.{name}", sentence in said and sorted(os.listdir(home)) == before, [said, os.listdir(home)])
        key("Return")
        check(f"files-home.{name}-closes", wait_for(lambda: not node(app, "files-paste-problem")), told())

    def quiet():
        return wait_for(lambda: not node(app, "files-transfer-window"), 100)

    def select(name):
        time.sleep(0.6)
        click(app, f"files-table-{name}")

    try:
        app = start()
        # T3185. A window just opened, before any press in it.
        offer(uri(home / "Documents" / "Guide.md"))
        at_start = focused(app)
        key("ctrl+v")
        check("files-home.paste-just-opened", wait_for(lambda: (home / "Guide.md").is_file(), 40),
              [at_start, os.listdir(home)])
        quiet()
        (home / "Guide.md").unlink()
        wait_for(lambda: "Guide.md" not in rows(app))
        select("Z.txt")

        # A text is no file: nothing to paste.
        offer()
        check("files-home.text-no-paste-item", not beside(), focused(app))
        key("Escape")
        key("ctrl+v")
        time.sleep(1)
        check("files-home.text-pastes-nothing", not node(app, "files-paste-problem")
              and not node(app, "files-transfer-window") and sorted(os.listdir(home)) == ["Documents", "Locked", "Z.txt"],
              os.listdir(home))

        # What another program put there is pasted the same, from the menu and by the key.
        offer(uri(home / "Documents" / "Guide.md"))
        item = wait_for(beside)
        check("files-home.other-paste-item", bool(item) and item.get("label") == "Paste", item)
        capture(app, "paste-menu-other")
        click(app, "files-table-context-menu-paste")
        check("files-home.other-paste-menu", wait_for(lambda: (home / "Guide.md").is_file(), 40)
              and (home / "Guide.md").read_bytes() == b"guide", os.listdir(home))
        quiet()
        (home / "Guide.md").unlink()
        wait_for(lambda: "Guide.md" not in rows(app))
        select("Z.txt")
        key("ctrl+v")
        check("files-home.other-paste-key", wait_for(lambda: (home / "Guide.md").is_file(), 40), focused(app))
        quiet()
        (home / "Guide.md").unlink()
        wait_for(lambda: "Guide.md" not in rows(app))

        select("Z.txt")
        offer(uri(home / "Documents" / "Guide.md") + uri("/etc/hostname"))
        refused("paste-outside", "Only items in your Files folder can be pasted here.")
        offer(uri(home / "Documents" / "Guide.md") + uri(os.fsencode(home) + b"/bad\xff"))
        refused("paste-unreadable-name", "One of the copied names can’t be read, so nothing was pasted.")
        end_peers()
        to(app.p.pid)

        # Gone, and closed to reading, between Copy and Paste.
        (home / "Passing.txt").write_bytes(b"soon gone")
        wait_for(lambda: "Passing.txt" in rows(app))
        select("Passing.txt")
        key("ctrl+c")
        (home / "Passing.txt").unlink()
        wait_for(lambda: "Passing.txt" not in rows(app))
        select("Z.txt")
        refused("paste-gone", "The folder or item has changed. Check the folder and try again.")
        if os.geteuid():
            select("Z.txt")
            key("ctrl+c")
            (home / "Z.txt").chmod(0)
            refused("paste-closed", "You don’t have permission to make this change.")
            (home / "Z.txt").chmod(0o644)

        # Nothing can be put into this folder: Paste is not offered.
        select("Z.txt")
        key("ctrl+c")
        if os.geteuid():
            select("Locked")
            key("ctrl+o")
            wait_for(lambda: not rows(app))
            check("files-home.locked-no-paste-item", not beside(), focused(app))
            key("Escape")
            key("ctrl+Up")
            wait_for(lambda: "Z.txt" in rows(app))

        # A name typed into a field is the field's to copy: the file copied before is replaced by it.
        click(app, "files-toolbar-search")
        typed("word")
        key("ctrl+a")
        key("ctrl+c")
        reader = peer("read", "text/plain;charset=utf-8", "text/uri-list")
        key("a")
        check("files-home.field-copy", wait_for(lambda: f"read text/plain;charset=utf-8 {b'word'.hex()}" in reader.said(), 40)
              and not any(line.startswith("read text/uri-list") for line in reader.said()), reader.said())
        end_peers()
        to(app.p.pid)
        key("Escape")
        wait_for(lambda: "Documents" in rows(app))

        # Copy in one window, Paste in a second one. An editor gets the names.
        select("Documents")
        key("ctrl+o")
        wait_for(lambda: "Guide.md" in rows(app))
        select("Guide.md")
        modclick(app, "files-table-Trip", "ctrl")
        key("ctrl+c")
        reader = peer("read", "text/plain;charset=utf-8")
        key("a")
        names = [f"read text/plain;charset=utf-8 {text.encode().hex()}" for text in ("Guide.md\nTrip", "Trip\nGuide.md")]
        check("files-home.names-for-an-editor", wait_for(lambda: any(line in reader.said() for line in names), 40), reader.said())
        end_peers()
        to(app.p.pid)
        first, = app.inspect.call("window")["windows"]
        behind, = sway_windows(app.p.pid)
        key("ctrl+n")
        check("files-home.second-window", wait_for(lambda: len(app.inspect.call("window")["windows"]) == 2
              and len(sway_windows(app.p.pid)) == 2, 50), [app.inspect.call("window")["windows"], sway_windows(app.p.pid)])
        # The second wholly covers the first, which sway then gives no frame (T3135).
        over, = [window for window in sway_windows(app.p.pid) if window != behind]
        for window in (behind, over):
            subprocess.run(["swaymsg", f"[con_id={window}] move position 40 40"], capture_output=True, timeout=5, check=True)
        subprocess.run(["swaymsg", f"[con_id={over}] focus"], capture_output=True, timeout=5, check=True)
        time.sleep(0.5)
        boxes = sway_windows(app.p.pid)
        (left, top, right, bottom), (x, y, x2, y2) = boxes[over], boxes[behind]
        check("files-home.first-window-covered", left <= x and top <= y and right >= x2 and bottom >= y2, boxes)
        second, = [window for window in app.inspect.call("window")["windows"] if window != first]

        def shown():
            tree = app.inspect.call("tree", surface=second)
            listing = find(tree, "files-table-list") or {}
            return ([item["id"].removeprefix("files-table-") for item in walk(listing) if item.get("role") == "row"],
                    [item.get("id") for item in walk(tree) if "focused" in (item.get("states") or [])])

        wait_for(lambda: "Guide.md" in shown()[0], 40)
        opened = shown()
        key("ctrl+Up")
        wait_for(lambda: "Documents" in shown()[0], 40)
        above = shown()
        key("ctrl+v")
        check("files-home.paste-second-window", wait_for(lambda: (home / "Guide.md").is_file()
              and (home / "Trip" / "plan.txt").is_file() and (home / "Trip" / "latest").is_symlink(), 60)
              and os.readlink(home / "Trip" / "latest") == "plan.txt",
              [opened, above, shown(), os.listdir(home), os.listdir(home / "Documents")])
        app.inspect.idle(5, surface=second)
        app.inspect.call("snapshot", path=str(KIT.parent / "build/ci-logs/files-home/paste-second-window.png"),
                         surface=second)
        app.stop()

        # Files quit: the clipboard was its own, and nothing is kept of it (what the system does).
        shutil.rmtree(home / "Trip")
        (home / "Guide.md").unlink()
        app = start()
        select("Z.txt")
        check("files-home.after-quit-no-paste-item", not beside(), focused(app))
        key("Escape")
        key("ctrl+v")
        time.sleep(1)
        check("files-home.after-quit-pastes-nothing", sorted(os.listdir(home)) == ["Documents", "Locked", "Z.txt"]
              and not node(app, "files-paste-problem"), os.listdir(home))
    finally:
        end_peers()
        for path in account.parent.glob(f"{account.name}-offer-*"):
            path.unlink()
        if app:
            app.stop()
        # So that the temporary folder can be removed.
        account.chmod(0o755)
        (home / "Locked").chmod(0o755)


def in_sight():
    """A question about Trash takes a press once it has been in sight for half a second."""
    time.sleep(0.8)


def closed_during_copy(account, bundle):
    """T3072. The last window closed while a folder is being copied. Quit has no way to it here: its
    key is the logo key, on our desktop alone, which this session does not deliver (the queue's own
    test covers it)."""
    home = account / "files"
    folder = home / "Big"
    folder.mkdir(parents=True)
    for number in range(12000):
        (folder / f"item-{number:05}").write_bytes(b"x" * 4096)
    env = account_folder(account)

    def there(name):
        return len(os.listdir(home / name)) if (home / name).is_dir() else 0

    def pasting(name):
        app = App(bundle=bundle, cwd=APP, size=None, env={**env, "KIT_LANG": "en"})
        app.wait_first_frame()
        app.wait_sockets()
        app.inspect.idle(5)
        account.chmod(0o555)
        click(app, "files-table-Big")
        key("ctrl+c")
        key("ctrl+v")
        wait_for(lambda: there(name) > 0)
        return app

    app = None
    try:
        app = pasting("Big 2")
        # As the window's own close button asks. The transfer window has another title.
        subprocess.run(["swaymsg", '[title="^Files$"] kill'], capture_output=True, timeout=5)
        gone = wait_for(lambda: not node(app, "files-table-list"))
        during = there("Big 2")
        check("files-home.close-during-copy", gone and during < 12000 and bool(node(app, "files-transfer-window")),
              [bool(gone), during])
        check("files-home.close-copy-ends", wait_for(lambda: there("Big 2") == 12000, 600) and app.p.poll() is None,
              [there("Big 2"), app.p.poll()])
    finally:
        if app:
            app.stop()
        # So that the temporary folder can be removed.
        account.chmod(0o755)


def can_share(folder):
    """Whether the disk under `folder` shares a file's data with its copy: asked by doing it."""
    source, target = folder / "source", folder / "target"
    source.write_bytes(b"x" * 4096)
    try:
        with open(source, "rb") as read, open(target, "wb") as written:
            fcntl.ioctl(written.fileno(), 0x40049409, read.fileno())  # FICLONE
        return True
    except OSError:
        return False
    finally:
        source.unlink()
        target.unlink(missing_ok=True)


def shared_copy(account, bundle):
    """T3189. A folder of many small files copied on a disk that shares data: the line and the bar go
    by items, with no rate. Where the disk cannot, a stand-in says that each copy was shared."""
    home = account / "files"
    folder = home / "Many"
    folder.mkdir(parents=True)
    count = 3000
    for number in range(count):
        (folder / f"item-{number:04}").write_bytes(b"x" * 4096)
    env = {**account_folder(account), "KIT_LANG": "en"}
    # In Files: nothing can be added at the account's top.
    if can_share(home):
        print("NOTE files-home.shared-copy: a real copy, on a disk that shares data", flush=True)
    else:
        print("NOTE files-home.shared-copy: this disk shares nothing; sharedDisk.cjs stands in", flush=True)
        env["NODE_OPTIONS"] = f"--require={APP / 'test' / 'sharedDisk.cjs'}"

    def there():
        return len(os.listdir(home / "Many 2")) if (home / "Many 2").is_dir() else 0

    app = None
    try:
        app = App(bundle=bundle, cwd=APP, size=None, env=env)
        app.wait_first_frame()
        app.wait_sockets()
        app.inspect.idle(5)
        account.chmod(0o555)
        click(app, "files-table-Many")
        key("ctrl+c")
        key("ctrl+v")
        samples, said, end = [], set(), time.monotonic() + 90
        while time.monotonic() < end and not (there() == count and not node(app, "files-transfer-window")):
            shown = walk(node(app, "files-transfer-window"))
            labels = [str(item.get("label")) for item in shown if item.get("label")]
            bars = [item.get("value") for item in shown if str(item.get("id", "")).startswith("progress-")
                    and item.get("role") == "progressbar"]
            lines = [found for found in (re.fullmatch(rf"([\d,]+) of {count:,} items", label) for label in labels) if found]
            if lines and bars:
                samples.append((int(lines[0][1].replace(",", "")), bars[0]))
                said.update(label for label in labels if "/s" in label or "bytes" in label)
            time.sleep(0.05)
        seen = sorted({done for done, _ in samples})
        check("files-home.shared-copy-line", len(seen) >= 3 and seen[0] < count / 2, samples[:20])
        check("files-home.shared-copy-bar", bool(samples) and all(
            value is not None and abs(int(value) - done * 100 / count) <= 1 for done, value in samples)
            and [int(value or 0) for _, value in samples] == sorted(int(value or 0) for _, value in samples), samples)
        check("files-home.shared-copy-no-rate", bool(samples) and not said, sorted(said))
        check("files-home.shared-copy-whole", there() == count and not node(app, "files-transfer-window"), there())
        print(f"NOTE files-home.shared-copy: {len(samples)} looks, {len(seen)} counts, "
              f"from {samples[:3]} to {samples[-3:]}", flush=True)
    finally:
        if app:
            app.stop()
        # So that the temporary folder can be removed.
        account.chmod(0o755)


def trash_back(account, bundle):
    """T3017. In a long list, what Undo puts back is selected and scrolled into view again."""
    home, trash = account / "files", account / "trash" / "files"
    home.mkdir()
    names = [f"item-{number:03}.txt" for number in range(300)]
    for name in names:
        (home / name).write_bytes(name.encode())
    env = account_folder(account)
    make_trash(account)
    app = None
    try:
        app = App(bundle=bundle, cwd=APP, size=None, env={**env, "KIT_LANG": "en"})
        app.wait_first_frame()
        app.wait_sockets()
        app.inspect.idle(5)
        for view, prefix in (("list", "files-table"), ("icons", "files-icons"), ("columns", "files-columns-0")):
            if view != "list":
                click(app, f"files-toolbar-view-{view}")
            back_into_view(app, home, trash, view, prefix, [f"{prefix}-{names[-3]}", f"{prefix}-{names[-1]}"],
                           [names[-3], names[-1]])
    finally:
        if app:
            app.stop()
        # So that the temporary folder can be removed.
        account.chmod(0o755)
        (account / "trash").chmod(0o755)


def back_into_view(app, home, trash, view, prefix, ids, names):
    listing = prefix + "-list"

    def scroll(distance):
        x, y = centre(app, listing)
        pointer("move", int(x), int(y))
        pointer("scroll", distance)
        app.inspect.idle(5)

    def chosen():
        return all("selected" in node(app, item).get("states", []) for item in ids)

    wait_for(lambda: node(app, listing))
    scroll(20000)
    wait_for(lambda: node(app, ids[0]) and node(app, ids[1]))
    click(app, ids[0])
    modclick(app, ids[1], "ctrl")
    check(f"files-home.trash-back-{view}-chosen", wait_for(chosen), focused(app))
    key("Delete")
    check(f"files-home.trash-back-{view}-moved", wait_for(
        lambda: sorted(path.name for path in trash.iterdir()) == names), [path.name for path in trash.iterdir()])
    app.inspect.idle(5)
    scroll(-20000)
    # The far end is out of sight, so that only Undo can bring it back.
    check(f"files-home.trash-back-{view}-away", not node(app, ids[0]) or not in_view(app, listing, ids[0])[0],
          node(app, ids[0]).get("bounds"))
    key("ctrl+z")
    check(f"files-home.trash-back-{view}-selected", wait_for(lambda: all((home / name).is_file() for name in names)
          and chosen()), [names, [node(app, item).get("states") for item in ids], focused(app)])
    app.inspect.idle(5)
    shown = in_view(app, listing, ids[0])
    check(f"files-home.trash-back-{view}-in-view", shown[0], shown[1])
    capture(app, f"trash-back-{view}")


def sidebar_keys(account, bundle):
    """T3185. Undo, New Folder and Find by real keys after a press in the sidebar."""
    home = account / "files"
    with trash_account(account) as env:
        (home / "Z.txt").write_bytes(b"last")
        app = App(bundle=bundle, cwd=APP, size=None, env=env)
        try:
            app.wait_first_frame()
            app.wait_sockets()
            app.inspect.idle(5)
            wait_for(lambda: node(app, "files-table-Z.txt"), 40)
            click(app, "files-table-Z.txt")
            key("ctrl+BackSpace")
            payloads = account / "trash" / "files"
            wait_for(lambda: [path.name for path in payloads.iterdir()] == ["Z.txt"], 40)
            time.sleep(0.6)
            click(app, "files-sidebar-Documents")
            check("files-home.sidebar-keys-keyboard", wait_for(lambda: in_sidebar(app)), focused(app))
            key("ctrl+z")
            check("files-home.sidebar-undo", wait_for(lambda: (home / "Z.txt").is_file(), 40), os.listdir(home))
            time.sleep(0.6)
            click(app, "files-sidebar-Documents")
            key("ctrl+shift+n")
            check("files-home.sidebar-new-folder", bool(wait_for(lambda: node(app, "files-name-field"), 40)), focused(app))
            key("Escape")
            wait_for(lambda: not node(app, "files-name-field"), 40)
            time.sleep(0.6)
            click(app, "files-sidebar-Documents")
            key("ctrl+f")
            check("files-home.sidebar-find", wait_for(lambda: "files-toolbar-search" in focused(app), 40), focused(app))
        finally:
            app.stop()


def menu_keys(account, bundle):
    """T3165. The keys of the menu bar by real presses, with Control as the shortcut key."""
    home = account / "files"
    with trash_account(account) as env:
        (home / "Documents" / "Guide.md").write_bytes(b"guide")
        (home / "Z.txt").write_bytes(b"last")
        app = App(bundle=bundle, cwd=APP, size=None, env=env)
        try:
            app.wait_first_frame()
            app.wait_sockets()
            app.inspect.idle(5)
            menu_key_checks(app, account, home)
        finally:
            app.stop()


def menu_key_checks(app, account, home):
    divider = "files-split-divider-sidebar"
    payloads = account / "trash" / "files"

    def trashed():
        return sorted(path.name for path in payloads.iterdir())

    def held(*modifiers, name):
        # Down for long enough that the keyboard repeats it.
        pressed = [flag for modifier in modifiers for flag in ("-M", modifier)]
        released = [flag for modifier in modifiers for flag in ("-m", modifier)]
        subprocess.run(["wtype", *pressed, "-P", name, "-s", "2000", "-p", name, *released], check=True, timeout=10)
        time.sleep(0.5)

    wait_for(lambda: node(app, "files-table-Z.txt"), 40)
    click(app, "files-table-Z.txt")
    for press, shown in (("ctrl+1", "files-icons"), ("ctrl+3", "files-columns"), ("ctrl+2", "files-table")):
        key(press)
        check(f"files-home.menu-view-{shown}", bool(wait_for(lambda: node(app, shown))), focused(app))
    s_key, backspace = 31, 14
    control_alt(s_key)
    check("files-home.menu-hide-sidebar", wait_for(lambda: not node(app, divider)), focused(app))
    control_alt(s_key)
    check("files-home.menu-show-sidebar", bool(wait_for(lambda: node(app, divider))), focused(app))

    time.sleep(0.6)
    click(app, "files-table-Documents")
    key("ctrl+o")
    wait_for(lambda: node(app, "files-table-Guide.md"), 40)
    key("ctrl+shift+h")
    check("files-home.menu-go-home", bool(wait_for(lambda: node(app, "files-table-config"))), focused(app))
    click(app, "files-sidebar-")
    check("files-home.menu-back-to-files", bool(wait_for(lambda: node(app, "files-table-Z.txt"))), focused(app))

    # The search field keeps its own Backspace chords: nothing selected in the list moves.
    time.sleep(0.6)
    click(app, "files-table-Z.txt")
    click(app, "files-toolbar-search")
    typed("Z")
    key("ctrl+BackSpace", "shift+ctrl+BackSpace")
    control_alt(backspace)
    time.sleep(0.5)
    check("files-home.menu-field-keeps", (home / "Z.txt").is_file() and trashed() == [], [trashed(), focused(app)])
    key("Escape")

    wait_for(lambda: node(app, "files-table-Z.txt"), 40)
    time.sleep(0.6)
    click(app, "files-table-Z.txt")
    key("ctrl+BackSpace")
    check("files-home.menu-move", wait_for(lambda: trashed() == ["Z.txt"]), [trashed(), focused(app)])

    def in_trash():
        click(app, "files-sidebar-/trash")
        wait_for(lambda: node(app, "files-trash-Z.txt"), 40)
        time.sleep(0.8)
        click(app, "files-trash-Z.txt")

    def came_back():
        return wait_for(lambda: (home / "Z.txt").is_file() and "selected" in
                        node(app, "files-table-Z.txt").get("states", []), 40)

    in_trash()
    key("ctrl+BackSpace")
    back = came_back()
    # The second press of a double press, on the way back to the folder.
    key("ctrl+BackSpace")
    time.sleep(1)
    check("files-home.menu-put-back-once", bool(back) and (home / "Z.txt").is_file() and trashed() == [],
          [back, trashed(), focused(app)])
    # The list has the keyboard, so the same key now moves it: the press above was held back, not lost.
    key("ctrl+BackSpace")
    check("files-home.menu-move-after", wait_for(lambda: trashed() == ["Z.txt"]), [trashed(), focused(app)])

    in_trash()
    held("ctrl", name="BackSpace")
    check("files-home.menu-held-put-back", wait_for(lambda: (home / "Z.txt").is_file(), 40) and trashed() == [],
          [trashed(), focused(app)])

    time.sleep(0.8)
    click(app, "files-table-Z.txt")
    key("ctrl+BackSpace")
    wait_for(lambda: trashed() == ["Z.txt"])
    in_trash()
    key("shift+ctrl+BackSpace")
    question = wait_for(lambda: node(app, "files-removal"), 40)
    check("files-home.menu-empty-asks", bool(question) and trashed() == ["Z.txt"], [question.get("label"), trashed()])
    in_sight()
    key("Escape")
    check("files-home.menu-empty-cancelled", wait_for(lambda: not node(app, "files-removal")) and trashed() == ["Z.txt"],
          trashed())


def trash_view(account, bundle):
    """T2885. Open Trash and Put Back in an account's own Trash."""
    home = account / "files"
    trash = account / "trash" / "files"
    with trash_account(account) as env:
        (home / "A.txt").write_bytes(b"first")
        (home / "Z.txt").write_bytes(b"last")
        put_back_checks(env, bundle, home, trash)


def put_back_checks(env, bundle, home, trash):
    def start():
        app = App(bundle=bundle, cwd=APP, size=None, env=env)
        app.wait_first_frame()
        app.wait_sockets()
        app.inspect.idle(5)
        return app

    def names():
        return sorted(path.name for path in trash.iterdir())

    app = start()
    try:
        for name in ("A.txt", "Z.txt"):
            click(app, "files-table-" + name)
            key("Delete")
            check(f"files-home.trash-move-{name[0]}", wait_for(lambda: name in names()), names())
    finally:
        app.stop()

    # Another window, after the one that moved them is gone.
    app = start()
    try:
        check("files-home.trash-place", bool(wait_for(lambda: node(app, "files-sidebar-/trash"))), focused(app))
        # A file is copied before Trash is opened, for what Copy and Paste may not do there.
        (home / "Kept.txt").write_bytes(b"kept")
        wait_for(lambda: node(app, "files-table-Kept.txt"), 40)
        time.sleep(0.6)
        click(app, "files-table-Kept.txt")
        key("ctrl+c")
        click(app, "files-sidebar-/trash")
        check("files-home.trash-list", bool(wait_for(
            lambda: node(app, "files-trash-A.txt") and node(app, "files-trash-Z.txt"))), names())
        capture(app, "trash-view")
        click(app, "files-trash-A.txt")
        key("ctrl+v")
        key("ctrl+c")
        x, y = centre(app, "files-trash-A.txt")
        pointer("move", int(x), int(y))
        pointer("rclick")
        put = wait_for(lambda: node(app, "files-trash-context-menu-putBack"))
        check("files-home.trash-menu-no-copy", bool(put) and not any(node(app, f"files-trash-context-menu-{entry}")
              for entry in ("copy", "paste")), put)
        capture(app, "trash-menu")
        key("Escape")
        time.sleep(1)
        # Beside the account folder, whose top takes nothing new.
        said = home.parent.parent / f"{home.parent.name}-clipboard-read.log"
        with open(said, "w") as log:
            reader = subprocess.Popen([sys.executable, str(PEER), "read", "text/uri-list"], stdout=log,
                                      stderr=subprocess.STDOUT)
        try:
            wait_for(lambda: "window" in said.read_text().split("\n"), 40)
            key("a")
            held = "read text/uri-list " + f"file://{quote(str(home / 'Kept.txt'))}\r\n".encode().hex()
            check("files-home.trash-copy-nothing", wait_for(lambda: held in said.read_text().split("\n"), 40),
                  said.read_text())
        finally:
            reader.kill()
            reader.wait()
        subprocess.run(["swaymsg", f"[pid={app.p.pid}] focus"], capture_output=True, timeout=5, check=True)
        time.sleep(0.5)
        check("files-home.trash-paste-nothing", sorted(os.listdir(home)) == ["Documents", "Kept.txt"]
              and names() == ["A.txt", "Z.txt"] and not node(app, "files-transfer-window"), [os.listdir(home), names()])
        said.unlink()
        (home / "Kept.txt").unlink()
        click(app, "files-trash-A.txt")
        key("Delete")
        app.inspect.idle(5)
        check("files-home.trash-delete-keeps", names() == ["A.txt", "Z.txt"] and not node(app, "files-restore"),
              names())
        click(app, "files-toolbar-put-back")
        check("files-home.trash-put-back", wait_for(lambda: (home / "A.txt").is_file()
              and "selected" in node(app, "files-table-A.txt").get("states", [])), [names(), focused(app)])

        (home / "Z.txt").write_bytes(b"occupant")
        click(app, "files-sidebar-/trash")
        check("files-home.trash-remaining", bool(wait_for(
            lambda: node(app, "files-trash-Z.txt") and not node(app, "files-trash-A.txt"))), names())
        click(app, "files-trash-Z.txt")
        click(app, "files-toolbar-put-back")
        problem = wait_for(lambda: node(app, "files-restore"))
        check("files-home.trash-keep-both", problem.get("label") == "Keep Both Files?", problem.get("label"))
        if problem:
            capture(app, "trash-keep-both")
            in_sight()
            click(app, "files-restore-confirm")
        check("files-home.trash-kept-both", wait_for(lambda: (home / "Z 2.txt").is_file())
              and (home / "Z 2.txt").read_bytes() == b"last" and (home / "Z.txt").read_bytes() == b"occupant"
              and names() == [], names())
    finally:
        app.stop()


def trash_many(account, bundle):
    """T2885. Several items to Trash with the key and the row menu, one Undo, and an Undo that stops."""
    with trash_account(account) as env:
        several(env, bundle, account / "files", account / "trash" / "files")


def several(env, bundle, home, trash):
    chosen = ["A.txt", "Café menu.txt", "Z.txt"]
    contents = {name: f"contents of {name}".encode() for name in [*chosen, "B.txt"]}
    for name, data in contents.items():
        (home / name).write_bytes(data)
    identities = {name: (home / name).stat().st_ino for name in contents}

    def held(folder):
        return {path.name: (path.stat().st_ino, path.read_bytes()) for path in folder.iterdir() if path.is_file()}

    def expected(names):
        return {name: (identities[name], contents[name]) for name in names}

    def selected():
        return [name for name in contents if "selected" in node(app, "files-table-" + name).get("states", [])]

    def select():
        click(app, "files-table-A.txt")
        for name in chosen[1:]:
            modclick(app, "files-table-" + name, "ctrl")
        check("files-home.trash-many-selected", wait_for(lambda: sorted(selected()) == sorted(chosen)), selected())

    def moved(route):
        check(f"files-home.trash-many-{route}", wait_for(
            lambda: held(trash) == expected(chosen) and held(home) == expected(["B.txt"])
            and rows(app) == ["Documents", "B.txt"]),
            [sorted(held(trash)), sorted(held(home)), rows(app), focused(app)])
        check(f"files-home.trash-many-{route}-quiet", not node(app, "files-trash-problem"), focused(app))

    def all_back(label):
        check(label, wait_for(lambda: held(home) == expected(contents) and held(trash) == {}
              and sorted(rows(app)) == sorted(["Documents", *contents])),
              [sorted(held(home)), sorted(held(trash)), rows(app), focused(app)])

    app = App(bundle=bundle, cwd=APP, size=None, env=env)
    try:
        app.wait_first_frame()
        app.wait_sockets()
        app.inspect.idle(5)
        select()
        key("Delete")
        moved("key")
        capture(app, "trash-many-moved")
        key("ctrl+z")
        all_back("files-home.trash-many-key-undone")

        select()
        x, y = centre(app, "files-table-Café menu.txt")
        pointer("move", int(x), int(y))
        pointer("rclick")
        action = "files-table-context-menu-moveToTrash"
        item = wait_for(lambda: node(app, action))
        check("files-home.trash-many-command", item.get("label") == "Move to Trash", item)
        if item:
            capture(app, "trash-many-menu")
            click(app, action)
        moved("menu")

        # Another file takes one of the names: Undo stops there and says how far it got.
        (home / "Café menu.txt").write_bytes(b"occupant")
        key("ctrl+z")
        problem = wait_for(lambda: node(app, "files-trash-problem"))
        words = [n.get("label") for n in walk(problem) if n.get("role") == "text"]
        sentence = ("Put back 1 of 3 items. “Café menu.txt” is still in Trash. Another item has the same name "
                    "in the original folder. Rename that item, then choose Undo again.")
        check("files-home.trash-many-partial-undo-says", sentence in words, [problem.get("label"), words])
        check("files-home.trash-many-partial-undo-kept", sorted(held(trash)) == ["A.txt", "Café menu.txt"]
              and (home / "Z.txt").stat().st_ino == identities["Z.txt"]
              and (home / "Café menu.txt").read_bytes() == b"occupant", [sorted(held(trash)), sorted(held(home))])
        if problem:
            capture(app, "trash-many-partial-undo")
            key("Return")
        (home / "Café menu.txt").rename(home / "Occupant.txt")
        app.inspect.idle(5)
        key("ctrl+z")
        contents["Occupant.txt"] = b"occupant"
        identities["Occupant.txt"] = (home / "Occupant.txt").stat().st_ino
        all_back("files-home.trash-many-rest-undone")

        # One item put back from Trash leaves Undo. The rest come back by Undo while Trash is shown.
        select()
        key("Delete")
        check("files-home.trash-join-moved", wait_for(lambda: sorted(held(trash)) == sorted(chosen)), sorted(held(trash)))
        click(app, "files-sidebar-/trash")
        listed = lambda: [name for name in chosen if node(app, "files-trash-" + name)]
        check("files-home.trash-join-list", bool(wait_for(lambda: listed() == chosen)), listed())
        click(app, "files-trash-A.txt")
        key("Delete")
        app.inspect.idle(5)
        check("files-home.trash-join-delete-off", sorted(held(trash)) == sorted(chosen), sorted(held(trash)))
        click(app, "files-toolbar-put-back")
        check("files-home.trash-join-put-back", wait_for(lambda: (home / "A.txt").is_file()
              and "selected" in node(app, "files-table-A.txt").get("states", [])), [sorted(held(trash)), focused(app)])
        click(app, "files-sidebar-/trash")
        check("files-home.trash-join-rest", bool(wait_for(lambda: listed() == chosen[1:])), listed())
        key("ctrl+z")
        check("files-home.trash-join-undo", wait_for(lambda: held(home) == expected(contents) and held(trash) == {}
              and listed() == []), [sorted(held(home)), sorted(held(trash)), listed()])
        app.inspect.idle(5)
        check("files-home.trash-join-quiet", not node(app, "files-trash-problem"), focused(app))
        capture(app, "trash-join-empty")
    finally:
        app.stop()


def trash_several(account, bundle):
    """T3182. Several items selected in Trash: Put Back to two folders, and Delete Immediately."""
    with trash_account(account) as env:
        selected_together(env, bundle, account / "files", account / "trash" / "files")


def selected_together(env, bundle, home, trash):
    for name in ("A.txt", "C.txt", "D.txt", "Documents/B.txt"):
        (home / name).write_bytes(name.encode())

    def held():
        return sorted(path.name for path in trash.iterdir())

    def order():
        return [item["id"].removeprefix("files-trash-") for item in walk(node(app, "files-trash-list"))
                if item.get("role") == "row"]

    def selected():
        return [name for name in order() if "selected" in node(app, "files-trash-" + name).get("states", [])]

    def throw(*names):
        click(app, "files-table-" + names[0])
        for name in names[1:]:
            modclick(app, "files-table-" + name, "ctrl")
        key("Delete")
        check(f"files-home.trash-several-moved-{names[0][0]}", wait_for(lambda: set(names) <= set(held())), held())

    def pictures(name):
        for dark, tone in ((False, "light"), (True, "dark")):
            app.inspect.call("appearance", dark=dark)
            capture(app, f"{name}-{tone}")
        app.inspect.call("appearance", dark=False)

    app = App(bundle=bundle, cwd=APP, size=None, env=env)
    try:
        app.wait_first_frame()
        app.wait_sockets()
        app.inspect.idle(5)
        click(app, "files-table-Documents")
        key("ctrl+Down")
        wait_for(lambda: node(app, "files-table-B.txt"))
        throw("B.txt")
        click(app, "files-sidebar-")
        wait_for(lambda: node(app, "files-table-A.txt"))
        throw("A.txt")

        click(app, "files-sidebar-/trash")
        check("files-home.trash-several-list", bool(wait_for(lambda: sorted(order()) == ["A.txt", "B.txt"])), order())
        click(app, "files-trash-A.txt")
        modclick(app, "files-trash-B.txt", "ctrl")
        check("files-home.trash-several-control", wait_for(lambda: sorted(selected()) == ["A.txt", "B.txt"]), selected())
        click(app, "files-toolbar-put-back")
        check("files-home.trash-several-put-back", wait_for(
            lambda: (home / "A.txt").is_file() and (home / "Documents" / "B.txt").is_file() and held() == []
            and order() == []), [held(), sorted(os.listdir(home)), focused(app)])
        app.inspect.idle(5)
        check("files-home.trash-several-quiet", not node(app, "files-restore"), focused(app))

        # One of two names is taken: the other goes first, then the question about that one.
        occupant, second = home / "A.txt", home / "Documents" / "B.txt"

        def taken():
            click(app, "files-sidebar-")
            wait_for(lambda: node(app, "files-table-Documents"))
            click(app, "files-table-Documents")
            key("ctrl+Down")
            wait_for(lambda: node(app, "files-table-B.txt"))
            throw("B.txt")
            click(app, "files-sidebar-")
            wait_for(lambda: node(app, "files-table-A.txt"))
            throw("A.txt")
            occupant.write_bytes(b"occupant")
            click(app, "files-sidebar-/trash")
            wait_for(lambda: sorted(order()) == ["A.txt", "B.txt"])
            click(app, "files-trash-A.txt")
            modclick(app, "files-trash-B.txt", "ctrl")
            click(app, "files-toolbar-put-back")
            found = wait_for(lambda: node(app, "files-restore"))
            in_sight()
            return found

        question = taken()
        check("files-home.trash-several-taken-asks", question.get("label") == "Keep Both Files?"
              and second.is_file() and held() == ["A.txt"] and occupant.read_bytes() == b"occupant",
              [question.get("label"), held()])
        click(app, "files-restore-confirm")
        check("files-home.trash-several-taken-kept-both", wait_for(
            lambda: (home / "A 2.txt").is_file() and held() == [] and order() == [])
            and (home / "A 2.txt").read_bytes() == b"A.txt" and occupant.read_bytes() == b"occupant",
            [held(), sorted(os.listdir(home))])
        app.inspect.idle(5)
        check("files-home.trash-several-taken-quiet", not node(app, "files-restore"), focused(app))
        (home / "A 2.txt").unlink()
        occupant.write_bytes(b"A.txt")

        question = taken()
        check("files-home.trash-several-taken-asks-again", question.get("label") == "Keep Both Files?", question)
        key("Escape")
        check("files-home.trash-several-taken-cancel", wait_for(
            lambda: not node(app, "files-restore") and order() == ["A.txt"] and selected() == ["A.txt"])
            and held() == ["A.txt"] and second.is_file() and occupant.read_bytes() == b"occupant",
            [held(), order(), focused(app)])
        # The run has ended: with the name free, the next press puts it back.
        occupant.unlink()
        click(app, "files-toolbar-put-back")
        check("files-home.trash-several-after-cancel", wait_for(lambda: occupant.is_file() and held() == [])
              and occupant.read_bytes() == b"A.txt", [held(), focused(app)])

        wait_for(lambda: node(app, "files-table-A.txt"))
        click(app, "files-sidebar-")
        (home / "E.txt").write_bytes(b"E.txt")
        wait_for(lambda: node(app, "files-table-E.txt"), 40)
        throw("A.txt", "C.txt", "D.txt", "E.txt")
        click(app, "files-sidebar-/trash")
        wait_for(lambda: len(order()) == 4)
        listed = order()
        three, fourth = listed[:3], listed[3]
        click(app, "files-trash-" + listed[0])
        key("shift+Down")
        check("files-home.trash-several-shift-arrow", wait_for(lambda: selected() == listed[:2]), selected())
        key("ctrl+a")
        check("files-home.trash-several-select-all", wait_for(lambda: selected() == listed), selected())
        click(app, "files-trash-" + listed[0])
        modclick(app, "files-trash-" + listed[2], "shift")
        check("files-home.trash-several-shift", wait_for(lambda: selected() == three), [selected(), listed])

        x, y = centre(app, "files-trash-" + listed[1])
        pointer("move", int(x), int(y))
        pointer("rclick")
        wait_for(lambda: node(app, "files-trash-context-menu-delete"))
        pictures("trash-several-menu")
        key("Escape")

        def asked():
            option_command_delete()
            found = wait_for(lambda: node(app, "files-removal"))
            in_sight()
            said = " ".join(filter(None, (n.get("label") for n in walk(found) if n.get("role") == "text")))
            return found.get("label"), said

        label, said = asked()
        check("files-home.trash-several-asks", label == "Delete Immediately?"
              and "3 items will be permanently deleted." in said, [label, said])
        pictures("trash-several-delete")
        key("Escape")
        check("files-home.trash-several-cancel", wait_for(lambda: not node(app, "files-removal"))
              and held() == sorted(listed) and selected() == three, [held(), selected()])
        asked()
        key("Return")
        check("files-home.trash-several-delete", wait_for(lambda: not node(app, "files-removal") and held() == [fourth]
              and order() == [fourth]), [held(), fourth, focused(app)])
        app.inspect.idle(5)
        check("files-home.trash-several-delete-quiet", held() == [fourth] and selected() == []
              and not node(app, "files-removal"), [held(), selected()])
    finally:
        app.stop()


def trash_removed(account, bundle):
    """T2885, T3059. Delete Immediately and Empty Trash by real keys, and ~/trash asked for from
    elsewhere, of a Files that is not running yet and of one that is. Everything is generated here."""
    with trash_account(account) as env:
        removal(env, bundle, account)


def removal(env, bundle, account):
    home, files, info = account / "files", account / "trash" / "files", account / "trash" / "info"
    env = {**env, "KIT_NEW_INSTANCE": None}
    (home / "Outside").mkdir()
    (home / "Outside" / "Keep.txt").write_bytes(b"keep")
    for name in ("A.txt", "B.txt", "C.txt", "Z.txt"):
        (home / name).write_bytes(name.encode())
    (home / "Photos").mkdir()
    (home / "Photos" / "Coast.jpg").write_bytes(b"coast")
    (home / "Photos" / "way out").symlink_to(home / "Outside")

    def held():
        return sorted(path.name for path in files.iterdir())

    def records():
        return sorted(path.name.removesuffix(".trashinfo") for path in info.iterdir())

    def outside():
        return (home / "Outside" / "Keep.txt").read_bytes() == b"keep"

    def start(*args):
        app = App(bundle=bundle, cwd=APP, size=None, args=list(args), env=env)
        app.wait_first_frame()
        app.wait_sockets()
        app.inspect.idle(5)
        return app

    def ask_trash():
        """As another app asks: a second start, which the running Files is handed."""
        outer = {k: v for k, v in {**os.environ, **env}.items() if v is not None and k != "KIT_NEW_INSTANCE"}
        return subprocess.run([NODE, CLI, "start", "--bundle", bundle, "--uris", str(account / "trash")],
                              cwd=APP, env=outer, capture_output=True, text=True, timeout=20)

    def listed(*names):
        return bool(wait_for(lambda: all(node(app, "files-trash-" + name) for name in names)))

    def pictures(name):
        for dark, tone in ((False, "light"), (True, "dark")):
            app.inspect.call("appearance", dark=dark)
            capture(app, f"{name}-{tone}")
        app.inspect.call("appearance", dark=False)

    def dialog(label, title, *words):
        found = wait_for(lambda: node(app, "files-removal"))
        said = [n.get("label") for n in walk(found) if n.get("role") == "text"]
        check(f"files-home.{label}", found.get("label") == title and all(w in " ".join(filter(None, said)) for w in words),
              [found.get("label"), said])
        in_sight()
        return found

    def closed():
        return wait_for(lambda: not node(app, "files-removal"))

    app = start()
    try:
        for name in ("A.txt", "B.txt", "C.txt", "Z.txt", "Photos"):
            click(app, "files-table-" + name)
            key("Delete")
            wait_for(lambda: name in held())
        check("files-home.removal-setup", held() == ["A.txt", "B.txt", "C.txt", "Photos", "Z.txt"], held())
    finally:
        app.stop()

    # Not running yet: asked for ~/trash, Files opens its view of it.
    app = start("--uris", str(account / "trash"))
    try:
        check("files-home.trash-asked-cold", listed("A.txt", "Photos"), focused(app))
        pictures("trash-asked")

        click(app, "files-trash-A.txt")
        option_command_delete()
        dialog("delete-asks", "Delete Immediately?", "“A.txt” will be permanently deleted.")
        pictures("trash-delete")
        key("Escape")
        check("files-home.delete-escape", closed() and "A.txt" in held(), held())
        option_command_delete()
        wait_for(lambda: node(app, "files-removal"))
        in_sight()
        key("Return")
        check("files-home.delete-return", closed() and wait_for(lambda: held() == ["B.txt", "C.txt", "Photos", "Z.txt"]
              and records() == held() and not node(app, "files-trash-A.txt")), [held(), records(), focused(app)])

        # A folder, from its row's menu. The link in it is removed, never what it leads to.
        x, y = centre(app, "files-trash-Photos")
        pointer("move", int(x), int(y))
        pointer("rclick")
        action = "files-trash-context-menu-delete"
        item = wait_for(lambda: node(app, action))
        check("files-home.delete-command", item.get("label") == "Delete Immediately…", item)
        pictures("trash-menu")
        if item:
            click(app, action)
        dialog("delete-folder-asks", "Delete Immediately?", "The folder “Photos”")
        pictures("trash-delete-folder")
        key("Return")
        check("files-home.delete-folder", closed() and wait_for(lambda: held() == ["B.txt", "C.txt", "Z.txt"])
              and outside(), [held(), outside()])

        # Replaced under its name while the question is up: it stays, and that is said.
        click(app, "files-trash-B.txt")
        option_command_delete()
        wait_for(lambda: node(app, "files-removal"))
        in_sight()
        (files / "other").write_bytes(b"another")
        (files / "other").rename(files / "B.txt")
        key("Return")
        dialog("delete-replaced", "Couldn’t Delete", "Files didn’t delete “B.txt”.", "has changed")
        pictures("trash-delete-problem")
        check("files-home.delete-replaced-kept", (files / "B.txt").read_bytes() == b"another", held())
        key("Return")
        closed()

        click(app, "files-trash-C.txt")
        click(app, "files-toolbar-put-back")
        check("files-home.asked-put-back", wait_for(lambda: (home / "C.txt").is_file() and held() == ["B.txt", "Z.txt"]
              and node(app, "files-table-C.txt")), [held(), focused(app)])

        # Running: asked again from elsewhere, the window goes to Trash.
        again = ask_trash()
        check("files-home.trash-asked-running", again.returncode == 0 and listed("B.txt", "Z.txt"),
              [again.returncode, again.stderr, focused(app)])

        click(app, "files-toolbar-empty-trash")
        dialog("empty-asks", "Empty Trash?", "All 2 items in Trash will be permanently deleted.")
        pictures("trash-empty")
        key("Escape")
        check("files-home.empty-escape", closed() and held() == ["B.txt", "Z.txt"], held())
        click(app, "files-toolbar-empty-trash")
        wait_for(lambda: node(app, "files-removal"))
        in_sight()
        (files / "Arrival.txt").write_bytes(b"later")
        key("Return")
        check("files-home.empty-return", closed() and wait_for(lambda: held() == ["Arrival.txt"] and records() == []
              and listed("Arrival.txt") and not node(app, "files-trash-B.txt")) and outside(),
              [held(), records(), focused(app)])
        pictures("trash-after-empty")
        check("files-home.trash-top-kept", sorted(path.name for path in (account / "trash").iterdir())
              == ["files", "info"], list((account / "trash").iterdir()))
    finally:
        app.stop()


def rename_from_menu(app, view, pane, previous, original):
    """T2536. The menu belongs to the file under the pointer, even with another file selected."""
    def states(item):
        return node(app, item).get("states", [])

    before = f"{pane}-{previous}"
    target = f"{pane}-{original}"
    segment = "files-toolbar-view-" + view
    click(app, before)
    check(f"files-home.{view}-before-menu", wait_for(lambda: "selected" in states(before)
          and "selected" not in states(target)), {before: states(before), target: states(target)})
    buttons = [n.get("label") for n in walk(node(app, "files-toolbar")) if n.get("role") == "button"]
    check(f"files-home.{view}-toolbar", "New Folder" in buttons and "Rename" not in buttons, buttons)

    x, y = centre(app, target)
    pointer("move", int(x), int(y))
    pointer("rclick")
    rename = pane + "-context-menu-rename"
    item = wait_for(lambda: node(app, rename))
    check(f"files-home.{view}-menu", item.get("role") == "menuitem" and item.get("label") == "Rename", item)
    capture(app, view + "-menu")
    if not item:
        key("Escape")
        return False
    click(app, rename)
    editing = wait_for(lambda: focused(app) == [pane + "-edit"] and "selected" in states(target)
                       and "selected" not in states(before) and "checked" in states(segment))
    check(f"files-home.{view}-menu-edit", editing,
          {"focused": focused(app), target: states(target), before: states(before), segment: states(segment)})
    capture(app, view + "-menu-edit")
    if not editing:
        key("Escape")
    return editing


def edits(app, home):
    """Drive the Home window and check both the selected row and the actual directory."""
    def selected(name):
        return "selected" in node(app, "files-table-" + name).get("states", [])

    def draft():
        return next((n["value"] for n in walk(node(app, "files-table-edit")) if "value" in n), None)

    click(app, "files-toolbar-new-folder")
    check("files-home.folder-dialog", bool(wait_for(lambda: node(app, "files-name-field"))), focused(app))
    typed("Travel")
    capture(app, "new-folder")
    click(app, "files-name-confirm")
    check("files-home.created", wait_for(lambda: selected("Travel")) and (home / "Travel").is_dir(), rows(app))
    key("Up")
    check("files-home.after-create", wait_for(lambda: selected("Pictures")), focused(app))

    source, taken = home / "A.txt", home / "Z.txt"
    click(app, "files-table-A.txt")
    key("Return")
    check("files-home.edit-visible-name", wait_for(lambda: draft() == "A"), draft())
    key("Delete")
    check("files-home.delete-in-rename", not draft() and focused(app) == ["files-table-edit"]
          and not node(app, "files-trash-problem") and source.read_bytes() == b"first", [draft(), focused(app)])
    typed("Z")
    key("Return")
    check("files-home.conflict", draft() == "Z" and focused(app) == ["files-table-edit"]
          and source.read_bytes() == b"first" and taken.read_bytes() == b"last", [draft(), focused(app)])
    capture(app, "conflict")
    key("Escape")
    check("files-home.cancel", wait_for(lambda: draft() is None and selected("A.txt")), rows(app))

    if not rename_from_menu(app, "list", "files-table", "Z.txt", "A.txt"):
        return
    check("files-home.list-menu-draft", draft() == "A", draft())
    typed("Lake")
    key("Return")
    renamed = home / "Lake.txt"
    check("files-home.renamed", wait_for(lambda: selected("Lake.txt") and draft() is None
          and focused(app) == ["files-table"]) and not source.exists() and renamed.read_bytes() == b"first"
          and taken.read_bytes() == b"last", rows(app))
    key("Down")
    check("files-home.after-rename", wait_for(lambda: selected("Z.txt")), focused(app))

    key("Return")
    check("files-home.edit-next", wait_for(lambda: draft() == "Z"), draft())
    typed("Map.png")
    key("Return")
    check("files-home.extension-choice", bool(wait_for(lambda: node(app, "files-extension-alternate")))
          and taken.read_bytes() == b"last", focused(app))
    capture(app, "extension")
    key("Escape")
    check("files-home.keep-draft", wait_for(lambda: draft() == "Map.png" and focused(app) == ["files-table-edit"])
          and taken.exists(), [draft(), focused(app)])
    key("Return")
    if wait_for(lambda: node(app, "files-extension-confirm")):
        click(app, "files-extension-confirm")
    check("files-home.change-extension", wait_for(lambda: selected("Map.png")) and not taken.exists()
          and (home / "Map.png").read_bytes() == b"last" and not (home / "Map.png.txt").exists(), rows(app))
    capture(app, "renamed")
    key("Up")
    check("files-home.after-extension", wait_for(lambda: selected("Lake.txt")), focused(app))


def sidebar_focus(app):
    """Return in the sidebar leaves the selection intact. On the divider it closes the sidebar."""
    divider = "files-split-divider-sidebar"
    first, second = "files-columns-1-.private", "files-columns-1-Guide.md"
    click(app, "files-toolbar-view-columns")
    click(app, "files-columns-0-Documents")
    key("Right")
    if not wait_for(lambda: node(app, first) and node(app, second)):
        check("files-home.sidebar-documents", False, focused(app))
        return
    click(app, first)
    check("files-home.sidebar-start", wait_for(lambda: "selected" in node(app, first).get("states", [])
          and focused(app) == ["files-columns-1"]), focused(app))
    key("shift+Tab")
    check("files-home.sidebar-ancestor", wait_for(lambda: focused(app) == ["files-columns-0"]), focused(app))
    key("shift+Tab")
    check("files-home.sidebar-places", wait_for(lambda: focused(app) == ["files-sidebar"]), focused(app))
    key("Return")
    check("files-home.sidebar-no-rename", focused(app) == ["files-sidebar"] and not node(app, "files-columns-1-edit")
          and "selected" in node(app, first).get("states", []), focused(app))
    key("shift+Tab")
    check("files-home.sidebar-divider", wait_for(lambda: focused(app) == [divider]), focused(app))
    key("Return")
    check("files-home.sidebar-focus", wait_for(lambda: not node(app, divider)
          and focused(app) == ["files-columns-1"]), focused(app))
    key("Down")
    check("files-home.sidebar-down", wait_for(lambda: "selected" in node(app, second).get("states", [])),
          [focused(app), node(app, second).get("states", [])])
    if not node(app, divider):
        click(app, "files-toolbar-sidebar")
    check("files-home.sidebar-reopen", bool(wait_for(lambda: node(app, divider))), focused(app))


def inline_edits(app, home):
    """Rename in Documents after sidebar_focus. Only List hides this extension (D560)."""
    folder = home / "Documents"
    (folder / "Lake.txt").write_bytes(b"notes")

    for view, pane, original, stem in (("columns", "files-columns-1", "Lake.txt", "Shore"),
                                      ("icons", "files-icons", "Shore.txt", "Tide")):
        if view == "icons":
            click(app, "files-toolbar-view-icons")
        field = pane + "-edit"
        target = stem + ".txt"

        def draft():
            return next((n["value"] for n in walk(node(app, field)) if "value" in n), None)

        def selected(name):
            return "selected" in node(app, pane + "-" + name).get("states", [])

        if not wait_for(lambda: node(app, pane + "-" + original)):
            check(f"files-home.{view}-source", False, focused(app))
            return
        click(app, pane + "-" + original)
        key("Return")
        check(f"files-home.{view}-edit", wait_for(lambda: draft() == original and focused(app) == [field]),
              [draft(), focused(app)])
        capture(app, view + "-edit")
        typed("Bad/")
        key("Return")
        click(app, pane + "-Guide.md")
        check(f"files-home.{view}-refused", wait_for(lambda: draft() == "Bad/.txt" and focused(app) == [field]
              and selected(original)), [draft(), focused(app)])
        key("Left", "Escape")
        check(f"files-home.{view}-cancel", wait_for(lambda: draft() is None and selected(original)
              and focused(app) == [pane]) and (folder / original).is_file(), focused(app))
        if not rename_from_menu(app, view, pane, "Guide.md", original):
            return
        check(f"files-home.{view}-menu-draft", draft() == original, draft())
        typed(stem)
        key("Return")
        check(f"files-home.{view}-renamed", wait_for(lambda: selected(target) and draft() is None
              and focused(app) == [pane]) and not (folder / original).exists()
              and (folder / target).read_bytes() == b"notes" and (folder / "Guide.md").read_bytes() == b"",
              [draft(), focused(app)])
        key("Up" if view == "columns" else "Left")
        check(f"files-home.{view}-after-rename", wait_for(lambda: selected("Guide.md")), focused(app))


def places(account, bundle):
    """T2985, D577. Home above Files, and Apps and Config beside it: nothing is written there by any
    key, menu or drag, and copying out of them works. The account is locked at its top as the system
    locks it, while apps and config take the person's writes, so that Files alone refuses those."""
    home = account / "files"
    with trash_account(account) as env:
        (home / "Documents" / "Guide.md").write_bytes(b"guide")
        (home / "Keep.txt").write_bytes(b"keep")
        notes = account / "apps" / "com.example.Notes" / "data"
        account.chmod(0o755)
        notes.mkdir(parents=True)
        account.chmod(0o555)
        (notes / "notes.db").write_bytes(b"notes")
        (account / "config" / "desktop").mkdir()
        (account / "config" / "desktop" / "appearance.toml").write_bytes(b"dark")
        # Apps lists the installed apps, so the one with data here is installed, and a second beside it.
        entries = account.parent / "installed" / "applications"
        entries.mkdir(parents=True)
        for ident, name in (("com.example.Notes", "Notes"), ("com.example.Other", "Other")):
            (entries / f"{ident}.desktop").write_text(f"[Desktop Entry]\nType=Application\nName={name}\nExec=/bin/true\n")
        env["XDG_DATA_DIRS"] = f"{entries.parent}:/usr/local/share:/usr/share"
        app = App(bundle=bundle, cwd=APP, size=None, env={**env, "KIT_NEW_INSTANCE": None})
        try:
            app.wait_first_frame()
            app.wait_sockets()
            app.inspect.idle(5)
            place_checks(app, account, env, bundle)
        finally:
            app.stop()


def place_checks(app, account, env, bundle):
    home = account / "files"

    def held():
        """Everything in the account but what Files keeps for itself."""
        own = account / "apps" / MANIFEST["kit"]["id"]
        return {str(path.relative_to(account)): path.read_bytes() if path.is_file() else None
                for path in sorted(account.rglob("*")) if path != own and own not in path.parents}

    def titled():
        return [child.get("label") for child in node(app, "files-toolbar-title").get("children", [])]

    def shows(title, *names):
        return bool(wait_for(lambda: titled()[:1] == [title] and all(name in rows(app) for name in names), 40))

    def open_row(name, title, *names):
        time.sleep(0.6)
        click(app, "files-table-" + name)
        key("ctrl+Down")
        check(f"files-places.open-{name}", shows(title, *names), [titled(), rows(app)])

    def app_row(ident):
        """The id of the app's row in Apps, which carries its record's revision."""
        return next((n["id"] for n in walk(app.tree()) if str(n.get("id", "")).startswith(f"files-apps-{ident}:")
                     and n.get("role") == "row"), None)

    def refused(where, name, is_app=False):
        """Every key and command that writes, with `name` selected, and after each a look at the disk."""
        before = held()
        time.sleep(0.6)
        row_id = app_row(name) if is_app else "files-table-" + name
        click(app, row_id)
        for label, press in (
            ("paste", lambda: key("ctrl+v")), ("cut", lambda: key("ctrl+x")),
            ("trash", lambda: key("ctrl+BackSpace")), ("delete-key", lambda: key("Delete")),
            ("delete-now", option_command_delete), ("new-folder", lambda: key("ctrl+shift+n")),
            ("rename", lambda: key("Return")), ("undo", lambda: key("ctrl+z")),
        ):
            # Return starts an app: it renames nothing, and apps_window.py presses it.
            if is_app and label == "rename":
                continue
            press()
            time.sleep(0.4)
            quiet = not any(node(app, item) for item in
                            ("files-name-field", "files-removal", "files-transfer-window"))
            check(f"files-places.{where}-{label}", quiet and held() == before and titled()[:1] != [],
                  [sorted(set(held()) ^ set(before)), focused(app)])
            if not quiet:
                key("Escape")
        on = [command for command in ("file.newFolder", "file.rename", "file.moveToTrash", "file.deleteImmediately",
                                      "edit.cut", "edit.paste") if menu_item(app, command)["isEnabled"]]
        check(f"files-places.{where}-menu-bar-off", not on, on)
        x, y = centre(app, row_id)
        pointer("move", int(x), int(y))
        pointer("rclick")
        time.sleep(0.8)
        menu_of, writing = (("files-apps-actions-menu", ("trash", "reset", "deleteData")) if is_app else
                            ("files-table-context-menu",
                             ("rename", "moveToTrash", "paste", "cut", "newFolder", "delete")))
        offered = [entry for entry in writing if node(app, f"{menu_of}-{entry}")]
        check(f"files-places.{where}-row-menu", not offered, offered)
        if is_app:
            check(f"files-places.{where}-row-menu-shown", node(app, f"{menu_of}-showData"))
        capture(app, f"places-{where}-menu")
        key("Escape")
        time.sleep(0.4)
        # A drag of the row onto another one moves nothing.
        other = "com.example.Other" if is_app else next((row for row in rows(app) if row != name), None)
        if other:
            pointer("move", int(x), int(y))
            pointer("down")
            to_x, to_y = centre(app, app_row(other) if is_app else "files-table-" + other)
            for step in range(1, 9):
                pointer("move", int(x + (to_x - x) * step / 8), int(y + (to_y - y) * step / 8))
            pointer("up")
            time.sleep(0.8)
            check(f"files-places.{where}-drag", held() == before and not node(app, "files-transfer-window"),
                  sorted(set(held()) ^ set(before)))

    wait_for(lambda: node(app, "files-table-Keep.txt"), 40)
    # Something on the clipboard, for Paste to be refused with.
    click(app, "files-table-Keep.txt")
    key("ctrl+c")
    check("files-places.start", titled()[:1] == ["Files"], titled())
    key("ctrl+Up")
    check("files-places.enclosing-folder", shows("Home", "apps", "config", "files", "trash"), [titled(), rows(app)])
    check("files-places.four", sorted(rows(app)) == ["apps", "config", "files", "trash"], rows(app))
    check("files-places.not-in-sidebar", not node(app, "files-sidebar-/home"))
    capture(app, "places-home")
    for name in ("config", "files", "trash"):
        refused("home-" + name, name)

    # Apps is the list of installed apps (T771). An app's folder opens by Show App Data, after a question.
    time.sleep(0.6)
    click(app, "files-table-apps")
    key("ctrl+Down")
    check("files-places.open-apps", wait_for(lambda: titled()[:1] == ["Apps"] and app_row("com.example.Notes"), 60),
          titled())
    capture(app, "places-apps")
    refused("apps", "com.example.Notes", is_app=True)
    time.sleep(0.6)
    x, y = centre(app, app_row("com.example.Notes"))
    pointer("move", int(x), int(y))
    pointer("rclick")
    wait_for(lambda: node(app, "files-apps-actions-menu-showData"), 30)
    click(app, "files-apps-actions-menu-showData")
    wait_for(lambda: node(app, "files-apps-confirmation"), 30)
    buttons = [n for n in walk(node(app, "files-apps-confirmation")) if n.get("role") == "button"]
    click(app, next(n["id"] for n in buttons if n.get("label") == "Show App Data"))
    check("files-places.show-app-data", shows("com.example.Notes", "data"), [titled(), rows(app)])
    check("files-places.apps-read-only", any("Read Only" in str(text) for text in titled()), titled())
    open_row("data", "data", "notes.db")
    refused("apps-inside", "notes.db")
    # Copying out works.
    time.sleep(0.6)
    click(app, "files-table-notes.db")
    key("ctrl+c")
    click(app, "files-sidebar-")
    wait_for(lambda: node(app, "files-table-Keep.txt"), 40)
    key("ctrl+v")
    check("files-places.copy-out", wait_for(lambda: (home / "notes.db").is_file()
          and (home / "notes.db").read_bytes() == b"notes", 40), os.listdir(home))
    wait_for(lambda: not node(app, "files-transfer-window"), 100)

    key("ctrl+shift+h")
    check("files-places.go-home", shows("Home", "config"), [titled(), rows(app)])
    open_row("config", "Config", "desktop", "user-dirs.dirs")
    check("files-places.config-read-only", any("Read Only" in str(text) for text in titled()), titled())
    capture(app, "places-config")
    refused("config", "user-dirs.dirs")
    open_row("desktop", "desktop", "appearance.toml")
    refused("config-inside", "appearance.toml")

    key("ctrl+shift+h")
    wait_for(lambda: node(app, "files-table-trash"), 40)
    time.sleep(0.6)
    click(app, "files-table-trash")
    key("ctrl+Down")
    check("files-places.trash", wait_for(lambda: titled()[:1] == ["Trash"], 40), titled())
    capture(app, "places-trash")

    # Another app asks Files to show Home, Apps and Config: none of them is shown.
    click(app, "files-sidebar-")
    wait_for(lambda: node(app, "files-table-Keep.txt"), 40)
    outer = {k: v for k, v in {**os.environ, **env}.items() if v is not None and k != "KIT_NEW_INSTANCE"}
    for path in (account, account / "apps", account / "config", account / "apps" / "com.example.Notes"):
        subprocess.run([NODE, CLI, "start", "--bundle", bundle, "--uris", str(path)],
                       cwd=APP, env=outer, capture_output=True, text=True, timeout=20)
        time.sleep(1.5)
        check(f"files-places.asked-{path.name if path != account else 'account'}",
              titled()[:1] == ["Files"] and "Keep.txt" in rows(app), [titled(), rows(app)])
        capture(app, f"places-asked-{path.name if path != account else 'account'}")


def show_item(bundle):
    """T1710. Use Kit's asker and its measured items, with the shipping Files on the session bus."""
    sys.path.insert(0, str(KIT / "packages/components/test"))
    from show_in_files import CHANGED, ID, SHOWN, World, owner_pid

    world = World()
    app = None
    try:
        folder, old = b"kitshow-folder", b"kitshow-old"
        for i in range(80):
            world.write(folder, f"Item-{i}".encode())
        # The byte name would look like the literal escape without Files' disambiguation.
        names = (b"Anchor", b"Z-\xff", br"Z-\xFF")
        for name in names:
            world.write(folder, name)
        anchor, odd, literal = (world.measure(folder, n) for n in names)
        for name in (b"gone", b"before", b"after"):
            world.write(old, name)
        gone, replaced = (world.measure(old, n) for n in (b"gone", b"before"))
        os.unlink(world.path(old, b"gone"))
        os.replace(world.path(old, b"after"), world.path(old, b"before"))

        app = App(bundle=bundle, cwd=APP, size=None, args=["--windowless"],
                  env={**launch_env(world.home), "KIT_NEW_INSTANCE": None})
        pid = app.p.pid
        app.wait_sockets()
        assert wait_for(lambda: owner_pid(ID) == pid, 50) and window_rect(pid) is None
        answer = world.ask(gone)
        time.sleep(.3)  # Allow an incorrect late open to reach sway before the valid request.
        check("files-show.windowless-changed", answer == CHANGED and owner_pid(ID) == pid
              and window_rect(pid) is None, answer)

        def shown(measured, label, case):
            answer = world.ask(measured)
            selected = [r for r in walk(node(app, "files-table-list"))
                        if r.get("role") == "row" and "selected" in r.get("states", [])]
            labels = [r.get("label") or "" for r in selected]
            visible, bounds = in_view(app, "files-table-list", selected[0]["id"]) if len(selected) == 1 else (False, [])
            check("files-show." + case, answer == SHOWN and owner_pid(ID) == pid and window_rect(pid)
                  and visible and label in labels[0] and ("⟨/" in label) == ("⟨/" in labels[0]),
                  {"answer": answer, "selection": labels, "bounds": bounds})

        shown(anchor, "Anchor", "first-window")
        click(app, "files-toolbar-search")
        typed("anchor")
        assert wait_for(lambda: rows(app) == ["Anchor"])
        click(app, "files-table-Anchor")

        def filtered():
            return rows(app) == ["Anchor"] and "selected" in node(app, "files-table-Anchor").get("states", [])

        assert wait_for(filtered)
        answer = world.ask(replaced)
        check("files-show.active-changed", answer == CHANGED and filtered(), answer)
        shown(odd, r"Z-\xFF ⟨/FF⟩", "hidden-byte-name")
        click(app, "files-toolbar-back")
        check("files-show.back", wait_for(filtered), rows(app))
        shown(literal, r"Z-\xFF", "hidden-literal")
    finally:
        if app:
            app.stop()
        shutil.rmtree(world.root)


def disk_scenes(root):
    """T2032. The shipped Files view with sample volumes and a simulated system dialog."""
    bundle = str(root / "disks.mjs")
    subprocess.run([NODE, CLI, "build", "--entry", "test/disks.tsx", "--css", "src/app.css", "--out", bundle],
                   cwd=APP, check=True, timeout=30)
    side = "files-sidebar-"
    studio, archive, travel, first, first_archive, second, second_archive = [
        side + "disk-v" + str(index) for index in range(1, 8)]
    toolbar = "files-toolbar-eject"

    def label(item):
        return node(app, item).get("label")

    def selected(item):
        return "selected" in node(app, item).get("states", [])

    def title():
        return [child.get("label") for child in node(app, "files-toolbar-title").get("children", [])]

    def browse():
        # The device name appears on both partitions that eject together, never on Travel.
        sidebar = walk(node(app, "files-sidebar"))
        start = next((i for i, n in enumerate(sidebar) if n.get("role") == "heading" and n.get("label") == "External Disks"), len(sidebar))
        end = next((i for i, n in enumerate(sidebar) if i > start and n.get("role") == "heading"), len(sidebar))
        items = [n for n in sidebar[start:end] if n.get("role") == "treeitem"]
        names = [item.get("label") for item in items]
        check("files-disks.flat", names == ["Studio", "Archive", "Travel"]
              and not any("expanded" in item.get("states", []) for item in items), names)
        # Locations comes after the disks, with Apps first (D577).
        after = [n.get("label") for n in sidebar[end:] if n.get("role") in ("heading", "treeitem")]
        check("files-disks.locations", after[:2] == ["Locations", "Apps"], after)
        width = ((app.inspect.drawn("files-split-sidebar") or {}).get("bounds") or [0, 0, 0])[2]
        check("files-disks.width", width == 200, width)
        actions = [label(item + "-eject") for item in (studio, archive, travel)]
        check("files-disks.targets", actions == ["Eject “Field SSD”", "Eject “Field SSD”", "Eject “USB Drive”"]
              and label(toolbar) == actions[0], actions)
        app.action("files-sidebar", "focus")
        check("files-disks.focus", wait_for(lambda: focused(app) == ["files-sidebar"]), focused(app))
        key("Down")
        check("files-disks.keyboard", wait_for(lambda: selected(archive) and title() == ["Archive", "Read Only · 5 items"]),
              [title(), focused(app)])
        key("Up")
        check("files-disks.return", wait_for(lambda: selected(studio) and focused(app) == ["files-sidebar"]),
              [title(), focused(app)])
        key("Down")
        check("files-disks.repeat", wait_for(lambda: selected(archive) and focused(app) == ["files-sidebar"]),
              [title(), focused(app)])
        click(app, toolbar)
        # A spinner stands in each button of the drive, and takes no press.
        def spinning(row):
            button = node(app, row + "-eject-busy")
            return (not node(app, row + "-eject") and button.get("label") == "Eject “Field SSD”"
                    and "disabled" in button.get("states", []))

        check("files-disks.ejecting", wait_for(lambda: all(spinning(row) for row in (studio, archive))),
              [node(app, row + "-eject-busy") for row in (studio, archive)])
        check("files-disks.home", wait_for(lambda: not node(app, studio) and not node(app, archive)
              and selected(side + "/") and "Documents" in rows(app) and label(travel) == "Travel", 32),
              [title(), rows(app), label(travel)])
        click(app, travel)
        check("files-disks.open", wait_for(lambda: selected(travel) and label(travel) == "Travel"
              and "Inventory.pdf" in rows(app) and label(toolbar) == "Eject “USB Drive”"), [label(travel), title(), rows(app)])

    def matching():
        def still_open():
            return (selected(second_archive) and title() == ["Archive", "Read Only · 3 items"]
                    and label(second) == "Studio, Disk 2" and label(second_archive) == "Archive, Disk 2"
                    and label(second_archive + "-eject") == label(toolbar) == "Eject Disk 2"
                    and "Mountains" in rows(app))

        check("files-disks.matching", still_open() and label(first) == "Studio, Disk 1"
              and label(first_archive) == "Archive, Disk 1" and label(first + "-eject") == "Eject Disk 1",
              [title(), label(first), label(first_archive), label(second), label(second_archive), rows(app)])
        click(app, first + "-eject")
        check("files-disks.survivor", wait_for(lambda: not node(app, first) and not node(app, first_archive)
              and still_open(), 32), [title(), label(second_archive), label(toolbar), rows(app)])
        capture(app, "disks-survivor")
        # T3165. The key of the Eject button.
        key("ctrl+e")
        check("files-disks.key", wait_for(lambda: not node(app, second) and not node(app, second_archive), 32),
              [title(), label(toolbar), rows(app)])

    def busy():
        dialog = "system-disk-busy"
        description = [n.get("label") for n in walk(node(app, dialog + "-middle")) if n.get("role") == "text"]
        check("files-disks.busy", label(dialog) == "Can’t Eject Disk" and label(dialog + "-alternate") == "Show Photos"
              and label(dialog + "-confirm") == "Quit and Eject" and any("Harbor.jpg" in (line or "") for line in description),
              [label(dialog), description])
        click(app, dialog + "-confirm")
        check("files-disks.save", wait_for(lambda: label("photos-edits") == "Save Changes Before Quitting?"
              and label("photos-edits-confirm") == "Save and Quit" and label("photos-edits-cancel") == "Cancel"),
              label("photos-edits"))
        click(app, "photos-edits-cancel")
        # The simulated eject removes both partitions after 1.4 seconds. A cancelled save must outlast it.
        time.sleep(1.6)
        check("files-disks.cancel", not node(app, "photos-edits") and not node(app, dialog) and selected(studio)
              and "Harbor.jpg" in rows(app) and label(archive + "-eject") == label(toolbar) == "Eject “Field SSD”",
              [title(), label(studio), label(archive), rows(app)])

    for name, exercise_scene in (("browse", browse), ("matching", matching), ("busy", busy)):
        app = App(bundle=bundle, cwd=APP, size=None, env={**launch_env(root / name), "KIT_LANG": "en", "FILES_DISK_SCENE": name})
        try:
            app.wait_first_frame()
            app.wait_sockets()
            for dark in (True, False):
                app.inspect.call("appearance", dark=dark)
                capture(app, "disks-" + name + ("-dark" if dark else "-light"))
            exercise_scene()
        finally:
            app.stop()

    # Exercise the application against Kit’s disk service stand-in as well.
    # The same relative path exists under Home, with different contents.
    trial = root / "service"
    (trial / "files/Photos").mkdir(parents=True)
    (trial / "files/Photos/Home.jpg").touch()
    app = App(bundle=bundle, cwd=APP, size=None, env={
        **launch_env(trial), "KIT_LANG": "en", "FILES_DISK_SCENE": "service", "FILES_TRIAL": str(trial),
    })
    try:
        app.wait_first_frame()
        app.wait_sockets()

        def partitions():
            return [row["id"] for row in walk(node(app, "files-sidebar"))
                    if row.get("role") == "treeitem" and row.get("id", "").startswith(side + "disk-")]

        check("files-disks.service", wait_for(lambda: len(partitions()) == 2 and rows(app) == ["Photos"], 60), partitions())
        if len(partitions()) != 2:
            return
        studio, archive = partitions()
        click(app, studio)
        check("files-disks.root", wait_for(lambda: selected(studio) and rows(app) == ["Photos"]
              and label(toolbar) == label(archive + "-eject") and bool(label(toolbar)), 60), [title(), rows(app)])
        capture(app, "disks-service")
        click(app, "files-table-Photos")
        pointer("click")
        check("files-disks.child", wait_for(lambda: rows(app) == ["Harbor.jpg"], 60), rows(app))
        # D556 also applies to disk folders. Home has a different Photos.
        from reopen import opened

        click(app, "files-table-Harbor.jpg")
        first, = app.inspect.call("window")["windows"]
        key("ctrl+n")

        def pair():
            ids = app.inspect.call("window")["windows"]
            if len(ids) != 2 or first not in ids:
                return False
            for window in ids:
                tree = app.inspect.call("tree", surface=window)
                row = find(tree, "files-table-Harbor.jpg")
                if not row or ("selected" in row.get("states", [])) != (window == first):
                    return False
            return True

        check("files-disks.new-window", wait_for(pair, 50), app.inspect.call("window")["windows"])
        saved = opened(trial)
        check("files-disks.transient", len(saved) == 2 and all(row[1:] == ("", "[]") for row in saved), saved)
        if len(saved) != 2:
            return
        key("ctrl+w")
        check("files-disks.original", wait_for(lambda: app.inspect.call("window")["windows"] == [first]
              and rows(app) == ["Harbor.jpg"] and selected("files-table-Harbor.jpg")), app.inspect.call("window")["windows"])
        click(app, archive + "-eject")
        check("files-disks.retired", wait_for(lambda: selected(side + "/") and rows(app) == ["Photos"]
              and not node(app, toolbar) and not node(app, archive + "-eject"), 60), [title(), rows(app)])
        # The card is still in its reader, and the drive has left the sidebar.
        check("files-disks.gone", wait_for(lambda: not partitions(), 60), partitions())
        capture(app, "disks-gone")
        click(app, "files-table-Photos")
        pointer("click")
        check("files-disks.separate", wait_for(lambda: rows(app) == ["Home.jpg"]), rows(app))
    finally:
        app.stop()


def read_from(path, mark):
    with open(path, errors="replace") as f:
        f.seek(mark)
        return f.read()


def drag_out_of_files(root, bundle):
    """T3143. Files and folders dragged out of Files by a real pointer, under our compositor, into an
    app of ours and a GTK 4 window (DRAG_TOOLKITS, as Kit's drag_out.py). Nothing is moved."""
    sys.path.insert(0, str(KIT / "packages/components/test"))
    import drag_out

    account = root / "account"
    home = account / "files"
    home.mkdir(parents=True)
    (home / "Things").mkdir()
    (home / "Things" / "inside.txt").write_bytes(b"inside")
    for name in ("a.txt", "b c.txt", "d.txt"):
        (home / name).write_bytes(name.encode())
    (home / "link.txt").symlink_to("a.txt")
    (home / os.fsdecode(b"odd\xff.txt")).write_bytes(b"odd")
    (home / os.fsdecode(b"odd\xfe")).mkdir()
    (home / os.fsdecode(b"odd\xfe") / "plain.txt").write_bytes(b"plain")
    env = account_folder(account)
    make_trash(account)
    work = root / "session"
    work.mkdir(mode=0o700)
    desk = drag_out.Desk(str(work))

    def kept():
        return {os.fsencode(path.relative_to(home)): path.read_bytes() if path.is_file() else None
                for path in sorted(home.rglob("*"))}

    original = kept()

    def path(*names):
        return [str(home / name) for name in names]

    def files_window():
        before = desk.windows()
        desk.count += 1
        # Narrow enough to leave the taking window's left side in sight, and tall enough for every
        # row of icons: a press below the window would go to the one under it.
        app = App(bundle=bundle, cwd=APP, size="700x620", n=desk.count,
                  env={**env, **desk.environment(), "KIT_LANG": "en", "WAYLAND_DEBUG": "client"})
        desk.apps.append(app)
        app.wait_first_frame(30)
        app.wait_sockets()
        app.inspect.idle(5)
        return app, desk.opened(before)

    def point(source, id):
        app, window = source
        x, y, wide, high = find(app.tree(), id)["bounds"]
        return int(window["x"] + x + wide / 2), int(window["y"] + y + high / 2)

    def press(source, id):
        # Apart from the last press: two close together open the item (T2992).
        time.sleep(0.6)
        desk.click(source, id)

    def also(source, id):
        desk.ok(cmd="test_key", code=29, state="press")
        press(source, id)
        desk.ok(cmd="test_key", code=29, state="release")

    def selected(source, id):
        return "selected" in node(source[0], id).get("states", [])

    def ours():
        target, taking = desk.app("dropTarget", "900x600")
        source = files_window()
        app, window = source
        at = drag_out.aim(taking, window)

        def got():
            return [d.get("files", []) for d in drag_out.said_after(target, "got", "got")]

        def dropped(name, row, want):
            before = len(got())
            began = desk.drag(source, row, at)
            wait_for(lambda: len(got()) > before)
            now = got()[before:]
            check("files-drag." + name, began and now == [want] and kept() == original,
                  {"began": began, "got": now, "want": want, "original_stays": kept() == original})

        def nothing(name, id):
            before, mark = len(got()), os.path.getsize(app.err_path)
            start, began = desk.begin(source, id)
            desk.move(at)
            desk.move((at[0] + 1, at[1]))
            time.sleep(0.5)
            desk.button(at, "release")
            time.sleep(0.5)
            said = drag_out.said(app, mark)
            # The press must have reached Files, or nothing would be said about the row.
            pressed = bool(re.search(r"wl_pointer[@#]\d+\.button\(", said))
            check("files-drag." + name, pressed and not began and "start_drag(" not in said
                  and len(got()) == before and kept() == original,
                  {"pressed": pressed, "began": began, "got": got()[before:]})

        def swept(name, start, to, prefix, names, want):
            """Selecting by dragging over the rows (T3182): seen while the button is down, and kept."""
            time.sleep(0.6)
            before, mark = len(got()), os.path.getsize(app.err_path)
            chosen = lambda: [item for item in names if selected(source, prefix + item)]
            desk.move(start)
            desk.button(start, "press")
            for step in range(1, 7):
                desk.move((start[0] + (to[0] - start[0]) * step // 6, start[1] + (to[1] - start[1]) * step // 6))
                time.sleep(0.05)
            held = wait_for(lambda: chosen() == want) and chosen()
            desk.button(to, "release")
            app.inspect.idle(5)
            time.sleep(0.3)
            check("files-drag." + name, held == want and chosen() == want and len(got()) == before
                  and "start_drag(" not in drag_out.said(app, mark) and kept() == original,
                  {"held": held, "after": chosen(), "want": want})

        for view, prefix in (("list", "files-table-"), ("icons", "files-icons-")):
            if view != "list":
                press(source, "files-toolbar-view-" + view)
                wait_for(lambda: node(app, prefix + "a.txt"))
            names = [name.removeprefix(prefix) for name in (item["id"] for item in walk(node(app, prefix + "list"))
                     if item.get("id", "").startswith(prefix))]
            dropped(view + ".file", prefix + "a.txt", path("a.txt"))
            dropped(view + ".folder", prefix + "Things", path("Things"))
            press(source, prefix + "a.txt")
            also(source, prefix + "b c.txt")
            also(source, prefix + "Things")
            chosen = [name for name in names if name in ("a.txt", "b c.txt", "Things")]
            check(f"files-drag.{view}.several-chosen", len(chosen) == 3 and wait_for(
                lambda: all(selected(source, prefix + name) for name in chosen)), [names, chosen])
            dropped(view + ".several", prefix + "a.txt", path(*chosen))
            # One that is not selected goes alone.
            dropped(view + ".unselected", prefix + "d.txt", path("d.txt"))
            nothing(view + ".link", prefix + "link.txt")
            odd = [name for name in names if name.startswith("\0")]
            check(view + ".odd-listed", len(odd) == 2, names)
            for index, name in enumerate(odd):
                nothing(f"{view}.not-text-{index}", prefix + name)
            # A selection that holds a link carries the rest of it, where Copy refuses the whole.
            press(source, prefix + "a.txt")
            also(source, prefix + "link.txt")
            dropped(view + ".with-link", prefix + "a.txt", path("a.txt"))
            # One that begins on the link itself starts nothing, selected as it is.
            nothing(view + ".from-a-selected-link", prefix + "link.txt")
            if view == "list":
                # A folder whose name is not text: nothing in it is given.
                press(source, prefix + next(name for name in odd if (home / os.fsdecode(bytes.fromhex(name[1:]))).is_dir()))
                desk.ok(cmd="test_key", code=29, state="press")
                desk.ok(cmd="test_key", code=24)  # O
                desk.ok(cmd="test_key", code=29, state="release")
                wait_for(lambda: node(app, prefix + "plain.txt"))
                nothing("list.in-a-folder-not-text", prefix + "plain.txt")
                press(source, "files-toolbar-back")
                wait_for(lambda: node(app, prefix + "a.txt"))
                # A row that is being renamed: a drag in its field selects text, and nothing is offered.
                press(source, prefix + "d.txt")
                desk.ok(cmd="test_key", code=28)
                check("files-drag.list.renaming", wait_for(lambda: node(app, "files-table-edit")), focused(app))
                nothing("list.rename-field", "files-table-edit")
                desk.ok(cmd="test_key", code=1)
                wait_for(lambda: not node(app, "files-table-edit"))
            if view == "list":
                # Past the name, a row is not dragged out: it sweeps.
                first, last = names.index("a.txt"), names.index("d.txt")
                want = names[first:last + 1]
                swept("list.swept", point(source, prefix + "a.txt"), point(source, prefix + "d.txt"), prefix, names, want)
            else:
                # From the empty ground after the last icon, over every one.
                want = [name for name in names if name != "list"]
                x, y, wide, high = find(app.tree(), prefix + "list")["bounds"]
                ground = (int(window["x"] + x + wide - 6), int(window["y"] + y + high - 6))
                swept("icons.swept", ground, point(source, prefix + want[0]), prefix, names, want)
            dropped(view + ".swept-then-dragged", prefix + "a.txt", path(*[name for name in want
                    if not name.startswith("\0") and name != "link.txt"]))
            # The next view starts with one selected: the selection goes with the window.
            press(source, prefix + "d.txt")

        # Trash offers nothing. The item goes there by the key, and back by Undo.
        press(source, "files-toolbar-view-list")
        wait_for(lambda: node(app, "files-table-d.txt"))
        press(source, "files-table-d.txt")
        desk.ok(cmd="test_key", code=111)
        wait_for(lambda: not (home / "d.txt").exists())
        press(source, "files-sidebar-/trash")
        listed = lambda: [item["id"] for item in walk(node(app, "files-trash-list")) if item.get("role") == "row"]
        check("files-drag.trash-listed", bool(wait_for(listed)), focused(app))
        row = next(iter(listed()), "files-trash-none")
        held = sorted(p.name for p in (account / "trash" / "files").iterdir())
        before, mark = len(got()), os.path.getsize(app.err_path)
        start, began = desk.begin(source, row)
        desk.move(at)
        desk.move((at[0] + 1, at[1]))
        time.sleep(0.5)
        desk.button(at, "release")
        time.sleep(0.5)
        said = drag_out.said(app, mark)
        check("files-drag.trash.nothing", bool(re.search(r"wl_pointer[@#]\d+\.button\(", said))
              and not began and len(got()) == before and "start_drag(" not in said
              and sorted(p.name for p in (account / "trash" / "files").iterdir()) == held == ["d.txt"],
              {"began": began, "got": got()[before:], "held": held})
        # What is not dragged out is swept, from its name too.
        check("files-drag.trash.swept", wait_for(lambda: selected(source, row)), row)
        press(source, "files-sidebar-/")
        desk.ok(cmd="test_key", code=29, state="press")
        desk.ok(cmd="test_key", code=44)  # Z
        desk.ok(cmd="test_key", code=29, state="release")
        check("files-drag.trash.undone", wait_for(lambda: kept() == original), sorted(kept()))
        desk.close()

    def gtk(gtk_root):
        heard = desk.work + "/gtk.txt"
        target, taking = drag_out.gtk_window(desk, gtk_root, heard)
        try:
            source = files_window()
            at = drag_out.aim(taking, source[1])

            def carried(name, row, want):
                mark = os.path.getsize(heard)
                began = desk.drag(source, row, at)
                got = lambda: sorted(line[5:] for line in read_from(heard, mark).splitlines()
                                     if line.startswith("file "))
                wait_for(lambda: got() == sorted(want))
                check("files-drag.gtk." + name, began and got() == sorted(want) and kept() == original,
                      {"began": began, "got": got(), "want": want})

            carried("file", "files-table-a.txt", path("a.txt"))
            carried("folder", "files-table-Things", path("Things"))
            press(source, "files-table-a.txt")
            also(source, "files-table-b c.txt")
            carried("several", "files-table-a.txt", path("a.txt", "b c.txt"))
            press(source, "files-toolbar-view-icons")
            wait_for(lambda: node(source[0], "files-icons-a.txt"))
            carried("icons", "files-icons-a.txt", path("a.txt", "b c.txt"))
        finally:
            target.terminate()
            target.wait(10)
            desk.close()

    try:
        ours()
        gtk_root = os.environ.get("DRAG_TOOLKITS")
        if gtk_root:
            gtk(os.path.join(os.path.abspath(gtk_root), "root"))
        elif os.environ.get("GITHUB_ACTIONS"):
            check("files-drag.gtk", False, "no GTK (DRAG_TOOLKITS), and a run on GitHub must have it")
        else:
            print("UNJUDGED files-drag.gtk: SKIPPED, no GTK (DRAG_TOOLKITS)", flush=True)
    finally:
        if failures and os.path.exists(desk.log_path):
            print(open(desk.log_path, errors="replace").read()[-4000:], flush=True)
        desk.stop()
        # So that the temporary folder can be removed.
        account.chmod(0o755)
        (account / "trash").chmod(0o755)


@contextlib.contextmanager
def files_on_desktop(chosen, bundle, n, env):
    """Files on our desktop with that shortcut key (tests/lib/desktop_app.py). Yields the app, a `press`
    and a `click` on a node, each waiting for the app to come to rest."""
    with app_on_desktop(chosen, bundle, APP, None, n, env=env) as (app, send, _):
        def press(key, *held):
            send(key, *held)
            app.inspect.idle(5)
            time.sleep(0.2)

        def click_node(target):
            x, y, wide, high = wait_for(lambda: node(app, target).get("bounds"), 34)
            send.click(x + wide / 2, y + high / 2)
            app.inspect.idle(5)
            # Two presses close together on a row would open it.
            time.sleep(0.8)

        yield app, press, click_node


def keys_in_browser(chosen, account, app, press, click_node):
    home, payloads = account / "files", account / "trash" / "files"

    def has(target):
        return bool(wait_for(lambda: node(app, target), 34))

    def gone(target):
        return bool(wait_for(lambda: not node(app, target), 34))

    def trashed():
        return sorted(path.name for path in payloads.iterdir())

    def says(key, ok):
        check(f"files-keys.{chosen}.{key}", ok, [sorted(os.listdir(home)), trashed()])

    click_node("files-table-Z.txt")
    for number, key, shown in (("1", "icons", "files-icons"), ("3", "columns", "files-columns"), ("2", "list", "files-table")):
        press(number, "mod")
        says(f"view-{key}", has(shown))
    sidebar = ("s", "mod", "ctrl" if chosen == "command" else "alt")
    press(*sidebar)
    says("hide-sidebar", gone("files-split-divider-sidebar"))
    press(*sidebar)
    says("show-sidebar", has("files-split-divider-sidebar"))

    click_node("files-table-Documents")
    press("o", "mod")
    says("open", has("files-table-Guide.md"))
    press("up", "mod")
    says("enclosing-folder", has("files-table-Z.txt"))
    click_node("files-table-Documents")
    press("o", "mod")
    has("files-table-Guide.md")
    press("h", "shift", "mod")
    says("go-home", has("files-table-config"))
    click_node("files-sidebar-")
    says("back-to-files", has("files-table-Z.txt"))

    def move():
        click_node("files-table-Z.txt")
        press("backspace", "mod")
        return bool(wait_for(lambda: trashed() == ["Z.txt"], 34))

    def in_trash():
        click_node("files-sidebar-/trash")
        click_node("files-trash-Z.txt")

    says("move-to-trash", move())
    in_trash()
    press("backspace", "mod")
    says("put-back", bool(wait_for(lambda: (home / "Z.txt").is_file() and trashed() == [], 34)))
    time.sleep(0.8)
    move()
    in_trash()
    press("backspace", "shift", "mod")
    says("empty-trash-asks", has("files-removal") and trashed() == ["Z.txt"])
    in_sight()
    press("esc")
    gone("files-removal")
    click_node("files-trash-Z.txt")
    press("backspace", "alt", "mod")
    says("delete-immediately-asks", has("files-removal") and trashed() == ["Z.txt"])


def menu_keys_on_desktop(root, bundle):
    """T3165. The menu's keys under our compositor, which takes the desktop's own before any app: each
    once with Command as the shortcut key and once with Control."""
    disks = str(root / "disks-keys.mjs")
    subprocess.run([NODE, CLI, "build", "--entry", "test/disks.tsx", "--css", "src/app.css", "--out", disks],
                   cwd=APP, check=True, timeout=60)
    for n, chosen in enumerate(("command", "control")):
        account = root / chosen
        with trash_account(account) as env:
            (account / "files" / "Documents" / "Guide.md").write_bytes(b"guide")
            (account / "files" / "Z.txt").write_bytes(b"last")
            with files_on_desktop(chosen, bundle, 90 + 2 * n, env) as (app, press, click_node):
                keys_in_browser(chosen, account, app, press, click_node)
        with trash_account(root / f"{chosen}-disks") as env:
            with files_on_desktop(chosen, disks, 91 + 2 * n, {**env, "FILES_DISK_SCENE": "browse"}) as (app, press, click_node):
                studio = "files-sidebar-disk-v1"
                click_node(studio)
                wait_for(lambda: node(app, "files-toolbar-eject"), 34)
                press("e", "mod")
                check(f"files-keys.{chosen}.eject", bool(wait_for(lambda: not node(app, studio), 134)), node(app, "files-toolbar-title"))


def main():
    kit = MANIFEST["kit"]
    scripts = MANIFEST["scripts"]
    overrides = [flag for name in ("dev", "start") for flag in shlex.split(scripts[name])
                 if flag in ("--size", "--title-bar")]
    check("files-home.window-defaults", SIZE == [980, 600] and kit["titleBar"] == "hidden"
          and kit["minSize"] == [680, 360] and not overrides, {"kit": kit, "overrides": overrides})
    args = shlex.split(scripts["start"])
    bundle = str(APP / args[args.index("--bundle") + 1])
    # A Mac-backed Linux mount can transcode undecodable filenames.
    output = Path(os.environ.get("FILES_TEST_ROOT", KIT.parent / "build"))
    output.mkdir(exist_ok=True)
    # Copy and Paste have a run of their own (T3072): `check.py copy`.
    if sys.argv[1:] == ["copy"]:
        for prefix, scene in (("files-copy-", copied_and_pasted), ("files-clipboard-", through_the_clipboard),
                              ("files-quit-", closed_during_copy),
                              ("files-shared-", shared_copy)):
            with tempfile.TemporaryDirectory(dir=output, prefix=prefix) as root:
                scene(Path(root).resolve(), bundle)
        return
    # Dragging out of the window has its own, under our compositor (T3143): `check.py drag`.
    if sys.argv[1:] == ["drag"]:
        if os.access(COMPOSITOR, os.X_OK):
            with tempfile.TemporaryDirectory(dir=output, prefix="files-drag-") as root:
                drag_out_of_files(Path(root).resolve(), bundle)
        elif (KIT / "target/compositor/required").exists():
            check("files-drag.compositor", False, "no compositor, and this run must have one")
        else:
            print("UNJUDGED files-drag: SKIPPED, no compositor (KIT_COMPOSITOR)", flush=True)
        return
    # Home, Apps and Config have theirs (T2985): `check.py places`.
    if sys.argv[1:] == ["places"]:
        with tempfile.TemporaryDirectory(dir=output, prefix="files-places-") as root:
            places(Path(root).resolve(), bundle)
        return
    # So has the Trash view (T2885): `check.py trash`.
    if sys.argv[1:] == ["trash"]:
        for prefix, scene in (("files-trash-", trash_view), ("files-trash-many-", trash_many),
                              ("files-trash-removal-", trash_removed), ("files-trash-several-", trash_several),
                              ("files-menu-", menu_keys), ("files-sidebar-", sidebar_keys)):
            with tempfile.TemporaryDirectory(dir=output, prefix=prefix) as root:
                scene(Path(root).resolve(), bundle)
        # T3165. The same keys under our compositor, which takes the desktop's before any app.
        with tempfile.TemporaryDirectory(dir=output, prefix="files-keys-") as root:
            menu_keys_on_desktop(Path(root).resolve(), bundle)
        return
    with tempfile.TemporaryDirectory(dir=output, prefix="files-home-") as root:
        account = Path(root).resolve()
        home = account / "files"
        for folder in ("Documents", "Pictures", "Music"):
            (home / folder).mkdir(parents=True)
        for name in (".profile", "Documents/.private", "Documents/Guide.md"):
            (home / name).touch()
        (home / "A.txt").write_bytes(b"first")
        (home / "Z.txt").write_bytes(b"last")
        env = account_folder(account)
        # Only a user the file system holds to its modes can see the top refuse a write.
        if os.geteuid():
            check("files-home.account-locked", not os.access(account, os.W_OK), oct(account.stat().st_mode))
        else:
            print("NOTE files-home.account-locked: run as root, which the folder's mode does not stop", flush=True)
        app = App(bundle=bundle, cwd=APP, size=None,
                  args=args[args.index("--bundle") + 2:],
                  env={**env, "KIT_LANG": "en", "KIT_WATCH_DRAWN": "files-table-*"})
        try:
            exercise(app, home)
            trash_unavailable(app, home)
            make_trash(account)
            trash_moves(app, account, home)
            edits(app, home)
            sidebar_focus(app)
            inline_edits(app, home)
        finally:
            app.stop()
            account.chmod(0o755)
            if (account / "trash").exists():
                (account / "trash").chmod(0o755)
    show_item(bundle)
    with tempfile.TemporaryDirectory(dir=output, prefix="files-trash-back-") as root:
        trash_back(Path(root).resolve(), bundle)
    with tempfile.TemporaryDirectory(dir=output, prefix="files-disks-") as root:
        disk_scenes(Path(root).resolve())


if __name__ == "__main__":
    main()
    sys.exit(len(failures))
