"""T2417 on image 40: two folders of one name in the dock, across sign-out, one removed."""
import json
import os
import sys
import time

sys.path.insert(0, os.path.join(os.getcwd(), "i40") if os.path.isdir("i40") else os.path.dirname(os.path.abspath(__file__)))
from sweep import *  # noqa: E402,F401,F403

d = D  # noqa: F821
p = begin(d, OUT)  # noqa: F821
d.sh("mkdir -p Documents/One/Same Documents/Two/Same; echo 1 > Documents/One/Same/first.txt; echo 2 > Documents/Two/Same/second.txt")


def tiles():
    u = p.ui()
    return [[n[0], n[2], n[3]] for n in u["shell"] or [] if (n[0] or "").startswith("dock-folder-") and n[1] == "button"]


def sidebar_words():
    return [n[2] for n in p.win()["nodes"] if (n[0] or "").startswith("files-sidebar") and n[2]]


def menu_of(name):
    p.pick(p.win(), name, button="right")
    u = p.until("row menu", lambda u: any((m[2] or "").startswith(("Rename", "Move to Trash")) for m in p.menu_items(u)), 10)
    return p.menu_items(u)


def choose(items, text):
    d.click(*next(m for m in items if m[2].startswith(text))[5])
    time.sleep(2)


def add(parent):
    p.sidebar_to("Documents")
    p.pick(p.win(), parent, count=2)
    p.until("Same", lambda u: p.row(p.front(u), "Same"))
    items = menu_of("Same")
    d.shot("menu-" + parent)
    print(parent, "menu", [m[2] for m in items], flush=True)
    choose(items, "Add to Dock")


def card_contents(tile):
    p.close_all()
    d.click(*p.dock_point([tile[0], None, tile[1], tile[2]]))
    time.sleep(2.5)
    u = p.ui()
    got = [str(n[2]) for n in u["shell"] or [] if (n[0] or "").startswith(tile[0]) and n[2]]
    d.shot("card-" + tile[0][-12:].replace("/", "-"))
    d.key("esc"); time.sleep(1)
    return got


def run():
    p.open_files()
    side0 = sidebar_words()
    base = [t[0] for t in tiles()]
    add("One"); add("Two")
    t = tiles()
    new = [x for x in t if x[0] not in base]
    d.shot("dock-two")
    shell_dump(p, "dock with two", 60)
    print("tiles", t, "new", new, flush=True)
    verdict("two folders named Same are two tiles in the dock", len(new) == 2, tiles=t)
    items = menu_of("Same")
    verdict("the menu of a folder in the dock says Remove from Dock", any(m[2].startswith("Remove from Dock") for m in items), menu=[m[2] for m in items])
    d.key("esc"); time.sleep(1)
    side1 = sidebar_words()
    verdict("Favorites in Files are unchanged", side0 == side1, before=side0, after=side1)
    cards = {x[0]: card_contents(x) for x in new}
    print("cards", cards, flush=True)
    verdict("each tile shows its own folder's file", sorted(("first.txt" in " ".join(c), "second.txt" in " ".join(c)) for c in cards.values()) == [(False, True), (True, False)], cards=cards)
    p.close_all()
    sign_out_and_in(p, "dock")
    after = tiles()
    d.shot("dock-after-signin")
    verdict("both tiles are there after sign-out and sign-in", [x[0] for x in after] == [x[0] for x in t], before=[x[0] for x in t], after=[x[0] for x in after])
    p.open_files(); p.sidebar_to("Documents"); p.pick(p.win(), "One", count=2)
    p.until("Same", lambda u: p.row(p.front(u), "Same"))
    items = menu_of("Same")
    d.shot("menu-remove")
    choose(items, "Remove from Dock")
    left = [x for x in tiles() if x[0] not in base]
    d.shot("dock-one-left")
    verdict("removing one leaves exactly one", len(left) == 1, tiles=left)
    c = card_contents(left[0]) if left else []
    verdict("the one left is the other folder", any("second.txt" in s for s in c) and not any("first.txt" in s for s in c), card=c)
    disk = d.disk()["home"]
    verdict("both folders and their files are still there", all(k in disk for k in ("Documents/One/Same/first.txt", "Documents/Two/Same/second.txt")))
    p.open_files()
    verdict("Favorites are unchanged at the end", sidebar_words() == side0, after=sidebar_words())
    p.close_all()
    sign_out_and_in(p, "after removal")
    still = [x for x in tiles() if x[0] not in base]
    d.shot("dock-one-after-signin")
    verdict("after another sign-in only the one kept is there", [x[0] for x in still] == [x[0] for x in left], tiles=still)
    if still:
        d.click(*p.dock_point([still[0][0], None, still[0][1], still[0][2]]), button="right"); time.sleep(2)
        d.shot("tile-menu")
        u = p.ui()
        item = next(n for n in u["shell"] if (n[0] or "").endswith("-place-menu-remove"))
        x, y, w, h = item[3]
        d.click(x + w / 2, 800 - 116 + y + h / 2); time.sleep(2)
        d.shot("tile-removed")
        verdict("Remove from Dock in the tile's own menu removes it", not [t_ for t_ in tiles() if t_[0] not in base], tiles=tiles())


step(p, "dock", run)
summary()
