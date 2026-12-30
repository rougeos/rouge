---
id: D566
title: Clear successful Files transfers after a short pause
status: decided
date: 2026-12-29
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: [D550]
specs:
  - specs/16-files-app.md
---

# Clear successful Files transfers after a short pause

Show Finished briefly in the same space as the running transfer, then remove the row. When the last row goes away, close the transfer window or clear its summary in the Files sidebar.

**Decided on 29 December 2026 by the owner in T797.**

## Context

Several copies can share a window. The owner had asked for that window to keep its size when one copy finishes. The design still showed the finished copy after the others finished too.

## Options considered

Leave the finished rows in place, or show each successful result briefly and then remove it.

## Why

The owner preferred a brief confirmation.

> Also, we can hide finished transfers after just a little while (if the last transfer, then close the window).

## Consequences

The window shrinks as rows go away. Someone returning later may need to look in the destination to see the copy. Clearing a row leaves the files and the saved result intact.

A full progress bar can precede success. Keep unfinished work, stopped copies, warnings, failures and questions visible. The precise delay is still under review.

## Relationship to earlier decisions

This refines [D550](D550-files-transfer-window.md) and supersedes no decision. [D524](D524-files-transfer-lifetime.md) keeps unfinished work visible after the last browser closes. [D549](D549-files-stopped-folder.md) covers the result of stopping a folder copy.

## Specification

See [Copy and move progress](../specs/16-files-app.md#copy-and-move-progress).
