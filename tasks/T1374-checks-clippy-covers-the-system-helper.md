---
id: T1374
title: Checks: clippy covers the system helper too
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-24
updated: 2026-12-24T09:51Z
parent: T1346
---

## Goal

The workflow's clippy stage reads the framework's and the compositor's workspaces, but not the system helper's (kit/system).
A hand run in T1346 found four findings there, in folders.rs, power.rs, sound.rs and units.rs.

The helper is held to the same rule as the rest, so that a finding shows on the branch that brings it.

## Done when

- [ ] The four findings are gone, with no change of behavior.
- [ ] The workflow's clippy stage covers kit/system on arm64, with its time told, and is seen to fail for a finding put in.
