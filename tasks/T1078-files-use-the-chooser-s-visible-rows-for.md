---
id: T1078
title: Files — Use the chooser’s visible rows for Quick Look
status: in-progress
owner: Files session agent
area: apps
created: 2026-12-23
updated: 2026-12-23T22:14Z
parent: T659
---

## Goal

The T1077 rehearsal exposed a picture during filtering when Quick Look used the whole folder. Using the filtered listing to detect a new thumbnail revision spent a retry too early instead.

Connect the real chooser controllers so the table, folder actions and picture reader share the visible rows. Keep the original snapshot for file revisions and Save evidence. Leave showing or hiding the preview with its window.

## Done when

- [ ] Share one current filtered and searched row index between navigation, previews and thumbnails. A filter change alone cannot spend the retry reserved for an updated directory. Avoid a second sort for the same view.
- [ ] Cover a delayed filter, a stale picture arriving after the caller leaves and a hidden Save target needing Replace. Keep drafts and selections independent in two requests. Check types, structure and the relevant controller suites.
- [ ] Review the changes and verify both Linux targets before landing. No desktop route, new window or visual approval is part of this controller work.

## Log

- 2026-12-23T22:13Z started: Connecting Quick Look to the filtered rows used for chooser navigation. Testing delayed matching, thumbnail retries, caller cancellation and exact draft confirmation on the joint tree.
- 2026-12-23T22:14Z The joint tree already contains the folder actions and request adapter. The folder actions compute the filtered and searched rows once. I will share that result with the table and Quick Look, preserving the original folder snapshot for thumbnail retries.
