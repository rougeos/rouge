---
id: D550
title: Keep all Files transfers in one window
status: refined
date: 2026-12-27
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D566]
refines: [D518, D524]
specs:
  - specs/16-files-app.md
---

# Keep all Files transfers in one window

Files shows all transfers in one window that can collapse into the Files sidebar. Each new transfer joins the others where they are.

**Status** — Decided on 27 December 2026 by the owner in T797. Refined on 29 December 2026 by [D566](D566-files-finished-transfers.md).

## Context

The transfer design let a person split one copy into its own window and bring it back to the group. A copy can continue after the last browser closes. The person needs a way to see its progress and answer a question about a file.

## Options considered

The design round compared individual windows, a combined window and a summary in the sidebar. Closing a window could hide one transfer or collapse the entire group.

## Why

The owner preferred one window and asked to remove the controls for splitting or collapsing individual transfers. The owner also asked that finishing a transfer leave the window the same size.

## Consequences

Closing the transfer window collapses the group into the sidebar. If the last browser closes while work is unfinished, show the group in its own window and disable Close until there is a browser to return to. Stopping one copy still leaves other transfers running.

A completed row keeps its space while it says Finished. [D566](D566-files-finished-transfers.md) sets when that row goes away. A person can no longer arrange the progress of two copies in separate windows.

## Relationship to earlier decisions

This settles the presentation left open in [D518](D518-files-transfer-speeds.md) and refines [D524](D524-files-transfer-lifetime.md) for a single window. It supersedes no decision. [D549](D549-files-stopped-folder.md) describes the result of stopping a folder copy.

See [Copy and move progress](../specs/16-files-app.md#copy-and-move-progress).
