"""T1887, a trial: the demo's resident, proportional and private dirty memory on the GPU painter, the module without
the repair and with it. Argument: the folder with main.node and fix.node."""
import collections, os, statistics, subprocess, sys, tempfile, time

W = sys.argv[1]
KEYS = ("Rss:", "Pss:", "Private_Dirty:")
seen = collections.defaultdict(list)
for i in range(5):
    for module in ("main", "fix"):
        env = dict(os.environ, KIT_ADDON=f"{W}/{module}.node", KIT_NEW_INSTANCE="test", RUNE_CPU_FIRST="off")
        out = tempfile.TemporaryFile("w+")
        app = subprocess.Popen(["node", "../../packages/cli/node/cli.mjs", "start", "--bundle", "dist/app.mjs"],
                               cwd="apps/demo", env=env, stdout=out, stderr=subprocess.STDOUT)
        time.sleep(4)
        all, drivers, name = collections.Counter(), collections.Counter(), ""
        for line in open(f"/proc/{app.pid}/smaps"):
            parts = line.split()
            if "-" in parts[0]:
                name = parts[5] if len(parts) > 5 else ""
            elif parts[0] in KEYS:
                all[parts[0]] += int(parts[1])
                if os.path.basename(name).startswith("libvulkan_"):
                    drivers[parts[0]] += int(parts[1])
        app.terminate()
        app.wait(20)
        seen[module].append((all, drivers))
for module, v in seen.items():
    for what, at in (("whole process", 0), ("driver files", 1)):
        print(f"MEM {module:4} {what:13}: " + ", ".join(f"{k} median {statistics.median(x[at][k] for x in v) / 1024:.1f} MB" for k in KEYS))
