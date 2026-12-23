---
id: T674
title: Canvas: a zoomed page scrolls all the way to its edges
status: in-progress
owner: t674-canvas-zoom
area: kit
created: 2026-12-23
updated: 2026-12-23T07:23Z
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
