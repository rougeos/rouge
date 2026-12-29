---
id: T2612
title: Screen reader: sliders say one value, and boxes that only arrange are not read
status: queued
owner: reader-boxes
area: kit
created: 2026-12-29
updated: 2026-12-29T13:33Z
parent: T2602
---

## Goal

From the audit of 2026-12-29 (T2602), rows 10 and 11. A slider says "0.6, 60 percent", and menus say "frame, popup, frame". Both come from the framework, so every app has them.

## Done when

- [ ] A slider says its value once, in the words of the app, on Linux and on macOS
- [ ] A box that only arranges is not read, and one that has a name or a role still is

## Log

- 2026-12-29T12:13Z reader-boxes, read from source, nothing built or run. Slider: '0.6' is the Value interface's number (no value text is sent), '60 percent' is Orca's own, computed from the range; the framework sends no words. Orca 50.3 appends its percent to every slider on focus, and says only value text or number on a change. Boxes: every element is keyed, so the renderer makes each a group (panel); only the renderer can make it generic. Both reported to kit-coordinator for a decision, no code changed.
- 2026-12-29T12:13Z Two causes found, both repairs approved by the coordinator. A slider gives no text for its value, so a reader says the bare fraction at each step; it gets one. Boxes that only arrange are told as panels by our renderer; that is changed in our copy of it.
  - At focus the reader adds a percentage of its own. That is its own doing, and the base's coordinator, who builds the reader, knows of it.
- 2026-12-29T12:13Z Both approved by kit-coordinator; building. 1 valueText and percentage; 2 renderer makes unnamed boxes generic.
- 2026-12-29T12:17Z Two commits pushed (573ddb84ea sliders, 4a36732eee boxes; fork branch t2612-generic-boxes 169b9ff0). Hosted jobs started (after on arm64, old code and walk before on x86_64) and a kit run.
- 2026-12-29T13:33Z Trees recorded: only unnamed panels gone (13, 43, 53 lines), nothing added. Orca walk before/after: sliders say 60% / 95% at a change where they said 0.6. Full kit run started.
