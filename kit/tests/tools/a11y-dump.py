#!/usr/bin/env python3
"""The tree an assistive client reads, dumped over AT-SPI, for some canvas entries (Linux).

To check that a change to the renderer or to its accessibility library leaves what a screen reader
sees unchanged: dump before and after, and compare the files (T089 used it on Bar, BarInsets,
Compare and BounceLists). From the kit folder, in a session with accessibility on:

    eval "$(tests/lib/session.sh start 1 pixman assistive)"
    python3 tests/tools/a11y-dump.py OUTDIR [ENTRY ...]     # entries by name; default: four heavy ones
    tests/lib/session.sh stop

KIT_ADDON names the native module to load (default: the workspace's). It starts the canvas in dev
mode, opens each entry through its control socket, and writes OUTDIR/<entry>.txt: one line per
accessible object of the canvas's process, depth-first, with its role, name, description, states,
attributes, interfaces, extents, text, value and actions. It prints which native module the canvas
loaded. Needs Python's gi bindings for Atspi (python3-gobject and at-spi2-core).
"""
import json, os, shutil, signal, socket, subprocess, sys, tempfile, time

import gi
gi.require_version("Atspi", "2.0")
from gi.repository import Atspi

KIT = os.getcwd()


def line_call(path, req, timeout=60):
    s = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    s.settimeout(timeout)
    s.connect(path)
    s.sendall((json.dumps(req) + "\n").encode())
    buf = b""
    while b"\n" not in buf:
        c = s.recv(1 << 20)
        if not c:
            break
        buf += c
    s.close()
    return json.loads(buf.split(b"\n", 1)[0])


def describe(acc):
    parts = [acc.get_role_name() or "?"]
    parts.append("name=" + json.dumps(acc.get_name() or ""))
    d = acc.get_description() or ""
    if d:
        parts.append("desc=" + json.dumps(d))
    states = acc.get_state_set().get_states()
    parts.append("states=" + ",".join(sorted(Atspi.StateType(s).value_nick for s in states)))
    attrs = acc.get_attributes() or {}
    if attrs:
        parts.append("attrs=" + json.dumps(dict(sorted(attrs.items()))))
    ifaces = acc.get_interfaces() or []
    parts.append("ifaces=" + ",".join(sorted(ifaces)))
    if "Component" in ifaces:
        e = acc.get_extents(Atspi.CoordType.WINDOW)
        parts.append(f"ext={e.x},{e.y},{e.width},{e.height}")
    if "Text" in ifaces:
        n = acc.get_character_count()
        parts.append("text=" + json.dumps(acc.get_text(0, n)))
    if "Value" in ifaces:
        parts.append(f"value={acc.get_current_value()}/{acc.get_minimum_value()}/{acc.get_maximum_value()}")
    if "Action" in ifaces:
        parts.append("actions=" + ",".join(acc.get_action_name(i) for i in range(acc.get_n_actions())))
    return " ".join(parts)


def dump(acc, depth, out):
    out.append("  " * depth + describe(acc))
    for i in range(acc.get_child_count()):
        child = acc.get_child_at_index(i)
        if child is not None:
            dump(child, depth + 1, out)
    return out


def app_for(pid):
    desktop = Atspi.get_desktop(0)
    for i in range(desktop.get_child_count()):
        app = desktop.get_child_at_index(i)
        if app is None:
            continue
        try:
            # The canvas's process or one it started (it runs in a session of its own).
            if os.getpgid(app.get_process_id()) == pid:
                return app
        except OSError:
            pass
    return None


def main():
    outdir = sys.argv[1]
    wanted = sys.argv[2:] or ["Bar", "BarInsets", "Compare", "BounceLists"]
    os.makedirs(outdir, exist_ok=True)
    # The canvas's sockets go in a short folder: a socket path is limited to 107 bytes.
    run = tempfile.mkdtemp(prefix="a11y-dump-")
    control = os.path.join(run, "control.sock")
    env = dict(os.environ, KIT_CANVAS_DARK="0", KIT_INSPECT=os.path.join(run, "inspect.sock"),
               XDG_STATE_HOME=os.path.join(run, "state"), KIT_CANVAS_CONTROL=control)
    log_path = os.path.join(run, "canvas.log")
    p = subprocess.Popen(["node", os.path.join(KIT, "packages", "canvas", "node", "cli.mjs"), "dev",
                          os.path.join(KIT, "apps", "canvas")],
                         cwd=KIT, env=env, stdout=open(log_path, "w"), stderr=subprocess.STDOUT,
                         start_new_session=True)
    try:
        for _ in range(600):
            if '"first-frame"' in open(log_path).read():
                break
            time.sleep(0.1)
        for _ in range(120):
            health = line_call(control, {"op": "health"}).get("ok") or {}
            if not health.get("loading"):
                break
            time.sleep(0.5)
        print("health.assistive", health.get("assistive"), flush=True)
        # Which native module the canvas loaded (its process group).
        loaded = set()
        for d in os.listdir("/proc"):
            if d.isdigit():
                try:
                    if os.getpgid(int(d)) == p.pid:
                        loaded |= {l.split()[-1] for l in open(f"/proc/{d}/maps") if l.rstrip().endswith(".node")}
                except OSError:
                    pass
        print("loaded", sorted(loaded), flush=True)
        entries = line_call(control, {"op": "entries"})["ok"]["entries"]
        for name in wanted:
            eid = next(e["id"] for e in entries if e["id"].endswith("#" + name))
            r = line_call(control, {"op": "open", "entry": eid, "live": True})
            if r.get("error") or (r.get("ok") or {}).get("error"):
                raise SystemExit(f"open {eid}: {r}")
            time.sleep(2.0)
            app = app_for(p.pid)
            if app is None:
                raise SystemExit("no AT-SPI application for the canvas's process")
            lines = dump(app, 0, [])
            with open(os.path.join(outdir, name + ".txt"), "w") as f:
                f.write("\n".join(lines) + "\n")
            print(name, len(lines), "objects", flush=True)
    finally:
        os.killpg(p.pid, signal.SIGTERM)
        p.wait(10)
        shutil.copy(log_path, os.path.join(outdir, "canvas.log"))
        shutil.rmtree(run, ignore_errors=True)


if __name__ == "__main__":
    main()
