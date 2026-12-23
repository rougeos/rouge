---
id: T711
title: Files — Load visible thumbnails with the shared picture reader
status: queued
owner: Files actions agent
area: apps
created: 2026-12-23
updated: 2026-12-23T10:10Z
parent: T524
---

## Goal

Connect the staged in-memory queue to the Files reader and Kit’s agreed picture contract. Use the real queue for both ordinary windows and dialogs. A foreground picture must not wait for a thumbnail. Do not change the design, start a decoder directly or store anything on disk.

Use generated content and a controlled Kit call until T681 exists. Keep thumbnail requests restricted to the agreed formats. Supply the same selected item to Quick Look.

## Done when

- [ ] Reuse the reviewed queue, a single file type helper and the T706 reader. Keep the queue bounded across windows and mark every thumbnail request as background.
- [ ] Check foreground work during scrolling, delayed cancellation, an unmodified selection and a file replaced while decoding. Discard unused results without blanking a selected picture.
- [ ] Verify against Kit T681 and land the nonvisual code on passing checks for both architectures.
