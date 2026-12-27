#!/usr/bin/env python3
"""A CI job's summary from its logs (kit/tests/ci/stage.sh writes them): each stage's exit
status and time, its counts of PASS, FAIL, KNOWN, FIXED and UNJUDGED lines (a timing check on a
runner too loaded to judge it: never a pass) and of WAIT lines (a wait that ran out, tests/lib/waits.py:
zero on main), the snapshot runs' totals, and every FAIL, UNJUDGED and WAIT line verbatim, then
every REPORT line (a measurement kept for comparison, judged by nobody).
Appends Markdown to $GITHUB_STEP_SUMMARY when set, else prints it.

    kit/tests/ci/summary.py LOG_FOLDER TITLE
"""
import os, re, sys

COUNTED = ("PASS", "FAIL", "KNOWN", "FIXED", "UNJUDGED", "WAIT")
LINE = re.compile(rf"^({'|'.join(COUNTED)})\b")
REPORT = re.compile(r"^REPORT\b")
# The snapshot runs' own totals ("[snapshot] 64 entries, 0 failed, ...").
TOTAL = re.compile(r"^\[snapshot\] \d+ entries, \d+ failed")


def main():
    folder, title = sys.argv[1], sys.argv[2]
    stages = []
    tsv = os.path.join(folder, "stages.tsv")
    if os.path.exists(tsv):
        for row in open(tsv, encoding="utf-8"):
            name, code, secs = row.rstrip("\n").split("\t")
            stages.append((name, int(code), int(secs)))
    out = [f"### {title}", "", f"| stage | result | time | {' | '.join(COUNTED)} |", "| --- | --- | --- |" + " --- |" * len(COUNTED)]
    fails, totals, unjudged, waits, reports = [], [], [], [], []
    for name, code, secs in stages:
        counts = dict.fromkeys(COUNTED, 0)
        path = os.path.join(folder, f"{name}.log")
        if os.path.exists(path):
            for line in open(path, encoding="utf-8", errors="replace"):
                if REPORT.match(line):
                    reports.append((name, line.rstrip("\n")[:600]))
                if TOTAL.match(line):
                    totals.append((name, line.rstrip("\n")))
                m = LINE.match(line)
                if m:
                    counts[m.group(1)] += 1
                    if m.group(1) == "FAIL":
                        fails.append((name, line.rstrip("\n")))
                    if m.group(1) == "UNJUDGED":
                        unjudged.append((name, line.rstrip("\n")[:600]))
                    if m.group(1) == "WAIT":
                        waits.append((name, line.rstrip("\n")[:600]))
        result = "passed" if code == 0 else f"failed (exit {code})"
        out.append(f"| {name} | {result} | {secs // 60}m{secs % 60:02d}s | {' | '.join(str(counts[k]) for k in COUNTED)} |")
    if totals:
        out += ["", "Snapshot runs:", "", "```"] + [f"[{n}] {l}" for n, l in totals] + ["```"]
    if fails:
        out += ["", "FAIL lines:", "", "```"] + [f"[{n}] {l}" for n, l in fails] + ["```"]
    if unjudged:
        out += ["", "Not judged (the runner was too loaded to time them; not passes):", "", "```"] + [f"[{n}] {l}" for n, l in unjudged] + ["```"]
    if waits:
        out += ["", "Waits that ran out (none on main; kit/docs/ci.md):", "", "```"] + [f"[{n}] {l}" for n, l in waits] + ["```"]
    if reports:
        out += ["", "Reported, not judged:", "", "```"] + [f"[{n}] {l}" for n, l in reports] + ["```"]
    text = "\n".join(out) + "\n"
    dest = os.environ.get("GITHUB_STEP_SUMMARY")
    if dest:
        with open(dest, "a", encoding="utf-8") as f:
            f.write(text)
    print(text)


if __name__ == "__main__":
    main()
