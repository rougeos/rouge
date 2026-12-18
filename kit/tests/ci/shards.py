#!/usr/bin/env python3
"""The behaviour job's shards (tests/ci/behaviour-shards), and the check that no behaviour check is
lost or run twice by the split. Runs on the runner (or anywhere with bash), not in the container.

    kit/tests/ci/shards.py parts NAME           the parts of shard NAME, space-separated
    kit/tests/ci/shards.py check                every part in exactly one shard
    kit/tests/ci/shards.py check LOGS TITLE     the same, then the shards' logs (LOGS/kit-logs-
                                                behaviour-NAME-ARCH/, as the guard job downloads
                                                them): every shard ran the parts the table gives it,
                                                every stage passed; prints the summed counts and
                                                every FAIL line, and appends them to
                                                $GITHUB_STEP_SUMMARY when set

The parts are those of packages/components/test/behaviour.sh --list, plus tasks and worker (each
its own stage). Exits 1 when the check fails, 2 on a usage error.
"""
import glob, os, re, subprocess, sys

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", ".."))
TABLE = os.path.join(HERE, "behaviour-shards")
STANDALONE = ("tasks", "worker")
LINE = re.compile(r"^(PASS|FAIL|KNOWN|FIXED|UNJUDGED)\b")


def table():
    shards = {}
    for row in open(TABLE, encoding="utf-8"):
        row = row.split("#", 1)[0].strip()
        if row:
            name, parts = row.split(None, 1)
            shards[name] = [p for p in parts.replace(" ", "").split(",") if p]
    return shards


def universe():
    out = subprocess.run(["bash", os.path.join(KIT, "packages", "components", "test", "behaviour.sh"), "--list"],
                         capture_output=True, text=True, check=True).stdout.split()
    return out + list(STANDALONE)


def partition(shards):
    """FAIL lines for a part in no shard, in two, or unknown."""
    bad, seen = [], {}
    for name, parts in shards.items():
        for p in parts:
            seen.setdefault(p, []).append(name)
    every = universe()
    for p in every:
        if p not in seen:
            bad.append(f"FAIL shards.part-in-no-shard: {p} (tests/ci/behaviour-shards)")
        elif len(seen[p]) > 1:
            bad.append(f"FAIL shards.part-in-two-shards: {p} in shards {', '.join(seen[p])}")
    for p in seen:
        if p not in every:
            bad.append(f"FAIL shards.unknown-part: {p} in shard {', '.join(seen[p])} (behaviour.sh --list)")
    return bad


def expected_stages(parts):
    comp = [p for p in parts if p not in STANDALONE]
    return (["components"] if comp else []) + [p for p in STANDALONE if p in parts]


def check_logs(shards, logs, title, bad):
    bad, rows, fails = list(bad), [], []
    total = dict.fromkeys(("PASS", "FAIL", "KNOWN", "FIXED", "UNJUDGED"), 0)
    for name, parts in shards.items():
        found = glob.glob(os.path.join(logs, f"kit-logs-behaviour-{name}-*"))
        if len(found) != 1:
            bad.append(f"FAIL shards.no-logs: shard {name} left no logs (its job did not run, or is missing from kit.yml's behaviour matrix)")
            continue
        d = found[0]
        rec = os.path.join(d, "shard.txt")
        ran = open(rec, encoding="utf-8").read().split() if os.path.exists(rec) else None
        if ran is None or ran[0] != name or ran[1:] != parts:
            bad.append(f"FAIL shards.ran-other-parts: shard {name} ran {ran[1:] if ran else 'nothing'}, the table gives {parts}")
        stages = {}
        tsv = os.path.join(d, "stages.tsv")
        if os.path.exists(tsv):
            for r in open(tsv, encoding="utf-8"):
                s, code, secs = r.rstrip("\n").split("\t")
                stages[s] = (int(code), int(secs))
        for s in expected_stages(parts):
            if s not in stages:
                bad.append(f"FAIL shards.stage-missing: shard {name} has no {s} stage")
                continue
            code, secs = stages[s]
            counts = dict.fromkeys(total, 0)
            log = os.path.join(d, f"{s}.log")
            if os.path.exists(log):
                for line in open(log, encoding="utf-8", errors="replace"):
                    m = LINE.match(line)
                    if m:
                        counts[m.group(1)] += 1
                        if m.group(1) == "FAIL":
                            fails.append(f"[{name}/{s}] {line.rstrip()}")
            for k in total:
                total[k] += counts[k]
            if code != 0:
                bad.append(f"FAIL shards.stage-failed: shard {name}, stage {s} (exit {code})")
            rows.append(f"| {name} | {s} | {'passed' if code == 0 else f'failed (exit {code})'} | {secs // 60}m{secs % 60:02d}s | "
                        + " | ".join(str(counts[k]) for k in total) + " |")
    line = (f"behaviour, {len(shards)} shards: " + ", ".join(f"{total[k]} {k}" for k in total)
            + ("" if not bad else f"; {len(bad)} shard problems"))
    out = [f"### {title}", "", line, "", "| shard | stage | result | time | " + " | ".join(total) + " |",
           "| --- | --- | --- | --- | " + " | ".join("---" for _ in total) + " |"] + rows
    if bad or fails:
        out += ["", "FAIL lines:", "", "```"] + bad + fails + ["```"]
    text = "\n".join(out) + "\n"
    dest = os.environ.get("GITHUB_STEP_SUMMARY")
    if dest:
        with open(dest, "a", encoding="utf-8") as f:
            f.write(text)
    print(text)
    return bad


def main():
    a = sys.argv[1:]
    if a[:1] == ["parts"] and len(a) == 2:
        shards = table()
        if a[1] not in shards:
            sys.exit(f"shards.py: no shard {a[1]} in {TABLE}")
        print(" ".join(shards[a[1]]))
        return 0
    if a[:1] == ["check"] and len(a) in (1, 3):
        shards = table()
        bad = partition(shards)
        if len(a) == 3:
            return 1 if check_logs(shards, a[1], a[2], bad) else 0
        for b in bad:
            print(b)
        if not bad:
            print(f"PASS shards.partition: {len(universe())} parts in {len(shards)} shards, each in one")
        return 1 if bad else 0
    print(__doc__, file=sys.stderr)
    return 2


if __name__ == "__main__":
    sys.exit(main())
