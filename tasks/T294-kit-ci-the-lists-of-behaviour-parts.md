---
id: T294
title: Kit CI: the lists of behaviour parts conflict on every landing; one part a line
status: queued
owner: coordinator
area: kit
created: 2026-12-21
updated: 2026-12-21T05:20Z
---

## Goal

Three landings on 2026-12-21 (the animated number, the dialogs, the canvas reload check) each conflicted with main in the same two places: the one line that lists the behaviour parts in packages/components/test/behaviour.sh, and the one line of shard 2 in kit/tests/ci/behaviour-shards.

Every branch that adds a behaviour check adds a word to the same line, so any two such branches conflict, and each costs an agent a merge and a second run, or the coordinator a hand resolution.

To do: one part a line (or one file a part) in both places, so that two branches adding parts merge without conflict; the check that every part is in exactly one shard stays.

## Done when

- [ ] Two branches that each add a behaviour part merge with no conflict (shown with a test merge)
- [ ] The partition check and the workflow's shards are unchanged in what they run

## Log

- 2026-12-21T04:30Z assigned: coordinator
- 2026-12-21T05:20Z Add to this task: rebalance the shards. Since the motion part landed (T291), the second behaviour shard takes about 19 minutes against 12 for conformance, so it sets the length of every run (measured on run 50731240791). A third shard, or parts moved, so that no job is longer than conformance.
