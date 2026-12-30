#!/usr/bin/env python3
"""G7's site for Cosmos (task T2731), run in the booted TEST image: two pages on the
test account's loopback, served by the test, so that no outside site is asked. Each has
a title of its own and a color nothing else on the screen has.

    cosmos-guest.py serve       as the test account: the pages, served and logged
    cosmos-guest.py requests    as the test account: how often each page was asked for, one line of JSON
    cosmos-guest.py unserve     as the test account
"""
import json
import os
import shutil
import subprocess
import sys

# The apps of a person share a loopback with each other, separate from the
# system's (D454). Run the source and its readiness check in that network.
ENTER = "/usr/libexec/rouge-person-net/enter"
WORK = os.path.join(os.environ["XDG_RUNTIME_DIR"], "g7-cosmos")
LOG = WORK + ".log"
UNIT = "g7-cosmos-source"
PORT = 8767
# Path: title. The second is tried offline first, then online.
PAGES = {"first.html": "Rouge article one", "second.html": "Rouge article two"}
# Pure spring green: neither the desktop nor Cosmos's own window has it.
COLOR = "#00ff80"


def run(command):
    return subprocess.run(command, check=True, capture_output=True, text=True, timeout=120).stdout


def serve():
    shutil.rmtree(WORK, ignore_errors=True)
    os.makedirs(WORK)
    for name, title in PAGES.items():
        with open(f"{WORK}/{name}", "w", encoding="utf-8") as f:
            f.write(f"<!DOCTYPE html><meta charset=utf-8><title>{title}</title>"
                    f"<body style='margin:0;background:{COLOR}'><h1>{title}</h1>")
    run(["chmod", "-R", "a+rX", WORK])
    run(["systemd-run", "--user", "--quiet", f"--unit={UNIT}", "--collect",
         "-p", f"StandardError=truncate:{LOG}", "--", ENTER,
         "/usr/bin/python3", "-I", "-u", "-m", "http.server", "-b", "127.0.0.1", "-d", WORK, str(PORT)])
    run([ENTER, "/usr/bin/bash", "-c", f"for i in $(seq 40); do sleep 0.5; (exec 3<>/dev/tcp/127.0.0.1/{PORT}) 2>/dev/null && exit 0; done; exit 1"])


def requests():
    with open(LOG, encoding="utf-8") as f:
        log = f.read()
    print(json.dumps({name: log.count(f"GET /{name}") for name in PAGES}))


def unserve():
    subprocess.run(["systemctl", "--user", "stop", UNIT], timeout=60)
    shutil.rmtree(WORK, ignore_errors=True)
    os.unlink(LOG)


if __name__ == "__main__":
    {"serve": serve, "requests": requests, "unserve": unserve}[sys.argv[1]]()
