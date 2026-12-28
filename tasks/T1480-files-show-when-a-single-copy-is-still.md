---
id: T1480
title: Files — Show when a single copy is still stopping
status: done
owner: Files transfer design agent
area: apps
created: 2026-12-24
updated: 2026-12-28T02:44Z
parent: T797
---

## Goal

In T1478 the queue acknowledged Stop within a millisecond, but the disk took another 19.575 seconds. In the current sample an active row has no Stop action. A stopped copy would say Skipped and Both files unchanged. Those words describe a skipped conflict. Show the actual distinction with simulated files in a separate design round.

## Done when

- [x] Offer Stop for a running single file copy in the grouped and separate views. Make the wait clear, keep the other copy’s measured rate visible and show the eventual outcome separately from a skipped conflict. Never promise an outcome when the request is merely accepted. Keep the folder and cross-volume move questions open.
- [x] Keep the four current entry names and the original preview intact. Review the drawings for both widths and appearances. Use only scoped types and off-screen draws. No interactive verification, live operations, workflow, change of preview target or owner post before coordinator review.

## Log

- 2026-12-24T13:42Z started
- 2026-12-24T13:43Z Prepared the separate design branch at 2f1df707e. The local T804 control and matching host were cloned from T1421 for drawings only.
  - I will show Stop on running file copies, keep the request pending with the other measured rate, and distinguish a confirmed stop from Skip. The real queue reports both with the same canceled result.
- 2026-12-26T11:57Z blocked: Priority shifted to Preview feedback on T643 and T1120. The separate branch has an uncommitted Stop draft in four Files design files, with a cloned T804 dependency and matching host. Scoped types and offscreen drawings remain pending. No active preview was changed.
- 2026-12-26T17:14Z Reviewed the current T797 sample 5aae394c4 after the redesign. Stopping is visible while the other file still shows 38.5 MB/s. The separate archive has its own 41 MB/s rate. The single stopped file says Stopped after the simulated reply.
  - This version labels every canceled result Stopped and has no conflict example. The older draft used a private distinction the real queue cannot recover. Keep its branch intact. Check the two outcomes together once T1481 supplies that evidence.
- 2026-12-26T17:14Z blocked: Waiting for the real distinction between a skipped conflict and a stopped copy in T1481. Carry it into the current T797 design after review.
- 2026-12-26T17:28Z unblocked: The private T1481 answer now carries Skip evidence. Preparing a separate nonvisual-simulation design candidate from iteration 7 at 5aae394c4. Confirmed all four transfer entries and the separate Browse Home sample.
- 2026-12-26T17:32Z Iteration 7 already offers Stop for a running copy and shows Stopping… until a reply. The grouped sample will include a skipped move with the same filename already in Documents. The separate sample keeps its rename.
  - Found a matching local renderer for Kit 8862ebb60 with the final T804 control. Keeping Kit and the T1481 result type in private drawing inputs.
- 2026-12-26T17:34Z Scoped Files types passed with the T1481 result union in a private copy. The regular drawing shows Stopping… and 38.5 MB/s for the other copy.
  - After the simulated reply, the first row says Stopped, the move says Skipped, and only the archive contributes to the group’s 32 MB/s.
- 2026-12-26T17:35Z Reviewed grouped and separate drawings in light and dark at 980 × 600 and 680 × 360. Stopping the separate archive leaves the movie reading 122 then 115 MB/s. The compact 380 pt window shortens the destination in its title. The standard 428 pt window shows it in full.
  - Prepared the four-file design diff for coordinator review. The four entry titles and registered preview are unchanged. No live operations, interaction, formal checks or workflows. The drawings freeze motion. Folder and cross-volume policy remain open.
- 2026-12-26T17:35Z checked: Offer Stop for a running single file copy in the grouped and separate views. Make the wait clear, keep the other copy’s measured rate visible and show the eventual outcome separately from a skipped conflict. Never promise an outcome when the request is merely accepted. Keep the folder and cross-volume move questions open.
- 2026-12-26T17:35Z checked: Keep the four current entry names and the original preview intact. Review the drawings for both widths and appearances. Use only scoped types and off-screen draws. No interactive verification, live operations, workflow, change of preview target or owner post before coordinator review.
- 2026-12-26T17:36Z Reviewed the private view at both widths. With Stop pending the two displayed rates are 61.5 and 38.5 MB/s. With the answer, the group distinguishes Stopped and Skipped while the remaining copy reports 32 MB/s. These values are sample data. The compact pop-out shortens the destination.
- 2026-12-26T17:36Z blocked: Keep the private sample separate while T797 iteration 7 is under review. Use the final T804 progress control for the next iteration.
- 2026-12-28T02:44Z done

## Result

Reviewed the separate single-copy Stop design. The current preview remains unchanged. T797 retains the interaction review and real queue checks.
