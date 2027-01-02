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


SOCKET = "$XDG_RUNTIME_DIR/rouge-apps/apps"
ID = ["com.expidusos.calculator"]


def service(tag):
    """What the store's service says about the app now: its offer (Look asks the source), the app (Read) and the jobs (Watch)."""
    if not ID:
        ID.append(p.sh("flatpak remote-ls flathub --app --columns=application,name 2>/dev/null | grep -i -E 'expidus.*calc|calc.*expidus' | head -1 | cut -f1", check=False, timeout=200).strip())
        say("the app's id:", ID[0])
    call = f"timeout 40 varlinkctl call {SOCKET} com.rougeos.Apps."
    args = '{"id":"' + ID[0] + '","source":"flathub"}'
    say(tag, "Look:", p.sh(f"{call}Look '{args}' 2>&1 | cut -c1-500; true", check=False, timeout=90).strip()[:500])
    say(tag, "Read:", p.sh(call + "Read '{\"id\":\"" + ID[0] + "\"}' 2>&1 | cut -c1-600; true", check=False, timeout=90).strip()[:600])
    say(tag, "List:", p.sh(f"{call}List '{{}}' 2>&1 | grep -E -i 'image_apps|calculator' | head -8; true", check=False, timeout=90).strip()[:400])
    say(tag, "jobs:", p.sh(f"timeout 5 varlinkctl call --more {SOCKET} com.rougeos.Apps.Watch '{{}}' 2>/dev/null | head -c 900; true", check=False, timeout=60).strip()[:900])


def press_word(word):
    p.ui()
    n = next((n for n in nodes(p, STORE) if n[3] and n[1] == "button" and str(n[2]).startswith(word)), None)
    if n:
        d.click(*at(p, STORE, n))
    return bool(n)


def offers(words):
    return any(w.startswith(("Install", "Try", "Remove")) for w in words)


def again(tag):
    press_word("Back")
    time.sleep(3)
    tap(p, STORE, lambda n: str(n[2]) == NAME and n[3][0] > 190 and n[3][1] > 60, "row again", 60)
    time.sleep(10)
    words, _ = state(tag, shot=True)
    return offers(words)


def watched(tag):
    got = False
    for i in range(6):
        time.sleep(10)
        words, _ = state(f"{tag}-{(i + 1) * 10:02d}s", shot=i in (0, 5))
        got = offers(words)
    return got


def round_(k):
    if not button("Install"):
        say("no Install before the round; pressed Reload:", press_word("Reload"))
        time.sleep(30)
    state(f"r{k}-online-before", shot=True)
    service(f"r{k}-online-before")
    root("nmcli networking off")
    time.sleep(4)
    since = now_()
    service(f"r{k}-offline-before-press")
    say("pressed Install:", press_word("Install"))
    for i in range(3):
        time.sleep(10)
        words, _ = state(f"r{k}-off-{(i + 1) * 10:02d}s", shot=i == 2)
    service(f"r{k}-offline-after-press")
    verdict(f"T3094 round {k}: offline, after the failed install the page offers a next step", offers(words), buttons=words[:20])
    root("nmcli networking on")
    for i in range(8):
        time.sleep(15)
        words, _ = state(f"r{k}-on-{(i + 1) * 15:03d}s", shot=i == 7)
    service(f"r{k}-online-2-minutes")
    verdict(f"T3094 round {k}: with the network back, the page offers a next step by itself", offers(words), buttons=words[:20])
    left = again(f"r{k}-left-and-back")
    say("after leaving the page and coming back:", left)
    service(f"r{k}-left-and-back")
    d.key("ctrl+q")
    time.sleep(6)
    say("Software windows after Quit:", len(wins(p, STORE)))
    open_page()
    say("after quitting Software:", watched(f"r{k}-after-quit"))
    service(f"r{k}-after-quit")
    say("apps service:\n" + journal(since, 30))
    say("pressed Reload:", press_word("Reload"))
    time.sleep(30)
    words, _ = state(f"r{k}-reloaded", shot=True)
    service(f"r{k}-after-reload")
    verdict(f"T3094 round {k}: Reload brings the next step", offers(words), buttons=words[:20])


open_page()
for k in (1, 2):
    part(p, f"round {k}", lambda: round_(k))
summary()
