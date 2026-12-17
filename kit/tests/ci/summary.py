#!/usr/bin/env python3
"""A CI job's summary from its logs (kit/tests/ci/stage.sh writes them): each stage's exit
status and time, its counts of PASS, FAIL, KNOWN and FIXED lines, and every FAIL line verbatim.
Appends Markdown to $GITHUB_STEP_SUMMARY when set, else prints it.

    kit/tests/ci/summary.py LOG_FOLDER TITLE
"""
import os, re, sys

LINE = re.compile(r"^(PASS|FAIL|KNOWN|FIXED)\b")


def main():
    folder, title = sys.argv[1], sys.argv[2]
    stages = []
    tsv = os.path.join(folder, "stages.tsv")
    if os.path.exists(tsv):
        for row in open(tsv, encoding="utf-8"):
            name, code, secs = row.rstrip("\n").split("\t")
            stages.append((name, int(code), int(secs)))
    out = [f"### {title}", "", "| stage | result | time | PASS | FAIL | KNOWN | FIXED |", "| --- | --- | --- | --- | --- | --- | --- |"]
    fails = []
    for name, code, secs in stages:
        counts = dict.fromkeys(("PASS", "FAIL", "KNOWN", "FIXED"), 0)
        path = os.path.join(folder, f"{name}.log")
        if os.path.exists(path):
            for line in open(path, encoding="utf-8", errors="replace"):
                m = LINE.match(line)
                if m:
                    counts[m.group(1)] += 1
                    if m.group(1) == "FAIL":
                        fails.append((name, line.rstrip("\n")))
        result = "passed" if code == 0 else f"failed (exit {code})"
        out.append(f"| {name} | {result} | {secs // 60}m{secs % 60:02d}s | {counts['PASS']} | {counts['FAIL']} | {counts['KNOWN']} | {counts['FIXED']} |")
    if fails:
        out += ["", "FAIL lines:", "", "```"] + [f"[{n}] {l}" for n, l in fails] + ["```"]
    text = "\n".join(out) + "\n"
    dest = os.environ.get("GITHUB_STEP_SUMMARY")
    if dest:
        with open(dest, "a", encoding="utf-8") as f:
            f.write(text)
    print(text)


if __name__ == "__main__":
    main()
