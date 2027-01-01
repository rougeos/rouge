"""What a screen reader that remembers the rows is told after a new order (T3087): libatspi with its
own cache, as Orca has it, listening, and never told to forget.

    python3 packages/components/test/row_order_cache.py   # after building test/app/rowOrder.tsx
"""
import json, os, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from atspi import Client  # noqa: E402
from kitapp import App  # noqa: E402
import gi  # noqa: E402
gi.require_version("Atspi", "2.0")
from gi.repository import Atspi, GLib  # noqa: E402

NAMES = ["Alpha", "Bravo", "Charlie"]
EVENTS = []


def pump(seconds):
    end, context = time.time() + seconds, GLib.MainContext.default()
    while time.time() < end:
        if not context.iteration(False):
            time.sleep(0.01)


def find(acc, name):
    if (acc.get_name() or "") == name:
        return acc
    for i in range(acc.get_child_count()):
        got = find(acc.get_child_at_index(i), name)
        if got:
            return got
    return None


def rows(acc, path=()):
    """The rows as remembered, in the order of the children: name, index at each level, y."""
    name = acc.get_name() or ""
    if path and any(name.startswith(x) for x in NAMES):
        box = acc.get_extents(Atspi.CoordType.WINDOW)
        return [(name.split()[0], name, [i for i, _ in path], box.y, acc)]
    found = []
    for i in range(acc.get_child_count()):
        child = acc.get_child_at_index(i)
        found += rows(child, path + ((i, acc),))
    return found


def show(found):
    return [[r[0], r[1], r[2][-2:], r[3]] for r in found]


def fresh(client, holder):
    """The same, asked of the bus itself, which remembers nothing."""
    found = []

    def go(path):
        n = client.node(path)
        if any(n["name"].startswith(x) for x in NAMES):
            ext = client.call(path, "org.a11y.atspi.Component.GetExtents", "1")
            found.append([n["name"].split()[0], n["name"], ext])
            return
        for _, p in client.children(path):
            go(p)

    go(client.find(holder)["path"])
    return found


a = App(bundle=os.path.join(HERE, "app", "dist", "rowOrder.mjs"), size="700x400")
try:
    a.wait_first_frame()
    a.wait_sockets()
    a.inspect.idle(5)
    Atspi.init()
    listener = Atspi.EventListener.new(lambda e: EVENTS.append(f"{e.type} {e.detail1} '{e.source.get_name()}'"))
    for kind in ("object:children-changed", "object:property-change", "object:state-changed", "object:bounds-changed",
                 "object:visible-data-changed", "object:selection-changed", "object:row-reordered", "object:model-changed"):
        listener.register(kind)
    app = None
    end = time.time() + 15
    while not app and time.time() < end:
        desktop = Atspi.get_desktop(0)
        app = next((c for c in (desktop.get_child_at_index(i) for i in range(desktop.get_child_count()))
                    if c and c.get_process_id() == a.p.pid), None)
        pump(0.3)
    client = Client(a.p.pid)
    # libatspi keeps nothing for a script that does not run its main loop unless it is asked to;
    # Orca keeps. The tick at the end shows that it does here: old names until the signals are read.
    app.set_cache_mask(Atspi.Cache.ALL if os.environ.get("MASK") == "all" else Atspi.Cache.DEFAULT)
    pump(1.0)
    holders = {label: find(app, label) for label in ("Turned table", "Turned list")}
    kept = {label: rows(h) for label, h in holders.items()}
    for label, r in kept.items():
        print(f"SEEN start {label}: {json.dumps(show(r))}", flush=True)
    for step, press in enumerate(["turn", "swap", "turn", "tick"]):
        del EVENTS[:]
        a.action(press)
        a.inspect.idle(5)
        time.sleep(0.5)
        # Before the signals are handled: old here shows that the cache is in use at all.
        early = {label: show(rows(h)) for label, h in holders.items()}
        pump(2.0)
        for label, h in holders.items():
            cached = rows(h)
            again = [[r[0], r[4].get_index_in_parent(), r[4].get_parent().get_index_in_parent(),
                      r[4].get_extents(Atspi.CoordType.WINDOW).y] for r in kept[label]]
            print(f"SEEN {step}-{press} {label}: before-signals={json.dumps(early[label])}", flush=True)
            print(f"SEEN {step}-{press} {label}: remembered={json.dumps(show(cached))}", flush=True)
            print(f"SEEN {step}-{press} {label}: rows-kept-from-start [name,index,parent's index,y]={json.dumps(again)}", flush=True)
            print(f"SEEN {step}-{press} {label}: fresh={json.dumps(fresh(client, label))}", flush=True)
        print(f"SEEN {step}-{press} events={json.dumps(EVENTS[:40])} of {len(EVENTS)}", flush=True)
finally:
    a.stop()
