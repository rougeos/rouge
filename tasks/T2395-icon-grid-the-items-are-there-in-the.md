---
id: T2395
title: Icon grid: the items are there in the first frame
status: in-progress
owner: t2395-grid-frame
area: kit
created: 2026-12-28
updated: 2026-12-28T17:28Z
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
- 2026-12-28T16:02Z Job 52330922443: the backend compiles with both proposed patches. Its tests: 134 passed, 1 red.
  - Green among them: the first frame at 7 widths, 240 changes of width, another item width, the kept item, the top.
  - Red: my test of the limit of built items. It looked at the top of the list after two frames, where fewer items are built than it is about. It now looks in the middle, once all are built, at the items the renderer has.
  - Started again, with the job of the Rust faults beside it.
- 2026-12-28T16:11Z Job 52332219205, at fa452e6e9 with both proposed patches: all 804 tests of the core and the backend pass, the six of the grid among them.
  - Job 52330950398, at 723123c8e, the grid's behaviour part, three of its neighbors and the first-frame check:
  - First frame at scales 1 and 2: 10 entries each, none skipped, none red, now without a word on what moves.
  - Behaviour: 176 passed, 5 red. The first frame, both directions of a resize, the arrows right after it, the room narrower than an item and the 10,000 items are green.
  - Four of the red are my check's: its Arabic window had no catalog beside the bundle, so it was in English.
  - The fifth is a fault of my second proposed patch: it looked for the grid directly above a cell, and a box stands between. The patch looks past it now, and the check reads a cell's place again after a resize.
  - The job of the Rust faults stopped at the first one, which was written for the code before the repair; every fault is now tried on a copy first.
  - Started together at 1cee1a804: the behaviour part again, the faults in three jobs, and the measurement of before and after.
- 2026-12-28T16:11Z Asked Kit's coordinator what VoiceOver should be told of the grid: a row element for each line is not cheap, as the readers' tree is built from elements and a line has none. Recommended: on macOS the grid is told as an outline of its items, as long lists are since T1121. It has to be heard in the VM before it lands.
- 2026-12-28T16:13Z macOS, as Kit's coordinator decided: the grid is told there as an outline whose rows are its items (one rule in the core, with a test; no change to the renderer). On Linux it stays a grid with lines and places.
  - Corrected: I had said VoiceOver would say the row's number at each item. In our long lists it was heard to say it on the way in only, and then the names alone (T1121). The change note says that.
  - The sheet for the trial in the macOS VM is written. The trial needs the renderer's pin moved first: the branch does not compile without the two patches.
- 2026-12-28T16:20Z Job 52334296277, at e00d00a60: 805 tests of the core and the backend pass, the new one for macOS among them.
  - Job 52333701261, the Rust faults, each put back alone, each red at the line named beforehand and clean again after:
  - the columns of the frame before: the first frame and each resized one;
  - the list's padding left out: the number the app is told;
  - the old limit of 1,200 built items: of 1,595 items around a view of 638, all 1,595 were built again;
  - the first proposed patch left out: the kept item moved by a line.
- 2026-12-28T16:23Z Job 52333677534, at 1cee1a804: the first-frame check is green at scales 1 and 2 (10 entries each). Behaviour: 179 passed, 3 red.
  - A cell now tells a screen reader its line and its place, also after a resize.
  - The 3 red were asked for wrongly by my check: items from right to left in an Arabic window. The framework mirrors no window yet (Q86), so they are taken out; the left arrow's check stays.
  - Found and not changed: in an Arabic window the left arrow goes to the next item, though the items stand from left to right. So since T777.
  - The two proposed patches are final at d281e370b, and that is told to who moves the pin.
- 2026-12-28T16:24Z For whoever mirrors windows (Q86): in the icon grid the left arrow goes to the next item in a right-to-left language while nothing is mirrored, since T777. It is right once the window is mirrored. Left as it is, as Kit's coordinator says.
- 2026-12-28T16:24Z Job 52333778006, before and after on one machine, each version twice in turn, 10,000 files, painted by the processor. The two rounds of a version agree.
  - Opening: from the press to the first items 39 ms, before 146 and 148. Frames of an empty grid: none, before 2.
  - A resize of 400 points in 40 steps, a frame: 3.9 to 4.0 ms in the middle, before 4.5 to 5.3; the slowest 6.5 to 10.0, before 9.7 to 12.4.
  - The same resize: no batch sent, before 3. The app's processor time 300 to 330 ms, before 570 to 640.
  - Memory, private, a window of 900 by 700: open 58 MB, before 99 and 101; after four resizes 60, before 201 and 204.
  - The largest case, 3,800 by 2,100 at 48 pt, in use: open 91 MB, before 71; after eight views of scrolling 158, before 140. Private there: 197, before 206 and 214.
  - So it takes more memory in use only in a very large window. That figure stands beside the limit now.
- 2026-12-28T16:25Z Head 9fa890479: the memory figure stands beside the limit of kept items. Started on it: the grid's part three times with every package's own tests (52336339967), and fourteen parts that share the selection or the template list (52336377283). The two jobs of the behaviour faults are still running.
- 2026-12-28T16:48Z Faults put back in the grid's behaviour part and its first-frame check (gh-52333729366, gh-52333752310). Clean before and after, but for the three lines on a mirrored window that were wrong in the check itself and are out since d281e370b.
  - Red at the line named beforehand: the kept item left out, records made anew at a new width, the reading direction ignored, the old ruler back (first-frame check: 4 of 10 red), columns not told, lines counted as items, the renderer's patch for the cells' places taken out (reader.a-cell-says-its-line-and-its-place).
  - Not seen: with the columns of the frame before, many.each-frame-has-its-own-lines stayed green, though 17 other lines were red. The check was blind: it measured a line's height from two items that stood in one line, got 0, and found no item in view to judge. Repaired at 125ecd28d: the height is measured first, and a frame with no item in view is wrong. Whether it is now red is for gh-52340452261 to show, running.
- 2026-12-28T16:48Z Neighbors at 9fa890479 (gh-52336377283): 14 parts of lists, tables, the sidebar and assistive reading, 464 passed, 0 red, 0 unjudged. The grid's part three times in a row and the drawings' once (gh-52336339967): 104, 82, 82 passed, 0 red.
  - In the same job the packages' own tests had 3 red of 3,290, all mine: two tests of Files read the grid's records as lines and drove the old ruler, and the grid's test app had a class string in JSX. Repaired at 125ecd28d (here: Files 728 passed and 0 red, 100 not run without a native module; components 255 passed); the whole again in gh-52340452261.
- 2026-12-28T17:01Z Merged with the 64th build's branch (26d86e948) at 08cc042ac. Six files met: the list's code, its elements and the drawn icons' page with rows put in order by dragging (T2060) and T2386, and the tests of Files with the drawn icons (T875).
  - Found in the merge by the types check: a press that brings a row in (T1953) still asked for the grid's old line. It goes by the item now.
  - Here: types clean, Files 731 passed, components 259, react 240, 0 red. The Rust tests (gh-52342719439) and the behaviour parts, the first-frame check and every package's tests (gh-52342747642) run on it.
- 2026-12-28T17:13Z gh-52340452261, at 125ecd28d, ended with its own last line. The grid's part is clean before and after (82 passed, 0 red). With the columns of the frame before, many.each-frame-has-its-own-lines is now red: 24 of 28 frames wrong. So every fault named beforehand has been seen red.
  - Every package's own tests there: 3,283 passed, 0 red, 7 skipped, of 3,290.
- 2026-12-28T17:22Z New branch for the 65th: kit/t2395-65, one commit (7e141a92d) on main at 642944739. The old branch had taken a commit of the joint branch that carries T1922's typing, which is not on main, so it is not to be joined.
  - The change is the same one, compared by its patch id. The final head follows once the renderer's pin with the two additions is there.
- 2026-12-28T17:25Z On the merge with the 64th (08cc042ac). Rust, gh-52342719439: 812 passed, 0 failed, and the interface file it writes is the one on the branch.
  - gh-52342747642: nine behaviour parts, 429 passed, 0 red, 0 unjudged. First-frame check at scales 1 and 2: 11 passed, 0 failed each.
  - That job ended red all the same, for one of the packages' 3,322 tests: canvas, a device scale the window does not take is an error. It is my job's doing: it ran the tests after a session had ended, with the session's SWAYSOCK still set, which that test reads. The same variable set here turns it red, and without it it is green.
- 2026-12-28T17:28Z kit/t2395-65 has T2440 merged as Kit's coordinator asked (2ca3a9f09): what an empty grid shows, unchanged. Its behaviour parts, the first-frame check and the packages' tests run (gh-52347713903). The figures and the faults are sent; the final head waits for the renderer's pin, 19:30Z at the latest.
