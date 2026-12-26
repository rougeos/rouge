---
id: T1480
title: Files — Show when a single copy is still stopping
status: in-progress
owner: Files transfer design agent
area: apps
created: 2026-12-24
updated: 2026-12-26T11:57Z
blocked: Priority shifted to Preview feedback on T643 and T1120. The separate branch has an uncommitted Stop draft in four Files design files, with a cloned T804 dependency and matching host. Scoped types and offscreen drawings remain pending. No active preview was changed.
parent: T797
---

## Goal

In T1478 the queue acknowledged Stop within a millisecond, but the disk took another 19.575 seconds. In the current sample an active row has no Stop action. A stopped copy would say Skipped and Both files unchanged. Those words describe a skipped conflict. Show the actual distinction with simulated files in a separate design round.

## Done when

- [ ] Offer Stop for a running single file copy in the grouped and separate views. Make the wait clear, keep the other copy’s measured rate visible and show the eventual outcome separately from a skipped conflict. Never promise an outcome when the request is merely accepted. Keep the folder and cross-volume move questions open.
- [ ] Keep the four current entry names and the original preview intact. Review the drawings for both widths and appearances. Use only scoped types and off-screen draws. No interactive verification, live operations, workflow, change of preview target or owner post before coordinator review.

## Log

- 2026-12-24T13:42Z started
- 2026-12-24T13:43Z Prepared the separate design branch at 2f1df707e. The local T804 control and matching host were cloned from T1421 for drawings only.
  - I will show Stop on running file copies, keep the request pending with the other measured rate, and distinguish a confirmed stop from Skip. The real queue reports both with the same canceled result.
- 2026-12-26T11:57Z blocked: Priority shifted to Preview feedback on T643 and T1120. The separate branch has an uncommitted Stop draft in four Files design files, with a cloned T804 dependency and matching host. Scoped types and offscreen drawings remain pending. No active preview was changed.
