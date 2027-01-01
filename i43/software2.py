"""Image 43: T3074 (a second press on Install) and T3057 (the last window brought forward is in front, from Software)."""
import os
import sys
import time

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from h import *  # noqa: E402,F401,F403

d = D  # noqa: F821
p = boot(d)


def node(test, seconds=30):
    end = time.monotonic() + seconds
    while True:
        n = find(p, STORE, test)
        if n or time.monotonic() > end:
            return n
        time.sleep(1)


def buttons():
    p.ui()
    return [str(n[2]) for n in nodes(p, STORE) if n[1] == "button" and n[2]]


def page(name, term):
    if not wins(p, STORE):
        launch(p, "software", STORE, settle=8)
        p.until("catalog", lambda u: len(p.texts("Store")) > 30, 240)
    tap(p, STORE, bytext("Discover"), "discover")
    n = find(p, STORE, lambda n: (n[0] or "").endswith("-search") or n[1] in ("searchbox", "textbox", "textinput"))
    d.click(*at(p, STORE, n))
    time.sleep(1)
    d.key("ctrl+a")
    p.type(term)
    time.sleep(6)
    tap(p, STORE, lambda n: str(n[2]) == name and n[3][0] > 190 and n[3][1] > 60, "row", 60)
    time.sleep(3)


def installed(app):
    return app in p.sh("flatpak list --app --columns=application", check=False)


def state():
    got = texts(p, STORE)
    return [t for t in got if any(k in str(t) for k in ("Cancel", "Install", "Open", "Remov", "ownload", "%", "Waiting", "ailed"))][-14:]


def cancel_by_key():
    app = "com.visualstudio.code"
    for i in (1, 2):
        page("Visual Studio Code", "visual studio code")
        n = node(bytext("Install", "button"), 40)
        d.click(*at(p, STORE, n))
        time.sleep(2)
        order = []
        for _ in range(25):
            f = find(p, STORE, lambda n: "focused" in (n[4] or []))
            order.append(f and str(f[2]))
            if f and str(f[2]) == "Cancel":
                break
            d.key("tab")
            time.sleep(0.15)
        say("focus on the way:", order)
        p.shot(f"cancel-key-{i}-before")
        d.key("spc" if i == 1 else "ret")
        time.sleep(4)
        p.shot(f"cancel-key-{i}")
        back = node(bytext("Install", "button"), 20)
        verdict(f"T3074 Cancel by Tab and {'Space' if i == 1 else 'Return'} cancels, Install is back", back and not installed(app), says=state())


def windows_of(app):
    return [(w["title"], w["focused"], w["x"], w["y"]) for w in wins(p, app)]


def open_from_software(name, tag):
    if not wins(p, STORE)[-1]["focused"]:
        p.dock(STORE)
    tap(p, STORE, bytext("Library"), "library")
    time.sleep(4)
    n = find(p, STORE, lambda n: str(n[2]) == name and n[3][0] > 190 and n[3][1] > 60)
    if not n:
        say("library:", texts(p, STORE)[:60])
        return False
    d.click(*at(p, STORE, n))
    time.sleep(3)
    p.shot(tag + "-page")
    say(tag, "page buttons:", buttons())
    b = find(p, STORE, bytext("Open", "button"))
    if not b:
        return False
    d.click(*at(p, STORE, b))
    time.sleep(6)
    p.shot(tag + "-opened")
    return True


def from_software():
    launch(p, "software", STORE, settle=8)
    p.until("catalog", lambda u: len(p.texts("Store")) > 30, 240)
    for name, app, words in (("Terminal", TERM, "terminal"), ("Notes", "com.rougeos.Notes", "notes")):
        launch(p, words, app, settle=6)
        d.key("ctrl+n")
        time.sleep(3)
        if len(wins(p, app)) > 1:
            w = wins(p, app)[-1]
            drag(p, w["x"] + w["width"] / 2, w["y"] + 14, w["x"] + w["width"] / 2 + 100, w["y"] + 60)
        before = windows_of(app)
        last = next((w["id"] for w in wins(p, app) if w["focused"]), None)
        say(name, "windows before:", before, "last used id", last)
        for i in (1, 2):
            offered = open_from_software(name, f"{words}-{i}")
            got = wins(p, app)
            front = next((w["id"] for w in got if w["focused"]), None)
            say(name, "after Open:", brief(p))
            verdict(f"T3057 {name} running with {len(before)} window(s), Open in Software, try {i}: its window is in front", offered and front is not None, offered=offered, front_id=front, last_used_id=last)
        # After Quit, opened from Software.
        if not wins(p, app)[-1]["focused"]:
            p.dock(app)
        d.key("ctrl+shift+q" if app == TERM else "ctrl+q")
        time.sleep(4)
        for i in (1,):
            offered = open_from_software(name, f"{words}-afterquit")
            got = wins(p, app)
            say(name, "after Quit and Open:", brief(p))
            verdict(f"T3057 {name} after Quit, Open in Software: a window in front", offered and any(w["focused"] for w in got), offered=offered, windows=windows_of(app))


for name, fn in (("from software", from_software), ("cancel by key", cancel_by_key)):
    part(p, name, fn)
summary()
