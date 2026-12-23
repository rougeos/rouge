---
id: T866
title: Files — Distinguish similar names and offer a way out of a failed folder
status: in-progress
owner: Files recovery design agent
area: apps
created: 2026-12-23
updated: 2026-12-23T14:52Z
parent: T854
---

## Goal

In the working browser at 680 × 360, three long filenames read alike, even on selection. The dark failure and empty states measure 2.54 to 1. A failed folder gives no recovery action.

Start with a fresh offscreen design. Keep the approved spacing and selection behavior. Use the shared controls from T861 and T862 as available.

## Done when

- [ ] Keep distinct endings and full accessible names in the working List, with Large Icons and Columns covered by T775. Preserve the original bytes for operations.
- [x] Separate a loading folder, no matches, an empty folder and a failed read. Give the person a useful recovery action and only state a reason when known.
- [ ] After the design round, check both appearances at the minimum size, navigation and retry against a real directory on an installed build.

## Log

- 2026-12-23T14:43Z started: Tracing failed reads and the existing empty folder presentation. Preparing generated recovery states in isolation while Kit investigates filename truncation and contrast.
- 2026-12-23T14:47Z A failed read clears its watcher. The cache preload method retries an unwatched folder and shares in-flight work, using the original Home-relative path including byte names. I will reuse it.
  - Kit Table only supports plain empty text in tertiary ink. T861 and T862 are still pending. The design will keep the approved populated table and use standard Kit controls.
- 2026-12-23T14:49Z T871 asks Kit for the empty body action. Keep the approved headers and listing. Retry, Clear Search and the return of focus can use that support.
- 2026-12-23T14:49Z Manual Retry now calls the real cache on the exact committed path and joins a pending read. It does not change navigation, selection or search. Generated samples cover denied, missing and generic failure, opening, no matches, empty and the T855 three names.
  - T871 requests an action slot for Kit Table. The first design uses a separate empty pane so the normal listing remains unchanged.
- 2026-12-23T14:50Z The scoped Files typecheck passed after linking the checked-in pictures package locally. Eight generated samples drew in light and dark using the same existing main host as T855. This host predates the branch’s native inputs.
  - At 680 × 360, Folder Access shows the reason and both actions. Read Error makes no guess. Clear Search uses existing navigation. Similar Names still shows indistinguishable endings. T861, T862 and T871 are pending.
- 2026-12-23T14:51Z All eight samples also drew at the other window size, for 32 pictures across the two sizes and appearances. The three 680 × 360 row labels in the accessible tree contain their full endings. At 980 × 600 the endings fit on screen too.
  - Submitted both design sheets and the five Files changes to Apps for review. No installed-build checks or live folder reads.
- 2026-12-23T14:51Z checked: Separate a loading folder, no matches, an empty folder and a failed read. Give the person a useful recovery action and only state a reason when known.
- 2026-12-23T14:51Z blocked: Apps is reviewing the generated recovery layouts before the local design commit. Kit T861, T862 and T871 remain open for visible name endings, shared text contrast and header retention.
- 2026-12-23T14:51Z unblocked
- 2026-12-23T14:52Z Reviewed the compact access, failed read, opening, empty and no-match states. Check what happens if a new read fails the same way or never starts. Keep the full filenames in the accessible tree while waiting for T861.
