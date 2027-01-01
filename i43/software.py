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


def t3074():
    app, name, term = "dev.zed.Zed", "Zed", "zed"
    page(name, term)
    say("buttons:", buttons())
    p.shot("page")
    for i, gap in enumerate((0, 0.15, 0.8, 0.8, 1.0, 1.0), 1):
        tag = f"press{i}-gap{gap}"
        n = node(bytext("Install", "button"), 40)
        if not n or "disabled" in (n[4] or []):
            p.shot(tag + "-no-install")
            verdict(f"T3074 {tag}: the page offers Install (without Reload)", False, buttons=buttons())
            page(name, term)
            n = node(bytext("Install", "button"), 40)
        xy = at(p, STORE, n)
        if gap == 0:
            d.click(*xy, count=2)
            sent = "double click"
        else:
            d.click(*xy)
            t = time.monotonic()
            time.sleep(max(0, gap - 0.17))
            d.click(*xy)
            sent = round(time.monotonic() - t, 2)
        p.shot(tag + "-just-after")
        time.sleep(3)
        p.shot(tag + "-3s")
        said = state()
        canceled = any("Canceled" in str(x) for x in said)
        going = any(str(x) in ("Cancel", "Open", "Remove…", "Remove") for x in said) or installed(app)
        verdict(f"T3074 {tag}: a second press does not cancel the install", going and not canceled, second_press_after=sent, says=said)
        # End it: Cancel once it has stood for longer than a second, else Remove.
        c = find(p, STORE, bytext("Cancel", "button"))
        if c:
            d.click(*at(p, STORE, c))
            back = node(bytext("Install", "button"), 30)
            p.shot(tag + "-canceled")
            verdict(f"T3074 {tag}: a later press on Cancel cancels and Install is back without Reload", back and not installed(app), says=state())
        else:
            end = time.monotonic() + 400
            while time.monotonic() < end and not any(b.startswith("Remove") for b in buttons()):
                time.sleep(5)
            say(tag, "finished before a Cancel could be pressed:", state())
            tap(p, STORE, lambda n: n[1] == "button" and str(n[2]).startswith("Remove"), "remove")
            time.sleep(2)
            p.ui()
            got = [n for n in nodes(p, STORE) if n[1] == "button" and str(n[2]) in ("Remove", "Remove App")]
            d.click(*at(p, STORE, got[-1]))
            time.sleep(10)
            # Desktop 93 offers Install again only after the page is opened anew (T3051).
            page(name, term)
    # Cancel by keys.
    n = node(bytext("Install", "button"), 40)
    d.click(*at(p, STORE, n))
    time.sleep(2.5)
    p.ui()
    say("focus:", [(x[0], x[1], x[2]) for x in nodes(p, STORE) if "focused" in (x[4] or [])])
    for _ in range(25):
        d.key("tab")
        time.sleep(0.15)
        f = find(p, STORE, lambda n: "focused" in (n[4] or []))
        if f and str(f[2]) == "Cancel":
            break
    d.key("spc")
    time.sleep(4)
    p.shot("cancel-by-key")
    verdict("T3074 Cancel by Tab and Space cancels", node(bytext("Install", "button"), 20) and not installed(app), says=state())
    quit_(p, STORE)


def files_windows():
    return [(w["title"], w["focused"]) for w in wins(p, FILES)]


def two_windows(first, second):
    """Two Files windows, SECOND in front, then Control-Q."""
    for _ in range(4):
        if wins(p, FILES):
            if not wins(p, FILES)[-1]["focused"]:
                p.dock(FILES)
            d.key("ctrl+w")
            time.sleep(1.5)
    launch(p, "files", FILES)
    tap(p, FILES, lambda n: str(n[0]).startswith("files-sidebar") and str(n[2]) == first, first)
    d.key("ctrl+n")
    time.sleep(3)
    w = wins(p, FILES)[-1]
    drag(p, w["x"] + w["width"] / 2, w["y"] + 14, w["x"] + w["width"] / 2 + 140, w["y"] + 70)
    p.ui()
    # The newest window's tree is the last one.
    got = [n for n in nodes(p, FILES) if str(n[0]).startswith("files-sidebar") and str(n[2]) == second]
    d.click(*at(p, FILES, got[-1], wins(p, FILES)[-1]))
    time.sleep(2)
    say("before quit:", files_windows(), brief(p))
    p.shot("two-windows")
    return files_windows()


def order():
    got = files_windows()
    return got, next((t for t, f in got if f), None)


def library_open(tag):
    if not wins(p, STORE):
        launch(p, "software", STORE, settle=8)
        p.until("catalog", lambda u: len(p.texts("Store")) > 30, 240)
    elif not wins(p, STORE)[-1]["focused"]:
        p.dock(STORE)
    tap(p, STORE, bytext("Library"), "library")
    time.sleep(5)
    p.shot(tag + "-library")
    n = find(p, STORE, lambda n: str(n[2]) == "Files" and n[3][0] > 190 and n[3][1] > 60)
    if not n:
        say("library says:", texts(p, STORE)[:80])
        return False
    d.click(*at(p, STORE, n))
    time.sleep(3)
    p.shot(tag + "-files-page")
    say("Files page:", buttons(), texts(p, STORE)[-20:])
    b = find(p, STORE, bytext("Open", "button"))
    if not b:
        return False
    d.click(*at(p, STORE, b))
    time.sleep(6)
    return True


def t3057():
    for i, (a, b) in enumerate((("Documents", "Downloads"), ("Downloads", "Documents")), 1):
        two_windows(a, b)
        quit_(p, FILES)
        time.sleep(2)
        opened = library_open(f"afterquit{i}")
        p.shot(f"afterquit{i}-opened")
        got, front = order()
        verdict(f"T3057 round {i}: after Quit, Files opened from Software: both windows, the last used ({b}) in front", opened and len(got) == 2 and front == b, windows=got, software_offered_open=opened)
    # Running, both windows behind Software: Open brings the app's windows forward.
    for i in (1, 2):
        two_windows("Documents", "Downloads")
        opened = library_open(f"running{i}")
        p.shot(f"running{i}-opened")
        got, front = order()
        verdict(f"T3057 round {i}: Files running, Open in Software: a Files window is in front", opened and front is not None, windows=got, front=front)
    # Software's own Open of an app with one window, behind.
    launch(p, "notes", "com.rougeos.Notes", settle=5)


for name, fn in (("t3074", t3074), ("t3057", t3057)):
    part(p, name, fn)
summary()
