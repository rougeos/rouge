---
id: T2903
title: Files and Dock — Identify the drag that reached Trash
status: queued
owner: t2888-drag-files
area: kit
created: 2026-12-31
updated: 2026-12-31T08:21Z
parent: T2885
---

## Goal

Files needs to tell which drag reached Trash before moving anything. For example, leave Downloads selected in Home and drag Documents to the dock. Files must recognize that drag of Documents even though the selection still says Downloads.

T2888 gives Table and IconGrid the ability to offer files. The offer is set before a press. A drop reports paths, and the source has no indication of which offer started or ended. Matching a visible row or a current selection to a path is insufficient.

Please identify a way to associate the drop with one live offer from Files, or explain the missing support. Files will separately check the identities of the items before moving them. Keep ordinary drags copy-only and keep the dock from retaining paths.

This gates only dropping onto Trash. Opening Trash, moving to it by menu or keyboard, and asking Files to empty it can proceed separately in T2884 and T2885.

## Done when

- [ ] Give Files a way to match a drop in the dock to the exact drag it started, including a drag from an unselected row. Show how cancellation and completion retire the offer.
- [ ] Check with generated items on both Linux targets. A different source, a canceled drag and a repeated request do not authorize moving anything. Report what Files can verify and any remaining limits.

## Log

- 2026-12-31T08:21Z assigned: t2888-drag-files
- 2026-12-31T08:21Z The way, for the agent to prove or refute: a computer has one drag at a time, so Files needs no mark inside the drag.
  - The source hears of its own drag: that it began and which files it carries, then how it ended, dropped or canceled.
  - The dock hands the dropped paths to Files. Files takes them only if they are those of its one live drag, once, and a canceled drag is live no more at once. A drag from another program finds no live drag in Files.
  - The dock keeps no path, and a drag stays a copy for everybody else.
