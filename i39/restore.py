"""T2769 on image 39: two windows of two sizes and folders, after Quit, after a service stop and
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


def quit_and_open(how="Ctrl+Q"):
    before = two_windows((-220, -90), (60, 40))
    if how == "Ctrl+Q":
        d.key("ctrl+q")
    else:
        p.menu("Files", "Quit Files")
    p.until("no Files window", lambda u: not [w for w in u["windows"] if w["app_id"] == APP], 30)
    time.sleep(3)
    print("after Quit rows", p.rows(), "process", d.call("root", "pgrep -u g38 -af apps/files | head -3")["out"], flush=True)
    u = p.until("dock", lambda u: p.shell_node(FILES))
    d.click(*p.dock_point(p.shell_node(FILES)))
    p.until("a window", lambda u: [w for w in u["windows"] if w["app_id"] == APP], 40)
    compare(f"quit {how}, then the dock", before, 10)
    new_window_takes_last_used(f"quit {how}")
    p.close_all()


def stopped_and_open():
    before = two_windows((-240, -100), (40, 30))
    d.sh("systemctl --user stop app-com.rougeos.Files.service")
    time.sleep(5)
    print("after stop: windows", p.wins(), "rows", p.rows(), flush=True)
    u = p.until("dock", lambda u: p.shell_node(FILES))
    d.click(*p.dock_point(p.shell_node(FILES)))
    p.until("a window", lambda u: [w for w in u["windows"] if w["app_id"] == APP], 40)
    compare("service stopped, then the dock", before, 10)
    p.close_all()


def sign_out_and_in(number, shrink, grow):
    def run():
        before = two_windows(shrink, grow)
        mark = p.shell_named(lambda n: (n[0] or "").startswith("menu-bar-") and n[3] and n[3][0] < 40 and n[1] not in ("menubar", "window", "group"))
        if not mark:
            p.dump_shell("no system menu")
            d.click(23, 14)
        else:
            p.press_shell(mark)
        p.until("the system menu", lambda u: any(str(m[2]).startswith("Sign Out") for m in p.menu_items(u)), 10)
        d.shot(f"signout-{number}-menu")
        d.click(*next(m for m in p.menu_items(p.u) if str(m[2]).startswith("Sign Out"))[5])
        time.sleep(3)
        d.shot(f"signout-{number}-after-choosing")
        gone = lambda: d.call("root", "pgrep -u g38 -af 'apps/files|compositor' | cut -c1-80; true")["out"].strip()
        print("running before the sign-out is done:", gone(), flush=True)
        end = time.monotonic() + 60
        while gone() and time.monotonic() < end:
            time.sleep(3)
            try:
                u = p.ui()
            except Exception:  # noqa: BLE001  (the desktop is going away)
                continue
            button = next((n for n in u["shell"] or [] if n[1] == "button" and str(n[2]).startswith("Sign Out")), None)
            if button:
                print("the question before a sign-out:", [n[2] for n in u["shell"] if n[2]][-12:], flush=True)
                d.shot(f"signout-{number}-question")
                p.press_shell(button)
        print("signed out; still running:", repr(gone()), flush=True)
        d.shot(f"signout-{number}-out")
        d.call("again", timeout=700)
        time.sleep(8)
        p.until("the desktop", lambda u: p.shell_node(FILES), 90, 2)
        got = compare(f"sign-out {number} and sign-in", before, 75)
        if not got:
            print("no window came back by itself; pressing Files in the dock", flush=True)
            d.click(*p.dock_point(p.shell_node(FILES)))
            time.sleep(8)
            compare(f"sign-out {number}, then the dock", before, 10)
        new_window_takes_last_used(f"sign-out {number}")
        p.close_all()
    part(p, f"sign-out {number}", run)


MODE = os.environ.get("I39_RESTORE", "all")
try:
    part(p, "quit", quit_and_open)
    part(p, "quit menu", lambda: quit_and_open("from the Files menu"))
    if MODE == "all":
        sign_out_and_in(1, (-200, -80), (80, 50))
        sign_out_and_in(2, (-260, -110), (20, 20))
    part(p, "quit again", quit_and_open)
    part(p, "stop", stopped_and_open)
finally:
    summary()
