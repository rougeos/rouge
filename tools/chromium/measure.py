#!/usr/bin/env python3
"""Runs one stage and writes what it took to WORK/measure.jsonl: seconds, the
most memory the machine used and the most disk WORK's file system held, both
sampled every 5 seconds. Exits as the stage did.

    python3 -I measure.py WORK NAME -- COMMAND...
"""
import json
import os
import shutil
import subprocess
import sys
import time


def memory_used():
    values = {}
    try:
        with open("/proc/meminfo") as f:
            for line in f:
                key, rest = line.split(":", 1)
                values[key] = int(rest.split()[0]) * 1024
    except OSError:
        return 0
    return values["MemTotal"] - values["MemAvailable"]


def main(work, name, dash, *command):
    assert dash == "--" and command
    os.makedirs(work, exist_ok=True)
    start, memory, disk = time.monotonic(), memory_used(), shutil.disk_usage(work).used
    print(f"== {name}", flush=True)
    process = subprocess.Popen(command)
    while True:
        try:
            code = process.wait(5)
        except subprocess.TimeoutExpired:
            code = None
        memory, disk = max(memory, memory_used()), max(disk, shutil.disk_usage(work).used)
        if code is not None:
            break
    row = {"stage": name, "seconds": round(time.monotonic() - start), "peak_memory": memory,
           "peak_disk": disk, "exit": code}
    with open(os.path.join(work, "measure.jsonl"), "a") as f:
        f.write(json.dumps(row) + "\n")
    sys.exit(code if code >= 0 else 128 - code)


if __name__ == "__main__":
    main(*sys.argv[1:])
