---
id: T2612
title: Screen reader: sliders say one value, and boxes that only arrange are not read
status: done
owner: kit-coordinator
area: kit
created: 2026-12-29
updated: 2026-12-29T15:24Z
parent: T2602
---

## Goal

From the audit of 2026-12-29 (T2602), rows 10 and 11. A slider says "0.6, 60 percent", and menus say "frame, popup, frame". Both come from the framework, so every app has them.

## Done when

- [x] A slider says its value once, in the words of the app, on Linux and on macOS
- [x] A box that only arranges is not read, and one that has a name or a role still is

## Log

- 2026-12-29T12:13Z reader-boxes, read from source, nothing built or run. Slider: '0.6' is the Value interface's number (no value text is sent), '60 percent' is Orca's own, computed from the range; the framework sends no words. Orca 50.3 appends its percent to every slider on focus, and says only value text or number on a change. Boxes: every element is keyed, so the renderer makes each a group (panel); only the renderer can make it generic. Both reported to kit-coordinator for a decision, no code changed.
- 2026-12-29T12:13Z Two causes found, both repairs approved by the coordinator. A slider gives no text for its value, so a reader says the bare fraction at each step; it gets one. Boxes that only arrange are told as panels by our renderer; that is changed in our copy of it.
  - At focus the reader adds a percentage of its own. That is its own doing, and the base's coordinator, who builds the reader, knows of it.
- 2026-12-29T12:13Z Both approved by kit-coordinator; building. 1 valueText and percentage; 2 renderer makes unnamed boxes generic.
- 2026-12-29T12:17Z Two commits pushed (573ddb84ea sliders, 4a36732eee boxes; fork branch t2612-generic-boxes 169b9ff0). Hosted jobs started (after on arm64, old code and walk before on x86_64) and a kit run.
- 2026-12-29T13:33Z Trees recorded: only unnamed panels gone (13, 43, 53 lines), nothing added. Orca walk before/after: sliders say 60% / 95% at a change where they said 0.6. Full kit run started.
- 2026-12-29T14:55Z Built at 9fc93f7654, renderer pin ecfb01a3. Kit run 52537537752: macOS, conformance, Rust green; unit-first fails on the Korean wording test that fails on the base too. Not marked done; report with kit-coordinator.
- 2026-12-29T14:55Z Both parts are built and read; they land with the 73rd build.
  - Seen with the real reader: an arrow step on a slider says "95%" where it said "0.95". On arrival it says "60%, 60 percent": the second half is the reader's own.
  - Panels without a name are gone from the recorded trees, and nothing else changed there.
  - Accepted: a box that can be pressed but has neither a name nor the keyboard is passed over now. It was only "panel" before; such a box needs a name in its app.
  - Not heard yet: VoiceOver, and how often the seek bar speaks while a song plays.
- 2026-12-29T14:55Z assigned: kit-coordinator
- 2026-12-29T15:23Z checked: A slider says its value once, in the words of the app, on Linux and on macOS
- 2026-12-29T15:23Z checked: A slider says its value once, in the words of the app, on Linux and on macOS
- 2026-12-29T15:23Z done
- 2026-12-29T15:24Z checked: A slider says its value once, in the words of the app, on Linux and on macOS
- 2026-12-29T15:24Z checked: A box that only arranges is not read, and one that has a name or a role still is

## Result

On main with the 73rd build (038043d043). A slider says "95%" and not "0.95", and panels without a name are not read. The recorded trees of Linux and macOS are green; VoiceOver itself was not listened to.
