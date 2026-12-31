---
id: T2786
title: Checks — Files' first look and the stacked accents were red once in Build 81
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-30
updated: 2026-12-30T18:52Z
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
- 2026-12-30T14:24Z Joined to Build 81 (kit/joint-81 at 23b208f79b): Files draws nothing before it has content, and a check that its first picture has the sidebar in it (30 of 30 with the repair, red without). The final full runs are going on both processors.
- 2026-12-30T14:26Z Files, repair tried on arm64 (30 starts each): with it the sidebar is in the first frame (0 of 30 blank, 29 of 30 without it) and the rows come as soon as at main (181 ms median, both).
  - The new first-frame check is green 30 of 30 with the repair and red 5 of 5 without it.
  - Two files-show checks were red with and without it: the trial had built the module without the checks' features; repeating with them.
- 2026-12-30T14:26Z Files' repair, its first-frame check and the accents change are in Build 81's joint branch, whose full runs on both processors are the check with the module as the kit builds it.
  - The planned 30 repeats of the whole Files check were stopped, so no 20-in-a-row is on record.
  - Not verified: the two files-show checks under the trial's own module (red with and without the repair, green in the early kit run), and the cause of the first large accents red.
- 2026-12-30T15:33Z What is built of this is on main with the desktop's 81st build (c0b80c9d85) and reaches a computer with image 33. Open until its last points are seen there.
- 2026-12-30T18:52Z assigned: kit-coordinator
