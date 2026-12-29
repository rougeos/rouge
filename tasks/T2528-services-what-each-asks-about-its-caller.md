---
id: T2528
title: Services: what each asks about its caller is written once
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-29
updated: 2026-12-29T10:35Z
---

## Goal

What every service of ours asks about its caller is written once.

The weekly review (T1389) found the question 'has the caller left' written seven times, in two variants. The rule on who may call (the person at the screen, or the setup) is in two copies, the range of people's numbers in five places, and the writer of a service's state file in three.

When: after the twenty-fourth joint branch and the administrator's question (T878) are on main, because both change these files. One rebuild for all of it.

## Done when

- [ ] One function each in os/peer for: the caller has left, who may call, the state file; the services use them
- [ ] The services' tests are green and unchanged, and the rule on who may call is tested once

## Log

- 2026-12-29T10:35Z started
- 2026-12-29T10:35Z Copies listed; moving each question into os/peer, with no change of rule.
