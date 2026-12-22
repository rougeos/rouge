---
id: T348
title: Checks: shape.probe's closed-before-window races on its own log
status: queued
owner: unassigned
area: kit
created: 2026-12-21
updated: 2026-12-22T15:23Z
---

## Goal

A behaviour check races on its own event log.

shape.probe.answered.closed-before-window failed once on 2026-12-21 (kit run 50797330127, first attempt, on a branch that does not touch it): the check's proxy logged "2 open" and "1 closed" within the same millisecond, in the wrong order. On the re-run the same timings came in the right order and it passed.

A check that fails by the order of two lines written in one millisecond costs a re-run each time and teaches people to re-run.

## Done when

- [ ] The check judges the order by something that cannot tie (a sequence number from the proxy, or the events themselves), seen to pass 20 times in a row

## Log

- 2026-12-22T15:23Z Seen again, reported by the apps coordinator, 2026-12-22: run 51071191695 on a branch that changes only tests under apps/, behaviour-2, shape.probe.answered.closed-before-window: 0.037 s 1 open, 0.038 s 2 open, 0.038 s 1 closed. No other failure in that job. A second sighting of the same shape; counted here.
