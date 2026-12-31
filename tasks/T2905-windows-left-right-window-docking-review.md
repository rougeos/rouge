---
id: T2905
title: Windows: left/right window docking — review animation and interaction before implementing
status: in-progress
owner: t2905-dock-halves
area: kit
created: 2026-12-31
updated: 2026-12-31T09:22Z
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
