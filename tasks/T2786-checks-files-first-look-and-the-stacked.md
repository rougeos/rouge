---
id: T2786
title: Checks — Files' first look and the stacked accents were red once in Build 81
status: in-progress
owner: Kit agent (two reds)
area: kit
created: 2026-12-30
updated: 2026-12-30T11:32Z
---

## Goal

Build 81's early kit run had three red lines on arm64 that Build 80's did not have. Say for each whether the product or the check is at fault, and repair it before the build lands.

## Done when

- [ ] Each red line is repeated on a hosted machine at Build 81's head and at main's, and the cause is named from what was seen
- [ ] The repair is on a branch, with the check green 20 times in a row on arm64

## Log

- 2026-12-30T11:29Z started
- 2026-12-30T11:32Z Started on hosted arm64 with the early run's own built files: Files from first frame to rows, 30 starts each as at 81 and at main (gh-52741155132), and the whole notices part in loops, keeping the pictures of a red run.
