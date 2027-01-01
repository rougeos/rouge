"""Image 42, Software: what a person sees of an install that the service refuses (T3094)."""
import json
import os
import sys
import time

H = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, H)
from common import *  # noqa: E402,F401,F403

OFF = os.environ.get("I41_OFF") == "1" or globals().get("OFFLINE", False)
d = D  # noqa: F821
STORE = "com.rougeos.Store"


def link(up):
    d.qmp([{"execute": "set_link", "arguments": {"name": "n0", "up": up}}])
    say("network", "on" if up else "OFF", "at", time.strftime("%H:%M:%S"))


if OFF:
    link(False)
p = start(d)
p.sh(f"flatpak override --user --env=KIT_INSPECT=$XDG_RUNTIME_DIR/app/{STORE}/inspect.sock {STORE}")


def sw():
    return [w for w in p.u["windows"] if w["app_id"] == STORE]


def bar():
    got = [(n[2], n[3]) for n in p.u["shell"] if (n[0] or "").startswith("menu-bar") and n[3] and n[3][1] < 28]
    surf = next((n[5] for n in p.u["shell"] if (n[0] or "").startswith("menu-bar-")), None)
    got = [(n[2], n[3], n[1]) for n in p.u["shell"] if n[5] == surf and n[3] and n[3][1] < 28 and n[2] and n[1] in ("button", "menuitem") and n[3][2] < 300]
    return sorted(got, key=lambda t: t[1][0])


def words_():
    return [t for t in p.texts("Store")]


def launch():
    p.ui()
    d.key("meta_l+spc")
    time.sleep(1.5)
    p.type("software")
    time.sleep(2)
    d.key("ret")
    p.until("a Software window", lambda u: sw(), 60)


def sample(tag, shot=True):
    p.ui()
    nodes = p.nodes("Store")
    t = p.texts("Store")
    ids = [n[0] for n in nodes if n[0]]
    said = [x for x in t if any(k in x for k in ("loading", "Loading", "unavailable", "Unavailable", "offline", "couldn", "metered", "Reading", "Getting", "first time", "apps", "source"))]
    say(tag, time.strftime("%H:%M:%S"), "nodes", len(nodes), "says", said[:10])
    if shot:
        p.shot(tag)
    return said, t, ids


def titles():
    p.ui()
    return [t[0] for t in bar()]


def open_title(name, index=-1):
    p.ui()
    got = [t for t in bar() if t[0] == name]
    x, y, w, h = got[index][1]
    d.click(x + w / 2, y + h / 2)
    time.sleep(1.5)
    p.ui()


def items():
    return [(n[2], n[4] or [], n[3]) for n in p.u["shell"] if n[1].startswith("menuitem") and n[3] and n[3][1] >= 26 and not (n[0] or "").startswith("dock")]


def choose(title, item):
    open_title(title)
    got = items()
    found = next((i for i in got if str(i[0]).startswith(item)), None)
    if not found or "disabled" in found[1]:
        say("menu", title, [(i[0], "disabled" in i[1]) for i in got])
        d.key("esc")
        return False
    x, y, w, h = found[2]
    d.click(x + w / 2, y + h / 2)
    time.sleep(1.5)
    p.ui()
    return True


def search_node():
    return next((n for n in p.nodes("Store") if (n[0] or "").endswith("-search")), None) or next((n for n in p.nodes("Store") if n[1] in ("searchbox", "textbox", "textinput")), None)


def search_state():
    p.ui()
    return [(n[0], n[1], n[2], n[4]) for n in p.nodes("Store") if n[1] in ("searchbox", "textbox", "textinput") or (n[0] or "").endswith("-search")]


def focused_search():
    p.ui()
    return any("focused" in (n[4] or []) for n in p.nodes("Store") if n[1] in ("searchbox", "textbox", "textinput") or (n[0] or "").endswith("-search"))


def press_search():
    n = search_node()
    w = sw()[-1]
    x, y, wd, h = n[3]
    d.click(w["x"] + x + wd / 2, w["y"] + y + h / 2)
    time.sleep(1)



APP, NAME = "com.valvesoftware.Steam", "Steam"


def node(text, role=None, exact=True):
    p.ui()
    return next((n for n in p.nodes("Store") if n[2] and (str(n[2]) == text if exact else str(n[2]).startswith(text)) and (role is None or n[1] == role) and n[3]), None)


def click_node(n):
    w = sw()[-1]
    x, y, wd, h = n[3]
    d.click(w["x"] + x + wd / 2, w["y"] + y + h / 2)
    time.sleep(1.5)


def press_text(text, role=None, seconds=30, exact=True):
    end = time.monotonic() + seconds
    while time.monotonic() < end:
        n = node(text, role, exact)
        if n and "disabled" not in (n[4] or []):
            click_node(n)
            return True
        time.sleep(1)
    say("not found:", text, [t for t in p.texts("Store")][:60])
    p.shot("missing")
    return False


def buttons():
    p.ui()
    return [n[2] for n in p.nodes("Store") if n[1] == "button" and n[2]]


def words():
    p.ui()
    return [t for t in p.texts("Store")]


def search(term):
    press_search()
    d.key("ctrl+a")
    p.type(term)
    time.sleep(3)


def row():
    """The result row of the app: its name, below the toolbar, right of the sidebar."""
    p.ui()
    got = [n for n in p.nodes("Store") if str(n[2]) == NAME and n[3] and n[3][0] > 190 and n[3][1] > 60]
    return got[0] if got else None


def open_page():
    press_text("Discover", seconds=10)
    search("calculator")
    end = time.monotonic() + 30
    while time.monotonic() < end and not row():
        time.sleep(1)
    click_node(row())
    time.sleep(2)


def wait_button(names, seconds):
    end = time.monotonic() + seconds
    while time.monotonic() < end:
        got = [x for x in buttons() if str(x).split()[0].rstrip("…") in names]
        if got:
            return got
        time.sleep(3)
    return []


def install():
    press_text("Install", "button")
    time.sleep(3)
    p.shot("install-pressed")
    say("after Install:", words()[:60])
    got = wait_button(("Open", "Remove"), 400)
    say("installed:", got)
    return got


def remove_here(tag):
    press_text("Remove", "button", exact=False)
    time.sleep(2)
    p.shot(tag + "-confirm")
    say("confirm:", words()[-20:])
    n = [n for n in p.nodes("Store") if n[1] == "button" and str(n[2]) in ("Remove", "Remove App")]
    if n:
        click_node(n[-1])
    got = wait_button(("Install",), 90)
    time.sleep(3)
    p.shot(tag + "-after")
    verdict(f"T3051 {tag}: Install is on the app's page after Remove, with no Reload and without leaving", got and NAME in words(), buttons=buttons(), words=words()[-30:])


def removed_then(tag):
    remove_here(tag)
    say(tag, "Install seen", wait_button(("Install",), 60), "words:", words()[-12:])


APP_NAME = "Steam"


def seen(tag):
    p.shot(tag)
    say(tag, time.strftime("%H:%M:%S"), "buttons:", buttons(), "words:", words()[:45])


def choose_flatport(tag):
    p.ui()
    n = next((n for n in p.nodes("Store") if (n[0] or "") == "software-source" and n[3]), None)
    if not n:
        say(tag, "no source control; words:", words()[:30])
        return
    click_node(n)
    p.shot(tag + "-sources")
    say(tag, "sources:", words()[-20:])
    got = [n for n in p.nodes("Store") if str(n[2]) == "Flatport" and n[3]]
    if got:
        click_node(got[-1])
    else:
        d.key("esc")
    time.sleep(3)


def refused(tag):
    choose_flatport(tag)
    if not wait_button(("Install",), 60):
        return verdict(tag + ": Install offered (script)", False, words=words()[:50])
    seen(tag + "-before")
    n = node("Install", "button")
    w = sw()[-1]
    x, y, wd, h = n[3]
    d.click(w["x"] + x + wd / 2, w["y"] + y + h / 2)
    start_ = time.monotonic()
    for at in (0.5, 1, 3, 10):
        time.sleep(max(0, start_ + at - time.monotonic()))
        d.shot(f"{tag}-at-{at}s")
        say(tag, "picture at", at, "taken", round(time.monotonic() - start_, 2))
    seen(tag + "-after10")
    press_text("Library")
    time.sleep(3)
    seen(tag + "-library")
    b = next((n for n in p.nodes("Store") if n[1] == "button" and str(n[2]) == "Back"), None)
    if b and "disabled" not in (b[4] or []):
        click_node(b)
        time.sleep(3)
        seen(tag + "-back")
    verdict(tag + ": looked", True)


def open_result():
    press_text("Discover", seconds=10)
    search(APP_NAME.lower())
    end = time.monotonic() + 40
    while time.monotonic() < end and not row():
        time.sleep(1)
    seen("results")
    click_node(row())
    time.sleep(3)


def from_search():
    launch()
    p.until("catalog", lambda u: len(p.texts("Store")) > 30, 240)
    time.sleep(30)
    seen("front")
    open_result()
    refused("search")
    open_result()
    seen("search-again")


def from_front():
    press_text("Discover", seconds=10)
    press_search()
    d.key("ctrl+a")
    d.key("backspace")
    time.sleep(4)
    for turn in range(6):
        seen(f"front-{turn}")
        if row():
            break
        w = sw()[-1]
        d.events([d.pointer(w["x"] + 600, w["y"] + 450)], 0.12)
        wheel = lambda down: [{"type": "btn", "data": {"down": down, "button": "wheel-down"}}]
        d.events([wheel(True), wheel(False)] * 5, 0.06)
        time.sleep(2)
    if not row():
        return verdict("front: the front page has no Steam tile", True)
    click_node(row())
    time.sleep(3)
    refused("front")


for name, fn in (("search", from_search), ("front", from_front)):
    part(p, name, fn)
say(d.call("root", "journalctl -b --no-pager | grep -E 'rouge-apps' | grep -iE 'job|gives apps only' | tail -20")["out"])
summary()
