"""What a screen reader that remembers the rows is told of a new order (T3087). The reader is
libatspi with its cache on, as Orca has it: it keeps each object's children until it hears that they
changed, and is never told here to forget. A fresh question, asked of the bus itself, is the truth.

- `roworder.rotation.*`: one row of three changes its place, and one row is told of.
- `roworder.order.*`: after each change the rows remembered are in the order and at the places that a
  fresh question gives, and the rows kept from the start say the same of themselves.
- `roworder.cursor.*`: the row with the cursor moves to the end: it is never told as removed, the
  others move around it, and nothing says anew that it has the focus.
- `roworder.chosen.*`: two chosen rows change places: neither is told as removed (Charlie and Alpha, which swap).
- `roworder.focus.*`: the same with the focus itself on an item of forty turned about.
- `roworder.items.*`: forty items turned about, each told; seventy, told with one word.

    python3 packages/components/test/row_order.py   # after building test/app/rowOrder.tsx
"""
import os, subprocess, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from atspi import Client  # noqa: E402
from checks import check, failures  # noqa: E402
from driving import click, key  # noqa: E402
from kitapp import App  # noqa: E402
import gi  # noqa: E402
gi.require_version("Atspi", "2.0")
from gi.repository import Atspi, GLib  # noqa: E402

NAMES = ["Alpha", "Bravo", "Charlie"]
EVENTS = []


def assistive(on):
    subprocess.run([os.path.join(KIT, "tests", "lib", "session.sh"), "assistive", "on" if on else "off"],
                   check=True, capture_output=True, timeout=10)


def heard(event):
    word = event.type.removeprefix("object:")
    child = event.any_data
    try:
        name = (child.get_name() or "").split(" ")[0] if isinstance(child, Atspi.Accessible) else ""
    except GLib.Error:  # the app has ended
        return
    EVENTS.append((word, event.detail1, event.source, name))


def pump(seconds=1.5):
    end, context = time.time() + seconds, GLib.MainContext.default()
    while time.time() < end:
        if not context.iteration(False):
            time.sleep(0.01)


def children(acc):
    return [acc.get_child_at_index(i) for i in range(acc.get_child_count())]


def find(acc, name):
    if (acc.get_name() or "") == name:
        return acc
    for child in children(acc):
        got = find(child, name)
        if got:
            return got
    return None


def rows(acc):
    """The rows under `acc`, as remembered, in the order of the children."""
    found = []
    for child in children(acc):
        if (child.get_name() or "").startswith(tuple(NAMES)):
            found.append(child)
        else:
            found += rows(child)
    return found


def short(acc):
    return (acc.get_name() or "").split(" ")[0]


def said(found):
    return [[short(r), r.get_index_in_parent(), r.get_extents(Atspi.CoordType.WINDOW).y] for r in found]


def state(acc, which):
    return acc.get_state_set().contains(which)


def fresh(client, path, starts):
    """The names under `path`, in order, asked of the bus itself, which remembers nothing."""
    found = []
    for _, child in client.children(path):
        name = client.node(child)["name"]
        if name.startswith(starts):
            found.append(name.split(" (")[0])
        else:
            found += fresh(client, child, starts)
    return found


class Reader:
    def __init__(self):
        self.app = App(bundle=os.path.join(HERE, "app", "dist", "rowOrder.mjs"), size="1000x760")
        self.app.wait_first_frame()
        self.app.wait_sockets()
        self.app.inspect.idle(5)
        self.root = None
        end = time.time() + 15
        while not self.root and time.time() < end:
            self.root = next((c for c in children(Atspi.get_desktop(0))
                              if c and c.get_process_id() == self.app.p.pid), None)
            pump(0.3)
        self.root.set_cache_mask(Atspi.Cache.DEFAULT)
        self.client = Client(self.app.p.pid)
        pump()
        self.holders = {kind: find(self.root, label) for kind, label in
                        (("table", "Turned table"), ("list", "Turned list"))}
        self.kept = {kind: {short(r): r for r in rows(h)} for kind, h in self.holders.items()}

    def parent(self, kind):
        """The object whose children the rows are."""
        return self.kept[kind]["Alpha"].get_parent()

    def act(self, what):
        del EVENTS[:]
        what()
        self.app.inspect.idle(5)
        pump()

    def moves(self, row_names, under=None):
        """The words of children added and removed that are about the rows, of all holders or one."""
        return [(w.split(":")[-1], i, child) for w, i, source, child in EVENTS
                if w.startswith("children-changed") and child in row_names and (under is None or source == under)]

    def judge(self, name):
        for kind, label in (("table", "Turned table"), ("list", "Turned list")):
            truth = [n.split(" ")[0] for n in fresh(self.client, self.client.find(label)["path"], tuple(NAMES))]
            got = rows(self.holders[kind])
            places = said(got)
            check(f"roworder.order.{kind}.{name}",
                  [p[0] for p in places] == truth and [p[2] for p in places] == sorted(p[2] for p in places)
                  and [p[1] for p in places] == sorted(p[1] for p in places),
                  {"remembered [name, index, y]": places, "fresh": truth})
            kept = sorted(said(self.kept[kind].values()), key=lambda p: p[1])
            check(f"roworder.order.{kind}.{name}.kept", kept == places, {"kept": kept, "remembered": places})
            print(f"SEEN {name} {kind}: words={self.moves(NAMES)}", flush=True)


def each_way():
    r = Reader()
    try:
        for i, press in enumerate(["turn", "swap", "turn", "tick", "turn"]):
            before = {kind: [short(x) for x in rows(h)] for kind, h in r.holders.items()}
            r.act(lambda: r.app.action(press))
            if press == "turn":
                # One removal and one addition, of the row that went to the end.
                for kind in r.holders:
                    words = r.moves(NAMES, r.parent(kind))
                    check(f"roworder.rotation.{kind}.{i}",
                          sorted((w[0], w[2]) for w in words) == [("add", before[kind][0]), ("remove", before[kind][0])],
                          {"words": words, "before": before[kind]})
            r.judge(f"{i}-{press}")
    finally:
        r.app.stop()


def cursor(kind):
    r = Reader()
    try:
        alpha = r.kept[kind]["Alpha"]
        r.act(lambda: click(r.app, f"{kind}-alpha"))
        # The keyboard stays on the table or the list; the row with the cursor is the chosen one.
        # By inspect, so that it stays there.
        r.act(lambda: r.app.action("turn"))
        words = r.moves(NAMES, r.parent(kind))
        check(f"roworder.cursor.{kind}.never-removed",
              all(w[2] != "Alpha" for w in words) and {w[2] for w in words} == {"Bravo", "Charlie"}, words)
        anew = [e[:2] for e in EVENTS if "focus" in e[0]]
        check(f"roworder.cursor.{kind}.no-focus-anew", not anew, anew)
        check(f"roworder.cursor.{kind}.kept",
              state(alpha, Atspi.StateType.SELECTED) and not state(alpha, Atspi.StateType.DEFUNCT)
              and rows(r.holders[kind])[-1] is alpha, said(rows(r.holders[kind])))
        r.judge(f"cursor-{kind}")
        if kind == "table":
            # Two chosen rows, which the next change puts the other way round.
            click(r.app, "table-charlie")
            r.act(lambda: key("shift+Down"))
            chosen = [short(x) for x in rows(r.holders[kind]) if state(x, Atspi.StateType.SELECTED)]
            r.act(lambda: r.app.action("swap"))
            words = r.moves(NAMES, r.parent(kind))
            check("roworder.chosen.table",
                  sorted(chosen) == ["Alpha", "Charlie"] and not [w for w in words if w[0] == "remove" and w[2] in chosen],
                  {"chosen": chosen, "words": words})
            r.judge("chosen")
    finally:
        r.app.stop()


def focus():
    """The focus itself on an item that changes its place."""
    r = Reader()
    try:
        r.act(lambda: r.app.action("forty"))
        holder = find(r.root, "Items")
        first = find(holder, "Item 000")
        r.act(lambda: first.get_component_iface().grab_focus())
        had = state(first, Atspi.StateType.FOCUSED)
        r.act(lambda: r.app.action("flip"))
        words = r.moves(["Item"], holder)
        anew = [e[:2] for e in EVENTS if "focus" in e[0]]
        removed = [w for w in words if w[0] == "remove"]
        # Item 000 is the run that stays: every other one is told, and it is not.
        check("roworder.focus.never-removed", had and len(removed) == 39 and len(words) == 78, {"focused": had, "words": len(words)})
        check("roworder.focus.no-focus-anew", not anew, anew)
        check("roworder.focus.kept",
              state(first, Atspi.StateType.FOCUSED) and not state(first, Atspi.StateType.DEFUNCT)
              and children(holder)[-1] is first, {"last": short(children(holder)[-1]), "name": first.get_name()})
    finally:
        r.app.stop()


def items():
    r = Reader()
    try:
        for press, count in (("forty", 40), ("seventy", 70)):
            r.act(lambda: r.app.action(press))
            holder = find(r.root, "Items")
            path = r.client.find("Items")["path"]
            first = [x.get_name() for x in children(holder) if (x.get_name() or "").startswith("Item ")]
            r.act(lambda: r.app.action("flip"))
            got = [x.get_name() for x in children(holder) if (x.get_name() or "").startswith("Item ")]
            words = r.moves(["Item"], holder)
            truth = fresh(r.client, path, ("Item ",))
            check(f"roworder.items.{count}.order", len(first) == count and got == truth == first[::-1],
                  {"remembered": got[:5], "fresh": truth[:5], "items": len(got)})
            adds = [w for w in words if w[0] == "add"]
            if count == 40:
                ok = len(adds) == count - 1 and len(words) == 2 * (count - 1) and all(a[1] >= 0 for a in adds)
            else:
                ok = len(words) == 1 and len(adds) == 1 and adds[0][1] == -1
            check(f"roworder.items.{count}.words", ok, {"words": len(words), "first": words[:4]})
    finally:
        r.app.stop()


assistive(True)
try:
    Atspi.init()
    listener = Atspi.EventListener.new(heard)
    for kind in ("object:children-changed", "object:property-change", "object:state-changed",
                 "object:active-descendant-changed", "focus:"):
        listener.register(kind)
    each_way()
    cursor("table")
    cursor("list")
    focus()
    items()
finally:
    assistive(False)
sys.exit(len(failures))
