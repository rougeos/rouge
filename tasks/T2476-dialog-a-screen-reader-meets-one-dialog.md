---
id: T2476
title: Dialog: a screen reader meets one dialog, with its name
status: queued
owner: t2200-system-menu
area: kit
created: 2026-12-28
updated: 2026-12-28T21:01Z
parent: T2200
---

## Goal

Found by T2200's trial on the test PC on 2026-12-28.

On Linux a screen reader meets each dialog of the library as two, one in the other. The outer one has no name.

The outer one is the dimmed ground behind the dialog. It is modal and has no role of its own, and the renderer calls a modal box without one a dialog.

## Done when

- [ ] On Linux each dialog of the library is told as one dialog, with its title as its name, and as modal; seen red without the repair
- [ ] The same is still so on macOS
- [ ] Orca says the dialog once as it opens
