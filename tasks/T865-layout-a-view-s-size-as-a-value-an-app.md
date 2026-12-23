---
id: T865
title: Layout: a view's size as a value an app can follow
status: queued
owner: t674-canvas-zoom
area: kit
created: 2026-12-23
updated: 2026-12-23T14:26Z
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
