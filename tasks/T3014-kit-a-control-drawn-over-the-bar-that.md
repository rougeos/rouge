---
id: T3014
title: Kit: a control drawn over the bar that moves a window keeps its press
status: in-progress
owner: t3014-over-bar
area: kit
created: 2027-01-01
updated: 2027-01-01T09:34Z
---

## Goal

kit/crates/backend-rune/src/shape.rs tells the desktop which part of a window moves it: the moves_window nodes, less the controls inside them, the window’s own controls and overlays. A control that is drawn over the bar from elsewhere in the tree is not left out. The desktop then takes its press and the app never sees it.

Smallest example: an app window with an empty toolbar, and a Column after it with a negative top margin of the bar’s height that holds a button. A click on the button does nothing.

It happened in Settings (see T3013), which declares its header as a mover for now. Nothing waits for this.

## Done when

- [ ] A control drawn over a mover keeps its press, wherever it is in the tree
- [ ] A check on the compositor covers it

## Log

- 2027-01-01T09:20Z From T3013, read in the code and not tried: in Settings each page's scroll area starts 8 points inside the bar. A control scrolled up into that strip should lose its press in the same way. Settings' repair does not cover it.
- 2027-01-01T09:21Z From Apps, read in the code and not tried: each page of Settings scrolls from y=36, which is 8 points inside the bar of 44 points. A control that is scrolled into that strip should lose its press too. So this is not only about a header over the bar; it comes next in the queue.
- 2027-01-01T09:21Z started: Reading the code; seeing both cases under our compositor before any change
- 2027-01-01T09:25Z t3014-over-bar: took Settings' repair and check as the base (fast-forward to 57ff80bd50). Wrote a check on our compositor of both cases and of the opposite one; running it on the unchanged framework to see it fail.
- 2027-01-01T09:34Z t3014-over-bar: seen red under our compositor on both processors (gh-53119051617, gh-53119056762): the button, field and selectable text pulled over the bar, the button and scroll bar in the strip all move the window; the page behind a bar already did right. Repair pushed; the region is now built in the tree's order of drawing. Checks of the repair and the kit run are going.
