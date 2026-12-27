---
id: T2247
title: Files — Preserve a completed transfer beside a conflicting copy
status: queued
owner: apps-transfer-answer
area: apps
created: 2026-12-27
updated: 2026-12-27T23:42Z
parent: T856
---

## Goal

T2187 tried one job at a time. Files can run two. See whether a successful copy or a failure can disappear during the brief database lock that T2191 already handles for a name conflict. Prepare the smallest private code change if it can.

Keep file dispatch, the visible choices and the current shutdown policy intact. Never repeat work to recover its result.

## Done when

- [ ] Use the actual queue, generated files or recording producers and two saved readers. Compare both completion orders and a deliberately busy result write with one live conflict. Record what each reader sees, how often the producer ran and what survives reopening.
- [ ] Prepare a minimal private controller patch if the result is lost. Check a second refusal, a superseded answer, a closed queue and a changed job. Allow at most one extra save per live result. Explain what is safe under current ownership and what still needs the window or shutdown decision.
