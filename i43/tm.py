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


def t3123():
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
            tap(p, TM, bytext("App", "columnheader"), "sort by name") if find(p, TM, bytext("App", "columnheader")) else say("no App header", [(n[1], n[2]) for n in nodes(p, TM)][:50])
            tap(p, TM, lambda n: str(n[0]).endswith("-search"), "search")
            p.type("s")
            view = tm_view
        time.sleep(3)
        kept = view()
        p.shot(words.replace(" ", "-") + "-set")
        say(app, "set:", kept)
        # A slow reopen first: the saved view is there.
        quit_(p, app)
        time.sleep(6)
        launch(p, words, app, settle=6)
        slow = view()
        verdict(f"T3123 {words}: reopened after 6 s, page and size are as left (control)", slow == kept, left=kept, now=slow)
        for i, wait in ((1, 0.05), (2, 0.2), (3, 0.45), (4, 0.05), (5, 0.2)):
            if view() != kept:
                if app == SETTINGS:
                    tap(p, SETTINGS, byid("settings-area-sound"), "sound")
                else:
                    say("view differs; set again by hand is skipped", view())
            kept_now = view()
            took = reopen_fast(p, words, app, settle=7, wait=wait)
            got = view()
            p.shot(f"{words.replace(' ', '-')}-fast-{i}")
            say(f"T3123 {words} fast reopen {i}: keys in {took:.2f} s; forgot={got != kept_now}; before {kept_now} after {got}")


def open_folder():
    def titles():
        return [(w["title"], w["focused"]) for w in wins(p, FILES)]
    for i in (1, 2, 3, 4):
        for _ in range(4):
            if wins(p, FILES):
                if not wins(p, FILES)[-1]["focused"]:
                    p.dock(FILES)
                d.key("ctrl+w")
                time.sleep(1.5)
        launch(p, "files", FILES)
        if i % 2 == 0:
            d.key("ctrl+n")
            time.sleep(3)
            w = wins(p, FILES)[-1]
            drag(p, w["x"] + w["width"] / 2, w["y"] + 14, w["x"] + w["width"] / 2 + 140, w["y"] + 70)
            n = [n for n in nodes(p, FILES) if str(n[0]).startswith("files-sidebar") and str(n[2]) == "Documents"]
            p.ui()
            d.click(*at(p, FILES, n[-1]))
            time.sleep(2)
        before = titles()
        quit_(p, FILES)
        time.sleep(2)
        shell(p, lambda n: False, "nothing", seconds=0) if False else None
        x, _, wd, _ = next(n for n in p.u["shell"] if n[0] == "dock-folder-downloads")[3]
        d.click(x + wd / 2, d.size[1] - 44)
        time.sleep(2)
        p.shot(f"card-{i}")
        d.key("ret")
        time.sleep(7)
        got = titles()
        p.shot(f"open-folder-{i}")
        front = next((t for t, f in got if f), None)
        verdict(f"T3057/T3033 try {i}: Open Folder after Quit: Downloads in front and the {len(before)} window(s) back", front == "Downloads" and len(got) >= len(before), before=before, after=got)


for name, fn in (("t3067", t3067), ("t3123", t3123)):
    part(p, name, fn)
summary()
