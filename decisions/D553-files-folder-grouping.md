---
id: D553
title: Remember grouping per folder and start Applications grouped by status
status: decided
date: 2026-12-27
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: []
specs:
  - specs/16-files-app.md
---

# Remember grouping per folder and start Applications grouped by status

Files starts with Group By set to None and remembers a different choice for each folder where a person sets one. Applications starts with an override that groups apps by status and places Uninstalled below Installed.

**Status** — Decided on 27 December 2026 by the owner in T771. T1957 follows the change across folders.

## Context

An app can leave data and settings behind when someone removes it. A single alphabetical list mixes those entries with the apps a person can open.

## Options considered

The earlier preview used one sorted list with a Status column. The owner proposed grouping as a separate choice with the same scope as the folder’s sort order.

## Why

The owner wanted uninstalled apps together at the bottom of Applications and a way to change the arrangement for each folder.

## Consequences

Sorting applies within each group. Choosing None in Applications must survive reopening it. A window changing only the sort must preserve the latest saved grouping, even if another window changed it during the visit.

## Relationship to earlier decisions

This follows the visit rules in [D546](D546-files-folder-sort.md). [D530](D530-files-window-views.md) still governs each window’s view. The choices about keeping app data in [D520](D520-files-app-removal.md) are unchanged.

## Specification

See [Folder grouping](../specs/16-files-app.md#folder-grouping).
