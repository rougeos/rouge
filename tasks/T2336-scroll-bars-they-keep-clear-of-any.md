---
id: T2336
title: Scroll bars: they keep clear of any rounded corner around them, with nothing to write
status: in-progress
owner: t2336-bar-corners
area: kit
created: 2026-12-28
updated: 2026-12-28T15:24Z
blocked: Two things are left: a popup's own frame is not found yet (Kit's, a small piece after the 64th build), and Preview still writes its number by hand (Apps'). The rest is on main.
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
- [x] What it costs at each layout is measured, on a page with many lists
- [x] A check that goes red when a frame's corner is not found, on Linux and on macOS; docs/scrolling.md and a change note say that nothing is to be written

## Log

- 2026-12-28T08:43Z assigned: t2336-bar-corners
- 2026-12-28T08:43Z started
- 2026-12-28T08:46Z Plan sent to kit-coordinator: the search lives in kit's backend (layout rects of rounded frames and lists), no renderer change. Waiting for the answer.
- 2026-12-28T08:46Z Plan sent to kit-coordinator: the search lives in kit's backend (layout rects of rounded frames and lists), no renderer change. Waiting for the answer.
- 2026-12-28T09:03Z Built: kit's backend finds frame corners and overlays itself (crates/backend-rune/src/corners.rs, no renderer change); written insets taken out on branch kit/t2336-bar-corners (9d3b12e29). First hosted job gh-52262182468: unit tests, typecheck, scroll-bar group, before/after sheet.
- 2026-12-28T09:51Z gh-52266935620 passed: 7 unit tests and every scroll-bar.corner line.
  - With the search off (gh-52267025842) the first-frame test and 8 checks went red.
  - macOS tests passed (gh-52267046273).
  - Cost with 200 lists in rounded frames (gh-52269376966): first frame 5.7 -> 8.1 ms, resize frame 2.5 -> 3.2 ms (renderer's time, headless).
- 2026-12-28T10:18Z Before and after sheets made (gh-52270025842: the places; gh-52273242291: Tasks' details, same before and after). Waiting for the coordinator's look before the whole kit run.
- 2026-12-28T10:49Z Coordinator's look: right. Main merged, materials check set to its reading (7.0; 6.5 by layout) within 0.5, popups said not to hold in scrolling.md. Whole kit run with x86_64 and macOS started on 415a52fd5.
- 2026-12-28T11:38Z First whole run (52279317301): one FAIL, fade.edges.plain-list, which still expected the plain List's bar level with its rows; check updated to the list's ends and seen red with the old rule back (gh-52286055010). Second whole run started.
- 2026-12-28T12:20Z checked: What it costs at each layout is measured, on a page with many lists
- 2026-12-28T12:20Z checked: A check that goes red when a frame's corner is not found, on Linux and on macOS; docs/scrolling.md and a change note say that nothing is to be written
- 2026-12-28T12:20Z Ready to land: kit/t2336-bar-corners 3a3c3776a. Whole kit run 52287007977 passed (arm64, x86_64, macOS). Frame search taken out goes red on Linux (gh-52267025842) and macOS (gh-52293045517). Not ticked: popups' frames are not found (item 1), and apps/preview still writes its number (item 2, the apps coordinator's).
- 2026-12-28T12:46Z Handoff: kit/t2336-bar-corners 3a3c3776a, pushed, passed, waiting to be landed. After landing: tell t061-frost (keep the card's rounded-b-window), remove the worktree.
- 2026-12-28T13:19Z In the 59th build (kit/joint-59a); both whole runs started.
- 2026-12-28T13:44Z On main with the 59th build (dee5decaf).
- 2026-12-28T15:24Z blocked: Two things are left: a popup's own frame is not found yet (Kit's, a small piece after the 64th build), and Preview still writes its number by hand (Apps'). The rest is on main.
