"""T1887, a trial: the demo's resident memory by mapped file, on the GPU painter, the module without
the repair and with it. Argument: the folder with main.node and fix.node."""
import collections, os, subprocess, sys, tempfile, time

W = sys.argv[1]
seen = {}
for module in ("main", "fix"):
    env = dict(os.environ, KIT_ADDON=f"{W}/{module}.node", KIT_NEW_INSTANCE="test", RUNE_CPU_FIRST="off")
    out = tempfile.TemporaryFile("w+")
    app = subprocess.Popen(["node", "../../packages/cli/node/cli.mjs", "start", "--bundle", "dist/app.mjs"],
                           cwd="apps/demo", env=env, stdout=out, stderr=subprocess.STDOUT)
    time.sleep(4)
    by, name = collections.Counter(), ""
    for line in open(f"/proc/{app.pid}/smaps"):
        parts = line.split()
        if "-" in parts[0]:
            name = parts[5] if len(parts) > 5 else "(no file)"
        elif parts[0] == "Rss:":
            by[os.path.basename(name) if name.startswith("/") else name] += int(parts[1])
    app.terminate()
    app.wait(20)
    seen[module] = by
a, b = seen["main"], seen["fix"]
print(f"total: main {sum(a.values()) / 1024:.1f} MB, fix {sum(b.values()) / 1024:.1f} MB")
for k in sorted(set(a) | set(b), key=lambda k: a[k] - b[k]):
    if abs(b[k] - a[k]) >= 200:
        print(f"  {k}: main {a[k] / 1024:.1f} MB, fix {b[k] / 1024:.1f} MB")
