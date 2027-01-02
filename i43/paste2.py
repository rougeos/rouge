"""Files: Command-V after a place was chosen in the sidebar, against the same after a press in the list and from the menu bar."""
import os
import sys
import time

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
src = open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "paste.py")).read()
exec(compile(src[:src.index("def keys_copy")], "paste.py", "exec"))


def ls_to():
    return ls("Downloads")


def copy_in_documents(name):
    place("Documents")
    row(name)
    d.key("ctrl+c")
    time.sleep(1)


def clear():
    p.sh("rm -rf ~/files/Downloads/* ~/files/Projects/*", check=False)
    time.sleep(3)


def blank_press():
    w = wins(p, FILES)[-1]
    d.click(w["x"] + w["width"] * 0.6, w["y"] + w["height"] - 60)
    time.sleep(1)


def menubar_paste():
    shell(p, lambda n: str(n[2]) == "Edit", "Edit menu")
    p.ui()
    item = next((n for n in p.u["shell"] if n[3] and str(n[2]) == "Paste" and n[1].startswith("menuitem")), None)
    say("Edit menu's Paste:", item and (item[2], item[4]))
    p.shot("menubar-edit")
    if item and "disabled" not in item[4]:
        x, y, w, h = item[3]
        d.click(x + w / 2, y + h / 2)
    else:
        d.key("esc")


p.sh("cd ~/files/Documents && echo holiday > plan.txt && echo list > reading.txt && mkdir -p big && for i in 1 2 3 4 5 6; do head -c 400M /dev/urandom > big/part$i; done", timeout=600)
launch(p, "files", FILES, settle=8)
for k in (1,):
    for tag, then in (("sidebar then keys", None), ("sidebar, press in the list, keys", blank_press), ("sidebar then Edit menu", "menu")):
        clear()
        copy_in_documents("plan")
        place("Downloads")
        if then == "menu":
            menubar_paste()
        else:
            if then:
                then()
            d.key("ctrl+v")
        time.sleep(5)
        short = tag.split()[-1]
        p.shot(f"{short}-{k}")
        verdict(f"T3072 {tag} pastes ({k})", "plan.txt" in ls_to(), downloads=ls_to())
# A taken name and a large folder, pasted the way that a press in the list allows.
clear()
p.sh("echo other > ~/files/Downloads/reading.txt")
copy_in_documents("reading")
place("Downloads")
blank_press()
d.key("ctrl+v")
time.sleep(5)
seen("taken")
keep = ids("keep-")
verdict("T3072 a taken name asks, and nothing is replaced", bool(keep) and digest("Downloads/reading.txt") != digest("Documents/reading.txt"), downloads=ls_to())
if keep:
    d.click(*at(p, FILES, keep[0]))
    time.sleep(5)
    seen("kept-both")
    verdict("T3072 Keep Both keeps both", "reading 2.txt" in ls_to(), downloads=ls_to())
d.key("esc")
time.sleep(8)
for n in (1, 2):
    clear()
    copy_in_documents("big")
    place("Projects")
    blank_press()
    d.key("ctrl+v")
    time.sleep(1.2)
    seen(f"long-{n}")
    stop = ids("stop-")
    say("stop buttons:", [x[:4] for x in stop], "windows:", brief(p))
    if stop:
        d.click(*at(p, FILES, stop[0]))
    time.sleep(8)
    seen(f"stopped-{n}")
    left = p.sh("cd ~/files/Projects && find . -mindepth 1 -printf '%P %s\\n' | head -20; du -sh . ", check=False)
    verdict(f"T3072 a long copy shows progress and stops ({n})", bool(stop) and left.count("part") < 6, left=left)
clear()
copy_in_documents("big")
place("Projects")
blank_press()
d.keys("ctrl+v", "ctrl+q", gap=0.05)
time.sleep(3)
seen("quit-after-paste")
time.sleep(45)
seen("quit-after-paste-later")
say("Projects after Quit:", p.sh("cd ~/files/Projects && find . -mindepth 1 -printf '%P %s\\n' | head -20", check=False))
if not wins(p, FILES):
    launch(p, "files", FILES, settle=8)
seen("files-again")
say("Projects at the end:", p.sh("cd ~/files/Projects && find . -mindepth 1 -printf '%P %s\\n' | head -20", check=False))
summary()
