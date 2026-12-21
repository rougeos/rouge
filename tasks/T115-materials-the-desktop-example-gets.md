---
id: T115
title: Materials: the desktop example gets draggable windows and translucent window chrome
status: done
owner: kit coordinator
area: kit
created: 2026-12-18
updated: 2026-12-18T01:26Z
parent: T061
---

## Goal

The owner, 2026-12-17, on the Materials entries in the canvas: "In the materials: desktop example. Can we do two things: 1. Make the windows draggable. 2. Make the whole window background transcluent using the new materials. Everything outside of the content part."

So in the desktop example the windows can be dragged over the wallpaper and over each other, and a window's whole background (title bar, toolbar, sidebar: everything but its content area) is the translucent material, so that what is behind shows through as it moves;

the content part stays opaque.

## Done when

- [x] In the canvas's desktop example a window follows the pointer when dragged by its title bar, with what is behind it showing through its chrome; the content area is opaque.
- [x] A check holds the drag (a window ends where the pointer took it) and a picture holds the translucent chrome over the wallpaper and over another window.
- [x] The cost of a frame while dragging is measured on the CPU painter and said.
- [x] Checked by the coordinator and on main.

## Log

- 2026-12-18T00:32Z started
- 2026-12-18T00:33Z Branch kit/t115 from origin/main (a31ccc3).
  - Stopped before the drag: onTrack reports element-local points against the element's last drawn place, which lags JS's own by a round trip with the app on a worker, so dragging the element that reports would feed back (overshoot, jitter).
  - Proposed to the coordinator: (1) track carries window-point travel dx/dy (kit-core protocol + backend, ~10 lines); (2) if the round-trip delay is visible, a drag carried on the interface thread.
  - Waiting on the choice; doing the translucent chrome meanwhile.
- 2026-12-18T00:42Z PROTOCOL CHANGE pushed on kit/t115 (d7c...): the track event carries dx, dy (pointer travel since the press, window points) in kit-core protocol.rs, backend range.rs, react elements.ts/reconciler.ts, docs/protocol.md;
  - x/y unchanged. Landing needs the macOS type-check, rebuild and canvas restart.
  - Materials desktop: windows move by their title bars (WindowChromeContext in WindowFrame: material + onBarTrack), pressed window to front, chrome material Today/A/B/C in the menu bar, A by default.
  - Remote run 20261218-004131-61c9: materials behaviour checks all pass (press to front, drags land exactly, no overshoot in any frame, also with the app answering each move 40 ms late).
- 2026-12-18T00:42Z Correction: the protocol change is in commit 9b0... on kit/t115's first commit; head is 18d2948.
  - Drag delay, Linux session, CPU painter, app on its worker, pointer move sent to the session's virtual pointer to the frame showing it drawn (60 moves/s, 3 s): plain opaque chrome scale 1: median 39 ms (2.3 frames), p95 48, worst 56, encode 10.6 ms;
  - scale 2: 59 ms (3.5 frames), worst 75, encode 16.6 ms. With the material chrome: scale 1 103 ms (6.2 frames), encode 42.7 ms (~20 frames/s); scale 2 227 ms (13.6 frames), encode 104 ms (~10 frames/s).
  - With the app answering each move 40 ms late, moves are not coalesced and back up: median 672 ms, worst 1.29 s.
- 2026-12-18T00:42Z (The protocol change's commit is 19a8f61.)
- 2026-12-18T01:08Z CI run 50195104661 on 81022b0 passed on both architectures.
  - Behaviour: all 9 materials checks PASS (press to front, drags land exactly with no overshoot, also with 40 ms late answers), slider checks unchanged (all PASS).
  - Pictures: blur.desktop.sidebar-shows-behind and bar-shows-other-window PASS at both scales, light and dark.
  - Legibility (computed, worst case backdrop fully white or black): dark chrome over a white backdrop is below 4.5:1 for primary text with A (3.9) and C (3.7), B 4.9;
  - secondary text below 4.5 there for all (Today 3.9, A 2.6, B 3.1, C 2.5), and in light C over black (3.6). Reported to the coordinator; not marked done.
- 2026-12-18T01:09Z Coordinator: read the protocol and window-frame changes line by line;
  - replayed the branch's five commits onto main (which now has the sharded workflow) as kit/land28 and pushed for a run on the combined tree; the native module type-checks for macOS.
  - Landing, with the Mac rebuild and the canvas restart, waits for that run.
  - Open after the agent's numbers: the drag is 2.3 frames behind the pointer with opaque chrome at scale 1 and 13.6 with the material at scale 2 on the CPU painter, and moves are not merged when the app is slow;
  - whether to carry drags on the interface thread is put to the owner.
- 2026-12-18T01:26Z checked: In the canvas's desktop example a window follows the pointer when dragged by its title bar, with what is behind it showing through its chrome; the content area is opaque.
- 2026-12-18T01:26Z checked: A check holds the drag (a window ends where the pointer took it) and a picture holds the translucent chrome over the wallpaper and over another window.
- 2026-12-18T01:26Z checked: The cost of a frame while dragging is measured on the CPU painter and said.
- 2026-12-18T01:26Z checked: Checked by the coordinator and on main.
- 2026-12-18T01:26Z done

## Result

The desktop example in the canvas has two windows that drag by their title bars and come to the front when pressed, with everything outside the content as the translucent material and a Today/A/B/C switch (default A).

The track event gained the pointer's travel since the press.

Run 50198754187 on the combined tree read by the coordinator (578 behaviour PASS, the nine materials drag checks among them, 0 FAIL);

landed, the Mac module rebuilt, the canvas restarted healthy (135 entries), and the entry rendered from main on the Mac's renderer and looked at: the wallpaper shows through both windows' chrome and Files through Messages'.

Measured on the CPU painter: 2.3 frames behind the pointer with opaque chrome at 1x, 13.6 with the material at 2x (104 ms a frame). Not measured: the Mac GPU.

Follow-ups: merging queued moves (T119); whether drags are carried on the interface thread, for the owner after feeling it.
