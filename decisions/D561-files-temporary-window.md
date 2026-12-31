---
id: D561
title: Offer a temporary Files window or Retry when window storage fails
status: decided
date: 2026-12-28
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: [D554]
specs:
  - specs/16-files-app.md
---

# Offer a temporary Files window or Retry when window storage fails

When Files can read a folder but cannot save a new window because storage is full or busy, offer a temporary window or Retry. The temporary window needs no ongoing notice.

**Decided on 28 December 2026 by the owner in T1207 (Q545).**

## Context and alternatives

Files reserves space for window state. The first allocation can still fail, or another process can hold the database. Someone trying to free space may need Files to open the very folder that contains the files they want to move or remove.

The options were to open a temporary window automatically with a notice, let the person choose between a temporary window and Retry, or offer only Retry.

## Why

The owner chose to offer the choice and explained why the window itself can stay quiet.

> Temporary window doesn't need a notice. This is an edge case.

## Consequences

The temporary window forgets its folder and layout when it closes. Changes to files are real. A fresh launch tries normal storage again. Keep saved visits intact. Retry concerns opening the window only. Transfers still need a durable record, and a failed file operation must never replay automatically.

## Related decisions and specification

This refines [D554](D554-window-state-reserve.md) and supersedes no decision. [Files window state](../specs/16-files-app.md#window-state) treats a failed restore and an incompatible database separately.
