"""T2885 as in desktop 90: several items to the Trash and one Undo, at the top and in a subfolder; ~/trash."""
import json
import os
import sys
import time

sys.path.insert(0, os.path.join(os.getcwd(), "i40") if os.path.isdir("i40") else os.path.dirname(os.path.abspath(__file__)))
from head import *  # noqa: E402,F401,F403
from world import *  # noqa: E402,F401,F403

d = D  # noqa: F821
p = begin(d, OUT)  # noqa: F821
p = Several(p.d)
make(d)
d.sh("printf 'a\\n' > 'r one é.txt'; head -c 100000 /dev/urandom > 'r two.bin'; mkdir -p 'r box/in'; printf 'deep\\n' > 'r box/in/d.txt'")
FIRST = d.disk()


def trash_place():
    return d.call("root", "ls -ldn /home/g38/trash /home/g38/trash/files /home/g38/trash/info; ls -A /home/g38/trash/files | head; ls -d /home/.volume/*/trash 2>&1")["out"]


def root_case():
    p.open_files()
    names = ["r box", "r one é.txt", "r two.bin"]
    before = d.disk()
    p.pick(p.win(), names[0])
    for n in names[1:]:
        p.pick(p.win(), n, hold="ctrl")
    said = p.said_count(p.win())
    d.shot("root-selected")
    d.key("delete")
    after = settle(p, lambda x: all(n not in x["home"] for n in names))
    d.shot("root-moved")
    new = sorted(k for k in payload(after) if k.count("/") == 1)
    same_trees = all(any(subtree(after["trash"], k) == subtree(before["home"], n) for k in new) for n in names)
    print("trash after move", trash_place(), flush=True)
    verdict("top of Files: three items go to ~/trash, the same files", said == 3 and len(new) == 3 and same_trees
            and len(records(after)) == 3, selected=said, payload=new, records=[v.get("text") for v in records(after).values()], dialog=dialogs(p))
    d.key("ctrl+z")
    after = settle(p, lambda x: not diff(before, x, "."))
    everything(after, FIRST)
    d.shot("root-undone")
    wrong = diff(before, after, ".")
    verdict("top of Files: one Undo brings all three back byte for byte, Trash empty", not wrong, wrong=wrong[:5],
            stands=p.stands(p.win()), dialog=dialogs(p))
    p.close_all()


def case(view, count, how):
    step = f"{view} {count} {how}"
    folder = "Documents/Many" if count == 50 else "Documents/Five"
    p.open_files()
    p.folder("Many" if count == 50 else "Five", STAYS[0] if count == 50 else "y-stay.txt", view)
    before = d.disk()
    want = select(p, count)
    w = p.win()
    said = p.said_count(w)
    d.shot(f"{view}-{count}-selected")
    invoke(p, how, want[-1] if count != 50 else "n-03.txt")
    after = settle(p, lambda x: not moved_all(before, x, folder, want), 30)
    everything(after, FIRST)
    bad = moved_all(before, after, folder, want)
    d.shot(f"{view}-{count}-moved")
    verdict(step + ": all go to ~/trash", said == count and not bad, selected=said, bad=bad[:4], dialog=dialogs(p))
    if how == "file menu":
        p.menu("Edit", "Undo")
    else:
        d.key("ctrl+z")
    after = settle(p, lambda x: not diff(before, x, folder), 30)
    everything(after, FIRST)
    bad = diff(before, after, folder)
    time.sleep(0.5)
    d.shot(f"{view}-{count}-undone")
    verdict(step + ": one Undo brings all back byte for byte", not bad, bad=bad[:5], stands=p.stands(p.win()), dialog=dialogs(p))
    p.close_all()


try:
    part(p, "root", root_case)
    for view, count, how in (("list", 5, "delete"), ("list", 50, "file menu"), ("icons", 5, "row menu"), ("columns", 5, "ctrl+backspace")):
        part(p, f"{view} {count} {how}", lambda: case(view, count, how))
    print("places at the end", trash_place(), flush=True)
    p.open_files()
    w = p.win()
    print("sidebar at the end", [n[2] for n in w["nodes"] if (n[0] or "").startswith("files-sidebar") and n[2]], flush=True)
    everything(d.disk(), FIRST)
    verdict("end: every file is still there with its contents", True)
finally:
    summary()
