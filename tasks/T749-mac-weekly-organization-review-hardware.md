---
id: T749
title: Mac weekly organization review — hardware/apple and variant packaging
status: in-progress
owner: mac-coordinator
area: mac
created: 2026-12-23
updated: 2026-12-23T11:03Z
---

## Goal

Read every file under hardware/apple/, os/elements/variants/apple/, os/files/variants/apple/, and os/services/audio-dsp/ (separating main from active branches mac/t600-audio-dsp-v2 and mac/t477-biometrics-varlink).

Identify code in the wrong folder, duplicated helpers, stale docs or READMEs that no longer match main, overgrown modules, inconsistent naming, and missing test/doc placement rules. Rank small behavior-preserving cleanups without disturbing branches in flight.

## Done when

- [ ] Inventory all Mac variant code, elements, files, tests, and docs on main vs active branches
- [ ] Identify out-of-place files, stale docs, duplication, and boundary mismatches with concrete file references
- [ ] Produce a ranked list of small staged follow-ups (safe around T600 and T477) and log findings on the task
