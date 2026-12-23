---
id: T634
title: Files — Create a folder and rename an item in Home
status: in-progress
owner: Files actions agent
area: apps
created: 2026-12-23
updated: 2026-12-23T06:15Z
parent: T117
---

## Goal

Let a person make a folder where they are browsing, or rename a single file or folder. Keep the selected item in view.

Start with an interactive design for the name field, keyboard commands and feedback for an unavailable name. T081 records the Finder shortcuts.

The design preview must work with sample items only. The actual operations are a separate task and must never overwrite another item.

## Done when

- [ ] The owner can try New Folder, rename, cancellation and a name conflict through Open Preview and approves the design.
- [ ] Connect the approved design to the real operations, preserve selection and listing speed, and verify keyboard, pointer and error paths.
- [ ] Check the installed app from main on generated folders.

## Log

- 2026-12-23T06:10Z started
- 2026-12-23T06:11Z T081 confirms Shift-Command-N for New Folder and Return for Rename. Escape cancels.
  - Kit Table accepts text in a cell and has no editor. The first round uses Kit’s name dialog with the existing table and selection reveal.
- 2026-12-23T06:11Z The offscreen snapshot needs a native rebuild because the cached module predates the current pin. Started it in the isolated worktree while preparing the interaction.
- 2026-12-23T06:12Z Kit T639 covers initial text selection for a filename. The design can proceed with the existing input while Kit reviews that case.
- 2026-12-23T06:13Z The interactive sample is wired to Files commands, selection and folder history. The draft checks names against all siblings, even under search.
  - Kit typecheck passed. No real directory action is connected.
- 2026-12-23T06:15Z The native module rebuild has passed four minutes. The offscreen draws are queued for the toolbar and both dialog states, including a duplicate folder name.
