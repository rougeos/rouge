---
id: T910
title: Preview — Open a single image at its own size in a real window
status: queued
owner: Preview window agent
area: apps
created: 2026-12-23
updated: 2026-12-23T16:19Z
parent: T643
---

## Goal

Connect the T849 viewer to the T668 window contract for one image. Use a supplied local test document in a private session. The owner chose one point per image pixel. Keep the reviewed T643 preview intact.

Use the first available dimensions, respect screen limits and the minimum, and keep a shown window stable if decoding takes longer than the Kit budget. Check what viewport dimensions and document details are available from Kit. Route gaps to their owners.

Keep document registration out until D239 is enforced. T685 covers a second document and PDF opening. T844 covers the real grant.

## Done when

- [ ] Exercise opening a small, ordinary and oversized image at both display scales. Record the first frame size, the content size and the behavior if dimensions arrive late.
- [ ] Check the first-document path, resizing and closing against the reviewed viewer. Record any missing public Kit support, the remaining installed checks and the two Linux results before landing.
