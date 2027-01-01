"""Steps 1 to 6 of the installed check (T2885), with the single-item commands of desktop 86."""
import os
import sys
import time

sys.path.insert(0, os.path.join(os.getcwd(), "i37") if os.path.isdir("i37") else os.path.dirname(os.path.abspath(__file__)))
from common import *  # noqa: E402,F401,F403
from start import start  # noqa: E402

d = D  # noqa: F821
ONLY = globals().get("ONLY")
A, B = "Documents/alpha.txt", "Documents/beta.txt"
p = start(d)
d.sh("cd Documents && printf 'alpha contents\\n' > alpha.txt && printf 'beta contents, longer\\n' > beta.txt "
     "&& chmod 640 alpha.txt && chmod 600 beta.txt && touch -d '2025-03-04 05:06:07.123456789' alpha.txt "
     "&& touch -d '2025-06-07 08:09:10.987654321' beta.txt")
FIRST = d.disk()
NAMES = ["alpha.txt", "beta.txt"]


def listed(want, what="listing"):
    """Every window lists exactly the wanted of alpha and beta."""
    try:
        u = p.until(what, lambda u: all(p.names(w, NAMES) == want for w in u["wins"]), 15)
    except TimeoutError:
        u = p.u
    return [p.names(w, NAMES) for w in u["wins"]]


def check_move(step, before, path, name, others):
    time.sleep(1.5)
    after = d.disk()
    everything(after, FIRST)
    good, facts = moved_to_trash(before, after, path, name)
    good = good and all(same(entry(before, o), entry(after, o)) for o in others)
    lists = listed([n for n in NAMES if n != name] if name in NAMES else NAMES)
    good = good and (name not in NAMES or all(name not in l for l in lists))
    d.shot(step.split()[0] + "-moved")
    return verdict(step, good, listings=lists, dialog=[p.dialog(w) for w in p.u["wins"]], **facts)


def undo(step, before, path, how="ctrl+z"):
    if how == "menu":
        items, pressed = p.menu("Edit", "Undo")
    else:
        d.key(how)
    time.sleep(1.5)
    after = d.disk()
    everything(after, FIRST)
    lists = listed(NAMES)
    good = restored(before, after, path) and all(l == NAMES for l in lists)
    d.shot(step.split()[0] + "-undone")
    return verdict(step, good, listings=lists, entry=entry(after, path), trash=sorted(after["trash"]),
                   dialog=[p.dialog(w) for w in p.u["wins"]])


def two_windows():
    p.open_files()
    p.sidebar("Documents")
    d.key("ctrl+n")
    u = p.until("two windows", lambda u: len(u["wins"]) == 2 and p.row(p.front(u), "alpha.txt"))
    verdict("2 two windows at Documents", all(p.names(w, NAMES) == NAMES for w in u["wins"]),
            windows=[(w["id"], w["x"], w["y"], w["width"], w["height"], w["focused"], w["row"]["path"]) for w in u["wins"]])
    d.shot("two-windows")


def row_menu():
    before = d.disk()
    w = p.front(p.ui())
    p.pick(w, "alpha.txt")
    w = p.front(p.ui())
    p.pick(w, "beta.txt", button="right")
    u = p.until("row menu", lambda u: any((m[2] or "").startswith("Move to Trash") for m in p.menu_items(u)), 10)
    d.shot("3-row-menu")
    items = p.menu_items(u)
    sel = p.selected(p.front(u))
    print("row menu", [m[2] for m in items], "selected", sel)
    d.click(*next(m for m in items if m[2].startswith("Move to Trash"))[5])
    check_move("3 row menu Move to Trash takes the row under the menu", before, B, "beta.txt", [A])
    u = p.ui()
    verdict("3 the selection stays on the other file", p.selected(p.front(u)) == ["alpha.txt"], selected=p.selected(p.front(u)), while_menu=sel)
    undo("3 Edit menu Undo puts it back identical", before, B, how="menu")


def file_menu_and_occupant():
    before = d.disk()
    p.pick(p.front(p.ui()), "alpha.txt")
    items, pressed = p.menu("File", "Move to Trash")
    print("File menu", items)
    check_move("5 File menu Move to Trash", before, A, "alpha.txt", [B])
    d.sh("printf 'an occupant\\n' > Documents/alpha.txt")
    time.sleep(2)
    held = d.disk()
    d.key("ctrl+z")
    time.sleep(2)
    after = d.disk()
    everything(after, FIRST)
    u = p.ui()
    said = [p.dialog(w) for w in u["wins"]]
    d.shot("5-occupied")
    verdict("5 Undo with the old name occupied changes nothing and says so",
            entry(after, A) == entry(held, A) and payload(after) == payload(held) and records(after) == records(held) and any(said),
            dialog=said, occupant=entry(after, A), trash=sorted(after["trash"]))
    d.key("ret")
    time.sleep(1)
    d.sh("mv Documents/alpha.txt Documents/occupant.txt")
    time.sleep(2)
    d.key("ctrl+z")
    time.sleep(2)
    after = d.disk()
    everything(after, FIRST)
    verdict("5 Undo again after renaming the occupant restores the exact file",
            restored(before, after, A) and entry(after, "Documents/occupant.txt")["sha"] == entry(held, A)["sha"],
            listings=listed(NAMES), entry=entry(after, A), trash=sorted(after["trash"]), dialog=[p.dialog(w) for w in p.ui()["wins"]])
    d.sh("rm Documents/occupant.txt")
    time.sleep(1.5)


def keys():
    for label, chord in (("4 List: Delete", "delete"), ("4 List: Ctrl+Backspace (Command-Delete)", "ctrl+backspace")):
        before = d.disk()
        p.pick(p.front(p.ui()), "beta.txt")
        d.key(chord)
        check_move(label, before, B, "beta.txt", [A])
        undo(label + ", Ctrl+Z", before, B)
    for label, chord in (("4 plain Backspace does nothing", "backspace"), ("4 Meta+Backspace with the Control keyboard does nothing", "meta_l+backspace"),
                         ("4 Shift+Delete does nothing", "shift+delete")):
        before = d.disk()
        p.pick(p.front(p.ui()), "beta.txt")
        d.key(chord)
        time.sleep(2)
        after = d.disk()
        everything(after, FIRST)
        verdict(label, after == before, home=sorted(after["home"]), trash=sorted(after["trash"]))
    before = d.disk()
    p.pick(p.front(p.ui()), "alpha.txt")
    ev = d.key_events("delete")
    d.events(ev[:1], 0)
    time.sleep(2.5)
    d.events(ev[1:], 0)
    check_move("4 a held Delete moves one item only", before, A, "alpha.txt", [B])
    undo("4 held Delete, Ctrl+Z", before, A)


def view(name):
    p.press(p.front(p.ui()), "files-toolbar-view-" + name)
    return p.until("view " + name, lambda u: p.row(p.front(u), "beta.txt") and f"files-{'table' if name == 'list' else name}" in p.row(p.front(u), "beta.txt")[0])


def other_views():
    for v in ("icons", "columns"):
        view(v)
        for label, chord, name, path, other in ((f"4 {v}: Delete", "delete", "beta.txt", B, A),
                                                (f"4 {v}: Ctrl+Backspace", "ctrl+backspace", "alpha.txt", A, B)):
            before = d.disk()
            p.pick(p.front(p.ui()), name)
            print("selected", p.selected(p.front(p.ui())))
            d.key(chord)
            check_move(label, before, path, name, [other])
            undo(label + ", Ctrl+Z", before, path)
        before = d.disk()
        p.pick(p.front(p.ui()), "alpha.txt")
        p.pick(p.front(p.ui()), "beta.txt", button="right")
        u = p.ui()
        items = [m for m in p.menu_items(u) if (m[2] or "").startswith("Move to Trash")]
        d.shot(f"4-{v}-row-menu")
        if items:
            d.click(*items[0][5])
            check_move(f"4 {v}: row menu takes the row under it", before, B, "beta.txt", [A])
            undo(f"4 {v}: row menu, Ctrl+Z", before, B)
        else:
            verdict(f"4 {v}: row menu has Move to Trash", False, menu=[m[2] for m in p.menu_items(u)])
            d.key("esc")
    view("list")


def text_only():
    before = d.disk()
    u = p.ui()
    p.pick(p.front(u), "alpha.txt")
    p.press(p.front(p.ui()), "files-toolbar-search")
    time.sleep(0.5)
    d.type("alpha")
    time.sleep(1)
    value = lambda: (p.node(p.front(p.ui()), "files-toolbar-search") or [None] * 3)[2]
    typed = value()
    d.key("home")
    d.key("delete")
    time.sleep(0.7)
    after_delete = value()
    d.key("end")
    d.key("ctrl+backspace")
    time.sleep(0.7)
    after_command = value()
    time.sleep(1)
    after = d.disk()
    everything(after, FIRST)
    d.shot("4-search")
    verdict("4 Delete and Ctrl+Backspace in Search only edit text", after == before and after_delete != typed,
            typed=typed, after_delete=after_delete, after_ctrl_backspace=after_command)
    for _ in range(8):
        d.key("backspace")
    d.key("esc")
    time.sleep(1)
    p.sidebar("Documents")
    p.pick(p.front(p.ui()), "alpha.txt")
    d.key("ret")
    time.sleep(1.5)
    u = p.ui()
    fields = lambda u: [n for n in p.front(u)["nodes"] if n[1] == "textbox" and n[0] != "files-toolbar-search"]
    f0 = fields(u)
    d.shot("4-rename")
    d.key("delete")
    time.sleep(0.5)
    f1 = fields(p.ui())
    d.key("ctrl+backspace")
    time.sleep(0.5)
    f2 = fields(p.ui())
    d.key("esc")
    time.sleep(1.5)
    after = d.disk()
    everything(after, FIRST)
    verdict("4 Delete and Ctrl+Backspace in Rename only edit text", bool(f0) and after == before,
            field=[[n[2] for n in f] for f in (f0, f1, f2)], trash=sorted(after["trash"]), home=sorted(after["home"]))


def several():
    for v in ("list", "icons", "columns"):
        view(v)
        before = d.disk()
        p.pick(p.front(p.ui()), "alpha.txt")
        p.pick(p.front(p.ui()), "beta.txt", hold="ctrl")
        sel = p.selected(p.front(p.ui()))
        d.key("delete")
        d.key("ctrl+backspace")
        time.sleep(1.5)
        listed_items, enabled = p.menu("File", "Move to Trash", press=False)
        p.pick(p.front(p.ui()), "beta.txt", button="right")
        row = [m[2] for m in p.menu_items(p.ui())]
        d.shot(f"4-several-{v}")
        d.key("esc")
        time.sleep(0.8)
        after = d.disk()
        everything(after, FIRST)
        verdict(f"4 {v}: with two items selected Move to Trash is off",
                len(sel) == 2 and after == before and not enabled and not any((m or "").startswith("Move to Trash") for m in row),
                selected=sel, file_menu_enabled=enabled, row_menu=row, trash=sorted(after["trash"]))
    view("list")


def folder():
    d.sh("cd Documents && mkdir -p Folder && printf 'a child\\n' > Folder/child.txt && chmod 750 Folder")
    time.sleep(2)
    p.sidebar("Documents")
    p.until("Folder", lambda u: p.row(p.front(u), "Folder"))
    before = d.disk()
    p.pick(p.front(p.ui()), "Folder")
    d.key("ctrl+backspace")
    time.sleep(2)
    after = d.disk()
    everything(after, before)
    good, facts = moved_to_trash(before, after, "Documents/Folder", "Folder")
    child = [v for k, v in payload(after).items() if k.endswith("/child.txt")]
    verdict("6 a folder with a child moves whole", good and child and same(before["home"]["Documents/Folder/child.txt"], child[0]), child=child, **facts)
    d.key("ctrl+z")
    time.sleep(2)
    after = d.disk()
    verdict("6 Undo restores the folder and the child",
            restored(before, after, "Documents/Folder") and same(before["home"]["Documents/Folder/child.txt"], entry(after, "Documents/Folder/child.txt")),
            folder=entry(after, "Documents/Folder"), trash=sorted(after["trash"]))
    p.pick(p.front(p.ui()), "Folder")
    d.key("ctrl+backspace")
    time.sleep(2)
    moved = d.disk()
    n = len(p.ui()["wins"])
    d.key("ctrl+w")
    u = p.until("one window", lambda u: len(u["wins"]) == n - 1)
    time.sleep(1)
    w = u["wins"][0]
    if not w["focused"]:
        d.click(w["x"] + 300, w["y"] + 500)
        time.sleep(1)
    d.key("ctrl+z")
    time.sleep(2.5)
    after = d.disk()
    everything(after, before)
    d.shot("6-other-window")
    verdict("6 after closing the window, the other window does not undo that move; folder, child and record stay",
            after["trash"] == moved["trash"] and entry(after, "Documents/Folder") is None,
            trash=sorted(after["trash"]), dialog=[p.dialog(w) for w in p.ui()["wins"]], focused=p.front(p.u)["id"])


try:
    part(p, "2 windows", two_windows)
    part(p, "3 row menu", row_menu)
    if ONLY != "views":
        part(p, "5 File menu", file_menu_and_occupant)
    part(p, "4 keys", keys)
    part(p, "4 views", other_views)
    part(p, "4 text", text_only)
    part(p, "4 several", several)
    if ONLY != "views":
        part(p, "6 folder", folder)
    everything(d.disk(), FIRST)
    verdict("end: both files are still there with their identity and contents", True)
finally:
    summary()
