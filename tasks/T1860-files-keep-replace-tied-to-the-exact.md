---
id: T1860
title: Files — Keep Replace tied to the exact spelling of a filename
status: in-progress
owner: Files save agent
area: apps
created: 2026-12-27
updated: 2026-12-27T00:09Z
parent: T943
---

## Goal

T1855 found names that look alike and have different byte sequences. T1857 will match both during search. Review the existing Save and Replace flow beyond the row selection. When the person edits Café to its other spelling, no earlier overwrite confirmation may apply to it.

Use the real dialogRequest and generated folders or a disposable in-memory filesystem with distinct identities. Use a recorder for the answer. No user files, visible windows, permissions or writes to existing documents.

## Done when

- [ ] Exercise existing and missing destinations in both directions. Change only the spelling during a pending lookup and after a conflict. Cover a delayed Replace after the other spelling appears or vanishes. Record exact names, identities and the count of answers.
- [ ] Show a failing comparison using a normalized destination key. Identify any production defect and give the smallest reproducer. Separate filesystem behavior from simulated identities and stop before any real overwrite.

## Log

- 2026-12-27T00:09Z started
