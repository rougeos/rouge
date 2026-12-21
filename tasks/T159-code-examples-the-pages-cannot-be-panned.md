---
id: T159
title: Code examples: the pages cannot be panned in the canvas
status: done
owner: code examples agent
area: kit
created: 2026-12-18
updated: 2026-12-18T08:16Z
---

## Goal

The owner, 2026-12-18, on the code example pages (T148): "I can't pan in the code example pages, so I can't actually see the code."

The pages are taller and wider than the stage, and in the owner's canvas they cannot be moved: find out why from the running thing (the owner's scroll gestures are recorded), fix the cause where it lies (the page, the code view's own scrolling, or the stage), and prove it with real scroll input.

## Done when

- [x] The cause named, from the recorded gestures and a reproduction with real scroll input in the test app: where the scroll went and why the page did not move
- [x] Every code example page can be moved in both directions with a trackpad in the canvas at the owner's window size, with the pointer anywhere on the page (over a code view included);
  - a long line still scrolls sideways inside its code view
- [x] A behaviour check with real scroll input holds it: over the code, over the live result and over the margins
- [x] The workflow run read by the coordinator; landed on main; tried by the coordinator on the Mac's renderer as far as it can be without input, and the owner told what was not tried

## Log

- 2026-12-18T06:54Z started
- 2026-12-18T07:01Z Read the recorded gestures (rec-41, rec-40): about 100 two-finger gestures, most of them vertical (|dy| 100 to 800 pt, |dx| under a fifth of it), some horizontal.
  - The recorder writes each event and each drawn frame, but not where the pointer was, which element took the gesture or the stage's offset (it only follows the testIDs named in KIT_SCROLL_RECORD_KEYS), so the record cannot say where a gesture went;
  - frames were drawn during every gesture. Reading the canvas: an entry with size "content" (every code example page) is not put in the stage's scroll at all.
  - Canvas.tsx gives the stage a <scroll horizontal vertical panning=free> only when the entry has a fixed size (frameSize returns null for "content") or is zoomed;
  - at zoom 100% a content entry sits in a plain clipped view, so a page larger than the stage is cut and nothing can move it.
  - Over a code view, a horizontal gesture still reaches that code view's own horizontal scroller (a long line moves), which is the only thing that moves.
  - To be confirmed with real input next: a check (apps/canvas/test/pan.py) is written and runs first on the unchanged canvas.
- 2026-12-18T07:05Z Fixed (Canvas.tsx: a content-sized entry goes in the stage's panned scroll, centred across the stage while narrower).
  - Remote run 20261218-070200-0949 (scale 2) and 20261218-070338-6c1c (behaviour.sh --only canvas-pan, scale 1, as CI runs it): all 13 checks pass.
  - The page moves 126 to 130 points (its whole room) under vertical and horizontal swipes from over a margin, over the live result and over a code view whose lines fit;
  - a diagonal over a margin moves it both ways; a long line scrolls inside its code view (310 points, the page still);
  - a swipe toward a code view's start while it is at its start moves the page; the whole page is reachable (bottom edge at the stage's bottom);
  - a small content entry is still centred at the stage's top.
  - Not changed and reported: a diagonal over a code view moves the page on its main axis only (the renderer gives a free pan only to the innermost viewport under the pointer when it scrolls both ways; the code view scrolls one way, so the gesture is locked).
  - Making it pan freely would be a renderer change to how a gesture passes a one-way scroller, shared by every nested scroller: proposed to the coordinator, not built.
- 2026-12-18T07:05Z checked: The cause named, from the recorded gestures and a reproduction with real scroll input in the test app: where the scroll went and why the page did not move
- 2026-12-18T07:05Z checked: Every code example page can be moved in both directions with a trackpad in the canvas at the owner's window size, with the pointer anywhere on the page (over a code view included);
  - a long line still scrolls sideways inside its code view
- 2026-12-18T07:05Z checked: A behaviour check with real scroll input holds it: over the code, over the live result and over the margins
- 2026-12-18T07:19Z Workflow run 50245192442 on 7de06ba6 (started by dispatch: the branch's commits carry [skip ci] so that CI ran once): every job passed on arm64 and x86_64, including behaviour-3 with the new part canvas-pan, conformance (canvas.switch) and pictures.
  - Ready for the coordinator's review; branch kit/t159.
- 2026-12-18T07:21Z Landed on main as a2e1e7ff (signed) on run 50245192442, read by the coordinator (16 of 16).
  - One conflict in the behaviour script's list of parts (the scroll fade's part landed meanwhile) resolved keeping every part. TSX only: the owner's canvas reloaded it, healthy, 155 entries.
  - Not proven on the Mac by the coordinator: panning needs a real trackpad gesture, which is not sent on the owner's Mac;
  - the proof is the check's real swipes on Linux at the owner's window size, and the owner's own try.
  - Left as known: a diagonal swipe that starts over a code view moves the page on one axis only (the renderer locks a gesture to the axis of a one-way scroller under the pointer);
  - at a zoom other than 100% a content-sized entry keeps the old path.
- 2026-12-18T08:16Z checked: The cause named, from the recorded gestures and a reproduction with real scroll input in the test app: where the scroll went and why the page did not move
- 2026-12-18T08:16Z checked: Every code example page can be moved in both directions with a trackpad in the canvas at the owner's window size, with the pointer anywhere on the page (over a code view included);
  - a long line still scrolls sideways inside its code view
- 2026-12-18T08:16Z checked: A behaviour check with real scroll input holds it: over the code, over the live result and over the margins
- 2026-12-18T08:16Z checked: The workflow run read by the coordinator; landed on main; tried by the coordinator on the Mac's renderer as far as it can be without input, and the owner told what was not tried
- 2026-12-18T08:16Z done

## Result

On main. A content-sized entry (the code example pages) pans freely in both directions in the canvas.

Main's run 50251534595 on b9b31acd passed (arm64 and macOS; the x86_64 build too; x86_64 tests did not run there, see T152).

The owner's canvas loads it healthy; a pan with a trackpad was not tried by the coordinator (no synthetic input on the owner's Mac): the behaviour part canvas-pan holds it.

Left: a diagonal swipe that starts over a code view moves one axis; at a zoom other than 100% the old path is kept.
