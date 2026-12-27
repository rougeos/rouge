---
id: T1501
title: Tests: the desktop's test is one function for each number
status: queued
owner: os-coordinator
area: os
created: 2026-12-24
updated: 2026-12-24T20:27Z
parent: T1389
---

## Goal

t_play (about 1900 lines) is cut at its "# Gnn" comments into one function a number, sharing one context object for the helpers that are local to it now. This is a refactor, not a move.

When: after S7.

## Done when

- [ ] No function in integrity_play.py is longer than about 250 lines.
- [ ] The same IDs and check names as before, read from the tree.
- [ ] One run of the graphics group is green with the same checks in results.json.
