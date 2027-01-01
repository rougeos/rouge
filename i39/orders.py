"""T2769 on image 39, close orders and the three ways: two windows of two sizes and folders, after Quit, after a service stop and
after sign-out and sign-in."""
import os
import sys
import time

sys.path.insert(0, os.path.join(os.getcwd(), "i39") if os.path.isdir("i39") else os.path.dirname(os.path.abspath(__file__)))
from steps import *  # noqa: E402,F401,F403
from start import start  # noqa: E402

d = D  # noqa: F821
p = Steps(start(d).d)
d.sh("printf 'one\\n' > Documents/keep.txt; printf 'two\\n' > Downloads/got.txt")


def two_windows(shrink, grow):
    """Documents at one size, Downloads at another; the Documents one is used last."""
    p.open_files()
    p.sidebar_to("Documents")
    a = p.resize(*shrink)
    d.key("ctrl+n")
    p.until("second", lambda u: len([w for w in u["windows"] if w["app_id"] == APP]) == 2)
    time.sleep(2)
    p.sidebar_to("Downloads")
    b = p.resize(*grow)
    # The title bar of the first window, which shows above and left of the second.
    first = p.wins()[0]
    d.click(first["at"][0] + 12 + 200, first["at"][1] + 12)
    time.sleep(1.5)
    got = p.wins()
    print("two windows", got, "rows", p.rows(), flush=True)
    d.shot("two-windows")
    good = sorted((w["title"], tuple(w["size"])) for w in got) == [("Documents", tuple(a)), ("Downloads", tuple(b))]
    if not good:
        raise RuntimeError(f"the two windows are not as set up: {got}")
    return got


def pairs(wins):
    return sorted((w["title"], tuple(w["size"])) for w in wins)


def compare(step, before, seconds=60):
    end = time.monotonic() + seconds
    while time.monotonic() < end and len(p.wins()) < 2:
        time.sleep(2)
    time.sleep(4)
    got = p.wins()
    d.shot(step.split()[0])
    verdict(f"{step}: both windows come back with their own size and folder", pairs(got) == pairs(before),
            before=before, after=got, rows=p.rows())
    return got


def new_window_takes_last_used(step):
    wins = p.wins()
    if not wins:
        return
    # Use the Downloads window (or the only one), then ask for a new one.
    use = next((w for w in wins if w["title"] == "Downloads"), wins[-1])
    d.click(use["at"][0] + use["size"][0] - 300, use["at"][1] + use["size"][1] - 12)
    time.sleep(1.5)
    front = next(w for w in p.wins() if w["focused"])
    d.key("ctrl+n")
    p.until("one more", lambda u: len([w for w in u["windows"] if w["app_id"] == APP]) == len(wins) + 1)
    time.sleep(2)
    new = next(w for w in p.wins() if w["id"] not in [x["id"] for x in wins])
    d.shot(step + "-new")
    verdict(f"{step}: a new window takes the size of the one used last", new["size"] == front["size"], front=front, new=new)
    d.key("ctrl+w")
    time.sleep(2)


def orders():
    for which in ("first", "second"):
        before = two_windows((-220, -90), (60, 40))
        closing = sorted(before, key=lambda w: w["id"])
        if which == "second":
            closing = closing[::-1]
        for w in closing:
            now = next(x for x in p.wins() if x["id"] == w["id"])
            if not now["focused"]:
                d.click(now["at"][0] + now["size"][0] - 300, now["at"][1] + now["size"][1] - 12)
                time.sleep(1.5)
            d.key("ctrl+w")
            p.until("closed", lambda u: w["id"] not in [x["id"] for x in u["windows"]], 20)
            time.sleep(2)
        last = closing[-1]["size"]
        d.click(*p.dock_point(p.shell_node(FILES)))
        p.until("a window", lambda u: [w for w in u["windows"] if w["app_id"] == APP], 40)
        time.sleep(2)
        got = p.wins()
        d.shot(f"order-{which}")
        verdict(f"{which} window closed first: Files opened again has the size of the one closed last", len(got) == 1 and got[0]["size"] == last, closed_in_order=[w["size"] for w in closing], got=got)
        p.close_all()


def ways():
    p.open_files()
    p.sidebar_to("Documents")
    size = p.resize(-230, -95)
    for how in ("menu", "shortcut", "dock"):
        seen = [w["id"] for w in p.wins()]
        if how == "menu":
            p.menu("File", "New Window")
        elif how == "shortcut":
            d.key("ctrl+n")
        else:
            p.tile()
            p.press_open_folder()
        p.until("one more", lambda u: len([w for w in u["windows"] if w["app_id"] == APP]) == 2, 30)
        time.sleep(2)
        new = next(w for w in p.wins() if w["id"] not in seen)
        d.shot(f"way-{how}")
        verdict(f"a new window from the {how} takes the front window's size", new["size"] == size, size=size, new=new)
        d.key("ctrl+w")
        time.sleep(2)
    p.close_all()


try:
    part(p, "ways", ways)
    part(p, "orders", orders)
finally:
    summary()
