#!/usr/bin/env python3
"""Refuses a run that must not start, before any runner is asked for. Reads
GITHUB_REPOSITORY, GITHUB_REF_TYPE, GITHUB_REF, GITHUB_EVENT_NAME, and STAGE,
LABEL, MINUTES (the paid job's time limit). Writes `dollars_per_minute` to
GITHUB_OUTPUT when a paid run may start.

    python3 -I guard.py [runners.toml]
"""
import os
import sys
import tomllib

HERE = os.path.dirname(os.path.realpath(__file__))
REPOSITORY = "rougeos/rouge"
FREE = ("check", "compare", "start")
PAID = ("build", "build-and-rebuild")


def judge(env, runners):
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
    if stage not in PAID:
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
    return None, price


def main(path=os.path.join(HERE, "runners.toml")):
    with open(path, "rb") as f:
        runners = tomllib.load(f)
    why, price = judge(os.environ, runners)
    if why:
        print(f"::error::REFUSED: {why}")
        sys.exit(1)
    if price is not None:
        print(f"a paid run may start: ${price}/minute, at most ${int(os.environ['MINUTES']) * price:.2f} for this job")
        if "GITHUB_OUTPUT" in os.environ:
            with open(os.environ["GITHUB_OUTPUT"], "a") as f:
                f.write(f"dollars_per_minute={price}\n")
    else:
        print("a free stage may start")


if __name__ == "__main__":
    main(*sys.argv[1:])
