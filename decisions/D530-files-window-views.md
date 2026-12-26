---
id: D530
title: Remember the Files view and sidebar width per window
status: decided
date: 2026-12-26
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: []
specs:
  - specs/16-files-app.md
  - specs/10-reactive-data.md
---

# Remember the Files view and sidebar width per window

Save each window’s view and sidebar width in its SQLite row. A new window starts with those choices from the most recently used window.

**Status** — Decided on 26 December 2026 by the owner in T786 and T875.

## Context

Someone can browse pictures in Large Icons and a project in List, then return to either window. Choosing the initial view of a new window is separate from reopening an existing one.

## Options considered

Files could keep a preference for each folder, remember folders within each window or use one view throughout a window.

## Why

The owner preferred starting without folder preferences. A record for each window already contains the information needed to start another with the last choices.

## Consequences

Navigating to another folder keeps the current view. A new window gets its own identity and subsequent changes are independent. Reopening two windows in either order restores each one’s settings. Remembering a sort order is a separate question.

## Relationship to earlier decisions

This builds on [D501](D501-restoring-work-in-apps.md) and [D514](D514-files-folder-views.md) and supersedes neither.

## Specifications

See [Folder views](../specs/16-files-app.md#folder-views) and [Restoring work](../specs/10-reactive-data.md#reopening-with-work-intact).
