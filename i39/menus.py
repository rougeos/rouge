"""T2981 on image 39, Files' part: is it in a sandbox, its menus in the bar, commands from them."""
import os
import sys
import time

sys.path.insert(0, os.path.join(os.getcwd(), "i39") if os.path.isdir("i39") else os.path.dirname(os.path.abspath(__file__)))
from steps import *  # noqa: E402,F401,F403
from start import start  # noqa: E402

d = D  # noqa: F821
p = Steps(start(d).d)
d.sh("printf 'one\\n' > Documents/keep.txt")
filesw = lambda u: [w for w in u["windows"] if w["app_id"] == APP]
titles = lambda: [n[2] for n in p.ui()["shell"] if (n[0] or "").startswith("menu-bar-app-menu-")]


def listed(title):
    items, _ = p.menu(title, "", press=False)
    return items


def menus():
    p.open_files()
    p.sidebar_to("Documents")
    print("sandbox:", d.call("root", "for x in $(pgrep -u g38 -f apps/files); do ls /proc/$x/root/.flatpak-info 2>&1; head -c 200 /proc/$x/cgroup; echo; done | head -8")["out"], flush=True)
    bar = titles()
    d.shot("bar-files")
    p.dump_shell("bar")
    verdict("Files' menus are in the bar while it is in front", len(bar) >= 2, titles=bar)
    for t in bar:
        print("menu", t, listed(t), flush=True)
    if "File" in bar:
        p.menu("File", "New Window")
        p.until("two", lambda u: len(filesw(u)) == 2, 20)
        verdict("File, New Window from the bar opens a window", True, windows=p.wins())
        time.sleep(1)
        p.menu("File", "Close Window")
        p.until("one", lambda u: len(filesw(u)) == 1, 20)
        verdict("File, Close Window from the bar closes it", True, windows=p.wins())
        time.sleep(1)
        w = p.wins()[0]
        if not w["focused"]:
            d.click(w["at"][0] + 300, w["at"][1] + 12)
            time.sleep(1)
        before = d.disk()
        p.menu("File", "New Folder")
        time.sleep(1.5)
        d.shot("new-folder-asked")
        d.type("frombar")
        d.key("ret")
        time.sleep(3)
        after = d.disk()
        new = sorted(set(after["home"]) - set(before["home"]))
        d.shot("new-folder-made")
        verdict("File, New Folder from the bar makes the folder", new == ["Documents/frombar"], new=new)
        d.key("esc")
        time.sleep(1)
        p.pick(p.win(), "keep.txt")
        before = d.disk()
        p.menu("File", "Move to Trash")
        time.sleep(3)
        moved = d.disk()
        p.menu("Edit", "Undo")
        time.sleep(3)
        back = d.disk()
        verdict("File, Move to Trash and Edit, Undo from the bar move a file and bring it back",
                "Documents/keep.txt" not in moved["home"] and back["home"].get("Documents/keep.txt") == before["home"]["Documents/keep.txt"])


def another_in_front():
    bar = titles()
    p.tile()
    d.key("esc")
    n = p.shell_named(lambda n: n[0] == "dock-com.rougeos.Settings")
    if not n:
        p.dump_shell("dock")
        raise RuntimeError("no Settings in the dock")
    d.click(*p.dock_point(n))
    p.until("Settings", lambda u: any(w["app_id"] == "com.rougeos.Settings" and w["focused"] for w in u["windows"]), 40)
    time.sleep(3)
    other = titles()
    d.shot("bar-settings")
    d.click(*p.dock_point(p.shell_named(lambda n: n[0] == FILES)))
    p.until("Files in front", lambda u: any(w["app_id"] == APP and w["focused"] for w in u["windows"]), 20)
    time.sleep(2)
    again = titles()
    d.shot("bar-files-again")
    verdict("another app in front has its own bar; Files' menus return with Files", again == bar, files=bar, settings=other, back=again)


def launcher():
    print("in front at the launcher:", [w["app_id"] for w in p.ui()["windows"] if w["focused"]], titles(), flush=True)
    d.key("meta_l+spc")
    time.sleep(1.5)
    d.type("new folder")
    time.sleep(3)
    d.shot("launcher-new-folder")
    words = [n[2] for n in p.ui()["shell"] if n[2] and "Folder" in str(n[2])]
    print("launcher words:", words, [u for u in p.u["windows"]], flush=True)
    d.key("esc")
    time.sleep(1)


try:
    part(p, "menus", menus)
    part(p, "front", another_in_front)
    part(p, "launcher", launcher)
finally:
    summary()
