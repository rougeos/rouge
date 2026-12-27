---
id: T1576
title: Lists: a React list in a tall window keeps rows ready where it scrolls to
status: done
owner: kit-coordinator
area: kit
created: 2026-12-26
updated: 2026-12-26T05:26Z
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

- [x] In a window with 60, 80 and 100 rows in view, a flick up and a flick down through a `VirtualList` waits for no row on a hosted runner, and a check counts the waits (red with today's code)
- [x] The rows in view are always inside the band, at any height and in both directions, with a unit test over heights and speeds
- [x] Memory and frame work at 800x600 and in a tall window, before and after, are in `kit/docs/lists.md`

## Log

- 2026-12-26T03:02Z assigned: t1576-list-band
- 2026-12-26T03:02Z started
- 2026-12-26T03:10Z Counted today's waits on a hosted runner: red at 60 and 80 rows in view (100 not reached, the app never went idle). A mounted row is about 8 KB, not 0.25 MB. The renderer mounts 0.75 viewport either side. Plan sent to kit-coordinator.
- 2026-12-26T03:20Z Cause of the list that never rests, shown on today's code (gh-51888787596, 80 rows in view, at rest after a scroll): the frame asks rows 2320..2481 for row 2440, then 2480..2641 for row 2520, again and again, with no range event at all. The renderer needs more than the 200 rows kept, and each answer of onRows trims the rows the other needs.
- 2026-12-26T03:53Z Built on kit/t1576-list-band (head 3c98fc6ad). No waits at 60, 80 and 100 rows in view, flicks down and up at two speeds; unit tests 188 of 188; parts tall-list, lists and range green (gh-51891886696). Eight faults put back and each seen red. Bench and memory in lists.md (gh-51889781557). Whole kit run not started.
- 2026-12-26T03:54Z checked: In a window with 60, 80 and 100 rows in view, a flick up and a flick down through a `VirtualList` waits for no row on a hosted runner, and a check counts the waits (red with today's code)
- 2026-12-26T03:54Z checked: The rows in view are always inside the band, at any height and in both directions, with a unit test over heights and speeds
- 2026-12-26T03:54Z checked: Memory and frame work at 800x600 and in a tall window, before and after, are in `kit/docs/lists.md`
- 2026-12-26T03:54Z Read whole by the coordinator and accepted at 3c98fc6ad (kit/t1576-list-band). It goes into the build after the twenty-second.
  - Job gh-51891886696: with 60, 80 and 100 rows in view, twelve flicks down and up, gentle and hard: no wait, no empty frame, and the list comes to rest.
  - A list renders only the rows that come in: 453 for a hard flick at 100 rows in view, against 17,150 when each kept row is rendered again.
  - Seven planted faults are red, five of them in the unit tests alone or there first.
  - What an app's author must know is in changes.md: an item changed in place no longer shows. None of the apps we ship uses this list.
  - The whole kit run is the joint tree's.
- 2026-12-26T03:54Z assigned: kit-coordinator
- 2026-12-26T04:14Z On the planted faults, counted again in the last job (gh-51891886696): seven, and each is red in the unit tests. Two of them are red in the running list as well: rows rendered again without need, and the cap of 200 rows.
- 2026-12-26T05:26Z done

## Result

On main in 5159c8465: a React list keeps every row in view inside its band, at any height and in both directions, and renders only the rows that come in; kit run 51897486052 and desktop run 51899452460, read job by job.
- With 60, 80 and 100 rows in view a hard flick waits for no row. Before, a list with 80 rows in view asked for the same rows again and again and never came to rest.
- What an app's author must know is in changes.md. None of the apps we ship uses this list.
