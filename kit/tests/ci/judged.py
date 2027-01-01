#!/usr/bin/env python3
"""The checks that no run of main has judged lately (T2600): a check that prints UNJUDGED leaves its
run green, so one that is never judged is seen by nobody until someone counts by hand.

    kit/tests/ci/judged.py LOGS HISTORY [--record RUN]

LOGS holds the jobs' logs as the `judged` job downloads them (kit-logs-JOB-ARCH/STAGE.log). HISTORY
is a JSON file the workflow keeps in the Actions cache: what each of the last runs of main left
unjudged. With `--record RUN` (on main) this run is added to it. Names, in the job's summary, each
check that printed UNJUDGED and never PASS or FAIL, on the same architecture, in each of the last
RUNS runs of main. Never fails a run.
"""
import glob, json, os, re, sys

RUNS = 5
# A name ends at the ": " before what was seen.
LINE = re.compile(r"^(PASS|FAIL|UNJUDGED) (.+?)(?:: |$)")
ARCH = {"ARM64": "arm64", "X64": "x86_64"}


def unjudged_of(folder):
    """The checks ("name (arch)") that a run printed UNJUDGED and judged in no line."""
    judged, unjudged = set(), set()
    for path in glob.glob(os.path.join(folder, "kit-logs-*", "*.log")):
        arch = os.path.basename(os.path.dirname(path)).rsplit("-", 1)[-1]
        with open(path, encoding="utf-8", errors="replace") as f:
            for line in f:
                m = LINE.match(line.rstrip("\n"))
                if m:
                    (unjudged if m.group(1) == "UNJUDGED" else judged).add(f"{m.group(2)[:120]} ({ARCH.get(arch, arch)})")
    return sorted(unjudged - judged)


def never(history):
    """The checks unjudged in every one of the last RUNS runs; none before there are that many."""
    last = history[-RUNS:]
    if len(last) < RUNS:
        return []
    return sorted(set.intersection(*(set(r["unjudged"]) for r in last)))


def main(argv):
    logs, path = argv[0], argv[1]
    record = argv[argv.index("--record") + 1] if "--record" in argv else None
    try:
        with open(path, encoding="utf-8") as f:
            history = [r for r in json.load(f) if isinstance(r.get("unjudged"), list)]
    except (OSError, ValueError, AttributeError):
        history = []
    here = unjudged_of(logs)
    if record:
        history = [r for r in history if r.get("run") != record][-(RUNS - 1):] + [{"run": record, "unjudged": here}]
        os.makedirs(os.path.dirname(os.path.abspath(path)), exist_ok=True)
        with open(path, "w", encoding="utf-8") as f:
            json.dump(history, f)
    names = never(history)
    if names:
        line = f"Not judged in any of the last {RUNS} runs of main ({len(names)}): {', '.join(names)}"
        print(f"::warning title=Checks never judged::{line}")
    elif len(history) < RUNS:
        line = f"Not judged in the last {RUNS} runs of main: not known yet, {len(history)} of {RUNS} runs are kept."
    else:
        line = f"Not judged in the last {RUNS} runs of main: no check."
    text = f"### judged\n\n{line}\n\nUnjudged in this run ({len(here)}): {', '.join(here) or 'none'}\n"
    print(text)
    if os.environ.get("GITHUB_STEP_SUMMARY"):
        with open(os.environ["GITHUB_STEP_SUMMARY"], "a", encoding="utf-8") as f:
            f.write(text)


if __name__ == "__main__":
    main(sys.argv[1:])
