---
id: T861
title: Text — Keep both ends of long filenames visible
status: queued
owner: t317-spell
area: kit
created: 2026-12-23
updated: 2026-12-23T14:26Z
parent: T855
---

## Goal

At 680 × 360 the Files Name column renders two PDF revisions and another document as three identical lines. Kind is File in each case. Large Icons also loses the extension. Selection does not reveal it.

Can the shared text or table control preserve the end as well as the beginning of a long name, with the full name accessible? Files needs this for List, Large Icons and dialogs. Keep the exact file identity separate from the display text.

## Done when

- [ ] Name the supported control or deliver a shared option, including narrow bounds, Unicode and the complete accessible label.
- [ ] Compare names differing at the revision and extension at Files minimum size in both themes.

## Log

- 2026-12-23T14:26Z assigned: t317-spell
- 2026-12-23T14:26Z The coordinator's design. As on a Mac, a file's name that does not fit is cut in the middle, so that its end (the revision, the extension) stays: "North coast surv...rev 2.pdf".
  - A text utility beside today's two ways to cut, usable in a table's cell, a list's row and a dialog, one line only. It cuts between whole letters, never inside an emoji or an accented letter, and right-to-left names are measured too.
  - The whole name stays the accessible label, and the tooltip shows it when it is cut. Two lines under a large icon are the second step: first line whole, second cut in the middle.
  - It is measured in a table of 10,000 rows: only the visible rows pay.
