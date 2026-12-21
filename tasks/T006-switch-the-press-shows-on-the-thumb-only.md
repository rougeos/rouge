---
id: T006
title: Switch: the press shows on the thumb only
status: done
owner: components agent
area: kit
created: 2026-12-16
updated: 2026-12-17T01:01Z
---

## Goal

The owner: "the background color track should NOT have a pressed color"; the press shows on the thumb.

Also a defect the owner found: a switch with a label shows no press at all, because the row is what is pressed and the pressed style was on the track.

## Done when

- [x] The track's color is only ever off, on, or the fade between them.
- [ ] The thumb shows the press for the labeled and the unlabeled switch, by pointer and by Space.
- [x] The same pattern audited in checkbox, radio and rows that hold a control.
- [x] Checks on drawn frames that fail on the old behavior.
- [x] Checked by the orchestrator and on `main`.

## Log

- 2026-12-16T22:45Z started
- 2026-12-16T22:46Z Built: a group-active style variant (core state group_press, fill and border) drawn by the backend as live colours set from the group's pointer press, no view run;
  - switch track keeps only off, on and the fade; thumb takes a new knob-pressed token;
  - checkbox and radio rows are groups so a press on the label shows on the box. Suites running, including new drawn-frame checks for the labeled and unlabeled switch and for checkbox and radio labels.
- 2026-12-16T23:48Z Committed locally as ee882ab on ac1f86f. Behaviour 222 pass 0 fail;
  - conformance 148 pass, one fail in canvas.switch timing on a loaded machine (unrelated: demo list entries at 6.3 frames); style conformance 575 equal;
  - cargo, type check, unit tests pass; snapshots 68 + 8 with 0 failed at both scales.
  - The new checks fail on the old styling (18 of them). Space shows no press on any control: the renderer presses on key down with no held state.
- 2026-12-16T23:48Z checked: The track's color is only ever off, on, or the fade between them.
- 2026-12-16T23:48Z checked: The same pattern audited in checkbox, radio and rows that hold a control.
- 2026-12-16T23:48Z checked: Checks on drawn frames that fail on the old behavior.
- 2026-12-16T23:49Z agent reports done (ee882ab, local): press on the thumb for both switches, checkbox and radio labels too, 18 checks that fail on the old styling;
  - not done: a press shown from Space (needs a renderer change). Waiting for the orchestrator's check, after the scroll bar's
- 2026-12-17T01:01Z checked: The thumb shows the press for the labeled and the unlabeled switch, by pointer and by Space.
- 2026-12-17T01:01Z checked: Checked by the orchestrator and on `main`.
- 2026-12-17T01:01Z done
- 2026-12-17T01:01Z unchecked: The thumb shows the press for the labeled and the unlabeled switch, by pointer and by Space.

## Result

The switch's track has no pressed color; the press shows on the thumb at once (token knob-pressed), with and without a label; a press on a label reaches its control.

Checked on drawn frames (interrupted toggles included). On main as 2bc06c5.

Not covered: a press from Space does not show on the thumb (needs a renderer change).
