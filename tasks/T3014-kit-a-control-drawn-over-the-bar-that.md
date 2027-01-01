---
id: T3014
title: Kit: a control drawn over the bar that moves a window keeps its press
status: done
owner: t3014-over-bar
area: kit
created: 2027-01-01
updated: 2027-01-01T13:10Z
---

## Goal

kit/crates/backend-rune/src/shape.rs tells the desktop which part of a window moves it: the moves_window nodes, less the controls inside them, the window’s own controls and overlays. A control that is drawn over the bar from elsewhere in the tree is not left out. The desktop then takes its press and the app never sees it.

Smallest example: an app window with an empty toolbar, and a Column after it with a negative top margin of the bar’s height that holds a button. A click on the button does nothing.

It happened in Settings (see T3013), which declares its header as a mover for now. Nothing waits for this.

## Done when

- [x] A control drawn over a mover keeps its press, wherever it is in the tree
- [x] A check on the compositor covers it

## Log

- 2027-01-01T09:20Z From T3013, read in the code and not tried: in Settings each page's scroll area starts 8 points inside the bar. A control scrolled up into that strip should lose its press in the same way. Settings' repair does not cover it.
- 2027-01-01T09:21Z From Apps, read in the code and not tried: each page of Settings scrolls from y=36, which is 8 points inside the bar of 44 points. A control that is scrolled into that strip should lose its press too. So this is not only about a header over the bar; it comes next in the queue.
- 2027-01-01T09:21Z started: Reading the code; seeing both cases under our compositor before any change
- 2027-01-01T09:25Z t3014-over-bar: took Settings' repair and check as the base (fast-forward to 57ff80bd50). Wrote a check on our compositor of both cases and of the opposite one; running it on the unchanged framework to see it fail.
- 2027-01-01T09:34Z t3014-over-bar: seen red under our compositor on both processors (gh-53119051617, gh-53119056762): the button, field and selectable text pulled over the bar, the button and scroll bar in the strip all move the window; the page behind a bar already did right. Repair pushed; the region is now built in the tree's order of drawing. Checks of the repair and the kit run are going.
- 2027-01-01T10:15Z t3014-over-bar: checks green on arm64 and x86_64 (gh-53120408887, gh-53120418069), faults put in on purpose seen red (gh-53120427541, gh-53123081842). Cost measured on the build machine, per scroll step of a long list under the bar: unchanged (7.2 ms, 2.8 ms); the worst case, 1000 buttons in a page that reaches into the bar, goes from 7.3 to 7.9 ms. Kit run started at 922c4461fd.
- 2027-01-01T11:06Z t3014-over-bar: kit run 53125228075: every arm64 job and the macOS job passed but unit-first, a type error in the checks' own window; repaired and pushed (78922be30f). A control that is also measured or swiped published its place elsewhere only; repaired and seen red without it (gh-53125233907, gh-53125245229).
- 2027-01-01T11:55Z Read whole by the coordinator, accepted and joined into desktop 91 (a625ad0d43). Left: 91's whole runs on both processors.
- 2027-01-01T12:43Z checked: A control drawn over a mover keeps its press, wherever it is in the tree
- 2027-01-01T12:43Z checked: A check on the compositor covers it
- 2027-01-01T12:43Z t3014-over-bar: kit run 53129582987 on 78922be30f passed on arm64, x86_64 and macOS; the new checks (33 lines) pass on both processors. Its pictures job failed once on a 60 s time limit (an off-screen blur picture) and passed when run again. Ready for review; not landed. Not seen on an installed image.
- 2027-01-01T13:10Z done

## Result

A control drawn over the bar that moves a window keeps its own press. On main with desktop 91 (761176395b).
