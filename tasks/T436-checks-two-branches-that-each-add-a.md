---
id: T436
title: Checks: two branches that each add a behaviour part no longer conflict
status: in-progress
owner: unassigned
area: kit
created: 2026-12-22
updated: 2026-12-22T05:20Z
---

## Goal

Every branch that adds a behaviour check edits the same two lines: the list of parts in the behaviour script and the part's place in the shards file. Two such branches always conflict.

Measured on 2026-12-22: four landings in one evening (T384, T390's neighbours, the live queries, T410) each needed a merge of main and another full run, or a conflict resolved by hand at landing, for nothing but those two lines. A full run is about 18 minutes of an agent's wait.

What would lift it: a part declares itself (its name, its shard) in a file of its own or in its check's file, and the list and the shards are read from those, so that two new parts never touch the same line.

## Done when

- [ ] Adding a behaviour part touches no line that another new part touches; shown by merging two branches that each add one.
- [ ] The shard check still holds that every part is in exactly one shard, and the three shards' measured times are unchanged.
- [ ] Checked by the coordinator and on main; kit/docs/ci.md says how a part is added.

## Log

- 2026-12-22T05:20Z started
