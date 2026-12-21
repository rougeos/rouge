---
id: T077
title: Text area: a growing area clips to its box at its most lines
status: done
owner: components agent
area: kit
created: 2026-12-17
updated: 2026-12-17T22:51Z
parent: T016
---

## Goal

Found while fixing T016: in the entry Text area: growing, the area at its most lines draws the next line below its box instead of clipping it (it did so before the inset fix too).

The area clips to its box and scrolls inside; the caret's line stays in view while typing past the last line.

## Done when

- [x] No ink below the box at max lines plus one, held by a check on drawn frames at both scales.
- [x] The caret's line is inside the box while typing past the last line, held by a check.
- [x] Checked by the coordinator and on main.

## Log

- 2026-12-17T21:27Z started
- 2026-12-17T21:28Z Cause found, ours: the renderer never clips a text input's own text (paint/content/clip.rs text_clip returns None for any input) and has no vertical scroll inside a text input;
  - its growing field is auto_grow (el/input.rs: the input inside a scroll viewport, max_h on the viewport).
  - Our backend (backend-rune view.rs, Kind::Input) gives the bare multi-line input min_h/max_h, so at its most lines the text simply runs past the box.
  - Fix in the backend: a multi-line input goes inside a scroll viewport.
- 2026-12-17T21:35Z Fix (backend view.rs, multiline_box):
  - a multi-line field is drawn as a scroll viewport (the box: frame, fill, border drawn without taking room, corners, ring as focus-within) holding the input (the padding plus the border's width, the box's least height),
  - so the input keeps the node's key, test id and the box's bounds while its text fits.
  - Snapshot of Text area: growing at scales 1 and 2: the sixth line is clipped, heights unchanged.
  - New check in checks.mjs (a field holding several lines draws nothing in the 14 pt strip below its box): fails on the pictures from before the fix (ink 12 pt tall below the five-line area, light and dark, scales 1 and 2), passes after.
- 2026-12-17T21:41Z Branch kit/t016-clip pushed (9d20adf fix, f753d40 picture check, ce245cb caret check), on main 5de4764.
  - Local, build machine: components and prototypes behaviour 0 FAIL, including messages.field-grows [24, 42, 24], end-in-view-as-field-grows/-shrinks (gap 11.0 every frame),
  - field-grows-again, return-sends-lines and the new messages.caret-in-view-past-fifth-line (12 frames, all overflowing, none outside);
  - snapshots.sh at scales 1 and 2: 0 failed, all checks pass (pair checks included). Not run: the new caret check on the code from before the fix.
- 2026-12-17T21:49Z checked: No ink below the box at max lines plus one, held by a check on drawn frames at both scales.
- 2026-12-17T21:49Z checked: The caret's line is inside the box while typing past the last line, held by a check.
- 2026-12-17T22:04Z Workflow run 50164461033 on kit/t016-clip (ce245cb) passed: build, unit, behaviour, pictures and conformance all success on arm64 and x86_64. Ready for the coordinator.
- 2026-12-17T22:12Z coordinator: the agent's run 50164461033 read (all ten jobs green; behaviour arm64: components 439, messages.caret-in-view-past-fifth-line 13 frames, none with the caret outside the box; field-grows [24, 42, 24]).
  - Rebased on main as kit/land20 for a run on the combined tree before landing; it changes the native module, so it lands with a restart of the canvas.
- 2026-12-17T22:51Z checked: No ink below the box at max lines plus one, held by a check on drawn frames at both scales.
- 2026-12-17T22:51Z checked: The caret's line is inside the box while typing past the last line, held by a check.
- 2026-12-17T22:51Z checked: Checked by the coordinator and on main.
- 2026-12-17T22:51Z done

## Result

On main since 2026-12-17 (bc07c52).

Read by the coordinator before landing: run 50171532904 on the combined tree, all ten jobs green on arm64 and x86_64 (components behaviour 468, Tasks 90, worker 11).

After landing, on the Mac:
- the native module rebuilt at the new renderer pin in 137 s, the canvas reopened from main on the GPU painter with 122 entries from 26 files and no errors in its log;
- the entries rendered from main off screen and looked at.

A multi-line field is drawn as a scroll area holding the input, so at its most lines it clips to its box and scrolls inside;

typing past the fifth line keeps the caret's line inside the box in every drawn frame (13 frames checked), and a picture check holds that nothing is drawn below the box.
