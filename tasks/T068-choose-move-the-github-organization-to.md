---
id: T068
title: Choose: move the GitHub organization to the Team plan?
status: queued
owner: os coordinator
area: os
created: 2026-12-17
updated: 2026-12-17T05:49Z
blocked: waiting for the owner's answer
waiting: the owner
---

## Goal

Measured on 2026-12-17 at 05:48 UTC: 20 jobs were running on GitHub and one was waiting. The organization is on the Free plan, which allows 20 jobs at once across everything: the OS builds, their reproducibility and kernel builds, and the app framework's new checks. Four OS builds were in their image stage, which uses two jobs each; when they reach their test stage they need four to eight jobs each, so jobs will wait in line and every build gets slower. The work to shorten a build from 90 to about 50 minutes (T063) makes this worse, because it runs more jobs side by side. What lifts the limit: the Team plan allows 60 jobs at once (GitHub's documented limits: Free 20, Pro 40, Team 60) and is also what GitHub's announcement names for raising the build cache above 10 GB. Build minutes stay free on the public repository either way. The Team plan is priced per member; the organization has 1 member(s). The coordinator did not check today's price (it was 4 dollars per member per month when last known). The other way is our own build machine as a runner, which has no such limit.

## Choice

Move the GitHub organization from Free to Team, for 60 jobs at once instead of 20 and the option of more build cache?

1. Yes, I will upgrade it
2. No, wait for our own build machine
3. No, accept slower builds for now

Lean: 1

## Log

- 2026-12-17T05:49Z asked: Move the GitHub organization from Free to Team, for 60 jobs at once instead of 20 and the option of more build cache? (1: Yes, I will upgrade it; 2: No, wait for our own build machine; 3: No, accept slower builds for now)
