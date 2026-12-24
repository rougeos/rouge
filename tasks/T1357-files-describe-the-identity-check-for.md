---
id: T1357
title: Files — Describe the identity check for Trash and Put Back
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-24
updated: 2026-12-24T09:20Z
---

## Goal

The framework documents the time between the last identity comparison and the rename in moveWithoutReplacing. The Trash section promises a replacement will not be moved. The same underlying operation performs these moves.

Apps T1353 showed a controlled case where the original moved after comparison, and Trash renamed the new occupant. T1355 will verify what arrived. Help other callers interpret these results consistently.

## Done when

- [ ] Compare both Trash directions with the native implementation and the existing move contract. Explain what callers can rely on, including which changes are final and when a destination needs a fresh check.
