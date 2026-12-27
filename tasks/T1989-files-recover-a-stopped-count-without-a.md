---
id: T1989
title: Files — Recover a stopped count without a second summary write
status: in-progress
owner: Files transfer reviewer
area: apps
created: 2026-12-27
updated: 2026-12-27T07:03Z
parent: T1985
---

## Goal

In T1985 the folder could still say Stopping after all the file answers arrived. Try deriving the result from saved answers and confirmation that folder traversal ended.

Use generated records in the private trial. Keep the production schema, engine and design unchanged.

## Done when

- [ ] Compare a crash on each side of the final answer and the end of the walk. Check an empty folder and a failed acknowledgment. Preserve every saved answer.
- [ ] Repeat the comparison and report when a stopped count is justified and what remains uncertain.

## Log

- 2026-12-27T07:03Z started: Testing the order of Stop, the last saved file answer and a simulated acknowledgment that traversal ended. Each interruption will use a fresh process for the read.
