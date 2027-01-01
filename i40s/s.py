"""Image 42, Software: T3051, T3052, T3063, and T3055's Ctrl+F."""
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



APP, NAME = "org.gnome.Calculator", "Calculator"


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


def t3051():
    launch()
    p.until("catalog", lambda u: len(p.texts("Store")) > 30, 240)
    time.sleep(20)
    open_page()
    say("page buttons:", buttons())
    p.shot("page")
    install()
    remove_here("discover")
    install()
    press_text("Library")
    time.sleep(4)
    p.shot("library")
    n = row()
    if n:
        click_node(n)
        time.sleep(2)
        remove_here("library")
    else:
        verdict("T3051 library: the app is listed (script)", False, words=words()[:50])


def t3063():
    press_text("Discover", seconds=10)
    good = []
    for i in range(10):
        p.ui()
        if not row():
            press_text("Discover", seconds=10)
            search("calculator")
            end = time.monotonic() + 30
            while time.monotonic() < end and not row():
                time.sleep(1)
        n = row()
        reload_ = next((x for x in p.nodes("Store") if x[1] == "button" and str(x[2]) in ("Reload", "Check for Updates", "Refresh")), None)
        if not reload_:
            say("buttons:", buttons())
            return verdict("T3063 the Reload button is found (script)", False)
        w = sw()[-1]
        x, y, wd, h = reload_[3]
        delay = (0.05, 0.15, 0.3, 0.5, 0.8, 1.2, 0.1, 0.2, 0.4, 0.65)[i]
        d.click(w["x"] + x + wd / 2, w["y"] + y + h / 2)
        time.sleep(delay)
        x, y, wd, h = n[3]
        d.click(w["x"] + x + wd / 2, w["y"] + y + h / 2)
        time.sleep(3)
        p.ui()
        page = any(str(b).startswith(("Install", "Open", "Remove")) for b in buttons())
        good.append(page)
        say("try", i, "pressed", delay, "s after Reload: page", page)
        if not page:
            p.shot(f"t3063-no-page-{i}")
        if i == 0:
            p.shot("t3063-first")
        press_text("Discover", seconds=10)
        time.sleep(2)
    verdict("T3063 ten presses while the list is read again each open the page", all(good) and len(good) == 10, tries=good)


def t3052():
    say("scope:", p.sh(f"flatpak list --app --columns=application,installation,version,active | grep {APP}; true", check=False))
    if not p.sh(f"flatpak list --app --columns=application | grep {APP}; true", check=False).strip():
        open_page()
        install()
    log = p.sh(f"flatpak remote-info --user --log flathub {APP} 2>&1 | grep -E 'Commit:' | head -4; true", check=False, timeout=300)
    say("log:", log)
    commits = [l.split()[1] for l in log.splitlines() if l.strip().startswith("Commit:")]
    if len(commits) < 2:
        return verdict("T3052 an older commit is found (script)", False, log=log[-400:])
    say("older:", p.sh(f"flatpak update --user -y --noninteractive --commit={commits[1]} {APP} 2>&1 | tail -5", check=False, timeout=600))
    press_text("Updates")
    time.sleep(5)
    for b_ in ("Check for Updates", "Reload"):
        n = next((x for x in p.nodes("Store") if x[1] == "button" and str(x[2]) == b_), None)
        if n:
            click_node(n)
            break
    got = wait_button(("Update",), 240)
    p.shot("updates-there")
    say("updates:", words()[:60])
    if not got:
        return verdict("T3052 an update is offered (script)", False, words=words()[:50])
    press_text("Update All", "button") if node("Update All", "button") else press_text("Update", "button")
    time.sleep(1)
    # A second press on the same work, as a person who is impatient.
    n = node("Update All", "button") or node("Update", "button")
    if n and "disabled" not in (n[4] or []):
        click_node(n)
    p.shot("updating")
    say("updating:", words()[:60])
    end = time.monotonic() + 400
    while time.monotonic() < end and any(str(x).startswith("Updat") and x not in ("Updates",) for x in buttons()):
        time.sleep(5)
    time.sleep(20)
    p.shot("updated")
    now = words()
    say("after:", now[:80])
    verdict("T3052 after the update no line about an unknown job stays", not any("unavailable" in str(t).lower() or "Job accepted" in str(t) for t in now), words=now[:40])


def t3055():
    press_text("Discover", seconds=10)
    search("calc")
    click_node(row() or node("Discover"))
    d.key("ctrl+f")
    time.sleep(1)
    p.type("z")
    time.sleep(2)
    p.ui()
    got = search_state()
    p.shot("software-find")
    verdict("T3055 Software: Ctrl+F selects what is in the field; typing replaces it", any(s[2] == "z" for s in got), field=got)


for name, fn in (("t3051", t3051), ("t3063", t3063), ("t3055", t3055), ("t3052", t3052)):
    part(p, name, fn)
summary()
