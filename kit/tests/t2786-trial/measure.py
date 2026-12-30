"""T2786 trial: how long from a Files window's first frame to its rows. Not a check; removed again."""
import json, os, statistics, sys, tempfile, time
from pathlib import Path
kit = Path(os.environ.get("TRIAL_KIT", os.getcwd())).resolve()
sys.path.insert(0, str(kit / "tests/lib"))
from kitapp import App
from reading import walk

APP = kit.parent / "apps" / "files"
import shlex
START = shlex.split(json.loads((APP / "package.json").read_text())["scripts"]["start"])
ID = json.loads((APP / "package.json").read_text())["kit"]["id"]


def look(app, ids):
    tree = app.tree()
    nodes = [n for n in walk(tree)]
    listing = next((n for n in nodes if n.get("id") == "files-table-list"), None)
    return sum(n.get("role") == "row" for n in walk(listing)) if listing else 0, any(n.get("id") == "files-sidebar-list" for n in nodes)


def start(bundle):
    with tempfile.TemporaryDirectory(prefix="t2786-") as root:
        home = Path(root).resolve() / "user"
        for folder in ("Documents", "Pictures", "Music"):
            (home / folder).mkdir(parents=True)
        for name in (".profile", "Documents/.private", "Documents/Guide.md", "A.txt", "Z.txt"):
            (home / name).touch()
        data = Path(root).resolve() / "apps" / ID / "data"
        data.mkdir(mode=0o700, parents=True)
        t0 = time.monotonic()
        app = App(bundle=bundle, cwd=APP, size=None, args=START[START.index("--bundle") + 2:],
                  env={"HOME": str(Path(root).resolve()), "XDG_DATA_HOME": str(data), "KIT_LANG": "en", "KIT_WATCH_DRAWN": "files-table-*"})
        try:
            app.wait_first_frame()
            first = time.monotonic()
            app.wait_sockets()
            ready = time.monotonic()
            # As the check did: idle, then one look.
            before = look(app, None)
            bare = time.monotonic()
            side_at = bare if before[1] else None
            while side_at is None and time.monotonic() - first < 10:
                if look(app, None)[1]:
                    side_at = time.monotonic()
            app.inspect.idle(5)
            once = look(app, None)
            looks, was_empty = 1, once[0] != 6
            while True:
                rows, side = look(app, None)
                if rows == 6 and side:
                    break
                looks += 1
                was_empty = True
                if time.monotonic() - first > 10:
                    raise RuntimeError(f"no rows: {rows} {side}")
                time.sleep(0.002)
            done = time.monotonic()
        finally:
            app.stop()
    return {"first": (first - t0) * 1000, "rows": (done - first) * 1000, "all": (done - t0) * 1000, "side": (side_at - first) * 1000, "bare": not before[1], "once_empty": once[0] != 6 or not once[1]}


def main():
    bundles = [a.split("=", 1) for a in sys.argv[2:]]
    seen = {name: [] for name, _ in bundles}
    for i in range(int(sys.argv[1])):
        for name, bundle in (bundles if i % 2 == 0 else bundles[::-1]):
            seen[name].append(start(bundle))
    for name, runs in seen.items():
        for key in ("first", "side", "rows", "all"):
            v = sorted(r[key] for r in runs)
            print(f"MEASURE {name} {key}: n={len(v)} min={v[0]:.0f} median={statistics.median(v):.0f} max={v[-1]:.0f} ms")
        print(f"MEASURE {name} no sidebar at the first look: {sum(r['bare'] for r in runs)} of {len(runs)}")
        print(f"MEASURE {name} single look after idle was empty: {sum(r['once_empty'] for r in runs)} of {len(runs)}")


main()
