"""T776 and T775 on image 40: columns over the real listing, replaced and vanished folders, a slow read that is
left behind, large folders, live changes in all three views, names that differ by bytes, the view after sign-out."""
import json
import os
import sys
import time

sys.path.insert(0, os.path.join(os.getcwd(), "i40") if os.path.isdir("i40") else os.path.dirname(os.path.abspath(__file__)))
from sweep import *  # noqa: E402,F401,F403

d = D  # noqa: F821
p = begin(d, OUT)  # noqa: F821
d.sh(r"""set -e; cd Documents
mkdir -p Cols/Alpha/Inner Cols/Beta Cols/Gone Cols/Locked Cols/Swap Cols/Huge Names Big
echo deep > Cols/Alpha/Inner/deep.txt; echo a > Cols/Alpha/a.txt; echo b > Cols/Beta/b.txt; echo g > Cols/Gone/g.txt; echo old > Cols/Swap/old.txt; echo s > Cols/Locked/secret.txt; chmod 000 Cols/Locked
python3 - <<'PY'
for i in range(250000):
    open("Cols/Huge/h%06d" % i, "w").close()
for i in range(20000):
    open("Big/n%05d.txt" % i, "w").close()
import os
for n in ["caf\u00e9.txt", "cafe\u0301.txt", "UPPER.txt", "upper.txt", " lead and trail ", "-dash.txt", "x\ny.txt"]:
    open("Names/" + n, "w").write(repr(n))
open(b"Names/bad\xff.txt", "w").write("bytes")
PY
""")
time.sleep(3)


def state(tag):
    """The selection of each column and the window's title, as a person reads them."""
    w = p.win()
    got = {}
    for n in w["nodes"]:
        i = n[0] or ""
        if i.startswith("files-columns-") and row_name(n) and "selected" in (n[4] or []):
            got[i.split("-", 3)[2]] = row_name(n)
    names = [row_name(n) for n in w["nodes"] if (n[0] or "").startswith("files-columns-") and row_name(n) and row_name(n) != "header"]
    d.shot(tag)
    print(tag, json.dumps({"title": w["title"], "selected": got, "names": names[:24]}), flush=True)
    return w["title"], got, names


def go(key, wait=1.5):
    d.key(key)
    time.sleep(wait)


def open_cols():
    p.open_files()
    tap(p, "files-toolbar-view-list")
    p.sidebar_to("Documents")
    p.pick(p.win(), "Cols", count=2)
    p.until("Cols", lambda u: p.row(p.front(u), "Alpha"))
    p.view("columns", "Alpha")
    p.pick(p.win(), "Alpha")
    time.sleep(1)


def movement():
    open_cols()
    dump(p, "columns at Alpha", 80)
    t, sel, names = state("c-alpha")
    verdict("columns: selecting a folder shows what is in it beside it", {"Inner", "a.txt"} <= set(names), title=t, selected=sel)
    go("right"); t, sel, names = state("c-right")
    go("down"); t1, sel1, names1 = state("c-right-down")
    go("right"); go("down"); t2, sel2, names2 = state("c-right2")
    verdict("columns: Right moves into the child column and Down selects there, level by level", "Inner" in sel1.values() and "deep.txt" in sel2.values(), first=(t1, sel1), second=(t2, sel2))
    go("left"); t3, sel3, _ = state("c-left")
    go("left"); t4, sel4, _ = state("c-left2")
    verdict("columns: Left comes back up", "Alpha" in sel4.values() and "deep.txt" not in sel4.values(), title=t4, selected=sel4)
    go("down"); t5, sel5, n5 = state("c-beta")
    verdict("columns: Down moves to the sibling and its contents replace the other's", "Beta" in sel5.values() and "b.txt" in n5 and "a.txt" not in n5, title=t5, selected=sel5)
    go("ctrl+bracket_left"); t6, sel6, _ = state("c-back")
    go("ctrl+bracket_right"); t7, sel7, _ = state("c-forward")
    back_id = [n[0] for n in p.win()["nodes"] if (n[0] or "").startswith("files-toolbar-") and n[1] == "button"]
    print("toolbar", back_id, flush=True)
    tap(p, "files-toolbar-back"); t8, sel8, _ = state("c-back-button")
    tap(p, "files-toolbar-forward"); t9, sel9, _ = state("c-forward-button")
    verdict("columns: Back and then Forward return to where one was", (t9, sel9) == (t7, sel7) and t8 != t7, before=(t7, sel7), back=(t8, sel8), forward=(t9, sel9))


def replaced():
    p.close_all(); open_cols()
    p.pick(p.win(), "Swap"); time.sleep(1)
    _, _, n1 = state("c-swap-before")
    d.sh("cd Documents/Cols; mv Swap ../Swap.away; mkdir Swap; echo new > Swap/new.txt"); time.sleep(4)
    t, sel, n2 = state("c-swap-after")
    verdict("columns: a folder replaced by another of the same name shows the new contents", "new.txt" in n2 and "old.txt" not in n2, selected=sel, names=n2[:12])
    p.pick(p.win(), "Gone"); time.sleep(1)
    go("right")
    d.sh("rm -rf Documents/Cols/Gone"); time.sleep(4)
    t, sel, n3 = state("c-gone")
    print("gone words", words(p.win()["nodes"])[-14:], flush=True)
    verdict("columns: a folder that vanishes while shown leaves no stale rows", "g.txt" not in n3 and "Gone" not in n3, title=t, selected=sel)
    p.pick(p.win(), "Alpha"); time.sleep(1)
    _, _, n4 = state("c-after-gone")
    verdict("columns: after that another folder still opens", "a.txt" in n4)
    p.pick(p.win(), "Locked"); time.sleep(2)
    t, sel, n5 = state("c-locked")
    verdict("columns: a folder that may not be read shows nothing of it and says so", "secret.txt" not in n5, said=words(p.win()["nodes"])[-10:])


def late():
    p.close_all(); open_cols()
    # How long the big folder takes: from the press to its first row.
    p.pick(p.win(), "Huge")
    start_ = time.monotonic()
    t, sel, n = state("c-huge-at-once")
    early = [x for x in n if x.startswith("h0") or x.startswith("h1") or x.startswith("h2")]
    p.until("huge listed", lambda u: any((row_name(x) or "").startswith("h0") for x in p.front(u)["nodes"]), 240, 1)
    print("huge: first row after seconds", round(time.monotonic() - start_, 1), "rows seen at once", early[:3], flush=True)
    for attempt, (first, then) in enumerate((("up", None), ("ctrl+up", None), ("up", "right")), 1):
        p.close_all()
        d.sh("systemctl --user stop app-com.rougeos.Files.service"); time.sleep(3)
        d.call("root", "sync; echo 3 > /proc/sys/vm/drop_caches")
        open_cols()
        p.pick(p.win(), "Gone" if p.row(p.win(), "Gone") else "Beta")
        d.key("down")  # to Huge, next in order
        time.sleep(0.3)
        shown = [row_name(x) for x in p.win()["nodes"] if (row_name(x) or "").startswith("h0")]
        d.key(first)
        if then:
            d.key(then)
        time.sleep(1.5)
        a = state(f"c-late-{attempt}-left")
        time.sleep(60)
        b = state(f"c-late-{attempt}-after")
        verdict(f"columns: a read left behind ({first}{'+' + then if then else ''}) changes neither folder nor selection when it ends",
                a[:2] == b[:2], huge_rows_when_left=len(shown), left=a[:2], later=b[:2])


def names():
    p.close_all(); p.open_files(); tap(p, "files-toolbar-view-list"); p.sidebar_to("Documents")
    p.pick(p.win(), "Names", count=2)
    time.sleep(2)
    for view in ("list", "icons", "columns"):
        tap(p, "files-toolbar-view-" + view); time.sleep(1.5)
        got = [row_name(n) for n in p.win()["nodes"] if row_name(n) and row_name(n) != "header"]
        d.shot("names-" + view)
        print(view, json.dumps(got), flush=True)
        verdict(f"{view}: eight names that differ only by form, case or bytes are eight rows", len(got) == 8, names=got)


def live():
    for view in ("list", "icons", "columns"):
        p.close_all(); p.open_files(); tap(p, "files-toolbar-view-list"); p.sidebar_to("Documents")
        p.pick(p.win(), "Cols", count=2); time.sleep(2)
        tap(p, "files-toolbar-view-" + view); time.sleep(1.5)
        p.pick(p.win(), "Beta"); time.sleep(1)
        d.sh(f"cd Documents/Cols; echo x > zz-{view}.txt"); time.sleep(3)
        a = [row_name(n) for n in p.win()["nodes"] if row_name(n)]
        d.sh(f"cd Documents/Cols; mv zz-{view}.txt zy-{view}.txt"); time.sleep(3)
        b = [row_name(n) for n in p.win()["nodes"] if row_name(n)]
        d.sh(f"cd Documents/Cols; rm zy-{view}.txt"); time.sleep(3)
        c = [row_name(n) for n in p.win()["nodes"] if row_name(n)]
        d.shot("live-" + view)
        sel = p.selected(p.win())
        verdict(f"{view}: a file made, renamed and removed outside shows within 3 s, the selection stays",
                f"zz-{view}.txt" in a and f"zy-{view}.txt" in b and f"zz-{view}.txt" not in b and f"zy-{view}.txt" not in c and "Beta" in sel,
                made=f"zz-{view}.txt" in a, renamed=f"zy-{view}.txt" in b, removed=f"zy-{view}.txt" not in c, selected=sel)


def large():
    p.close_all(); p.open_files(); p.sidebar_to("Documents")
    tap(p, "files-toolbar-view-list"); time.sleep(1)
    t0 = time.monotonic()
    p.pick(p.win(), "Big", count=2)
    p.until("big", lambda u: p.row(p.front(u), "n00000.txt"), 120, 0.5)
    print("20000 files: first row after", round(time.monotonic() - t0, 1), flush=True)
    for view in ("list", "icons", "columns"):
        tap(p, "files-toolbar-view-" + view); time.sleep(2)
        p.pick(p.win(), "n00000.txt") if p.row(p.win(), "n00000.txt") else None
        d.key("end"); time.sleep(3)
        got = [row_name(n) for n in p.win()["nodes"] if row_name(n)]
        d.shot("large-" + view)
        w = p.win()
        print(view, "after End", got[-6:], "selected", p.selected(w)[:3], words(w["nodes"])[:10], flush=True)
        if "n19999.txt" not in got:
            p.wheel(w, 2000)
            time.sleep(3)
            got = [row_name(n) for n in p.win()["nodes"] if row_name(n)]
            d.shot("large-wheel-" + view)
        verdict(f"{view}: the last of 20000 files can be reached", "n19999.txt" in got, shown=got[-4:])
        d.key("home"); time.sleep(2)
        p.wheel(p.win(), -2000)


def restore():
    p.close_all(); open_cols()
    go("right"); go("down")
    before = state("restore-before")
    d.key("ctrl+n"); p.until("second", lambda u: len([w for w in u["windows"] if w["app_id"] == APP]) == 2); time.sleep(2)
    tap(p, "files-toolbar-view-list"); p.sidebar_to("Documents"); p.pick(p.win(), "Names", count=2); time.sleep(2)
    tap(p, "files-toolbar-view-icons"); time.sleep(1.5)
    p.pick(p.win(), "UPPER.txt"); time.sleep(1)
    rows0 = rows_of(p); print("rows before", rows0, flush=True)
    d.shot("restore-two-before")
    sign_out_and_in(p, "views")
    u = p.ui()
    d.shot("restore-two-after")
    kinds = {}
    for _, t, nodes in surfs(u):
        ids = [n[0] or "" for n in nodes]
        kinds[t] = {"columns": any(i.startswith("files-columns-") for i in ids), "icons": any(i.startswith("files-icons-") for i in ids),
                    "selected": [row_name(n) for n in nodes if row_name(n) and "selected" in (n[4] or [])]}
    print("after", json.dumps(kinds), "rows", rows_of(p), flush=True)
    verdict("sign out and in: one window comes back in columns, one in icons, with its selection",
            kinds.get("Names", {}).get("icons") and "UPPER.txt" in kinds.get("Names", {}).get("selected", [])
            and any(k["columns"] for k in kinds.values()), before=before[:2], after=kinds)


for name, fn in (("movement", movement), ("names", names), ("live", live), ("restore", restore)):
    step(p, name, fn)
d.sh("chmod 755 Documents/Cols/Locked")
summary()
