---
id: T1196
title: Files — Let large copy and move requests stop safely before they start
status: queued
owner: Files session agent
area: apps
created: 2026-12-24
updated: 2026-12-24T03:08Z
parent: T856
---

## Goal

T1192 brought a queued stop under 50 ms during final admission, but validating a large selection could still take 316 ms. Let Files respond to cancellation and session shutdown throughout preparation. Keep the ordinary small-copy path simple.

Build on the reviewed T1173 and T1187 changes, including the evidence of the chosen destination. Keep the window and the shared shutdown deadline unchanged.

## Done when

- [ ] Preserve the selected entries, order and directory identities before yielding. A canceled, replaced or superseded group never appears or starts a write. Keep already active jobs and successful writes intact, including during an attempted second submission.
- [ ] Compare ordinary groups and 100,000 files with the previous code, including initial validation, a queue already in use and a view reading progress. Test rates, conflicts, cancellation and closing with generated files. Report remaining long intervals and the cost to ordinary copies.
- [ ] Review the production change, scoped types and tests. Land through Kit on both Linux results. Keep actual sign-out and window interaction in T859 and T856.
