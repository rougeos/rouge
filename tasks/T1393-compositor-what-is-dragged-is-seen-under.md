---
id: T1393
title: Compositor: what is dragged is seen under the pointer
status: done
owner: t1393-drag-picture
area: kit
created: 2026-12-24
updated: 2026-12-25T01:26Z
---

## Goal

When something is dragged out of an app (a file, a text, a browser's tab), the app gives the desktop a small picture of it, which follows the pointer until the drop.

Our compositor takes that picture, tells it the scale, and never draws it. So a drag looks as if nothing were held.

It is also kept from the moment of the request, before the drag is allowed, and is not let go at the end. Both must be right before it is drawn.

How a drag moves windows, what a drop does and which apps may receive it do not change here. The look of the picture is the app's own.

## Done when

- [x] What an app gives as the picture of its drag is drawn at the pointer, at the place in it that the app says, at the screen's scale and the app's own, over every window, panel and menu and under the pointer itself, with both painters
- [x] It is there from the drag's first move to its end, and gone at once after a drop, a cancelled drag, Escape, the app's end and the screen's lock, also when the app keeps the picture's surface
- [x] A request for a drag that is refused leaves no picture, and none is drawn without a drag in progress
- [x] It takes no press and no pointer, costs nothing while no drag is there, and a drag redraws only what the picture leaves and reaches
- [x] Checks for all of it on both processor types, with a picture looked at by the coordinator

## Log

- 2026-12-24T10:27Z assigned: t1393-drag-picture
- 2026-12-24T10:27Z started
- 2026-12-24T10:27Z Started: branch kit/t1393-drag-picture from origin/main ef8d4b4c2; reading the compositor.
- 2026-12-24T18:02Z Resumed after the usage limit. Written, not built yet: src/drag.rs (the drag's life), drawing in render.rs, frame callbacks and presentation. Found: the library does not end a drag whose data source the app destroys (Escape in a toolkit), though the protocol says it is cancelled; drag_follow ends it.
- 2026-12-24T18:06Z Pushed ec938e029 (kit/t1393-drag-picture): drawing, the drag's life, step drag_picture. Hosted jobs started: gh-51640408395 (arm64: step, unit tests, clippy, 14 faults), gh-51640417760 (x86_64: step).
- 2026-12-24T19:10Z Lock case added after merging main (lock.rs ends the drag). Hosted runs passed on 3f74c4397: gh-51649061251 arm64 (300 pass, 0 fail, 349 unit tests, clippy), gh-51649069983 x86_64 (300/0). Now: workflow desktop 51650153385 on a3542adc7, and one lock fault gh-51650150050.
- 2026-12-24T19:27Z Done and ready to land: kit/t1393-drag-picture at a3542adc7. Workflow desktop 51650153385 green on both processor types: every compositor part 0 failed, 0 UNJUDGED; drag_picture 0 failed with each painter. Lock fault caught (gh-51650150050, 6 failed). Report sent to kit-coordinator.
- 2026-12-24T19:34Z Kit coordinator: taken into the thirteenth build at a3542adc7. Desktop run 51650153385 read on every job: green on both processor types; its pictures of a drag over two windows looked at, at scales 1 and 1.5.
- 2026-12-24T20:02Z checked: What an app gives as the picture of its drag is drawn at the pointer, at the place in it that the app says, at the screen's scale and the app's own, over every window, panel and menu and under the pointer itself, with both painters
- 2026-12-24T20:02Z checked: It is there from the drag's first move to its end, and gone at once after a drop, a cancelled drag, Escape, the app's end and the screen's lock, also when the app keeps the picture's surface
- 2026-12-24T20:02Z checked: A request for a drag that is refused leaves no picture, and none is drawn without a drag in progress
- 2026-12-24T20:02Z checked: It takes no press and no pointer, costs nothing while no drag is there, and a drag redraws only what the picture leaves and reaches
- 2026-12-24T20:02Z checked: Checks for all of it on both processor types, with a picture looked at by the coordinator
- 2026-12-24T20:02Z done
- 2026-12-25T01:26Z Seen on the test PC with the thirteenth build: the picture follows the pointer, and is gone when the button is let go.
  - Escape does not end a drag of a link in Chromium, with its window in front or behind: the picture stays until the button is let go. The key did arrive (the same key from the same keyboard closes the launcher).
  - The compositor leaves Escape to the app (src/drag.rs), and this app does nothing with it. On macOS Escape ends every drag. Kit's to decide whether the compositor ends it by itself.

## Result

On main in 981737e67: what is dragged is seen under the pointer, with its pictures looked at at scale 1 and 1.5; kit run 51653501697 on arm64 and macOS, and desktop run 51653505813 on both processor types, read job by job.
In the desktop run two lines of another check failed once on arm64: it looked at a file while that was being written (T426 repairs the check).
Not tried on a real screen or with a real toolkit yet. A drag by touch is still refused.
