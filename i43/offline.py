"""Software (T3094): Install with the network off, and what the page offers then and after the network is back."""
import os
import sys
import time

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from h import *  # noqa: E402,F401,F403

d = D  # noqa: F821
p = boot(d)
NAME, TERM_, ID = "Calculator", "calculator", None
CALL = "varlinkctl call $XDG_RUNTIME_DIR/rouge-apps/apps com.rougeos.Apps.UpdateAll '{}'"


def root(cmd):
    return d.call("root", cmd)["out"].strip()


def now_():
    return root("date +%s")


def journal(since, n=120):
    return root(f"journalctl -o short-precise --since=@{since} --no-pager | grep -E 'rouge-apps' | grep -v probe.py | cut -c1-300 | tail -{n}")


def button(word):
    p.ui()
    return next((n for n in nodes(p, STORE) if n[3] and n[1] == "button" and str(n[2]).startswith(word)), None)


def say_page(tag):
    p.ui()
    p.shot(tag)
    say(tag, "page:", texts(p, STORE)[-30:])


def open_page():
    launch(p, "software", STORE, settle=8)
    p.until("catalog", lambda u: len(p.texts("Store")) > 30, 240)
    tap(p, STORE, bytext("Discover"), "discover")
    n = find(p, STORE, lambda n: (n[0] or "").endswith("-search") or n[1] in ("searchbox", "textbox", "textinput"))
    d.click(*at(p, STORE, n))
    time.sleep(1)
    p.type(TERM_)
    time.sleep(8)
    tap(p, STORE, lambda n: str(n[2]) == NAME and n[3][0] > 190 and n[3][1] > 60, "row", 60)
    time.sleep(6)
    say_page("page")


def wait_for(word, seconds=600):
    end = time.monotonic() + seconds
    while time.monotonic() < end:
        n = button(word)
        if n:
            return n
        time.sleep(3)
    return None


def open_page():
    launch(p, "software", STORE, settle=8)
    p.until("catalog", lambda u: len(p.texts("Store")) > 30, 240)
    tap(p, STORE, bytext("Discover"), "discover")
    n = find(p, STORE, lambda n: (n[0] or "").endswith("-search") or n[1] in ("searchbox", "textbox", "textinput"))
    d.click(*at(p, STORE, n))
    time.sleep(1)
    p.type(TERM_)
    time.sleep(8)
    tap(p, STORE, lambda n: str(n[2]) == NAME and n[3][0] > 190 and n[3][1] > 60, "row", 60)
    time.sleep(6)
    say_page("page")



def state(tag, shot=False):
    p.ui()
    words = [str(n[2]) for n in nodes(p, STORE) if n[3] and n[1] == "button" and n[2]]
    page = [str(t) for t in p.texts("Store")]
    line = [t for t in page if any(k in t for k in ("offline", "Installed", "nstall", "ownload", "ailed", "ouldn", "removed", "Waiting", "Prepar"))]
    have = "Calculator" in p.sh("flatpak list --app --columns=name", check=False)
    say(tag, "buttons:", [w for w in words if w.startswith(("Install", "Try", "Remove", "Cancel", "Reload"))], "lines:", line[:6], "installed:", have)
    if shot:
        p.shot(tag)
    return words, have


def press_word(word):
    p.ui()
    n = next((n for n in nodes(p, STORE) if n[3] and n[1] == "button" and str(n[2]).startswith(word)), None)
    if n:
        d.click(*at(p, STORE, n))
    return bool(n)


def round_(k):
    root("nmcli networking off")
    time.sleep(4)
    since = now_()
    say("pressed Install:", press_word("Install"))
    for i in range(6):
        time.sleep(5)
        state(f"r{k}-off-{(i + 1) * 5:03d}s", shot=i in (1, 5))
    root("nmcli networking on")
    for i in range(12):
        time.sleep(15)
        words, have = state(f"r{k}-on-{(i + 1) * 15:03d}s", shot=i in (1, 11))
    say("apps service:\n" + journal(since, 40))
    say("pressed Reload:", press_word("Reload"))
    time.sleep(20)
    state(f"r{k}-reloaded", shot=True)
    press_word("Back")
    time.sleep(3)
    tap(p, STORE, lambda n: str(n[2]) == NAME and n[3][0] > 190 and n[3][1] > 60, "row again", 60)
    time.sleep(10)
    words, have = state(f"r{k}-opened-again", shot=True)
    offered = any(w.startswith(("Install", "Try", "Remove")) for w in words)
    verdict(f"T3094 round {k}: after a failed install and the network back, the page offers the next step", offered, buttons=words[:20])
    if have and press_word("Remove"):
        time.sleep(4)
        p.ui()
        sure = [x for x in nodes(p, STORE) if x[3] and x[1] == "button" and str(x[2]) in ("Remove", "Remove App")]
        if sure:
            d.click(*at(p, STORE, sure[-1]))
        time.sleep(25)
        state(f"r{k}-removed", shot=True)


open_page()
for k in (1, 2):
    part(p, f"round {k}", lambda: round_(k))
summary()
