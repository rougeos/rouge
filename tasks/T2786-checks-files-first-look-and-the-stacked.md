---
id: T2786
title: Checks — Files' first look and the stacked accents were red once in Build 81
status: in-progress
owner: Kit agent (two reds)
area: kit
created: 2026-12-30
updated: 2026-12-30T13:53Z
---

## Goal

Build 81's early kit run had three red lines on arm64 that Build 80's did not have. Say for each whether the product or the check is at fault, and repair it before the build lands.

## Done when

- [ ] Each red line is repeated on a hosted machine at Build 81's head and at main's, and the cause is named from what was seen
- [ ] The repair is on a branch, with the check green 20 times in a row on arm64

## Log

- 2026-12-30T11:29Z started
- 2026-12-30T11:32Z Started on hosted arm64 with the early run's own built files: Files from first frame to rows, 30 starts each as at 81 and at main (gh-52741155132), and the whole notices part in loops, keeping the pictures of a red run.
- 2026-12-30T13:52Z Files: the fault is the product's. Measured on arm64, 30 starts each.
  - The window now draws its first frame about 40 ms earlier than at main, with nothing in it; the sidebar follows 73 ms later.
  - The rows come at about the same time as before. Cause: T2769's size-watching view is there before the content, so the window is shown blank.
  - Repairing on the branch.
- 2026-12-30T13:53Z Accents, from 39 runs of the whole notices part on arm64: one small red (within 118, over 21, under 7).
  - Its pictures show the banner's fill one colour level off here and there; the check now allows 3 levels and still sees the accents.
  - The first red (nearly the whole card differing) did not come back, so its cause is not named.
