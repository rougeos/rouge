"""Files: Command-V after a place was chosen in the sidebar, against the same after a press in the list and from the menu bar."""
import os
import sys
import time

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
src = open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "paste.py")).read()
exec(compile(src[:src.index("def keys_copy")], "paste.py", "exec"))



def copy_big():
    place("Documents")
    row("big")
    d.key("ctrl+c")
    time.sleep(1)


def blank_press():
    w = wins(p, FILES)[-1]
    d.click(w["x"] + w["width"] * 0.6, w["y"] + w["height"] - 60)
    time.sleep(1)


def clear():
    p.sh("rm -rf ~/files/Projects/*", check=False, timeout=600)
    time.sleep(3)


def count():
    return p.sh("find ~/files/Projects -type f | wc -l", check=False, timeout=300).strip()


TOTAL = 120000
p.sh("mkdir -p ~/files/Documents/big && cd ~/files/Documents/big && python3 -c \"import os\nfor i in range(120000):\n d=str(i//1000)\n os.makedirs(d,exist_ok=True)\n open(d+'/f%d'%i,'w').write('x'*100)\"", timeout=900)
launch(p, "files", FILES, settle=8)
for n in (1, 2):
    clear()
    copy_big()
    place("Projects")
    blank_press()
    d.key("ctrl+v")
    time.sleep(2.5)
    seen(f"long-{n}")
    stop = ids("stop-")
    say("stop buttons:", [x[:4] for x in stop], "windows:", brief(p), "files so far:", count())
    if stop:
        d.click(*at(p, FILES, stop[0]))
    time.sleep(10)
    seen(f"stopped-{n}")
    first = count()
    time.sleep(15)
    left = count()
    say("files after Stop:", first, "15 s later:", left)
    verdict(f"T3072 a long copy shows progress and stops ({n})", bool(stop) and first == left and int(left) < TOTAL, left=left)
    p.ui()
    for x in [x for x in nodes(p, FILES) if str(x[2]).startswith("Dismiss") and x[3]][:1]:
        d.click(*at(p, FILES, x))
        time.sleep(2)
    say("after Dismiss, windows:", brief(p))
for n in (1, 2):
    clear()
    copy_big()
    place("Projects")
    blank_press()
    d.keys("ctrl+v", "ctrl+q", gap=0.05)
    time.sleep(2)
    seen(f"quit-{n}")
    say(f"quit {n}: windows:", brief(p), "files so far:", count())
    counts = []
    for i in range(6):
        time.sleep(20)
        counts.append(count())
    seen(f"quit-{n}-later")
    say(f"quit {n}: windows:", brief(p), "files every 20 s:", counts)
    verdict(f"T3072 Quit right after Paste: the copy is finished or a window still tells of it ({n})", counts[-1] == str(TOTAL) or bool(wins(p, FILES)), counts=counts)
    if not wins(p, FILES):
        launch(p, "files", FILES, settle=8)
summary()
