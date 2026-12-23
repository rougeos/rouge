#!/usr/bin/env python3
"""One edit in a long list, from the press to the frame that shows it (T926), in a real window: the
List as it is against the List at another commit, taken in turns on the same machine. Runs inside a
headless session (tests/lib/session.sh).

    tests/bench/list_edit.py [--against REF] [--notes 50,3000,20000] [--edits 40] [--rounds 3] [--out FILE]

For each edit, in ms: `frame`, from the press sent to the frame encoded with the new title (what the
display then waits for its next refresh is not in it); `batch`, from the press sent to the app's batch
handed over, which is the query, the list and React; `work`, that frame's own update and encoding. What
is left between them is the batch read and applied. The records sent are counted elsewhere
(packages/components/test/list-records.test.mjs).

2026-12-23, a hosted arm64 runner, 4 rounds of 35 edits, medians: 3,000 notes 26.2 ms when every record
was sent, 11.7 when the one that differs is; 20,000 notes 148.6 and 60.8; 50 notes 5.3 and 3.7.
"""
import argparse, json, os, random, statistics, subprocess, sys, time

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "lib"))
from kitapp import App, NODE, RESULTS, RUN, centre, loadavg, pointer  # noqa: E402

KIT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", ".."))
LIST = "packages/components/src/list.tsx"


def build(name):
    out = os.path.join(RUN, f"list-edit-{name}.mjs")
    subprocess.run([NODE, "packages/cli/node/cli.mjs", "build", "--entry", "tests/bench/list_edit/main.tsx", "--out", out,
                    "--css", "tests/bench/list_edit/app.css"], cwd=KIT, check=True, capture_output=True, timeout=120)
    return out


def build_with_list_of(ref):
    """The same fixture and packages, with only List's own file as it was at REF."""
    path = os.path.join(KIT, LIST)
    now = open(path, encoding="utf-8").read()
    was = subprocess.run(["git", "show", f"{ref}:kit/{LIST}"], cwd=KIT, check=True, capture_output=True, text=True).stdout
    if was == now:
        sys.exit(f"list_edit: {LIST} is the same at {ref}")
    try:
        with open(path, "w", encoding="utf-8") as f:
            f.write(was)
        return build("before")
    finally:
        with open(path, "w", encoding="utf-8") as f:
            f.write(now)


def measure(bundle, notes, edits):
    a = App(bundle=bundle, size="700x700", env={"LIST_EDIT_NOTES": str(notes), "KIT_WATCH_NODES": "edited"})
    try:
        a.wait_first_frame()
        a.wait_sockets()
        time.sleep(1.5)
        x, y = centre(a, "edit")
        pointer("move", int(x), int(y))
        time.sleep(0.3)
        a.inspect.call("lists", record=True)
        pressed = []
        for _ in range(edits):
            pressed.append(time.time() * 1000)
            pointer("click")
            # Never in step with the display.
            time.sleep(random.uniform(0.15, 0.2) + notes / 100000)
        a.inspect.idle(3)
        rec = a.inspect.call("lists", record=False)
    finally:
        a.stop()
    out = []
    for n, at in enumerate(pressed, 1):
        shown = next((f for f in rec["frames"] if f"Edit {n}." in json.dumps(f.get("watched"))), None)
        if shown is None:
            sys.exit(f"list_edit: no frame shows edit {n}")
        handed = next(b["submitted"] for b in rec["batches"] if at <= b["submitted"] <= shown["at"])
        out.append({"frame": shown["at"] - at, "batch": handed - at, "work": shown["update"] + (shown["encode"] or 0)})
    return out[5:]  # the first ones warm up


def line(xs):
    xs = sorted(xs)
    return f"{statistics.median(xs):6.1f} {xs[int(len(xs) * 0.95)]:6.1f}"


if __name__ == "__main__":
    ap = argparse.ArgumentParser()
    ap.add_argument("--against")
    ap.add_argument("--notes", default="50,3000,20000")
    ap.add_argument("--edits", type=int, default=40)
    ap.add_argument("--rounds", type=int, default=3)
    ap.add_argument("--out", default=os.path.join(RESULTS, "list-edit.json"))
    args = ap.parse_args()
    bundles = {"now": build("now")}
    if args.against:
        bundles["before"] = build_with_list_of(args.against)
    results = {}
    print(f"{'':>22}  frame median p95   batch median p95   work median p95   (ms)")
    for notes in map(int, args.notes.split(",")):
        for r in range(args.rounds):
            for name in sorted(bundles, reverse=r % 2 == 1):
                got = measure(bundles[name], notes, args.edits)
                results.setdefault(f"{notes} {name}", []).append(got)
                print(f"{notes:6} {name:>6} round {r + 1}  " + "    ".join(line([g[k] for g in got]) for k in ("frame", "batch", "work")) + f"    load {loadavg()[0]}", flush=True)
    for key, rounds in results.items():
        print(f"{key:>14}, all    " + "    ".join(line([g[k] for got in rounds for g in got]) for k in ("frame", "batch", "work")))
    os.makedirs(os.path.dirname(args.out), exist_ok=True)
    with open(args.out, "w", encoding="utf-8") as f:
        json.dump(results, f)
