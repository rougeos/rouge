"""Delete at once in a folder just opened; window sizes (T2769); the dock's Open Folder (T2760)."""
import os
import sys
import time

sys.path.insert(0, os.path.join(os.getcwd(), "i37") if os.path.isdir("i37") else os.path.dirname(os.path.abspath(__file__)))
from common import *  # noqa: E402,F401,F403
from start import start  # noqa: E402

d = D  # noqa: F821
p = start(d)
d.sh("cd Documents && for b in natural quick instant; do mkdir trials-$b; for i in 0 1 2 3 4 5 6 7 8 9; do mkdir trials-$b/t$i; "
     "printf 'trial %s %s\\n' $b $i > trials-$b/t$i/item.txt; done; done")
d.sh("printf 'one\\n' > Documents/keep.txt; printf 'two\\n' > Downloads/got.txt")
FIRST = d.disk()
WHICH = os.environ.get("I37_WHICH", "once command dock sizes")


def at_once():
    tally = {}
    for batch in ("natural", "quick", "instant"):
        root = f"trials-{batch}"
        p.open_files()
        p.sidebar("Documents")
        p.pick(p.front(p.ui()), root, count=2)
        p.until(root, lambda u: p.row(p.front(u), "t9"))
        time.sleep(3)
        for i in range(10):
            name = f"t{i}"
            before = d.disk()
            w = p.front(p.ui())
            if not p.row(w, name):
                print(f"{batch} {i}: {name} is not listed", flush=True)
                continue
            at = p.centre(w, p.row(w, name), 60)
            d.events([d.pointer(*at)], 0)
            time.sleep(0.6)
            b = lambda down: [{"type": "btn", "data": {"down": down, "button": "left"}}]
            double = [b(True), b(False), b(True), b(False)]
            if batch == "instant":
                d.events(double + d.key_events("down") + d.key_events("delete"), 0)
            elif batch == "quick":
                d.events(double, 0.04)
                time.sleep(0.12)
                d.keys("down", "delete", gap=0.03)
            else:
                d.events(double, 0.06)
                time.sleep(0.45)
                d.key("down")
                time.sleep(0.25)
                d.key("delete")
            time.sleep(2.5)
            w = p.front(p.ui())
            said = p.dialog(w)
            disk = d.disk()
            everything(disk, FIRST)
            gone = sorted(k for k in before["home"] if k not in disk["home"])
            here = w["row"]["path"]
            want = f"Documents/{root}/{name}/item.txt"
            result = ("refused" if said and any("has changed" in (s or "") for s in said) else "dialog" if said
                      else "nothing" if not gone else "moved the item in the folder" if gone == [want] else "moved something else")
            tally[f"{batch}: {result}"] = tally.get(f"{batch}: {result}", 0) + 1
            print(f"trial {batch} {i}: {result}; gone {gone}; window at {here!r}, dialog {said}", flush=True)
            if result != "moved the item in the folder":
                d.shot(f"trial-{batch}-{i}")
            if said:
                d.key("ret")
                time.sleep(1)
            if result == "moved something else":
                d.key("ctrl+z")
                time.sleep(2)
            if p.front(p.ui())["row"]["path"] != f"Documents/{root}":
                d.key("ctrl+up")
            p.until("back", lambda u: p.front(u)["row"]["path"] == f"Documents/{root}" and p.row(p.front(u), "t9"))
            time.sleep(1)
    verdict("at once: Delete pressed as a folder first appears is never refused",
            not any("refused" in k or "dialog" in k for k in tally), tally=tally)


def command_keyboard():
    p.open_files()
    p.sidebar("Documents")
    d.sh('echo \'{"shortcutKey":"command"}\' > ~/config/desktop/keyboard.json')
    time.sleep(5)
    for chord in ("backspace", "ctrl+backspace"):
        before = d.disk()
        p.pick(p.front(p.ui()), "keep.txt")
        d.key(chord)
        time.sleep(2)
        after = d.disk()
        everything(after, FIRST)
        verdict(f"Command keyboard: {chord} does nothing", after == before, trash=sorted(after["trash"])[-4:],
                home_left=entry(after, "Documents/keep.txt") is not None)
        if after != before:
            d.key("meta_l+z")
            time.sleep(2)
    before = d.disk()
    p.pick(p.front(p.ui()), "keep.txt")
    d.key("meta_l+backspace")
    time.sleep(2)
    after = d.disk()
    everything(after, FIRST)
    good, facts = moved_to_trash(before, after, "Documents/keep.txt", "keep.txt")
    d.shot("command-moved")
    verdict("Command keyboard: Command+Backspace moves the file", good, **facts)
    d.key("meta_l+z")
    time.sleep(2)
    after = d.disk()
    verdict("Command keyboard: Command+Z puts it back", restored(before, after, "Documents/keep.txt"), entry=entry(after, "Documents/keep.txt"))
    p.pick(p.front(p.ui()), "keep.txt", button="right")
    time.sleep(1)
    d.shot("command-row-menu")
    d.key("esc")
    d.sh('echo \'{"shortcutKey":"control"}\' > ~/config/desktop/keyboard.json')
    time.sleep(4)
    p.close_all()


def sizes_of(u):
    return [{"id": w["id"], "size": [w["width"], w["height"]], "at": [w["x"], w["y"]], "focused": w["focused"], "path": w["row"]["path"]} for w in u["wins"]]


def resize(dw, dh):
    """Drags the front window's lower right corner, as a person would."""
    w = p.front(p.ui())
    x, y = w["x"] + w["width"] - 1, w["y"] + w["height"] - 1
    b = lambda down: [{"type": "btn", "data": {"down": down, "button": "left"}}]
    d.events([d.pointer(x, y)], 0.4)
    d.events([b(True)], 0.3)
    for i in range(1, 9):
        d.events([d.pointer(x + dw * i / 8, y + dh * i / 8)], 0.06)
    d.events([b(False)], 0.5)
    time.sleep(2)
    now = p.front(p.ui())
    print("resized", [w["width"], w["height"]], "->", [now["width"], now["height"]], "at", [now["x"], now["y"]])
    return [now["width"], now["height"]]


def open_downloads(step):
    p.until("tile", lambda u: p.shell_node(TILE))
    d.click(*p.dock_point(p.shell_node(TILE)))
    u = p.until("card", lambda u: p.shell_node(TILE + "-card-files"), 15)
    time.sleep(0.8)
    u = p.ui()
    d.shot(step + "-card")
    n = p.shell_node(TILE + "-card-files")
    x, y, w, h = n[3]
    top = u["usable"][1] + u["usable"][3] - 28
    d.click(x + w / 2, top + y + h / 2)


def raise_other():
    u = p.ui()
    b = p.back(u)
    f = p.front(u)
    for x, y in ((b["x"] + 8, b["y"] + b["height"] - 40), (b["x"] + b["width"] - 8, b["y"] + b["height"] - 40),
                 (b["x"] + 300, b["y"] + 10), (b["x"] + b["width"] - 300, b["y"] + b["height"] - 8)):
        if not (f["x"] <= x <= f["x"] + f["width"] and f["y"] <= y <= f["y"] + f["height"]):
            d.click(x, y)
            time.sleep(1)
            if p.front(p.ui())["id"] == b["id"]:
                return
    p.dump("raise")
    raise RuntimeError("could not bring the other window forward")


def window_sizes():
    u = p.open_files()
    print("first", sizes_of(u))
    default = [u["wins"][0]["width"], u["wins"][0]["height"]]
    for number, how in enumerate(("menu", "shortcut", "dock")):
        p.open_files()
        small = resize(-200 - 20 * number, -90 - 10 * number)
        if how == "menu":
            p.menu("File", "New Window")
        elif how == "shortcut":
            d.key("ctrl+n")
        else:
            open_downloads(f"size-{how}")
        u = p.until("second", lambda u: len(u["wins"]) == 2, 30)
        time.sleep(1.5)
        u = p.ui()
        a, b = u["wins"]
        d.shot(f"size-{how}-1")
        good = [b["width"], b["height"]] == small and [a["width"], a["height"]] == small and [a["x"], a["y"]] != [b["x"], b["y"]]
        verdict(f"T2769 {how}: the new window takes the front window's size at its own place", good, front_size=small, windows=sizes_of(u))
        other = resize(100, 40)
        first_id, second_id = a["id"], b["id"]
        raise_other()
        u = p.ui()
        sizes = {w["id"]: [w["width"], w["height"]] for w in u["wins"]}
        verdict(f"T2769 {how}: each window keeps its own size", sizes == {first_id: small, second_id: other}, sizes=sizes)
        p.menu("File", "New Window") if how == "menu" else d.key("ctrl+n")
        u = p.until("third", lambda u: len(u["wins"]) == 3, 20)
        time.sleep(1.5)
        third = p.ui()["wins"][2]
        verdict(f"T2769 {how}: with the other window in front, a new one takes that size", [third["width"], third["height"]] == small,
                third=[third["width"], third["height"]], front=small, other=other)
        d.key("ctrl+w")
        p.until("two", lambda u: len(u["wins"]) == 2)
        time.sleep(1)
        if not any(w["focused"] and w["id"] == first_id for w in p.ui()["wins"]):
            raise_other()
        order = "first window first" if number % 2 == 0 else "second window first"
        if number % 2:
            raise_other()
        closing = p.front(p.ui())
        d.key("ctrl+w")
        p.until("one", lambda u: len(u["wins"]) == 1)
        time.sleep(1.5)
        last = p.ui()["wins"][0]
        if not last["focused"]:
            d.click(last["x"] + 300, last["y"] + 10)
            time.sleep(1)
        last = p.front(p.ui())
        want = [last["width"], last["height"]]
        d.key("ctrl+w")
        p.until("none", lambda u: not u["wins"])
        time.sleep(2)
        u = p.open_files()
        time.sleep(1.5)
        u = p.ui()
        got = [u["wins"][0]["width"], u["wins"][0]["height"]]
        d.shot(f"size-{how}-back")
        verdict(f"T2769 {how}, closing the {order}: the size that comes back is the last closed window's",
                got == want, closed_first=[closing["width"], closing["height"]], closed_last=want, came_back=got, default=default)
    # And the order the other way round for the same pair.
    p.open_files()
    small = resize(-160, -80)
    d.key("ctrl+n")
    p.until("second", lambda u: len(u["wins"]) == 2)
    big = resize(120, 60)
    d.key("ctrl+w")
    p.until("one", lambda u: len(u["wins"]) == 1)
    time.sleep(1.5)
    w = p.ui()["wins"][0]
    d.click(w["x"] + 300, w["y"] + 10)
    time.sleep(1)
    d.key("ctrl+w")
    p.until("none", lambda u: not u["wins"])
    time.sleep(2)
    p.open_files()
    time.sleep(1.5)
    w = p.ui()["wins"][0]
    verdict("T2769 the larger closed first, the smaller last: the smaller comes back", [w["width"], w["height"]] == small,
            came_back=[w["width"], w["height"]], small=small, big=big)
    p.close_all()


def dock_folder():
    p.open_files()
    p.sidebar("Documents")
    p.pick(p.front(p.ui()), "keep.txt")
    u = p.ui()
    home = p.front(u)
    before = (home["id"], home["row"], p.selected(home))
    open_downloads("dock")
    u = p.until("two", lambda u: len(u["wins"]) == 2 and p.row(p.front(u), "got.txt"), 30)
    time.sleep(1)
    u = p.ui()
    a = next(w for w in u["wins"] if w["id"] == before[0])
    new = next(w for w in u["wins"] if w["id"] != before[0])
    d.shot("dock-pair")
    verdict("T2760 Open Folder opens Downloads in a new focused window; the first keeps folder and selection",
            new["focused"] and new["row"]["path"] == "Downloads" and a["row"] == before[1] and p.selected(a) == before[2],
            before=before[2], first=(a["row"]["path"], p.selected(a)), new=new["row"]["path"], windows=sizes_of(u))
    d.key("ctrl+w")
    u = p.until("one", lambda u: len(u["wins"]) == 1)
    time.sleep(1)
    if not u["wins"][0]["focused"]:
        d.click(u["wins"][0]["x"] + 300, u["wins"][0]["y"] + 500)
    time.sleep(1)
    d.sh("mv Downloads Held && mkdir -m 000 Downloads")
    time.sleep(3)
    for attempt, switch in (("at once", False), ("after switching to another window", True)):
        u = p.ui()
        if switch:
            d.key("ctrl+n")
            u = p.until("two", lambda u: len(u["wins"]) == 2)
            time.sleep(2)
        u = p.ui()
        target = p.front(u)
        if not switch:
            p.sidebar("Documents")
            p.pick(p.front(p.ui()), "keep.txt")
        p.pick(p.front(p.ui()), "trials-natural")
        u = p.ui()
        count = len(u["wins"])
        other = next((w for w in u["wins"] if w["id"] != target["id"]), None)
        want = other["id"] if switch else target["id"]
        open_downloads("refused")
        if switch:
            # The other window's title bar, which shows above the front one.
            time.sleep(0.2)
            d.click(other["x"] + 300, other["y"] + 10)
            time.sleep(0.3)
        seen = []
        start_at = time.monotonic()
        for i in range(10):
            u = p.ui()
            seen.append((round(time.monotonic() - start_at, 1), [w["id"] for w in u["wins"] if w["focused"]]))
            if i == 0:
                d.shot(f"refused-{'switch' if switch else 'once'}")
                # Typing at once: the arrow moves the selection of the window that has the keyboard.
                was = {w["id"]: p.selected(w) for w in u["wins"]}
                d.key("down" if switch else "up")
                time.sleep(0.4)
                u = p.ui()
                now = {w["id"]: p.selected(w) for w in u["wins"]}
            time.sleep(0.4)
        notes = [n[2] for n in p.u["shell"] if n[2] and "cannot be read" in n[2]]
        changed = [i for i in now if now[i] != was.get(i)]
        d.shot(f"refused-{'switch' if switch else 'once'}-later")
        verdict(f"T2760 unreadable folder, {attempt}: no new window and typing reaches the window the person is in",
                len(p.u["wins"]) == count and changed == [want] and seen[-1][1] == [want], focus=seen, was=was, after_arrow=now, notes=notes,
                opened_from=target["id"], expected=want,
                refusals=p.d.call("root", "journalctl -b -o cat --no-pager | grep -a -c 'a folder did not open' || true")["out"].strip())
        d.key("esc")
        time.sleep(3)
    d.sh("rmdir Downloads && mv Held Downloads")
    p.close_all()


try:
    parts = {"once": ("at once", at_once), "command": ("command keyboard", command_keyboard),
             "dock": ("T2760 dock", dock_folder), "sizes": ("T2769 sizes", window_sizes)}
    for key in WHICH.split():
        part(p, *parts[key])
    everything(d.disk(), FIRST)
    verdict("end: no file lost or changed", True)
finally:
    summary()
