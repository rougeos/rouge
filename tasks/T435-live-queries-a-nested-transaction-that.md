---
id: T435
title: Live queries: a nested transaction that fails leaves nothing, and a bigint parameter
status: done
owner: live-query agent
area: kit
created: 2026-12-22
updated: 2026-12-22T06:13Z
---

## Goal

Two limits of the live queries, found in T393's review and left out of it.

1. A nested transaction that throws, and whose error the outer transaction catches, still commits its partial writes: the inner one reuses the outer transaction with no savepoint. The reference app does the same. An app that tries one thing, catches the failure and goes on would save half of the thing it gave up.

2. A query parameter that is a bigint throws while the entry's key is built (the key is made with the JSON encoder).

Neither bites the first app today; both will bite silently when they do.

## Done when

- [x] A nested transaction is a savepoint: one that throws leaves nothing of its own writes when the outer transaction goes on; a test fails on today's code first.
- [x] A bigint parameter works in a live query and in its key; a test holds it.
- [x] Checked by the coordinator and on main; an entry in the notes for app authors.

## Log

- 2026-12-22T05:48Z assigned: live-query agent
- 2026-12-22T05:48Z started
- 2026-12-22T05:49Z Branch kit/t435-nested-transaction from origin/main. Tests seen to fail on today's code (remote machine, commit d9e9bad9):
  - a nested transaction that throws, caught by the outer one: its write stayed (before,given up,after).
  - the same two levels down: a,dropped,b.
  - a bigint parameter: the key throws "Do not know how to serialize a BigInt".
  - What node:sqlite takes, checked there (Node 26.15): bigint, Uint8Array and Buffer (blob), booleans (as 1 and 0), undefined and NaN (as null); a Date and a plain object are refused at the bind.
- 2026-12-22T05:50Z Fix on 471a04d7: a nested transaction is a SAVEPOINT, rolled back to and released when it throws, with the tables written before it given back (a table only the undone part wrote is not published); the key writes a bigint and a blob's bytes as tagged objects ({bigint}, {bytes: hex}).
  - Remote machine: typecheck clean, live-query 20 of 20, the whole npm test passes.
  - Kit run started by hand on this commit.
- 2026-12-22T05:50Z checked: A nested transaction is a savepoint: one that throws leaves nothing of its own writes when the outer transaction goes on; a test fails on today's code first.
- 2026-12-22T05:50Z checked: A bigint parameter works in a live query and in its key; a test holds it.
- 2026-12-22T06:12Z Run 50984616516 of the kit workflow on 471a04d7: green on every arm64 job. Read in its logs, not only its color:
  - unit-pictures, npm test: live-query 20 pass, 0 fail, the three T435 tests among them.
  - behaviour-3: live-query.one-frame, one-render, rollback, unrelated: PASS.
  - For the coordinator to read and land.
- 2026-12-22T06:12Z Main moved 8 commits and conflicted in kit/docs/changes.md only (two Notes of the same day): merged, both kept, e151c0ab, [skip ci]. The merge changes nothing in packages/live-query; the run read is the one on 471a04d7.
- 2026-12-22T06:13Z checked: Checked by the coordinator and on main; an entry in the notes for app authors.
- 2026-12-22T06:13Z done

## Result

On main as 11c36408, from head e151c0ab; run 50984616516 on 471a04d7 read green on arm64 (the merge after it changed the changes file only).

A transaction inside another is now a savepoint: one that throws leaves nothing of its own writes and publishes none of the tables only it wrote; the outer one may catch the error and commit the rest. Before, the given-up rows were saved.

A bigint and a blob's bytes work as parameters and are part of a query's key.

Three tests were seen to fail on the old code first; the coordinator read their lines in the run. Spec 10 is updated.

Left alone: a bigint beyond about 2^53 read back from a column throws, because columns come back as plain numbers.
