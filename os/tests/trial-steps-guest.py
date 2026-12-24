#!/usr/bin/env python3
"""T1117 stage 3, a measurement: where the time of a creation and of a password change goes.
Runs in the TEST image with /run/ag/ag.py present."""
import importlib.util, json, os, subprocess, sys, tempfile, threading, time
spec = importlib.util.spec_from_file_location("ag", "/run/ag/ag.py")
ag = importlib.util.module_from_spec(spec); spec.loader.exec_module(ag)
ag.S = {"users": {}, "pace": {}, "events": []}

def staged(op, user, steps, env, *more):
    """The request, stopped for an instant at each step: seconds from its start to each, then to its end."""
    for p in (ag.PAUSE, ag.PAUSED):
        if os.path.exists(p): os.unlink(p)
    def arm(s):
        with open(ag.PAUSE + ".new", "w") as f: f.write(f"{op} {user} {s}\n")
        os.rename(ag.PAUSE + ".new", ag.PAUSE)
    arm(steps[0]); res = {}
    t0 = time.time(); at = {}
    th = threading.Thread(target=lambda: res.update(r=ag.fe(op, user, *more, env=env))); th.start()
    held = 0.0
    for i, s in enumerate(steps):
        while not os.path.exists(ag.PAUSED):
            if not th.is_alive(): break
            time.sleep(0.0005)
        t = time.time(); at[s] = t - t0 - held
        if i + 1 < len(steps): arm(steps[i + 1])
        os.unlink(ag.PAUSED)
        held += time.time() - t
    th.join(); at["end"] = time.time() - t0 - held
    return at, res["r"]

def med(v): v = sorted(v); return round(v[len(v) // 2], 3)
def diffs(runs):
    ks = list(runs[0]); out = {}
    for i, k in enumerate(ks):
        out[f"{ks[i-1] if i else 'start'} to {k}"] = {"middle": med([r[k] - (r[ks[i-1]] if i else 0) for r in runs]),
                                                       "all": [round(r[k] - (r[ks[i-1]] if i else 0), 2) for r in runs]}
    return out
def timed(cmd, inp=None):
    t = time.time(); r = subprocess.run(cmd, input=inp, capture_output=True, text=True)
    if r.returncode: print(cmd, r.stderr, file=sys.stderr)
    return round(time.time() - t, 3)

N = int(sys.argv[1]) if len(sys.argv) > 1 else 5
creates, passwds, signins, kdf = [], [], [], []
for i in range(N):
    u = f"st{i}"
    at, r = staged("create", u, [1, 2, 3, 4, 5, 6], {"NEWPASSWORD": "a"}); assert r[0], r
    creates.append(at)
    img = f"{ag.IMAGES}/{u}.home"
    d = json.loads(subprocess.run(["cryptsetup", "luksDump", "--dump-json-metadata", img], capture_output=True, text=True).stdout)
    k = d["keyslots"]["0"]["kdf"]; kdf.append([k["time"], k["memory"], k["cpus"]])
    at, r = staged("passwd", u, [1, 2, 3, 4, 5, 6, 7], {"PASSWORD": "a", "NEWPASSWORD": "b"}); assert r[0], r
    passwds.append(at)
    ok, r, s = ag.fe("signin", u, env={"PASSWORD": "b"}); assert ok, r
    signins.append([round(s, 2), round(r["activate_seconds"], 2), round(r["space_seconds"], 2)])
    ag.fe("signout", u); ag.fe("wipe", u)
out = {"create": diffs(creates), "create, whole": [round(c["end"], 2) for c in creates], "passwd": diffs(passwds),
       "passwd, whole": [round(c["end"], 2) for c in passwds], "signin [whole, opened after, space]": signins, "kdf [time, memory KiB, cpus]": kdf}
# The key slot alone, with cryptsetup's own program: with its benchmark, and with the numbers given.
p = f"{ag.IMAGES}/.st-luks"; alone = {"slot with benchmark": [], "slot, numbers given": [], "opened": [], "mkfs of 1 GiB": [], "benchmark numbers": []}
with open("/run/st-key", "w") as f: f.write("a")
for i in range(N):
    open(p, "w").close(); os.truncate(p, 64 << 20)
    base = ["cryptsetup", "luksFormat", "-q", "--type", "luks2", "--pbkdf", "argon2id", "--pbkdf-memory", "524288", "--pbkdf-parallel", "4", "--key-file", "/run/st-key"]
    alone["slot with benchmark"].append(timed(base + ["--iter-time", "1000", p]))
    k = json.loads(subprocess.run(["cryptsetup", "luksDump", "--dump-json-metadata", p], capture_output=True, text=True).stdout)["keyslots"]["0"]["kdf"]
    alone["benchmark numbers"].append([k["time"], k["memory"], k["cpus"]])
    alone["opened"].append(timed(["cryptsetup", "open", "--test-passphrase", "--key-file", "/run/st-key", p]))
    alone["slot, numbers given"].append(timed([x if x != "524288" else str(k["memory"]) for x in base] + ["--pbkdf-force-iterations", str(k["time"]), p]))
    os.unlink(p)
    q = f"{ag.IMAGES}/.st-fs"; open(q, "w").close(); os.truncate(q, 1 << 30)
    alone["mkfs of 1 GiB"].append(timed(["mkfs.btrfs", "-q", "-f", "-K", q])); os.unlink(q)
out["alone"] = alone
out["cpus"] = os.cpu_count()
print(json.dumps(out, indent=1))
