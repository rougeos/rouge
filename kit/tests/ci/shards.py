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
                                                $GITHUB_STEP_SUMMARY when set. A shard that took
                                                over a quarter more than the median of all is named
                                                (UNEVEN), which fails nothing
    kit/tests/ci/shards.py times LOGS...        each file's parts with their seconds by those logs,
                                                the longest first, and each shard's sum
    kit/tests/ci/shards.py even N LOGS... [--write]
                                                which parts to move so that N shards take the same
                                                time, by the times in the shards' logs of one run or
                                                more (a folder for each, as above); --write puts the
                                                new numbers in the parts' files

The parts are those of packages/components/test/behaviour.sh --list, plus tasks and worker (each
its own stage); the check also holds that the declarations read here are the parts that script
lists. Exits 1 when the check fails, 2 on a usage error.
"""
import glob, os, re, statistics, subprocess, sys

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", ".."))
PARTS = os.path.join(KIT, "packages", "components", "test", "parts")
# The stages of their own (tests/ci/suite.sh), and their shards.
STANDALONE = {"tasks": "3", "worker": "1"}
DECLARE = re.compile(r"^part\s+(\S+)\s+(\S+)\s*$")
TOOK = re.compile(r"^behaviour\.sh: part (.+) took (\d+) s$", re.M)
# While the shards were even the longest took 1.12 times the median at most (39 runs), and from the
# day they were not, 1.36 times at least (188 runs; T1127).
UNEVEN = 1.25
# Checks that a run on GitHub must decide, by their part: a shard that ran the part and left no PASS
# or FAIL of one is red (T2800). Before, they were UNJUDGED in every run.
DECIDED = {"drag-out": ("drag-out.gtk",),
           "task-manager": ("task-manager.unavailable",),
           "launches": ("launches.private-tmp.real", "launches.serving.chroot", "launches.serving.chroot-sandbox", "launches.serving.own-namespace")}
COUNTED = ("PASS", "FAIL", "KNOWN", "FIXED", "UNJUDGED", "WAIT")
LINE = re.compile(rf"^({'|'.join(COUNTED)})\b")


def read(path):
    with open(path, encoding="utf-8", errors="replace") as f:
        return f.read()


def declarations():
    """(part, shard, file) for every `part` line of the parts' files, in run order, then the
    stages of their own."""
    out = []
    for f in sorted(glob.glob(os.path.join(PARTS, "*.sh"))):
        for row in read(f).splitlines():
            m = DECLARE.match(row)
            if m:
                out.append((m.group(1), m.group(2), os.path.relpath(f, KIT)))
    return out + [(p, s, "tests/ci/shards.py") for p, s in STANDALONE.items()]


def numbered(shard):
    """For sorting shards' names: by their number, 10 after 9."""
    return len(shard), shard


def table():
    shards = {}
    for part, shard, _ in declarations():
        shards.setdefault(shard, []).append(part)
    return {s: shards[s] for s in sorted(shards, key=numbered)}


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


def uneven(took):
    """A line for each shard that took over UNEVEN times the median. TOOK: its seconds, by its name."""
    middle = statistics.median(took.values()) if took else 0
    clock = lambda s: f"{int(s) // 60}m{int(s) % 60:02d}s"
    return [f"UNEVEN shards.even: shard {n} took {clock(s)}, {s / middle:.1f} times the median of the {len(took)} ({clock(middle)}): "
            "it holds back every verdict. kit/docs/ci.md, \"Evening the shards\"" for n, s in took.items() if s > UNEVEN * middle]


def times(folders):
    """{(a part's file, the parts of it that one shard ran): its median seconds}, by the logs in
    FOLDERS. By the parts and not the shard's number, so that the times hold after parts have moved.
    A file whose parts are in several shards runs once in each. tasks and worker, which have no
    file, are there by their names."""
    seen, label = {}, {}
    for part, _, where in declarations():
        label.setdefault(where, []).append(part)
    of = {", ".join(parts): where for where, parts in label.items()}
    for d in folders:
        for f in glob.glob(os.path.join(d, "kit-logs-behaviour-*", "components.log")):
            log = os.path.dirname(f)
            ran = read(os.path.join(log, "shard.txt")).split()[1:]
            for name, s in TOOK.findall(read(f)):
                if name in of:
                    seen.setdefault((of[name], tuple(p for p in label[of[name]] if p in ran)), []).append(int(s))
            for row in read(os.path.join(log, "stages.tsv")).splitlines():
                stage, _, s = row.split("\t")
                if stage in STANDALONE:
                    seen.setdefault((stage, (stage,)), []).append(int(s))
    return {k: statistics.median(v) for k, v in seen.items()}


def weighed(folders):
    """The parts that run together as the table has them, {(file or stage, shard): their names},
    and the seconds of each that the logs have."""
    now = {}
    for part, shard, where in declarations():
        now.setdefault((part if part in STANDALONE else where, shard), []).append(part)
    took = times(folders)
    return now, {k: took[k[0], tuple(names)] for k, names in now.items() if (k[0], tuple(names)) in took}


def listed(folders):
    now, took = weighed(folders)
    for k in sorted(now, key=lambda k: -took.get(k, 0)):
        print(f"{f'{took[k]:.0f}' if k in took else '-':>4} s  shard {k[1]}  {', '.join(now[k])}")
    sums = {}
    for k in now:
        sums[k[1]] = sums.get(k[1], 0) + took.get(k, 0)
    print("seconds a shard:", ", ".join(f"{s}: {sums[s]:.0f}" for s in sorted(sums, key=numbered)))


def even(count, folders, write):
    """The fewest moves that go on shortening the longest shard: each time one file's parts, from the
    longest shard to the shortest."""
    (now, took), shards, moves = weighed(folders), [str(n + 1) for n in range(count)], []
    # A part with no time yet (new since those runs) stays where it is; so do tasks and worker, whose
    # times count.
    unknown = [p for k, parts in now.items() if k not in took for p in parts]
    place = {k: k[1] for k in now if k in took}
    total = lambda: {s: sum(took[k] for k, at in place.items() if at == s) for s in shards}
    before = total()
    while True:
        sums = total()
        long, short = max(shards, key=sums.get), min(shards, key=sums.get)
        gap = sums[long] - sums[short]
        fits = [k for k, at in place.items() if at == long and took[k] < gap and k[0] not in STANDALONE]
        if not fits:
            break
        k = min(fits, key=lambda k: abs(took[k] - gap / 2))
        place[k] = short
    for (where, was), to in place.items():
        if to != was:
            moves.append((where, was, to, took[where, was]))
            print(f"{', '.join(now[where, was])}: shard {was} to {to} ({took[where, was]:.0f} s)")
    print("seconds a shard:", ", ".join(f"{s}: {before[s]:.0f} to {total()[s]:.0f}" for s in shards))
    if unknown:
        print("no time in these logs, left where they are:", ", ".join(unknown))
    if write:
        for where, was, to, _ in moves:
            text = re.sub(rf"^(part\s+\S+\s+){was}[ \t]*$", rf"\g<1>{to}", read(os.path.join(KIT, where)), flags=re.M)
            with open(os.path.join(KIT, where), "w", encoding="utf-8") as f:
                f.write(text)


def check_logs(shards, logs, title, bad):
    bad, rows, fails, waits, took = list(bad), [], [], [], {}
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
        said = "".join(read(f) for f in glob.glob(os.path.join(d, "*.log")))
        for check in (c for p in parts for c in DECIDED.get(p, ())):
            if not re.search(rf"^(PASS|FAIL|KNOWN|FIXED) {re.escape(check)}[.:]", said, re.M):
                bad.append(f"FAIL shards.not-decided: {check} in shard {name}: no log of the shard has a PASS or FAIL of it")
        for s in expected_stages(parts):
            if s not in stages:
                bad.append(f"FAIL shards.stage-missing: shard {name} has no {s} stage")
                continue
            code, secs = stages[s]
            took[name] = took.get(name, 0) + secs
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
    # Of a run that is whole: a shard that is missing or stopped early says nothing of the others.
    slow = uneven(took) if not bad else []
    for l in slow:
        print(f"::warning title=The shards are uneven::{l}")
    out = [f"### {title}", "", line, "", *slow, *([""] if slow else []), "| shard | stage | result | time | " + " | ".join(total) + " |",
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
    if a[:1] == ["times"] and len(a) > 1:
        listed(a[1:])
        return 0
    if a[:1] == ["even"] and len(a) > 2 and a[1].isdigit():
        even(int(a[1]), [d for d in a[2:] if d != "--write"], "--write" in a)
        return 0
    print(__doc__, file=sys.stderr)
    return 2


if __name__ == "__main__":
    sys.exit(main())
