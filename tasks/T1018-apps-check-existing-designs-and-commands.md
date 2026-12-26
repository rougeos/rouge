---
id: T1018
title: Apps — Check existing designs and commands against the new Kit controls
status: done
owner: Apps compatibility review
area: apps
created: 2026-12-23
updated: 2026-12-23T20:18Z
parent: T854
---

## Goal

Check the code already built against the Kit changes that landed in 8297f3d5e after T997. Include the registered previews and work in progress alongside main.

Look for clipped scrolling around CutTextTooltip, missing Back and Forward commands, incorrect use of the new resize callbacks and a copy rate derived from individual progress steps.

## Done when

- [x] List the app code checked and identify actual mismatches with paths, affected tasks and the smallest needed changes. Keep the design previews unchanged.
- [x] Review the existing speed calculations against T914 and T962, including the combined view, and tell Apps about any gaps between controller and design.

## Log

- 2026-12-23T20:14Z started
- 2026-12-23T20:16Z Files on 8297f3d5e gates a positive rate on at least one second of samples. The combined snapshot withholds speed until all nonempty copying rows have a rate. T797 retains an older calculation and a separate sum in the design window. Checking the canvas inputs and other branches.
- 2026-12-23T20:17Z Scanned 135 app refs including 8297f3d5e, plus 30 worktree snapshots including all 18 registrations from T997. No app directly wraps a scroll in CutTextTooltip or spreads STANDARD_ALTERNATES. T1015 is the only new Window resize consumer. T875 resizes a split pane.
- 2026-12-23T20:17Z Count correction after de-duplicating worktrees with changes in two apps. There are 29 worktree snapshots, giving 164 source snapshots with the 135 refs. All T997 app refs except its superseded main baseline are included.
  - T797 files.canvas.tsx seeds two seconds and advances in one-second ticks. Its own useTransfers returns an empty set outside canvas. When wiring it, retain T962 on main and use combinedRate for the displayed subset. The design currently includes zero-byte copies in its local sum and measuring labels, which can hide an active rate or show measuring with no eligible copy.
- 2026-12-23T20:17Z checked: List the app code checked and identify actual mismatches with paths, affected tasks and the smallest needed changes. Keep the design previews unchanged.
- 2026-12-23T20:17Z checked: Review the existing speed calculations against T914 and T962, including the combined view, and tell Apps about any gaps between controller and design.
- 2026-12-23T20:17Z blocked: Awaiting Apps review of the source audit. The T797 wiring belongs with integration after design approval.
- 2026-12-23T20:18Z unblocked: Reviewed the source inventory and compared the transfer design with the main meter. Recorded the missing integration in T797 and T856.
- 2026-12-23T20:18Z done

## Result

Reviewed 164 source snapshots including all 18 registered previews. No direct use of the changed tooltip layout or alternate shortcut map needed an update.

The transfer design still uses examples. Its sum can hide a valid speed when an empty file is copying. Keep the meter from main and exclude empty files from the measuring state. Screen and installed checks remain separate.
