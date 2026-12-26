---
id: T691
title: Messages: the conversation list fades at its ends like every sidebar
status: done
owner: t298-bar-pictures
area: kit
created: 2026-12-23
updated: 2026-12-23T11:08Z
---

## Goal

The owner, 2026-12-22: "we should scrollfade in all sidebars."

The library's Sidebar fades now (T539). The Messages prototype draws its list of conversations itself, so its last row is cut hard at the window's bottom, beside sidebars that fade.

Found by the agent of T539 in its run's pictures, 2026-12-23.

## Done when

- [x] The conversation list of the Messages prototype fades at its ends as the Sidebar does, by the library's own means and not a copy
- [x] Its pictures are looked at in light and dark, at rest, in the middle and at the end

## Log

- 2026-12-23T08:41Z Read, not started: it builds on T539, which has not landed.
  - The conversation list is the library's List. Its scroller is inside it, so the prototype cannot give it the fade from outside; the List needs a way to ask for it.
  - Proposed to the coordinator: a prop on List for a list that stands in a window's side pane, giving it what the Sidebar has (the fade, the room under the last row, the scroll bar's ends). Other lists stay as they are.
- 2026-12-23T08:42Z Settled by the coordinator (08:42Z): a prop on List named isInSidebar, which ends the list as the Sidebar does, with the numbers in one place that both read.
  - No design round: the owner asked for the fade in all sidebars and accepted these defaults on T539. The coordinator looks at the pictures of Messages: light and dark, at rest, in the middle and at the end.
  - Starts when T539 is on main; that lands with T590 on one joint run.
- 2026-12-23T08:54Z started
- 2026-12-23T08:57Z Written and pushed on kit/t691-messages-fade (9c9541d9), from main with T539.
  - List has isInSidebar. With it, the rows fade at both ends, the last row keeps 8 points under it in a unified window, and the scroll bar's ends are the Sidebar's.
  - The numbers are in one new file that Sidebar and List both read, packages/components/src/sidebar-ends.ts. The Sidebar's own values are unchanged.
  - Messages' conversations use it. No other List in the repository is a sidebar.
  - The first row keeps the List's own 3 points above it, so Messages' rows do not move at rest; the selected first row's highlight has its top point softened by the fade.
  - New checks: fade.edges.in-list and in-list-drawn, in light and dark.
  - Along with it, as asked: the line at the top of scroll_fade.py, and packages/style/README.md no longer names the scrollFade prop.
  - Type check passes. Everything else waits for one remote job (20261223-085714-7707, ninth in line), which also takes the pictures at rest, in the middle and at the end.
- 2026-12-23T09:40Z The remote job on 9c9541d9 is read: type check and unit tests pass, 534 checks pass and 1 fails; the fade part at scale 2 passes, 44 of 44.
  - The one failure, list.bar-ends-with-last-row, is an older check of Messages that holds the rule of a plain List (3 points under the last row). The list is a sidebar now, with 8 there, the last row on the content card's bottom line.
  - The check now holds the sidebar's rule: the last row on the card's line, the bar 2 points inside it.
  - The plain List's rule had no other behaviour check, so it has its own now: fade.edges.plain-list.
  - With the change taken out of the List, the four new checks of the fade part fail, as they should.
  - Messages' pictures are looked at, light and dark, scale 2: at rest the first row is whole and the rows fade at the bottom; in the middle they fade at both ends; at the end the last row is whole, level with the card's bottom, and the bar ends just inside it.
  - Pushed as d19c3cbb. The two corrected checks have not run yet: one short remote job, after T698's.
- 2026-12-23T09:40Z checked: The conversation list of the Messages prototype fades at its ends as the Sidebar does, by the library's own means and not a copy
- 2026-12-23T09:40Z checked: Its pictures are looked at in light and dark, at rest, in the middle and at the end
- 2026-12-23T09:41Z The coordinator looked at Messages' pictures, light and dark, at rest, in the middle and at the end: right. The 3 points above the first row stay. Left: the short job for the two corrected checks, then a joint run.
- 2026-12-23T09:41Z The kit coordinator accepted the look, light and dark, and the 3 points above the first row (#4728): the list starts under a search field, and the selected row's highlight needs them.
  - main is merged into the branch, for the joint run it goes in: one conflict, in changes.md, where both entries stay. The type check passes. The short remote job for the two corrected checks runs on this merged head, after T698's.
- 2026-12-23T10:24Z The merged head d732e9ef is in the joint run 51305900998, on both architectures and macOS (kit coordinator, #4894). It judges the two corrected checks, so the short remote job is dropped.
- 2026-12-23T11:08Z done

## Result

On main as 65225b09. The conversation list of Messages fades at its ends as every sidebar does, by the same measured ends; both checks pass on both processors.
