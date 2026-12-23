---
id: T804
title: Kit — A linear progress bar for file transfers
status: in-progress
owner: t194-overlays
area: kit
created: 2026-12-23
updated: 2026-12-23T12:30Z
parent: T797
preview: canvas kit/t804-progress-bar: Progress bar; Progress bar: count, then copy
---

## Goal

A Files copy dialog needs determinate progress for 42 of 100 MB and an honest pending state while counting a folder. The current inventory lacks a linear progress control. T797 can use a candidate for the design round.

## Done when

- [ ] Give a short accessible example with a localized label, a fraction and an unknown total. Respect reduced motion and avoid announcing every byte.
- [ ] Coordinate the draft with T797. Check both themes, zero, full and unknown states after design review.

## Log

- 2026-12-23T12:24Z assigned: t194-overlays
- 2026-12-23T12:28Z started
- 2026-12-23T12:30Z A draft for T797's design round: ProgressBar, branch kit/t804-progress-bar at 3e651e15a, TSX only, so no build is needed to see it.
  - Props: label, value (0 to 1, or undefined while the total is not known), testID.
  - Drawn off screen in light and dark: not known, none, a little, 42%, 99%, done. Not looked at in motion.
  - With reduced motion loops stop: the segment rests outside the track, so that it never reads as a share.
  - Left for after the design is right: a role for progress in the core (it is a group with a range today), its checks, the document and the changes entry.
- 2026-12-23T12:30Z preview: canvas kit/t804-progress-bar: Progress bar; Progress bar: count, then copy
