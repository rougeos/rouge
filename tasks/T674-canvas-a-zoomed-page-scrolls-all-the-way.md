---
id: T674
title: Canvas: a zoomed page scrolls all the way to its edges
status: in-progress
owner: t674-canvas-zoom
area: kit
created: 2026-12-23
updated: 2026-12-23T07:43Z
---

## Goal

The owner, 2026-12-23: "Canvas bug: zooming in a canvas doesn't let me then scroll to the edges."

With a page zoomed in, every edge of it can be scrolled into view, by trackpad and by wheel, at any zoom and for each kind of page: one with a fixed size, one sized to its content, and one that fills the stage. The focused canvas of the design rounds shares the same stage.

## Done when

- [ ] Each of the three kinds of page, zoomed to 200% and 400%, scrolls until all four edges are in view; held by a check with real input

## Log

- 2026-12-23T07:14Z assigned: t674-canvas-zoom
- 2026-12-23T07:14Z started
- 2026-12-23T07:14Z Started; reading the stage's zoom and the pan check.
- 2026-12-23T07:23Z From the code, not yet measured: a page sized to its content is magnified without taking the magnified room, and loses its centering once zoomed, so its edges are out of the scroll's range; the zoom also asks for its offset again for up to a second, over a person's scroll.
  - Fix, check (zoom.py, part canvas-zoom) and a before/after job pushed on kit/t674-canvas-zoom (0b377a271); the job is 20261223-072329-700e on the remote machine, as a proof.
- 2026-12-23T07:38Z Job 20261223-072329-700e: with the fix, all four edges are reached at 200% and 400% on each kind of page, but a swipe made while the zoom still glides is lost whole (0 of 200 points). Not ready to land.
  - Its before half is void: the base commit was not in the slot, so it ran the fixed canvas too. The cause on main is still only read from the code, not measured.
  - Next: correct the glide and the check; a second job waits for the coordinator's word.
- 2026-12-23T07:39Z The first job, read: every edge of a zoomed page is reached at 200% and 400%, on every kind of page.
  - One fault is left and is being fixed: a scroll begun while the zoom still glides is lost. A second job, with a true comparison against main, goes to the head of the line.
- 2026-12-23T07:43Z bf7c9be37, pushed: a zoom now lays the page out and scrolls the stage once, as it starts; the glide is only drawn over that, so a scroll made during it should be kept. No Rust.
  - The check: a swipe counts as during a zoom only if the page is seen gliding as it starts; the point is held as far as the page's edges allow; swipes go to corners, to save time.
  - Second remote job started with the coordinator's word, its before half pinned to 14a6a8cd1 and stopped if that checkout fails.
