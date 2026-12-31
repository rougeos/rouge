---
id: T2905
title: Windows: left/right window docking — review animation and interaction before implementing
status: in-progress
owner: t2905-dock-halves
area: kit
created: 2026-12-31
updated: 2026-12-31T10:12Z
waiting: the owner
parent: T122
preview: canvas kit/t2905-dock-halves: Windows: docking to a half
---

## Goal

Support left and right half-screen window docking, starting with an interactive Open Preview design round so the owner can review the interaction and animation before any compositor implementation.

Owner, 2026-12-31:

For windows, let's make sure we support left/right window docking. I want to review the animation/interaction before actual implementation.

Design round scope (Open Preview canvas, light and dark, normal and slowed-down playback):
- Drag-to-edge trigger: dragging a window to the left or right screen edge (edge zone / dwell vs immediate reveal, pulling back to cancel, and how it interacts with edge resistance from T2751).
- Drop-target preview look and motion: translucent target outline/fill, margins vs flush edges (respecting the menu bar and the dock's actual drawn edge per T2892), and how the target appears, disappears, or switches sides.
- Snap and unsnap animation: how the window animates into the docked half on release, how dragging it away restores its original size smoothly, and how reduced motion behaves.
- Pairing a second window on the opposite half (and noting keyboard shortcut / window-menu entry points).

Do not build the compositor implementation until the owner approves the animation and interaction in the thread.

## Thread

- 2026-12-31T10:12Z agent, iteration 1: Docking a window to a half of the screen. This is only the design; nothing is built in the desktop yet.
  - Try first: drag "Trip Notes" by its title bar until the pointer touches the left edge, and let go. Then drag "Pictures" to the right edge. Then drag one away again.
  - Then set Motion to Slow and "App draws" to Late, which shows an app that is slow to redraw while its window grows.
  - What I propose:
  - The target shows when the pointer reaches the edge.
  - The halves are flush, from the menu bar down to the dock.
  - The window moves to its half in 0.3 seconds, with no bounce. Its content is not stretched: the new layout fades in when the app is ready.
  - Later, keys: Control-Option-Left and Right, and Control-Option-Down to go back.
  - Three questions, each with what I would answer:
  - 1. Flush, or an 8 point gap? Flush, like a maximized window. The switch above shows both.
  - 2. The target at once, or after a quarter of a second? At once.
  - 3. Is the tinted target right? Yes, it reads well on light and dark wallpapers.
  - Your turn: yes, or what to change.

## Done when

- [ ] Publish a focused interactive Open Preview canvas entry letting the owner drag windows to the left and right edges to judge the trigger, preview frame, snap/unsnap animation, and opposite-half docking (normal and slow speed, light and dark).
- [ ] Record the owner's approved interaction, margins, and motion numbers in kit/docs/motion.md.
- [ ] Implement left/right window docking in desktop/compositor (holding 120 fps, honoring the dock's drawn edge and reduced motion) with automated checks on both architectures, only after owner approval.

## Log

- 2026-12-31T09:14Z assigned: t2905-dock-halves
- 2026-12-31T09:21Z started
- 2026-12-31T09:21Z preview: canvas kit/t2905-dock-halves: Windows: docking to a half
- 2026-12-31T09:21Z Design round ready on kit/t2905-dock-halves (e852ec3e2d), entry "Windows: docking to a half".
  - Types, structure and motion checks pass; drag logic driven with made-up events; states rendered off screen in light and dark.
  - Not yet opened by hand, and no native module is kept for this base yet, so the preview would build.
  - Nothing in desktop/compositor.
- 2026-12-31T09:22Z The first state of the preview is built (e852ec3e2d) and its pictures are looked at by the coordinator, light and dark. It is now tried with a real pointer on a hosted Mac; the first iteration is posted after that. Nothing is built in the compositor.
- 2026-12-31T10:11Z Docking round dragged with posted input on hosted Macs and repaired; head 2f1254e54d on kit/t2905-dock-halves, preview ready.
  - Found and repaired: the title bar part was misplaced; bringing a window forward lost its press; a release or Escape jumped the window off the screen before it sprang; jitter at the edges.
  - Last drive (before a 1 pt change to the old picture, checked by an off-screen render): left, right, drag away, pull back, Escape, quick throw, past the edges and a release outside the window end as expected. Latency in ms was not measured.
