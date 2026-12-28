---
id: D556
title: Open a new Files window in the current folder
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

# Open a new Files window in the current folder

When someone chooses New Window in Files, start the new window in the folder shown by the window that received the command.

**Decided on 27 December 2026 by the owner in T1709.**

## Context and alternatives

The initial preview started the second window in Home. The alternative was to open the current folder again, so both windows would start in the same place.

## Why

The owner preferred the current folder after reviewing the first design.

> Let's start new window in current folder.

## Consequences

The command needs the folder at the time of the request. Each window still needs its own identity and navigation history. Someone who wants Home can choose it in the sidebar.

On 28 December 2026 the owner approved the second preview in T1709. The new window starts with nothing selected. The File button beside Search was only there to try the command in the preview.

## Related decisions and specification

This supersedes no earlier decision. [D530](D530-files-window-views.md) covers the view and sidebar width. Restoring a known window and opening a folder requested by another app retain their own rules in [Files](../specs/16-files-app.md#folder-views).
