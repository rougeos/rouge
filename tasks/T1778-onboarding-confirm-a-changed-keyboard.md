---
id: T1778
title: Onboarding — Confirm a changed keyboard after setup has already saved one
status: queued
owner: Setup resumption agent
area: apps
created: 2026-12-26
updated: 2026-12-26T20:29Z
parent: T497
---

## Goal

A second keyboard choice leaves the same question marked answered. It can apply to typing while a failed write leaves the old layout on disk. Compare the existing setup flow with the values OS proposes to publish in T1775.

Use the T1769 restart example. Distinguish a switch back to a plain keyboard from a missing answer. Keep any unfinished change for review. No screen changes or writes to system settings.

## Done when

- [ ] Check two changes, a failed save, a delayed answer to an older edit and a restart. Preserve a multi-layout variant and distinguish an empty variant from an unknown one.
- [ ] Give a repeatable comparison with generated choices. Separate what exists now from the proposed OS reply, report any missing facts and keep the T497 preview unchanged.
