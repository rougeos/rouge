---
id: T055
title: Choose: delete merged work branches on GitHub
status: done
owner: os coordinator
area: os
created: 2026-12-17
updated: 2026-12-17T02:24Z
---

## Goal

Four work branches on GitHub are fully merged into main and no longer needed: base/accounts-fixes, base/sleep-evidence, base/accounts-own-2 and base/layers.

Deleting a branch on GitHub cannot be undone from our side once local copies are gone, so the coordinator asks first. Their commits stay in main's history either way.

## Choice

May the coordinator delete these four merged work branches on GitHub?

1. Yes, and from now on delete a work branch once it is merged, without asking
2. Yes, these four only; keep asking
3. No, keep them

Lean: 1

## Answer

- 2026-12-17T02:20Z option 2: Yes, these four only; keep asking

## Log

- 2026-12-17T02:16Z asked: May the coordinator delete these four merged work branches on GitHub?
  - (1: Yes, and from now on delete a work branch once it is merged, without asking; 2: Yes, these four only; keep asking; 3: No, keep them)
- 2026-12-17T02:20Z answered: option 2 (Yes, these four only; keep asking)
- 2026-12-17T02:24Z done

## Result

The four merged branches are deleted on GitHub (each had no commit missing from main and no build running). The coordinator keeps asking before deleting others, as chosen.
