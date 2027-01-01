"""What a screen reader is told of rows put in another order (T3075).

    python3 packages/components/test/row_order.py   # after building test/app/rowOrder.tsx
"""
import json, os, re, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from atspi import Client  # noqa: E402
from kitapp import App  # noqa: E402
from checks import check, failures  # noqa: E402

NAMES = ["Alpha", "Bravo", "Charlie"]
OUT = os.environ.get("KIT_JOB_FILES") or os.path.join(KIT, "tests", "results")


def extents(c, path):
    return [int(x) for x in re.findall(r"-?\d+", c.call(path, "org.a11y.atspi.Component.GetExtents", "1"))]


def rows_of(c, holder):
    """The rows under `holder` as a client is told them, in the order of its children: (name, y, said)."""
    found = []

    def go(path):
        n = c.node(path)
        name = next((x for x in NAMES if n["name"].startswith(x)), None)
        if name:
            ext = extents(c, path)
            found.append((name, ext[1] if len(ext) > 1 else None, n["role"], path.rsplit("/", 1)[-1], n["name"]))
            return
        for _, p in c.children(path):
            go(p)

    go(holder)
    return found


def own(node, found):
    """The rows of our own dump of the tree, depth-first: (role, id, label, y)."""
    if node.get("role") in ("row", "listitem", "option", "list-item", "table-row"):
        found.append((node.get("role"), node.get("id"), node.get("label"), node["bounds"][1]))
    for child in node.get("children", []):
        own(child, found)
    return found


def read(a, c, label):
    ours = own(a.tree(), [])
    told = {}
    for kind, holder in (("table", "Turned table"), ("list", "Turned list")):
        h = c.find(holder)
        told[kind] = rows_of(c, h["path"]) if h else None
    print(f"SEEN {label}: ours={json.dumps(ours)}", flush=True)
    for kind, r in told.items():
        print(f"SEEN {label}: {kind}={json.dumps(r)}", flush=True)
    return told


def judge(name, told, want):
    for kind, rows in told.items():
        names = [r[0] for r in rows or []]
        ys = [r[1] for r in rows or []]
        check(f"roworder.{name}.{kind}.order", names == want, {"tree": names, "drawn": want})
        check(f"roworder.{name}.{kind}.places", bool(ys) and names == want and ys == sorted(ys), {"rows": rows, "drawn": want})


def selected(c, holder):
    """The names of the rows that a client is told are selected (state 23)."""
    out = []

    def go(path):
        n = c.node(path)
        name = next((x for x in NAMES if n["name"].startswith(x)), None)
        if name:
            if 23 in n["states"]:
                out.append(name)
            return
        for _, p in c.children(path):
            go(p)

    go(holder)
    return out


def by_action():
    """A row kept from before a change of order, pressed through the bus's own action."""
    a = App(bundle=os.path.join(HERE, "app", "dist", "rowOrder.mjs"), size="700x400")
    try:
        a.wait_first_frame()
        a.wait_sockets()
        a.inspect.idle(5)
        c = Client(a.p.pid)
        time.sleep(1.0)
        for kind, label in (("table", "Turned table"), ("list", "Turned list")):
            holder = c.find(label)["path"]
            kept = {}

            def go(path):
                n = c.node(path)
                name = next((x for x in NAMES if n["name"].startswith(x)), None)
                if name:
                    kept[name] = (path, n["ifaces"], n["role"])
                    return
                for _, p in c.children(path):
                    go(p)

            go(holder)
            print(f"SEEN action {kind}: kept={json.dumps(kept)}", flush=True)
            for i, name in enumerate(["Bravo", "Charlie", "Alpha", "Bravo", "Charlie", "Alpha"]):
                before = {r[0]: r[1] for r in rows_of(c, holder)}
                a.action("turn")
                a.inspect.idle(5)
                time.sleep(1.0)
                after = {r[0]: r[1] for r in rows_of(c, holder)}
                said = c.call(kept[name][0], "org.a11y.atspi.Action.DoAction", "0")
                a.inspect.idle(5)
                time.sleep(1.0)
                got = selected(c, holder)
                check(f"roworder.action.{kind}.{i}-{name}", got == [name] and before[name] != after[name],
                      {"asked": name, "selected": got, "reply": said, "place before": before[name], "after": after[name]})
    finally:
        a.stop()


def run(listens, presses):
    mode = "listening" if listens else "afterwards"
    a = App(bundle=os.path.join(HERE, "app", "dist", "rowOrder.mjs"), size="700x400")
    try:
        a.wait_first_frame()
        a.wait_sockets()
        a.inspect.idle(5)
        c = Client(a.p.pid) if listens else None
        time.sleep(1.0)
        want = list(NAMES)
        if c:
            judge(f"{mode}.start", read(a, c, f"{mode} start"), want)
        events = c.events().__enter__() if c else None
        for i, press in enumerate(presses):
            if press in ("turn", "both"):
                want = want[1:] + want[:1]
            if press in ("swap", "busy"):
                want = [want[0], want[2], want[1]]
            a.action(press)
            a.inspect.idle(5)
            at = f"{mode}.{i}-{press}"
            if c:
                judge(f"{at}.now", read(a, c, f"{at}.now"), want)
            time.sleep(2.0)
            a.inspect.snapshot(os.path.join(OUT, f"roworder-{at}.png"))
            if c:
                judge(f"{at}.later", read(a, c, f"{at}.later"), want)
        if not c:
            c = Client(a.p.pid)
            time.sleep(1.0)
            judge(f"{mode}.end", read(a, c, f"{mode} end"), want)
        else:
            events.__exit__(None, None, None)
            for line in events.lines:
                print("EVENT", line[:260], flush=True)
    finally:
        a.stop()


def asked(listens):
    """The rows change places while a question is open over them."""
    mode = "listening" if listens else "afterwards"
    a = App(bundle=os.path.join(HERE, "app", "dist", "rowOrder.mjs"), size="700x400")
    try:
        a.wait_first_frame()
        a.wait_sockets()
        a.inspect.idle(5)
        c = Client(a.p.pid) if listens else None
        time.sleep(1.0)
        want = list(NAMES)
        for i in range(3):
            a.action("ask")
            time.sleep(2.0)
            want = [want[0], want[2], want[1]]
            a.inspect.snapshot(os.path.join(OUT, f"roworder-{mode}.asked{i}-open.png"))
            print(f"SEEN {mode}.asked{i} open: ours={json.dumps(own(a.tree(), []))}", flush=True)
            a.action("question-cancel")
            a.inspect.idle(5)
            time.sleep(1.5)
            a.inspect.snapshot(os.path.join(OUT, f"roworder-{mode}.asked{i}-closed.png"))
            if not c:
                c = Client(a.p.pid)
                time.sleep(1.0)
            judge(f"{mode}.asked{i}", read(a, c, f"{mode}.asked{i}"), want)
    finally:
        a.stop()


os.makedirs(OUT, exist_ok=True)
by_action()
if os.environ.get("ONLY_ACTION"):
    sys.exit(len(failures))
for listens in (True, False):
    asked(listens)
for listens in (True, False):
    for presses in (["turn"], ["swap"], ["swap", "swap", "swap"], ["busy", "busy"], ["turn", "turn"], ["both", "both"]):
        print(f"== {listens} {presses}", flush=True)
        run(listens, presses)
sys.exit(len(failures))
