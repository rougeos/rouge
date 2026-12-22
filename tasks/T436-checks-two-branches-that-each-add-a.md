---
id: T436
title: Checks: two branches that each add a behaviour part no longer conflict
status: in-progress
owner: unassigned
area: kit
created: 2026-12-22
updated: 2026-12-22T05:27Z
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
- 2026-12-22T05:27Z Iteration 1: ea8f27fa on kit/t436-parts, [skip ci].
  - Each part is a file packages/components/test/parts/NNN-NAME.sh: 'part NAME SHARD' (a file may declare several, like 010-components.sh: main, menus, desktop, tables), an optional build() run before the session for the parts that run, and run(), whose status is its failures.
  - Files run in their names' order. 990-blur.sh is last because it takes the keyboard away.
  - tasks and worker keep their shard in shards.py's STANDALONE, as stages of their own.
  - tests/ci/behaviour-shards and behaviour.sh's parts=() are gone. live-query's build moved into its file.
  - shards.py reads the declarations. Its check also holds that they are what behaviour.sh --list gives. A part declared twice fails and names both files.
  - Docs: kit/docs/ci.md 'The behaviour shards', making-an-app.md, README.md, packages/components/README.md, agents/ci.md, suite.sh, kit.yml comments, changes.md.
  - Checked:
  - Shown locally: two throwaway branches from ea8f27fa that each add a part file (430-demo-a in shard 2, 430-demo-b in shard 3) merged with no conflict, and shards.py check passed with 50 parts. Branches deleted, never pushed.
  - Probe of a duplicate and a missing shard: both FAIL with the file named.
  - Remote run on ea8f27fa: shards.py check PASS, 48 parts in 3 shards, the same members as main's shards file.
  - behaviour.sh --only live-query,caret,blur exit 0: live-query's own build ran, caret's two scripts ran, blur ran last.
