"""C. Files: made files go to the Trash and come back with Undo, unchanged (T2885); each window comes
back at its own size (T2769); Open Folder from the dock (T2760)."""
import os
import time

from report import check, fact, say, skip
from session import App, until
from shell import Shell, said

APP = "com.rougeos.Files"
NAMES = ["air-one.txt", "air-two.txt", "air-three.bin"]
HOLD = "air-files"
# Between a panel and what it is anchored to (kit/packages/components/src/popover.tsx).
PANEL_GAP = 4


def make(person):
    person.sh(f'mkdir -p "$HOME/files/Documents/{HOLD}" && cd "$HOME/files/Documents/{HOLD}" && echo one >air-one.txt && '
              'echo two >air-two.txt && head -c 3000000 /dev/urandom >air-three.bin')


def state(person):
    """name -> (inode, mode, sha256) of the made files that are in their folder."""
    rc, out = person.run("sh", "-c", f'cd "$HOME/files/Documents/{HOLD}" && for f in air-*; do [ -e "$f" ] && '
                                     'echo "$f $(stat -c "%i %a" "$f") $(sha256sum "$f" | cut -c1-16)"; done')
    return {x.split()[0]: x.split()[1:] for x in out.split("\n") if len(x.split()) == 4}


def in_trash(person):
    rc, out = person.run("ls", "-1", f"{person.trash}/files")
    return out.split() if rc == 0 else []


def row(app, name):
    return next((i for i in app.ids() if i.startswith(("files-table-", "files-icons-", "files-columns-")) and i.endswith("-" + name)), None)


def open_at_folder(box, app):
    if app.start() is None:
        raise RuntimeError("Files did not open")
    app.press("files-sidebar-Documents")
    found = until(lambda: row(app, HOLD), 20)
    app.press(found, count=2)
    if not until(lambda: row(app, NAMES[0]), 20):
        raise RuntimeError("the made folder did not open")


def trash(box, app):
    person, desk = box.person, box.desk
    before = state(person)
    open_at_folder(box, app)
    desk.key("mod+a")
    time.sleep(0.8)
    desk.key("delete")
    gone = until(lambda: not state(person), 15, 0.5)
    there = in_trash(person)
    if not check("C.trash: every made file goes to the Trash", gone and set(NAMES) <= set(there), {"left": sorted(state(person)), "trash": there}):
        desk.shot("C-trash")
    desk.key("mod+z")
    back = until(lambda: state(person) == before, 20, 0.5)
    if not check("C.trash: one Undo brings all back unchanged (inode, mode, sha256)", back and len(before) == 3,
                 {"before": before, "after": state(person)}):
        desk.shot("C-undo")
    app.quit_hard()


def sizes(desk):
    return sorted((w.get("title"), w["width"], w["height"]) for w in desk.windows(APP))


def resize(desk, dw, dh):
    w = desk.window(APP)
    x, y = w["x"] + w["width"] - 2, w["y"] + w["height"] - 2
    desk.drag((x, y), (min(desk.width - 5, x + dw), min(desk.usable[1] + desk.usable[3] - 5, y + dh)))
    time.sleep(1.5)


def windows(box, app):
    desk = box.desk
    open_at_folder(box, app)
    resize(desk, -180, -90)
    desk.key("mod+n")
    until(lambda: len(desk.windows(APP)) == 2, 20)
    time.sleep(2)
    app.press("files-sidebar-Documents")
    time.sleep(2)
    resize(desk, 60, 40)
    before = sizes(desk)
    in_front = (desk.window(APP) or {}).get("title")
    if not check("C.windows: two windows of two sizes", len(before) == 2 and before[0][1:] != before[1][1:], before):
        desk.shot("C-two-windows")
        app.quit_hard()
        return
    desk.key("mod+q")
    until(lambda: not desk.windows(APP), 20)
    try:
        shell = Shell(box.person)
    except LookupError as e:
        skip("C.windows: they come back after Quit", str(e))
        return
    icon = named(shell, "Files")
    if not check("C.windows: Files is in the dock", icon):
        return
    desk.click(*dock_place(desk, shell, *icon))
    until(lambda: len(desk.windows(APP)) == 2, 30)
    time.sleep(4)
    got = sizes(desk)
    if not check("C.windows: after Quit each window comes back at its own size and folder (from image 41: T3033)", got == before, {"before": before, "after": got}):
        desk.shot("C-windows-back")
    now = (desk.window(APP) or {}).get("title")
    if not check("C.windows: the window that was in front is in front again (from image 42: T3057)", now == in_front,
                 {"before": in_front, "after": now}):
        desk.shot("C-windows-order")
    asked_after_quit(box, app, shell)
    # Closed by the person, so that none comes back for the next check.
    for _ in range(4):
        if not desk.windows(APP):
            break
        desk.key("mod+w")
        time.sleep(1.5)
    app.quit_hard()


def asked_after_quit(box, app, shell):
    """Quit, then a folder asked for by the dock: it is in front, the kept windows behind it (T3033)."""
    desk = box.desk
    desk.key("mod+q")
    until(lambda: not desk.windows(APP), 20)
    tile = named(shell, "Downloads")
    if not check("C.windows: the Downloads tile is in the dock", tile):
        return
    desk.click(*dock_place(desk, shell, *tile))
    button = until(lambda: named(shell, "Open Folder"), 10, 1)
    place = button and card_point(desk, shell, tile, button)
    if not place:
        check("C.windows: the card offers Open Folder after Quit", False, bool(button))
        desk.key("esc")
        return
    desk.click(*place[0])
    until(lambda: len(desk.windows(APP)) >= 3, 30)
    time.sleep(4)
    titles = [w.get("title") for w in desk.windows(APP)]
    front = desk.window(APP) or {}
    if not check("C.windows: after Quit, the folder asked for is in front, the kept windows behind it (from image 42: T3033)",
                 len(titles) == 3 and front.get("title") == "Downloads" and front.get("focused"), {"windows": titles, "in front": front.get("title")}):
        desk.shot("C-asked-after-quit")


def dock_place(desk, shell, surface, path, dock=None):
    """The dock's surface is at the foot of the screen, 28 points above the room it keeps
    (desktop/apps/shell-dock/test/dock.py)."""
    x, y, w, h = shell.extents(path)
    # What opens over the dock has its places in the dock's own measure: a card is narrower than the screen.
    unit = shell.extents(dock or surface)[2] / desk.width or 1
    top = desk.usable[1] + desk.usable[3] - 28
    return (x + w / 2) / unit, top + (y + min(h, w) / 2) / unit


def named(shell, want):
    for surface, items in shell.surfaces():
        if any(n == "System menu" for n, _ in items):
            continue
        for n, path in items:
            if n == want:
                return surface, path
    return None


def card_point(desk, shell, tile, item):
    """Where to press ITEM of the card that the dock's TILE has open: (point, what it was reckoned
    from), or None. The card is a surface of its own, and what it holds has its places in it."""
    dock, slot = shell.extents(tile[0]), shell.extents(tile[1])
    unit = dock[2] / desk.width
    whole, at = shell.extents(item[0]), shell.extents(item[1])
    # The dialog: the largest thing in the card's surface that is smaller than it (the rest is shadow).
    inside = [e for e in (shell.extents(p) for p in shell.walk(item[0]))
              if e and 0 < e[2] < whole[2] and 0 < e[3] < whole[3] and e[0] <= at[0] and e[1] <= at[1]
              and e[0] + e[2] >= at[0] + at[2] and e[1] + e[3] >= at[1] + at[3]]
    if not inside:
        return None
    card = max(inside, key=lambda e: e[2] * e[3])
    over = desk.height - (dock[3] - slot[1]) / unit
    middle = (slot[0] + slot[2] / 2) / unit
    point = [round(middle + (at[0] + at[2] / 2 - (card[0] + card[2] / 2)) / unit),
             round(over - PANEL_GAP - (card[1] + card[3] - (at[1] + at[3] / 2)) / unit)]
    return point, {"dock surface": dock, "slot": slot, "card surface": whole, "card": card, "item": at, "press": point}


def keyboard_open_folder(box, shell, button):
    """Open Folder by Return, and whether the card answers any key (T2760)."""
    desk = box.desk
    focused = False
    for _ in range(12):
        if shell.focused(button[1]):
            focused = True
            break
        desk.key("tab")
        time.sleep(0.3)
    desk.key("ret")
    opened = bool(until(lambda: desk.windows(APP), 10))
    tab_moved = closed = None
    if not opened:
        had = shell.focused(button[1])
        desk.key("tab")
        time.sleep(0.5)
        tab_moved = had != shell.focused(button[1])
        desk.key("esc")
        closed = bool(until(lambda: not named(shell, "Open Folder"), 5, 0.5))
    time.sleep(2 if opened else 0)
    front = desk.window(APP) or {}
    if not check("C.dock: Open Folder by Return opens Downloads in front (from image 42: T3048)",
                 opened and front.get("title") == "Downloads" and front.get("focused"),
                 {"button had the focus": focused, "window": front.get("title"), "Tab moved the focus": tab_moved, "Escape closed the card": closed}):
        desk.shot("C-open-folder-keys")


def open_folder(box, app):
    desk = box.desk
    try:
        shell = Shell(box.person)
    except LookupError as e:
        skip("C.dock: Open Folder", str(e))
        return
    app.quit_hard()
    tile = named(shell, "Downloads")
    dock = said(n for _, items in shell.surfaces() if any(n == "Dock" for n, _ in items) for n, _ in items)
    if not check("C.dock: the Downloads tile is in the dock", tile, dock):
        return
    desk.click(*dock_place(desk, shell, *tile))
    button = until(lambda: named(shell, "Open Folder"), 10, 1)
    if not check("C.dock: its card offers Open Folder", button):
        desk.shot("C-dock-card")
        desk.key("esc")
        return
    keyboard_open_folder(box, shell, button)
    # By the pointer, as image 39's own check did.
    app.quit_hard()
    if not named(shell, "Open Folder"):
        desk.click(*dock_place(desk, shell, *tile))
    button = until(lambda: named(shell, "Open Folder"), 10, 1)
    if not check("C.dock: its card opens again", button):
        return
    place = card_point(desk, shell, tile, button)
    if not place:
        skip("C.dock: Open Folder by the pointer", "the desktop gives no bounds of the card's dialog")
        desk.key("esc")
        return
    point, places = place
    fact("C.dock: places", places)
    desk.shot("C-card-before-the-press")
    desk.click(*point)
    came = until(lambda: desk.windows(APP), 30)
    time.sleep(2)
    titles = [w.get("title") for w in desk.windows(APP)]
    if not check("C.dock: Open Folder, pressed by the pointer, opens one window at Downloads with the keyboard",
                 came and titles == ["Downloads"] and desk.window(APP).get("focused"),
                 {"windows": titles, "pressed": point, "card open still": bool(named(shell, "Open Folder"))}):
        desk.shot("C-open-folder")
        desk.key("esc")
    app.quit_hard()


def run(box):
    app = App(box.desk, APP, "files")
    make(box.person)
    try:
        for name, fn in (("C.trash", trash), ("C.windows", windows), ("C.dock", open_folder)):
            box.step(name, lambda: fn(box, app))
    finally:
        app.quit_hard()
        box.person.run("sh", "-c", f'rm -rf "$HOME/files/Documents/{HOLD}"; rm -rf {box.person.trash}/files/air-* '
                                   f'{box.person.trash}/info/air-*')
