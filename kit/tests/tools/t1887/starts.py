"""T1887, a trial: the demo's first frame and resident memory, the module without the repair and
with it, with a refusing driver listed and without one, on the CPU painter a computer with no card
starts with and on the GPU one (lavapipe). Arguments: the folder with main.node, fix.node and
refusing.json; how many starts each."""
import json, os, re, statistics, subprocess, sys, tempfile, time

W, N = sys.argv[1], int(sys.argv[2])
rows = {}
for i in range(N):
    for painter in ("cpu", "gpu"):
        for driver in ("none", "refusing"):
            for module in ("main", "fix"):
                env = dict(os.environ, KIT_ADDON=f"{W}/{module}.node", KIT_NEW_INSTANCE="test")
                if painter == "gpu":
                    env["RUNE_CPU_FIRST"] = "off"
                if driver == "refusing":
                    env["VK_ADD_DRIVER_FILES"] = f"{W}/refusing.json"
                out = tempfile.TemporaryFile("w+")
                app = subprocess.Popen(["node", "../../packages/cli/node/cli.mjs", "start", "--bundle", "dist/app.mjs"],
                                       cwd="apps/demo", env=env, stdout=out, stderr=subprocess.STDOUT)
                end, frame = time.monotonic() + 30, None
                while time.monotonic() < end and frame is None and app.poll() is None:
                    time.sleep(0.05)
                    out.seek(0)
                    frame = re.search(r'"event":"first-frame".*?"sinceLaunchMs":(\d+)', out.read())
                time.sleep(1.5)
                rss = None
                if app.poll() is None:
                    rss = int(re.search(r"VmRSS:\s+(\d+)", open(f"/proc/{app.pid}/status").read()).group(1))
                    app.terminate()
                app.wait(20)
                if frame and rss:
                    rows.setdefault((painter, driver, module), []).append((int(frame.group(1)), rss / 1024))
                else:
                    out.seek(0)
                    print(f"FAIL start {painter} {driver} {module}: {out.read()[-500:]!r}")
for key, v in sorted(rows.items()):
    ms, mb = [a for a, _ in v], [b for _, b in v]
    print(f"START {key[0]} driver={key[1]:8} {key[2]:4}: n={len(v)} first frame median {statistics.median(ms):.0f} ms (min {min(ms)}, max {max(ms)}), resident median {statistics.median(mb):.1f} MB (min {min(mb):.1f}, max {max(mb):.1f})")
