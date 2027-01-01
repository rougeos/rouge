"""T2885 on image 38: what an Undo or a move of several does when something is in the way."""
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
d.sh("cd Documents && for f in occ-mid occ-first occ-folder gone-payload gone-both gone-first lock-mid lock-first lock-folder others row; "
     "do cp -a Five $f; done; for f in occ-fifty lock-fifty now; do cp -a Many $f; done")
time.sleep(3)
ONLY = os.environ.get("I38_CASES", "").split(",")
TRASH = "/home/.volume/$(id -u g38)/trash"


def root(code):
    r = d.call("root", code)
    if r["rc"]:
        raise RuntimeError(f"guest root: {r['out']}")
    return r["out"]


def inodes(disk):
    """ino -> where it is now."""
    return {v["ino"]: f"{part_}:{k}" for part_ in ("home", "trash") for k, v in disk[part_].items()}


def nothing_lost(before, after, but=()):
    """Every file and link of `before` is still somewhere with the same contents."""
    now = {v["ino"]: v for part_ in ("home", "trash") for v in after[part_].values()}
    gone = [k for k, v in before["home"].items() if ("sha" in v or "link" in v) and k not in but
            and (v["ino"] not in now or any(now[v["ino"]].get(i) != v.get(i) for i in ("sha", "link", "mode", "mtime", "uid", "gid")))]
    if gone:
        raise Lost(f"files lost or changed: {gone}")


def where(before, after, folder, names):
    """For each item: back in its place, in the Trash, or neither."""
    at = inodes(after)
    out = {}
    for n in names:
        ino = before["home"][f"{folder}/{n}"]["ino"]
        now = at.get(ino, "gone")
        out[n] = "back" if now == f"home:{folder}/{n}" else "trash" if now.startswith("trash:") else now
    return out


def told(step):
    time.sleep(0.5)
    said = dialogs(p)
    d.shot(step)
    if any(said):
        d.key("ret")
        time.sleep(1)
    return [s for s in said if s]


def ready(folder, count):
    p.open_files()
    p.folder(folder, STAYS[0] if count == 50 else "y-stay.txt")
    return f"Documents/{folder}"


def move(folder, count, expect_all=True):
    before = d.disk()
    want = select(p, count)
    order = p.selected(p.win())
    d.key("delete")
    if expect_all:
        after = settle(p, lambda x: not moved_all(before, x, folder, want))
    else:
        time.sleep(3)
        after = d.disk()
    nothing_lost(before, after)
    return before, want, order, after


def undo(before):
    d.key("ctrl+z")
    time.sleep(3)
    after = d.disk()
    return after


def tally(w):
    return {k: sum(1 for v in w.values() if v == k) for k in set(w.values())}


def occupied(folder_, count, name, kind):
    def run():
        folder = ready(folder_, count)
        before, want, order, moved = move(folder, count)
        path = f"Documents/{folder_}/{name}".replace("'", "'\\''")
        d.sh(f"mkdir '{path}'" if kind == "folder" else f"printf 'an occupant\\n' > '{path}'")
        time.sleep(3)
        held = d.disk()
        after = undo(before)
        nothing_lost(before, after)
        said = told(f"{folder_}-undo")
        w = where(before, after, folder, want)
        occupant = f"{folder}/{name}"
        untouched = after["home"].get(occupant) == held["home"].get(occupant)
        inside = [k for k in after["home"] if k.startswith(occupant + "/")] if kind == "folder" else []
        verdict(f"{folder_}: Undo with {name!r} taken by a {kind} overwrites nothing and says so",
                untouched and not inside and bool(said) and w[name] == "trash", said=said, where=tally(w),
                in_trash=[n for n in want if w[n] == "trash"][:6], order=order[:6])
        again = undo(before)
        nothing_lost(before, again)
        said = told(f"{folder_}-undo-again")
        verdict(f"{folder_}: Undo again while still taken changes nothing", again == after, said=said)
        d.sh(f"mv '{path}' '{path}.moved-away'")
        time.sleep(3)
        after = undo(before)
        nothing_lost(before, after)
        said = told(f"{folder_}-undo-freed")
        extra = f"{folder}/{name}.moved-away"
        after["home"].pop(extra, None)
        bad = diff(before, after, folder)
        verdict(f"{folder_}: Undo after renaming the occupant brings all back identical", not bad, bad=bad[:5], said=said)
    part(p, folder_, run)


def gone(folder_, name, also_record):
    def run():
        folder = ready(folder_, 5)
        before, want, order, moved = move(folder, 5)
        ino = before["home"][f"{folder}/{name}"]["ino"]
        key = next(k for k, v in moved["trash"].items() if v["ino"] == ino)[len("files/"):]
        safe = key.replace("'", "'\\''")
        code = f"cd {TRASH} && rm -rf -- 'files/{safe}'" + (f" 'info/{safe}.trashinfo'" if also_record else "")
        root(code)
        time.sleep(2)
        held = d.disk()
        after = undo(before)
        nothing_lost(before, after, but=[k for k in before["home"] if k == f"{folder}/{name}" or k.startswith(f"{folder}/{name}/")])
        said = told(f"{folder_}-undo")
        w = where(before, after, folder, want)
        facts = {"said": said, "where": w, "moved_in_order": order}
        what = "item and its record" if also_record else "item (its record left)"
        others = [n for n in want if n != name]
        verdict(f"{folder_}: Undo with one {what} gone from Trash says so and overwrites nothing",
                bool(said) and f"{folder}/{name}" not in after["home"], **facts)
        history = [w]
        for i in range(3):
            after = undo(before)
            said = told(f"{folder_}-undo-{i + 2}")
            history.append(where(before, after, folder, want))
            print(f"{folder_}: Undo number {i + 2} said {said}; {tally(history[-1])}", flush=True)
        items, pressed = p.menu("Edit", "Undo", press=False)
        left = [n for n in others if history[-1][n] != "back"]
        verdict(f"{folder_}: after further Undos every item that is still in Trash is back", not left,
                left_in_trash=left, edit_menu=items, undo_enabled=pressed)
    part(p, folder_, run)


def locked(folder_, count, name, how):
    def run():
        folder = f"Documents/{folder_}"
        safe = f"/home/g38/user/{folder}/{name}".replace("'", "'\\''")
        root(f"chattr +i '{safe}'" if how == "immutable" else f"chown -R root:root '{safe}'")
        try:
            ready(folder_, count)
            before, want, order, after = move(folder, count, expect_all=False)
            said = told(f"{folder_}-move")
            w = where(before, after, folder, want)
            done = [n for n in want if w[n] == "trash"]
            stays = f"{folder}/{name}"
            untouched = subtree(after["home"], stays) == subtree(before["home"], stays)
            new_records = len(records(after)) - len(records(before))
            verdict(f"{folder_}: a move with one {how} item leaves it whole and says where it stopped",
                    untouched and bool(said) and new_records == len(done), said=said, moved=len(done), of=len(want),
                    stayed=[n for n in want if w[n] == "back"][:6], records=new_records, order=order[:6],
                    selected_after=p.said_count(p.win()))
            if done:
                back = undo(before)
                nothing_lost(before, back)
                said = told(f"{folder_}-undo")
                bad = diff(before, back, folder)
                verdict(f"{folder_}: one Undo brings the moved ones back identical", not bad, bad=bad[:5], said=said)
        finally:
            if how == "immutable":
                root(f"chattr -i '{safe}' 2>/dev/null || true")
    part(p, folder_, run)


def at_once():
    folder = ready("now", 50)
    for trial, gap in enumerate((0.0, 0.0, 0.03, 0.1, 0.25)):
        if trial:
            p.folder("now", STAYS[trial])
        single = STAYS[trial]
        first = d.disk()
        p.pick(p.win(), single)
        d.key("delete")
        time.sleep(2)
        before = d.disk()
        left = [s for s in STAYS if f"{folder}/{s}" in before["home"]]
        p.pick(p.win(), left[0])
        d.key("ctrl+a")
        time.sleep(1)
        for s in left:
            p.pick(p.win(), s, hold="ctrl")
        count = p.said_count(p.win())
        d.events(d.key_events("delete"), 0)
        time.sleep(gap)
        d.events(d.key_events("ctrl+z"), 0)
        time.sleep(4)
        after = d.disk()
        nothing_lost(first, after)
        w = where(before, after, folder, FIFTY)
        said = told(f"now-{trial}")
        state = "the Undo was ignored, all 50 in Trash" if not moved_all(before, after, folder, FIFTY) else \
                "all 50 back" if not diff(before, after, folder) else "part moved"
        verdict(f"at once {trial} (Ctrl+Z {gap} s after Delete): all or nothing, the earlier move untouched",
                count == 50 and state != "part moved" and f"{folder}/{single}" not in after["home"], state=state, tally=tally(w), said=said)
        if state != "all 50 back":
            back = undo(before)
            nothing_lost(first, back)
            said = told(f"now-{trial}-undo")
            bad = diff(before, back, folder)
            verdict(f"at once {trial}: the next Undo brings the 50 back identical", not bad, bad=bad[:4], said=said, state=tally(where(before, back, folder, FIFTY)))
        again = undo(before)
        print(f"at once {trial}: one more Ctrl+Z; the earlier item {single} is {'back' if f'{folder}/{single}' in again['home'] else 'still in Trash'}", flush=True)
        told(f"now-{trial}-more")


def row_outside():
    folder = ready("row", 5)
    before = d.disk()
    p.pick(p.win(), "d.txt")
    p.pick(p.win(), "e.txt", hold="ctrl")
    menu = invoke(p, "row menu", "y-stay.txt")
    after = settle(p, lambda x: not moved_all(before, x, folder, ["y-stay.txt"]))
    nothing_lost(before, after)
    bad = moved_all(before, after, folder, ["y-stay.txt"])
    verdict("row menu of a row outside the selection moves that row only", not bad, bad=bad[:3], menu=menu,
            selected_after=p.selected(p.win()))
    back = undo(before)
    verdict("row menu outside the selection: Undo", not diff(before, back, folder))


if ONLY == ["now"]:
    try:
        part(p, "now", at_once)
    finally:
        summary()
    sys.exit(0)

try:
    occupied("occ-mid", 5, ODD, "file")
    occupied("occ-first", 5, "a-link", "file")
    occupied("occ-folder", 5, "b-box", "folder")
    occupied("occ-fifty", 50, "n-23.txt", "file")
    gone("gone-payload", ODD, False)
    gone("gone-both", ODD, True)
    gone("gone-first", "e.txt", True)
    locked("lock-mid", 5, ODD, "immutable")
    locked("lock-first", 5, "a-link" if False else "b-box", "immutable")
    locked("lock-folder", 5, "b-box", "another owner's")
    locked("lock-fifty", 50, "n-23.txt", "immutable")
    part(p, "now", at_once)
    part(p, "row", row_outside)
finally:
    summary()
