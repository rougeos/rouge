---
id: T2395
title: Icon grid: the items are there in the first frame
status: in-progress
owner: t2395-grid-frame
area: kit
created: 2026-12-28
updated: 2026-12-28T15:55Z
parent: T777
---

## Goal

The icon grid does not know its width until it has been drawn once. So a folder that opens as large icons is empty for one frame, and icons follow a window's new width a frame or two late.

It is the library's one component that is left out of the rule that the first frame is the settled one.

To do: the framework's core lays the lines out itself, from the items' width and the room there is, and the grid's invisible ruler goes.

## Done when

- [ ] A folder shown as large icons has all its items in its first frame, at any width
- [ ] A window that is made wider or narrower moves its icons in the same frame, with no frame of an old arrangement
- [ ] The icon grid's entries are judged by the first-frame check like all others

## Log

- 2026-12-28T15:32Z assigned: t2395-grid-frame
- 2026-12-28T15:32Z started
- 2026-12-28T15:37Z Plan sent to the coordinator; nothing built or run yet.
  - One record an item instead of one a line: the renderer's own virtual grid works out the columns in layout, in the same frame.
  - The app hears the number of columns with the range event, before the frame is drawn, and only the keys need it.
  - Open for the coordinator: a small patch on the renderer's fork, the screen reader's rows on macOS, the count in one canvas entry's caption.
- 2026-12-28T15:37Z Plan approved by the coordinator: the renderer's own grid lays the lines out in the frame, the record is an item; two small additions to the renderer; VoiceOver may not become worse.
- 2026-12-28T15:39Z The coordinator approved the plan, the whole of it.
  - The two additions to the renderer go into patches/rune/proposed/; the coordinator moves the fork and the pin, with T1118's.
  - For VoiceOver it may not become worse than today: a trial in the VM, or better, a row element for each line on macOS.
  - The caption's count goes. An item's width may change while the grid is shown, and one check changes it.
  - First job started: the renderer's grid alone, its first frame, its frame at each width of a resize, right to left, and what a step costs.
- 2026-12-28T15:48Z The renderer's grid alone is right in the frame that first has a width and in each frame of a resize (job 52329223403, one frame drawn after each change).
  - First frame: 7 widths from 330 to 3,840 points, 3 scales, 1, 38 and 10,000 items, both directions, none wrong.
  - Resize: 7,832 frames, none wrong. Scrolled away from the top, the first item in view keeps its height. Another item width is right at once.
  - Not as today: in a grid narrower than one item, the item begins at the grid's start and is not centered (18 cases at 64 points of room).
  - A frame whose lines change took 3.4 ms with 10,000 items and 3.7 with 100,000, 1.7 with the same lines; simple items, no painting, no comparison with today's grid yet.
  - The first run of this trial (52328569389) was red by its own fault: its items were 8 points lower than the line it expected.
  - The grid is written on it and the job that builds it with the two proposed patches is started.
- 2026-12-28T15:53Z The branch is at d15f96470: the grid, the two proposed patches with their notes, the checks frame by frame, the documents and the change note.
  - None of its Rust has been compiled yet: job 52329750313 does that, with the core's and the backend's tests, and is still running.
  - Written and waiting for it: the job of the grid's behaviour part and the first-frame check at scales 1 and 2, and two jobs that put the ten faults back one at a time.
- 2026-12-28T15:55Z Job 52329750313 ended red: the backend did not compile, a fault of mine in the list's row keys. The core's tests passed, 677 in 23 files. Repaired.
  - Kit's coordinator accepts the case of a room for less than one item: the item stands at the start and is cut at the grid's edge. It has a line in the component's page and a check of its own (narrow), which also reads the picture beyond the edge.
  - Started: the build with the backend's tests, and the grid's behaviour part with the first-frame check at scales 1 and 2.
- 2026-12-28T15:55Z Correction of the entry before: the core's passed tests in job 52329750313 are 661, in 22 files, none red (I had written 677 in 23, without counting).
