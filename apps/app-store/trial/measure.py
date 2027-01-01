"""T3101, a measurement (not a check): Software with and without Effect, in turns on one machine.
Run from apps/app-store after build.mjs, in a headless session. ROUNDS starts of each build."""
import gzip, json, os, random, statistics, subprocess, sys, time
from pathlib import Path

APP = Path(__file__).resolve().parents[1]
ROOT = APP.parents[1]
sys.path.insert(0, str(ROOT / "kit/tests/lib"))
from kitapp import NODE, App  # noqa: E402

OUT = ROOT / "build/t3101"
ROUNDS = int(os.environ.get("ROUNDS", "30"))
VARIANTS = ["base", "ctrl", "wide"]


def spread(values):
    q = statistics.quantiles(values, n=4)
    return f"{statistics.median(values):9.1f} [{q[0]:.1f} .. {q[2]:.1f}]"


def report(title, rows):
    print(f"\n== {title}: median [quartiles], and the median of the paired differences from base")
    for key in next(iter(rows.values()))[0]:
        for name, runs in rows.items():
            line = f"{key:14} {name:6} {spread([r[key] for r in runs])}"
            if name != "base" and "base" in rows:
                diffs = [r[key] - b[key] for r, b in zip(runs, rows["base"])]
                line += f"   diff {spread(diffs)}"
            print(line)


def rounds(names, count, one):
    rows = {name: [] for name in names}
    for i in range(count):
        for name in random.sample(names, len(names)):
            rows[name].append(one(name, i))
    return rows


print("== size, bytes")
for name in [*VARIANTS, "barrel"]:
    data = (OUT / name / "app.mjs").read_bytes()
    print(f"{name:6} {len(data):9} minified {len(gzip.compress(data, 9)):8} gzip")

# The imports alone, without an app around them.
sets = {
    "ctrl": 'import * as E from "effect/Effect"; import * as S from "effect/Semaphore"; globalThis.x = [E.runFork, E.gen, E.callback, E.promise, E.try, E.catch, E.sleep, E.sync, E.succeed, E.fail, S.makeUnsafe];',
    "wide": f'import {{ wider }} from "{APP}/trial/wider.ts"; globalThis.x = wider;',
    "none": "globalThis.x = 1;",
}
for name, source in sets.items():
    (OUT / f"{name}.entry.ts").write_text(source)
    subprocess.run([str(ROOT / "node_modules/.bin/esbuild"), str(OUT / f"{name}.entry.ts"), "--bundle", "--minify", "--format=esm",
                    "--platform=node", f"--outfile={OUT}/{name}.only.mjs", "--log-level=warning"], check=True, cwd=ROOT,
                   env=dict(os.environ, NODE_PATH=str(ROOT / "node_modules")))
    data = (OUT / f"{name}.only.mjs").read_bytes()
    print(f"imports alone, {name:6} {len(data):9} minified {len(gzip.compress(data, 9)):8} gzip")


def load(name, _):
    said = subprocess.run([NODE, "--expose-gc", str(APP / "trial/load.mjs"), str(OUT / f"{name}.only.mjs")], capture_output=True, text=True, check=True)
    return json.loads(said.stdout.splitlines()[-1])


report(f"loading the imports alone in Node, {ROUNDS} fresh processes each", rounds(["none", "ctrl", "wide"], ROUNDS, load))


def start(name, i):
    app = App(bundle=str(OUT / name / "app.mjs"), cwd=str(APP), size="1024x724", n=1 + i * 3 + VARIANTS.index(name), env={"KIT_LANG": "en"})
    try:
        began = time.time()
        event = app.wait_first_frame(30)
        seen = (time.time() * 1000) - app.spawn_ms
        time.sleep(4)
        said = dict(line.split(":", 1) for line in open(f"/proc/{app.p.pid}/smaps_rollup").read().splitlines()[1:])
        kib = lambda key: int(said[key].split()[0])
        return {"first_frame_ms": event["ms"], "seen_ms": seen, "cpu_ms": event["processCpuMs"],
                "pss_KiB": kib("Pss"), "private_KiB": kib("Private_Dirty")}
    finally:
        app.stop()


report(f"Software started {ROUNDS} times each, to its first frame; memory 4 s later", rounds(VARIANTS, ROUNDS, start))
