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


def hover():
    p.open_files()
    u = p.ui()
    dump_bar(u, "files")
    things = bar_things(u)
    left = [t for t in things if t[2][0] < 640]
    right = [t for t in things if t[2][0] >= 640]
    print("left", [(t[0], t[1]) for t in left], flush=True)
    print("right", [(t[0], t[1]) for t in right], flush=True)

    def now():
        return open_menu(p.ui())

    def shut():
        d.key("esc")
        time.sleep(1)
        move(640, 500)
        time.sleep(0.5)

    # What each opens by a press.
    own = {}
    for t in left + right:
        d.click(*t[2])
        time.sleep(1.5)
        own[t[2]] = now()
        d.shot(f"press-{len(own)}")
        print("press", t[1], t[0], own[t[2]][:12], flush=True)
        shut()
    idle = now()
    # With no menu open, hovering opens nothing.
    for t in left + right:
        move(*t[2])
        time.sleep(0.8)
        verdict(f"T3007 no menu open: pointing at {t[1]} opens nothing", now() == idle, got=now()[:6])
    # From each left one's menu, over all the other left ones, both ways.
    for start in (left[0], left[1], left[-1]):
        shut()
        d.click(*start[2])
        time.sleep(1.2)
        at = start[2]
        for t in left[::-1] + left:
            glide(at, t[2])
            at = t[2]
            got = now()
            good = got == own[t[2]]
            verdict(f"T3007 menu opened at {start[1]}: pointer on {t[1]} shows {t[1]}'s menu", good, got=got[:6], want=own[t[2]][:6])
            if not good:
                d.shot("hover-wrong")
        d.shot("hover-end")
        # To the icons on the right: nothing opens there.
        before = now()
        for t in right:
            move(*t[2])
            time.sleep(0.9)
            got = now()
            verdict(f"T3007 left menu open: pointing at {t[1]} on the right opens nothing there", got == before or got == idle, got=got[:6], want=before[:6])
        d.shot("hover-right")
        shut()
    # From each icon on the right, over the others and the left side.
    for i, start in enumerate(right):
        shut()
        d.click(*start[2])
        time.sleep(1.5)
        before = now()
        if not before or before == idle:
            continue
        for t in right[:i] + right[i + 1:] + left:
            move(*t[2])
            time.sleep(0.7)
            got = now()
            verdict(f"T3007 {start[1]}'s card open: pointing at {t[1]} changes nothing", got == before, got=got[:6], want=before[:6])
        d.shot(f"right-open-{i}")
    shut()


def preview_docs(count, how):
    def run():
        d.sh("test -f Downloads/a.png || python3 -c \"import struct,zlib\nfor n,c in (('a',(0,255,255)),('b',(255,128,0))):\n w,h=200,150\n part=lambda n,d: struct.pack('>I',len(d))+n+d+struct.pack('>I',zlib.crc32(n+d))\n open('Downloads/'+n+'.png','wb').write(b'\\\\x89PNG\\\\r\\\\n\\\\x1a\\\\n'+part(b'IHDR',struct.pack('>IIBBBBB',w,h,8,2,0,0,0))+part(b'IDAT',zlib.compress((b'\\\\0'+bytes(c)*w)*h))+part(b'IEND',b''))\"; ls Downloads")
        time.sleep(2)
        for name in ("a.png", "b.png")[:count]:
            before = len(windows(p.ui(), PREVIEW))
            p.tile()
            n = next(n for n in p.u["shell"] if (n[0] or "").startswith(TILE + "-card-item-") and str(n[2]).startswith(name[:-4]))
            x, y, w, h = n[3]
            d.click(x + w / 2, p.u["usable"][1] + p.u["usable"][3] - 28 + y + h / 2)
            end = time.monotonic() + 45
            while time.monotonic() < end and len(windows(p.ui(), PREVIEW)) <= before:
                time.sleep(1)
            time.sleep(5)
        u = p.ui()
        have = [w["title"] for w in windows(u, PREVIEW)]
        left = [t[1] for t in bar_things(u) if t[2][0] < 640]
        d.shot(f"preview-{count}-{how}")
        verdict(f"T3061 {count} document window(s) of Preview are open", len(have) == count, windows=have, bar=left)
        verdict("T3030 Preview: the name is once in the bar", left.count("Preview") == 1, left=left)
        if how == "key":
            d.key("ctrl+q")
        else:
            t = next(t for t in bar_things(u) if t[1] == "Preview")
            d.click(*t[2])
            time.sleep(1.5)
            items = p.menu_items(p.ui())
            print("preview name menu", [(m[2], m[4]) for m in items], flush=True)
            d.click(*next(m for m in items if str(m[2]).startswith("Quit"))[5])
        ok = gone([PREVIEW])
        d.shot(f"preview-{count}-{how}-after")
        verdict(f"T3061 Preview, {count} window(s): quit by {how}", ok, windows=ids(), procs=d.call("root", "pgrep -u g38 -af rougeos.Preview | head -3 | cut -c1-80; true")["out"])
        if not ok:
            end_app([PREVIEW])
    part(p, f"preview {count} {how}", run)


try:
    part(p, "hover", hover)
    p.close_all()
    for name in ("Notes", "Settings", "Task Manager", "Terminal", "Software"):
        name_once(name)
    name_once("Files")
    for count, how in ((1, "key"), (2, "key"), (1, "menu"), (2, "menu")):
        preview_docs(count, how)
finally:
    summary()
