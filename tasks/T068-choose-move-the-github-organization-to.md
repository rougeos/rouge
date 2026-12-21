---
id: T068
title: Choose: move the GitHub organization to the Team plan?
status: done
owner: os coordinator
area: os
created: 2026-12-17
updated: 2026-12-17T05:58Z
---

## Goal

Measured on 2026-12-17 at 05:48 UTC: 20 jobs were running on GitHub and one was waiting.

The organization is on the Free plan, which allows 20 jobs at once across everything: the OS builds, their reproducibility and kernel builds, and the app framework's new checks.

Four OS builds were in their image stage, which uses two jobs each; when they reach their test stage they need four to eight jobs each, so jobs will wait in line and every build gets slower.

The work to shorten a build from 90 to about 50 minutes (T063) makes this worse, because it runs more jobs side by side.

What lifts the limit: the Team plan allows 60 jobs at once (GitHub's documented limits: Free 20, Pro 40, Team 60) and is also what GitHub's announcement names for raising the build cache above 10 GB.

Build minutes stay free on the public repository either way. The Team plan is priced per member; the organization has 1 member(s).

The coordinator did not check today's price (it was 4 dollars per member per month when last known). The other way is our own build machine as a runner, which has no such limit.

## Choice

Move the GitHub organization from Free to Team, for 60 jobs at once instead of 20 and the option of more build cache?

1. Yes, I will upgrade it
2. No, wait for our own build machine
3. No, accept slower builds for now

Lean: 1

## Answer

- 2026-12-17T05:58Z option 1: Yes, I will upgrade it; Told to the coordinator in its session: 'I've upgraded the org to team.' and, for the cache, 'I've set it to 50GB.'

## Log

- 2026-12-17T05:49Z asked: Move the GitHub organization from Free to Team, for 60 jobs at once instead of 20 and the option of more build cache?
  - (1: Yes, I will upgrade it; 2: No, wait for our own build machine; 3: No, accept slower builds for now)
- 2026-12-17T05:58Z answered: option 1 (Yes, I will upgrade it); Told to the coordinator in its session: 'I've upgraded the org to team.' and, for the cache, 'I've set it to 50GB.'
- 2026-12-17T05:58Z done

## Result

The organization is on the Team plan and the repository's cache limit is 50 GB; the coordinator confirmed both through GitHub's API. Recorded as decision D162 and in the agent rules.

Not yet checked: 60 jobs at once under a real load.
