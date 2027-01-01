#!/usr/bin/env python3
"""Prints the one table of a job: every stage of WORK/measure.jsonl with its
minutes, dollars, peaks, and the size of the result.

    python3 -I table.py WORK DOLLARS_PER_MINUTE [TARGET]
"""
import json
import math
import os
import sys


def table(rows, price, size=None):
    out = ["| Stage | Minutes | Dollars | Peak memory GB | Peak disk GB | Exit |",
           "| --- | ---: | ---: | ---: | ---: | ---: |"]
    for r in rows:
        minutes = r["seconds"] / 60
        out.append(f"| {r['stage']} | {minutes:.1f} | {minutes * price:.2f} | {r['peak_memory'] / 1e9:.1f} "
                   f"| {r['peak_disk'] / 1e9:.0f} | {r['exit']} |")
    total = sum(r["seconds"] for r in rows) / 60
    out.append(f"| all stages | {total:.1f} | {total * price:.2f} | | | |")
    out.append("")
    # GitHub rounds each job's minutes up; the runner's own setting up is in
    # the job and in no stage.
    out.append(f"At ${price}/minute. GitHub bills the whole job, rounded up to a minute: "
               f"at least {math.ceil(total)} minutes, ${math.ceil(total) * price:.2f}.")
    if size:
        out.append(f"Result: {size[0]} files, {size[1] / 1e6:.0f} MB unpacked.")
    return "\n".join(out)


def result_size(work, target):
    path = os.path.join(work, "result", target, "manifest.txt")
    if not os.path.isfile(path):
        return None
    with open(path) as f:
        sizes = [int(line.split()[1]) for line in f]
    return len(sizes), sum(sizes)


def main(work, price, target=""):
    with open(os.path.join(work, "measure.jsonl")) as f:
        rows = [json.loads(line) for line in f]
    print(table(rows, float(price), result_size(work, target) if target else None))


if __name__ == "__main__":
    main(*sys.argv[1:])
