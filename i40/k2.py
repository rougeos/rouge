"""Image 41, the desktop's four lines that need no network: T3007 (the bar follows the pointer),
T3030 and T3061 (one name in the bar, Control-Q and Quit under the name)."""
import json
import os
import sys
import time

sys.path.insert(0, os.path.join(os.getcwd(), "i40") if os.path.isdir("i40") else os.path.dirname(os.path.abspath(__file__)))
from head import *  # noqa: E402,F401,F403

d = D  # noqa: F821
p = begin(d, OUT)  # noqa: F821


def move(x, y):
    d.events([d.pointer(x, y)], 0.15)


def glide(a, b, n=6):
    for i in range(1, n + 1):
        d.events([d.pointer(a[0] + (b[0] - a[0]) * i / n, a[1] + (b[1] - a[1]) * i / n)], 0.04)
    time.sleep(0.9)


def surfaces_of(u):
    out = {}
    for n in u["shell"] or []:
        out.setdefault(n[5], []).append(n)
    return out


def bar_surface(u):
    return next(ns for ns in surfaces_of(u).values() if any((n[0] or "").startswith("menu-bar-") for n in ns))


def bar_things(u):
    """What can be pointed at in the bar, left to right: (id, label, centre)."""
    out = []
    for n in bar_surface(u):
        if n[3] and n[3][1] < 28 and n[3][3] <= 32 and n[3][2] < 300 and n[1] in ("button", "menuitem"):
            x, y, w, h = n[3]
            out.append((n[0], n[2], (x + w / 2, y + h / 2)))
    return sorted(out, key=lambda t: t[2][0])


def open_menu(u):
    """What is drawn under the bar: the labels of the open menu or card."""
    out = []
    for n in u["shell"] or []:
        if (n[0] or "").startswith("dock"):
            continue
        if n[3] and 28 <= n[3][1] < 640 and n[2] and (n[1].startswith("menuitem") or n[1] in ("menu", "dialog", "button", "switch", "slider", "heading", "checkbox")):
            out.append(str(n[2]))
    return tuple(out)


def dump_bar(u, tag):
    for n in bar_surface(u):
        print("BAR", tag, json.dumps(n[:5], ensure_ascii=False), flush=True)


def ids():
    return [(w["app_id"], w["title"], w["focused"]) for w in p.ui()["windows"]]


def launch(name):
    known = {w["app_id"] for w in p.ui()["windows"]}
    d.key("meta_l+spc")
    time.sleep(1.5)
    d.type(name.lower())
    time.sleep(2)
    d.key("ret")
    end = time.monotonic() + 60
    while time.monotonic() < end and not [w for w in p.ui()["windows"] if w["app_id"] not in known]:
        time.sleep(1)
    time.sleep(6)
    new = sorted({w["app_id"] for w in p.ui()["windows"] if w["app_id"] not in known})
    if not new:
        d.shot("no-window-" + name.replace(" ", "-"))
        raise LookupError(name + " did not open")
    return new


def gone(apps, seconds=12):
    end = time.monotonic() + seconds
    while time.monotonic() < end:
        time.sleep(2)
        if not [w for w in ids() if w[0] in apps]:
            return True
    return False


def end_app(apps):
    for a in apps:
        d.call("root", f"systemctl --user -M g38@ stop 'app-{a}*' 2>&1; flatpak ps >/dev/null 2>&1; true")
    time.sleep(3)


def titles():
    u = p.ui()
    return [t[1] for t in bar_things(u) if t[2][0] < 640]


def name_once(name):
    def run():
        new = launch(name)
        u = p.ui()
        dump_bar(u, name)
        d.shot("bar-" + name.replace(" ", "-"))
        left = [t[1] for t in bar_things(u) if t[2][0] < 640]
        verdict(f"T3030 {name}: the name is once in the bar", left.count(name) == 1, left=left)
        d.key("ctrl+q")
        ok = gone(new)
        d.shot("ctrlq-" + name.replace(" ", "-"))
        verdict(f"T3030 {name}: Control-Q quits it", ok, windows=ids())
        if not ok:
            end_app(new)
        new = launch(name)
        u = p.ui()
        t = next(t for t in bar_things(u) if t[1] == name)
        d.click(*t[2])
        time.sleep(1.5)
        u = p.ui()
        d.shot("menu-" + name.replace(" ", "-"))
        items = p.menu_items(u)
        print("name menu", name, [(m[2], m[4]) for m in items], flush=True)
        q = next((m for m in items if str(m[2]).startswith("Quit")), None)
        if q:
            d.click(*q[5])
        ok = bool(q) and gone(new)
        verdict(f"T3030 {name}: Quit under its name quits it", ok, item=q and q[2], windows=ids())
        if not ok:
            d.key("esc")
            end_app(new)
    part(p, "name-once " + name, run)



def terminal():
    new = launch("Terminal")
    d.key("ctrl+q")
    ok = gone(new)
    verdict("note Terminal: Control-Q does not quit it (kept for the shell)", not ok, windows=ids())
    d.key("ctrl+shift+q")
    ok = gone(new)
    d.shot("terminal-ctrl-shift-q")
    verdict("T3030 Terminal: Control-Shift-Q quits it", ok, windows=ids())
    new = launch("Terminal")
    u = p.ui()
    t = next(t for t in bar_things(u) if t[1] == "Terminal")
    d.click(*t[2])
    time.sleep(1.5)
    items = p.menu_items(p.ui())
    d.shot("menu-Terminal")
    print("name menu Terminal", [(m[2], m[4]) for m in items], flush=True)
    d.click(*next(m for m in items if str(m[2]).startswith("Quit"))[5])
    ok = gone(new)
    verdict("T3030 Terminal: Quit under its name quits it", ok, windows=ids())


try:
    part(p, "terminal", terminal)
finally:
    summary()
