#!/usr/bin/env python3
"""Which integrity test runs in which CI job, and the merge of their results.

integrity.yml runs the tests of os/tests/integrity.py as parallel jobs, one
per group below, then one verdict job. Every test in integrity.TESTS must be
in exactly one group: a test in no group would never run, so `plan` refuses
it (and integrity.py runs the groups' tests, in this order, when run alone).
Adding a test is one entry in GROUPS (and in NEEDS if it needs a disk that
not every job makes; in NO_TEST_DISK if it does not need the TEST disk).

    integrity_groups.py plan [--only T1,T2] [--half all|test|product]
        Print the job matrix (JSON) for the tests asked for (all by default).
    integrity_groups.py merge --out DIR [--only T1,T2] [--half ...] GROUPDIR...
        Merge the groups' results into DIR/results.json and DIR/results.md;
        exit non-zero if a test asked for was run by no group or by two, or
        if any result is not pass or recorded.

A base run calls integrity.yml twice (task T320): the groups that boot only
the TEST image (half "test") as soon as the TEST image exists, and the
groups that also need a product image (half "product": a test of theirs
NEEDS product or nvidia) once the job that composes the product images has
ended. --half keeps the groups of one half; the default, all, keeps every
group (a run by hand). The once-per-run checks go to one group of the whole
selection, so to one half only.

Group times measured on base runs of 2026-12-17 (seconds of tests; each job
also spends about 10 minutes preparing the runner, sealing and installing).
Keep the longest group's tests well under 20 minutes.
"""
import argparse
import json
import os
import sys

# Run order within a group matters: B0 records the baseline that E1 and T10
# compare with, so B0 comes first in its group, before them.
GROUPS = {
    # Seconds of tests and whole job in base run 50204125586 (task T084),
    # before SL1 and SL2 moved from tamper-2 to boot to even the jobs out.
    "boot": ["B0", "S1", "E1", "T10", "U1", "SL1", "SL2", "S2"],  # plus the image B disk; 342 s + 274 s; S2 (S3, S4): three starts and a reset, 114 s in run 50810699013 (T308)
    # An update from main's image, and the machine area's migration (T260):
    # its own job, as it seals and installs main's image too.
    "machine": ["U3", "MS1", "MS2", "MS3", "BT1", "LV1", "LV3"],  # MS3: one boot, a crash with and without machine-secret (T362); BT1 (BT2, BT3): three starts, 81 s in run 51381556377 (T896); LV1: two starts, 54 s in run 51476908076 (T878); LV3: two starts (T1223)
    "product": ["P0", "PN", "PD"],                           # the product images only, no TEST disk; 157 s, job 793 s (before PD)
    "tamper-1": ["T1", "T4", "T2", "T8", "V1"],              # 989 s, job 1310 s
    "tamper-2": ["T3", "T7", "T5", "T6", "SL3"],             # plus the sealing determinism check; 762 s
    "graphics": ["G1", "G3", "G6", "G7"],                    # anvil and the test clients on a virtual screen (G1, G2); a user's session with ours (G3, G4, G5); anvil in it by option (G6); the play set and the painter (G7), and Files in that session (G8, T519), and kit-system in it (G9, T571), and a sandboxed app's launch to Files in its second session (G10, T591), and the picture helper in its first (G11, T675), and what an app of the image starts in its second (G12, T657), and who may set the keyboard's light (G13, T896), and the picture of the song that plays there too (G14, T882), and the power modes at the end of its second (G15, T899), and rouge-power in its second (G17, T601), and a sandboxed app that keeps the screen on there too (G18, T1119), and what our compositor offers and keeps there (G19, T426)
    "memory": ["M1", "MG1", "D1", "D3", "N1", "F1", "DL1"],               # MG1: the memory guard, one boot of a 4 GiB machine (T1308); F1: the font preferences (T373); one boot of a 4 GiB machine, a few minutes; D1: two starts of the dev image; D3: four starts with no TPM (T260); N1: one boot, Node (T231); DL1 to DL3: one boot, an app of ours from a signed repository (T245)
    # PC (records PC, PA, PE): five starts of TEST, eight of the product, 295 s
    # in base run 50915238670. A group of its own since T320: it needs the
    # product image, which comes later than the TEST image, and in memory it
    # held that whole group back.
    "credentials": ["PC"],
}

# What a test needs beyond the sealed, installed TEST disk; the job makes it
# only when a test of its group needs it.
NEEDS = {"P0": "product", "PN": "nvidia", "PD": "product", "PC": "product", "U1": "imageb", "U3": "imageb imageold", "DL1": "apprepo"}

# Tests that boot only the product images (with P0, P1 and P2): a group made
# only of these does not seal or install the TEST image (task T084).
NO_TEST_DISK = {"P0", "PN", "PD"}

# The group whose job also does the once-per-run checks (sealing twice for
# determinism, lint of the sealed image, the disk layout); if it is not asked
# for, the first group asked for that has a TEST disk.
ONCE = "tamper-2"

HALVES = ("all", "test", "product")


def half_of(group):
    """The half of a base run whose integrity call runs this group: product
    when a test of it needs a product image, else test."""
    needs = {n for t in GROUPS[group] for n in NEEDS.get(t, "").split()}
    return "product" if needs & {"product", "nvidia"} else "test"


def order():
    return [t for ts in GROUPS.values() for t in ts]


def check(tests):
    """Every test in exactly one group, and no group names an unknown test."""
    seen = order()
    errors = [f"{t} is in {seen.count(t)} groups" for t in sorted(set(seen)) if seen.count(t) > 1]
    errors += [f"{t} is in TESTS but in no group, so it would never run" for t in tests if t not in seen]
    errors += [f"{t} is in a group but not in TESTS" for t in seen if t not in tests]
    return errors


def selected(only):
    if not only:
        return order()
    asked = [t.strip() for t in only.split(",") if t.strip()]
    unknown = [t for t in asked if t not in order()]
    if unknown:
        sys.exit(f"unknown test IDs: {', '.join(unknown)}")
    return [t for t in order() if t in asked]


def plan(only, half="all"):
    from integrity import TESTS
    errors = check(list(TESTS))
    if errors:
        sys.exit("integrity groups: " + "; ".join(errors))
    want = selected(only)
    if not want:
        sys.exit("no test selected")
    include = []
    for g, ts in GROUPS.items():
        ts = [t for t in ts if t in want]
        if ts:
            include.append({"group": g, "tests": ",".join(ts),
                            "needs": " ".join(sorted({NEEDS[t] for t in ts if t in NEEDS})), "once": False,
                            "testdisk": any(t not in NO_TEST_DISK for t in ts)})
    # The once-per-run checks seal and install the TEST image.
    once = next((i for i in include if i["group"] == ONCE),
                next((i for i in include if i["testdisk"]), include[0]))
    once["once"] = True
    once["testdisk"] = True
    if half != "all":
        include = [i for i in include if half_of(i["group"]) == half]
        if not include:
            sys.exit(f"no test of the {half} half selected")
    return {"include": include}


def tests_of(only, half="all"):
    """The tests asked for that the groups of this half run."""
    return [t for t in selected(only) if half == "all" or half_of(group_of(t)) == half]


def group_of(test):
    return next(g for g, ts in GROUPS.items() if test in ts)


def merge(out, only, dirs, half="all"):
    want = tests_of(only, half)
    runs = {}      # test -> [(group dir, seconds, number of results)]
    results = []
    for d in dirs:
        rdir = os.path.join(d, "results")
        tf = os.path.join(rdir, "tests.json")
        if os.path.exists(tf):
            for t in json.load(open(tf)):
                runs.setdefault(t["test"], []).append((os.path.basename(d), t["seconds"], t["results"]))
        rf = os.path.join(rdir, "results.json")
        if os.path.exists(rf):
            results += json.load(open(rf))
    problems = []
    for t in want:
        n = len(runs.get(t, []))
        if n != 1:
            problems.append(f"{t} was run by {n} jobs (must be exactly one)")
    for t in runs:
        if t not in want:
            problems.append(f"{t} was run but not asked for")
    rank = {t: i for i, t in enumerate(order())}
    results.sort(key=lambda r: rank.get(r.get("test"), len(rank)))  # stable: keeps each test's own order
    # As integrity.py does within one job: a tamper test passes when the
    # system refuses to run, which means nothing if the untouched disk (B0)
    # does not run either. B0 may be in another job than the tamper tests.
    base = [r for r in results if r["id"] == "B0"]
    if base and base[0]["result"] != "pass":
        for r in results:
            if r["id"].startswith("T") and r["result"] == "pass":
                r["result"] = "inconclusive"
                r["evidence"] = "B0 (the untouched disk) did not pass, so a refusal proves nothing.\n" + r["evidence"]
    os.makedirs(out, exist_ok=True)
    with open(os.path.join(out, "results.json"), "w") as f:
        json.dump(results, f, indent=2)
    with open(os.path.join(out, "results.md"), "w") as f:
        f.write("| Test | Result | What | Pass criterion |\n| --- | --- | --- | --- |\n")
        for r in results:
            f.write(f"| {r['id']} | **{r['result']}** | {r['title']} | {r['criterion']} |\n")
        f.write("\n### Time per test\n\n| Test | Job | Seconds | Results |\n| --- | --- | --- | --- |\n")
        for t in want:
            for g, s, n in runs.get(t, []) or [("none", "-", "-")]:
                f.write(f"| {t} | {g} | {s} | {n} |\n")
        if problems:
            f.write("\n### Problems\n\n" + "".join(f"- {p}\n" for p in problems))
        for r in results:
            f.write(f"\n### {r['id']}: {r['title']} ({r['result']})\n\n```\n{r['evidence']}\n```\n")
    bad = [r for r in results if r["result"] not in ("pass", "recorded")]
    for p in problems:
        print(p)
    print(f"{len(results)} results from {len(dirs)} jobs, {len(bad)} failed, errored or inconclusive, {len(problems)} problems")
    return 1 if bad or problems else 0


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("command", choices=["plan", "merge"])
    ap.add_argument("--only", default="")
    ap.add_argument("--half", default="all", choices=HALVES)
    ap.add_argument("--out")
    ap.add_argument("dirs", nargs="*")
    a = ap.parse_intermixed_args()
    if a.command == "plan":
        print(json.dumps(plan(a.only, a.half)))
        return 0
    if not a.out:
        sys.exit("merge needs --out")
    return merge(a.out, a.only, a.dirs, a.half)


if __name__ == "__main__":
    sys.exit(main())
