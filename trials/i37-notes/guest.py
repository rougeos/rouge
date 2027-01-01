#!/usr/bin/env python3
"""Runs in the TEST machine as root. Prints one line of JSON."""
import glob, hashlib, json, os, shutil, socket, sys, tempfile


def ask(path, op):
    s = socket.socket(socket.AF_UNIX)
    s.settimeout(20)
    s.connect(path)
    s.sendall(json.dumps(op).encode() + b"\n")
    d = b""
    while not d.endswith(b"\n"):
        c = s.recv(65536)
        if not c:
            break
        d += c
    return json.loads(d)


def flat(n, out):
    if isinstance(n, list):
        for c in n:
            flat(c, out)
    elif isinstance(n, dict):
        value = n.get("value")
        if n.get("id") or n.get("label") or value:
            row = {"id": n.get("id"), "role": n.get("role"), "label": (n.get("label") or "")[:80],
                   "bounds": n.get("bounds"), "states": n.get("states") or []}
            if value is not None:
                v = str(value)
                row.update(len=len(v), sha=hashlib.sha256(v.encode()).hexdigest()[:12], head=v[:60], tail=v[-60:])
            out.append(row)
        flat(n.get("children") or [], out)


def main():
    what, args = sys.argv[1], sys.argv[2:]
    if what == "tree":
        out = []
        flat(ask(args[0], {"op": "tree"}).get("ok"), out)
        print(json.dumps(out))
    elif what == "value":
        out = []
        def find(n):
            if isinstance(n, list):
                for c in n:
                    find(c)
            elif isinstance(n, dict):
                if n.get("id") == args[1]:
                    out.append(n.get("value"))
                find(n.get("children") or [])
        find(ask(args[0], {"op": "tree"}).get("ok"))
        print(json.dumps(out[0] if out else None))
    elif what == "op":
        print(json.dumps(ask(args[0], json.loads(args[1]))))
    elif what == "windows":
        rt = args[0]
        names = sorted(n for n in os.listdir(rt) if n.startswith("wayland-") and n.endswith(".control"))
        r = ask(os.path.join(rt, names[0]), {"cmd": "windows"})
        print(json.dumps([{"app": (w.get("sandbox") or {}).get("app") or w.get("app_id"), "title": w.get("title"),
                           "x": w.get("x"), "y": w.get("y"), "w": w.get("width"), "h": w.get("height"),
                           "frame": w.get("frame"), "focused": w.get("focused"), "mapped": w.get("mapped")}
                          for w in r.get("windows", [])]))
    elif what == "notesdb":
        import sqlite3
        d = tempfile.mkdtemp()
        for ext in ("-wal", ""):
            if os.path.exists(args[0] + ext):
                shutil.copyfile(args[0] + ext, f"{d}/db.sqlite{ext}")
        db = sqlite3.connect(f"{d}/db.sqlite")
        notes = {r[0]: r for r in db.execute("SELECT note_id, document, revision FROM notes ORDER BY id")}
        out = {"notes": [{"id": k[:8], "len": len(v[1]), "sha": hashlib.sha256(v[1].encode()).hexdigest()[:12],
                          "head": v[1][:90], "tail": v[1][-90:], "rev": v[2]} for k, v in notes.items()],
               "selected": [r[0][:8] for r in db.execute("SELECT note_id FROM selections")]}
        try:
            out["places"] = {r[0][:8]: json.loads(r[1]) for r in db.execute("SELECT note_id, place FROM places")}
        except sqlite3.Error as e:
            out["places"] = str(e)
        db.close()
        shutil.rmtree(d)
        print(json.dumps(out))


main()
