---
id: T524
title: Files image thumbnails in directory listings
status: in-progress
owner: t524-files-thumbnails
area: apps
created: 2026-12-22
updated: 2026-12-23T06:15Z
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
