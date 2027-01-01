#!/usr/bin/env python3
"""Refuses a run that must not start, before any runner is asked for. Reads
GITHUB_REPOSITORY, GITHUB_REF_TYPE, GITHUB_REF, GITHUB_EVENT_NAME, and STAGE,
LABEL, MINUTES (the paid job's time limit). Writes `dollars_per_minute` to
GITHUB_OUTPUT when a paid run may start; for `go-on`, also `run` and `sha256`
of the kept build, from kept.toml, after asking GitHub whose run that was.

A paid run is refused when the sum of spent.md and the job at its time limit
could pass the month's allowance.

    python3 -I guard.py [runners.toml]
"""
import datetime
import json
import os
import re
import sys
import tomllib
import urllib.request

HERE = os.path.dirname(os.path.realpath(__file__))
REPOSITORY = "rougeos/rouge"
FREE = ("check", "plan", "speed", "compare", "start")
PAID = ("build", "build-and-rebuild")
# These two are free for the small target (WHAT=d8) and paid for the browser.
TRIES = ("keep", "go-on")
BRANCH = "kit/t2736-chromium-build"
WORKFLOW = ".github/workflows/chromium.yml"
# The owner, 2027-01-01: at most $100 in the first month.
ALLOWANCE, SINCE, UNTIL = 100.0, datetime.date(2027, 1, 1), datetime.date(2027, 2, 1)


def spent(text):
    """The dollars of spent.md since SINCE; ValueError when its table is not whole."""
    total, running, rows = 0.0, 0.0, 0
    for line in text.splitlines():
        if not re.match(r"\| *\d{4}-", line):
            continue
        day, _, _, _, dollars, after = (cell.strip() for cell in line.strip("| \n").split("|"))
        running, rows = running + float(dollars), rows + 1
        if abs(running - float(after)) > 0.005 or float(dollars) < 0:
            raise ValueError(f"the sum in the row of {day} is not the rows' sum")
        if datetime.date.fromisoformat(day) >= SINCE:
            total += float(dollars)
    if not rows:
        raise ValueError("no rows")
    return total


def judge(env, runners, ledger, today):
    """(why it is refused, or None; dollars a minute, or None)."""
    if env.get("GITHUB_REPOSITORY") != REPOSITORY:
        return "not this repository (a fork or a copy)", None
    if env.get("GITHUB_EVENT_NAME") != "workflow_dispatch":
        return "not started by hand", None
    if env.get("GITHUB_REF_TYPE") != "branch" or not env.get("GITHUB_REF", "").startswith("refs/heads/"):
        return "not a branch of this repository", None
    if env["GITHUB_REF"] == "refs/heads/main":
        return "a build starts from a work branch, never from main", None
    stage, label = env.get("STAGE", ""), env.get("LABEL", "")
    if stage in FREE:
        return None, None
    if stage in TRIES and env.get("WHAT") == "d8":
        return None, None
    if stage not in PAID + TRIES:
        return f"no stage named {stage!r}", None
    if not label:
        return "no runner label: a paid run names its runner", None
    runner = runners.get("runners", {}).get(label)
    if runner is None:
        return f"the runner label {label!r} is not in tools/chromium/runners.toml", None
    price, cap = runner["dollars_per_minute"], runners["max_dollars_per_job"]
    worst = int(env["MINUTES"]) * price
    if not 0 < worst <= cap:
        return f"at its limit of {env['MINUTES']} minutes the job would cost ${worst:.2f}, over ${cap:.2f}", None
    try:
        so_far = spent(ledger)
    except ValueError as e:
        return f"spent.md cannot be read: {e}", None
    if today < UNTIL and so_far + worst > ALLOWANCE:
        return (f"${so_far:.2f} spent and this job could cost ${worst:.2f}: over the ${ALLOWANCE:.0f} "
                f"allowed before {UNTIL}"), None
    return None, price


def kept(entries, key, ask):
    """(why a kept build is refused, or None; its entry). `ask` gets a run's
    record from GitHub."""
    entry = entries.get(key)
    if not entry or not re.fullmatch(r"[0-9a-f]{64}", str(entry.get("sha256", ""))) or not str(entry.get("run", "")).isdigit():
        return f"kept.toml has no whole entry [{key}]", None
    run = ask(entry["run"])
    for name, right in (("path", WORKFLOW), ("head_branch", BRANCH), ("event", "workflow_dispatch")):
        if str(run.get(name, "")).partition("@")[0] != right:
            return f"run {entry['run']} is not one of this workflow and branch: its {name} is {run.get(name)!r}", None
    for name in ("repository", "head_repository"):
        if (run.get(name) or {}).get("full_name") != REPOSITORY:
            return f"run {entry['run']} is not of this repository", None
    return None, entry


def ask_github(run):
    request = urllib.request.Request(f"https://api.github.com/repos/{REPOSITORY}/actions/runs/{run}",
                                     headers={"Authorization": f"Bearer {os.environ['GH_TOKEN']}",
                                              "User-Agent": "chromium-guard"})
    with urllib.request.urlopen(request, timeout=60) as response:
        return json.load(response)


def output(**values):
    if "GITHUB_OUTPUT" in os.environ:
        with open(os.environ["GITHUB_OUTPUT"], "a") as f:
            f.writelines(f"{name}={value}\n" for name, value in values.items())


def main(path=os.path.join(HERE, "runners.toml")):
    with open(path, "rb") as f:
        runners = tomllib.load(f)
    with open(os.path.join(HERE, "spent.md")) as f:
        ledger = f.read()
    why, price = judge(os.environ, runners, ledger, datetime.datetime.now(datetime.timezone.utc).date())
    if not why and os.environ.get("STAGE") in ("go-on", "plan"):
        with open(os.path.join(HERE, "kept.toml"), "rb") as f:
            entries = tomllib.load(f)
        why, entry = kept(entries, f"{os.environ['WHAT']}-{os.environ['TARGET']}", ask_github)
        if not why:
            output(run=entry["run"], sha256=entry["sha256"])
    if why:
        print(f"::error::REFUSED: {why}")
        sys.exit(1)
    if price is not None:
        print(f"a paid run may start: ${price}/minute, at most ${int(os.environ['MINUTES']) * price:.2f} for this job")
        output(dollars_per_minute=price)
    else:
        print("a free stage may start")


if __name__ == "__main__":
    main(*sys.argv[1:])
