"""Image 41, Software: T3037 (a source still loading, in a new account) and T3035 (menus and keys).
I41_OFF=1: the network is away from before the account's first sign-in."""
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


def first_loading():
    launch()
    say("opened right after the sign-in")
    seen = []
    began = time.monotonic()
    for i in range(30):
        said, t, ids = sample(f"load-{i:02}", shot=i < 8 or i % 4 == 0)
        seen.append((round(time.monotonic() - began), tuple(said), len(ids)))
        if i == 0:
            say("all words", t[:80])
            say("all ids", ids[:80])
        if not OFF and i > 5 and len(ids) > 20 and not any("loading" in x or "Loading" in x or "unavailable" in x for x in said):
            break
        if OFF and i > 10:
            break
        time.sleep(3 if i < 10 else 8)
    sample("load-end")
    said, t, ids = sample("load-end-2")
    say("sequence", json.dumps(seen, ensure_ascii=False))
    say("final words", t[:120])
    say("final ids", ids[:100])
    return seen


def t3037():
    seen = first_loading()
    words = [" | ".join(s[1]) for s in seen]
    if OFF:
        verdict("T3037 no network: Software says so", any("offline" in w.lower() for w in words), said=seen[-1][1])
        verdict("T3037 no network: never 'Some app sources are unavailable'", not any("Some app sources are unavailable" in w for w in words))
        before = seen[-1]
        link(True)
        back = time.monotonic()
        for i in range(8):
            time.sleep(15)
            said, t, ids = sample(f"back-{i}", shot=i in (0, 3, 7))
            if len(ids) > before[2] + 10:
                break
        verdict("T3037 the network is back, window in front, no press, 2 minutes: the apps appear", len(ids) > before[2] + 10, before=before[1], now=said[:6], seconds=round(time.monotonic() - back))
        if len(ids) <= before[2] + 10:
            # Software asks again after five minutes and when its window comes to the front.
            p.dock("com.rougeos.Terminal")
            time.sleep(8)
            w = sw()[-1]
            d.click(w["x"] + w["width"] / 2, w["y"] + 12)
            time.sleep(45)
            said, t, ids = sample("back-after-refocus")
            verdict("T3037 after the window was left and taken again: the apps appear", len(ids) > before[2] + 10, said=said[:6])
    else:
        verdict("T3037 never 'Some app sources are unavailable' while loading", not any("Some app sources are unavailable" in w or "Catalog Unavailable" in w for w in words), sequence=seen)
        verdict("T3037 the apps appear without a press and the sentence goes", len(seen) > 0 and seen[-1][2] > 20 and not any(k in words[-1] for k in ("still loading", "unavailable", "Loading")), last=seen[-1])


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


def reopen():
    if not sw():
        launch()
        time.sleep(8)
        p.ui()


def closed(seconds=10):
    end = time.monotonic() + seconds
    while time.monotonic() < end:
        time.sleep(1.5)
        p.ui()
        if not sw():
            return True
    return False


def t3035():
    reopen()
    time.sleep(3)
    got = titles()
    verdict("T3035 the bar shows Software's menus", all(x in got for x in ("File", "Edit", "Go")), bar=got)
    p.shot("bar")
    for t in got[got.index("Software") if "Software" in got else 0:]:
        open_title(t)
        say("menu", t, [(i[0], "disabled" in i[1]) for i in items()])
        p.shot("menu-" + t)
        d.key("esc")
        time.sleep(1)
    # keys
    for chord, name in (("ctrl+w", "Close Window"), ("ctrl+q", "Quit")):
        for where in ("no cursor in search", "cursor in search"):
            reopen()
            if where == "cursor in search":
                press_search()
                p.type("ab")
                time.sleep(1)
                say("search", search_state())
                p.shot("search-typed")
            d.key(chord)
            ok = closed()
            verdict(f"T3035 {name} by {chord}, {where}", ok, windows=[(w["app_id"], w["focused"]) for w in p.u["windows"]])
            if not ok:
                p.shot("not-closed")
    # menu commands
    reopen()
    ok = choose("File", "Close Window") and closed()
    verdict("T3035 File > Close Window", ok)
    reopen()
    ok = choose(titles()[0] if titles() and titles()[0] != "File" else "Software", "Quit") and closed()
    verdict("T3035 Quit from the bar", ok, windows=[(w["app_id"], w["focused"]) for w in p.u["windows"]])
    if not ok:
        d.key("esc")
    reopen()
    time.sleep(3)
    verdict("T3035 Edit > Find puts the cursor in the search field", choose("Edit", "Find") and focused_search(), search=search_state())
    p.type("calc")
    time.sleep(3)
    p.shot("find-typed")
    say("after typing", search_state(), words_()[:30])
    d.key("ctrl+a")
    d.key("esc")
    time.sleep(1)
    press_search()
    d.key("ctrl+a")
    d.key("backspace")
    p.type("abc")
    time.sleep(1)

    def value():
        p.ui()
        n = search_node()
        return n and n[2]

    say("value", value(), search_state())
    for item, then in (("Select All", None), ("Copy", None), ("Cut", None), ("Paste", None), ("Undo", None), ("Redo", None)):
        before = value()
        done = choose("Edit", item)
        time.sleep(1)
        after = value()
        p.shot("edit-" + item.replace(" ", "-"))
        say(f"Edit > {item}: pressed={done} value {before!r} -> {after!r}")
    p.type("")
    d.key("ctrl+a")
    d.key("backspace")
    time.sleep(2)
    d.key("esc")
    time.sleep(2)
    p.ui()
    # Find by its key, and Back.
    w = sw()[-1]
    d.click(w["x"] + w["width"] - 30, w["y"] + w["height"] - 30)
    time.sleep(1)
    d.key("ctrl+f")
    time.sleep(1)
    verdict("T3035 Control-F puts the cursor in the search field", focused_search(), search=search_state())
    d.key("ctrl+a")
    d.key("backspace")
    d.key("esc")
    time.sleep(2)
    p.ui()
    p.shot("before-back")
    open_title("Go")
    say("Go at the start", [(i[0], "disabled" in i[1]) for i in items()])
    d.key("esc")
    time.sleep(1)
    back_keys = (("Go menu", None), ("alt+left", "alt+left"), ("ctrl+bracket_left", "ctrl+bracket_left"))
    for label, chord in back_keys:
        p.ui()
        tiles = [n for n in p.nodes("Store") if n[1] in ("button", "link") and n[3] and n[3][2] > 120 and n[3][3] > 40 and n[3][1] > 60]
        if not tiles:
            say("no tile to open", [(n[0], n[1], n[2], n[3]) for n in p.nodes("Store") if n[1] in ("button", "link")][:30])
            break
        w = sw()[-1]
        t0 = p.texts("Store")[:30]
        x, y, wd, h = tiles[0][3]
        say("open tile", tiles[0][:3])
        d.click(w["x"] + x + wd / 2, w["y"] + y + h / 2)
        time.sleep(3)
        p.ui()
        p.shot("page-" + label.split("+")[0].split()[0])
        inside = p.texts("Store")[:30]
        if chord:
            d.key(chord)
        else:
            choose("Go", "Back")
        time.sleep(3)
        p.ui()
        p.shot("back-from-" + label.split("+")[0].split()[0])
        now = p.texts("Store")[:30]
        verdict(f"T3035 Back by {label} returns to the list", now == t0 and inside != t0, page=inside[:5], now=now[:5])
        if now != t0:
            d.key("alt+left")
            time.sleep(3)



def on_page():
    p.ui()
    return "Permission Requests" in p.texts("Store")


def open_tile():
    p.ui()
    tiles = [n for n in p.nodes("Store") if n[1] == "button" and n[3] and n[3][2] > 120 and n[3][3] > 40 and n[3][1] > 60]
    w = sw()[-1]
    x, y, wd, h = tiles[0][3]
    d.click(w["x"] + x + wd / 2, w["y"] + y + h / 2)
    end = time.monotonic() + 20
    while time.monotonic() < end and not on_page():
        time.sleep(2)
    time.sleep(2)
    if not on_page():
        raise RuntimeError("no app page")


def again():
    launch()
    p.until("apps", lambda u: len([n for n in p.nodes("Store") if n[1] == "button"]) > 8, 240)
    time.sleep(5)


def back_by(label, act, before=None):
    if not on_page():
        open_tile()
    if before:
        before()
    say("focused before", label, [(n[0], n[1], n[2]) for n in (p.ui() and p.nodes("Store")) if "focused" in (n[4] or [])])
    act()
    time.sleep(3)
    ok = not on_page()
    p.shot("back-" + label.replace(" ", "-").replace("[", "bracket"))
    verdict(f"T3035 Back by {label}", ok)
    if not ok:
        choose("Go", "Back")
        time.sleep(3)


def page_click():
    w = sw()[-1]
    d.click(w["x"] + w["width"] - 60, w["y"] + w["height"] - 60)
    time.sleep(1)


def more():
    again()
    back_by("Go menu", lambda: choose("Go", "Back"))
    back_by("Control-[ right after opening", lambda: d.key("ctrl+bracket_left"))
    back_by("Control-[ after a press on the page", lambda: d.key("ctrl+bracket_left"), page_click)
    back_by("Alt-Left right after opening", lambda: d.key("alt+left"))
    back_by("Alt-Left after a press on the page", lambda: d.key("alt+left"), page_click)
    # The toolbar's own Back.
    def toolbar():
        p.ui()
        n = next(n for n in p.nodes("Store") if n[1] == "button" and n[2] == "Back")
        w = sw()[-1]
        d.click(w["x"] + n[3][0] + 14, w["y"] + n[3][1] + 14)
    back_by("the toolbar's button", toolbar)

    p.ui()
    first = titles()
    say("bar", first)
    ok = choose("Software", "Quit Software") and closed()
    verdict("T3035 Software > Quit Software", ok, windows=[(w["app_id"], w["focused"]) for w in p.u["windows"]])
    again()
    done = choose("Software", "Hide Software")
    time.sleep(3)
    p.ui()
    p.shot("hidden")
    say("after Hide Software", [(w["app_id"], w["focused"], w["minimized"]) for w in p.u["windows"]])
    verdict("T3035 Software > Hide Software hides its window", done and not [w for w in sw() if w["focused"] or not w["minimized"]])
    p.dock(STORE)
    time.sleep(3)
    p.ui()
    verdict("T3035 the dock brings it back", sw() and sw()[-1]["focused"])
    p.open_settings()
    p.dock(STORE)
    time.sleep(3)
    done = choose("Software", "Hide Others")
    time.sleep(3)
    p.ui()
    p.shot("hide-others")
    others = [(w["app_id"], w["minimized"]) for w in p.u["windows"]]
    say("after Hide Others", others)
    done2 = choose("Software", "Show All")
    time.sleep(3)
    p.ui()
    say("after Show All", [(w["app_id"], w["minimized"]) for w in p.u["windows"]])
    verdict("T3035 Hide Others and Show All", done and done2 and any(m for a, m in others if a != STORE) and not any(w["minimized"] for w in p.u["windows"]), hidden=others)
    # Reload, the window's own button, keeps the page and the pictures.
    p.ui()
    n = next(n for n in p.nodes("Store") if n[1] == "button" and n[2] == "Reload")
    w = sw()[-1]
    d.click(w["x"] + n[3][0] + 14, w["y"] + n[3][1] + 14)
    for i in range(6):
        time.sleep(0.7)
        p.shot(f"reload-{i}")


part(p, "t3035 more", more)
summary()
