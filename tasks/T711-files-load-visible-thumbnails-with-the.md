---
id: T711
title: Files — Load visible thumbnails with the shared picture reader
status: in-progress
owner: Files actions agent
area: apps
created: 2026-12-23
updated: 2026-12-23T10:13Z
parent: T524
---

## Goal

Connect the staged in-memory queue to the Files reader and Kit’s agreed picture contract. Use the real queue for both ordinary windows and dialogs. A foreground picture must not wait for a thumbnail. Do not change the design, start a decoder directly or store anything on disk.

Use generated content and a controlled Kit call until T681 exists. Keep thumbnail requests restricted to the agreed formats. Supply the same selected item to Quick Look.

## Done when

- [ ] Reuse the reviewed queue, a single file type helper and the T706 reader. Keep the queue bounded across windows and mark every thumbnail request as background.
- [ ] Check foreground work during scrolling, delayed cancellation, an unmodified selection and a file replaced while decoding. Discard unused results without blanking a selected picture.
- [ ] Verify against Kit T681 and land the nonvisual code on passing checks for both architectures.

## Log

- 2026-12-23T10:11Z started
- 2026-12-23T10:12Z Starting on the Files integration def540fd8. Reusing the in-memory queue and tests from 4cc790eef. Kit confirmed two shared background slots in Files and a separate Quick Look opener. Will exercise T681’s proposed readPicture shape using generated results without launching a decoder.
- 2026-12-23T10:13Z The restored T524 queue and 15 tests pass against the integrated reader in an isolated copy. FolderCache and the queue now use one suffix helper and one StaleListing type. T681’s foreground and background distinction is explicit on every row request. Adding coverage for images that arrive after a row was cancelled or replaced.
