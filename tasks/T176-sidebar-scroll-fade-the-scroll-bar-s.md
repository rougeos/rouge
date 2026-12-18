---
id: T176
title: Sidebar scroll fade: the scroll bar's ends exactly on the panel's lines, the list to the window's bottom
status: in-progress
owner: scroll fade agent
area: kit
created: 2026-12-18
updated: 2026-12-18T09:03Z
---

## Goal

The owner, 2026-12-18, on the scroll fade page after T167 (with a magnified picture of the sidebar's scroll bar beside the content panel's top corner: the thumb's end sits a few points below the panel's top line): "In the scrollfade page, the scrollbars are still not aligned with the top of the panel. When there are no rounded corners, the scrollbar insets should be 0. At the bottom, let's extend the list to the bottom, with the scrollfade touching the edge, and the bottom padding inside the list. But let's have a scrollbar inset so that the scrollbar aligns with the panel (which it also doesn't do today, a few px off)." After T167 the bar's track ran between the panel's two lines but the thumb kept the bar's usual gap inside them (42.5 to 387.5 against 38 to 392).

## Done when

- [ ] A scroll bar in a scroll area without rounded corners has no inset at its two ends: the thumb's end reaches the area's edge exactly; the rule, where it is decided and what it changes elsewhere (every other scroll area listed, with before and after) written in the design notes
- [ ] In a window, the faded sidebar's thumb starts exactly on the content panel's top line when scrolled to the top
- [ ] The faded sidebar's list runs to the window's bottom edge again, the fade touching that edge, with the bottom padding inside the list (the last row rests clear of the edge when scrolled to the end); the scroll bar has an end inset there so that the thumb ends exactly on the content panel's bottom line
- [ ] Checks hold the thumb's two ends against the panel's lines within a quarter point and the list's bottom against the window's edge, light and dark; the sidebar without the fade is unchanged unless the zero-inset rule moves its bar, which is then shown
- [ ] The workflow run read by the coordinator; landed on main; looked at magnified from the Mac's GPU renderer, both ends, with the thumb visible

## Log

- 2026-12-18T09:03Z started
