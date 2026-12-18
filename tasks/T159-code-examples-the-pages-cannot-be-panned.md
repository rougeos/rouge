---
id: T159
title: Code examples: the pages cannot be panned in the canvas
status: in-progress
owner: code examples agent
area: kit
created: 2026-12-18
updated: 2026-12-18T07:01Z
---

## Goal

The owner, 2026-12-18, on the code example pages (T148): "I can't pan in the code example pages, so I can't actually see the code." The pages are taller and wider than the stage, and in the owner's canvas they cannot be moved: find out why from the running thing (the owner's scroll gestures are recorded), fix the cause where it lies (the page, the code view's own scrolling, or the stage), and prove it with real scroll input.

## Done when

- [ ] The cause named, from the recorded gestures and a reproduction with real scroll input in the test app: where the scroll went and why the page did not move
- [ ] Every code example page can be moved in both directions with a trackpad in the canvas at the owner's window size, with the pointer anywhere on the page (over a code view included); a long line still scrolls sideways inside its code view
- [ ] A behaviour check with real scroll input holds it: over the code, over the live result and over the margins
- [ ] The workflow run read by the coordinator; landed on main; tried by the coordinator on the Mac's renderer as far as it can be without input, and the owner told what was not tried

## Log

- 2026-12-18T06:54Z started
- 2026-12-18T07:01Z Read the recorded gestures (rec-41, rec-40): about 100 two-finger gestures, most of them vertical (|dy| 100 to 800 pt, |dx| under a fifth of it), some horizontal. The recorder writes each event and each drawn frame, but not where the pointer was, which element took the gesture or the stage's offset (it only follows the testIDs named in KIT_SCROLL_RECORD_KEYS), so the record cannot say where a gesture went; frames were drawn during every gesture. Reading the canvas: an entry with size "content" (every code example page) is not put in the stage's scroll at all. Canvas.tsx gives the stage a <scroll horizontal vertical panning=free> only when the entry has a fixed size (frameSize returns null for "content") or is zoomed; at zoom 100% a content entry sits in a plain clipped view, so a page larger than the stage is cut and nothing can move it. Over a code view, a horizontal gesture still reaches that code view's own horizontal scroller (a long line moves), which is the only thing that moves. To be confirmed with real input next: a check (apps/canvas/test/pan.py) is written and runs first on the unchanged canvas.
- 2026-12-18T07:01Z Cause confirmed with real input (remote run 20261218-070118-e01d: canvas in dev mode, window 1567 x 935 at scale 2, page Code examples/Button, vinput two-finger swipes): the stage is 1310 x 890 points, the page 1440 x 1016, centred across the stage and cut by it, 65 points off each side and 126 off the bottom. Vertical, horizontal and diagonal swipes over a margin, over the live result and over a code view moved nothing (0.0 points); the only thing that moved was a long line inside the Rust code view, under a horizontal swipe over it (its own horizontal scroller). Cause: entries with size "content" are not in the stage's scroll (Canvas.tsx makes the stage a scroll only for a fixed size or a zoom), so the stage clips them and has nothing to pan. Not the nested scrollers: no gesture had an outer scroller to go to. Fix: put content-sized entries in the same panned scroll as sized ones, kept centred across the stage while narrower than it.
