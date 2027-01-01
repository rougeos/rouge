"""T775 on image 40: what a columns window saves for a selection in its second column, and what sign-in brings back."""
import json
import os
import sys
import time

sys.path.insert(0, os.path.join(os.getcwd(), "i40") if os.path.isdir("i40") else os.path.dirname(os.path.abspath(__file__)))
from sweep import *  # noqa: E402,F401,F403

d = D  # noqa: F821
p = begin(d, OUT)  # noqa: F821
d.sh("cd Documents; mkdir -p Cols/Alpha/Inner Cols/Beta; echo deep > Cols/Alpha/Inner/deep.txt; echo a > Cols/Alpha/a.txt")
time.sleep(2)


def state(tag):
    w = p.win()
    got = {}
    for n in w["nodes"]:
        i = n[0] or ""
        if i.startswith("files-columns-") and row_name(n) and "selected" in (n[4] or []):
            got[i.split("-", 3)[2]] = row_name(n)
    d.shot(tag)
    print(tag, json.dumps({"title": w["title"], "selected": got, "rows": rows_of(p)}), flush=True)
    return w["title"], got


def go(key):
    d.key(key)
    time.sleep(1.5)


def case(tag, keys, want):
    def run():
        p.close_all()
        p.open_files()
        tap(p, "files-toolbar-view-list")
        p.sidebar_to("Documents")
        p.pick(p.win(), "Cols", count=2)
        p.until("Cols", lambda u: p.row(p.front(u), "Alpha"))
        p.view("columns", "Alpha")
        p.pick(p.win(), "Alpha")
        time.sleep(1)
        for key in keys:
            go(key)
        before = state(tag + "-before")
        time.sleep(30)
        later = state(tag + "-30s")
        sign_out_and_in(p, tag)
        after = state(tag + "-after")
        verdict(f"columns: {want} is still selected after sign-out and sign-in", after == before, before=before, later_rows=rows_of(p), after=after)
    step(p, tag, run)


case("folder", ("right", "down"), "a folder in the second column")
case("file", ("right", "down", "down"), "a file in the second column")
summary()
