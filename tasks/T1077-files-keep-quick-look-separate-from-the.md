---
id: T1077
title: Files — Keep Quick Look separate from the Save draft in a live chooser request
status: done
owner: Files session agent
area: apps
created: 2026-12-23
updated: 2026-12-23T22:14Z
parent: T659
---

## Goal

A person can compare a picture in Save while keeping a different filename in the name field. Open and Save can also use a filter that hides some files. The preview, the visible rows and the check for an existing destination must agree about which item they mean.

Rehearse the combined controllers on generated files before connecting the preview to the desktop.

## Done when

- [x] Combine the request adapter, folder activation and Quick Look with a filtered listing. Open two independent requests. Check that a late picture, a folder change or a changed filter never swaps a preview or alters the draft.
- [x] Dismiss the preview while retaining the chooser, then cancel a caller during a read. A preview must never submit a choice. A hidden existing file still needs a fresh Replace decision for its exact destination.
- [x] Report the controller wiring and any gaps with repeatable checks. Keep the actual Escape key, window focus, the design round and installed desktop behavior with T659.

## Log

- 2026-12-23T22:04Z started: Rehearsing Quick Look with the signed T1072 and T1069 controllers on private generated listings. Checking independent dialogs, late reads and exact Replace destinations.
- 2026-12-23T22:08Z The first combined replay passed on 475431020 with the T1069 adapter from 46a4d2997.
  - Two request views shared one real cache. A delayed first JPEG in Save was discarded after selecting a different picture while Open kept its own.
  - All three real file handles closed and all three decoded images were released. The matcher, desktop and pin replies are controlled.
- 2026-12-23T22:09Z checked: Combine the request adapter, folder activation and Quick Look with a filtered listing. Open two independent requests. Check that a late picture, a folder change or a changed filter never swaps a preview or alters the draft.
- 2026-12-23T22:09Z checked: Dismiss the preview while retaining the chooser, then cancel a caller during a read. A preview must never submit a choice. A hidden existing file still needs a fresh Replace decision for its exact destination.
- 2026-12-23T22:09Z Five combined probes passed. Selection, filter and folder changes dropped late images, even for the same filename in the new folder. Canceling Open during foreground and background reads left Save alone.
  - Dismissal kept the chooser and selection. A hidden destination rejected stale Replace, then a fresh confirmation gave the controlled pin the exact original folder and draft file identities. No file was changed.
- 2026-12-23T22:10Z The two deliberate wiring mistakes both failed. The complete folder index exposed a picture while filter matching showed only a directory. A filtered thumbnail revision spent the one stale retry on a filter change.
  - Use the complete snapshot as the thumbnail revision, the filtered and searched row index for pictures and the exact selection for Quick Look.
- 2026-12-23T22:12Z All five offline Linux repetitions passed 11 combined probes and 32 existing checks. One macOS-only missing-helper check skipped.
  - Each repetition closed 34 of 34 real picture handles. Of 27 real decodes, the controllers released 21 images and the probe retired six published thumbnails after teardown.
  - The replay and controller handoff are ready for Apps review. T659 retains original gesture timing, Escape, focus, design and installed portal behavior.
- 2026-12-23T22:12Z checked: Report the controller wiring and any gaps with repeatable checks. Keep the actual Escape key, window focus, the design round and installed desktop behavior with T659.
- 2026-12-23T22:12Z blocked: Waiting for Apps review of the combined Quick Look replay and controller handoff.
- 2026-12-23T22:14Z Apps reviewed the controller composition and repeated the Linux arm64 trial. All 11 combined cases and 32 applicable existing checks passed. One macOS-only check was skipped. T1078 carries the two regression cases into the controllers.
- 2026-12-23T22:14Z done

## Result

Use the filtered and searched rows for the picture and the complete folder snapshot for thumbnail revisions. The draft survived dismissal. Only a fresh confirmation for the hidden destination reached the simulated pin service.

T1078 covers the implementation. Actual window focus, Escape and desktop activation remain in T659.
