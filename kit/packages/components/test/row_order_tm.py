"""Throwaway (T3075): where the rows of the real Task Manager are said to be, against their readings."""
import json, os, re, subprocess, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from atspi import Client  # noqa: E402
from kitapp import App, centre, pointer  # noqa: E402
from driving import click, key  # noqa: E402

OUT = os.environ.get("KIT_JOB_FILES") or os.path.join(KIT, "tests", "results")


def rows(node, found):
    if str(node.get("id", "")).startswith("taskManager-table-") and node.get("role") == "row" and "header" not in node["id"]:
        found.append((node["id"].rsplit("-", 1)[-1], node["bounds"][1], node.get("label")))
    for child in node.get("children", []):
        rows(child, found)
    return found


def bus(c, path, found):
    n = c.node(path)
    if re.match(r"(Monitor|Notes|Files)", n["name"]) and n["role"] not in ("frame", "application"):
        ext = [int(x) for x in re.findall(r"-?\d+", c.call(path, "org.a11y.atspi.Component.GetExtents", "1"))]
        if len(ext) == 4:
            found.append((n["name"].split()[0], ext[1], n["name"]))
            return found
    for _, p in c.children(path):
        bus(c, p, found)
    return found


def cpu(label):
    m = re.search(r"([\d.]+)%", label or "")
    return float(m.group(1)) if m else -1.0


def wrong(r):
    by_y = sorted(r, key=lambda x: x[1])
    return [x[0] for x in r] != [x[0] for x in by_y] or [cpu(x[2]) for x in by_y] != sorted((cpu(x[2]) for x in by_y), reverse=True)


def watch(a, c, phase, seconds):
    end, n, bad, seen = time.time() + seconds, 0, 0, set()
    while time.time() < end:
        first = rows(a.tree(), [])
        client = bus(c, c.root, []) if c else []
        second = rows(a.tree(), [])
        if first != second:
            continue
        n += 1
        seen.add(json.dumps(first))
        if wrong(first) or (client and wrong(client)):
            bad += 1
            if bad <= 4:
                print(f"WRONG {phase}: ours={json.dumps(first)} bus={json.dumps(client)}", flush=True)
                a.inspect.snapshot(os.path.join(OUT, f"tm-{os.environ.get('PAINTER')}-{phase}-{bad}.png"))
        time.sleep(0.07)
    print(f"{'FAIL' if bad else 'PASS'} taskmanager.{phase}: {bad} wrong of {n} readings, {len(seen)} different", flush=True)
    for s in list(seen)[:5]:
        print("  sample", s, flush=True)


a = App(bundle=os.path.join(KIT, "..", "apps", "task-manager", "dist", "repro.mjs"), size="640x460", painter=os.environ.get("PAINTER", "cpu"))
try:
    a.wait_first_frame()
    a.wait_sockets()
    time.sleep(1.0)
    c = Client(a.p.pid) if os.environ.get("READER") == "1" else None
    import random
    random.seed(int(os.environ.get("SEED", "1")))
    other = App(bundle=os.environ["OTHER"], size="700x400", n=1)
    other.wait_first_frame()
    time.sleep(1.0)
    front = lambda app: subprocess.run(["swaymsg", f"[pid={app.p.pid}]", "focus"], capture_output=True)
    front(a)
    end, done, steps = time.time() + 330, [], 0
    bad_rounds = 0
    while time.time() < end and bad_rounds < 2:
        steps += 1
        act = random.choice(["row", "row", "force", "escape", "away", "back", "hover", "leave", "wait", "quit"])
        try:
            if act == "row":
                click(a, "taskManager-table-" + random.choice(["notes", "files", "tm"]))
            elif act in ("force", "quit"):
                click(a, "taskManager-" + act)
            elif act == "escape":
                key("Escape")
            elif act == "away":
                front(other)
            elif act == "back":
                front(a)
            elif act == "hover":
                x, y = centre(a, "taskManager-table-" + random.choice(["notes", "files"]))
                pointer("move", int(x), int(y))
            elif act == "leave":
                pointer("move", 5, 5)
        except Exception:  # noqa: BLE001
            continue
        done.append(act)
        time.sleep(random.choice([0.05, 0.3, 0.7, 1.4, 2.8]))
        first = rows(a.tree(), [])
        if first and first == rows(a.tree(), []) and wrong(first):
            time.sleep(0.4)
            again = rows(a.tree(), [])
            if again and wrong(again):
                bad_rounds += 1
                print(f"FAIL taskmanager.fuzz step {steps}: {json.dumps(again)} after {done[-14:]}", flush=True)
                a.inspect.snapshot(os.path.join(OUT, f"tm-fuzz-{bad_rounds}.png"))
    print(f"steps {steps}, wrong rounds {bad_rounds}", flush=True)
    other.stop()
finally:
    print(open(a.err_path).read()[-1500:])
    a.stop()
