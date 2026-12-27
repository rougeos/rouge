---
id: T2041
title: Files — Follow both open folders from selection to the copy and refresh
status: in-progress
owner: apps-disk-producer
area: apps
created: 2026-12-27
updated: 2026-12-27T12:04Z
parent: T2031
---

## Goal

The queue in T2039 can keep a reference to each mount. The next handoff still resolves two relative paths. Try the actual selection and producer with two generated volumes that have the same folder keys and matching file identities.

Check which handles reach the operation and which view refreshes when a mount is lost between asynchronous steps. Work on an isolated copy with disposable data. Keep this independent of the visual review and of the pending Kit and OS services.

## Done when

- [ ] Show where equal relative paths alias. Verify distinct source and destination handles at the operation, including removal during preparation or just before the call.
- [ ] Check cleanup and late results after a copy commits, including replacement before refresh. Report the handoff needed from Kit, what a replay proves and what requires a real drive.

## Log

- 2026-12-27T12:04Z started: Following the selected source and destination through the current folder cache, queue, producer and refresh using generated openings.
