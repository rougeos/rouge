#!/usr/bin/env python3
"""Trial (T1117): one request of each kind, delayed inside the service a little past its limit. The service writes a
request's first line to its log after it has started the request's clock: the log is moved to a file system of its own,
which is frozen for that time."""
import importlib.util, json, os, socket, subprocess, sys, threading, time
spec = importlib.util.spec_from_file_location("ag", "/run/ag/ag.py")
ag = importlib.util.module_from_spec(spec); spec.loader.exec_module(ag)
LIMITS = json.loads(sys.argv[1])
FS, IMG = "/run/ag-logfs", "/var/lib/rouge/homes/.ag-logfs"
sh = lambda *a: subprocess.run(a, check=True, capture_output=True, text=True).stdout

def ask(**req):
    t = time.time()
    with socket.socket(socket.AF_UNIX) as s:
        s.settimeout(300); s.connect("/run/rouge/accounts/socket"); s.sendall(json.dumps(req).encode() + b"\n")
        b = b""
        while not b.endswith(b"\n"):
            c = s.recv(65536)
            if not c: break
            b += c
    r = json.loads(b); return r.get("ok"), round(time.time() - t, 2), r.get("error")

os.makedirs(FS, exist_ok=True)
with open(IMG, "w") as f: f.truncate(256 << 20)
sh("mkfs.btrfs", "-q", "-f", IMG); sh("mount", "-o", "loop", IMG, FS)
sh("cp", ag.OPS_LOG, FS + "/ops.log"); os.unlink(ag.OPS_LOG); os.symlink(FS + "/ops.log", ag.OPS_LOG)
U = "dl1"
reqs = [("create", dict(user=U, password="a")), ("signin", dict(user=U, password="a")), ("update", dict(user=U, real_name="D")),
        ("passwd", dict(user=U, password="a", new_password="b")), ("admin", dict(user=U, admin=False)), ("status", dict(user=U)), ("list", {}),
        ("space", {}), ("ping", {}), ("reconcile", {}), ("room", dict(bytes=1)), ("repair", dict(user=U, new_password="c", recovery_key="x")),
        ("signout", dict(user=U)), ("signout-all", {}), ("wipe", dict(user=U))]
out = {}
for op, more in reqs:
    if op not in LIMITS: continue
    res = {}
    sh("fsfreeze", "-f", FS)
    try:
        th = threading.Thread(target=lambda: res.update(r=ask(op=op, **more))); th.start(); time.sleep(LIMITS[op] + 0.5)
    finally:
        sh("fsfreeze", "-u", FS)
    th.join(); out[op] = res.get("r")
print(json.dumps(out))
