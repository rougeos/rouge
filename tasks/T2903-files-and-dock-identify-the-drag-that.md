---
id: T2903
title: Files and Dock — Identify the drag that reached Trash
status: done
owner: kit-coordinator
area: kit
created: 2026-12-31
updated: 2026-12-31T16:42Z
parent: T2885
---

## Goal

Files needs to tell which drag reached Trash before moving anything. For example, leave Downloads selected in Home and drag Documents to the dock. Files must recognize that drag of Documents even though the selection still says Downloads.

T2888 gives Table and IconGrid the ability to offer files. The offer is set before a press. A drop reports paths, and the source has no indication of which offer started or ended. Matching a visible row or a current selection to a path is insufficient.

Please identify a way to associate the drop with one live offer from Files, or explain the missing support. Files will separately check the identities of the items before moving them. Keep ordinary drags copy-only and keep the dock from retaining paths.

This gates only dropping onto Trash. Opening Trash, moving to it by menu or keyboard, and asking Files to empty it can proceed separately in T2884 and T2885.

## Done when

- [x] Give Files a way to match a drop in the dock to the exact drag it started, including a drag from an unselected row. Show how cancellation and completion retire the offer.
- [x] Check with generated items on both Linux targets. A different source, a canceled drag and a repeated request do not authorize moving anything. Report what Files can verify and any remaining limits.

## Log

- 2026-12-31T08:21Z assigned: t2888-drag-files
- 2026-12-31T08:21Z The way, for the agent to prove or refute: a computer has one drag at a time, so Files needs no mark inside the drag.
  - The source hears of its own drag: that it began and which files it carries, then how it ended, dropped or canceled.
  - The dock hands the dropped paths to Files. Files takes them only if they are those of its one live drag, once, and a canceled drag is live no more at once. A drag from another program finds no live drag in Files.
  - The dock keeps no path, and a drag stays a copy for everybody else.
- 2026-12-31T09:52Z The way holds: onOfferStart(offer, drag) and onOfferEnd(isDropped, drag) on View, List, Table, IconGrid (kit/t2903-own-drag). No fork change needed, the renderer already tells the start and the end.
  - Both Linux targets: 20 checks pass (gh-52941487611, gh-52941503874): a panel, another program's window and GTK 4; selection, one unselected row, grid, list, view; Escape, nothing, refused, row or list removed, window closed; another program's drag tells nothing; red without the change (gh-52937525966).
  - The end and the panel's request arrive within 3 ms, either way round. Proposed: Files takes the request while the drag has not ended, or for 5 s after 'dropped', once.
  - One gap: a dragged row that leaves the list's view gets no end. A small renderer patch is proposed in kit/patches/rune/proposed/; checking it now.
- 2026-12-31T09:52Z started
- 2026-12-31T10:04Z The proposed patch was tried: with it the row that left the view is told as dropped, and the other 19 checks pass (gh-52943097235, arm64). Head of kit/t2903-own-drag is ready to read.
- 2026-12-31T10:04Z Read whole by the coordinator. A window now hears when its own drag begins, with exactly what it carries, and how it ends; nobody else does. One fault goes back: if the end of a drag was missed, the next drag of the same row was reported under the old number and stayed open. Repaired, it joins the 86th build.
- 2026-12-31T10:22Z Repaired after review (head 3b63adc140, kit/joint-85 c17a633701 merged): a drag that begins now ends whatever was still open, as canceled, before its own start. The time after 'dropped' is 2 s in the page.
  - Both drag parts, 46 checks, pass on arm64 and x86_64 (gh-52945082401, gh-52945131272); cargo test -p kit-core passes on both (gh-52945172487, gh-52945224298); the two new checks are red without the repair (gh-52945272694).
  - An open drag in a list of 10,000 rows costs 107 ns a batch; 0.21 ms once when rows have moved (gh-52945311205).
- 2026-12-31T10:44Z Read by the coordinator and accepted for the 86th build.
- 2026-12-31T11:50Z assigned: kit-coordinator
- 2026-12-31T11:50Z The work is finished and joined with the other pieces of the next desktop build (86). It waits for that build's full runs and its landing; no agent is at work on it.
- 2026-12-31T16:42Z checked: Give Files a way to match a drop in the dock to the exact drag it started, including a drag from an unselected row. Show how cancellation and completion retire the offer.
- 2026-12-31T16:42Z checked: Check with generated items on both Linux targets. A different source, a canceled drag and a repeated request do not authorize moving anything. Report what Files can verify and any remaining limits.
- 2026-12-31T16:42Z done

## Result

A program hears when its own drag begins, with exactly what it carries, and how it ends. The limits are in kit/docs/drags.md, 'Which drag it was'.
On main in build 86 (77bfc5ef59); its whole runs were green on both processors (desktop 52989870705, kit 52989867073).
