---
id: T921
title: Files — Open a selection of documents in one request
status: queued
owner: Files actions agent
area: apps
created: 2026-12-23
updated: 2026-12-23T16:49Z
parent: T644
---

## Goal

A person selects sixteen photos in Files and opens them together. Use one Kit openFiles call so the receiving app gets the group. T713 already handles one document. Preserve that behavior and keep browser state intact.

Start with the nonvisual default-open operation for documents. Keep folder navigation separate. Use generated listings and a controlled recipient. Do not start an installed viewer on the test host.

T850 owns grouping by app. T685 covers how Preview displays more than one document. This work changes no default.

## Done when

- [ ] Send sixteen documents to Kit in order with their exact byte paths. Honor MAX_FILES before sending and exercise the limit and one above it.
- [ ] Keep each answer attached to its item, including a missing default, cancellation before or after delivery and a partial refusal. Ignore stale requests after navigation, row replacement or a different selection. Never reopen successful or uncertain items automatically.
- [ ] Review the controller against Kit T850 and land after both Linux results. Keep native window and chooser interaction with the design review in T644.
