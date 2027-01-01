"""What the steps share: a person's view of Files' windows and the disk."""
import json
import time
import traceback

TILE = "dock-folder-downloads"
FILES = "dock-com.rougeos.Files"
RESULTS = []


class Lost(Exception):
    """A file is gone or changed: nothing more is done."""


class Person:
    def __init__(self, d):
        self.d = d
        self.u = None

    # -- reading
    def ui(self):
        u = self.d.ui()
        ws = sorted((w for w in u["windows"] if w["app_id"] == "com.rougeos.Files"), key=lambda w: w["id"])
        trees = [(r, u["files"].get(r["placement"])) for r in u["rows"]]
        trees = [(r, t) for r, t in trees if t is not None]
        u["wins"] = [{**w, "row": r, "nodes": t} for w, (r, t) in zip(ws, trees)]
        u["counts"] = (len(ws), len(trees))
        self.u = u
        return u

    def until(self, what, right, seconds=20, every=0.5):
        end = time.monotonic() + seconds
        while True:
            u = self.ui()
            try:
                if right(u):
                    return u
            except (KeyError, IndexError, TypeError, StopIteration):
                pass
            if time.monotonic() > end:
                self.dump(what)
                raise TimeoutError(what)
            time.sleep(every)

    @staticmethod
    def front(u):
        return next(w for w in u["wins"] if w["focused"])

    @staticmethod
    def back(u):
        return next(w for w in u["wins"] if not w["focused"])

    @staticmethod
    def node(win, nid):
        return next((n for n in win["nodes"] if n[0] == nid), None)

    @staticmethod
    def row(win, name):
        """The row, icon or column entry of NAME."""
        for n in win["nodes"]:
            i = n[0] or ""
            if i.startswith(("files-table-", "files-icons-", "files-columns-")) and i.endswith("-" + name) \
                    and n[1] not in ("group",):
                return n
        return None

    @classmethod
    def names(cls, win, among):
        return [x for x in among if cls.row(win, x)]

    @classmethod
    def selected(cls, win):
        out = []
        for n in win["nodes"]:
            if (n[0] or "").startswith(("files-table-", "files-icons-", "files-columns-")) and "selected" in (n[4] or []):
                out.append(n[0].split("-", 2)[2])
        return out

    @staticmethod
    def texts(nodes):
        return [n[2] for n in nodes if n[2]]

    def dialog(self, win):
        """The words of the window's dialog, if it has one."""
        for n in win["nodes"]:
            if n[1] in ("dialog", "alertdialog"):
                return [x[2] for x in win["nodes"] if x[2] and x[0] and n[0] and x[0].startswith(n[0])] or [n[2]]
        return None

    def dump(self, what):
        print(f"---- dump: {what}")
        u = self.u
        print("windows", json.dumps(u["windows"]), "errors", u["errors"])
        print("rows", json.dumps(u["rows"]))
        for w in u["wins"]:
            for n in w["nodes"]:
                if (n[2] or n[4]) and n[1] not in ("image",):
                    print("F", w["id"], json.dumps([n[0], n[1], n[2], n[3], n[4]]))
        for n in u["shell"] or []:
            if n[1] in ("menuitem", "menu", "dialog", "alertdialog", "tooltip"):
                print("S", json.dumps(n))

    # -- acting
    def centre(self, win, n, dx=None):
        x, y, w, h = n[3]
        return win["x"] + x + (min(dx, w / 2) if dx else w / 2), win["y"] + y + h / 2

    def press(self, win, nid, button="left", count=1, dx=None):
        n = self.node(win, nid)
        if n is None:
            self.dump(nid)
            raise LookupError(nid)
        self.d.click(*self.centre(win, n, dx), button=button, count=count)

    def pick(self, win, name, button="left", count=1, hold=None):
        n = self.row(win, name)
        if n is None:
            self.dump(name)
            raise LookupError(name)
        at = self.centre(win, n, 60 if "table" in n[0] or "columns" in n[0] else None)
        if hold:
            self.d.events(self.d.key_events(hold)[:1], 0.1)
        self.d.click(*at, button=button, count=count)
        if hold:
            self.d.events(self.d.key_events(hold)[1:], 0.1)
        time.sleep(0.7)

    def shell_node(self, nid):
        return next((n for n in self.u["shell"] or [] if n[0] == nid), None)

    def dock_point(self, n):
        x, y, w, h = n[3]
        top = self.u["usable"][1] + self.u["usable"][3] - 28
        return x + w / 2, top + y + min(h, w) / 2

    def menu_items(self, u):
        """Every menu item on the screen: [(where, id, text, bounds, states, point)]."""
        out = []
        for w in u["wins"]:
            for n in w["nodes"]:
                if n[1].startswith("menuitem"):
                    out.append(("window", n[0], n[2], n[3], n[4] or [], self.centre(w, n)))
        for n in u["shell"] or []:
            if n[1].startswith("menuitem"):
                x, y, w, h = n[3]
                out.append(("shell", n[0], n[2], n[3], n[4] or [], (x + w / 2, y + h / 2)))
        return out

    def menu(self, title, item, press=True):
        """Opens the menu bar's TITLE and presses ITEM. Returns (listed items, whether pressed)."""
        u = self.ui()
        bar = next(n for n in u["shell"] if (n[0] or "").startswith("menu-bar-app-menu-") and n[2] == title)
        x, y, w, h = bar[3]
        self.d.click(x + w / 2, y + h / 2)
        u = self.until(f"menu {title}", lambda u: any((m[2] or "").startswith(item) for m in self.menu_items(u)), 10)
        items = self.menu_items(u)
        found = next(m for m in items if (m[2] or "").startswith(item))
        off = "disabled" in found[4]
        if press and not off:
            self.d.click(*found[5])
        else:
            self.d.key("esc")
        time.sleep(0.8)
        return [(m[2], "disabled" in m[4]) for m in items], not off

    def close_all(self):
        for _ in range(5):
            u = self.ui()
            if not u["wins"]:
                return
            if not any(w["focused"] for w in u["wins"]):
                w = u["wins"][-1]
                self.d.click(w["x"] + 300, w["y"] + 10)
                time.sleep(1)
            self.d.key("esc")
            time.sleep(0.5)
            self.d.key("ctrl+w")
            time.sleep(1.5)

    def open_files(self):
        self.close_all()
        u = self.until("dock", lambda u: self.shell_node(FILES))
        self.d.click(*self.dock_point(self.shell_node(FILES)))
        return self.until("a Files window", lambda u: u["wins"] and self.row(self.front(u), "Documents"), 40)

    def sidebar(self, name):
        u = self.ui()
        self.press(self.front(u), "files-sidebar-" + name)
        time.sleep(1.2)
        return self.ui()


# -- the disk

def entry(disk, path):
    return disk["home"].get(path)


def payload(disk):
    return {k: v for k, v in disk["trash"].items() if k.startswith("files/")}


def records(disk):
    return {k: v for k, v in disk["trash"].items() if k.startswith("info/")}


def same(a, b, moved=False):
    """The same file: identity, contents, mode and time; a folder's own time moves with its children."""
    keys = ["ino", "mode", "uid"] + (["sha"] if "sha" in a else []) + ["mtime"]
    return a is not None and b is not None and all(a.get(k) == b.get(k) for k in keys)


def everything(disk, before):
    """Every file of `before` still exists somewhere with its identity and contents."""
    now = {v["ino"]: v for part in ("home", "trash") for v in disk[part].values()}
    gone = [p for p, v in before["home"].items() if "sha" in v and (v["ino"] not in now or now[v["ino"]].get("sha") != v["sha"])]
    if gone:
        raise Lost(f"files lost or changed: {gone}")
    return True


def verdict(step, good, **facts):
    RESULTS.append((step, bool(good)))
    print(f"STEP {'PASS' if good else 'FAIL'} {step} {json.dumps(facts, default=str)}", flush=True)
    return bool(good)


def moved_to_trash(before, after, path, name):
    """PATH left Home; the Trash has exactly one more payload, the same file, and its record."""
    new = {k: v for k, v in payload(after).items() if k not in payload(before)}
    rec = {k: v for k, v in records(after).items() if k not in records(before)}
    tops = {k: v for k, v in new.items() if k.count("/") == 1}
    top = next(iter(tops.values()), None)
    good = (entry(after, path) is None and len(tops) == 1 and len(rec) == 1
            and same(entry(before, path), top) and name in next(iter(rec.values())).get("text", ""))
    return good, {"payload": list(tops), "record": [v.get("text") for v in rec.values()], "left": entry(after, path) is None,
                  "same": same(entry(before, path), top)}


def restored(before, after, path):
    return same(entry(before, path), entry(after, path)) and payload(after) == payload(before) and records(after) == records(before)


def part(p, name, fn):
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
            p.d.key("esc")
            time.sleep(1)
            p.d.key("esc")
        except Exception:  # noqa: BLE001
            traceback.print_exc()


def summary():
    bad = [s for s, ok in RESULTS if not ok]
    print(f"SUMMARY {len(RESULTS) - len(bad)} passed, {len(bad)} failed: {bad}")


# -- several items (image 38)

import re
from urllib.parse import unquote

PREFIX = re.compile(r"^files-(?:table|icons|columns-\d+)-(?!empty$)(.+)$", re.S)


def row_name(n):
    m = PREFIX.match(n[0] or "")
    return m.group(1) if m and n[1] != "group" else None


class Several(Person):
    @staticmethod
    def row(win, name):
        return next((n for n in win["nodes"] if row_name(n) == name), None)

    @classmethod
    def selected(cls, win):
        return [row_name(n) for n in win["nodes"] if row_name(n) and row_name(n) != "header" and "selected" in (n[4] or [])]

    def win(self):
        return self.front(self.ui())

    def said_count(self, win):
        for t in self.texts(win["nodes"]):
            m = re.search(r"(\d+) items? selected", str(t))
            if m:
                return int(m.group(1))
        return 0

    def stands(self, win):
        """What a person sees of the list: the rows wholly in the window, and what is selected."""
        seen = [row_name(n) for n in win["nodes"] if row_name(n) and row_name(n) not in ("header", "list") and n[3] and n[3][1] >= 0 and n[3][1] + n[3][3] <= win["height"]]
        count = next((str(t) for t in self.texts(win["nodes"]) if re.search(r"\d+ items?\b", str(t))), None)
        return {"first": seen[:1], "last": seen[-1:], "shown": len(seen), "selected": self.selected(win)[:6],
                "subtitle": count}

    def wheel(self, win, clicks, x=None, y=None):
        x = win["x"] + (x or win["width"] // 2)
        y = win["y"] + (y or win["height"] // 2)
        self.d.events([self.d.pointer(x, y)], 0.2)
        button = "wheel-down" if clicks > 0 else "wheel-up"
        for _ in range(abs(clicks)):
            self.d.events([[{"type": "btn", "data": {"down": True, "button": button}}],
                           [{"type": "btn", "data": {"down": False, "button": button}}]], 0.05)
        time.sleep(0.8)

    def view(self, name, at_least):
        self.press(self.win(), "files-toolbar-view-" + name)
        time.sleep(1.5)
        kind = "table" if name == "list" else name
        return self.until("view " + name, lambda u: any(f"files-{kind}" in (n[0] or "") and row_name(n) == at_least
                                                          for n in self.front(u)["nodes"]))

    def folder(self, name, first, view="list"):
        """Documents/NAME in a window, in VIEW."""
        u = self.ui()
        if not u["wins"]:
            self.open_files()
        self.press(self.win(), "files-toolbar-view-list")
        time.sleep(0.8)
        self.sidebar("Documents")
        self.until(name, lambda u: self.row(self.front(u), name))
        self.pick(self.win(), name, count=2)
        self.until(first, lambda u: self.row(self.front(u), first))
        if view != "list":
            self.view(view, first)


def subtree(part, path):
    """PATH and what is in it, by the name below PATH."""
    return {k[len(path):]: v for k, v in part.items() if k == path or k.startswith(path + "/")}


def moved_all(before, after, folder, names):
    """Each of NAMES left Home and is in the Trash as the same tree, with one record; nothing else changed."""
    bad = []
    tops = {v["ino"]: k for k, v in after["trash"].items() if k.startswith("files/") and k.count("/") == 1}
    for n in names:
        path = f"{folder}/{n}"
        if path in after["home"]:
            bad.append(f"still in the folder: {n!r}")
            continue
        key = tops.get(before["home"][path]["ino"])
        if not key or subtree(after["trash"], key) != subtree(before["home"], path):
            bad.append(f"not the same in Trash: {n!r}")
    new = [v for k, v in records(after).items() if k not in records(before)]
    paths = sorted(unquote(l[5:]) for v in new for l in v.get("text", "").splitlines() if l.startswith("Path="))
    if paths != sorted(f"{folder}/{n}" for n in names):
        bad.append(f"records: {len(new)} for {len(names)}: {paths[:6]}")
    gone = {p for n in names for p in (f"{folder}/{n}",)}
    rest = lambda d: {k: v for k, v in d["home"].items() if k != folder and not any(k == g or k.startswith(g + "/") for g in gone)}
    if rest(before) != rest(after):
        bad.append("something else in Home changed")
    return bad


def diff(before, after, folder):
    """What differs from BEFORE. The folder that the items left and came back to has a new time of its own."""
    bad = []
    for part_ in ("home", "trash"):
        a, b = before[part_], after[part_]
        for k in sorted(set(a) | set(b)):
            x, y = a.get(k), b.get(k)
            if x and y and (k == folder or part_ == "trash" and k in ("files", "info")):
                x, y = {**x, "mtime": 0}, {**y, "mtime": 0}
            if x != y:
                bad.append((part_, k, x and {i: x[i] for i in x if i != "text"}, y and {i: y[i] for i in y if i != "text"}))
    return bad
