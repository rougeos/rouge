---
id: T1445
title: Store updates while the page stays open
status: in-progress
owner: Store inventory agent
area: apps
created: 2026-12-24
updated: 2026-12-24T12:36Z
parent: T851
---

## Goal

Find the earliest supported way for a Store page to notice that an older process has exited. Use the two installed trials from T1443 and the current Kit and OS interfaces.

## Done when

- [ ] Identify which existing notifications reach the Store, what each means and whether a local reread is sufficient.
- [ ] Try exit before and after a return, a second launch and a failed read with generated records. Report a small fix or the missing platform signal.

## Log

- 2026-12-24T12:35Z started
- 2026-12-24T12:36Z The app service Watch repeats jobs and the update preference. The running commits and restart state come from List. Kit’s apps.runs names service-manager starts, without a commit or ordering against List. apps.running samples once a second and aggregates multiple copies.
  - Comparing the current main and T1375 Store controllers with both recorded trials, including a late exit and a failed local read.
