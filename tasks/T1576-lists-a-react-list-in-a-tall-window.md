---
id: T1576
title: Lists: a React list in a tall window keeps rows ready where it scrolls to
status: in-progress
owner: t1576-list-band
area: kit
created: 2026-12-26
updated: 2026-12-26T03:10Z
parent: T1566
---

## Goal

A `VirtualList` renders rows ahead of what is shown, so that a frame rarely has to wait for the app's code. In a tall window it does the opposite.

At most 200 rows are kept (`MAX_ROWS` in `kit/packages/react/src/virtualList.tsx`). Where the band is longer than that, `band()` cuts it on the side the list travels to, and keeps the 2.5 viewports behind whole.

Worked out from the code, for a list scrolled down:

- 28 rows in view: 97 or more are ready ahead.
- 50 rows in view: 25 are ready ahead, half a viewport.
- 57 rows in view or more: none.

Scrolled up, it is worse: from 58 rows in view on, the band no longer holds the first rows that are on the screen, so they are asked for again and the frame waits.

A second cost follows. The list renders again when fewer rows than a viewport are left ahead. With the band cut like this, that is true at every change, so the whole band is rendered again each time.

What to look at:

- The rows in view first, then the rows ahead, then the rows behind.
- The renderer itself builds about two viewports either side. Where the cap leaves fewer rows than that, it asks for the missing ones and waits. So the cap has to follow the height, or the renderer's share has to shrink with it.
- What a mounted row costs today: the 0.25 MB behind the cap was measured before T566 and T581.
- What a frame asks for when it does wait: today two and a half viewports in one answer. The rows it needs now, and the rest after it, may be enough.

The apps we ship use the template list, which does not have this: the core builds its rows and no frame waits. This is for apps written with `VirtualList`.

## Done when

- [ ] In a window with 60, 80 and 100 rows in view, a flick up and a flick down through a `VirtualList` waits for no row on a hosted runner, and a check counts the waits (red with today's code)
- [ ] The rows in view are always inside the band, at any height and in both directions, with a unit test over heights and speeds
- [ ] Memory and frame work at 800x600 and in a tall window, before and after, are in `kit/docs/lists.md`

## Log

- 2026-12-26T03:02Z assigned: t1576-list-band
- 2026-12-26T03:02Z started
- 2026-12-26T03:10Z Counted today's waits on a hosted runner: red at 60 and 80 rows in view (100 not reached, the app never went idle). A mounted row is about 8 KB, not 0.25 MB. The renderer mounts 0.75 viewport either side. Plan sent to kit-coordinator.
