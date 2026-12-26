---
id: T1731
title: Compositor: the desktop makes room at its end edge for a column
status: in-progress
owner: t1731-edge
area: kit
created: 2026-12-26
updated: 2026-12-26T17:55Z
parent: T1599
---

## Goal

The clock opens a column beside the desktop: the desktop's end edge moves in by the column's width, over real windows, and back.

The compositor does it. It already keeps the desktop in an area with rounded corners, black outside. How it is done, what it says to the desktop's program and what it hears from it is on the page, section 7: kit/docs/proposals/notifications-and-controls.md.

The movement is the standard one, 0.4 s in and 0.3 s back; with Reduce Motion the edge is there at once.

No window is told of it, resized or drawn again.

## Done when

- [ ] A surface of the desktop's program asks for the end edge and gives it back, and the desktop's area moves there and back at the screen's full rate with real windows in it
- [ ] A press beside the column reaches the column or nothing, and closes it on the cropped desktop and on another screen
- [ ] The lock, a window over the whole screen, the end of the program and a screen that goes give the edge back, each seen
- [ ] The cost of a frame while the edge moves is read at two screen sizes, and is less than a list that scrolls

## Log

- 2026-12-26T17:25Z assigned: t1731-edge
- 2026-12-26T17:26Z started: Branch kit/t1731-edge from origin/kit/joint-hh-2. Reading the design, then the lines between the two programs go to the coordinator before any code.
- 2026-12-26T17:30Z Read the design and the compositor's code. The lines between the two programs are sent to the coordinator; no code before the answer.
  - In the piece file: `area = NAMESPACE`. The program says in, back, and whether motion is reduced; the compositor says in its state line where the edge is, how many asks are over, and why the last one ended.
  - Three points are the coordinator's to decide: whether the word on motion holds for all that the compositor moves, what Command-Space does while the column is in, and where the keyboard goes after it.
- 2026-12-26T17:31Z The lines are accepted and sent to T1732's agent. The word on motion holds for all that the compositor moves. A system key does what it always does and the edge goes back. The keyboard goes back to the window that had it.
- 2026-12-26T17:55Z The compositor's side is written (8e87a5d54, not compiled before): edge.rs, the piece's area key, the feed's lines, input, endings, drawing. The first hosted build runs.
