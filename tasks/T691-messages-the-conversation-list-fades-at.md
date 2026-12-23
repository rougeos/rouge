---
id: T691
title: Messages: the conversation list fades at its ends like every sidebar
status: in-progress
owner: t298-bar-pictures
area: kit
created: 2026-12-23
updated: 2026-12-23T08:54Z
---

## Goal

The owner, 2026-12-22: "we should scrollfade in all sidebars."

The library's Sidebar fades now (T539). The Messages prototype draws its list of conversations itself, so its last row is cut hard at the window's bottom, beside sidebars that fade.

Found by the agent of T539 in its run's pictures, 2026-12-23.

## Done when

- [ ] The conversation list of the Messages prototype fades at its ends as the Sidebar does, by the library's own means and not a copy
- [ ] Its pictures are looked at in light and dark, at rest, in the middle and at the end

## Log

- 2026-12-23T08:41Z Read, not started: it builds on T539, which has not landed.
  - The conversation list is the library's List. Its scroller is inside it, so the prototype cannot give it the fade from outside; the List needs a way to ask for it.
  - Proposed to the coordinator: a prop on List for a list that stands in a window's side pane, giving it what the Sidebar has (the fade, the room under the last row, the scroll bar's ends). Other lists stay as they are.
- 2026-12-23T08:42Z Settled by the coordinator (08:42Z): a prop on List named isInSidebar, which ends the list as the Sidebar does, with the numbers in one place that both read.
  - No design round: the owner asked for the fade in all sidebars and accepted these defaults on T539. The coordinator looks at the pictures of Messages: light and dark, at rest, in the middle and at the end.
  - Starts when T539 is on main; that lands with T590 on one joint run.
- 2026-12-23T08:54Z started
