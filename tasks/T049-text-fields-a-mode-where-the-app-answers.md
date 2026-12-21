---
id: T049
title: Text fields: a mode where the app answers before an edit is drawn
status: queued
owner: kit coordinator
area: kit
created: 2026-12-17
updated: 2026-12-17T01:49Z
parent: T032
---

## Goal

The owner (T032, 2026-12-16): "Could text inputs have a controlled and non-controlled mode to choose that behavior depending on the situation?

There are cases where we might want app logic to run sync so that it prevents some characters, but in the default case like a large textbox for a messaging app, we want to be as responsive as possible."

Recorded as the direction in D76 (refinement): drawn at once by default; a field can opt into the app answering first, with no limit.

First a design note in kit/docs:
- how each mode is spelled in React and in the Rust interface (whether it follows value and defaultValue),
- what happens to the caret, the selection, IME composition, paste and undo in the answer-first mode,
- and whether the field should also take rules it applies itself with no trip to the app (digits only, a maximum length, a pattern).

Then the build, with the typing bench showing zero frames where a refused character is drawn.

## Done when

- [ ] A design note with the developer-facing spelling in both interfaces; the owner has seen the summary.
- [ ] Built: the default unchanged; the answer-first mode never draws a refused or reformatted edit (checked on drawn frames, composition included).
- [ ] Checked by the coordinator and on main.
