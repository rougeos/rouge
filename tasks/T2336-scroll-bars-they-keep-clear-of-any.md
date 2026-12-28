---
id: T2336
title: Scroll bars: they keep clear of any rounded corner around them, with nothing to write
status: in-progress
owner: t2336-bar-corners
area: kit
created: 2026-12-28
updated: 2026-12-28T08:46Z
parent: T780
---

## Goal

A list that stands in a frame with rounded corners has a scroll bar that runs into the corner, unless somebody writes a number for it.

The owner, 2026-12-28, on the folder that opens from the dock: "The scrollbar in the popped out folder needs to be rounded corner aware. And we need a standard way to deal with this so that we don't keep on re-implementing the same thing."

Today a list keeps its bar clear of its own rounded corners. A corner that belongs to a frame around the list is not found, and at least six places write the number by hand.

The way to try first: while a frame that crops what is in it is laid out, it says its corners to what stands inside; the bar, which is placed after the layout, reads them and keeps clear at the ends that really meet one. So nothing is written, by us or by an app.

## Done when

- [ ] A scroll bar keeps clear of every rounded corner around its list, the list's own and those of any frame around it, with nothing written by who draws the list
- [ ] The places that write such a number by hand today no longer do, and their pictures are the same or better: the canvas's stage, the table, Tasks, Preview, the materials page, the sidebar
- [ ] What it costs at each layout is measured, on a page with many lists
- [ ] A check that goes red when a frame's corner is not found, on Linux and on macOS; docs/scrolling.md and a change note say that nothing is to be written

## Log

- 2026-12-28T08:43Z assigned: t2336-bar-corners
- 2026-12-28T08:43Z started
- 2026-12-28T08:46Z Plan sent to kit-coordinator: the search lives in kit's backend (layout rects of rounded frames and lists), no renderer change. Waiting for the answer.
- 2026-12-28T08:46Z Plan sent to kit-coordinator: the search lives in kit's backend (layout rects of rounded frames and lists), no renderer change. Waiting for the answer.
