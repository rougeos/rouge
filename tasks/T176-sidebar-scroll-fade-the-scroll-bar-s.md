---
id: T176
title: Sidebar scroll fade: the scroll bar's ends exactly on the panel's lines, the list to the window's bottom
status: done
owner: scroll fade agent
area: kit
created: 2026-12-18
updated: 2026-12-18T11:41Z
---

## Goal

The owner, 2026-12-18, on the scroll fade page after T167 (with a magnified picture of the sidebar's scroll bar beside the content panel's top corner: the thumb's end sits a few points below the panel's top line):

"In the scrollfade page, the scrollbars are still not aligned with the top of the panel.

When there are no rounded corners, the scrollbar insets should be 0. At the bottom, let's extend the list to the bottom, with the scrollfade touching the edge, and the bottom padding inside the list.

But let's have a scrollbar inset so that the scrollbar aligns with the panel (which it also doesn't do today, a few px off)."

After T167 the bar's track ran between the panel's two lines but the thumb kept the bar's usual gap inside them (42.5 to 387.5 against 38 to 392).

## Done when

- [ ] A scroll bar in a scroll area without rounded corners has no inset at its two ends: the thumb's end reaches the area's edge exactly;
  - the rule, where it is decided and what it changes elsewhere (every other scroll area listed, with before and after) written in the design notes
- [ ] In a window, the faded sidebar's thumb starts exactly on the content panel's top line when scrolled to the top
- [ ] The faded sidebar's list runs to the window's bottom edge again, the fade touching that edge, with the bottom padding inside the list (the last row rests clear of the edge when scrolled to the end);
  - the scroll bar has an end inset there so that the thumb ends exactly on the content panel's bottom line
- [ ] Checks hold the thumb's two ends against the panel's lines within a quarter point and the list's bottom against the window's edge, light and dark;
  - the sidebar without the fade is unchanged unless the zero-inset rule moves its bar, which is then shown
- [ ] The workflow run read by the coordinator; landed on main; looked at magnified from the Mac's GPU renderer, both ends, with the thumb visible

## Log

- 2026-12-18T09:03Z started
- 2026-12-18T09:11Z Found the gap: the token --scroll-bar-inset (3) was the track's own gap at every end (track_inset), plus insets() for written insets, corner clearance and content inset, plus the Sidebar's written 1.5 (clearance for its wrapper's 10 pt corner).
  - New rule (backend scroll_bar::insets): no gap of its own;
  - an end's room from the edge is what is written (exact, at least the corner's clearance), else with a rounded corner of the element's own max(3, r - 5.5, content inset), else the content inset,
  - else 0. Written corner clearances for corners not the element's own are raised by 3 to keep their places (Sidebar, Table in card, Tasks details 4.5; canvas stage bottom 10.5);
  - 'Under a bar' (t-11) now starts on the bar's edge (44, was 47). Faded Sidebar: bar_top 0; unified: pb 8 and bar_bottom 8 replace T167's mb 8.
- 2026-12-18T09:21Z Build slots: local build machine contended (five agents on three slots); this run's local build and survey were already queued and are finishing;
  - later targeted runs go to the remote machine on [skip ci] pushes of kit/t176.
- 2026-12-18T09:40Z Measured after (fade.py at scale 1, light and dark, window 300 tall in the test app): faded list 38 to 300 (window edge), thumb exactly 38 at the top and 292 at the end (panel lines), last row at the end on 292, first row 70 as before;
  - sidebar without the fade unchanged (list 42 to 300, thumb 47 to 296).
  - Survey of every canvas entry with a scroll area (155 pictures, before and after, bar showing): 13 entries' bars moved, all from 3 pt to 0 at corner-less ends (tables, the list grid, the Scrolling entries, a bar over scrolling content, the sidebar fade pages).
  - Pictures under build/t176/pairs and build/t176/magnified. Checks on the remote machine next.
- 2026-12-18T09:48Z Remote machine (run 20261218-093957-c5c8 on 4175c943): backend scroll_bar tests, tsc, style tests, conformance scroll-bar (all PASS, bar-under 44 to the bottom edge, bar-round 14.5 as before), bounce, Messages and List bar checks pass.
  - Merged origin/main; pushed 7ec30d34 for the workflow run.
- 2026-12-18T10:11Z Workflow run 50269714518 on 7ec30d34 passed (build, unit-pictures, conformance, behaviour 1 and 2, macOS compile; x86_64 not run, nothing architecture-specific changed). Ready for the coordinator.
- 2026-12-18T10:19Z Coordinator's follow-up: an end clipped by a frame's rounded corner keeps the corner clearance.
  - The backend sets the bar's track at build, before layout, so it cannot tell whether a clipping ancestor's corner meets the area's: the clearance is written where the frame is known (the table when framed or in the window's card, bottom only, 4.5; the materials entry, 6.5 both ends);
  - the entries' tables are now framed tables. New check scroll-bar.corner.* (knob end at the clearance, its coverage at the end equal to the middle's).
  - Merged origin/main.
- 2026-12-18T10:48Z Frame corners: pushed 9177b7ef (merged origin/main first), run 50279382187.
  - Build machine: scroll-bar conformance all pass, scroll-bar.corner.mat-bar-scroller tip 6.0 from bottom, tip differs from mid-track by 0.10; table-long-list 4.0, 0.0.
  - With the fix taken out both fail (2.0 / 0.50 and 0.0 / 0.25).
- 2026-12-18T11:05Z Landed on main as bd9d6227 (run 50279382187 read: arm64 and the macOS compile green at the earlier pin; the merged tree at today's pin type-checked by the coordinator).
  - The agent's pairs read: the materials entry's thumb and a framed table's thumb now stop clear of the frame's bottom corner; an in-card table's thumb starts at the header's line.
  - The Mac module rebuilt (54 s), the canvas reopened: healthy.
  - On the Mac's renderer, the faded sidebar scrolled to the end, dark: the last row rests on the panel's bottom line and the list runs to the window's edge; the sidebar without the fade is as before.
  - Not seen on the Mac's renderer: the thumbs themselves, which show only while scrolling.
  - Left as they were and said to the owner: the six Scrolling entries end at 0 beside rounded frames that do not clip; lists in a rounded pane keep a 3 pt inset where the corner would want 4.5;
  - the Tasks details pane's top.
- 2026-12-18T11:41Z done

## Result

Landed as bd9d6227: a scroll bar's ends at the edge where nothing is rounded and clear of a corner where one is; the faded sidebar's thumb on the panel's lines.

Main's run 50282002598 on bd9d6227 read by the coordinator: all 12 jobs green, arm64 and x86_64 (build, unit and pictures, conformance, both behaviour shards) and the macOS compile.
