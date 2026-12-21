---
id: T348
title: Checks: shape.probe's closed-before-window races on its own log
status: queued
owner: unassigned
area: kit
created: 2026-12-21
updated: 2026-12-21T13:07Z
---

## Goal

A behaviour check races on its own event log.

shape.probe.answered.closed-before-window failed once on 2026-12-21 (kit run 50797330127, first attempt, on a branch that does not touch it): the check's proxy logged "2 open" and "1 closed" within the same millisecond, in the wrong order. On the re-run the same timings came in the right order and it passed.

A check that fails by the order of two lines written in one millisecond costs a re-run each time and teaches people to re-run.

## Done when

- [ ] The check judges the order by something that cannot tie (a sequence number from the proxy, or the events themselves), seen to pass 20 times in a row
