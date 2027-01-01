"""T2760 on image 39: Open Folder with no window, with one, and for a folder gone by then."""
import os
import sys
import time

sys.path.insert(0, os.path.join(os.getcwd(), "i39") if os.path.isdir("i39") else os.path.dirname(os.path.abspath(__file__)))
from steps import *  # noqa: E402,F401,F403
from start import start  # noqa: E402

d = D  # noqa: F821
p = Steps(start(d).d)
d.sh("printf 'one\\n' > Documents/keep.txt; printf 'other\\n' > Documents/other.txt; printf 'two\\n' > Downloads/got.txt")
running = lambda: d.call("root", "pgrep -u g38 -cf apps/files/dist; true")["out"].strip()
filesw = lambda u: [w for w in u["windows"] if w["app_id"] == APP]


def open_and_see(step, count):
    p.tile()
    d.shot(step + "-card")
    p.press_open_folder()
    try:
        p.until("the window", lambda u: len(filesw(u)) == count and p.row(p.front(u), "got.txt"), 30)
    except TimeoutError:
        pass
    time.sleep(2)
    got = p.wins()
    d.shot(step)
    return got


def none_open(cold):
    def run():
        step = "cold" if cold else "none"
        p.close_all()
        if cold:
            d.sh("systemctl --user stop app-com.rougeos.Files.service; true")
        time.sleep(3)
        was = running()
        got = open_and_see(step, 1)
        verdict(f"Open Folder with no window open ({'Files not running' if cold else 'Files running unseen'}) opens one Downloads window",
                len(got) == 1 and got[0]["title"] == "Downloads" and got[0]["focused"] and p.row(p.win(), "got.txt") is not None,
                processes_before=was, windows=got)
        p.close_all()
    part(p, "none" + str(cold), run)


def one_open():
    p.open_files()
    p.sidebar_to("Documents")
    p.pick(p.win(), "keep.txt")
    before = p.wins()[0]
    got = open_and_see("one", 2)
    first = next((w for w in got if w["id"] == before["id"]), None)
    new = next((w for w in got if w["id"] != before["id"]), None)
    u = p.ui()
    chosen = p.selected(next(w for w in u["wins"] if w["id"] == before["id"]))
    verdict("Open Folder with one window open opens Downloads beside it; the first keeps folder and selection",
            bool(new and first) and new["title"] == "Downloads" and new["focused"] and first["title"] == "Documents" and "keep.txt" in chosen,
            windows=got, first_selected=chosen)
    p.close_all()


def gone(with_window, number):
    def run():
        step = f"gone-{'one' if with_window else 'none'}-{number}"
        p.close_all()
        if with_window:
            p.open_files()
            p.sidebar_to("Documents")
            p.pick(p.win(), "keep.txt")
        before = p.wins()
        p.tile()
        d.sh("mv Downloads Held")
        p.press_open_folder()
        time.sleep(0.7)
        d.shot(step)
        said = p.said()
        if with_window:
            d.key("down")
        time.sleep(4)
        got = p.wins()
        d.shot(step + "-later")
        chosen = p.selected(p.win()) if got and with_window else None
        tile = p.shell_node(TILE) is not None
        verdict(f"Open Folder for a folder gone by then, {'one window' if with_window else 'no window'} open ({number}): no new window, nothing changed",
                [w["title"] for w in got] == [w["title"] for w in before], windows=got, said=said, said_later=p.said(),
                typing_reached=chosen, tile_still_in_dock=tile)
        print(step, "shell words", [n[2] for n in p.u["shell"] if n[2]], flush=True)
        d.key("esc")
        d.sh("test -e Downloads && ls -la Downloads; test -e Downloads || mv Held Downloads")
        time.sleep(4)
        p.close_all()
    part(p, f"gone {with_window} {number}", run)


try:
    none_open(False)
    none_open(True)
    part(p, "one", one_open)
    for n in (1, 2):
        gone(True, n)
        gone(False, n)
finally:
    summary()
