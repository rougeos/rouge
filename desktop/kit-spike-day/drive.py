#!/usr/bin/env python3
"""Drive the demo from outside the process, in the headless sway session:
real pointer input (sway seat cursor), real keyboard input (wtype, virtual-keyboard protocol),
writes from another process (sqlite3), and the AT-SPI tree (read it, act by name and id).

    drive.py tasks|basics|atspi-dump SCREEN OUT_PREFIX
Results go to results/drive/.
"""
import json, os, sqlite3, subprocess, sys, time

import gi, warnings
warnings.simplefilter('ignore', DeprecationWarning)
gi.require_version("Atspi", "2.0")
from gi.repository import Atspi

HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(HERE, "results", "drive")
BIN = os.environ.get("DAY_SPIKE_BIN", os.path.expanduser("~/day-spike/target/release/day-demo"))
RUN = os.path.expanduser("~/day-spike/run")
os.makedirs(OUT, exist_ok=True)
os.makedirs(RUN, exist_ok=True)
log_lines = []


def note(*a):
    s = " ".join(str(x) for x in a)
    print(s, flush=True)
    log_lines.append(s)


def sway(cmd):
    return subprocess.run(["swaymsg", cmd], capture_output=True, text=True, timeout=10).stdout


def shot(name):
    subprocess.run(["grim", os.path.join(OUT, name + ".png")], timeout=20)


sys.path.insert(0, os.path.join(HERE, "vpointer"))
_vp = None


def vp():
    global _vp
    if _vp is None:
        from vpointer import VPointer
        out = json.loads(subprocess.run(["swaymsg", "-t", "get_outputs"], capture_output=True, text=True).stdout)[0]
        _vp = VPointer(out["rect"]["width"], out["rect"]["height"])
    return _vp


def click(x, y):
    # A persistent virtual pointer (wlr-virtual-pointer protocol), absolute motion.
    vp().click(x, y)


def type_text(s):
    subprocess.run(["wtype", "-s", "250", s], timeout=10)  # a fresh virtual keyboard drops its first key without the pause
    time.sleep(0.2)


def key(k):
    subprocess.run(["wtype", "-s", "250", "-k", k], timeout=10)
    time.sleep(0.2)


def launch(screen, extra=None, name="app"):
    env = dict(os.environ, DEMO_SCREEN=screen, **(extra or {}))
    logf = open(os.path.join(OUT, f"{name}.log"), "w")
    p = subprocess.Popen([BIN], env=env, stdout=logf, stderr=subprocess.STDOUT, cwd=RUN)
    time.sleep(2.5)
    return p


def app_root(pid):
    desk = Atspi.get_desktop(0)
    for i in range(desk.get_child_count()):
        a = desk.get_child_at_index(i)
        if a is not None and a.get_process_id() == pid:
            return a
    return None


def walk(node, depth=0, out=None):
    out = [] if out is None else out
    try:
        role = node.get_role_name()
        name = node.get_name()
        try:
            acc_id = node.get_accessible_id()
        except Exception:
            acc_id = "?"
        states = [Atspi.StateType(s).value_nick for s in node.get_state_set().get_states()]
        acts = []
        ai = node.get_action_iface()
        if ai:
            acts = [Atspi.Action.get_action_name(node, i) for i in range(Atspi.Action.get_n_actions(node))]
        text = None
        if node.get_text_iface():
            text = Atspi.Text.get_text(node, 0, Atspi.Text.get_character_count(node))
        ext = None
        ci = node.get_component_iface()
        if ci:
            e = ci.get_extents(Atspi.CoordType.WINDOW)
            ext = [e.x, e.y, e.width, e.height]
        out.append({"depth": depth, "role": role, "name": name, "id": acc_id, "text": text,
                    "actions": acts, "extents": ext, "states": states, "node": node})
        for i in range(node.get_child_count()):
            c = node.get_child_at_index(i)
            if c is not None:
                walk(c, depth + 1, out)
    except Exception as e:
        out.append({"depth": depth, "error": str(e)})
    return out


def dump(tree, path):
    with open(path, "w") as f:
        for n in tree:
            if "error" in n:
                f.write("  " * n["depth"] + f"! {n['error']}\n")
                continue
            f.write("  " * n["depth"] + f"{n['role']} name={n['name']!r} id={n['id']!r}"
                    + (f" text={n['text']!r}" if n["text"] else "")
                    + (f" actions={n['actions']}" if n["actions"] else "")
                    + f" extents={n['extents']}\n")


def find(tree, role=None, name=None, contains=None):
    for n in tree:
        if "error" in n:
            continue
        if role and n["role"] != role:
            continue
        if name is not None and n["name"] != name:
            continue
        if contains and contains not in (n["name"] or "") + (n["text"] or ""):
            continue
        return n
    return None


def scenario_basics(prefix):
    p = launch("basics", name=prefix)
    try:
        t0 = time.monotonic()
        root = app_root(p.pid)
        tree = walk(root)
        note(f"atspi walk: {len(tree)} nodes in {time.monotonic() - t0:.2f} s")
        dump(tree, os.path.join(OUT, f"{prefix}-atspi.txt"))
        ids = [n["id"] for n in tree if "id" in n and n["id"]]
        note("non-empty accessible ids:", ids[:20])
        # Real pointer input: click "Add one" twice at its on-screen position.
        btn = find(tree, role="button", name="Add one")
        x, y, w, h = btn["extents"]
        click(x + w / 2, y + h / 2)
        click(x + w / 2, y + h / 2)
        tree = walk(root)
        note("after 2 pointer clicks:", find(tree, contains="Count:")["name"])
        # Real keyboard input: click the field, type.
        fld = find(tree, role="text")
        x, y, w, h = fld["extents"]
        click(x + 20, y + h / 2)
        type_text("Zoé")
        time.sleep(0.3)
        tree = walk(root)
        note("after typing:", find(tree, contains="characters")["name"], "|", find(tree, contains="Hello")["name"])
        shot(f"{prefix}-after-input")
        # Act by AT-SPI, no pointer: the button's action and the field's editable text.
        btn = find(tree, role="button", name="Add one")
        t0 = time.monotonic()
        ok = Atspi.Action.do_action(btn["node"], 0)
        time.sleep(0.2)
        tree = walk(root)
        note(f"atspi do_action(click) -> {ok}; label now:", find(tree, contains="Count:")["name"],
             f"({(time.monotonic() - t0) * 1000:.0f} ms incl. re-walk)")
        fld = find(tree, role="text")
        res = None
        if fld["node"].get_editable_text_iface():
            res = Atspi.EditableText.set_text_contents(fld["node"], "Set over AT-SPI")
        time.sleep(0.3)
        tree = walk(root)
        note(f"atspi set_text_contents -> {res}; derived:", find(tree, contains="characters")["name"])
        load = find(tree, role="button", name="Load")
        Atspi.Action.do_action(load["node"], 0)
        time.sleep(0.1)
        note("async load, 100 ms:", find(walk(root), contains="oad")["name"] if find(walk(root), contains="Loading") else "?")
        time.sleep(1.0)
        note("async load, 1.1 s:", (find(walk(root), contains="Loaded") or {}).get("name"))
        shot(f"{prefix}-after-atspi")
    finally:
        p.terminate()
        p.wait(5)


def scenario_tasks(prefix):
    db = os.path.join(RUN, f"{prefix}.db")
    for f in (db, db + "-wal", db + "-shm"):
        if os.path.exists(f):
            os.remove(f)
    p = launch("tasks", {"APP_DB": db, "DEMO_TRACE": "1"}, name=prefix)
    logp = os.path.join(OUT, f"{prefix}.log")
    try:
        root = app_root(p.pid)
        tree = walk(root)
        dump(tree, os.path.join(OUT, f"{prefix}-atspi.txt"))
        fld = find(tree, role="text")
        x, y, w, h = fld["extents"]
        click(x + 20, y + h / 2)
        type_text("Typed with a real keyboard")
        key("Return")
        time.sleep(0.4)
        shot(f"{prefix}-1-added")
        note("trace after add:", open(logp).read().strip().splitlines()[-1])
        # Toggle row 2 with the pointer.
        tree = walk(root)
        todo = [n for n in tree if "error" not in n and n["role"] == "button" and n["name"] == "To do"]
        x, y, w, h = todo[1]["extents"]
        click(x + w / 2, y + h / 2)
        time.sleep(0.3)
        note("trace after pointer toggle:", open(logp).read().strip().splitlines()[-1])
        # Writes from another process.
        before = open(logp).read().strip().splitlines()[-1]
        c = sqlite3.connect(db)
        t0 = time.monotonic()
        c.execute("UPDATE tasks SET title = 'Renamed by another process' WHERE id = 3")
        c.commit()
        seen = None
        for _ in range(200):
            time.sleep(0.01)
            names = [n["name"] for n in walk(root) if "error" not in n and n["role"] == "label"]
            if "Renamed by another process" in names:
                seen = time.monotonic() - t0
                break
        time.sleep(0.2)
        note(f"external UPDATE visible over AT-SPI after {seen and round(seen * 1000)} ms (polling every 10 ms + tree walk)")
        note("trace before:", before)
        note("trace after external update:", open(logp).read().strip().splitlines()[-1])
        c.execute("INSERT INTO tasks (title, position) VALUES ('Inserted by another process', 99)")
        c.commit()
        time.sleep(0.4)
        c.execute("DELETE FROM tasks WHERE id = 1")
        c.commit()
        time.sleep(0.4)
        note("trace after external insert+delete:", open(logp).read().strip().splitlines()[-1])
        c.close()
        shot(f"{prefix}-2-external")
        dump(walk(root), os.path.join(OUT, f"{prefix}-atspi-after.txt"))
    finally:
        p.terminate()
        p.wait(5)


def scenario_big(prefix):
    p = launch("big", name=prefix)
    try:
        root = app_root(p.pid)
        t0 = time.monotonic()
        tree = walk(root)
        note(f"10,000-row list: {len(tree)} AT-SPI nodes walked in {time.monotonic() - t0:.2f} s;",
             "labels:", sum(1 for n in tree if n.get("role") == "label"))
        dump(tree, os.path.join(OUT, f"{prefix}-atspi.txt"))
        # Scroll with the wheel at the list.
        sway("seat - cursor set 400 400")
        for _ in range(30):
            sway("seat - cursor axis vertical 15") if False else None
        shot(f"{prefix}")
    finally:
        p.terminate()
        p.wait(5)


def scenario_visual(prefix):
    extra = {}
    if prefix.endswith("vulkan"):
        extra = {"GSK_RENDERER": "vulkan", "VK_ICD_FILENAMES": "/usr/share/vulkan/icd.d/lvp_icd.aarch64.json"}
    elif prefix.endswith("cairo"):
        extra = {"GSK_RENDERER": "cairo"}
    p = launch("visual", extra, name=prefix)
    try:
        shot(f"{prefix}-0")
        root = app_root(p.pid)
        tree = walk(root)
        for name in ("Toggle", "Resize"):
            b = find(tree, role="button", name=name)
            Atspi.Action.do_action(b["node"], 0)
        t0 = time.monotonic()
        for ms in (80, 250, 1200):
            time.sleep(max(0, ms / 1000 - (time.monotonic() - t0)))
            shot(f"{prefix}-{ms}ms")
        note(f"{prefix}: shots taken; frames are in the PNGs")
    finally:
        p.terminate()
        p.wait(5)


def scenario_theme(prefix):
    env = {"XDG_CONFIG_HOME": os.path.join(HERE, "theme")}
    for scr in ("basics", "tasks", "visual"):
        extra = dict(env)
        if scr == "tasks":
            db = os.path.join(RUN, f"{prefix}.db")
            for f in (db, db + "-wal", db + "-shm"):
                if os.path.exists(f):
                    os.remove(f)
            extra["APP_DB"] = db
        p = launch(scr, extra, name=f"{prefix}-{scr}")
        try:
            shot(f"{prefix}-{scr}")
        finally:
            p.terminate()
            p.wait(5)


def scenario_engine(prefix):
    """Day's own agent channel: the dayscript engine, a newline-JSON TCP server inside every app,
    started only when DAYSCRIPT_PORT and DAYSCRIPT_TOKEN are set. Also reads the AT-SPI id that
    native::expose_id sets on one button."""
    import socket
    port, token = 47817, "spike-token"
    p = launch("basics", {"DAYSCRIPT_PORT": str(port), "DAYSCRIPT_TOKEN": token}, name=prefix)
    try:
        s = socket.create_connection(("127.0.0.1", port), timeout=10)
        f = s.makefile("rw")

        def step(st):
            t0 = time.monotonic()
            f.write(json.dumps({"token": token, "step": st}) + "\n")
            f.flush()
            r = json.loads(f.readline())
            r.pop("png_base64", None)
            note(f"engine {st} -> {json.dumps(r)[:600]} ({(time.monotonic() - t0) * 1000:.0f} ms)")
            return r
        step({"op": "id_catalog"})
        step({"op": "id_mounted"})
        step({"op": "tap", "id": "increment", "repeat": 3})
        step({"op": "assert_text", "id": "counter", "text": "Count: 3"})
        step({"op": "input", "id": "name", "text": "Agent"})
        step({"op": "assert_text", "id": "derived", "text": "5 characters; upper case: AGENT"})
        step({"op": "tap", "id": "load"})
        step({"op": "assert_text", "id": "load_status", "text": "Loaded 3 items after 700 ms"})
        step({"op": "tap", "id": "fruit"})
        s.close()
        tree = walk(app_root(p.pid))
        note("AT-SPI ids after expose_id:", [(n["role"], n["name"], n["id"]) for n in tree if n.get("id")])
        shot(prefix)
    finally:
        p.terminate()
        p.wait(5)


def scenario_fonts(prefix):
    """The text screen with Droid Sans Fallback rejected (fonts-no-droid.conf)."""
    p = launch("text", {"FONTCONFIG_FILE": os.path.join(HERE, "fonts-no-droid.conf")}, name=prefix)
    try:
        shot(prefix)
        note(prefix, subprocess.run(["fc-match", "sans:lang=ko"], capture_output=True, text=True,
                                    env=dict(os.environ, FONTCONFIG_FILE=os.path.join(HERE, "fonts-no-droid.conf"))).stdout.strip())
    finally:
        p.terminate()
        p.wait(5)


def scenario_animcpu(prefix):
    """CPU of the visual screen over 8 s: with the continuous rotation, and without it (idle)."""
    tick = os.sysconf("SC_CLK_TCK")

    def cpu(pid):
        f = open(f"/proc/{pid}/stat").read().rsplit(")", 1)[1].split()
        return (int(f[11]) + int(f[12])) / tick
    for label, extra in (("spinning", {}), ("still", {"DEMO_ANIM": "0"})):
        for renderer in ("cairo", "vulkan"):
            env = dict(extra, GSK_RENDERER=renderer)
            if renderer == "vulkan":
                env["VK_ICD_FILENAMES"] = "/usr/share/vulkan/icd.d/lvp_icd.aarch64.json"
            p = launch("visual", env, name=f"{prefix}-{label}-{renderer}")
            try:
                time.sleep(1.0)
                c0, t0 = cpu(p.pid), time.monotonic()
                time.sleep(8)
                c1, t1 = cpu(p.pid), time.monotonic()
                note(f"{prefix} {label} {renderer}: {100 * (c1 - c0) / (t1 - t0):.1f} % of one core over {t1 - t0:.1f} s")
            finally:
                p.terminate()
                p.wait(5)


def scenario_panel(prefix):
    lib = "/usr/lib64/libgtk4-layer-shell.so.0"
    p = launch("panel", {"LD_PRELOAD": lib}, name=prefix)
    try:
        shot(f"{prefix}")
        root = app_root(p.pid)
        tree = walk(root)
        dump(tree, os.path.join(OUT, f"{prefix}-atspi.txt"))
        b = find(tree, role="button", name="Button")
        if b:
            x, y, w, h = b["extents"]
            note("panel button extents (window coords):", b["extents"])
            click(x + w / 2, y + h / 2)
            time.sleep(0.3)
            note("after pointer click:", (find(walk(root), contains="clicked") or {}).get("name"))
        note("sway tree windows:", subprocess.run(["swaymsg", "-t", "get_tree"], capture_output=True, text=True).stdout.count('"pid"'))
        shot(f"{prefix}-after")
    finally:
        p.terminate()
        p.wait(5)
    note(open(os.path.join(OUT, f"{prefix}.log")).read()[-1500:])


if __name__ == "__main__":
    what, prefix = sys.argv[1], sys.argv[2]
    {"basics": scenario_basics, "tasks": scenario_tasks, "big": scenario_big, "visual": scenario_visual, "theme": scenario_theme, "panel": scenario_panel, "engine": scenario_engine, "fonts": scenario_fonts, "animcpu": scenario_animcpu}[what](prefix)
    with open(os.path.join(OUT, f"{prefix}-notes.txt"), "w") as f:
        f.write("\n".join(log_lines) + "\n")
