---
id: T1611
title: Window title: a larger gap to the subtitle, and its size, side by side
status: in-progress
owner: t1611-title-gap
area: kit
created: 2026-12-26
updated: 2026-12-26T11:18Z
blocked: waiting for the owner's answer
waiting: the owner
preview: canvas kit/t1611-title-gap: Window: title and subtitle (compare)
---

## Goal

The owner, 2026-12-26, in the chat with the Kit coordinator:

"In a lot of previews, the spacing between window title and subtitle still looks tight. Have an agent show me options in my inbox. Also options for window title font size."

Today the title is 13 points, the subtitle 11, and 6 points lie between them (4 until 2026-12-23, T667).

A design round: larger gaps and larger titles side by side in our standard window. The look is chosen before anything is checked or landed.

First find out whether every preview really shows today's 6 points, since some draw a title of their own or stand on an older branch.

## Choice

Window title: which gap to the subtitle and which title size?

1. 8 pt gap, title 14
2. 8 pt gap, title 13
3. 10 pt gap, title 14
4. something else (say in the thread)

Lean: 1

## Thread

- 2026-12-26T11:17Z agent, iteration 1: You were right that it looks tight: 18 of the open previews are drawn on older code and still show 4 points between title and subtitle. The current value is 6, since the 23rd.
  - Even at 6 it can take a little more. Switch gap, title and subtitle at the top; the Files window, Preview, a long title and a title alone follow. Every combination is side by side below.
  - I would take 8 between them and a title of 14: it is one quiet step above the rows. At 10 the subtitle starts to float, and at 15 the title is larger than everything else in the window.
  - your turn: which gap and which size?

## Done when

- [ ] The previews and apps that draw a title and subtitle in another way than the shared control are named, with their gap
- [ ] The owner has tried gaps and title sizes side by side through Open Preview and has chosen
- [ ] The choice is in the shared controls (toolbar, title-only bar, the bar of other makers' windows), with their checks, and the desktop's own title bar follows

## Log

- 2026-12-26T11:13Z assigned: t1611-title-gap
- 2026-12-26T11:13Z started
- 2026-12-26T11:14Z Sweep: who draws a title over a subtitle.
  - On main every window header with a subtitle goes through ToolbarTitle (Files app and prototype, Preview, Messages, Tasks, canvas entries): 6 pt. No other hand-made header found; Quick Look's header is one line, Settings' account row is a list row, not a title.
  - 18 open canvas previews are on branches older than e91a1d210 and still draw 4 pt (their Subtitle has -mt-[2px]): T061, T1133, T131, T430, T496, T497, T508, T524, T555, T616, T634, T642, T658, T771, T772, T777, T802, T804.
  - It shows wherever their entry draws a window with a subtitle, for one T771 (Files' Apps), T1133 and T658 (Files).
  - So much of what still looked tight to the owner may have been 4 pt, not today's 6.
- 2026-12-26T11:17Z Compare entry built (kit/t1611-title-gap): gap 6/8/10, title 13/14/15, subtitle 11/12; the default is unchanged.
  - Gap measured from pixels: exact at scale 2 in every case; at scale 1 exact at 13 and 14, one point more at 15.
  - Pair's middle against the controls': within a quarter point at scale 2, half a point at scale 1.
  - Sent to the coordinator to look at before the preview is set.
- 2026-12-26T11:17Z preview: canvas kit/t1611-title-gap: Window: title and subtitle (compare)
- 2026-12-26T11:18Z asked: Window title: which gap to the subtitle and which title size? (1: 8 pt gap, title 14; 2: 8 pt gap, title 13; 3: 10 pt gap, title 14; 4: something else (say in the thread))
- 2026-12-26T11:18Z Preview set, iteration 1 posted and the question asked (commit 151f28115).
