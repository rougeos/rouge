#!/usr/bin/env python3
"""Trial (T1117): the service stopped in the middle of one request of each kind, for a little longer than its limit."""
import importlib.util, json, subprocess, sys, threading, time
spec = importlib.util.spec_from_file_location("ag", "/run/ag/ag.py")
ag = importlib.util.module_from_spec(spec); spec.loader.exec_module(ag)
ag.S = {"users": {}, "pace": {}, "events": []}
LIMITS = json.loads(sys.argv[1])
U = "dl1"
cg = subprocess.run(["systemctl", "show", "-P", "ControlGroup", "rouge-accounts.service"], capture_output=True, text=True).stdout.strip()

def freeze(v):
    with open(f"/sys/fs/cgroup{cg}/cgroup.freeze", "w") as f: f.write(v)

def lines(): return open(ag.OPS_LOG).read().splitlines()
out = {}
for op, args, env in (("create", (U,), {"NEWPASSWORD": "a"}), ("signin", (U,), {"PASSWORD": "a"}), ("update", (U, "--real-name", "D"), {}),
                      ("passwd", (U,), {"PASSWORD": "a", "NEWPASSWORD": "b"}), ("admin", (U, "on"), {}), ("status", (U,), {}), ("list", (), {}),
                      ("space", (), {}), ("signout", (U,), {}), ("signout-all", (), {}), ("wipe", (U,), {})):
    if op not in LIMITS: continue
    if op == "wipe":  # the last administrator is not wiped: a second one
        ag.fe("create", "dl2", "--admin", env={"NEWPASSWORD": "a"})
    n = len(lines()); res = {}
    th = threading.Thread(target=lambda: res.update(r=ag.fe(op, *args, env=env))); th.start()
    while not any(f'"event":"start","op":"{op}"' in x for x in lines()[n:]) and th.is_alive(): time.sleep(0.0005)
    freeze("1"); time.sleep(LIMITS[op] + 0.5); freeze("0"); th.join()
    ok, reply, s = res["r"]; out[op] = [ok, round(s, 2), reply.get("error")]
print(json.dumps(out))
