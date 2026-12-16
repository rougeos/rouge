---
id: T006
title: Switch: the press shows on the thumb only
status: in-progress
owner: components agent
area: kit
created: 2026-12-16
updated: 2026-12-16T22:46Z
---

## Goal

The owner: "the background color track should NOT have a pressed color"; the press shows on the thumb. Also a defect the owner found: a switch with a label shows no press at all, because the row is what is pressed and the pressed style was on the track.

## Done when

- [ ] The track's color is only ever off, on, or the fade between them.
- [ ] The thumb shows the press for the labeled and the unlabeled switch, by pointer and by Space.
- [ ] The same pattern audited in checkbox, radio and rows that hold a control.
- [ ] Checks on drawn frames that fail on the old behavior.
- [ ] Checked by the orchestrator and on `main`.

## Log

- 2026-12-16T22:45Z started
- 2026-12-16T22:46Z Built: a group-active style variant (core state group_press, fill and border) drawn by the backend as live colours set from the group's pointer press, no view run; switch track keeps only off, on and the fade; thumb takes a new knob-pressed token; checkbox and radio rows are groups so a press on the label shows on the box. Suites running, including new drawn-frame checks for the labeled and unlabeled switch and for checkbox and radio labels.
