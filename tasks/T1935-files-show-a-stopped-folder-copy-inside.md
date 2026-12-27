---
id: T1935
title: Files — Show a stopped folder copy inside its transfer
status: done
owner: Files transfers agent
area: apps
created: 2026-12-27
updated: 2026-12-27T03:21Z
parent: T797
---

## Goal

Prepare a private comparison with the current T797 design. Stop an example folder copy after 80 of 100 files. The same dialog changes in place and offers Show in Files. Keep the running copy’s speed visible.

The owner in T1170, 27 December 2026

“Let's keep it the same dialog that transforms, not a new dialog on top.”

## Done when

- [x] Show the pending stop and the settled count in place, including a simultaneous transfer in the combined view. Keep the completed copies. Only offer to show the same destination folder.
- [x] Compare both appearances at the minimum size and record what remains simulated. Preserve the current T797 review until its next design round.

## Log

- 2026-12-27T03:15Z started: Tracing T797 iteration 7 and its local Kit overlays. Keeping the registered preview intact while comparing Stopping with a confirmed count for the same transfer.
- 2026-12-27T03:17Z The current T797 sample keeps one window per transfer ID. Its local Kit overlay exports and draws the progress bar.
  - I am copying both files along with the sample at 5aae394c4 so the registered review stays untouched.
- 2026-12-27T03:19Z The isolated sample has 79 completed files when Stop is requested and lets the 80th finish before confirmation. The other generated copy adds 41 MB each second.
  - The stock macOS module passed the input check. I am including Canvas’s local Tasks imports in the copy for the offscreen comparison.
- 2026-12-27T03:19Z checked: Show the pending stop and the settled count in place, including a simultaneous transfer in the combined view. Keep the completed copies. Only offer to show the same destination folder.
- 2026-12-27T03:19Z At 680 × 360, the sample keeps the same 428 × 102 transfer window from running to Stopping… to Stopped · 80 of 100 copied. The group keeps its 428 × 206 frame.
  - The archive row stays at 41 MB/s and in the same place while the group rate falls from 141 to 91 to 41 MB/s. The folder’s Stop is disabled while pending.
  - The original folder gets Show in Files. A missing folder, a replacement at the same name and an uncertain match each get an inline explanation instead. An unknown total shows Stopped · 80 copied.
- 2026-12-27T03:20Z Reviewed both appearances at 680 × 360. Thirteen private examples rendered at 1× and 2× with the registered sample’s verified module. The draft passed its TypeScript check.
  - The source view shows 100 originals, the destination 80 copies. The selected folder appears in Projects in a separate preset.
  - All file data, stop timing, identity checks, button outcomes and window behavior are simulated. No live transfer or input was exercised. T797 iteration 7 still points to its original preview and was not changed.
- 2026-12-27T03:20Z checked: Compare both appearances at the minimum size and record what remains simulated. Preserve the current T797 review until its next design round.
- 2026-12-27T03:21Z I compared the draft with iteration 7 and independently checked types and rendered all 13 examples in both appearances at 1×. The folder keeps the same dialog as it stops. The other row stays in place at 41 MB/s.
  - The trees show 100 originals and 80 copies. Only the identified destination offers Show in Files. A replaced, missing or uncertain folder gets an explanation in the row.
- 2026-12-27T03:21Z done

## Result

Compared the stopped folder copy in the same dialog alone and alongside another transfer. The example includes a final file committed while stopping.
The examples simulate identity, window changes and the transfer itself. The registered T797 design is unchanged. Folder copies still need engine support.
