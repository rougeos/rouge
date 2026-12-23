---
id: T524
title: Files image thumbnails in directory listings
status: in-progress
owner: t524-files-thumbnails
area: apps
created: 2026-12-22
updated: 2026-12-23T06:19Z
blocked: Waiting on Kit T642 for a sample preview. T640 covers confined decoding and T636 covers storage.
parent: T117
---

## Goal

The owner, 2026-12-22, on T484

“On the roadmap: image thumbnail generation.”

Coordinate shared image decoding with Preview and Quick Look. Keep folder opening independent of thumbnail work.

## Done when

- [ ] A visible image gets a thumbnail without delaying the first listing. An unavailable preview keeps the ordinary file icon.
- [ ] Refresh replaced files, discard results from the previous location and bound background work and cache size.

## Log

- 2026-12-23T06:09Z started
- 2026-12-23T06:09Z Starting with the image display and decoding support shared by Files, Quick Look and Preview. Keep the initial directory render independent of image reads.
  - Use the ordinary file icon until a thumbnail is ready. Measure what the framework already offers before adding work to the image.
- 2026-12-23T06:10Z assigned: apps coordinator
- 2026-12-23T06:10Z Checking the table and shared decoder requirements with Kit and OS. D168 calls for the same rendering as Preview and Quick Look. Persistent storage needs a separate owner choice.
- 2026-12-23T06:11Z T636 asks the owner about shared, private or memory-only caching. Work on the first listing and the preview can proceed without writing thumbnails to disk.
- 2026-12-23T06:13Z The image ships image loaders. OS T640 checks whether they run in confinement inside an app. Its standalone thumbnail command expects the caller to confine it.
  - Use sample data for the design until the decoder path is verified. No thumbnails are being written to disk.
- 2026-12-23T06:14Z assigned: t524-files-thumbnails
- 2026-12-23T06:14Z Inspecting the Table name cell, how it reports rows on screen and what it can draw from sample data.
- 2026-12-23T06:15Z Kit Table only accepts glyphs and does not tell Files which rows are in view. Sent the two missing capabilities to the Apps coordinator.
  - A sample preview needs a decorative image in the existing first-column icon slot, with the ordinary icon while loading and on error.
- 2026-12-23T06:15Z A replacement with the same name and kind reuses both the old entry and snapshot. No listener hears about the replacement.
  - Testing whether the existing watch event can invalidate that row without reading file metadata or changing the first listing. Kit T642 covers the table.
- 2026-12-23T06:15Z Kit T642 requests a thumbnail in the existing icon slot and a way to limit work to visible rows. The OS decoder check is separate in T640.
- 2026-12-23T06:17Z Both new regression checks failed on the original code. Replacement left the reader waiting, and an unnamed event kept the old image entry.
  - Testing a bounded set of names that survives an interrupted refresh. No extra metadata calls.
- 2026-12-23T06:18Z On macOS a native watcher reported earlier fixture creation events for both images. The Linux watcher reported just the replaced image.
  - Split the live same-name replacement check from the controlled watch-event check. Both platforms can now verify that unrelated image rows keep their identity on a named change.
- 2026-12-23T06:19Z The 19 folder-cache tests passed on macOS and Linux arm64, including replacement before a watch event is delivered, unnamed changes and interrupted refreshes. Files type checking and git diff --check passed.
  - The shared name check lives in a pure module. No new file reads or metadata requests occur during listing.
  - An in-place write that generates no delivered watch event can leave directory timestamps unchanged. The future decoder must revalidate the source before using its result.
- 2026-12-23T06:19Z Signed local commit fa4264471 on kit/t524-files-thumbnails. No push or visual changes.
  - Compared cache listings on Linux arm64 in memory, half image names. At 1,000 entries 240 paired runs took 0.387/0.667 ms before and 0.382/0.649 ms after at median/p95.
  - At 20,000 entries medians stayed within 0.07 ms. Three 100-pair runs showed p95 up 1.0–1.6 ms. Reversing starting order for 300 pairs showed p95 down 0.43 ms. These are cache timings only.
  - A thumbnail request must still check the active folder, current entry and source when it completes. No decoder or storage was added.
- 2026-12-23T06:19Z blocked: Waiting on Kit T642 for a sample preview. T640 covers confined decoding and T636 covers storage.
