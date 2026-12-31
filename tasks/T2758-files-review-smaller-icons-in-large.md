---
id: T2758
title: Files — Review smaller icons in Large Icons
status: in-progress
owner: apps-coordinator
area: apps
created: 2026-12-30
updated: 2026-12-31T07:05Z
blocked: Which icon size would you use in the Large Icons view in Files? In the same folder, smaller icons fit more items across but more names wrap onto two lines.
waiting: the owner
parent: T775
preview: canvas kit/t2758-smaller-icons: Apps/Files/Large Icons — 64 pt; Apps/Files/Large Icons — 48 pt; Apps/Files/Large Icons — 96 pt
---

## Goal

Compare the current grid on the Air with smaller icons in the same window. Include a picture, a folder, a document and a long name. Leave List and Columns alone.

## Thread

- 2026-12-30T07:34Z agent, iteration 1: Which size would you like for Large Icons?
  - Open Preview shows the same folder at three sizes. The first tab fits six items across at 64 pt. The second fits seven at 48 pt, with more names on two lines. The last shows today’s 96 pt size with five across.

## Done when

- [ ] The owner has compared the sizes in a running preview and chosen the spacing and size.
- [ ] Check selection, editing names and grid reflow at both scales in the chosen layout.

## Log

- 2026-12-30T07:25Z Mac reported that Large Icons looked too big on the Air on image 28. Files asks IconGrid for 96 pt today. Compare against the same folder at a smaller size before choosing.
- 2026-12-30T07:28Z started
- 2026-12-30T07:28Z Prepare a comparison against the current 96 pt grid in Home. The comparison changes only the preview.
- 2026-12-30T07:32Z The preview uses Kit’s 64, 48 and current 96 pt sizes in the same 1040 pt window. Files fits six, seven and five items across respectively. The first 2× attempt paused under memory pressure, then passed when it returned to normal.
- 2026-12-30T07:34Z preview: canvas kit/t2758-smaller-icons: Apps/Files/Large Icons — 64 pt; Apps/Files/Large Icons — 48 pt; Apps/Files/Large Icons — 96 pt
- 2026-12-30T07:34Z At a98304b364 the three examples use the same Files window and sample Home with a folder, long PDF name and selected photo. The type check passed and all three rendered in both themes at 1× and 2×. The installed size remains 96 pt.
- 2026-12-30T07:34Z blocked: Waiting for the owner to compare the 64, 48 and current 96 pt icons in Files.
- 2026-12-31T07:05Z blocked: Which icon size would you use in the Large Icons view in Files? In the same folder, smaller icons fit more items across but more names wrap onto two lines.
