---
id: T312
title: Compositor: our own cursors instead of the stock arrow
status: done
owner: t253-shell-pieces
area: kit
created: 2026-12-21
updated: 2026-12-22T00:15Z
---

## Goal

On the image, the pointer our compositor draws is its stock arrow (seen in the picture of stage 4's run, 2026-12-21), not our cursor set (D-cursors: SVG cursors of our own, drawn by us, spinners animated at the display's rate).

The compositor draws our cursors: the set under kit/design/cursors, at the output's scale, for the standard cursor shapes a client names (cursor-shape protocol) and for its own grabs; a client's own surface cursor stays allowed where it is not a standard one, as decided.

## Done when

- [ ] Our arrow and the standard shapes drawn by the compositor at 1x and 2x, a check holding it
- [ ] Looked at on the image by the coordinator

## Log

- 2026-12-21T10:05Z assigned: compositor agent
- 2026-12-21T10:07Z started
- 2026-12-21T10:07Z Started on kit/t312-cursors, from main at c1751eff. Read first: D83, the set under kit/design/cursors/ours, docs/window-frames.md ("Cursors ride on this"), the painter protocol, cursor.rs, render.rs and the udev output.
  - Proposal, before building: the painter draws the cursors at run time, as the frames are. No build-time rasterizing, and no SVG renderer in the compositor.
  - Why:
  - It is the mechanism already designed and already in the protocol: rouge_painter_v1 has a kind `cursor` (text: its name; state: an animated cursor's frame; a and b: its hot spot in pixels; at most 256x256). window-frames.md says "There is no second mechanism".
  - D83 asks for our drawings at each display's scale. D208's scales go in steps of 25%, which a set rasterized at build time would have to list one by one (nine sets from 1x to 3x), and still miss a scale added later.
  - The painter draws with our renderer, which already carries an SVG renderer (Rune's resvg fork). So the SVGs are drawn by the same code as the rest of our look. The compositor would otherwise need a second SVG stack (resvg, usvg, tiny-skia: about 15 crates and 1 to 2 MB in its binary), for files that are ours anyway.
  - The wait and progress spinners come as a sheet of phases, as the stuck window's does, and the compositor turns them at the display's rate.
  - What it costs:
  - In the image: the set's SVGs in the painter's bundle, 17 files, under 50 KB. Nothing in the compositor.
  - At run time: about 17 pieces a scale, each at most 64x64 at 2x (16 KB), so about 300 KB in the store. The painter is asked once per new scale or appearance. Switching shapes is a lookup.
  - Without the painter, or while a piece is still being asked: the compositor's built-in arrow, as today.
  - The compositor's part:
  - the cursor-shape names mapped to our set: the 17 drawn plus near ones (e-resize, w-resize, col-resize to ew-resize; n, s, row to ns-resize; ne and sw to nesw-resize; nw and se to nwse-resize; no-drop to not-allowed; the rest to default until T160);
  - our grabs' shapes: the resize grab shows its edge's shape; a move shows the arrow, as on macOS;
  - each piece asked at the output's scale, drawn at the pointer less its hot spot;
  - the spinner cursors from a sheet, animated per frame;
  - a client's own surface cursor drawn as today. Recognizing standard cursors among pictures that clients send is not in this stage, as said.
  - The hardware cursor plane: the udev output already hands its GBM device to Smithay's DrmOutputManager, and our pointer elements are Kind::Cursor, so Smithay may already be using the plane. That needs to be confirmed on the lab machine, which I do not touch.
  - Split between the two sides:
  - Mine: the compositor side, and the test painter (examples/test-painter) drawing recognizable stand-ins, so that the compositor's checks prove the plumbing:
  - the piece under the pointer at scale 1 and 2;
  - text and pointer asked by name get theirs;
  - a resize grab shows its edge;
  - a click lands on the pixel under the hot spot;
  - the spinner turns.
  - In kit/: a cursor piece in the shell-painter (the SVG at the asked scale, the hot spot from data-hot or metadata.json), and the check that the picture under the pointer is our arrow, in kit's painter check (packages/components/test/painter.py, which runs against our compositor). kit/ is outside my usual limits; the coordinator to say who writes it.
- 2026-12-21T10:08Z Coordinator's rulings on the proposal (2026-12-21): (1) the painter draws our cursors at run time, as it draws the frames: the mechanism is already in the painter's protocol and the design says there is no second one; no build-time pictures, no SVG renderer in the compositor. (2) The compositor's agent writes the framework's half too (the painter's cursor piece and its check), since it is one mechanism and the framework's agent is on other work; the coordinator reads both halves. (3) A move shows the arrow, as on macOS (D63). The hardware cursor plane is looked at on real hardware by the base system's coordinator when the image carries this; not a condition of landing.
- 2026-12-21T10:10Z The coordinator's answers, 10:08Z:
  - the painter at run time, as proposed; the built-in arrow stays as the fallback, held by a check (a session whose painter is dead still has a pointer);
  - I write the kit half too, on the same branch: the cursor piece in kit/apps/shell-painter and the check in kit/packages/components/test/painter.py, and nothing else under kit/; the head commit's message names [painter];
  - a move shows the arrow (D63);
  - the name mapping goes in a table in the compositor's docs, with the shapes that fall back to the arrow named;
  - the hardware cursor plane: what would tell goes in this log, and the OS coordinator looks on its PC; not a condition of landing.
  - T292 lands first; main is merged after it.
- 2026-12-21T10:22Z Checks first (4b65d834), a new step `cursors` at 1x and 2x against the test painter's stand-ins. The test painter now answers a cursor with a box in its name's own color, its hot spot a quarter of the way in, marked by one white pixel. The probe gained `cursor-shape NAME` (cursor-shape-v1).
  - On main 20 of them fail:
  - the arrow over nothing;
  - text, pointer, e-resize and col-resize (both ew-resize), zoom-in (the arrow);
  - a resize grab's edge, and a move's arrow;
  - wait turning on the pointer, and progress with its spinner.
  - Two pass on main and are kept as guards: nothing turns once the cursor is text again, and with no painter a pointer is still drawn.
- 2026-12-21T10:34Z Paused for T329 (asked ahead of this). The compositor's side is written and its checks pass locally on pixman (23 of the step's, at 1x and 2x); two more checks added since, the edges of our frame showing their resize shape on hover, seen failing, the change for them built but not run yet. Set aside in a local commit on the branch; nothing pushed.
- 2026-12-21T11:11Z Back on T312 while T329's runs go (T329 pushed).
  - Compositor: two more checks, seen failing, now passing: over our frame's left edge and bottom-left corner the resize shape (before any press). Over no client's surface the cursor is ours (the frame's edge shape or the arrow), not the client's last.
  - Kit half written: kit/apps/shell-painter/scripts/cursors.mjs makes src/cursorSet.ts from the set's SVGs (boxes, hot spots from data-hot or metadata.json, layers of path data with rotations and <use> applied; --check says whether the file agrees); src/cursorPiece.tsx draws a cursor as icons, one a layer; paint.tsx answers a cursor by name, its hot spot in points from the set. kit's pictures cannot hold an <image> yet (docs/pictures.md), so the SVG is not drawn as an image.
  - painter.py: our arrow under the pointer at 1x and 2x (black inside, white edge, the tip at the pointer), and a cursor shown by name painted.
  - The hardware cursor plane, what would tell (not seen yet; for the OS coordinator's PC once the image carries this): drm_info, or /sys/kernel/debug/dri/0/state as root, while the pointer stands over a still desktop: the cursor plane listed with a framebuffer at the pointer's place. Our pointer's elements are Kind::Cursor and the output is made by DrmOutputManager with the GBM device, so Smithay may already use it when the picture fits the plane (commonly 64x64: a 24-point cursor at 2x fits, a 28x40 one does not).
- 2026-12-21T11:53Z Local, not pushed (waiting on T292 to land, then merge main):
  - 4b65d834 checks (seen failing on main, 20).
  - e0c02ff2 more checks: arrow off the window, frame edges' resize shapes (seen failing, 4), and fixes to checks that the always-shown cursor broke: the stand-in now clear above and left of its hot spot, as an arrow; the painter's store checks start the pointer off the output (they count pieces shown: the cursor is one now); the wait cursor read in its arc's band at uneven times (the first reading aliased with the turn on GLES, 1 of 4 runs).
  - 48f7b072 the change, compositor and kit painter.
  - 2c2321d1 painter.py also checks that cursorSet.ts agrees with the SVGs.
  - Locally on 48f7b072's compositor: clippy, the full suite pixman 0 failed, GLES 0 failed but the wait reading (fixed since, cursors step 3 of 3 on GLES).
- 2026-12-21T12:09Z Merged main (T329) into the branch: conflicts in the README, the suite's step list and painter.py, kept both sides (painter.py: T329's shadows-accepted, and our cursor painted where its cursor-refused was).
  - Locally after the merge: clippy, 13 unit tests, full suite pixman 0 failed and GLES 0 failed.
  - Pushed kit/t312-cursors at 0d06fadd (per the coordinator: not waiting on T292). Runs: desktop 50797329982, kit 50797330127 (with the painter's job).
- 2026-12-21T12:43Z Runs on 0d06fadd: desktop 50797329982 success. kit 50797330127: every painter check passed (cursor-set agrees; cursor-under-pointer, shadows-accepted and cursor-painted at 1x and 2x). One failure, in behaviour-2: shape.probe.answered.closed-before-window, events [0.037 1 open] [0.038 2 open] [0.038 1 closed]. That is the kit app's own probe connection closing after its window connection opened, within a millisecond. It is in the app's process, not in what T312 changed, as far as I can tell. Re-running the failed jobs once to see whether it repeats.
- 2026-12-21T13:07Z Re-run of the failed jobs: kit 50797330127 success (attempt 2). shape.probe.answered.closed-before-window passed with the same timings, in the other order within the same millisecond: [0.038 1 closed] [0.038 2 open]. A race in the check's own proxy log, not in T312. Branch kit/t312-cursors ready to land at 0d06fadd.
- 2026-12-21T13:07Z Landed on main (branch head 0d06fadd; desktop run 50797329982 and kit run 50797330127 green, the second on its second attempt: the first failed one check outside this change, shape.probe.answered.closed-before-window, which races on its own event log). Code read by the coordinator.
  - Left for later, not this stage: X11 cursors, a size setting, a canvas entry for the cursors; whether the hardware cursor plane is used is read on real hardware.
  - Display scale (T292) will conflict in the scene's pointer drawing; whichever lands second carries the cursor into the new helper (the cursors agent does that merge).
- 2026-12-21T13:09Z Landed on main as 3b40a7a0 (coordinator). The hardware cursor plane note stays in docs/cursors.md until someone reads drm_info on real hardware. Next: the merge of our cursor into T292's scene helper when T292 comes to land.
- 2026-12-21T14:56Z Seen in a picture from the image (the second play image, by the coordinator and the image agent): our arrow, the resize shapes over a window's edge band, the I-beam over a text field.
- 2026-12-22T00:15Z done

## Result

Closed after the board review of 2026-12-22: each item checked against main.
The compositor draws our cursor set, drawn by the painter at the output's scale. The built-in arrow stays as the fallback.
On main as 3b40a7a0, held by the compositor's `cursors` step at 1x and 2x and by the painter check. The coordinator saw it on the image.
Left for later: X11 cursors, a size setting, and the hardware cursor plane. The cursor theme for other apps is T106.
