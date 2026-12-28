---
id: D434
title: Rich parental controls for accounts that are not administrators
status: decided
date: 2026-12-27
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D460]
refines: []
specs:
  - specs/00-vision.md
  - specs/41-families.md
---

# D434: Parental controls

Rouge has rich parental controls for accounts that are not administrators. What they do is chosen from what parents lack today.

**Status:** decided on 2026-12-27 by the owner, as a goal of the vision. Not designed, not scheduled. The research is task T1899.

## The decision, in the owner's words

> Also part of the vision: rich parental controls for non admin accounts. Also some research needed here. Maybe particularly on parents subreddits, to understand what parents lack today.

## Options and reasons

The owner stated a goal and gave no reason beyond it. No options were compared.

## What is open

- Which gaps to aim at first (T1899).
- What a child sees of the controls, and what a parent sees of the child. Safety and trust pull in different directions as a child grows up.
- What works without an online account, and whether a parent can answer from another device.
- What the laws on age signals ask of the maker of an operating system.

## What already leans this way

The coordinator's observations: there are administrators and ordinary accounts, every app is known by its identifier and is sandboxed ([D413](D413-nothing-runs-outside-the-sandbox-but-our-own.md)), and a question for an administrator's password exists ([D422](D422-a-restart-with-someone-else-signed-in.md)).

## Links

- [00-vision.md](../specs/00-vision.md)
- [41-families.md](../specs/41-families.md), the research and a proposal
