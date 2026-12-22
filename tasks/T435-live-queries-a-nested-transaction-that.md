---
id: T435
title: Live queries: a nested transaction that fails leaves nothing, and a bigint parameter
status: queued
owner: live-query agent
area: kit
created: 2026-12-22
updated: 2026-12-22T05:48Z
---

## Goal

Two limits of the live queries, found in T393's review and left out of it.

1. A nested transaction that throws, and whose error the outer transaction catches, still commits its partial writes: the inner one reuses the outer transaction with no savepoint. The reference app does the same. An app that tries one thing, catches the failure and goes on would save half of the thing it gave up.

2. A query parameter that is a bigint throws while the entry's key is built (the key is made with the JSON encoder).

Neither bites the first app today; both will bite silently when they do.

## Done when

- [ ] A nested transaction is a savepoint: one that throws leaves nothing of its own writes when the outer transaction goes on; a test fails on today's code first.
- [ ] A bigint parameter works in a live query and in its key; a test holds it.
- [ ] Checked by the coordinator and on main; an entry in the notes for app authors.

## Log

- 2026-12-22T05:48Z assigned: live-query agent
