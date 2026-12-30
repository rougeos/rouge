---
id: T2759
title: Files — Name a new folder in place
status: queued
owner: apps-coordinator
area: apps
created: 2026-12-30
updated: 2026-12-30T07:25Z
parent: T634
---

## Goal

Try New Folder in the current view, with the name editable where that folder appears. Check what happens on Return, Escape and a name conflict before changing how Files creates anything on disk.

## Done when

- [ ] Review the name field, selection, cancellation and conflicts in all three folder views.
- [ ] Verify the installed command, including sorting, focus and a name already in use. Preserve the checks on the created folder in T1187.

## Log

- 2026-12-30T07:25Z Mac reported a request to create folders inline on the Air. The existing Rename control works in all three views. Keep creation and cancellation in this review separate from Open and Save.
