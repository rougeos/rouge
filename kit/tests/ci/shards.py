#!/usr/bin/env python3
"""The behaviour job's shards, and the check that no behaviour check is lost or run twice by the
split. Runs on the runner (or anywhere with bash), not in the container.

Each part declares its shard in its own file, packages/components/test/parts/NNN-NAME.sh
(`part NAME SHARD`), so that two branches that each add a part touch no line in common (T436);
tasks and worker, each a stage of its own in tests/ci/suite.sh, have theirs in STANDALONE below.
A shard's parts are in the order they run: the files' order, then tasks and worker. kit.yml runs
one job per shard (behaviour-NAME), on each architecture; a new shard needs its job in kit.yml's
behaviour matrix too (the check fails without it).

    kit/tests/ci/shards.py parts NAME           the parts of shard NAME, space-separated
    kit/tests/ci/shards.py check                every part in exactly one shard
    kit/tests/ci/shards.py check LOGS TITLE     the same, then the shards' logs (LOGS/kit-logs-
                                                behaviour-NAME-ARCH/, as the guard job downloads
                                                them): every shard ran the parts the table gives it,
                                                every stage passed; prints the summed counts and
                                                every FAIL line, and appends them to
                                                $GITHUB_STEP_SUMMARY when set

The parts are those of packages/components/test/behaviour.sh --list, plus tasks and worker (each
its own stage); the check also holds that the declarations read here are the parts that script
lists. Exits 1 when the check fails, 2 on a usage error.
"""
import glob, os, re, subprocess, sys

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", ".."))
PARTS = os.path.join(KIT, "packages", "components", "test", "parts")
# The stages of their own (tests/ci/suite.sh), and their shards.
STANDALONE = {"tasks": "3", "worker": "1"}
DECLARE = re.compile(r"^part\s+(\S+)\s+(\S+)\s*$")
COUNTED = ("PASS", "FAIL", "KNOWN", "FIXED", "UNJUDGED", "WAIT")
LINE = re.compile(rf"^({'|'.join(COUNTED)})\b")


def declarations():
    """(part, shard, file) for every `part` line of the parts' files, in run order, then the
    stages of their own."""
    out = []
    for f in sorted(glob.glob(os.path.join(PARTS, "*.sh"))):
        for row in open(f, encoding="utf-8"):
            m = DECLARE.match(row)
            if m:
                out.append((m.group(1), m.group(2), os.path.relpath(f, KIT)))
    return out + [(p, s, "tests/ci/shards.py") for p, s in STANDALONE.items()]


def table():
    shards = {}
    for part, shard, _ in declarations():
        shards.setdefault(shard, []).append(part)
    return dict(sorted(shards.items()))


def universe():
    out = subprocess.run(["bash", os.path.join(KIT, "packages", "components", "test", "behaviour.sh"), "--list"],
                         capture_output=True, text=True, check=True).stdout.split()
    return out + list(STANDALONE)


def partition(shards):
    """FAIL lines for a part in no shard, declared twice, or unknown."""
    bad, seen = [], {}
    for part, shard, where in declarations():
        seen.setdefault(part, []).append(f"shard {shard} ({where})")
    every = list(dict.fromkeys(universe()))
    for p in every:
        if p not in seen:
            bad.append(f"FAIL shards.part-in-no-shard: {p} (its file in packages/components/test/parts/ has no `part {p} SHARD` line)")
        elif len(seen[p]) > 1:
            bad.append(f"FAIL shards.part-in-two-shards: {p} in {', '.join(seen[p])}")
    for p in seen:
        if p not in every:
            bad.append(f"FAIL shards.unknown-part: {p} in {', '.join(seen[p])} (behaviour.sh --list)")
    return bad


def expected_stages(parts):
    comp = [p for p in parts if p not in STANDALONE]
    return (["components"] if comp else []) + [p for p in STANDALONE if p in parts]


def check_logs(shards, logs, title, bad):
    bad, rows, fails, waits = list(bad), [], [], []
    total = dict.fromkeys(COUNTED, 0)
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
                        if m.group(1) == "WAIT":
                            waits.append(f"[{name}/{s}] {line.rstrip()[:600]}")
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
    if waits:
        out += ["", "Waits that ran out (none on main; kit/docs/ci.md):", "", "```"] + waits + ["```"]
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
            sys.exit(f"shards.py: no part declares shard {a[1]} ({os.path.relpath(PARTS, KIT)})")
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
