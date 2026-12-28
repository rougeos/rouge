---
id: T2426
title: SplitView — Return keyboard focus to the current folder when the sidebar closes
status: done
owner: t822-split-view
area: kit
created: 2026-12-28
updated: 2026-12-28T17:17Z
parent: T822
---

## Goal

In a split view, put a sidebar before two adjacent lists. The second list contains the current folder. Focus the sidebar divider and press Return.

The first list gets focus, so Down now selects in the parent folder. Files needs to name the current list as the target when a focused pane disappears.

Reproduced in Files T875 on Linux arm64 in 52331610770 at 9b9f10441. In Columns open Projects and select Map.pdf. Hide the sidebar from the divider and press Down. Plan.txt should become selected.

## Done when

- [x] Give a pane a supported way to indicate the intended focus destination. Keep the first available control as the default when no target is supplied.
- [x] Check two adjacent lists with the second active. Return on the divider moves focus there. Hiding a pane without focus leaves focus alone.

## Log

- 2026-12-28T16:03Z assigned: t822-split-view
- 2026-12-28T16:03Z started
- 2026-12-28T16:04Z `focusTarget`, a ref on the pane that takes the rest, is written and compiles: 808761b5b on `kit/t2426-focus-target`. Sent to both coordinators; its behavior is not checked yet.
- 2026-12-28T16:05Z The checks are written (8cbc29f7d): two lists side by side, the second named; no name, an empty ref, a name in another pane, a name that takes no focus; hiding without the focus. One hosted job runs both split view parts and five faults: gh-52332844702.
- 2026-12-28T16:10Z Files used the active column ref in 66c56df9c. Linux arm64 52333010304 passed in Projects and Documents. Return on the divider kept focus in the second column in both cases. Down now selects Plan.txt or Guide.md as expected. Icons also received focus.
- 2026-12-28T16:12Z checked: Give a pane a supported way to indicate the intended focus destination. Keep the first available control as the default when no target is supplied.
- 2026-12-28T16:12Z checked: Check two adjacent lists with the second active. Return on the divider moves focus there. Hiding a pane without focus leaves focus alone.
- 2026-12-28T16:12Z Green on Linux arm64 (gh-52332844702): both split view parts, 70 lines, 8 of them new. All 5 faults put back turn their named lines red.
  - Head 8cbc29f7d. The property is 808761b5b and has not changed since; the second commit adds the checks only. x86_64 and macOS are not seen.
- 2026-12-28T17:17Z done

## Result

On main with the 64th build (642944739). The keyboard goes back to the folder when the sidebar closes.
