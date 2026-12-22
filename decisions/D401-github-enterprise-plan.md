---
id: D401
title: The GitHub organization is on the Enterprise plan, for 500 jobs at once
status: decided
date: 2026-12-22
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: [D162]
specs: []
---

# D401: The GitHub organization is on the Enterprise plan

The organization that holds this repository moved from GitHub's Team plan to its Enterprise plan, so that many more workflow jobs can run at once. The 50 GB build cache of [D162](D162-github-team-plan-and-50-gb-cache.md) is unchanged.

**Status:** decided and done on 2026-12-22 by the owner, answering task T424.

## The decision, in the owner's words

> "option 2: 2: Enterprise plan; We're now on enterprise."

Earlier the same day the owner had asked the base system's coordinator:

> "If I move the org to enterprise, we still get free actions minutes but get to have 500 jobs at a time?"

## Context

Every build and test of this project runs on GitHub Actions' standard runners, which cost nothing by the minute for a public repository on any plan. What a plan limits is how many jobs run at the same time. The Team plan allows 60 (D162; the free plan 20).

A full run of the base system is about 25 jobs, and a run of the app framework 9 to 17. On 2026-12-22, with 5 to 8 runs of the base in flight for two hours beside the desktop's, the limit was reached: jobs on `main` waited up to 17 minutes for a runner. On 2026-12-18 eight framework runs and two base runs had wanted about 130 jobs against the same 60.

Before the limit was put to the owner, both coordinators cut what they start: pushes that name only the jobs they need, the framework's x86_64 jobs held until arm64 has passed, and a rule that no more than three full runs of the base are in flight together. That rule itself cost waiting (one agent waited 35 minutes for its turn).

## The options

1. **Ask GitHub Support to raise the limit.** Their published limits say they can. Free, but a request the owner would have to file, with no known answer or delay. The coordinator's lean, to be tried first.
2. **The Enterprise plan.** GitHub's published limit for it is 500 standard jobs at once. Priced per seat per month; the organization has one seat.
3. **Larger runners for the heaviest jobs.** They have a limit of their own, but are billed by the minute even on a public repository.
4. **Leave it,** rely on the coordinators' cuts and spacing, and measure again in a week.

## Why this option

The owner chose it and did it in the same answer; no further reason was given. What the owner had asked beforehand shows the two points that mattered: that minutes stay free on the public repository, and the figure of 500 jobs. The coordinator answered both from GitHub's published pages, not from a measurement.

## What it costs, and what was accepted

- The plan's price per seat, for one seat. The price was not checked by the coordinator.
- The figure of 500 is GitHub's published limit. It has not been seen reached, and the first busy night is its measurement.
- At the minute the plan changed, every workflow run in progress on a work branch was cancelled (13:24:49 to 13:25:40 UTC, five runs, none by a push; the run on `main` was not). No agent had cancelled them. That the plan's change caused it is inferred from the time, not confirmed. The cancelled jobs were run again.

## What changes

- The rule that no more than three full runs of the base are in flight is lifted ([agents/ci.md](../agents/ci.md)).
- The rules that keep builds from being started for nothing stay, because they were never about the limit (owner, 2026-12-21: "We get free builds, but we should still take steps to ensure we don't do builds for 0 reason."): an iteration push names its jobs, small changes are batched, a push of Markdown alone starts no run.
- GitHub's API budget (5,000 calls an hour for the one account) is a different limit and is unchanged.

## Links

- [D162](D162-github-team-plan-and-50-gb-cache.md): the Team plan and the 50 GB cache, which this refines.
- [agents/ci.md](../agents/ci.md): the rules for runs, where the limit and what was lifted are written.
