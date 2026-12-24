---
id: T1368
title: Files — Retire conflicting removal questions across windows
status: in-progress
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T09:37Z
parent: T1365
---

## Goal

A new List for the same app can report a different installation set while an earlier question is open in another Files window. In T1365, confirming that old question dismissed the current one. A late List could also revive the earlier question.

Keep each answer tied to the installation it described. Invalidate a conflicting earlier choice on a later confirmed read. When the evidence is ambiguous, never infer the installation from reply order alone. Keep the existing fresh preflight and service checks.

## Done when

- [ ] Cover a changed secondary installation, delayed replies in both orders, cancellation and closing a reader. An obsolete answer cannot dismiss or submit a current choice. Unchanged sets, including a build change, and other apps keep their questions.
- [ ] Replay the two browsers with a competing Store operation. Only an explicit, current confirmation may send a removal. Keep data erasure unavailable. Check both Linux targets and landing with Kit.

## Log

- 2026-12-24T09:37Z started
