---
id: T865
title: Layout: a view's size as a value an app can follow
status: in-progress
owner: t674-canvas-zoom
area: kit
created: 2026-12-23
updated: 2026-12-23T15:19Z
---

## Goal

An app can know the size of its window's content, or of one view, while it changes.

Preview needs it (T849): an 800 x 500 viewport that is made 1200 x 750 with the picture at Fit must ask the picture helper for a picture of the new size. Today an app gets a view's size only inside an event it handles.

A hook that gives the size in points and changes when the layout does, at most once a frame, and only when the size is another one. A view that is hidden keeps its last size.

## Done when

- [ ] The hook gives the right size on the first frame, after a resize, after a change of the display's scale and in a second view beside the first
- [ ] An app that does not use it pays nothing; one that does draws no extra frame while its size stands still
- [ ] An example in the docs: a picture asked for again only when the drag of the window's edge has ended
- [ ] Green on arm64, x86_64 and macOS; Preview's author told

## Log

- 2026-12-23T14:52Z Design sent to the kit coordinator: useViewSize(ref), undefined until the first layout, with a "settled" form that changes once the size has stood still for 200 ms.
  - Three points wait for the coordinator's ruling. No code before that.
- 2026-12-23T14:53Z The coordinator ruled on the design:
  - undefined until the first layout; "settled" is part of the hook, 200 ms, the first size at once; the right size on the first shown frame of a window that says it is loading, and a view added to an open window does not hold its frame.
  - Two additions: the docs say an off-screen picture gives undefined; a check that a second view beside the first costs no frame while both stand still.
  - The code is written on main once T762 has landed; the first-frame part after the renderer's pin has moved.
- 2026-12-23T15:09Z started
- 2026-12-23T15:09Z T762 is on main. Branch kit/t865-view-size.
- 2026-12-23T15:15Z Written and pushed as da317a0db; first compile and all checks on one hosted run (arm64, x86_64, macOS).
  - The hook, the event `size`, one layout observer on a followed element only, tests, docs with the settled picture example.
  - One change from the design: the wish to follow is a property (`follows_size`), as `handle_of` is, not a bit in `ev`, which the element's next update would clear.
  - A box of 0 by 0 is never sent: that is what a hidden element is laid out as.
  - Type check of the whole kit is clean. Nothing compiled or run yet.
- 2026-12-23T15:19Z Docs: undefined means 'not laid out yet' only, and a hidden element keeps its last size (24c7fbd97, pushed once the run has ended).
