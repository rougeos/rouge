---
id: T1174
title: Files — Quick Look while a transfer moves the selected picture
status: done
owner: Files session agent
area: apps
created: 2026-12-24
updated: 2026-12-24T02:22Z
parent: T650
---

## Goal

Follow the selected picture in a browser and a file dialog while the existing queue moves it to another folder. Deliver a slow picture after the move, then create a different picture under the original name. Include a copy for comparison.

Check the real source and destination folders with generated pictures. Preserve the Save draft and keep the chooser’s selection independent. Record which conclusions require a real window or an owner decision.

## Done when

- [x] Confirm that a late read cannot reopen a missing selection, replace a different picture or reach a closed view. After a new selection of a reused name, compare real decoded pixels.
- [x] Check that an ordinary copy leaves the source picture available and that the destination can show the completed image. Trace the result back to the queue, the cache and the selection. Report any discrepancy without changing the design.

## Log

- 2026-12-24T02:12Z started
- 2026-12-24T02:12Z Using the integrated Files controllers for the browser and chooser, the real queue and generated images in a private Home. The trial will hold old image replies across copy, move, a replacement under the original name and the owner view closing.
- 2026-12-24T02:15Z The signed T1173 tree 2f03ab211 contains the dialog rows controller and the session queue. A first private Linux run mounted the browser, Open and Save requests. The three generated images had distinct decoded pixels at both full and thumbnail sizes.
- 2026-12-24T02:17Z Seven generated Linux cases passed. Late full pictures and thumbnails were released after a move. A copy left both original previews available. Closing the browser and Open chooser kept the independent Save draft and destination readable.
  - The trial supplied the preview intent because no live Files presenter is wired. Leaving it true let the new pixels appear automatically when a name returned. Open required a new selection before acceptance. Clearing the flag on disappearance kept the preview closed.
  - The initial teardown incorrectly expected pixels from two canceled decodes. The replay now checks the canceled response, abort and descriptor closure. Adding direct replacement, temporary folder loss and hiding controls.
- 2026-12-24T02:20Z Replayed the ten arm64 cases against 2f03ab211. All 153 opened handles closed. Of 108 reads, 106 returned pixels and two ended before decoding. All 106 were released by the controllers or by the trial as the last user of a published thumbnail.
  - Traced the presentation switch to the trial. The current Files browser has no live Quick Look window. Logged the disappearance case with T650 and T659 for that integration.
- 2026-12-24T02:20Z Final Linux arm64 replay passed 10 of 10, with 160 regular-file opens closed. Real decoded pixels matched for the original in both destinations and for the replacement after reselect. No late delivery revived the missing picture, changed an independent selection or reached a closed view.
  - An atomic replacement refreshed as in T709. Temporary loss of the entire folder returned the same pixels after restoration. Search and explicit filtering cleared selection. The cached host lacks the filter matcher, so that one case supplied the two filenames’ match bits.
  - Only the trial supplied preview visibility. The future presenter can dismiss after a confirmed disappearance in a readable listing while preserving normal refresh and recovery from unavailability. The visible behavior belongs to the design round.
- 2026-12-24T02:20Z checked: Confirm that a late read cannot reopen a missing selection, replace a different picture or reach a closed view. After a new selection of a reused name, compare real decoded pixels.
- 2026-12-24T02:20Z checked: Check that an ordinary copy leaves the source picture available and that the destination can show the completed image. Trace the result back to the queue, the cache and the selection. Report any discrepancy without changing the design.
- 2026-12-24T02:20Z blocked: Awaiting Apps coordinator review of the nonvisual replay and the visibility distinction for T650.
- 2026-12-24T02:22Z done

## Result

Reviewed and repeated all ten generated cases on arm64 Linux. Late pictures stayed out of view, the separate Save draft survived, and all 153 opened handles closed.

When another file takes the name of a moved picture, a window that still requests Quick Look can show the new picture automatically. Dismissing on confirmed loss kept the panel closed. The trial supplied visibility and filter answers. The live window remains in T650 and T659.
