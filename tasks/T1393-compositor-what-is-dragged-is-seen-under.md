---
id: T1393
title: Compositor: what is dragged is seen under the pointer
status: in-progress
owner: t1393-drag-picture
area: kit
created: 2026-12-24
updated: 2026-12-24T18:06Z
---

## Goal

When something is dragged out of an app (a file, a text, a browser's tab), the app gives the desktop a small picture of it, which follows the pointer until the drop.

Our compositor takes that picture, tells it the scale, and never draws it. So a drag looks as if nothing were held.

It is also kept from the moment of the request, before the drag is allowed, and is not let go at the end. Both must be right before it is drawn.

How a drag moves windows, what a drop does and which apps may receive it do not change here. The look of the picture is the app's own.

## Done when

- [ ] What an app gives as the picture of its drag is drawn at the pointer, at the place in it that the app says, at the screen's scale and the app's own, over every window, panel and menu and under the pointer itself, with both painters
- [ ] It is there from the drag's first move to its end, and gone at once after a drop, a cancelled drag, Escape, the app's end and the screen's lock, also when the app keeps the picture's surface
- [ ] A request for a drag that is refused leaves no picture, and none is drawn without a drag in progress
- [ ] It takes no press and no pointer, costs nothing while no drag is there, and a drag redraws only what the picture leaves and reaches
- [ ] Checks for all of it on both processor types, with a picture looked at by the coordinator

## Log

- 2026-12-24T10:27Z assigned: t1393-drag-picture
- 2026-12-24T10:27Z started
- 2026-12-24T10:27Z Started: branch kit/t1393-drag-picture from origin/main ef8d4b4c2; reading the compositor.
- 2026-12-24T18:02Z Resumed after the usage limit. Written, not built yet: src/drag.rs (the drag's life), drawing in render.rs, frame callbacks and presentation. Found: the library does not end a drag whose data source the app destroys (Escape in a toolkit), though the protocol says it is cancelled; drag_follow ends it.
- 2026-12-24T18:06Z Pushed ec938e029 (kit/t1393-drag-picture): drawing, the drag's life, step drag_picture. Hosted jobs started: gh-51640408395 (arm64: step, unit tests, clippy, 14 faults), gh-51640417760 (x86_64: step).
