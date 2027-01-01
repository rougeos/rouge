"""Image 40 sweep: reading every Files window (the temporary one and dialogs have no saved row)."""
import json
import time
import traceback

from head import *  # noqa: F401,F403

HOMEDIR = "/home/g38"
APPFOLDER = HOMEDIR + "/apps/" + APP
DB = APPFOLDER + "/data/windows.sqlite"


def surfs(u):
    """[(window or None, title, nodes)] for every surface Files says it has."""
    wins = [w for w in u["windows"] if w["app_id"] == APP]
    out, used = [], set()
    for sid, s in u["surfaces"]["files"].items():
        same = [w for w in wins if w["title"] == s["title"] and w["id"] not in used]
        win = next((w for w in same if w["focused"]), same[0] if same else None)
        if win:
            used.add(win["id"])
        out.append((win, s["title"], s["nodes"]))
    return out


def said(p):
    u = p.ui()
    return {t: words(n) for _, t, n in surfs(u)}


def find(p, test):
    """The first node of any surface that `test` takes, with its window."""
    for win, _, nodes in surfs(p.ui()):
        for n in nodes:
            if test(n):
                return win, n
    return None, None


def byid(suffix):
    return lambda n: (n[0] or "").endswith(suffix)


def waitfor(p, what, test, seconds=20):
    end = time.monotonic() + seconds
    while True:
        win, n = find(p, test)
        if n is not None:
            return win, n
        if time.monotonic() > end:
            dump(p, "waiting for " + what)
            raise TimeoutError(what)
        time.sleep(0.5)


def hit(p, win, n, button="left", count=1, dx=None):
    if win is None:
        dump(p, "no window for node")
        raise LookupError(str(n[:3]))
    p.d.click(*p.centre(win, n, dx), button=button, count=count)
    time.sleep(0.8)


def tap(p, suffix, **kw):
    win, n = waitfor(p, suffix, byid(suffix))
    hit(p, win, n, **kw)


def dump(p, what, limit=140):
    u = p.ui()
    print(f"---- dump {what}: windows", json.dumps([[w["app_id"], w["title"], w["focused"], w["x"], w["y"], w["width"], w["height"]] for w in u["windows"]]), "errors", u["errors"])
    for _, t, nodes in surfs(u):
        print(f"-- surface {t!r} ({len(nodes)} nodes)")
        for n in [n for n in nodes if (n[2] or n[0]) and n[1] != "image"][:limit]:
            print("N", json.dumps([n[0], n[1], str(n[2])[:160] if n[2] else n[2], n[4]]))


def shell_dump(p, what, limit=80):
    u = p.ui()
    print(f"---- shell {what}")
    for n in [n for n in u["shell"] or [] if n[0] or n[2]][:limit]:
        print("S", json.dumps([n[0], n[1], n[2], n[3], n[4]]))


def step(p, name, fn):
    print(f"#### {name}", flush=True)
    try:
        fn()
    except Lost:
        raise
    except Exception:  # noqa: BLE001
        traceback.print_exc()
        verdict(name + ": ran to its end", False)
        try:
            p.d.shot("failed-" + name.split()[0])
            dump(p, "at the failure")
        except Exception:  # noqa: BLE001
            traceback.print_exc()


def rows_of(p):
    return [(r["path"], json.loads(r["selected"]) if r["selected"].startswith("[") else r["selected"]) for r in p.ui()["rows"]]


def sign_out_and_in(p, tag):
    """Sign Out from the desktop's menu, then sign in (as restore.py does)."""
    d = p.d
    mark = p.shell_named(lambda n: (n[0] or "").startswith("menu-bar-") and n[3] and n[3][0] < 40 and n[1] not in ("menubar", "window", "group"))
    if mark:
        p.press_shell(mark)
    else:
        d.click(23, 14)
    p.until("the system menu", lambda u: any(str(m[2]).startswith("Sign Out") for m in p.menu_items(u)), 10)
    d.click(*next(m for m in p.menu_items(p.u) if str(m[2]).startswith("Sign Out"))[5])
    time.sleep(3)
    gone = lambda: d.call("root", "pgrep -u g38 -af 'apps/files|compositor' | cut -c1-80; true")["out"].strip()
    end = time.monotonic() + 60
    while gone() and time.monotonic() < end:
        time.sleep(3)
        try:
            u = p.ui()
        except Exception:  # noqa: BLE001
            continue
        button = next((n for n in u["shell"] or [] if n[1] == "button" and str(n[2]).startswith("Sign Out")), None)
        if button:
            p.press_shell(button)
    print(tag, "signed out; still running:", repr(gone()), flush=True)
    d.call("again", timeout=700)
    time.sleep(8)
    p.until("the desktop", lambda u: p.shell_node(FILES), 90, 2)
    time.sleep(8)
