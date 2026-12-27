---
id: D546
title: Remember a folder’s sort order for future visits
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

# Remember a folder’s sort order for future visits

Use Name A–Z as the fixed default and give Downloads a visible, changeable Date Modified override, newest first. A window reads the folder’s choice on entry and keeps its own order while it stays there.

**Status** — Decided on 27 December 2026 by the owner in T637.

## Context

Most folders can start alphabetically, while a person opening Downloads often wants the latest arrival. Two windows can show the same folder while someone works through different parts of its contents.

## Options considered

Files could carry the sort order from folder to folder with the window, keep temporary choices per visit, require a separate action to remember an exception or save the sort for each folder. A saved change could immediately reorder every open window or take effect on each window’s next visit.

## Why

The owner wanted a predictable default with a visible exception for Downloads. They suggested reading the order on opening a folder so that an edit in one window leaves the others undisturbed.

## Consequences

A change applies in the window that made it and on future visits. The same folder can appear in two different orders at once. Resetting Downloads to Name A–Z must survive reopening it. Reusing a folder’s old path must not give its successor the previous folder’s preference.

## Relationship to earlier decisions

This resolves Q507. [D530](D530-files-window-views.md) continues to govern the view and sidebar of each window. Restoring a window is covered by [D501](D501-restoring-work-in-apps.md).

## Specification

See [Folder sort options](../specs/16-files-app.md#folder-sort-options).
