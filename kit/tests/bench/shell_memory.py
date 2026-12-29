"""What the desktop's programs cost in memory (T323, T809), with no graphics card: our compositor,
headless, starts them as in a session, and shell_memory_lab.sh reads them, the same script that
reads a real session on the test PC.

    python3 tests/bench/shell_memory.py [--only NAME,...] [--runs N] [--out DIR]

- `before`: the programs of an image from before D236: the windows' painter, the background and the
  menu bar, each its own, and no wallpaper of the compositor's;
- `today`: the painter and the desktop's one program (../desktop/apps/shell, whatever parts it has);
- `one-N`: one program with N surfaces, and `each-N`: N programs with one each, over T808's test app
  (severalSurfaces.tsx: a bar, a dock, a panel, an overlay, a background). Skipped on a tree without it.

Linux, with the native module and the compositor built (KIT_COMPOSITOR, or target/compositor, where
a hosted job puts it). A reading counts only once every program says its surfaces are shown; the
picture of the display is kept beside the figures. What it measures is the processor's drawing (Mesa's
software Vulkan), whose memory is unlike a card's: compare its rows with each other, and take what the
desktop costs a person from the test PC. A bench, not a check: it fails only when it cannot measure."""
import argparse, json, os, shutil, subprocess, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", ".."))
TESTS = os.path.join(KIT, "packages", "components", "test")
sys.path[:0] = [os.path.join(KIT, "tests", "lib"), TESTS]
from kitapp import CLI, Inspect, NODE  # noqa: E402
from compositor import COMPOSITOR, ask, stop, wait_for  # noqa: E402

app = lambda name: os.path.join(KIT, "..", "desktop", "apps", name)
SEVERAL = os.path.join(TESTS, "app", "severalSurfaces.tsx")
SURFACES = ["bar", "dock", "panel", "overlay", "background"]
SIZE = "1920x1080"
SETTLE_S = 12  # what a start holds for a while is given back by then
# The bar as a program of its own, as it was until D236.
ALONE = 'import { render } from "@rouge-kit/react";\nimport { MenuBar } from "@rouge-kit/shell-menubar";\n\nrender(<MenuBar />);\n'

started = lambda folder, bundle="app": f"{NODE} {CLI} start --app {folder} --bundle {folder}/dist/{bundle}.mjs"
PAINTER = (started(app("shell-painter")), [])
several = lambda *names: (f"{NODE} {CLI} start --bundle {TESTS}/app/dist/severalSurfaces.mjs", list(names))
# Each program: its command, and the surfaces it must show.
SCENARIOS = {
    "before": [PAINTER, (started(app("shell-background")), ["background"]), (started(app("shell"), "menuBarAlone"), ["menu-bar"])],
    "today": [PAINTER, (started(app("shell")), ["menu-bar"])],
    **{f"one-{n}": [several(*SURFACES[:n])] for n in (1, 2, 3, 5)},
    **{f"each-{n}": [several(s) for s in SURFACES[:n]] for n in (2, 3, 5)},
}


def build(folder, entry, css, name="app"):
    subprocess.run([NODE, CLI, "build", "--entry", entry, "--css", css, "--out", f"dist/{name}.mjs"], cwd=folder, check=True, stdout=subprocess.DEVNULL, timeout=120)


def build_all():
    for name in ("shell-painter", "shell-background", "shell"):
        build(app(name), "src/main.tsx", "src/app.css")
    alone = os.path.join(app("shell"), "src", "menuBarAlone.tsx")
    try:
        with open(alone, "w") as f:
            f.write(ALONE)
        build(app("shell"), "src/menuBarAlone.tsx", "src/app.css", "menuBarAlone")
    finally:
        os.remove(alone)
    if os.path.exists(SEVERAL):
        build(os.path.dirname(SEVERAL), "severalSurfaces.tsx", "app.css", "severalSurfaces")


def shown(sock, names):
    try:
        tree = Inspect(sock).tree()
    except Exception:  # not serving yet
        return False
    return {s["label"] for s in tree.get("children") or [] if "shown" in (s.get("states") or [])} == set(names)


def measure(name, run, work, out):
    """One start of a scenario, read once: the lab script's own JSON."""
    rt = os.path.join(work, f"{name}-{run}")
    os.mkdir(rt, 0o700)
    env = dict(os.environ, XDG_RUNTIME_DIR=rt)
    env.setdefault("KIT_ADDON", os.path.join(KIT, "target", "addon", "kit_node_host.node"))
    env.pop("WAYLAND_DISPLAY", None)
    env.pop("NOTIFY_SOCKET", None)
    shells, socks = [], []
    for i, (command, names) in enumerate(SCENARIOS[name]):
        sock, state = os.path.join(rt, f"i{i}"), os.path.join(rt, f"s{i}")
        with open(state, "w") as f:
            json.dump({"mounted": names}, f)
        shells += ["--shell", f"env KIT_SHELL=1 KIT_INSPECT={sock} SEVERAL_STATE={state} {command}"]
        if names:
            socks.append((sock, names))
    log_path = os.path.join(rt, "log")
    log = open(log_path, "w")
    comp = subprocess.Popen([COMPOSITOR, "--headless", "--size", SIZE, "--scale", "1", "--renderer", "pixman", "--socket", "wl", "--control",
                             "--no-shell-folders", "--wallpaper", "none" if name == "before" else "gradient", *shells],
                            cwd=KIT, env=env, stdout=log, stderr=subprocess.STDOUT)
    said = lambda: open(log_path, errors="replace").read()
    try:
        ready = lambda: all(shown(*s) for s in socks) and (PAINTER not in SCENARIOS[name] or "switched to set" in said())
        if not wait_for(ready, 60, 0.3):
            sys.exit(f"{name}: not every surface was shown in a minute\n" + said()[-3000:])
        time.sleep(SETTLE_S)
        if not ready():
            sys.exit(f"{name}: a surface went away again\n" + said()[-3000:])
        subprocess.run(["sh", os.path.join(HERE, "shell_memory_lab.sh"), "-p", str(comp.pid), "-n", "1", "-l", f"{name}-{run}", "-o", out],
                       check=True, stdout=subprocess.DEVNULL)
        with open(os.path.join(out, f"{name}-{run}.png"), "wb") as f:
            f.write(ask(os.path.join(rt, "wl.control"), {"cmd": "picture"})["png"])
        with open(os.path.join(out, f"shell-memory-{name}-{run}.json")) as f:
            return json.load(f)
    finally:
        stop(comp, log, log_path, f"shell-memory-{name}.log")


def main():
    a = argparse.ArgumentParser()
    a.add_argument("--only", default=",".join(SCENARIOS))
    a.add_argument("--runs", type=int, default=3)
    a.add_argument("--out", default=os.environ.get("KIT_JOB_FILES") or os.path.join(KIT, "tests", "results", "shell-memory"))
    a = a.parse_args()
    if not os.access(COMPOSITOR, os.X_OK):
        sys.exit(f"no compositor at {COMPOSITOR} (KIT_COMPOSITOR)")
    os.makedirs(a.out, exist_ok=True)
    build_all()
    names = [n for n in a.only.split(",") if os.path.exists(SEVERAL) or not n.startswith(("one-", "each-"))]
    for n in sorted(set(a.only.split(",")) - set(names)):
        print(f"{n}: not measured, this tree has no {os.path.basename(SEVERAL)} (T808)")
    mb = lambda kb: f"{kb / 1024:.0f}"
    work = tempfile.mkdtemp(prefix="sm-", dir="/tmp")  # short: sockets
    try:
        rows = []
        for n in names:
            runs = [measure(n, r, work, a.out) for r in range(1, a.runs + 1)]
            programs = lambda r: [p for p in r["desktop"] if p["name"] != "rouge-composito"]
            total = lambda r, k: sum(p[k] for p in programs(r))
            r = sorted(runs, key=lambda r: total(r, "shared"))[len(runs) // 2]
            comp = next(p for p in r["desktop"] if p["name"] == "rouge-composito")
            rows.append(f"| {n} | {len(programs(r))} | {mb(total(r, 'shared'))} | {mb(total(r, 'own'))} | {mb(comp['shared'])} | {mb(total(r, 'shared') + comp['shared'])} | "
                        + ", ".join(f"{p['name']} {mb(p['shared'])}" for p in programs(r)) + f" | {' '.join(mb(total(x, 'shared')) for x in runs)} |")
            print(rows[-1], flush=True)
        head = f"{r['machine']['arch']}, {r['machine']['processors']} processors, " + ("a graphics card is here, not used" if r["machine"]["hasGraphicsCard"] else "no graphics card")
        table = "\n".join([f"MB, the median of {a.runs} starts; {SIZE}; {head}", "",
                           "| | Processes | Shared out | Their own | Compositor | In all | Each | Every start |", "| --- | --- | --- | --- | --- | --- | --- | --- |", *rows, ""])
        with open(os.path.join(a.out, "shell-memory.md"), "w") as f:
            f.write(table)
        print("\n" + table)
    finally:
        shutil.rmtree(work, ignore_errors=True)


if __name__ == "__main__":
    main()
