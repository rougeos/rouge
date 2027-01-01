"""T2885 on image 38: 2, 5 and 50 items to the Trash and one Undo, in three views, by four ways."""
import os
import sys
import time

sys.path.insert(0, os.path.join(os.getcwd(), "i38") if os.path.isdir("i38") else os.path.dirname(os.path.abspath(__file__)))
from common import *  # noqa: E402,F401,F403
from start import start  # noqa: E402
from world import *  # noqa: E402,F401,F403

d = D  # noqa: F821
p = Several(start(d).d)
make(d)
FIRST = d.disk()
VIEWS = os.environ.get("I38_VIEWS", "list icons columns").split()
COUNTS = [int(c) for c in os.environ.get("I38_COUNTS", "2 5 50").split()]
HOWS = ("delete", "ctrl+backspace", "file menu", "row menu")


def case(view, count, how):
    step = f"{view} {count} {how}"
    folder = "Documents/Many" if count == 50 else "Documents/Five"
    before = d.disk()
    want = select(p, count)
    w = p.win()
    said, was = p.said_count(w), p.stands(w)
    d.shot(f"{view}-{count}-selected") if how == "delete" else None
    menu = invoke(p, how, want[-1] if count != 50 else "n-03.txt")
    after = settle(p, lambda x: not moved_all(before, x, folder, want))
    everything(after, FIRST)
    bad = moved_all(before, after, folder, want)
    moved = p.win()
    if how == "delete":
        d.shot(f"{view}-{count}-moved")
    verdict(step + ": all go", said == count and not bad, selected=said, bad=bad[:4], stands_before=was, stands_after=p.stands(moved),
            dialog=dialogs(p), menu=menu)
    if how == "file menu":
        p.menu("Edit", "Undo")
    else:
        d.key("ctrl+z")
    after = settle(p, lambda x: not diff(before, x, folder))
    everything(after, FIRST)
    bad = diff(before, after, folder)
    time.sleep(0.5)
    back = p.win()
    if how == "delete":
        d.shot(f"{view}-{count}-undone")
    verdict(step + ": one Undo brings all back identical", not bad, bad=bad[:5], stands=p.stands(back), dialog=dialogs(p))
    if bad:
        raise RuntimeError("the folder is not as it was")


def scrolled(view):
    """A long folder, scrolled: what is selected and where the list stands."""
    p.open_files()
    p.folder("Long", "f-00.txt", view)
    before = d.disk()
    def over(w):
        """A point of the window over the long folder's own list (in Columns, its column)."""
        n = next(n for n in w["nodes"] if (row_name(n) or "").startswith("f-") and n[3])
        return n[3][0] + min(60, n[3][2] / 2), w["height"] // 2

    w = p.win()
    p.wheel(w, 6 if view == "icons" else 5, *over(w))
    w = p.win()
    top = p.stands(w)
    names = [row_name(n) for n in w["nodes"] if row_name(n) and row_name(n).startswith("f-") and 60 < n[3][1] < w["height"] - 60]
    first = names[len(names) // 3]
    p.pick(w, first)
    start_ = LONG.index(first)
    last = LONG[min(start_ + 49, 89)]
    for _ in range(40):
        w = p.win()
        n = p.row(w, last)
        if n and n[3] and 60 < n[3][1] and n[3][1] + n[3][3] < w["height"] - 10:
            break
        p.wheel(w, 2, *over(w))
    p.pick(p.win(), last, hold="shift")
    w = p.win()
    want = LONG[start_:LONG.index(last) + 1]
    count, was = p.said_count(w), p.stands(w)
    d.shot(f"{view}-long-selected")
    d.key("delete")
    after = settle(p, lambda x: not moved_all(before, x, "Documents/Long", want))
    everything(after, FIRST)
    bad = moved_all(before, after, "Documents/Long", want)
    time.sleep(1)
    now = p.stands(p.win())
    d.shot(f"{view}-long-moved")
    d.key("ctrl+z")
    after = settle(p, lambda x: not diff(before, x, "Documents/Long"))
    everything(after, FIRST)
    wrong = diff(before, after, "Documents/Long")
    time.sleep(1.5)
    back = p.stands(p.win())
    d.shot(f"{view}-long-undone")
    verdict(f"{view} scrolled list, {len(want)} by Shift+click: move and Undo", count == len(want) and not bad and not wrong,
            selected=count, want=[want[0], want[-1]], bad=bad[:3], wrong=wrong[:3], top=top, before=was, after_move=now, after_undo=back)


try:
    for view in VIEWS:
        for count in COUNTS:
            def run():
                p.open_files()
                p.folder("Many" if count == 50 else "Five", STAYS[0] if count == 50 else "y-stay.txt", view)
                for how in HOWS:
                    case(view, count, how)
            part(p, f"{view} {count}", run)
        part(p, f"{view} scrolled", lambda: scrolled(view))
    everything(d.disk(), FIRST)
    verdict("end: every file is still there with its contents", True)
finally:
    summary()
