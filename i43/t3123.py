"""Image 43: T3067 (an app picked just after its start), T3123 (quick reopen) and Open Folder after Quit (T3057, T3033)."""
import os
import sys
import time

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from h import *  # noqa: E402,F401,F403

d = D  # noqa: F821
p = boot(d)
NOTES = "com.rougeos.Notes"


def plain(t):
    return str(t).strip("\u2068\u2069")


def rows():
    return [(n[0], n[1], n[2], n[4]) for n in nodes(p, TM) if n[1] in ("row", "treeitem", "gridcell", "cell") or "row" in str(n[0])]


def row_of(name):
    return lambda n: plain(n[2]) == name and n[3][1] > 50


def state(name):
    p.ui()
    sel = [(n[0], n[1], n[2]) for n in nodes(p, TM) if "selected" in (n[4] or [])]
    b = {str(n[0]).split("-")[-1]: "disabled" not in (n[4] or []) for n in nodes(p, TM) if str(n[0]).endswith(("-quit", "-force"))}
    said = [t for t in p.texts("TaskManager") if "processes changed" in str(t)]
    return sel, b, said


def t3067():
    launch(p, "task manager", TM, settle=8)
    w = wins(p, TM)[-1]
    drag(p, w["x"] + w["width"] / 2, w["y"] + 14, w["width"] / 2 + 5, w["y"] + 14)
    say("task manager tree:", rows()[:30])
    for i in range(1, 6):
        p.sh(f"flatpak kill {NOTES}; true", check=False)
        time.sleep(6)
        t = time.monotonic()
        p.sh(f"systemd-run --user --quiet --collect --unit=i43-notes-{i} flatpak run {NOTES}")
        p.until("the Notes window", lambda u: wins(p, NOTES, read=False), 60, every=0.1)
        p.dock(TM) if False else None
        x, _, wd, _ = next(n for n in p.u["shell"] if n[0] == "dock-" + TM)[3]
        d.click(x + wd / 2, d.size[1] - 44)
        n = None
        while time.monotonic() - t < 40:
            n = find(p, TM, row_of("Notes"))
            if n:
                break
        if not n:
            say("no Notes row", rows()[:30])
            continue
        cpu = [str(x[2]) for x in nodes(p, TM) if x[3] and abs(x[3][1] - n[3][1]) < 8 and x[3][0] > n[3][0]]
        d.click(*at(p, TM, n))
        when = round(time.monotonic() - t, 1)
        p.shot(f"notes-{i}-picked")
        first = state("Notes")
        time.sleep(10)
        later = state("Notes")
        p.shot(f"notes-{i}-later")
        verdict(f"T3067 try {i}: an app picked just after its start stays picked", later[0] and later[1].get("quit") and not later[2], picked_after_s=when, row_figures=cpu, at_pick=first, ten_s_later=later)
        if i <= 2 and later[1].get("force"):
            tap(p, TM, lambda n: str(n[0]).endswith("-force"), "force")
            time.sleep(1.5)
            said = [t for t in texts(p, TM) if "?" in str(t) or "Notes" in str(t)]
            p.shot(f"notes-{i}-force-asks")
            verdict(f"T3067 try {i}: Force Quit asks about it", any("?" in str(t) for t in said), words=said)
            d.key("esc")
            time.sleep(1.5)
    p.sh(f"flatpak kill {NOTES}; true", check=False)
    # Task Manager's own start: the first row picked as soon as there is one.
    for i in range(1, 6):
        quit_(p, TM)
        time.sleep(4)
        t = time.monotonic()
        d.key("meta_l+spc")
        time.sleep(0.5)
        p.type("task manager")
        time.sleep(0.4)
        d.key("ret")
        n = None
        while time.monotonic() - t < 40:
            p.ui()
            if wins(p, TM, read=False):
                n = next((x for x in nodes(p, TM) if x[3] and x[3][1] > 50 and plain(x[2]) in ("Files", "Terminal", "Software", "Settings", "Notes")), None)
                if n:
                    break
        if not n:
            say("no row at start", rows()[:30])
            p.shot(f"start-{i}-no-row")
            continue
        cpu = [str(x[2]) for x in nodes(p, TM) if x[3] and abs(x[3][1] - n[3][1]) < 8 and x[3][0] > n[3][0]]
        d.click(*at(p, TM, n))
        time.sleep(8)
        later = state(plain(n[2]))
        p.shot(f"start-{i}-later")
        verdict(f"T3067 start {i}: the first app picked after Task Manager starts stays picked", later[0] and later[1].get("quit"), app=n[2], row_figures=cpu, later=later)


def settings_page():
    p.ui()
    t = p.node("settings-title")
    back = [n[2] for n in p.nodes() if "selected" in (n[4] or []) and str(n[0]).startswith("settings-area")]
    w = wins(p, SETTINGS, read=False)[-1]
    return {"title": t and t[2], "selected": back, "size": [w["width"], w["height"]]}


def tm_view():
    p.ui()
    f = next((n for n in nodes(p, TM) if str(n[0]).endswith("-search")), None)
    w = wins(p, TM, read=False)[-1]
    heads = [(n[2], n[4]) for n in nodes(p, TM) if n[1] == "columnheader"]
    return {"search": f and f[2], "headers": heads, "size": [w["width"], w["height"]]}


def grow(app):
    w = wins(p, app)[-1]
    drag(p, w["x"] + w["width"] - 2, w["y"] + w["height"] - 2, w["x"] + w["width"] - 90, w["y"] + w["height"] - 70)
    p.ui()


def t3123b():
    for app, words in ((SETTINGS, "settings"), (TM, "task manager")):
        if wins(p, app):
            if not wins(p, app)[-1]["focused"]:
                p.dock(app)
            quit_(p, app)
        launch(p, words, app, settle=6)
        grow(app)
        if app == SETTINGS:
            tap(p, SETTINGS, byid("settings-area-sound"), "sound")
            view = settings_page
        else:
            tap(p, TM, bytext("App", "columnheader"), "sort by name")
            tap(p, TM, lambda n: str(n[0]).endswith("-search"), "search")
            p.type("s")
            view = tm_view
        time.sleep(3)
        for i, wait in enumerate((0, 0, 0.02, 0.05, 0.1, 0.15, 0.3, 0.6), 1):
            if not wins(p, app)[-1]["focused"]:
                p.dock(app)
            kept = view()
            old = wins(p, app)[-1]["id"]
            took = reopen_fast(p, words, app, settle=7, wait=wait)
            now = wins(p, app)
            if not now:
                say(words, i, "no window after the reopen")
                launch(p, words, app, settle=6)
                continue
            got = view()
            p.shot(f"{words.replace(' ', '-')}-{i}")
            say(f"T3123 {words} try {i}: {took:.2f} s, window id {old} -> {now[-1]['id']} (new: {old != now[-1]['id']}), forgot={got != kept}; before {kept} after {got}")
            if got != kept:
                if app == SETTINGS:
                    tap(p, SETTINGS, byid("settings-area-sound"), "sound")
                    grow(app)
                else:
                    break
                time.sleep(3)
        say(words, "journal:", p.sh("journalctl --user -o cat --since=-6min | grep -i -E 'could not restore|in use|locked' | tail -8; true", check=False))


part(p, "t3123", t3123b)
summary()
