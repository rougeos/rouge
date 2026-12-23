"""Trial only (T465): how long an app's start takes on macOS, by turns, with a native module or
several, the shaders kept from an earlier start removed (`cold`) or not (`kept`).

    python3 t465_starts.py TURNS NAME=MODULE[,VARIABLE=VALUE...] ... -- BUNDLE ...

A cold start removes the renderer's own cache (its home folder is one of ours), the system's kept
shaders and the system's shader compiler, so it is run on a hosted runner only."""
import json, os, re, shutil, statistics, subprocess, sys, time

if os.environ.get("RUNNER_ENVIRONMENT") != "github-hosted" or sys.platform != "darwin":
    sys.exit("a hosted macOS runner only: it removes the system's kept shaders")
KIT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", ".."))
CLI = os.path.join(KIT, "packages", "cli", "node", "cli.mjs")
WORK = os.path.join(os.environ["RUNNER_TEMP"], "t465"); HOME = os.path.join(WORK, "home")
os.makedirs(HOME, exist_ok=True)
SYSTEM = subprocess.run(["getconf", "DARWIN_USER_CACHE_DIR"], capture_output=True, text=True, check=True).stdout.strip()


def kept():
    """The folders that hold shaders of an earlier start."""
    out = [os.path.join(HOME, "Library", "Caches", "rune")]
    for root in (SYSTEM, os.path.join(HOME, "Library", "Caches")):
        for d, dirs, _ in os.walk(root):
            for n in list(dirs):
                if n.startswith("com.apple.metal"):
                    out.append(os.path.join(d, n)); dirs.remove(n)
    return [d for d in out if os.path.isdir(d)]


def remove():
    for d in kept():
        assert d.startswith((SYSTEM, HOME)) and len(d) > 20, d
        shutil.rmtree(d, ignore_errors=True)
    subprocess.run(["killall", "-9", "MTLCompilerService"], capture_output=True)


def start(module, extra, bundle, stay=2.5):
    log = os.path.join(WORK, "app.err")
    at = time.time() * 1000
    env = dict(os.environ, HOME=HOME, KIT_ADDON=module, KIT_TRACE_LAUNCH="1", KIT_LAUNCHED_AT=f"{at:.1f}", **extra)
    app = subprocess.Popen(["node", CLI, "start", "--bundle", bundle, "--size", "900x600"], cwd=KIT, env=env,
                           stdout=subprocess.DEVNULL, stderr=open(log, "w"))
    found, end = {}, time.time() + 60
    while time.time() < end and "first-frame" not in found and app.poll() is None:
        time.sleep(0.02)
        for m in re.finditer(r'\{"event":"trace-launch"[^{}]*\}', open(log, errors="replace").read()):
            line = json.loads(m.group(0)); found[line["what"]] = line["ms"]
    time.sleep(stay)
    app.terminate()
    try:
        app.wait(5)
    except subprocess.TimeoutExpired:
        app.kill(); app.wait()
    text = open(log, errors="replace").read()
    if "first-frame" not in found:
        print("NO FIRST FRAME:", text[-1500:], flush=True)
    return found, text


def main():
    cut = sys.argv.index("--")
    turns, modules, bundles = int(sys.argv[1]), [], [os.path.abspath(b) for b in sys.argv[cut + 1:]]
    for a in sys.argv[2:cut]:
        name, rest = a.split("=", 1); path, *more = rest.split(",")
        modules.append((name, path, dict(v.split("=", 1) for v in more)))
    said, times = set(), {}
    for bundle in bundles:
        b = os.path.basename(bundle)
        for turn in range(turns):
            for name, path, extra in (modules if turn % 2 == 0 else modules[::-1]):
                remove()
                for state in ("cold", "kept"):
                    found, text = start(path, extra, bundle)
                    times.setdefault((b, name, state), []).append(found)
                    for line in text.splitlines():
                        if ("drawn on" in line or "metallib" in line or "stale" in line) and (name, line) not in said:
                            said.add((name, line)); print(f"  {name}: {line[:300]}", flush=True)
                    if turn == 0 and state == "cold":
                        print(f"  {b} {name}: kept after a cold start: " + "; ".join(
                            f"{d.replace(SYSTEM, 'SYSTEM/').replace(HOME, 'HOME')} {sum(os.path.getsize(os.path.join(r, f)) for r, _, fs in os.walk(d) for f in fs) // 1024} KB" for d in kept()), flush=True)
    for (b, name, state), runs in times.items():
        for what in ("first-commit", "first-frame"):
            v = [r[what] for r in runs if what in r]
            if v:
                print(f"MEASURE {b} {name} {state} {what}: median {statistics.median(v):.0f} ms of {len(v)} ({' '.join(f'{x:.0f}' for x in v)})", flush=True)
    # What each compiles as it starts: the renderer writes the pipelines its libraries lack.
    for name, path, extra in modules:
        for bundle in bundles:
            got = os.path.join(WORK, f"missed-{name}-{os.path.basename(bundle)}"); shutil.rmtree(got, ignore_errors=True); os.makedirs(got)
            start(path, dict(extra, RUNE_METAL_CAPTURE=got), bundle)
            files = os.listdir(got)
            print(f"MISSED {os.path.basename(bundle)} {name}: {sum(f.endswith('.row') for f in files)} functions of {sum(f.endswith('.source') for f in files)} shaders: "
                  + " ".join(sorted(f[:-7] for f in files if f.endswith(".source"))), flush=True)


main()
