---
id: T2426
title: SplitView — Return keyboard focus to the current folder when the sidebar closes
status: in-progress
owner: t822-split-view
area: kit
created: 2026-12-28
updated: 2026-12-28T16:03Z
parent: T822
---

## Goal

In a split view, put a sidebar before two adjacent lists. The second list contains the current folder. Focus the sidebar divider and press Return.

The first list gets focus, so Down now selects in the parent folder. Files needs to name the current list as the target when a focused pane disappears.

Reproduced in Files T875 on Linux arm64 in 52331610770 at 9b9f10441. In Columns open Projects and select Map.pdf. Hide the sidebar from the divider and press Down. Plan.txt should become selected.

## Done when

- [ ] Give a pane a supported way to indicate the intended focus destination. Keep the first available control as the default when no target is supplied.
- [ ] Check two adjacent lists with the second active. Return on the divider moves focus there. Hiding a pane without focus leaves focus alone.

## Log

- 2026-12-28T16:03Z assigned: t822-split-view
- 2026-12-28T16:03Z started
