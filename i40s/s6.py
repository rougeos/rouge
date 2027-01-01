"""Image 42, Software: T3051 with the image's bundle, then with the repaired one over it."""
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


def removed_then(tag):
    remove_here(tag)
    say(tag, "Install seen", wait_button(("Install",), 60), "words:", words()[-12:])


def gone(tag):
    """Remove on the page that installed the app; what the page says in the seconds after."""
    press_text("Remove", "button", exact=False)
    time.sleep(2)
    say(tag, "confirm:", buttons())
    p.shot(tag + "-confirm")
    n = [n for n in p.nodes("Store") if n[1] == "button" and str(n[2]) in ("Remove", "Remove App")]
    if n:
        click_node(n[-1])
    end, seen = time.monotonic() + 90, []
    while time.monotonic() < end:
        now = [str(x) for x in words()]
        seen += [x for x in now if "Reload this page" in x and x not in seen]
        if "Install" in buttons():
            break
        time.sleep(1)
    time.sleep(3)
    p.shot(tag + "-after")
    say(tag, "buttons:", buttons(), "words:", words()[-14:])
    return "Install" in buttons(), seen


def image():
    launch()
    p.until("catalog", lambda u: len(p.texts("Store")) > 30, 240)
    time.sleep(20)
    open_page()
    install()
    has, seen = gone("image")
    verdict("control: the image's own Software says App removed and has no Install", not has and "App removed." in words(), said=seen)


def repaired():
    loc = p.sh(f"flatpak info --show-location {STORE}").strip()
    at = d.call("root", f"find {loc}/files -name app.mjs | head -1")["out"].strip()
    folder = at.rsplit("/", 1)[0]
    say("bundle at", at)
    say(d.call("root", f"ls {folder}; sha256sum {at}; mkdir -p /run/g7/dist && tar -xzf /run/g7/plain.tgz -C /run/g7/dist "
               f"&& chmod -R a+rX /run/g7/dist && mount --bind /run/g7/dist/app.mjs {at} "
               f"&& if test -d {folder}/app.locales; then mount --bind /run/g7/dist/app.locales {folder}/app.locales; fi "
               f"&& sha256sum {at} /run/g7/dist/app.mjs")["out"])
    launch()
    try:
        p.until("catalog", lambda u: len(p.texts("Store")) > 30, 240)
    except TimeoutError:
        say(d.call("root", "journalctl -b --no-pager | grep -iE 'rouge-apps|com.rougeos.Store|Store' | tail -40")["out"])
        say(words()[:40])
        raise
    time.sleep(20)
    open_page()
    for turn in ("first", "second"):
        if not wait_button(("Install",), 30):
            return verdict(f"repaired {turn}: Install to begin with (script)", False, words=words()[:50])
        install()
        has, seen = gone("repaired-" + turn)
        verdict(f"repaired, {turn} time on the page found by search: Install after Remove, and no word of Reload", has and not seen, said=seen)
    install()
    press_text("Library")
    time.sleep(4)
    n = row()
    if not n:
        return verdict("repaired library: the app is listed (script)", False, words=words()[:50])
    click_node(n)
    time.sleep(2)
    has, seen = gone("repaired-library")
    verdict("repaired, from Library: Install after Remove, and no word of Reload", has and not seen, said=seen)


for name, fn in (("repaired", repaired),):
    part(p, name, fn)
summary()
