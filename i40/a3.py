"""Image 41, Files: T3033 (windows come back after Quit) and T3017 (Undo selects what came back)."""
import json
import os
import sys
import time

sys.path.insert(0, os.path.join(os.getcwd(), "i40") if os.path.isdir("i40") else os.path.dirname(os.path.abspath(__file__)))
from head import *  # noqa: E402,F401,F403
from world import *  # noqa: E402,F401,F403

d = D  # noqa: F821
p = begin(d, OUT)  # noqa: F821
make(d)
d.sh("printf 'two\\n' > Downloads/got.txt; mkdir -p Downloads/Box; printf 'in\\n' > Downloads/Box/in.txt")


def view_of(win):
    for kind, name in (("files-table-", "list"), ("files-icons-", "icons"), ("files-columns-", "columns")):
        if any((n[0] or "").startswith(kind) and row_name(n) for n in win["nodes"]):
            return name
    return None


def state():
    """Each Files window: folder (title), size, place, view; and which is in front."""
    u = p.ui()
    return [{"title": w["title"], "size": [w["width"], w["height"]], "at": [w["x"], w["y"]], "view": view_of(w), "front": w["focused"]}
            for w in sorted(u["wins"], key=lambda w: w["id"])]


def same_set(a, b):
    key = lambda w: (w["title"], tuple(w["size"]), tuple(w["at"]), w["view"])
    return sorted(map(key, a), key=repr) == sorted(map(key, b), key=repr)


def front_of(a):
    return [w["title"] for w in a if w["front"]]


def set_up():
    """Documents in icons at one size, Downloads in list at another; Documents is used last."""
    p.open_files()
    p.sidebar_to("Documents")
    p.resize(-220, -90)
    p.press(p.win(), "files-toolbar-view-icons")
    time.sleep(1.5)
    d.key("ctrl+n")
    p.until("second", lambda u: len(windows(u, APP)) == 2)
    time.sleep(2)
    p.sidebar_to("Downloads")
    p.press(p.win(), "files-toolbar-view-list")
    time.sleep(1)
    p.resize(60, 40)
    first = p.wins()[0]
    d.click(first["at"][0] + 12 + 200, first["at"][1] + 12)
    time.sleep(2)
    got = state()
    print("two windows", got, flush=True)
    d.shot("set-up")
    if len(got) != 2 or got[0]["size"] == got[1]["size"] or got[0]["view"] == got[1]["view"]:
        print("note: the two windows do not differ as meant", got, flush=True)
    return got


def no_windows(seconds=30):
    p.until("no Files window", lambda u: not windows(u, APP), seconds)
    time.sleep(3)


def dock_open():
    p.until("dock", lambda u: p.shell_node(FILES))
    d.click(*p.dock_point(p.shell_node(FILES)))


def came_back(step, before, count):
    end = time.monotonic() + 40
    while time.monotonic() < end and len(windows(p.ui(), APP)) < count:
        time.sleep(1)
    time.sleep(6)
    got = state()
    d.shot(step)
    return got


def bar_nodes():
    u = p.ui()
    return [n for n in u["shell"] or [] if (n[0] or "").startswith("menu-bar-") and n[2]]


def press_title(match, index=0):
    u = p.ui()
    got = [n for n in u["shell"] or [] if n[2] == match and n[3] and n[3][1] < 28 and n[3][2] < 300 and n[1] in ("button", "menuitem")]
    got.sort(key=lambda n: n[3][0])
    x, y, w, h = got[index][3]
    d.click(x + w / 2, y + h / 2)
    time.sleep(1.5)
    return len(got)


def menu_quit():
    """Every press on a title of the bar named Files or File that lists a Quit."""
    u = p.ui()
    titles = [n[2] for n in sorted(u["shell"], key=lambda n: (n[3] or [0])[0]) if n[3] and n[3][1] < 28 and n[3][2] < 300 and n[3][0] < 640 and n[2] and n[1] in ("button", "menuitem")]
    print("bar titles", titles, flush=True)
    return titles


def quit_how(how):
    if how == "key":
        d.key("ctrl+q")
        return True
    if how in ("app-menu", "file-menu"):
        title = "Files" if how == "app-menu" else "File"
        press_title(title, -1 if how == "app-menu" else 0)
    elif how == "desktop-menu":
        press_title("Files", 0)
    elif how == "dock-menu":
        n = p.shell_node(FILES)
        d.click(*p.dock_point(n), button="right")
        time.sleep(1.5)
    u = p.ui()
    items = p.menu_items(u)
    print(how, "items", [(m[2], m[4]) for m in items], flush=True)
    d.shot("menu-" + how)
    q = next((m for m in items if str(m[2]).startswith("Quit")), None)
    if not q:
        d.key("esc")
        time.sleep(1)
        return False
    d.click(*q[5])
    return True


def quit_and_back(how):
    def run():
        before = set_up()
        if not quit_how(how):
            print(f"note: no Quit there ({how})", flush=True)
            p.close_all()
            return
        no_windows()
        print("after Quit: windows", windows(p.ui(), APP), "rows", p.rows(), flush=True)
        dock_open()
        got = came_back("back-" + how, before, 2)
        verdict(f"T3033 {how}: both windows come back with folder, size, place and view", same_set(before, got), before=before, after=got)
        verdict(f"T3033 {how}: (known T3057) the same one is in front", front_of(before) == front_of(got), before=front_of(before), after=front_of(got))
        p.close_all()
    part(p, "quit " + how, run)


def closed_stays_closed():
    before = set_up()
    d.key("ctrl+w")
    time.sleep(2)
    left = state()
    print("after closing one", left, flush=True)
    d.key("ctrl+q")
    no_windows()
    dock_open()
    got = came_back("closed-stays", left, 1)
    time.sleep(6)
    got = state()
    verdict("T3033 a window closed before Quit stays closed, the other comes back", same_set(left, got), closed=[w for w in before if w["title"] not in [x["title"] for x in left]], left=left, after=got)
    p.close_all()


def open_folder(kept_has_it):
    def run():
        before = set_up()
        if not kept_has_it:
            # Neither window shows Downloads: it is closed and a Files one takes its place.
            first = next(w for w in p.wins() if w["title"] == "Downloads")
            d.click(first["at"][0] + first["size"][0] - 300, first["at"][1] + first["size"][1] - 12)
            time.sleep(1.5)
            p.sidebar_to("Files")
            before = state()
            print("changed", before, flush=True)
        d.key("ctrl+q")
        no_windows()
        p.tile()
        p.press_open_folder()
        got = came_back("open-folder-" + ("kept" if kept_has_it else "new"), before, len(before) + (0 if kept_has_it else 1))
        time.sleep(5)
        got = state()
        verdict(f"T3033 Open Folder after Quit ({'Downloads was a kept window' if kept_has_it else 'Downloads was not kept'}): what comes back beside it",
                front_of(got) == ["Downloads"] and all(any(same_set([w], [g]) for g in got) for w in before), before=before, after=got)
        p.close_all()
    part(p, f"open folder {kept_has_it}", run)


# -- T3017

def in_view(win, names):
    out = []
    for n in win["nodes"]:
        if row_name(n) in names and n[3] and n[3][1] >= 20 and n[3][1] + n[3][3] <= win["height"]:
            out.append(row_name(n))
    return out


def undo_case(view):
    def run():
        p.close_all()
        p.open_files()
        p.folder("Long", "f-00.txt", view)
        p.wheel(p.win(), 10)
        time.sleep(1)
        s0 = p.stands(p.win())
        print("scrolled", s0, flush=True)
        visible = [row_name(n) for n in p.win()["nodes"] if row_name(n) and row_name(n).startswith("f-") and n[3] and n[3][1] >= 90
                   and n[3][1] + n[3][3] <= p.u["wins"][-1]["height"] - 30]
        if s0["first"] in ([], ["f-00.txt"]) or len(visible) < 6:
            raise RuntimeError(f"not scrolled as meant: {s0} {visible[:8]}")
        pickd = [visible[len(visible) // 2 - 1], visible[len(visible) // 2], visible[len(visible) // 2 + 1]]
        p.pick(p.win(), pickd[0])
        for n in pickd[1:]:
            p.pick(p.win(), n, hold="ctrl")
        s1 = p.stands(p.win())
        d.shot(f"undo-{view}-selected")
        d.key("delete")
        settle(p, lambda x: all(f"Documents/Long/{n}" not in x["home"] for n in pickd))
        time.sleep(1.5)
        s2 = p.stands(p.win())
        d.shot(f"undo-{view}-moved")
        gone = all(f"Documents/Long/{n}" not in d.disk()["home"] for n in pickd)
        verdict(f"T3017 {view}: the three are moved to the Trash", gone, picked=pickd, after=s2)
        d.key("ctrl+z")
        settle(p, lambda x: all(f"Documents/Long/{n}" in x["home"] for n in pickd))
        time.sleep(2)
        w = p.win()
        s3 = p.stands(w)
        sel = p.selected(w)
        seen = in_view(w, pickd)
        d.shot(f"undo-{view}-undone")
        verdict(f"T3017 {view}: after Undo the three are selected", sorted(sel) == sorted(pickd), selected=sel, want=pickd)
        verdict(f"T3017 {view}: they are in view", sorted(seen) == sorted(pickd), seen=seen)
        verdict(f"T3017 {view}: the list keeps its place", s3["first"] == s1["first"] and s3["last"] == s1["last"], before=s1, moved=s2, undone=s3)
        # Scrolled elsewhere before the Undo: it comes to what came back.
        d.key("delete")
        settle(p, lambda x: all(f"Documents/Long/{n}" not in x["home"] for n in pickd))
        p.wheel(p.win(), -40)
        top = p.stands(p.win())
        d.key("ctrl+z")
        settle(p, lambda x: all(f"Documents/Long/{n}" in x["home"] for n in pickd))
        time.sleep(2)
        w = p.win()
        d.shot(f"undo-{view}-from-the-top")
        verdict(f"T3017 {view}: Undo from the top of the list brings them into view, selected", sorted(p.selected(w)) == sorted(pickd) and sorted(in_view(w, pickd)) == sorted(pickd),
                top=top["first"], now=p.stands(w), seen=in_view(w, pickd))
        p.close_all()
    part(p, "undo " + view, run)



# Windows and their trees by the folder and size each says, not by order.
_ui = p.ui


def ui():
    u = _ui()
    trees = [w["nodes"] for w in u["wins"]]
    for w in u["wins"]:
        for t in trees:
            top = next((n for n in t if n[0] == "files" and n[1] == "window"), None)
            if top and top[2] == w["title"] and top[3] and abs(top[3][2] - w["width"]) <= 2 and abs(top[3][3] - w["height"]) <= 2:
                w["nodes"] = t
    return u


p.ui = ui


def open_folder_run(kept_has_it, n):
    def run():
        p.close_all()
        before = set_up()
        if not kept_has_it:
            w = next(w for w in p.wins() if w["title"] == "Downloads")
            d.click(w["at"][0] + w["size"][0] - 300, w["at"][1] + w["size"][1] - 12)
            time.sleep(1.5)
            u = p.ui()
            p.press(p.front(u), "files-sidebar-/")
            time.sleep(1.5)
            before = state()
            print("changed", before, flush=True)
        d.key("ctrl+q")
        no_windows()
        print("rows after Quit", p.rows(), flush=True)
        p.tile()
        d.shot(f"card-{kept_has_it}-{n}")
        p.press_open_folder()
        time.sleep(15)
        got = state()
        d.shot(f"open-folder-{kept_has_it}-{n}")
        time.sleep(5)
        got = state()
        print("rows after open", p.rows(), flush=True)
        verdict(f"T3033 Open Folder after Quit ({'Downloads kept' if kept_has_it else 'Downloads not kept'}, round {n}): Downloads is in front",
                front_of(got) == ["Downloads"], before=before, after=got)
        verdict(f"T3033 Open Folder after Quit round {n} {kept_has_it}: the kept windows come back beside it",
                all(any(w["title"] == g["title"] and w["size"] == g["size"] for g in got) for w in before), before=before, after=got)
        p.close_all()
    part(p, f"open folder {kept_has_it} {n}", run)


def dock_quit():
    before = set_up()
    n = p.shell_node(FILES)
    d.click(*p.dock_point(n), button="right")
    time.sleep(1.5)
    d.shot("dock-menu")
    d.key("up")
    time.sleep(0.5)
    d.shot("dock-menu-up")
    d.key("ret")
    no_windows()
    dock_open()
    got = came_back("back-dock-quit", before, 2)
    verdict("T3033 dock's Quit: both windows come back with folder, size, place and view", same_set(before, got), before=before, after=got)
    verdict("T3033 dock's Quit: (known T3057) the same one is in front", front_of(before) == front_of(got), before=front_of(before), after=front_of(got))
    p.close_all()


try:
    part(p, "dock quit", dock_quit)
    for n in (1, 2):
        open_folder_run(True, n)
        open_folder_run(False, n)
finally:
    summary()
