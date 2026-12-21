---
id: T285
title: Sidebar rows: resting items in the primary ink
status: in-progress
owner: coordinator
area: kit
created: 2026-12-21
updated: 2026-12-21T03:25Z
---

## Goal

Owner, 2026-12-21: 'I [want] less shades of grey in the sidebar. Can we make even nonselected items white/black?'

A sidebar row that is not selected takes the primary ink (as the selected one), light and dark; counts and group labels are not asked about and stay.

## Done when

- [x] A resting sidebar row's label and icon are the primary ink in light and dark; a disabled row is unchanged
- [ ] Run read by the coordinator, on main; the owner's canvas and Tasks app show it

## Log

- 2026-12-21T03:04Z started
- 2026-12-21T03:05Z One line in sidebar.tsx (the resting tone: secondary to primary), on kit/t285-sidebar-ink (31f4f1d9) with its design note;
  - rendered off screen on the Mac, light and dark: resting rows in the primary ink, the disabled row, the counts, the group labels and the row actions unchanged.
- 2026-12-21T03:25Z checked: A resting sidebar row's label and icon are the primary ink in light and dark; a disabled row is unchanged
- 2026-12-21T03:25Z On main (branch 31f4f1d9, run 50718604520 green on arm64, read by the coordinator). The owner's canvas shows it; the Tasks app at its next restart.
