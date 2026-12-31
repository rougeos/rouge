---
id: T2818
title: Canvas: an entry's own controls are in the preview window
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-30
updated: 2026-12-31T03:47Z
parent: T2743
---

## Goal

The window that a task's Open Preview opens shows an entry without its controls: a choice of picture, a version, a switch. They exist only for the command line. In T2743 the owner was told of controls that the window does not have: "I don't have any controls to change the version + change the picture. Something is missing."

Every entry's own controls appear in that window, and in the full canvas.

## Done when

- [x] The focused canvas and the full canvas show an entry's controls: a switch for yes or no, a choice for a list, a field for a text or a number
- [x] An entry without controls looks as before
- [ ] Changed from the command line, the controls follow, and the other way round; a hot reload keeps the values

## Log

- 2026-12-30T22:55Z started
- 2026-12-30T22:55Z Read the canvas. Plan: a row of controls under the toolbar, one component for the focused and the full canvas; the knobs' list is told to it by useKnobs.
- 2026-12-30T22:56Z Controls row written and pushed (bbeee8b99c); type check clean; checks run on a hosted arm64 runner (run 52857331544).
- 2026-12-30T23:16Z The controls are in the focused and the full canvas's code, one row for both (head 87c96ae21b). Hosted arm64 checks pass in the real window (run 52859820065); without the change they fail (run 52858856957).
  - On Linux an open preview took the change by hot reload (run 52859228824).
  - To bring it onto a branch with an older canvas, pick bbeee8b99c, 813a21c247, 87c96ae21b: clean onto kit/t2743-look.
- 2026-12-30T23:16Z checked: An entry without controls looks as before
- 2026-12-30T23:22Z checked: The focused canvas and the full canvas show an entry's controls: a switch for yes or no, a choice for a list, a field for a text or a number
- 2026-12-30T23:22Z Seen in pictures from hosted runs: the focused canvas light, dark and narrow, and the full canvas with about twenty controls (the row stops at four lines and scrolls).
  - Not seen in a window: a value set from the command line moving a control. The command line may not change an open canvas, so this rests on both using one store.
- 2026-12-30T23:23Z Read by the coordinator, with its pictures: right, for the 83rd build (kit/t2818-preview-controls, f225a0d995). Not tried in a window on macOS.
- 2026-12-31T00:46Z In the 83rd build (kit/joint-83). Nothing is left for its author; it waits for that build's whole runs.
- 2026-12-31T00:46Z assigned: kit-coordinator
- 2026-12-31T03:47Z On main with the 83rd build of the desktop (6d5310e686). Left: the controls from the command line, and a window on a Mac
